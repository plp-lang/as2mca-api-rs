use std::collections::BTreeMap;

use as2mca_api::client::Client;
use quick_xml::events::BytesStart;
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE};
use wiremock::{
  Mock, MockBuilder, MockServer, Request, ResponseTemplate,
  matchers::{header, method, path},
};

#[path = "xml.rs"]
pub mod xml;

use xml::{Element, Node, parse_xml};

const XML_CONTENT_TYPE: &str = "text/xml; charset=utf-8";
pub const MOCK_USERNAME: &str = "wiremock";
pub const MOCK_PASSWORD: &str = "wiremock";
pub const SET_SESSION_COOKIE: &str = "JSESSIONID=mock-http-session; Path=/platform2mca/; HttpOnly";
pub const DONE_RESPONSE: &str = "<Response><Done/></Response>";

pub async fn mock_client() -> (MockServer, Client) {
  let server = MockServer::builder().start().await;
  let client = Client::new(format!("{}/platform2mca", server.uri())).unwrap();
  (server, client)
}

pub async fn verify_requests(server: &MockServer, count: usize) {
  server.verify().await;
  assert_eq!(
    server.received_requests().await.unwrap().len(),
    count,
    "unexpected total request count"
  );
}

pub fn auth_request() -> MockBuilder {
  Mock::given(method("GET"))
    .and(path("/platform2mca/authbasic"))
    .and(header(AUTHORIZATION, "Basic d2lyZW1vY2s6d2lyZW1vY2s="))
}

pub fn xml_response(body: &str) -> ResponseTemplate {
  ResponseTemplate::new(200).set_body_raw(body.to_owned(), XML_CONTENT_TYPE)
}

pub fn api_request(command: &'static str, attributes: &[(&str, &str)]) -> MockBuilder {
  api_request_with_children(command, attributes, "")
}

pub fn api_request_with_children(command: &str, attributes: &[(&str, &str)], children: &str) -> MockBuilder {
  let expected = expected_request(command, attributes, children);
  Mock::given(method("POST"))
    .and(path("/platform2mca/api"))
    .and(|request: &Request| request.headers.get_all(CONTENT_TYPE).iter().eq([XML_CONTENT_TYPE]))
    .and(move |request: &Request| matches_xml_request(&request.body, &expected))
}

fn expected_request(command: &str, attributes: &[(&str, &str)], children: &str) -> Element {
  let start = BytesStart::new(command).with_attributes(attributes.iter().copied());
  let xml = format!("<{}>{children}</{command}>", start.as_ref());
  let command = parse_xml(xml.as_bytes()).unwrap_or_else(|error| panic!("invalid command fixture: {error}"));
  Element {
    name: "Request".to_owned(),
    attributes: BTreeMap::new(),
    children: vec![Node::Element(command)],
  }
}

fn matches_xml_request(body: &[u8], expected: &Element) -> bool {
  parse_xml(body).is_ok_and(|actual| actual == *expected)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn request_matcher_checks_envelope_and_command_content() {
    let expected = expected_request("Command", &[("B", "A & B"), ("A", "1")], "");
    let matches = |body: &str| matches_xml_request(body.as_bytes(), &expected);
    assert!(matches(r#"<Request><Command A="1" B="A &amp; B"/></Request>"#));
    assert!(!matches(r#"<Other><Command A="1" B="A &amp; B"/></Other>"#));
    assert!(!matches(
      r#"<Request extra="1"><Command A="1" B="A &amp; B"/></Request>"#
    ));
    assert!(!matches(r#"<Request><Command A="1" B="A &amp; B"/><Extra/></Request>"#));
    assert!(!matches(
      r#"<Request><Command A="1" B="A &amp; B"><Extra/></Command></Request>"#
    ));
    assert!(!matches(r#"<Request><Command A="1" A="1" B="A &amp; B"/></Request>"#));
  }

  #[test]
  fn request_matcher_requires_expected_nested_elements_and_values() {
    let expected = expected_request("Command", &[], r#"<Child Attr="A &amp; B"/>"#);
    let matches = |body: &str| matches_xml_request(body.as_bytes(), &expected);
    assert!(matches(
      "<Request><Command><Child Attr='A &#38; B'></Child></Command></Request>"
    ));
    assert!(!matches(
      "<Request><Command><Other Attr='A &#38; B'/></Command></Request>"
    ));
    assert!(!matches(
      "<Request><Command><Child Attr='different'/></Command></Request>"
    ));
  }

  #[test]
  fn request_matcher_applies_command_xml_space_to_expected_children() {
    let expected = expected_request("Command", &[("xml:space", "preserve")], "<Child/> ");
    assert!(matches_xml_request(
      b"<Request><Command xml:space='preserve'><Child/> </Command></Request>",
      &expected
    ));
    assert!(!matches_xml_request(
      b"<Request><Command xml:space='preserve'><Child/></Command></Request>",
      &expected
    ));
  }
}
