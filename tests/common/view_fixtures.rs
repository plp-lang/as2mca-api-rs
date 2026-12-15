use crate::dual_backend::Command;

const VIEWS: &str = r#"<Response><Views>
  <View ID="413" Name="Default list" ShortName="VW_LIST" IsDefault="1" Properties=""
    Distance="0" ObjectRights="0" ToPrinter="0" ToFile="1" SourceID="79"/>
  <View ID="414" Name="Alternate list" ShortName="VW_ALTERNATE" IsDefault="0" Properties=""
    Distance="0" ObjectRights="0" ToPrinter="0" ToFile="0"/>
</Views></Response>"#;

const COLUMNS: &str = r#"<Response><Columns>
  <Column Name="Name" Width="115" Align="0" Position="1" Qual="NAME" Alias="C_1"
    Base="STRING" IsSizeable="1" IsInvisible="0" AbilityPerformOperation="false"
    IsEditable="0" Logging="D"/>
</Columns></Response>"#;

pub const fn view_metadata<'a>(class_attributes: &'a [(&str, &str)]) -> [Command<'a>; 3] {
  [
    Command::new("ClassViewsGet", class_attributes, VIEWS),
    Command::new("ViewColumnsGet", &[("ViewID", "413")], COLUMNS),
    Command::new(
      "ViewColumnsGet",
      &[("ViewID", "414")],
      "<Response><Columns/></Response>",
    ),
  ]
}

#[test]
fn populated_columns_retain_optional_flags() {
  use as2mca_api::responses::{Logging, Response, ResponseBody};

  let response: Response = quick_xml::de::from_str(COLUMNS).unwrap();
  let ResponseBody::Columns(columns) = response.body else {
    panic!("expected Columns");
  };
  let column = columns.body.first().unwrap();
  assert_eq!(column.is_editable, Some(false));
  assert_eq!(column.logging, Some(Logging::D));
  assert_eq!(column.target_class_id, None);
}

pub const fn user_view_data() -> [Command<'static>; 2] {
  [
    Command::new("ClassViewsGet", &[("ClassID", "USER")], VIEWS),
    Command::new(
      "ViewDataGetCancelable",
      &[
        ("ViewShortName", "VW_LIST"),
        ("ClassID", "USER"),
        ("Hint", "FIRST_ROWS"),
        ("AllowTimestampMilliseconds", "true"),
        ("RowsLimit", "10"),
      ],
      r#"<Response><ViewData><Row><RowItem ColumnName="C_1" Value="Example user"/></Row></ViewData></Response>"#,
    ),
  ]
}
