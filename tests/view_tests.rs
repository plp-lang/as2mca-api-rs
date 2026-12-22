use as2mca_api::{
  client::Client,
  error::{Error, Result},
  requests::{
    ClassFilter, ClassInfo, DateFilter, Filter, GroupColumn, GroupColumns, ObjectFilter, ReferencingColumn,
    ReferencingFilter, RoundFilter, SumColumn, SumColumns, UserFilter, ViewDataCountGet, ViewDataCountGetCancelable,
    ViewDataFilter, ViewDataGet, ViewDataGetCancelable, ViewDataStatisticsOnColumnGet,
    ViewDataStatisticsOnColumnGetCancelable, ViewDataSumColumnsGet, ViewDataSumColumnsGetCancelable,
  },
  responses::{Align, Column, ColumnBase, Invisible, Logging, Row, RowItem, StatisticsOnColumn, View},
};
use rstest::rstest;

#[path = "common/dual_backend.rs"]
mod dual_backend;
#[path = "common/view_fixtures.rs"]
mod fixtures;

use dual_backend::Backend;

#[tokio::test]
async fn view_data_commands_accept_referencing_filter() {
  Backend::from_env()
    .await
    .session_commands(&fixtures::referencing_filter_commands(), async |client, session| {
      let session_id = session.session_id.as_str();
      let class_id = "ACCOUNT";
      for view in client.class_views_get(session_id, class_id).await? {
        let columns = client.view_columns_get(session_id, view.id).await?;
        let reference = columns
          .iter()
          .find(|column| column.qual == "USER_OP" && !column.alias.is_empty());
        let number = columns
          .iter()
          .find(|column| column.base == ColumnBase::Number && !column.alias.is_empty());
        let (Some(reference), Some(number)) = (reference, number) else {
          continue;
        };
        let view_short_name = view.short_name.as_str();
        let referencing_filter = ReferencingFilter {
          referencing_object_id: Some(0),
          columns: vec![ReferencingColumn {
            name: Some(&reference.alias),
          }],
        };
        check_referencing_rows_and_counts(client, session_id, view_short_name, class_id, &referencing_filter).await?;
        let column_name = Some(number.alias.as_str());
        let StatisticsOnColumn { count, .. } = client
          .view_data_statistics_on_column_get(&ViewDataStatisticsOnColumnGet {
            session_id: Some(session_id),
            view_short_name: Some(view_short_name),
            class_id: Some(class_id),
            column_name,
            referencing_filter: Some(referencing_filter.clone()),
            ..Default::default()
          })
          .await?;
        let _: Option<String> = count;
        let statistics = client
          .view_data_statistics_on_column_get_cancelable(&ViewDataStatisticsOnColumnGetCancelable {
            session_id: Some(session_id),
            view_short_name: Some(view_short_name),
            class_id: Some(class_id),
            column_name,
            referencing_filter: Some(referencing_filter.clone()),
            ..Default::default()
          })
          .await?;
        let _: (Option<String>, Option<i32>, Option<i32>) =
          (statistics.count, statistics.job, statistics.next_ping_timeout);
        let sum_request = ViewDataSumColumnsGet {
          session_id: Some(session_id),
          view_short_name: Some(view_short_name),
          class_id: Some(class_id),
          filter: Some(ViewDataFilter {
            referencing_filter: Some(referencing_filter),
            ..Default::default()
          }),
          sum_columns: Some(SumColumns {
            columns: vec![SumColumn {
              name_in_view: column_name,
              name_in_select: Some("TOTAL"),
              ..Default::default()
            }],
          }),
          ..Default::default()
        };
        let sums: Vec<Row> = client.view_data_sum_columns_get(&sum_request).await?;
        let cancelable_sums = client
          .view_data_sum_columns_get_cancelable(&ViewDataSumColumnsGetCancelable::from(sum_request))
          .await?;
        let _: (Option<i32>, Option<i32>) = (cancelable_sums.job, cancelable_sums.next_ping_timeout);
        for Row { row_item } in sums.into_iter().chain(cancelable_sums.row) {
          for RowItem { column_name, value } in row_item {
            let _: (String, String) = (column_name, value);
          }
        }
        return Ok(());
      }
      Err(Error::UnexpectedResponse {
        expected: "an ACCOUNT view with a USER_OP column and a numeric column".into(),
        actual: "no matching view returned by ClassViewsGet and ViewColumnsGet".into(),
      })
    })
    .await
    .unwrap();
}

