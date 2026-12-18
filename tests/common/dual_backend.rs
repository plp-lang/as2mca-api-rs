use std::env;

use as2mca_api::{client::Client, error::Result, responses::Session};
use reqwest::header::{AUTHORIZATION, COOKIE, SET_COOKIE};
use tokio::sync::Mutex;
use tracing::{Dispatch, instrument::WithSubscriber};
use wiremock::{MockServer, Request, ResponseTemplate, matchers::header};

pub use wiremock_support::DONE_RESPONSE;
use wiremock_support::{
  MOCK_PASSWORD, MOCK_USERNAME, SET_SESSION_COOKIE, api_request, api_request_with_children, auth_request, mock_client,
  verify_requests, xml_response,
};

#[path = "wiremock_support.rs"]
pub mod wiremock_support;

const SESSION_ID: &str = "0123456789abcdef0123456789abcdef";
const SESSION_COOKIE: &str = "JSESSIONID=mock-http-session";
const SESSION_RESPONSE: &str =
  r#"<Response><Session ID="0123456789abcdef0123456789abcdef" DebugPipeName="debug$1234567890"/></Response>"#;

const API_URL: &str = "AS2MCA_API_URL";
const API_USERNAME: &str = "AS2MCA_API_USERNAME";
const API_PASSWORD: &str = "AS2MCA_API_PASSWORD";

// Each integration test binary has its own lock. Run the binaries via Cargo
// (sequential by default); with nextest use --test-threads 1 for a shared account.
static LIVE_SESSION: Mutex<()> = Mutex::const_new(());

pub enum Backend {
  Mock {
    server: MockServer,
    client: Client,
  },
  Live {
    client: Client,
    username: String,
    password: String,
  },
}

pub struct Command<'a> {
  name: &'static str,
  attributes: &'a [(&'a str, &'a str)],
  children: &'a str,
  response: &'a str,
}

impl<'a> Command<'a> {
  pub const fn new(name: &'static str, attributes: &'a [(&'a str, &'a str)], response: &'a str) -> Self {
    Self {
      name,
      attributes,
      children: "",
      response,
    }
  }

  #[allow(dead_code, reason = "not every integration test binary sends nested XML")]
  pub const fn with_children(mut self, children: &'a str) -> Self {
    self.children = children;
    self
  }
}

impl Backend {
  pub async fn from_env() -> Self {
    match live_config([API_URL, API_USERNAME, API_PASSWORD].map(env_value)).unwrap_or_else(|err| panic!("{err}")) {
      None => {
        let (server, client) = mock_client().await;
        Self::Mock { server, client }
      }
      Some([url, username, password]) => Self::Live {
        client: Client::new(url).unwrap_or_else(|_| panic!("could not build the client from {API_URL}")),
        username,
        password,
      },
    }
  }

  #[allow(dead_code, reason = "not every integration test binary uses anonymous commands")]
  pub async fn anonymous<T>(&self, command: Command<'_>, run: impl AsyncFnOnce(&Client) -> Result<T>) -> T {
    let result = match self {
      Self::Live { client, .. } => run(client).await,
      Self::Mock { server, client } => {
        api_request_with_children(command.name, command.attributes, command.children)
          .and(|request: &Request| !request.headers.contains_key(COOKIE))
          .and(|request: &Request| !request.headers.contains_key(AUTHORIZATION))
          .respond_with(xml_response(command.response))
          .named(command.name)
          .expect(1)
          .mount(server)
          .await;
        let result = run(client).await;
        verify_requests(server, 1).await;
        result
      }
    };
    result.unwrap_or_else(|err| panic!("{} failed: {err}", command.name))
  }

  #[allow(dead_code, reason = "some test binaries only use session_commands")]
  pub async fn session<T>(
    &self,
    command: Option<Command<'_>>,
    run: impl AsyncFnOnce(&Client, &Session) -> Result<T>,
  ) -> Result<T> {
    self.session_with_init(None, command, run).await
  }

