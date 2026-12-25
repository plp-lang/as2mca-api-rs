use as2mca_api::client::Client;
use reqwest::header::SET_COOKIE;
use wiremock::{MockServer, ResponseTemplate};

use crate::wiremock_support::{SET_SESSION_COOKIE, api_request, auth_request, mock_client, xml_response};

pub const INACTIVE_SESSION_ID: &str = "0123456789abcdef0123456789abcdef";
pub const LOGIN_ERROR_XML: &str =
  r#"<Response><Error Text="Вход отклонён"><ServerErrorInfo Text="Доступ запрещён"/></Error></Response>"#;
pub const ERROR_WITHOUT_DETAILS_XML: &str = r#"<Response><Error Text="Вход отклонён"/></Response>"#;
pub const DISCONNECT_ERROR_XML: &str = r#"<Response>
  <Error Text="Сессия недействительна" Flags="BadSession"><ServerErrorInfo Text="Сессия закрыта"/></Error>
</Response>"#;
pub const HELP_NOT_INSTALLED_XML: &str =
  r#"<Response><Error Text="Справка не установлена"><ServerErrorInfo Text=""/></Error></Response>"#;
pub const MALFORMED_XML: &str = "<Response><Session";
pub const INVALID_BASE64_XML: &str = r#"<Response><BLOB BLOBContent="!!!!"/></Response>"#;

async fn auth_fault(status: u16, cookie: &'static str) -> (MockServer, Client) {
  let (server, client) = mock_client().await;
  auth_request()
    .respond_with(ResponseTemplate::new(status).insert_header(SET_COOKIE, cookie))
    .expect(1)
    .mount(&server)
    .await;
  (server, client)
}

pub async fn auth_without_session_cookie() -> (MockServer, Client) {
  auth_fault(200, "OTHER=unrelated; Path=/").await
}

pub async fn auth_unauthorized() -> (MockServer, Client) {
  auth_fault(401, SET_SESSION_COOKIE).await
}

async fn api_fault(
  command: &'static str,
  attributes: &[(&str, &str)],
  response: ResponseTemplate,
) -> (MockServer, Client) {
  let (server, client) = mock_client().await;
  api_request(command, attributes)
    .respond_with(response)
    .expect(1)
    .mount(&server)
    .await;
  (server, client)
}

pub async fn session_init(response: &'static str) -> (MockServer, Client) {
  api_fault("SessionInit", &[], xml_response(response)).await
}

pub async fn session_init_http_error() -> (MockServer, Client) {
  api_fault(
    "SessionInit",
    &[],
    ResponseTemplate::new(500).set_body_raw(LOGIN_ERROR_XML, "text/xml; charset=utf-8"),
  )
  .await
}

pub async fn inactive_session() -> (MockServer, Client) {
  api_fault(
    "Disconnect",
    &[("SessionID", INACTIVE_SESSION_ID)],
    xml_response(DISCONNECT_ERROR_XML),
  )
  .await
}

pub async fn help_not_installed() -> (MockServer, Client) {
  api_fault(
    "SystemHelpSystemInfoGet",
    &[("SessionID", INACTIVE_SESSION_ID)],
    xml_response(HELP_NOT_INSTALLED_XML),
  )
  .await
}

pub async fn column_statistics_bad_session() -> (MockServer, Client) {
  api_fault(
    "ViewDataStatisticsOnColumnGet",
    &[("SessionID", INACTIVE_SESSION_ID)],
    xml_response(DISCONNECT_ERROR_XML),
  )
  .await
}

pub async fn cancelable_sum_with_rows_response() -> (MockServer, Client) {
  api_fault(
    "ViewDataSumColumnsGetCancelable",
    &[("SessionID", INACTIVE_SESSION_ID)],
    xml_response("<Response><Rows/></Response>"),
  )
  .await
}

pub async fn blob_load(response: &str) -> (MockServer, Client) {
  api_fault(
    "BLOBLoad",
    &[
      ("SessionID", INACTIVE_SESSION_ID),
      ("ObjectID", "101"),
      ("ClassID", "DOCUMENT"),
      ("Qualificator", "BINARY_CONTENT"),
    ],
    xml_response(response),
  )
  .await
}