async fn check_referencing_rows_and_counts(
  client: &Client,
  session_id: &str,
  view_short_name: &str,
  class_id: &str,
  referencing_filter: &ReferencingFilter<'_>,
) -> Result<()> {
  let rows: Vec<Row> = client
    .view_data_get(&ViewDataGet {
      session_id,
      view_short_name,
      class_id,
      referencing_filter: Some(referencing_filter.clone()),
      ..Default::default()
    })
    .await?;
  let cancelable = client
    .view_data_get_cancelable(&ViewDataGetCancelable {
      session_id,
      view_short_name,
      class_id,
      referencing_filter: Some(referencing_filter.clone()),
      ..Default::default()
    })
    .await?;
  let _: (Option<i32>, Option<i32>) = (cancelable.job, cancelable.next_ping_timeout);
  for Row { row_item } in rows.into_iter().chain(cancelable.row) {
    for RowItem { column_name, value } in row_item {
      let _: (String, String) = (column_name, value);
    }
  }
  let _: Option<i64> = client
    .view_data_count_get(&ViewDataCountGet {
      session_id,
      view_short_name,
      class_id,
      referencing_filter: Some(referencing_filter.clone()),
      ..Default::default()
    })
    .await?;
  let count = client
    .view_data_count_get_cancelable(&ViewDataCountGetCancelable {
      session_id,
      view_short_name,
      class_id,
      referencing_filter: Some(referencing_filter.clone()),
      ..Default::default()
    })
    .await?;
  let _: (Option<i64>, Option<i32>, Option<i32>) = (count.value, count.job, count.next_ping_timeout);
  Ok(())
}

