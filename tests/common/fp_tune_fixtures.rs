use crate::dual_backend::{Command, DONE_RESPONSE};

pub const CLASS_ID: &str = "FP_TUNE";
pub const VIEW_SHORT_NAME: &str = "VW_CRIT_FP_TUNE_ALL";
pub const CREATE_METHOD: &str = "NEW#AUTO";
pub const DELETE_METHOD: &str = "DELETE#AUTO";

// These are the create form's input controls from the FP_TUNE example in README.md.
pub const fn validations(code: &str) -> [(&'static str, i64, &str); 5] {
  [
    ("%PARAM%.P_CODE", 17_007_818, code),
    ("%PARAM%.P_NAME", 17_007_820, code),
    ("%PARAM%.P_GROUP_ID", 17_007_839, code),
    ("%VAR%.V_VAL_TYPE.0", 17_007_844, "4"),
    ("%VAR%.V_VAL_BOOL.0", 17_007_835, "1"),
  ]
}

const CREATE_PREFIX: [Command<'_>; 5] = [
  Command::new(
    "ClassViewsGet",
    &[("ClassID", CLASS_ID)],
    r#"<Response><Views>
      <View ID="281" Name="Settings" ShortName="VW_CRIT_FP_TUNE_ALL" IsDefault="1"
        Properties="" Distance="0" ObjectRights="0" ToPrinter="0" ToFile="0"/>
    </Views></Response>"#,
  ),
  Command::new(
    "ClassMethodsGet",
    &[("ClassID", CLASS_ID)],
    r#"<Response><Methods>
      <Method ID="722" Name="Create" ShortName="NEW#AUTO" CallableShortName="NEW#AUTO"
        Type="C" FormClassID="FP_TUNE" FormID="911" Properties="" Distance="0"/>
      <Method ID="733" Name="Delete" ShortName="DELETE#AUTO" CallableShortName="DELETE#AUTO"
        Type="Y" FormClassID="FP_TUNE" Properties="" Distance="0"/>
    </Methods></Response>"#,
  ),
  Command::new(
    "MethodControlsGet",
    &[("FormID", "911")],
    "<Response><Controls/></Response>",
  ),
  Command::new(
    "MethodBegin",
    &[("MethodID", "722")],
    r#"<Response><MethodFrame FrameID="72"/></Response>"#,
  ),
  Command::new(
    "MethodValidateDefault",
    &[
      ("MethodID", "722"),
      ("ClassID", CLASS_ID),
      ("ObjectID", ""),
      ("Info", ""),
      ("DebugLevel", "0"),
      ("DoCommit", "true"),
      ("GetDebugText", "false"),
      ("OptimizedGridUpdates", "false"),
      ("IsCalledFromAnotherMethod", "false"),
      ("ReadOnly", "false"),
    ],
    r#"<Response><Validate><ControlsStates>
      <ControlState ID="91" Value=""/>
      <ControlState ID="92" Value="1"/>
    </ControlsStates></Validate></Response>"#,
  ),
];

const CREATE_EXECUTE: Command<'_> = Command::new(
  "MethodExecute",
  &[
    ("MethodID", "722"),
    ("DoCommit", "true"),
    ("OptimizedGridUpdates", "false"),
  ],
  r#"<Response><Result Value="62271"/></Response>"#,
)
.with_children("<ControlsStates/><PLPCallParameters/>");

