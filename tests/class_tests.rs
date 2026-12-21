use as2mca_api::requests::{ClassInfo, ClassesGet};
use as2mca_api::responses::{BackwardReference, ChildClass, Class, GuidesGroup, ObjectClassAndArchiveKey, State};
use as2mca_api::responses::{StatesHistoryItem, ValuesHistoryItem};
use rstest::rstest;

use dual_backend::{Backend, Command};

#[path = "common/dual_backend.rs"]
mod dual_backend;
#[path = "common/class_fixtures.rs"]
mod fixtures;

#[rstest]
#[case::with_archive_key(fixtures::OBJECT_CLASS_AND_ARCHIVE_KEY)]
#[case::without_archive_key(fixtures::OBJECT_CLASS_WITHOUT_ARCHIVE_KEY)]
#[tokio::test]
async fn object_class_and_archive_key_get_decodes_optional_attributes(#[case] command: Command<'static>) {
  let backend = Backend::from_env().await;
  let _: ObjectClassAndArchiveKey = backend
    .session(Some(command), async |client, session| {
      client
        .object_class_and_archive_key_get(&session.session_id, 0, "USER")
        .await
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn object_backward_references_get_decodes_reference_collection() {
  let backend = Backend::from_env().await;
  // The stand's USER view yields no object IDs; zero is an independent lookup
  // input for which the stand returns a valid empty BackwardReferences envelope.
  let _: Vec<BackwardReference> = backend
    .session(Some(fixtures::BACKWARD_REFERENCES), async |client, session| {
      client
        .object_backward_references_get(&session.session_id, 0, "USER")
        .await
    })
    .await
    .unwrap();
}

#[rstest]
#[case::with_items(fixtures::STATES_HISTORY)]
#[case::empty(fixtures::STATES_HISTORY_EMPTY)]
#[tokio::test]
async fn object_states_history_get_decodes_history_collection(#[case] command: Command<'static>) {
  let backend = Backend::from_env().await;
  let items: Vec<StatesHistoryItem> = backend
    .session(Some(command), async |client, session| {
      client.object_states_history_get(&session.session_id, 0, "USER").await
    })
    .await
    .unwrap();
  for StatesHistoryItem {
    time,
    state_name: _,
    user_name: _,
    user_id: _,
  } in items
  {
    assert_history_time(&time);
  }
}

#[rstest]
#[case::with_items(fixtures::VALUES_HISTORY)]
#[case::empty(fixtures::VALUES_HISTORY_EMPTY)]
#[tokio::test]
async fn object_values_history_get_decodes_history_collection(#[case] command: Command<'static>) {
  let backend = Backend::from_env().await;
  let items: Vec<ValuesHistoryItem> = backend
    .session(Some(command), async |client, session| {
      client
        .object_values_history_get(&session.session_id, 0, "AC_FIN", "NAME")
        .await
    })
    .await
    .unwrap();
  for ValuesHistoryItem {
    time,
    value: _,
    user_name: _,
    user_id: _,
  } in items
  {
    assert_history_time(&time);
  }
}

fn assert_history_time(time: &str) {
  if !time.is_empty() {
    let pattern = b"00/00/0000 00:00:00";
    assert_eq!(time.len(), pattern.len());
    assert!(time.bytes().zip(pattern).all(|(actual, expected)| {
      if *expected == b'0' {
        actual.is_ascii_digit()
      } else {
        actual == *expected
      }
    }));
  }
}

#[tokio::test]
async fn class_transitions_get_normalizes_empty_method_names() {
  let backend = Backend::from_env().await;
  let transitions = backend
    .session(Some(fixtures::CLASS_TRANSITIONS), async |client, session| {
      client.class_transitions_get(&session.session_id, "VZ_CARDS").await
    })
    .await
    .unwrap();
  assert!(transitions.iter().all(|transition| {
    transition
      .method_short_name
      .as_ref()
      .is_none_or(|name| !name.is_empty())
  }));
}

#[tokio::test]
async fn class_states_get_decodes_state_flags() {
  let backend = Backend::from_env().await;
  let states: Vec<State> = backend
    .session(Some(fixtures::CLASS_STATES), async |client, session| {
      client.class_states_get(&session.session_id, "VZ_CARDS").await
    })
    .await
    .unwrap();
  assert!(states.iter().all(|state| matches!(state.index_use, 0 | 1)));
}

#[rstest]
#[case::flag(fixtures::CLASS_NEEDS_COLLECTION_ID)]
#[case::empty(fixtures::CLASS_NEEDS_COLLECTION_ID_EMPTY)]
#[tokio::test]
async fn class_need_collection_id_check_returns_result(#[case] command: Command<'static>) {
  let backend = Backend::from_env().await;
  let result = backend
    .session(Some(command), async |client, session| {
      client
        .class_need_collection_id_check(&session.session_id, "VZ_CARDS")
        .await
    })
    .await
    .unwrap();
  assert!(matches!(result.as_str(), "" | "0" | "1"));
}

#[tokio::test]
async fn class_children_get_decodes_child_class_collection() {
  let backend = Backend::from_env().await;
  let _: Vec<ChildClass> = backend
    .session(Some(fixtures::CLASS_CHILDREN), async |client, session| {
      client.class_children_get(&session.session_id, "DOCUMENT").await
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn class_get_decodes_class_description() {
  let backend = Backend::from_env().await;
  let class = backend
    .session(Some(fixtures::CLASS_GET), async |client, session| {
      client.class_get(&session.session_id, "DOCUMENT").await
    })
    .await
    .unwrap();
  assert!(class.is_some(), "expected the DOCUMENT fixture class to exist");
}

#[tokio::test]
async fn class_get_maps_not_found_to_none() {
  let backend = Backend::from_env().await;
  let class = backend
    .session(Some(fixtures::CLASS_NOT_FOUND), async |client, session| {
      client.class_get(&session.session_id, "AS2MCA_NO_SUCH_CLASS").await
    })
    .await
    .unwrap();
  assert!(class.is_none(), "expected no class for the nonexistent fixture");
}

#[tokio::test]
async fn classes_get_requests_class_info_children_and_decodes_classes() {
  let backend = Backend::from_env().await;
  let _: Vec<Class> = backend
    .session(Some(fixtures::CLASSES), async |client, session| {
      client
        .classes_get(&ClassesGet {
          session_id: &session.session_id,
          class_info: vec![ClassInfo { class_id: "DOCUMENT" }, ClassInfo { class_id: "CLIENT" }],
        })
        .await
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn guides_get_decodes_guide_collection() {
  let backend = Backend::from_env().await;
  let _: Vec<Class> = backend
    .session(Some(fixtures::GUIDES), async |client, session| {
      client.guides_get(&session.session_id).await
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn types_get_decodes_type_collection() {
  let backend = Backend::from_env().await;
  let _: Vec<Class> = backend
    .session(Some(fixtures::TYPES), async |client, session| {
      client.types_get(&session.session_id).await
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn guides_groups_get_decodes_guide_group_collection() {
  let backend = Backend::from_env().await;
  let _: Vec<GuidesGroup> = backend
    .session(Some(fixtures::GUIDES_GROUPS), async |client, session| {
      client.guides_groups_get(&session.session_id).await
    })
    .await
    .unwrap();
}

mod codec {
  use as2mca_api::responses::{BackwardReference, Response, ResponseBody};
  use quick_xml::de::from_str;
  use rstest::rstest;

  use super::{dual_backend::wiremock_support::xml, fixtures};

  #[rstest]
  #[case::states(fixtures::STATES_HISTORY_XML)]
  #[case::values(fixtures::VALUES_HISTORY_XML)]
  fn history_response_preserves_items_and_empty_attributes(#[case] input: &str) {
    let response: Response = from_str(input).unwrap();
    xml::assert_xml_eq(&quick_xml::se::to_string(&response).unwrap(), input);
  }

  #[test]
  fn object_class_and_archive_key_decodes_present_archive_key() {
    let response: Response = from_str(fixtures::OBJECT_CLASS_AND_ARCHIVE_KEY_XML).unwrap();
    let ResponseBody::ObjectClassAndArchiveKey(object) = response.body else {
      panic!("expected ObjectClassAndArchiveKey");
    };
    assert!(object.class_id.as_deref().is_some_and(|id| !id.is_empty()));
    assert!(object.archive_key.as_deref().is_some_and(|key| !key.is_empty()));
  }

  #[test]
  fn backward_references_decodes_populated_child() {
    let response: Response = from_str(fixtures::BACKWARD_REFERENCES_XML).unwrap();
    let ResponseBody::BackwardReferences(references) = response.body else {
      panic!("expected BackwardReferences");
    };
    let BackwardReference {
      class_id,
      class_name,
      qual,
      qual_name,
    } = references.body.first().expect("expected a decoded BackwardReference");
    assert_ne!(class_id, "");
    assert_ne!(class_name, "");
    assert_ne!(qual, "");
    assert_ne!(qual_name, "");
  }
}
