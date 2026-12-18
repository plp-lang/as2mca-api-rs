use std::env;

use crate::dual_backend::{Backend, Command};

pub fn clob_target(backend: &Backend) -> [String; 3] {
  target(backend, "CLOB", ["101", "DOCUMENT", "TEXT_CONTENT"])
}

pub fn blob_target(backend: &Backend) -> [String; 3] {
  target(backend, "BLOB", ["102", "DOCUMENT", "BINARY_CONTENT"])
}

fn target(backend: &Backend, kind: &str, example: [&str; 3]) -> [String; 3] {
  match backend {
    Backend::Mock { .. } => example.map(str::to_owned),
    Backend::Live { .. } => ["OBJECT_ID", "CLASS_ID", "QUALIFICATOR"].map(|field| {
      let name = format!("AS2MCA_TEST_{kind}_{field}");
      env::var(&name)
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| panic!("set {name} to select a LOB on the live backend"))
    }),
  }
}

pub const fn attributes<'a>(
  object_id: &'a str,
  class_id: &'a str,
  qualificator: &'a str,
) -> [(&'static str, &'a str); 3] {
  [
    ("ObjectID", object_id),
    ("ClassID", class_id),
    ("Qualificator", qualificator),
  ]
}

pub const fn clob_load<'a>(attributes: &'a [(&'a str, &'a str)]) -> Command<'a> {
  Command::new(
    "CLOBLoad",
    attributes,
    r#"<Response><CLOB CLOBContent="Текст &amp; XML"/></Response>"#,
  )
}

pub const fn blob_load<'a>(attributes: &'a [(&'a str, &'a str)]) -> Command<'a> {
  Command::new(
    "BLOBLoad",
    attributes,
    r#"<Response><BLOB BLOBContent="AP8="/></Response>"#,
  )
}
