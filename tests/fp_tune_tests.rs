use std::time::{SystemTime, UNIX_EPOCH};

use as2mca_api::{
  client::Client,
  error::{Error, Result},
  requests::{
    CaseInsensitiveFilter, CollectionFilter, ControlState, Filter, MethodExecute, MethodValidate,
    MethodValidateDefault, Object, ObjectFilter, ObjectsLock, UserFilter, ViewDataCountGetCancelable,
    ViewDataGetCancelable,
  },
  responses::{Column, ControlsStates, Method, MethodResult, Row, RowItem, Validate, View},
};
use rstest::rstest;

#[path = "common/dual_backend.rs"]
mod dual_backend;
#[path = "common/fp_tune_fixtures.rs"]
mod fixtures;

use dual_backend::{Backend, Command};
use fixtures::{CLASS_ID, CREATE_METHOD, DELETE_METHOD, VIEW_SHORT_NAME, validations};

const INJECTED_FAILURE: &str = "injected FP_TUNE verification failure";

#[rstest]
#[case::successful_verification(false)]
#[case::failed_verification_still_cleans_up(true)]
#[tokio::test]
async fn fp_tune_object_lifecycle(#[case] fail_verification: bool) {
  let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
  let code = format!(
    "AS2M_{timestamp:X}{:X}{}",
    std::process::id(),
    u8::from(fail_verification)
  );
  let fixture = fixtures::Fixture::new(&code);
  let backend = Backend::from_env().await;
  let result = run_lifecycle(
    &backend,
    &fixture.commands(!fail_verification),
    &code,
    fail_verification,
  )
  .await;

  if fail_verification {
    assert!(
      matches!(&result, Err(Error::UnexpectedResponse { actual, .. }) if actual == INJECTED_FAILURE),
      "expected the injected verification error with successful cleanup, got {result:?}",
    );
  } else {
    result.unwrap();
  }
}

#[tokio::test]
async fn unowned_numeric_create_result_is_neither_locked_nor_deleted() {
  let server = wiremock::MockServer::start().await;
  let client = Client::new(format!("{}/platform2mca", server.uri())).unwrap();
  let backend = Backend::Mock { server, client };
  let code = "AS2M_OWNERSHIP_REGRESSION";
  let fixture = fixtures::Fixture::new(code);
  let error = run_lifecycle(&backend, &fixture.unowned_commands(), code, false)
    .await
    .unwrap_err();
  let message = error.to_string();
  assert!(message.contains("candidate code differs"), "{message}");
  assert!(message.contains("zero or multiple candidate rows"), "{message}");
}

async fn run_lifecycle(backend: &Backend, commands: &[Command<'_>], code: &str, fail_verification: bool) -> Result<()> {
  backend
    .session_commands(commands, async |client, session| {
      let session_id = &session.session_id;
      let views: Vec<View> = client.class_views_get(session_id, CLASS_ID).await?;
      let view = views
        .iter()
        .find(|view| view.short_name == VIEW_SHORT_NAME)
        .ok_or_else(|| missing("FP_TUNE view", VIEW_SHORT_NAME))?;
      let methods: Vec<Method> = client.class_methods_get(session_id, CLASS_ID).await?;
      let create = find_method(&methods, CREATE_METHOD)?;
      let delete = find_method(&methods, DELETE_METHOD)?;
      let form_id = create
        .form_id
        .ok_or_else(|| missing("create method form ID", CREATE_METHOD))?;
      let _: Vec<as2mca_api::responses::Control> = client.method_controls_get(session_id, form_id).await?;

      let frame_id = client.method_begin(session_id, create.id).await?;
      if let Err(err) = validate_create(client, session_id, create.id, code).await {
        let frame_end = client.method_end(session_id, frame_id).await;
        return finish_step(Err(err), frame_end, "ending create frame");
      }
      let created = execute_create(client, session_id, create.id).await;
      let frame_end = client.method_end(session_id, frame_id).await;
      let ownership = async {
        let object_id = created?;
        let row = confirm_owned_object(client, session_id, view, object_id, code).await?;
        Ok((object_id, row))
      }
      .await;
      let (object_id, row) = match ownership {
        Ok(owned) => owned,
        Err(err) => {
          let ownership_error = finish_step(Err(err), frame_end, "ending create frame");
          let deletion = async {
            let object_id = reconcile_created_id(client, session_id, view, code).await?;
            delete_object(client, session_id, delete.id, object_id).await
          }
          .await;
          let unlock = client.objects_unlock(session_id, Some(false)).await;
          let cleanup = finish_step(deletion, unlock, "unlocking the test session");
          return finish_step(
            ownership_error,
            cleanup,
            "reconciling FP_TUNE after ownership could not be confirmed",
          );
        }
      };

      let verification = async {
        let _: Option<i64> = frame_end?;
        let message: Option<String> = client
          .objects_lock(&ObjectsLock {
            session_id,
            objects: vec![Object {
              id: object_id,
              class_id: CLASS_ID,
            }],
          })
          .await?;
        if let Some(message) = message.filter(|message| !message.is_empty()) {
          return Err(missing("successful lock for the created FP_TUNE object", &message));
        }
        if fail_verification {
          return Err(missing("successful FP_TUNE verification", INJECTED_FAILURE));
        }
        verify_object(client, session_id, view, object_id, &row).await
      }
      .await;

      let cleanup = cleanup_object(client, session_id, delete.id, object_id).await;
      finish_step(verification, cleanup, "cleaning up the created FP_TUNE object")
    })
    .await
}

fn find_method<'a>(methods: &'a [Method], short_name: &str) -> Result<&'a Method> {
  methods
    .iter()
    .find(|method| method.short_name == short_name)
    .ok_or_else(|| missing("FP_TUNE method", short_name))
}

