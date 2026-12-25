//! Client behavior for responses that the configured stand cannot produce on demand.

use as2mca_api::{
  error::Error,
  requests::{ViewDataStatisticsOnColumnGet, ViewDataSumColumnsGetCancelable},
};
use reqwest::StatusCode;

use wiremock_support::{DONE_RESPONSE, MOCK_PASSWORD, MOCK_USERNAME, verify_requests};

#[path = "common/client_fault_fixtures.rs"]
mod fixtures;
#[path = "common/wiremock_support.rs"]
mod wiremock_support;

#[tokio::test]
async fn authbasic_requires_session_cookie() {
  let (server, client) = fixtures::auth_without_session_cookie().await;

  let result = client.authbasic(MOCK_USERNAME, MOCK_PASSWORD).await;

  verify_requests(&server, 1).await;
  assert!(matches!(result, Err(Error::NotFoundSessionId)), "{result:?}");
}

#[tokio::test]
async fn authbasic_propagates_unauthorized_status() {
  let (server, client) = fixtures::auth_unauthorized().await;

  let result = client.authbasic(MOCK_USERNAME, MOCK_PASSWORD).await;

  verify_requests(&server, 1).await;
  let Err(Error::Http(error)) = result else {
    panic!("expected an HTTP error, got {result:?}");
  };
  assert_eq!(error.status(), Some(StatusCode::UNAUTHORIZED));
}

#[tokio::test]
async fn session_init_returns_api_error_without_server_error_info() {
  let (server, client) = fixtures::session_init(fixtures::ERROR_WITHOUT_DETAILS_XML).await;

  let result = client.session_init(None).await;

  verify_requests(&server, 1).await;
  assert!(
    matches!(
      result,
      Err(Error::Api {
        status_code: StatusCode::OK,
        details: None,
        ..
      })
    ),
    "{result:?}"
  );
}

#[tokio::test]
async fn disconnect_decodes_bad_session_api_error() {
  // The local stand returns Done for an inactive session, so force this XML response.
  let (server, client) = fixtures::inactive_session().await;

  let result = client.session_deinit(fixtures::INACTIVE_SESSION_ID).await;

  verify_requests(&server, 1).await;
  let Err(Error::Api {
    status_code,
    message,
    details,
  }) = result
  else {
    panic!("expected an API error, got {result:?}");
  };
  assert_eq!(status_code, StatusCode::OK);
  assert_ne!(message, "");
  assert!(details.is_some_and(|text| !text.is_empty()));
}

#[tokio::test]
async fn session_init_prioritizes_http_error_over_xml_error() {
  let (server, client) = fixtures::session_init_http_error().await;

  let result = client.session_init(None).await;

  verify_requests(&server, 1).await;
  let Err(Error::Http(error)) = result else {
    panic!("expected an HTTP error, got {result:?}");
  };
  assert_eq!(error.status(), Some(StatusCode::INTERNAL_SERVER_ERROR));
}

#[tokio::test]
async fn session_init_rejects_malformed_xml() {
  let (server, client) = fixtures::session_init(fixtures::MALFORMED_XML).await;

  let result = client.session_init(None).await;

  verify_requests(&server, 1).await;
  assert!(matches!(result, Err(Error::XmlDeserializeError(_))), "{result:?}");
}

#[tokio::test]
async fn session_init_rejects_unexpected_response() {
  let (server, client) = fixtures::session_init(DONE_RESPONSE).await;

  let result = client.session_init(None).await;

  verify_requests(&server, 1).await;
  assert!(matches!(result, Err(Error::UnexpectedResponse { .. })), "{result:?}");
}

#[tokio::test]
async fn system_help_system_info_get_returns_api_error_when_help_is_not_installed() {
  let (server, client) = fixtures::help_not_installed().await;

  let result = client.system_help_system_info_get(fixtures::INACTIVE_SESSION_ID).await;

  verify_requests(&server, 1).await;
  assert!(
    matches!(
      result,
      Err(Error::Api {
        status_code: StatusCode::OK,
        details: Some(ref text),
        ..
      }) if text.is_empty()
    ),
    "{result:?}"
  );
}

#[tokio::test]
async fn column_statistics_propagates_xml_api_error() {
  let (server, client) = fixtures::column_statistics_bad_session().await;
  let result = client
    .view_data_statistics_on_column_get(&ViewDataStatisticsOnColumnGet {
      session_id: Some(fixtures::INACTIVE_SESSION_ID),
      ..Default::default()
    })
    .await;

  verify_requests(&server, 1).await;
  assert!(matches!(result, Err(Error::Api { .. })), "{result:?}");
}

#[tokio::test]
async fn cancelable_sum_rejects_rows_response() {
  let (server, client) = fixtures::cancelable_sum_with_rows_response().await;
  let result = client
    .view_data_sum_columns_get_cancelable(&ViewDataSumColumnsGetCancelable {
      session_id: Some(fixtures::INACTIVE_SESSION_ID),
      ..Default::default()
    })
    .await;

  verify_requests(&server, 1).await;
  assert!(matches!(result, Err(Error::XmlDeserializeError(_))), "{result:?}");
}

#[tokio::test]
async fn blob_load_returns_content_without_validating_base64() {
  let (server, client) = fixtures::blob_load(fixtures::INVALID_BASE64_XML).await;
  let result = client
    .blob_load(fixtures::INACTIVE_SESSION_ID, "101", "DOCUMENT", "BINARY_CONTENT")
    .await;

  verify_requests(&server, 1).await;
  assert_eq!(result.unwrap(), "!!!!");
}

#[tokio::test]
async fn blob_load_propagates_xml_api_error() {
  let (server, client) = fixtures::blob_load(fixtures::DISCONNECT_ERROR_XML).await;
  let result = client
    .blob_load(fixtures::INACTIVE_SESSION_ID, "101", "DOCUMENT", "BINARY_CONTENT")
    .await;

  verify_requests(&server, 1).await;
  assert!(matches!(result, Err(Error::Api { .. })), "{result:?}");
}
