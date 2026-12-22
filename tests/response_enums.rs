use as2mca_api::responses::{
  Align, BaseClassID, ColumnBase, ControlType, Direction, Invisible, Logging, MethodType, ReferenceType,
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename = "Metadata")]
struct Metadata<T> {
  #[serde(rename = "@Code")]
  code: T,
}

fn assert_xml_codes<T>(known: &T, known_code: &str)
where
  T: std::fmt::Debug + PartialEq + DeserializeOwned + Serialize,
{
  let xml = format!(r#"<Metadata Code="{known_code}"/>"#);
  let metadata: Metadata<T> = quick_xml::de::from_str(&xml).unwrap();
  assert_eq!(&metadata.code, known);

  for xml in [
    xml.as_str(),
    r#"<Metadata Code="10"/>"#,
    r#"<Metadata Code=""/>"#,
    r#"<Metadata Code="  other &amp; &quot;текст&quot;  "/>"#,
  ] {
    let metadata: Metadata<T> = quick_xml::de::from_str(xml).unwrap();
    let encoded = quick_xml::se::to_string(&metadata).unwrap();
    let input: Metadata<String> = quick_xml::de::from_str(xml).unwrap();
    let output: Metadata<String> = quick_xml::de::from_str(&encoded).unwrap();
    assert_eq!(output, input);
  }
}

#[test]
fn response_metadata_codes_round_trip() {
  assert_xml_codes(&Align::Center, "1");
  assert_xml_codes(&BaseClassID::Structure, "STRUCTURE");
  assert_xml_codes(&ColumnBase::String, "STRING");
  assert_xml_codes(&ControlType::Gridcol, "GRIDCOL");
  assert_xml_codes(&Direction::InOut, "B");
  assert_xml_codes(&Invisible::Connection, "1");
  assert_xml_codes(&Logging::D, "D");
  assert_xml_codes(&MethodType::Print, "P");
  assert_xml_codes(&ReferenceType::TableOf, "T");
}

#[test]
fn response_metadata_exposes_known_and_unknown_codes() {
  assert_eq!(Logging::from("1"), Logging::Yes);
  assert_eq!(Logging::from(String::from("0")), Logging::No);
  assert!(!Logging::D.is_unknown());
  assert_eq!(Logging::D.as_str(), "D");

  let logging = Logging::from("10");
  assert_eq!(logging, Logging::Unknown("10".into()));
  assert_eq!(Logging::from(String::from("10")), logging);
  assert!(logging.is_unknown());
  assert_eq!(logging.as_str(), "10");
}
