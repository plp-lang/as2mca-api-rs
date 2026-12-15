use std::collections::BTreeMap;

use quick_xml::{Reader, XmlVersion, escape::resolve_predefined_entity, events::Event};

#[derive(Debug, PartialEq, Eq)]
pub struct Element {
  pub name: String,
  pub attributes: BTreeMap<String, String>,
  pub children: Vec<Node>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Node {
  Element(Element),
  Text(String),
}

pub fn parse_xml(body: &[u8]) -> Result<Element, &'static str> {
  let mut reader = Reader::from_reader(body);
  reader.config_mut().expand_empty_elements = true;
  reader.config_mut().check_comments = true;
  let mut version = XmlVersion::Implicit1_0;
  let mut stack: Vec<(Element, bool)> = Vec::new();
  let mut root = None;

  loop {
    match reader.read_event().map_err(|_| "invalid XML event")? {
      Event::Decl(decl) if version == XmlVersion::Implicit1_0 && stack.is_empty() && root.is_none() => {
        version = decl.xml_version().map_err(|_| "invalid XML declaration")?;
      }
      Event::Start(start) => {
        let name = start.name().as_ref().to_owned();
        let attributes: BTreeMap<_, _> = start
          .attributes()
          .map(|attribute| {
            let attribute = attribute.map_err(|_| "invalid XML attribute")?;
            let value = attribute
              .normalized_value(version)
              .map_err(|_| "invalid XML attribute value")?;
            Ok((attribute.key.as_ref().to_owned(), value.into_owned()))
          })
          .collect::<Result<_, &'static str>>()?;
        let preserve_space = match attributes.get("xml:space").map(String::as_str) {
          Some("preserve") => true,
          Some("default") => false,
          _ => stack.last().is_some_and(|(_, preserve_space)| *preserve_space),
        };
        stack.push((
          Element {
            name,
            attributes,
            children: Vec::new(),
          },
          preserve_space,
        ));
      }
      Event::End(_) => {
        let (mut element, preserve_space) = stack.pop().ok_or("unexpected XML end tag")?;
        let has_children = element.children.iter().any(|node| matches!(node, Node::Element(_)));
        let has_text = element
          .children
          .iter()
          .any(|node| matches!(node, Node::Text(text) if !is_xml_whitespace(text)));
        if !preserve_space && has_children && !has_text {
          element.children.retain(|node| matches!(node, Node::Element(_)));
        }
        if let Some((parent, _)) = stack.last_mut() {
          parent.children.push(Node::Element(element));
        } else if root.replace(element).is_some() {
          return Err("multiple XML root elements");
        }
      }
      Event::Text(text) => {
        let text = text.xml_content(version);
        if let Some((element, _)) = stack.last_mut() {
          append_text(element, &text);
        } else if !is_xml_whitespace(&text) {
          return Err("text outside the XML root element");
        }
      }
      Event::CData(data) => {
        let (element, _) = stack.last_mut().ok_or("CDATA outside the XML root element")?;
        append_text(element, &data.xml_content(version));
      }
      Event::GeneralRef(reference) => {
        let (element, _) = stack.last_mut().ok_or("reference outside the XML root element")?;
        if let Some(character) = reference
          .resolve_char_ref()
          .map_err(|_| "invalid XML character reference")?
        {
          append_text(element, character.encode_utf8(&mut [0; 4]));
        } else {
          append_text(
            element,
            resolve_predefined_entity(reference.as_ref()).ok_or("unknown XML entity")?,
          );
        }
      }
      Event::Comment(_) | Event::PI(_) => {}
      Event::Eof if stack.is_empty() => return root.ok_or("missing XML root element"),
      _ => return Err("unexpected XML event"),
    }
  }
}

fn append_text(element: &mut Element, text: &str) {
  if text.is_empty() {
    return;
  }
  if let Some(Node::Text(previous)) = element.children.last_mut() {
    previous.push_str(text);
  } else {
    element.children.push(Node::Text(text.to_owned()));
  }
}

fn is_xml_whitespace(text: &str) -> bool {
  text.trim_matches([' ', '\t', '\r', '\n']).is_empty()
}

pub fn assert_xml_eq(actual: &str, expected: &str) {
  assert_eq!(
    parse_xml(actual.as_bytes()).unwrap_or_else(|error| panic!("invalid actual XML: {error}: {actual}")),
    parse_xml(expected.as_bytes()).unwrap_or_else(|error| panic!("invalid expected XML: {error}: {expected}")),
  );
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn compares_xml_structure_and_decoded_values() {
    assert_xml_eq(
      r#"<Root B="A &amp; B" A="1"><Child/>A &amp; B</Root>"#,
      "<Root A='1' B='A &#38; B'><Child></Child><![CDATA[A & B]]></Root>",
    );
  }

  #[test]
  fn distinguishes_element_names_attribute_sets_and_child_order() {
    let expected = parse_xml(b"<Root><Child/><Second/></Root>").unwrap();
    for xml in [
      "<Root><Other/><Second/></Root>",
      "<Root><Child extra='1'/><Second/></Root>",
      "<Root><Second/><Child/></Root>",
      "<Root><Child/><Second/>text</Root>",
    ] {
      assert_ne!(parse_xml(xml.as_bytes()).unwrap(), expected);
    }
  }

  #[test]
  fn ignores_indentation_but_checks_whitespace_values() {
    assert_xml_eq("<Root>\n  <Child/>\n</Root>", "<Root><Child/></Root>");
    assert_ne!(parse_xml(b"<Child> </Child>").unwrap(), parse_xml(b"<Child/>").unwrap());
  }

  #[test]
  fn xml_space_preserves_whitespace_and_can_be_reset_in_descendants() {
    for (actual, expected) in [
      (
        "<Command xml:space='preserve'><Child/> </Command>",
        "<Command xml:space='preserve'><Child/></Command>",
      ),
      (
        "<Root xml:space='preserve'><Command><Child/> </Command></Root>",
        "<Root xml:space='preserve'><Command><Child/></Command></Root>",
      ),
    ] {
      assert_ne!(
        parse_xml(actual.as_bytes()).unwrap(),
        parse_xml(expected.as_bytes()).unwrap()
      );
    }
    assert_xml_eq(
      "<Root xml:space='preserve'><Command xml:space='default'><Child/> </Command></Root>",
      "<Root xml:space='preserve'><Command xml:space='default'><Child/></Command></Root>",
    );
  }

  #[test]
  fn ignores_valid_comments_but_rejects_malformed_comments() {
    assert_xml_eq("<Root><!-- valid-comment --><Child/></Root>", "<Root><Child/></Root>");
    assert!(parse_xml(b"<Root><!-- invalid--comment --><Child/></Root>").is_err());
  }
}