async fn validate_create(client: &Client, session_id: &str, method_id: i64, code: &str) -> Result<()> {
  let initial = client
    .method_validate_default(&MethodValidateDefault {
      session_id,
      class_id: CLASS_ID,
      method_id,
      ..Default::default()
    })
    .await?;
  if let Some(ControlsStates { items }) = initial.controls_states {
    for state in items {
      let _: (i64, String) = (state.id, state.value);
    }
  }
  // These are documented inputs to the form events. Default validation can
  // report unrelated control states or omit the collection.
  for (info, id, value) in validations(code) {
    let _: Validate = client
      .method_validate(&MethodValidate {
        session_id,
        method_id,
        info,
        controls_states: vec![ControlState { id, value }],
        ..Default::default()
      })
      .await?;
  }
  Ok(())
}

async fn execute_create(client: &Client, session_id: &str, method_id: i64) -> Result<i64> {
  let MethodResult { value, .. } = client
    .method_execute(&MethodExecute {
      session_id,
      method_id,
      ..Default::default()
    })
    .await?;
  let value = value.ok_or_else(|| missing("object ID from the create method", "missing Result Value"))?;
  value
    .parse()
    .map_err(|_| missing("numeric object ID from the create method", &value))
}

async fn confirm_owned_object(
  client: &Client,
  session_id: &str,
  view: &View,
  object_id: i64,
  code: &str,
) -> Result<Row> {
  let rows = client
    .view_data_get_cancelable(&ViewDataGetCancelable {
      session_id,
      class_id: CLASS_ID,
      view_short_name: &view.short_name,
      object_filter: Some(ObjectFilter { object_id }),
      rows_limit: Some(2),
      ..Default::default()
    })
    .await?
    .row;
  if owned_object_id(&rows, code)? != object_id {
    return Err(missing(
      "row ID matching the create method result",
      "candidate ID differs",
    ));
  }
  rows
    .into_iter()
    .next()
    .ok_or_else(|| missing("row for the created object ID", "no row"))
}

async fn reconcile_created_id(client: &Client, session_id: &str, view: &View, code: &str) -> Result<i64> {
  let rows = client
    .view_data_get_cancelable(&ViewDataGetCancelable {
      session_id,
      class_id: CLASS_ID,
      view_short_name: &view.short_name,
      rows_limit: Some(2),
      user_filter: Some(UserFilter {
        extra_filter: None,
        filters: vec![Filter::And(vec![Filter::CaseInsensitive(CaseInsensitiveFilter {
          column_name: "C_2",
          operator: "=",
          value: Some(code),
        })])],
      }),
      ..Default::default()
    })
    .await?
    .row;
  owned_object_id(&rows, code)
}

fn owned_object_id(rows: &[Row], code: &str) -> Result<i64> {
  // Request two rows so a second match is visible without enumerating unrelated data.
  let [row] = rows else {
    return Err(missing(
      "one candidate row for the generated code",
      "zero or multiple candidate rows",
    ));
  };
  if row_cell(row, "C_2")? != code {
    return Err(missing("exact match to the generated code", "candidate code differs"));
  }
  let id = row_cell(row, "ID")?;
  id.parse()
    .map_err(|_| missing("numeric ID for the matching FP_TUNE row", id))
}

