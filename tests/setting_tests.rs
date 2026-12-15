use as2mca_api::responses::Setting;
use reqwest::Url;
use rstest::rstest;

use dual_backend::{Backend, Command};

#[path = "common/dual_backend.rs"]
mod dual_backend;
#[path = "common/setting_fixtures.rs"]
mod fixtures;

#[tokio::test]
async fn protocol_info_get_returns_protocol_version() {
  let backend = Backend::from_env().await;
  backend
    .anonymous(fixtures::PROTOCOL_INFO, async |client| client.protocol_info_get().await)
    .await;
}

#[tokio::test]
async fn system_server_version_get_returns_server_version() {
  let backend = Backend::from_env().await;
  backend
    .session(Some(fixtures::SERVER_VERSION), async |client, session| {
      client.system_server_version_get(&session.session_id).await
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn system_context_info_get_returns_all_fields() {
  let backend = Backend::from_env().await;
  backend
    .session(Some(fixtures::CONTEXT_INFO), async |client, session| {
      client.system_context_info_get(&session.session_id).await
    })
    .await
    .unwrap();
}

#[rstest]
#[case::with_value("SHOW_SYSTEM_MENU", fixtures::SETTING_WITH_VALUE)]
#[case::omitted_value("UNKNOWN", fixtures::SETTING_NO_VALUE)]
#[case::empty_value("UNKNOWN", fixtures::SETTING_EMPTY_VALUE)]
#[tokio::test]
async fn system_setting_get_returns_optional_value(#[case] name: &str, #[case] response: &'static str) {
  let backend = Backend::from_env().await;
  let attributes = [("Name", name)];
  let command = Command::new("SystemSettingGet", &attributes, response);
  let _: Option<String> = backend
    .session(Some(command), async |client, session| {
      client.system_setting_get(&session.session_id, name).await
    })
    .await
    .unwrap();
}

#[rstest]
#[case::named(fixtures::SETTINGS_NAMED)]
#[case::empty(fixtures::SETTINGS_EMPTY)]
#[tokio::test]
async fn system_settings_get_decodes_settings_collection(#[case] response: &'static str) {
  let backend = Backend::from_env().await;
  let command = Command::new("SystemSettingsGet", &[], response);
  let _: Vec<Setting> = backend
    .session(Some(command), async |client, session| {
      client.system_settings_get(&session.session_id).await
    })
    .await
    .unwrap();
}

#[rstest]
#[case::relative(fixtures::AUTH_URL_RELATIVE)]
#[case::empty(fixtures::AUTH_URL_EMPTY)]
#[tokio::test]
async fn authentication_url_get_accepts_relative_or_empty_url(#[case] response: &'static str) {
  let backend = Backend::from_env().await;
  let command = Command::new("AuthenticationURLGet", &[], response);
  let url = backend
    .anonymous(command, async |client| client.authentication_url_get().await)
    .await;
  if !url.is_empty() {
    let base = Url::parse("https://example.invalid/platform2mca/").unwrap();
    assert!(
      !url.trim().is_empty() && Url::parse(&url).is_err(),
      "expected a relative auth URL"
    );
    assert_eq!(
      base.join(&url).expect("invalid relative auth URL").origin(),
      base.origin()
    );
  }
}

#[rstest]
#[case::text_true(fixtures::NOVO_TRUE)]
#[case::text_false(fixtures::NOVO_FALSE)]
#[case::one(fixtures::NOVO_ONE)]
#[case::zero(fixtures::NOVO_ZERO)]
#[tokio::test]
async fn novo_allowed_check_decodes_flag(#[case] response: &'static str) {
  let backend = Backend::from_env().await;
  let command = Command::new("NovoAllowedCheck", &[], response);
  let _: bool = backend
    .session(Some(command), async |client, session| {
      client.novo_allowed_check(&session.session_id).await
    })
    .await
    .unwrap();
}

#[rstest]
#[case::text_true("NAV_SKIN_INTERFACE", fixtures::OPTION_TRUE)]
#[case::text_false("UNKNOWN", fixtures::OPTION_FALSE)]
#[case::one("NAV_SKIN_INTERFACE", fixtures::OPTION_ONE)]
#[case::zero("UNKNOWN", fixtures::OPTION_ZERO)]
#[tokio::test]
async fn system_option_enabled_check_returns_flag(#[case] name: &str, #[case] response: &'static str) {
  let backend = Backend::from_env().await;
  let attributes = [("OptionName", name)];
  let command = Command::new("SystemOptionEnabledCheck", &attributes, response);
  let _: bool = backend
    .session(Some(command), async |client, session| {
      client.system_option_enabled_check(&session.session_id, name).await
    })
    .await
    .unwrap();
}

#[rstest]
#[case::system_name("SYS_NAME", fixtures::INFO_NAME)]
#[case::novo_version("NOVO.MINIMUM_VERSION", fixtures::INFO_NOVO_VERSION)]
#[case::empty_value("UNKNOWN", fixtures::INFO_EMPTY)]
#[case::omitted_value("UNKNOWN", fixtures::INFO_OMITTED)]
#[tokio::test]
async fn system_info_get_normalizes_empty_parameter(#[case] name: &str, #[case] response: &'static str) {
  let backend = Backend::from_env().await;
  let attributes = [("ParameterName", name)];
  let command = Command::new("SystemInfoGet", &attributes, response);
  let value = backend
    .session(Some(command), async |client, session| {
      client.system_info_get(&session.session_id, name).await
    })
    .await
    .unwrap();
  assert!(value.as_ref().is_none_or(|value| !value.is_empty()));
}

#[tokio::test]
async fn system_limit_get_returns_limit_value() {
  let backend = Backend::from_env().await;
  backend
    .session(Some(fixtures::LIMIT), async |client, session| {
      client.system_limit_get(&session.session_id, "SYS_NAME").await
    })
    .await
    .unwrap();
}

#[rstest]
#[case::version("SYS_VERSION", fixtures::CONTEXT_VERSION)]
#[case::context("USER_CONTEXT", fixtures::CONTEXT_USER)]
#[case::lock_open("USER_LOCK_OPEN", fixtures::CONTEXT_LOCK_OPEN)]
#[case::build_date("SYS_BUILD_DATE", fixtures::CONTEXT_BUILD_DATE)]
#[case::empty_value("UNKNOWN", fixtures::CONTEXT_EMPTY)]
#[case::omitted_value("UNKNOWN", fixtures::CONTEXT_OMITTED)]
#[tokio::test]
async fn system_context_get_decodes_ibs_user_attribute(#[case] attribute: &str, #[case] response: &'static str) {
  let backend = Backend::from_env().await;
  let attributes = [("Namespace", "IBS_USER"), ("AttributeName", attribute)];
  let command = Command::new("SystemContextGet", &attributes, response);
  let value = backend
    .session(Some(command), async |client, session| {
      client
        .system_context_get(&session.session_id, "IBS_USER", attribute)
        .await
    })
    .await
    .unwrap();
  assert!(value.as_ref().is_none_or(|value| !value.is_empty()));
}

#[tokio::test]
async fn system_application_name_get_returns_application_name() {
  let backend = Backend::from_env().await;
  backend
    .session(Some(fixtures::APPLICATION_NAME), async |client, session| {
      client.system_application_name_get(&session.session_id).await
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn system_help_system_info_get_returns_item_count() {
  let backend = Backend::from_env().await;
  let _: u64 = backend
    .session(Some(fixtures::HELP_SYSTEM_INFO), async |client, session| {
      client.system_help_system_info_get(&session.session_id).await
    })
    .await
    .expect("SystemHelpSystemInfoGet requires a stand with the help system installed");
}

#[tokio::test]
async fn context_information_available_check_returns_check_result() {
  let backend = Backend::from_env().await;
  backend
    .session(
      Some(fixtures::CONTEXT_INFORMATION_AVAILABLE),
      async |client, session| client.context_information_available_check(&session.session_id).await,
    )
    .await
    .unwrap();
}

#[tokio::test]
async fn embedded_interaction_available_check_returns_check_result() {
  let backend = Backend::from_env().await;
  let result = backend
    .session(Some(fixtures::EMBEDDED_AVAILABLE), async |client, session| {
      client.embedded_interaction_available_check(&session.session_id).await
    })
    .await
    .unwrap();
  assert!(matches!(result.as_str(), "0" | "1"), "expected a binary check result");
}

#[tokio::test]
async fn embedded_interaction_required_check_returns_check_result() {
  let backend = Backend::from_env().await;
  let result = backend
    .session(Some(fixtures::EMBEDDED_REQUIRED), async |client, session| {
      client.embedded_interaction_required_check(&session.session_id).await
    })
    .await
    .unwrap();
  assert!(matches!(result.as_str(), "0" | "1"), "expected a binary check result");
}

#[rstest]
#[case::status(Some("STATUS"), fixtures::EMBEDDED_RESOURCE_URL)]
#[case::omitted(None, fixtures::EMBEDDED_RESOURCE_URL)]
#[case::empty_url(None, fixtures::EMBEDDED_RESOURCE_EMPTY)]
#[tokio::test]
async fn embedded_interaction_get_resource_returns_url(
  #[case] error_response_type: Option<&str>,
  #[case] response: &'static str,
) {
  let backend = Backend::from_env().await;
  let attribute = error_response_type.map(|value| ("ErrorResponseType", value));
  let command = Command::new("EmbeddedInteractionGetResource", attribute.as_slice(), response);
  let url = backend
    .session(Some(command), async |client, session| {
      client
        .embedded_interaction_get_resource(&session.session_id, error_response_type)
        .await
    })
    .await
    .expect("EmbeddedInteractionGetResource failed; the stand must support WebView");
  // The protocol permits an empty URL when no resource is supplied.
  if !url.is_empty() {
    let base = Url::parse("https://example.invalid/platform2mca/").unwrap();
    base.join(&url).expect("invalid embedded resource URL");
  }
}

#[tokio::test]
async fn embedded_interaction_post_accepts_done_for_exit_application() {
  let backend = Backend::from_env().await;
  // ExitApplication gets its own session so it cannot disrupt subsequent commands.
  backend
    .session(Some(fixtures::EMBEDDED_EXIT), async |client, session| {
      client
        .embedded_interaction_post(&session.session_id, "ExitApplication")
        .await
    })
    .await
    .expect("EmbeddedInteractionPost(ExitApplication) failed");
}

#[tokio::test]
async fn embedded_interaction_get_returns_version_check_result() {
  let backend = Backend::from_env().await;
  backend
    .session(Some(fixtures::EMBEDDED_VERSION), async |client, session| {
      client.embedded_interaction_get(&session.session_id, "VER").await
    })
    .await
    .expect("EmbeddedInteractionGet(VER) failed; the stand must support WebView");
}

mod codec {
  use as2mca_api::responses::{Response, ResponseBody};
  use quick_xml::de::from_str;

  use super::fixtures;

  #[test]
  fn setting_decodes_present_value() {
    let response: Response = from_str(fixtures::SETTING_WITH_VALUE).unwrap();
    let ResponseBody::Setting(setting) = response.body else {
      panic!("expected Setting");
    };
    assert_ne!(setting.name, "");
    assert!(setting.value.as_deref().is_some_and(|value| !value.is_empty()));
  }

  #[test]
  fn system_info_decodes_present_value() {
    let response: Response = from_str(fixtures::INFO_NAME).unwrap();
    let ResponseBody::SystemInfo(info) = response.body else {
      panic!("expected SystemInfo");
    };
    assert!(info.value.as_deref().is_some_and(|value| !value.is_empty()));
  }

  #[test]
  fn system_context_attribute_decodes_present_value() {
    let response: Response = from_str(fixtures::CONTEXT_USER).unwrap();
    let ResponseBody::Attribute(attribute) = response.body else {
      panic!("expected Attribute");
    };
    assert!(attribute.value.as_deref().is_some_and(|value| !value.is_empty()));
  }
}
