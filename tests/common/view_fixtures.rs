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

pub const fn document_view_data_with_filters() -> [Command<'static>; 4] {
  const FILTER_COLUMNS: &str = r#"<Response><Columns>
    <Column Name="Amount" Width="100" Align="0" Position="1" Qual="AMOUNT" Alias="C_1"
      Base="NUMBER" IsSizeable="1" IsInvisible="0" AbilityPerformOperation="false"/>
    <Column Name="Date" Width="100" Align="0" Position="2" Qual="DOC_DATE" Alias="C_2"
      Base="DATE" IsSizeable="1" IsInvisible="0" AbilityPerformOperation="false"/>
  </Columns></Response>"#;
  [
    Command::new("ClassViewsGet", &[("ClassID", "DOCUMENT")], VIEWS),
    Command::new("ViewColumnsGet", &[("ViewID", "413")], COLUMNS),
    Command::new("ViewColumnsGet", &[("ViewID", "414")], FILTER_COLUMNS),
    Command::new(
      "ViewDataGetCancelable",
      &[
        ("ViewShortName", "VW_ALTERNATE"),
        ("ClassID", "DOCUMENT"),
        ("Hint", "FIRST_ROWS"),
        ("AllowTimestampMilliseconds", "true"),
        ("RowsLimit", "10"),
      ],
      r#"<Response><ViewData><Row><RowItem ColumnName="C_1" Value="1.25"/></Row></ViewData></Response>"#,
    )
    .with_children(
      r#"<UserFilter><AND>
        <RoundFilter ColumnName="C_1" Operator="&gt;=" Value="0" Precision="2"/>
        <OR><DateFilter ColumnName="C_2" Operator="&gt;=" Value="2000-01-01" Format="YYYY-MM-DD"/></OR>
      </AND></UserFilter>"#,
    ),
  ]
}

pub const fn sum_columns(command: &'static str) -> [Command<'static>; 4] {
  const ROWS: &str = r#"<Response><Rows><Row><RowItem ColumnName="C_2" Value="2026-01-01"/>
    <RowItem ColumnName="TOTAL" Value="10.50"/></Row></Rows></Response>"#;
  let [views, first_columns, second_columns, _] = document_view_data_with_filters();
  [
    views,
    first_columns,
    second_columns,
    Command::new(
      command,
      &[
        ("ViewShortName", "VW_ALTERNATE"),
        ("ClassID", "DOCUMENT"),
        ("GroupBy", "C_2"),
        ("UseArchiveView", "false"),
        ("AllowTimestampMilliseconds", "true"),
      ],
      ROWS,
    )
    .with_children(
      r#"<SumColumns><SumColumn NameInView="C_1" NameInSelect="TOTAL" Precision="2"/></SumColumns>
        <GroupColumns><GroupColumn NameInView="C_2" NameInSelect="C_2"/></GroupColumns>"#,
    ),
  ]
}