#[test]
fn ambiguous_create_recovery_requires_one_exactly_matching_row_with_a_numeric_id() {
  fn candidate(code: &str, id: &str) -> Row {
    Row {
      row_item: vec![
        RowItem {
          column_name: "ID".into(),
          value: id.into(),
        },
        RowItem {
          column_name: "C_2".into(),
          value: code.into(),
        },
      ],
    }
  }

  let code = "AS2M_OWNED";
  assert_eq!(owned_object_id(&[candidate(code, "43")], code).unwrap(), 43);
  assert!(owned_object_id(&[], code).is_err());
  assert!(owned_object_id(&[candidate("as2m_owned", "44")], code).is_err());
  assert!(owned_object_id(&[candidate(code, "43"), candidate(code, "44")], code).is_err());
  assert!(owned_object_id(&[candidate(code, "")], code).is_err());
  let mut ambiguous = candidate(code, "43");
  ambiguous.row_item.push(RowItem {
    column_name: "ID".into(),
    value: "44".into(),
  });
  assert!(owned_object_id(&[ambiguous], code).is_err());
}

async fn cleanup_object(client: &Client, session_id: &str, delete_method_id: i64, object_id: i64) -> Result<()> {
  let deletion = delete_object(client, session_id, delete_method_id, object_id).await;
  let unlock = client.objects_unlock(session_id, Some(false)).await;
  finish_step(deletion, unlock, "unlocking the test session")
}

async fn delete_object(client: &Client, session_id: &str, method_id: i64, object_id: i64) -> Result<()> {
  let frame_id = client.method_begin(session_id, method_id).await?;
  let deletion = async {
    let _: Validate = client
      .method_validate_default(&MethodValidateDefault {
        session_id,
        class_id: CLASS_ID,
        method_id,
        object_id: &[object_id],
        ..Default::default()
      })
      .await?;
    let _: MethodResult = client
      .method_execute(&MethodExecute {
        session_id,
        method_id,
        ..Default::default()
      })
      .await?;
    Ok(())
  }
  .await;
  let frame_end = client.method_end(session_id, frame_id).await;
  finish_step(deletion, frame_end, "ending delete frame")
}

async fn verify_object(client: &Client, session_id: &str, view: &View, object_id: i64, row: &Row) -> Result<()> {
  let columns: Vec<Column> = client.view_columns_get(session_id, view.id).await?;
  let target_class_id = columns
    .iter()
    .find(|column| column.alias == "VALUES")
    .and_then(|column| column.target_class_id.as_deref())
    .filter(|class_id| !class_id.is_empty());

  let count = client
    .view_data_count_get_cancelable(&ViewDataCountGetCancelable {
      session_id,
      class_id: CLASS_ID,
      view_short_name: &view.short_name,
      object_filter: Some(ObjectFilter { object_id }),
      ..Default::default()
    })
    .await
    .and_then(|count| {
      if let Some(value) = count.value
        && value < 0
      {
        return Err(missing("nonnegative row count", &value.to_string()));
      }
      Ok(count)
    });

  let row_check = async {
    let collection_id = row_cell(row, "REF5")?;
    if collection_id.is_empty() {
      return Err(missing("collection ID from REF5", "empty collection ID"));
    }
    let target_class_id =
      target_class_id.ok_or_else(|| missing("target class for the VALUES column", "no target class"))?;
    verify_collection(client, session_id, target_class_id, collection_id).await
  }
  .await;
  finish_step(row_check, count, "ViewDataCountGetCancelable")
}

async fn verify_collection(
  client: &Client,
  session_id: &str,
  target_class_id: &str,
  collection_id: &str,
) -> Result<()> {
  let views: Vec<View> = client.class_views_get(session_id, target_class_id).await?;
  let values_view = views
    .iter()
    .find(|view| view.is_default)
    .or_else(|| views.first())
    .ok_or_else(|| missing("view for the values class", target_class_id))?;
  let values: Vec<Row> = client
    .view_data_get_cancelable(&ViewDataGetCancelable {
      session_id,
      view_short_name: &values_view.short_name,
      class_id: target_class_id,
      collection_filter: Some(CollectionFilter { collection_id }),
      ..Default::default()
    })
    .await?
    .row;
  for row in &values {
    let _: &str = row_cell(row, "C_1")?;
  }
  Ok(())
}

fn row_cell<'a>(row: &'a Row, column_name: &str) -> Result<&'a str> {
  let mut cells = row.row_item.iter().filter(|item| item.column_name == column_name);
  match (cells.next(), cells.next()) {
    (Some(cell), None) => Ok(&cell.value),
    _ => Err(missing("one cell for the view row column", column_name)),
  }
}

fn missing(expected: &str, actual: &str) -> Error {
  Error::UnexpectedResponse {
    expected: expected.into(),
    actual: actual.into(),
  }
}

fn finish_step<T, U>(work: Result<T>, cleanup: Result<U>, cleanup_step: &str) -> Result<T> {
  match (work, cleanup) {
    (work, Ok(_)) => work,
    (Ok(_), Err(err)) => Err(missing(cleanup_step, &err.to_string())),
    (Err(work), Err(cleanup)) => Err(missing(
      cleanup_step,
      &format!("first check or operation failed: {work}; {cleanup_step} failed: {cleanup}"),
    )),
  }
}