  #[allow(dead_code, reason = "some test binaries only use session_commands")]
  pub async fn session_with_init<T>(
    &self,
    alive_active_session: Option<bool>,
    command: Option<Command<'_>>,
    run: impl AsyncFnOnce(&Client, &Session) -> Result<T>,
  ) -> Result<T> {
    self.run_session(alive_active_session, command.as_slice(), run).await
  }

  pub async fn session_commands<T>(
    &self,
    commands: &[Command<'_>],
    run: impl AsyncFnOnce(&Client, &Session) -> Result<T>,
  ) -> Result<T> {
    self.run_session(None, commands, run).await
  }

  async fn run_session<T>(
    &self,
    alive_active_session: Option<bool>,
    commands: &[Command<'_>],
    run: impl AsyncFnOnce(&Client, &Session) -> Result<T>,
  ) -> Result<T> {
    let _live_guard;
    let (client, username, password) = match self {
      Self::Live {
        client,
        username,
        password,
      } => {
        _live_guard = LIVE_SESSION.lock().await;
        (client, username.as_str(), password.as_str())
      }
      Self::Mock { server, client } => {
        mount_session(server, alive_active_session, commands).await;
        (client, MOCK_USERNAME, MOCK_PASSWORD)
      }
    };

    // Client traces include credentials, session IDs, and raw request and response data.
    let (result, disconnect) = async {
      client
        .authbasic(username, password)
        .await
        .unwrap_or_else(|_| panic!("authbasic failed"));
      let session = client
        .session_init(alive_active_session)
        .await
        .unwrap_or_else(|_| panic!("SessionInit failed"));
      let result = run(client, &session).await;
      let disconnect = client.session_deinit(&session.session_id).await;
      (result, disconnect)
    }
    .with_subscriber(Dispatch::none())
    .await;

    if let Self::Mock { server, .. } = self {
      verify_requests(server, commands.len() + 3).await;
    }
    if let Err(err) = disconnect {
      if let Err(command_err) = &result {
        panic!("command failed: {command_err}; Disconnect also failed: {err}");
      }
      panic!("Disconnect failed: {err}");
    }
    result
  }
}

fn live_config(values: [Option<String>; 3]) -> std::result::Result<Option<[String; 3]>, String> {
  match values {
    [None, None, None] => Ok(None),
    [Some(url), Some(username), Some(password)] if !url.is_empty() && !username.is_empty() && !password.is_empty() => {
      Ok(Some([url, username, password]))
    }
    _ => Err(format!(
      "set all three of {API_URL}, {API_USERNAME}, and {API_PASSWORD} to nonempty values, or leave all three unset"
    )),
  }
}

fn env_value(name: &str) -> Option<String> {
  match env::var(name) {
    Ok(value) => Some(value),
    Err(env::VarError::NotPresent) => None,
    Err(env::VarError::NotUnicode(_)) => panic!("{name} must be valid Unicode"),
  }
}

async fn mount_session(server: &MockServer, alive_active_session: Option<bool>, commands: &[Command<'_>]) {
  auth_request()
    .respond_with(ResponseTemplate::new(200).insert_header(SET_COOKIE, SET_SESSION_COOKIE))
    .named("authbasic")
    .expect(1)
    .mount(server)
    .await;
  let init_attribute = alive_active_session.map(|alive| ("AliveActiveSession", if alive { "true" } else { "false" }));
  api_request("SessionInit", init_attribute.as_slice())
    .and(header(COOKIE, SESSION_COOKIE))
    .respond_with(xml_response(SESSION_RESPONSE))
    .named("SessionInit")
    .expect(1)
    .mount(server)
    .await;
  for (index, command) in commands.iter().enumerate() {
    let mut attributes = Vec::with_capacity(command.attributes.len() + 1);
    attributes.push(("SessionID", SESSION_ID));
    attributes.extend_from_slice(command.attributes);
    api_request_with_children(command.name, &attributes, command.children)
      .and(header(COOKIE, SESSION_COOKIE))
      .respond_with(xml_response(command.response))
      .named(format!("{} (command {})", command.name, index + 1))
      .expect(1)
      .up_to_n_times(1)
      .mount(server)
      .await;
  }
  api_request("Disconnect", &[("SessionID", SESSION_ID)])
    .and(header(COOKIE, SESSION_COOKIE))
    .respond_with(xml_response(DONE_RESPONSE))
    .named("Disconnect")
    .expect(1)
    .mount(server)
    .await;
}

#[cfg(test)]
mod tests {
  use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
  };

  use super::*;

  #[test]
  fn backend_environment_requires_all_three_values_or_no_values() {
    assert_eq!(live_config([None, None, None]), Ok(None));
    let complete = ["http://example.invalid", "test-user", "test-password"];
    assert_eq!(
      live_config(complete.map(|value| Some(value.to_owned()))),
      Ok(Some(complete.map(str::to_owned)))
    );

    for inputs in [
      [Some(complete[0]), None, None],
      [Some(complete[0]), Some(complete[1]), Some("")],
    ] {
      let error = live_config(inputs.map(|value| value.map(str::to_owned))).unwrap_err();
      assert!(
        [API_URL, API_USERNAME, API_PASSWORD]
          .iter()
          .all(|name| error.contains(name))
      );
      assert!(complete.iter().all(|value| !error.contains(value)));
    }
  }

  #[tokio::test]
  async fn session_dispatches_repeated_commands_and_disconnects_after_error() {
    let (server, client) = mock_client().await;
    let backend = Backend::Mock { server, client };
    let commands = [
      Command::new(
        "SystemSettingGet",
        &[("Name", "first")],
        r#"<Response><Setting Name="first" Value="present"/></Response>"#,
      ),
      Command::new(
        "SystemSettingGet",
        &[("Name", "second")],
        r#"<Response><Setting Name="second"/></Response>"#,
      ),
    ];

    let result = backend
      .session_commands(&commands, async |client, session| {
        assert!(
          client
            .system_setting_get(&session.session_id, "second")
            .await?
            .is_none()
        );
        assert!(client.system_setting_get(&session.session_id, "first").await?.is_some());
        Err::<(), _>(as2mca_api::error::Error::NotFoundSessionId)
      })
      .await;

    assert!(matches!(result, Err(as2mca_api::error::Error::NotFoundSessionId)));
  }

  #[tokio::test]
  async fn identical_commands_receive_each_stub_response_once() {
    let (server, client) = mock_client().await;
    let backend = Backend::Mock { server, client };
    let attributes = [("Name", "setting")];
    let commands = [
      Command::new(
        "SystemSettingGet",
        &attributes,
        r#"<Response><Setting Name="setting" Value="first"/></Response>"#,
      ),
      Command::new(
        "SystemSettingGet",
        &attributes,
        r#"<Response><Setting Name="setting" Value="second"/></Response>"#,
      ),
    ];

    let values = backend
      .session_commands(&commands, async |client, session| {
        let first = client.system_setting_get(&session.session_id, "setting").await?;
        let second = client.system_setting_get(&session.session_id, "setting").await?;
        Ok([first, second])
      })
      .await
      .unwrap();

    assert_eq!(values.each_ref().map(Option::as_deref), [Some("first"), Some("second")]);
  }

  #[tokio::test]
  async fn session_suppresses_tracing_through_disconnect() {
    let (server, client) = mock_client().await;
    let backend = Backend::Mock { server, client };
    let events = Arc::new(AtomicUsize::new(0));
    let subscriber = tracing_subscriber::fmt()
      .with_max_level(tracing::Level::TRACE)
      .with_span_events(tracing_subscriber::fmt::format::FmtSpan::NEW)
      .with_writer({
        let events = Arc::clone(&events);
        move || {
          events.fetch_add(1, Ordering::Relaxed);
          std::io::sink()
        }
      })
      .finish();

    async {
      tracing::trace!("outside the session");
      assert_eq!(events.load(Ordering::Relaxed), 1);
      backend
        .session_commands(&[], async |_, _| {
          tracing::trace!("inside the session");
          Ok(())
        })
        .await
        .unwrap();
      assert_eq!(events.load(Ordering::Relaxed), 1, "the session emitted a trace");
      tracing::trace!("after the session");
      assert_eq!(events.load(Ordering::Relaxed), 2);
    }
    .with_subscriber(subscriber)
    .await;
  }
}
