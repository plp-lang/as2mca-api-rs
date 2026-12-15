use as2mca_api::requests::{NetworkInformationSet, SystemNetAddressSet};
use rstest::rstest;

use dual_backend::{Backend, Command};

#[path = "common/dual_backend.rs"]
mod dual_backend;
#[path = "common/session_fixtures.rs"]
mod fixtures;

#[rstest]
#[case::omitted(None)]
#[case::explicit_false(Some(false))]
#[case::explicit_true(Some(true))]
#[tokio::test]
async fn opens_and_closes_session_with_auth_cookie(#[case] alive_active_session: Option<bool>) {
  let backend = Backend::from_env().await;
  let has_session_id = backend
    .session_with_init(alive_active_session, None, async |_, session| {
      Ok(!session.session_id.is_empty())
    })
    .await
    .unwrap();
  assert!(has_session_id, "an opened session needs a usable ID");
}

#[rstest]
#[case::one(fixtures::PRIVILEGED_ONE)]
#[case::zero(fixtures::PRIVILEGED_ZERO)]
#[case::text_true(fixtures::PRIVILEGED_TRUE)]
#[case::text_false(fixtures::PRIVILEGED_FALSE)]
#[tokio::test]
async fn system_user_privileged_get_decodes_flag(#[case] response: &'static str) {
  let backend = Backend::from_env().await;
  let command = Command::new("SystemUserPrivilegedGet", &[], response);
  backend
    .session(Some(command), async |client, session| {
      client.system_user_privileged_get(&session.session_id).await
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn user_info_get_decodes_user_fields() {
  let backend = Backend::from_env().await;
  // The decoder requires all three attributes; their values may be empty.
  backend
    .session(Some(fixtures::USER_INFO), async |client, session| {
      client.user_info_get(&session.session_id).await
    })
    .await
    .unwrap();
}

#[rstest]
#[case::flag(fixtures::USER_BELONGS_GROUP)]
#[case::empty(fixtures::USER_BELONGS_GROUP_EMPTY)]
#[tokio::test]
async fn user_belongs_group_check_returns_result(#[case] command: Command<'static>) {
  let backend = Backend::from_env().await;
  let result = backend
    .session(Some(command), async |client, session| {
      client.user_belongs_group_check(&session.session_id, "ADMIN_GRP").await
    })
    .await
    .unwrap();
  assert!(matches!(result.as_str(), "" | "0" | "1"));
}

#[tokio::test]
async fn user_profile_property_get_returns_value() {
  let backend = Backend::from_env().await;
  backend
    .session(Some(fixtures::USER_PROFILE_PROPERTY), async |client, session| {
      client
        .user_profile_property_get(&session.session_id, "SESSIONS_PER_USER")
        .await
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn network_information_set_sends_client_metadata() {
  let backend = Backend::from_env().await;
  // Use identifiable synthetic metadata in the stand's audit log.
  backend
    .session(Some(fixtures::NETWORK_INFORMATION), async |client, session| {
      client
        .network_information_set(&NetworkInformationSet {
          session_id: &session.session_id,
          client_name: "as2mca-test",
          client_ip: "192.0.2.10",
          client_user: "integration-test",
          module_name: "as2mca-api integration tests",
        })
        .await
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn system_net_address_set_sends_mac_and_ip() {
  let backend = Backend::from_env().await;
  backend
    .session(Some(fixtures::SYSTEM_NET_ADDRESS), async |client, session| {
      client
        .system_net_address_set(&SystemNetAddressSet {
          session_id: &session.session_id,
          mac_address: "aabbccddeeff",
          ip_address: "192.0.2.10",
        })
        .await
    })
    .await
    .unwrap();
}
