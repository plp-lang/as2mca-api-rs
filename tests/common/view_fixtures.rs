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
  <Column Name="Description" Width="115" Align="0" Position="2" Qual="DESCRIPTION" Alias="C_2"
    Base="STRING" IsSizeable="1" IsInvisible="0" AbilityPerformOperation="false" Logging="10"/>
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

#[test]
fn columns_preserve_unknown_logging_and_distinguish_empty_from_missing() {
  use as2mca_api::responses::{Logging, Response, ResponseBody};

  for (xml, expected) in [
    (COLUMNS.to_owned(), Some(Logging::Unknown("10".into()))),
    (
      COLUMNS.replace(r#"Logging="10""#, r#"Logging="""#),
      Some(Logging::Unknown(String::new())),
    ),
    (COLUMNS.replace(r#" Logging="10""#, ""), None),
  ] {
    let response: Response = quick_xml::de::from_str(&xml).unwrap();
    let ResponseBody::Columns(columns) = response.body else {
      panic!("expected Columns");
    };
    assert_eq!(columns.body[1].logging, expected);
  }
}

pub const fn user_view_data(cancelable: bool) -> [Command<'static>; 2] {
  let (command, response) = if cancelable {
    (
      "ViewDataGetCancelable",
      r#"<Response><ViewData><Row><RowItem ColumnName="C_1" Value="Example user"/></Row></ViewData></Response>"#,
    )
  } else {
    (
      "ViewDataGet",
      r#"<Response><Rows><Row><RowItem ColumnName="C_1" Value="Example user"/></Row></Rows></Response>"#,
    )
  };
  user_view_data_response(command, response)
}

const fn user_view_data_response(command: &'static str, response: &'static str) -> [Command<'static>; 2] {
  [
    Command::new("ClassViewsGet", &[("ClassID", "USER")], VIEWS),
    Command::new(
      command,
      &[
        ("ViewShortName", "VW_LIST"),
        ("ClassID", "USER"),
        ("Hint", "FIRST_ROWS"),
        ("AllowTimestampMilliseconds", "true"),
        ("RowsLimit", "10"),
        ("UseArchiveView", "false"),
      ],
      response,
    ),
  ]
}

pub const fn user_view_count(cancelable: bool) -> [Command<'static>; 2] {
  let (command, response) = if cancelable {
    (
      "ViewDataCountGetCancelable",
      r#"<Response><CountCancelable Job="1" NextPingTimeout="1000"/></Response>"#,
    )
  } else {
    ("ViewDataCountGet", r#"<Response><Count Value="1"/></Response>"#)
  };
  [
    Command::new("ClassViewsGet", &[("ClassID", "USER")], VIEWS),
    Command::new(
      command,
      &[
        ("ViewShortName", "VW_LIST"),
        ("ClassID", "USER"),
        ("UseArchiveView", "false"),
      ],
      response,
    ),
  ]
}

pub const fn user_view_job(delete: bool) -> [Command<'static>; 3] {
  let [views, start] = user_view_data_response(
    "ViewDataGetCancelable",
    r#"<Response><ViewData Job="1" NextPingTimeout="1"/></Response>"#,
  );
  let follow_up = if delete {
    Command::new("ViewDataJobDelete", &[("Job", "1")], crate::dual_backend::DONE_RESPONSE)
  } else {
    Command::new(
      "ViewDataJobPing",
      &[("Job", "1")],
      r#"<Response><ViewData><Row><RowItem ColumnName="C_1" Value="User"/></Row></ViewData></Response>"#,
    )
  };
  [views, start, follow_up]
}

pub fn user_view_count_contract(cancelable: bool) -> Vec<Command<'static>> {
  let mut commands = Vec::from(user_view_count(cancelable));
  if cancelable {
    commands.push(Command::new(
      "ViewDataCountJobPing",
      &[("Job", "1")],
      r#"<Response><CountCancelable Value="0"/></Response>"#,
    ));
  }
  commands
}

pub const fn column_statistics_job() -> [Command<'static>; 6] {
  let [views, first_columns, second_columns, sample, _] = column_statistics(false);
  [
    views,
    first_columns,
    second_columns,
    sample,
    Command::new(
      "ViewDataStatisticsOnColumnGetCancelable",
      &[
        ("ViewShortName", "VW_ALTERNATE"),
        ("ClassID", "DOCUMENT"),
        ("ColumnName", "C_1"),
      ],
      r#"<Response><StatisticsOnColumnCancelable Job="1" NextPingTimeout="1"/></Response>"#,
    )
    .with_children(r#"<ObjectFilter ObjectID="123"/>"#),
    Command::new(
      "ViewDataStatisticsOnColumnJobPing",
      &[("Job", "1")],
      r#"<Response><StatisticsOnColumnCancelable Average="1.25" Minimum="1.25" Maximum="1.25" Sum="1.25" Count="1"/></Response>"#,
    ),
  ]
}

pub const fn document_view_data_with_filters() -> [Command<'static>; 5] {
  const FILTER_COLUMNS: &str = r#"<Response><Columns>
    <Column Name="Amount" Width="100" Align="0" Position="1" Qual="AMOUNT" Alias="C_NUM"
      Base="NUMBER" IsSizeable="1" IsInvisible="0" AbilityPerformOperation="false"/>
    <Column Name="Date" Width="100" Align="0" Position="2" Qual="DOC_DATE" Alias="C_DATE"
      Base="DATE" IsSizeable="1" IsInvisible="0" AbilityPerformOperation="false"/>
  </Columns></Response>"#;
  [
    Command::new("ClassViewsGet", &[("ClassID", "DOCUMENT")], VIEWS),
    Command::new("ViewColumnsGet", &[("ViewID", "413")], COLUMNS),
    Command::new("ViewColumnsGet", &[("ViewID", "414")], FILTER_COLUMNS),
    Command::new(
      "ViewDataGet",
      &[
        ("ViewShortName", "VW_ALTERNATE"),
        ("ClassID", "DOCUMENT"),
        ("Hint", "FIRST_ROWS"),
        ("AllowTimestampMilliseconds", "true"),
        ("RowsLimit", "1"),
        ("UseArchiveView", "false"),
      ],
      r#"<Response><Rows><Row><RowItem ColumnName="ID" Value="123"/>
        <RowItem ColumnName="C_2" Value="01/01/2026 00:00:00"/>
        <RowItem ColumnName="C_1" Value="1.25"/></Row></Rows></Response>"#,
    ),
    Command::new(
      "ViewDataGetCancelable",
      &[
        ("ViewShortName", "VW_ALTERNATE"),
        ("ClassID", "DOCUMENT"),
        ("Hint", "FIRST_ROWS"),
        ("AllowTimestampMilliseconds", "true"),
        ("RowsLimit", "1"),
      ],
      r#"<Response><ViewData><Row><RowItem ColumnName="C_1" Value="1.25"/></Row></ViewData></Response>"#,
    )
    .with_children(
      r#"<ObjectFilter ObjectID="123"/><UserFilter><AND>
        <RoundFilter ColumnName="C_1" Operator="&gt;=" Value="0" Precision="2"/>
         <OR><DateFilter ColumnName="C_2" Operator="&gt;=" Value="01/01/2000 00:00:00" Format="DD/MM/YYYY HH24:MI:SS"/></OR>
      </AND></UserFilter>"#,
    ),
  ]
}

const FULL_STATISTICS: &str =
  r#"<Response><StatisticsOnColumn Average="1.25" Minimum="1.25" Maximum="1.25" Sum="1.25" Count="1"/></Response>"#;
const COUNT_ONLY_STATISTICS: &str = r#"<Response><StatisticsOnColumn Count="0"/></Response>"#;

#[test]
fn column_statistics_decodes_present_and_omitted_attributes() {
  use as2mca_api::responses::StatisticsOnColumn;

  #[derive(serde::Deserialize)]
  struct Response {
    #[serde(rename = "StatisticsOnColumn")]
    statistics: StatisticsOnColumn,
  }

  for (xml, present) in [(FULL_STATISTICS, true), (COUNT_ONLY_STATISTICS, false)] {
    let Response { statistics } = quick_xml::de::from_str(xml).unwrap();
    let StatisticsOnColumn {
      average,
      minimum,
      maximum,
      sum,
      count,
    } = statistics;

    assert_eq!(
      [average, minimum, maximum, sum, count].map(|value| value.is_some()),
      [present, present, present, present, true]
    );
  }
}

pub const fn column_statistics(filtered: bool) -> [Command<'static>; 5] {
  let [views, first_columns, second_columns, sample, _] = document_view_data_with_filters();
  let command = if filtered {
    Command::new(
      "ViewDataStatisticsOnColumnGet",
      &[
        ("ViewShortName", "VW_ALTERNATE"),
        ("ClassID", "DOCUMENT"),
        ("ColumnName", "C_1"),
        ("Precision", "2"),
        ("UseArchiveView", "false"),
      ],
      COUNT_ONLY_STATISTICS,
    )
    .with_children(
      r#"<ObjectFilter ObjectID="123"/><UserFilter><AND>
        <RoundFilter ColumnName="C_1" Operator="&gt;=" Value="0" Precision="2"/>
      </AND></UserFilter>"#,
    )
  } else {
    Command::new(
      "ViewDataStatisticsOnColumnGet",
      &[
        ("ViewShortName", "VW_ALTERNATE"),
        ("ClassID", "DOCUMENT"),
        ("ColumnName", "C_1"),
      ],
      FULL_STATISTICS,
    )
    .with_children(r#"<ObjectFilter ObjectID="123"/>"#)
  };
  [views, first_columns, second_columns, sample, command]
}

pub fn sum_columns(command: &'static str, response: &str) -> [Command<'static>; 2] {
  const ROWS: &str = r#"<Response><Rows><Row><RowItem ColumnName="C_8" Value="Example group"/>
    <RowItem ColumnName="TOTAL_C_6" Value="1.25"/><RowItem ColumnName="TOTAL_C_7" Value="2.50"/>
  </Row></Rows></Response>"#;
  const VIEW_DATA: &str = r#"<Response><ViewData><Row><RowItem ColumnName="C_8" Value="Example group"/>
    <RowItem ColumnName="TOTAL_C_6" Value="1.25"/><RowItem ColumnName="TOTAL_C_7" Value="2.50"/>
  </Row></ViewData></Response>"#;
  [
    Command::new(
      "ViewDataGet",
      &[
        ("ViewShortName", "VW_CRIT_DEPN_PLPLUS"),
        ("ClassID", "DEPOSIT_PRIV"),
        ("Hint", "FIRST_ROWS"),
        ("AllowTimestampMilliseconds", "true"),
        ("RowsLimit", "1"),
        ("UseArchiveView", "false"),
      ],
      r#"<Response><Rows><Row><RowItem ColumnName="ID" Value="123"/>
        <RowItem ColumnName="C_6" Value="1.25"/><RowItem ColumnName="C_7" Value="2.50"/>
        <RowItem ColumnName="C_8" Value="Example group"/></Row></Rows></Response>"#,
    ),
    Command::new(
      command,
      &[
        ("ViewShortName", "VW_CRIT_DEPN_PLPLUS"),
        ("ClassID", "DEPOSIT_PRIV"),
        ("GroupBy", "C_8"),
        ("UseArchiveView", "false"),
        ("AllowTimestampMilliseconds", "true"),
      ],
      match response {
        "Rows" => ROWS,
        "ViewData" => VIEW_DATA,
        "pending" => r#"<Response><ViewData Job="1" NextPingTimeout="1"/></Response>"#,
        _ => unreachable!("unexpected sum response fixture"),
      },
    )
    .with_children(
      r#"<Filter SessionID="0123456789abcdef0123456789abcdef"><ObjectFilter ObjectID="123"/></Filter>
        <SumColumns>
          <SumColumn NameInView="C_6" NameInSelect="TOTAL_C_6" Precision="2"/>
          <SumColumn NameInView="C_7" NameInSelect="TOTAL_C_7" Precision="2"/>
        </SumColumns>
        <GroupColumns><GroupColumn NameInView="C_8" NameInSelect="C_8"/></GroupColumns>"#,
    ),
  ]
}

pub fn referencing_filter_commands() -> Vec<Command<'static>> {
  const VIEW: &[(&str, &str)] = &[("ViewShortName", "VW_LIST"), ("ClassID", "ACCOUNT")];
  const FILTER: &str =
    r#"<ReferencingFilter ReferencingObjectID="0"><ReferencingColumn Name="C_1"/></ReferencingFilter>"#;
  const SUM_FILTER: &str = concat!(
    r#"<Filter><ReferencingFilter ReferencingObjectID="0"><ReferencingColumn Name="C_1"/></ReferencingFilter></Filter>"#,
    r#"<SumColumns><SumColumn NameInView="C_2" NameInSelect="TOTAL"/></SumColumns>"#,
  );
  const ROW_ATTRIBUTES: &[(&str, &str)] = &[
    ("ViewShortName", "VW_LIST"),
    ("ClassID", "ACCOUNT"),
    ("Hint", "FIRST_ROWS"),
    ("AllowTimestampMilliseconds", "true"),
    ("RowsLimit", "10"),
  ];
  const STAT_ATTRIBUTES: &[(&str, &str)] = &[
    ("ViewShortName", "VW_LIST"),
    ("ClassID", "ACCOUNT"),
    ("ColumnName", "C_2"),
  ];
  const ACCOUNT_COLUMNS: &str = r#"<Response><Columns>
    <Column Name="Creator" Width="100" Align="0" Position="1" Qual="USER_OP" Alias="C_1"
      Base="REFERENCE" IsSizeable="1" IsInvisible="0" AbilityPerformOperation="false"/>
    <Column Name="Amount" Width="100" Align="0" Position="2" Qual="AMOUNT" Alias="C_2"
      Base="NUMBER" IsSizeable="1" IsInvisible="0" AbilityPerformOperation="false"/>
  </Columns></Response>"#;
  vec![
    Command::new("ClassViewsGet", &[("ClassID", "ACCOUNT")], VIEWS),
    Command::new("ViewColumnsGet", &[("ViewID", "413")], ACCOUNT_COLUMNS),
    Command::new("ViewDataGet", ROW_ATTRIBUTES, "<Response><Rows/></Response>").with_children(FILTER),
    Command::new(
      "ViewDataGetCancelable",
      ROW_ATTRIBUTES,
      "<Response><ViewData/></Response>",
    )
    .with_children(FILTER),
    Command::new("ViewDataCountGet", VIEW, r#"<Response><Count Value="0"/></Response>"#).with_children(FILTER),
    Command::new(
      "ViewDataCountGetCancelable",
      VIEW,
      r#"<Response><CountCancelable Value="0"/></Response>"#,
    )
    .with_children(FILTER),
    Command::new("ViewDataStatisticsOnColumnGet", STAT_ATTRIBUTES, COUNT_ONLY_STATISTICS).with_children(FILTER),
    Command::new(
      "ViewDataStatisticsOnColumnGetCancelable",
      STAT_ATTRIBUTES,
      r#"<Response><StatisticsOnColumnCancelable Count="0"/></Response>"#,
    )
    .with_children(FILTER),
    Command::new("ViewDataSumColumnsGet", VIEW, "<Response><Rows/></Response>").with_children(SUM_FILTER),
    Command::new(
      "ViewDataSumColumnsGetCancelable",
      VIEW,
      "<Response><ViewData/></Response>",
    )
    .with_children(SUM_FILTER),
  ]
}
