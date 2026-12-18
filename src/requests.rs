//! Модуль, содержащий все структуры, используемые для формирования XML‑тел запросов к API.
//!
//! Клиентские запросы заимствуют строковые данные и сериализуются в XML с помощью `serde`.
//! Общий контейнер [`Request`] оборачивает команду. Для чтения XML используется модуль [`owned`].
//!
//! # Пример использования
//! ```no_run
//! use as2mca_api::requests::{Request, SystemServerVersionGet};
//!
//! let req = SystemServerVersionGet { session_id: "abc123" };
//! let xml = quick_xml::se::to_string(&Request { body: req })?;
//! assert_eq!(xml, r#"<Request><SystemServerVersionGet SessionID="abc123"/></Request>"#);
//! # Ok::<(), quick_xml::SeError>(())
//! ```
//!
//! Методы [`Client`](crate::client::Client), принимающие готовый запрос, заимствуют
//! его целиком, в том числе векторы со списками. `into_owned()` позволяет сохранить
//! запрос независимо от заимствованных данных.

use core::fmt;

use serde::{Deserialize, Serialize};

use crate::serde_helpers::{comma_separated_numbers, string_as_option_bool, unwrap_list};

/// XML-декларация, которую клиент добавляет перед телом запроса.
pub const XML_HEADER: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#;

/// Базовая обертка для любого XML-запроса к API.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename = "Request")]
pub struct Request<T> {
  /// Команда внутри `<Request>`. Сервер выполняет только первую команду.
  #[serde(rename = "$value")]
  pub body: T,
}

#[macro_use]
mod macros;
#[macro_use]
mod models;

pub mod owned;

request_models!(borrowed);

impl<'a> From<ViewDataSumColumnsGet<'a>> for ViewDataSumColumnsGetCancelable<'a> {
  fn from(request: ViewDataSumColumnsGet<'a>) -> Self {
    let ViewDataSumColumnsGet {
      session_id,
      view_short_name,
      class_id,
      group_by,
      use_archive_view,
      allow_timestamp_milliseconds,
      filter,
      sum_columns,
      group_columns,
    } = request;
    Self {
      session_id,
      view_short_name,
      class_id,
      group_by,
      use_archive_view,
      allow_timestamp_milliseconds,
      filter,
      sum_columns,
      group_columns,
    }
  }
}

impl Request<RequestBody<'_>> {
  /// Преобразует XML-запрос во владеющий тип.
  #[must_use]
  pub fn into_owned(self) -> owned::Request {
    self.into()
  }
}

impl From<Request<RequestBody<'_>>> for owned::Request {
  fn from(request: Request<RequestBody<'_>>) -> Self {
    Self {
      body: request.body.into_owned(),
    }
  }
}

/// Запрос на инициализацию (активацию) сессии.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionInit {
  #[serde(rename = "@AliveActiveSession", default, skip_serializing_if = "Option::is_none")]
  /// Флаг, указывающий, следует ли поддерживать активную сессию
  pub alive_active_session: Option<bool>,
}

/// Запрос на получение URL для авторизации.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthenticationURLGet {}

/// Запрос версии протокола API.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolInfoGet {}

/// Тип события в запросе [`MethodValidate`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ValidateType {
  /// Событие `VALIDATE` в XML.
  Validate,
}

/// Фильтр по идентификатору экземпляра.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObjectFilter {
  /// Идентификатор объекта.
  #[serde(rename = "@ObjectID")]
  pub object_id: i64,
}

impl fmt::Display for ValidateType {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Validate => write!(f, "Validate"),
    }
  }
}

macro_rules! borrow_copy_requests {
  ($($name:ident),* $(,)?) => {
    $(
      impl $name {
        #[doc = "Возвращает клиентское представление. Тип не содержит заимствований."]
        #[must_use]
        pub const fn as_borrowed(&self) -> Self {
          *self
        }

        #[doc = "Возвращает значение без преобразования: тип не содержит заимствований."]
        #[must_use]
        pub const fn into_owned(self) -> Self {
          self
        }
      }
    )*
  };
}

borrow_copy_requests!(
  SessionInit,
  AuthenticationURLGet,
  ProtocolInfoGet,
  ValidateType,
  ObjectFilter
);