const END_CREATE: Command<'_> = Command::new("MethodEnd", &[("FrameID", "72")], "<Response><MethodFrame/></Response>");
const LOCK: Command<'_> = Command::new("ObjectsLock", &[], "<Response><LockResult/></Response>")
  .with_children(r#"<Object ID="62271" ClassID="FP_TUNE"/>"#);
const UNLOCK: Command<'_> = Command::new("ObjectsUnlock", &[("ClearAllLocks", "0")], DONE_RESPONSE);
const OWNERSHIP_QUERY_ATTRIBUTES: &[(&str, &str)] = &[
  ("ViewShortName", VIEW_SHORT_NAME),
  ("ClassID", CLASS_ID),
  ("Hint", "FIRST_ROWS"),
  ("AllowTimestampMilliseconds", "true"),
  ("RowsLimit", "2"),
];

const VERIFY: [Command<'_>; 4] = [
  Command::new(
    "ViewColumnsGet",
    &[("ViewID", "281")],
    r#"<Response><Columns>
      <Column Name="Values" Width="75" Align="0" Position="5" Qual="VALUES" Alias="VALUES"
        Base="COLLECTION" IsSizeable="1" IsInvisible="0" AbilityPerformOperation="false"
        TargetClassID="FP_TUNE_VAL"/>
    </Columns></Response>"#,
  ),
  Command::new(
    "ViewDataCountGetCancelable",
    &[("ViewShortName", VIEW_SHORT_NAME), ("ClassID", CLASS_ID)],
    r#"<Response><CountCancelable Value="1"/></Response>"#,
  )
  .with_children(r#"<ObjectFilter ObjectID="62271"/>"#),
  Command::new(
    "ClassViewsGet",
    &[("ClassID", "FP_TUNE_VAL")],
    r#"<Response><Views>
      <View ID="291" Name="Settings values" ShortName="VW_TUNE_VALUES" IsDefault="1"
        Properties="" Distance="0" ObjectRights="0" ToPrinter="0" ToFile="0"/>
    </Views></Response>"#,
  ),
  Command::new(
    "ViewDataGetCancelable",
    &[
      ("ViewShortName", "VW_TUNE_VALUES"),
      ("ClassID", "FP_TUNE_VAL"),
      ("Hint", "FIRST_ROWS"),
      ("AllowTimestampMilliseconds", "true"),
      ("RowsLimit", "10"),
    ],
    r#"<Response><ViewData><Row><RowItem ColumnName="C_1" Value="Yes"/></Row></ViewData></Response>"#,
  )
  .with_children(r#"<CollectionFilter CollectionID="4098"/>"#),
];

const CLEANUP: [Command<'_>; 4] = [
  Command::new(
    "MethodBegin",
    &[("MethodID", "733")],
    r#"<Response><MethodFrame FrameID="73"/></Response>"#,
  ),
  Command::new(
    "MethodValidateDefault",
    &[
      ("MethodID", "733"),
      ("ClassID", CLASS_ID),
      ("ObjectID", "62271"),
      ("Info", ""),
      ("DebugLevel", "0"),
      ("DoCommit", "true"),
      ("GetDebugText", "false"),
      ("OptimizedGridUpdates", "false"),
      ("IsCalledFromAnotherMethod", "false"),
      ("ReadOnly", "false"),
    ],
    r#"<Response><Validate ObjectID="62271"/></Response>"#,
  ),
  Command::new(
    "MethodExecute",
    &[
      ("MethodID", "733"),
      ("DoCommit", "true"),
      ("OptimizedGridUpdates", "false"),
    ],
    "<Response><Result/></Response>",
  )
  .with_children("<ControlsStates/><PLPCallParameters/>"),
  Command::new("MethodEnd", &[("FrameID", "73")], "<Response><MethodFrame/></Response>"),
];

pub struct Fixture {
  validations: [ValidationFixture; 5],
  owned_row: String,
  code_filter: String,
}

struct ValidationFixture {
  attributes: [(&'static str, &'static str); 6],
  children: String,
}

impl Fixture {
  pub fn new(code: &str) -> Self {
    let escaped_code = quick_xml::escape::escape(code);
    Self {
      validations: validations(code).map(|(info, id, value)| ValidationFixture {
        attributes: [
          ("MethodID", "722"),
          ("Type", "VALIDATE"),
          ("Info", info),
          ("DoCommit", "true"),
          ("GetDebugText", "false"),
          ("OptimizedGridUpdates", "false"),
        ],
        children: format!(
          r#"<ControlsStates><ControlState ID="{id}" Value="{value}"/></ControlsStates><PLPCallParameters/>"#
        ),
      }),
      owned_row: format!(
        r#"<Response><ViewData><Row>
          <RowItem ColumnName="ID" Value="62271"/>
          <RowItem ColumnName="C_2" Value="{escaped_code}"/>
          <RowItem ColumnName="REF5" Value="4098"/>
        </Row></ViewData></Response>"#
      ),
      code_filter: format!(
        r#"<UserFilter><AND><CaseInsensitiveFilter ColumnName="C_2" Operator="=" Value="{escaped_code}"/></AND></UserFilter>"#
      ),
    }
  }

  pub fn commands(&self, verify_rows: bool) -> Vec<Command<'_>> {
    self
      .create_commands()
      .chain([ownership_lookup(&self.owned_row), LOCK])
      .chain(verify_rows.then_some(VERIFY).into_iter().flatten())
      .chain(CLEANUP)
      .chain([UNLOCK])
      .collect()
  }

  pub fn unowned_commands(&self) -> Vec<Command<'_>> {
    self
      .create_commands()
      .chain([
        ownership_lookup(
          r#"<Response><ViewData><Row><RowItem ColumnName="ID" Value="62271"/>
            <RowItem ColumnName="C_2" Value="UNRELATED"/></Row></ViewData></Response>"#,
        ),
        Command::new(
          "ViewDataGetCancelable",
          OWNERSHIP_QUERY_ATTRIBUTES,
          "<Response><ViewData/></Response>",
        )
        .with_children(&self.code_filter),
        UNLOCK,
      ])
      .collect()
  }

  fn create_commands(&self) -> impl Iterator<Item = Command<'_>> {
    CREATE_PREFIX
      .into_iter()
      .chain(self.validations.iter().map(|validation| {
        Command::new(
          "MethodValidate",
          &validation.attributes,
          "<Response><Validate/></Response>",
        )
        .with_children(&validation.children)
      }))
      .chain([CREATE_EXECUTE, END_CREATE])
  }
}

const fn ownership_lookup(response: &str) -> Command<'_> {
  Command::new("ViewDataGetCancelable", OWNERSHIP_QUERY_ATTRIBUTES, response)
    .with_children(r#"<ObjectFilter ObjectID="62271"/>"#)
}