#[test]
fn job_request_accepts_an_omitted_session_id() {
  let request =
    quick_xml::de::from_str::<as2mca_api::requests::owned::ViewDataJobPing>(r#"<ViewDataJobPing Job="1"/>"#);
  assert!(request.is_ok(), "{request:?}");
}

#[rstest]
#[case::count_missing("<Response><Count/></Response>", None)]
#[case::count_zero(r#"<Response><Count Value="0"/></Response>"#, Some(0))]
#[case::cancelable_job(r#"<Response><CountCancelable Job="1" NextPingTimeout="1000"/></Response>"#, None)]
#[case::cancelable_zero(r#"<Response><CountCancelable Value="0"/></Response>"#, Some(0))]
fn count_response_distinguishes_missing_value_from_zero(#[case] xml: &str, #[case] expected: Option<i64>) {
  use as2mca_api::responses::{Response, ResponseBody};

  let value = match quick_xml::de::from_str::<Response>(xml).unwrap().body {
    ResponseBody::Count(count) => count.value,
    ResponseBody::CountCancelable(count) => count.value,
    other => panic!("expected a count response, got {other:?}"),
  };
  assert_eq!(value, expected);
}

#[rstest]
#[case::rows("ViewData")]
#[case::count("CountCancelable")]
#[case::statistics("StatisticsOnColumnCancelable")]
fn job_attributes_are_optional_and_typed(#[case] element: &str) {
  use as2mca_api::responses::{Response, ResponseBody};

  for (attributes, expected) in [
    ("", (None, None)),
    (r#" Job="1" NextPingTimeout="0""#, (Some(1), Some(0))),
  ] {
    let xml = format!("<Response><{element}{attributes}/></Response>");
    let actual = match quick_xml::de::from_str::<Response>(&xml).unwrap().body {
      ResponseBody::ViewData(data) => (data.job, data.next_ping_timeout),
      ResponseBody::CountCancelable(data) => (data.job, data.next_ping_timeout),
      ResponseBody::StatisticsOnColumnCancelable(data) => (data.job, data.next_ping_timeout),
      other => panic!("expected a cancelable response, got {other:?}"),
    };
    assert_eq!(actual, expected);
  }
}

#[rstest]
#[case("USER")]
#[case("CL_ORG")]
#[case("CL_PRIV")]
#[case("DOCUMENT")]
#[tokio::test]
async fn class_views_and_columns(#[case] class_id: &str) {
  let class_attributes = [("ClassID", class_id)];
  Backend::from_env()
    .await
    .session_commands(&fixtures::view_metadata(&class_attributes), async |client, session| {
      let views: Vec<View> = client.class_views_get(&session.session_id, class_id).await?;
      for view in views {
        let _: (&str, &str, &str) = (&view.name, &view.short_name, &view.properties);
        let _: (bool, bool, bool) = (view.is_default, view.to_printer, view.to_file);
        let _: (u8, u8) = (view.distance, view.object_rights);
        let _: Option<i64> = view.source_id;
        let _: Option<&str> = view.order_by.as_deref();
        let columns: Vec<Column> = client.view_columns_get(&session.session_id, view.id).await?;
        for column in columns {
          let _: (&str, u32, Align, u32, &str, &str, ColumnBase, bool, Invisible, bool) = (
            &column.name,
            column.width,
            column.align,
            column.position,
            &column.qual,
            &column.alias,
            column.base,
            column.is_sizeable,
            column.is_invisible,
            column.ability_perform_operation,
          );
          let _: Option<bool> = column.is_editable;
          let _: Option<bool> = column.is_cell_style;
          let _: Option<&str> = column.target_class_id.as_deref();
          let _: Option<u8> = column.reference_type;
          let _: Option<Logging> = column.logging;
        }
      }
      Ok(())
    })
    .await
    .unwrap();
}

#[rstest]
#[case::synchronous(false)]
#[case::cancelable(true)]
#[tokio::test]
async fn user_view_rows(#[case] cancelable: bool) {
  Backend::from_env()
    .await
    .session_commands(&fixtures::user_view_data(cancelable), async |client, session| {
      let views: Vec<View> = client.class_views_get(&session.session_id, "USER").await?;
      let view = views
        .iter()
        .find(|view| view.is_default)
        .or_else(|| views.first())
        .ok_or_else(|| Error::UnexpectedResponse {
          expected: "a USER view for row retrieval".into(),
          actual: "ClassViewsGet returned no USER views".into(),
        })?;
      let rows: Vec<Row> = if cancelable {
        client
          .view_data_get_cancelable(&ViewDataGetCancelable {
            session_id: &session.session_id,
            view_short_name: &view.short_name,
            class_id: "USER",
            use_archive_view: Some(false),
            ..Default::default()
          })
          .await?
          .row
      } else {
        client
          .view_data_get(&ViewDataGet {
            session_id: &session.session_id,
            view_short_name: &view.short_name,
            class_id: "USER",
            use_archive_view: Some(false),
            ..Default::default()
          })
          .await?
      };
      for Row { row_item } in rows {
        for RowItem { column_name, value } in row_item {
          let _: (&str, &str) = (&column_name, &value);
        }
      }
      Ok(())
    })
    .await
    .unwrap();
}

#[rstest]
#[case::synchronous(false)]
#[case::cancelable(true)]
#[tokio::test]
async fn user_view_count(#[case] cancelable: bool) {
  Backend::from_env()
    .await
    .session_commands(
      &fixtures::user_view_count_contract(cancelable),
      async |client, session| {
        let views = client.class_views_get(&session.session_id, "USER").await?;
        let view = views
          .iter()
          .find(|view| view.is_default)
          .or_else(|| views.first())
          .ok_or_else(|| Error::UnexpectedResponse {
            expected: "a USER view for row counting".into(),
            actual: "ClassViewsGet returned no USER views".into(),
          })?;
        let _: Option<i64> = if cancelable {
          let mut count = client
            .view_data_count_get_cancelable(&ViewDataCountGetCancelable {
              session_id: &session.session_id,
              view_short_name: &view.short_name,
              class_id: "USER",
              use_archive_view: Some(false),
              ..Default::default()
            })
            .await?;
          let _: Option<i32> = count.next_ping_timeout;
          if let Some(job) = count.job {
            count = client.view_data_count_job_ping(&session.session_id, job).await?;
            assert!(count.value.is_some() || count.job.is_some());
          }
          count.value
        } else {
          client
            .view_data_count_get(&ViewDataCountGet {
              session_id: &session.session_id,
              view_short_name: &view.short_name,
              class_id: "USER",
              use_archive_view: Some(false),
              ..Default::default()
            })
            .await?
        };
        Ok(())
      },
    )
    .await
    .unwrap();
}

fn row_object_filter(row: &Row) -> Option<ObjectFilter> {
  let object_id = row
    .row_item
    .iter()
    .find(|item| item.column_name == "ID")?
    .value
    .parse()
    .ok()?;
  Some(ObjectFilter { object_id })
}

async fn document_view_with_row_columns<const N: usize>(
  client: &Client,
  session_id: &str,
  bases: [ColumnBase; N],
) -> as2mca_api::error::Result<(View, ObjectFilter, [String; N])> {
  for view in client.class_views_get(session_id, "DOCUMENT").await? {
    let columns = client.view_columns_get(session_id, view.id).await?;
    if !bases
      .iter()
      .all(|base| columns.iter().any(|column| column.base == *base))
    {
      continue;
    }
    let rows = client
      .view_data_get(&ViewDataGet {
        session_id,
        view_short_name: &view.short_name,
        class_id: "DOCUMENT",
        use_archive_view: Some(false),
        rows_limit: Some(1),
        ..Default::default()
      })
      .await?;
    let Some(row) = rows.first() else {
      continue;
    };
    let Some(object_filter) = row_object_filter(row) else {
      continue;
    };
    // Match C_<position> against the names returned alongside the object ID.
    let names = bases.each_ref().map(|base| {
      row.row_item.iter().find_map(|item| {
        let position = item.column_name.strip_prefix("C_")?.parse::<u32>().ok()?;
        columns
          .iter()
          .any(|column| column.position == position && &column.base == base)
          .then_some(item.column_name.as_str())
      })
    });
    if names.iter().all(Option::is_some) {
      return Ok((view, object_filter, names.map(|name| name.unwrap().to_owned())));
    }
  }
  Err(Error::UnexpectedResponse {
    expected: format!("a DOCUMENT row with a numeric ID and columns of types {bases:?}"),
    actual: "no matching row returned by ViewDataGet".into(),
  })
}

#[tokio::test]
async fn document_view_rows_with_round_and_date_filters() {
  Backend::from_env()
    .await
    .session_commands(&fixtures::document_view_data_with_filters(), async |client, session| {
      let class_id = "DOCUMENT";
      let (view, object_filter, [number_name, date_name]) =
        document_view_with_row_columns(client, &session.session_id, [ColumnBase::Number, ColumnBase::Date]).await?;
      let rows: Vec<Row> = client
        .view_data_get_cancelable(&ViewDataGetCancelable {
          session_id: &session.session_id,
          view_short_name: &view.short_name,
          class_id,
          object_filter: Some(object_filter),
          rows_limit: Some(1),
          user_filter: Some(UserFilter {
            extra_filter: None,
            filters: vec![Filter::And(vec![
              Filter::Round(RoundFilter {
                column_name: &number_name,
                operator: ">=",
                value: Some("0"),
                precision: Some("2"),
              }),
              Filter::Or(vec![Filter::Date(DateFilter {
                column_name: &date_name,
                operator: ">=",
                value: Some("01/01/2000 00:00:00"),
                format: Some("DD/MM/YYYY HH24:MI:SS"),
              })]),
            ])],
          }),
          ..Default::default()
        })
        .await?
        .row;
      for Row { row_item } in rows {
        for RowItem { column_name, value } in row_item {
          let _: (&str, &str) = (&column_name, &value);
        }
      }
      Ok(())
    })
    .await
    .unwrap();
}

#[rstest]
#[case::ping(false)]
#[case::delete(true)]
#[tokio::test]
async fn view_data_job_uses_the_returned_job_id(#[case] delete: bool) {
  Backend::from_env()
    .await
    .session_commands(&fixtures::user_view_job(delete), async |client, session| {
      let session_id = &session.session_id;
      let views = client.class_views_get(session_id, "USER").await?;
      let view = views
        .iter()
        .find(|view| view.is_default)
        .or_else(|| views.first())
        .unwrap();
      let data = client
        .view_data_get_cancelable(&ViewDataGetCancelable {
          session_id,
          view_short_name: &view.short_name,
          class_id: "USER",
          use_archive_view: Some(false),
          ..Default::default()
        })
        .await?;
      let _: Option<i32> = data.next_ping_timeout;
      if let Some(job) = data.job {
        if delete {
          client.view_data_job_delete(session_id, job).await?;
        } else {
          let data = client.view_data_job_ping(session_id, job).await?;
          let _: Option<i32> = data.next_ping_timeout;
          assert!(data.job.is_some() || !data.row.is_empty());
        }
      }
      Ok(())
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn cancelable_column_statistics_uses_the_returned_job_id() {
  Backend::from_env()
    .await
    .session_commands(&fixtures::column_statistics_job(), async |client, session| {
      let session_id = &session.session_id;
      let (view, object_filter, [column_name]) =
        document_view_with_row_columns(client, session_id, [ColumnBase::Number]).await?;
      let mut stats = client
        .view_data_statistics_on_column_get_cancelable(&ViewDataStatisticsOnColumnGetCancelable {
          session_id: Some(session_id),
          class_id: Some("DOCUMENT"),
          view_short_name: Some(&view.short_name),
          column_name: Some(&column_name),
          object_filter: Some(object_filter),
          ..Default::default()
        })
        .await?;
      let _: Option<i32> = stats.next_ping_timeout;
      if let Some(job) = stats.job {
        stats = client.view_data_statistics_on_column_job_ping(session_id, job).await?;
      }
      let _: [Option<String>; 5] = [stats.average, stats.minimum, stats.maximum, stats.sum, stats.count];
      Ok(())
    })
    .await
    .unwrap();
}

#[rstest]
#[case::without_user_filter(false)]
#[case::with_user_filter(true)]
#[tokio::test]
async fn statistics_on_column_returns_optional_text_attributes(#[case] filtered: bool) {
  Backend::from_env()
    .await
    .session_commands(&fixtures::column_statistics(filtered), async |client, session| {
      let class_id = "DOCUMENT";
      let (view, object_filter, [column_name]) =
        document_view_with_row_columns(client, &session.session_id, [ColumnBase::Number]).await?;
      let StatisticsOnColumn {
        average,
        minimum,
        maximum,
        sum,
        count,
      } = client
        .view_data_statistics_on_column_get(&ViewDataStatisticsOnColumnGet {
          session_id: Some(&session.session_id),
          class_id: Some(class_id),
          view_short_name: Some(&view.short_name),
          column_name: Some(&column_name),
          object_filter: Some(object_filter),
          precision: filtered.then_some("2"),
          use_archive_view: filtered.then_some(false),
          user_filter: filtered.then(|| UserFilter {
            extra_filter: None,
            filters: vec![Filter::And(vec![Filter::Round(RoundFilter {
              column_name: &column_name,
              operator: ">=",
              value: Some("0"),
              precision: Some("2"),
            })])],
          }),
          ..Default::default()
        })
        .await?;
      let _: [Option<String>; 5] = [average, minimum, maximum, sum, count];
      Ok(())
    })
    .await
    .unwrap();
}

#[rstest]
#[case::cancelable_ready("ViewDataSumColumnsGetCancelable", "ViewData")]
#[case::cancelable_pending("ViewDataSumColumnsGetCancelable", "pending")]
#[tokio::test]
async fn sum_columns_returns_rows_or_job(#[case] command: &'static str, #[case] response: &str) {
  let commands = fixtures::sum_columns(command, response);
  Backend::from_env()
    .await
    .session_commands(&commands, async |client, session| {
      let class_id = "DEPOSIT_PRIV";
      let view_short_name = "VW_CRIT_DEPN_PLPLUS";
      let group = "C_15";
      let request = ViewDataSumColumnsGet {
        session_id: Some(&session.session_id),
        class_id: Some(class_id),
        view_short_name: Some(view_short_name),
        group_by: Some(group),
        use_archive_view: None,
        allow_timestamp_milliseconds: Some(true),
        filter: Some(ViewDataFilter {
          class_filter: Some(ClassFilter {
            class_info: vec![ClassInfo {
              class_id: "DEPOSIT_PRIV",
            }],
          }),
          ..Default::default()
        }),
        sum_columns: Some(SumColumns {
          columns: vec![
            SumColumn {
              name_in_view: Some("C_6"),
              name_in_select: Some("SU0"),
              precision: Some("2"),
            },
            SumColumn {
              name_in_view: Some("C_7"),
              name_in_select: Some("SU1"),
              precision: Some("2"),
            },
          ],
        }),
        group_columns: Some(GroupColumns {
          columns: vec![GroupColumn {
            name_in_view: Some(group),
            name_in_select: Some("G0"),
          }],
        }),
      };
      let rows: Vec<Row> = if command == "ViewDataSumColumnsGet" {
        client.view_data_sum_columns_get(&request).await?
      } else {
        let result = client
          .view_data_sum_columns_get_cancelable(&ViewDataSumColumnsGetCancelable::from(request))
          .await?;
        let _: (Option<i32>, Option<i32>) = (result.job, result.next_ping_timeout);
        if result.job.is_some() && result.row.is_empty() {
          return Ok(());
        }
        result.row
      };
      assert!(
        !rows.is_empty(),
        "expected aggregate rows from {class_id}.{view_short_name}"
      );
      for Row { row_item } in rows {
        for column_name in ["SU0", "SU1"] {
          assert!(
            row_item.iter().any(|item| item.column_name == column_name),
            "missing {column_name}"
          );
        }
      }
      Ok(())
    })
    .await
    .unwrap();
}
