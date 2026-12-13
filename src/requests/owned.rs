//! Владеющие XML-запросы для серверов и инструментов тестирования.
//!
//! Каждый запрос можно десериализовать независимо от исходного XML.
//! [`Request`] распознаёт первую команду по имени элемента внутри `<Request>`.
//!
//! ```
//! use as2mca_api::requests::owned::{Request, RequestBody};
//!
//! let xml = r#"<Request><SystemServerVersionGet SessionID="abc123"/></Request>"#;
//! let request: Request = quick_xml::de::from_str(xml)?;
//! if let RequestBody::SystemServerVersionGet(command) = &request.body {
//!   assert_eq!(command.as_borrowed().session_id, "abc123");
//! }
//! # Ok::<(), quick_xml::DeError>(())
//! ```

use core::fmt;

use serde::{
  Deserialize, Deserializer, Serialize,
  de::{self, IgnoredAny, SeqAccess, Visitor},
};

use crate::serde_helpers::{comma_separated_numbers, string_as_option_bool, unwrap_list};

pub use super::{AuthenticationURLGet, ObjectFilter, ProtocolInfoGet, SessionInit, ValidateType};

request_models!(owned);

macro_rules! deserialize_list {
  ($function:ident, $item:ty, $name:literal) => {
    fn $function<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<$item>, D::Error> {
      #[derive(Deserialize)]
      struct List {
        #[serde(rename = $name, default)]
        items: Vec<$item>,
      }

      Ok(List::deserialize(deserializer)?.items)
    }
  };
}

deserialize_list!(deserialize_control_states, ControlState, "ControlState");
deserialize_list!(deserialize_plp_parameters, PLPCallParameter, "PLPCallParameter");

/// Входящий XML-запрос с первой командой из элемента `<Request>`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Request {
  /// Первая команда, распознанная по имени XML-элемента.
  #[serde(rename = "$value")]
  pub body: RequestBody,
}

impl<'de> Deserialize<'de> for Request {
  fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
    // quick-xml checks the root name for enum variants, but not for structs.
    #[derive(Deserialize)]
    enum Envelope {
      Request {
        #[serde(rename = "$value", deserialize_with = "first_command")]
        body: RequestBody,
      },
    }

    let Envelope::Request { body } = Envelope::deserialize(deserializer)?;
    Ok(Self { body })
  }
}

fn first_command<'de, D: Deserializer<'de>>(deserializer: D) -> Result<RequestBody, D::Error> {
  struct FirstCommand;

  impl<'de> Visitor<'de> for FirstCommand {
    type Value = RequestBody;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
      formatter.write_str("at least one request command")
    }

    fn visit_seq<S: SeqAccess<'de>>(self, mut commands: S) -> Result<Self::Value, S::Error> {
      let first = commands
        .next_element()?
        .ok_or_else(|| de::Error::invalid_length(0, &self))?;
      while commands.next_element::<IgnoredAny>()?.is_some() {}
      Ok(first)
    }
  }

  deserializer.deserialize_seq(FirstCommand)
}

impl Request {
  /// Преобразует запрос в клиентский тип без копирования строк.
  ///
  /// Вложенные списки клиентских элементов при необходимости создаются заново.
  #[must_use]
  pub fn as_borrowed(&self) -> super::Request<super::RequestBody<'_>> {
    super::Request {
      body: self.body.as_borrowed(),
    }
  }
}
