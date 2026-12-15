use crate::dual_backend::Command;

const SCRIPT: &str = r#"<Response><ClientScript Text="select();"/></Response>"#;
const PARAMETERS: &str = r#"<Response><MethodParameters>
  <MethodParameter ShortName="ACCOUNT" ClassID="AC_FIN" Position="1" ReferenceType="R"
    Direction="I" ViewID="53" DefaultValue="default account"/>
</MethodParameters></Response>"#;

pub const COMMANDS: [Command<'_>; 9] = [
  Command::new(
    "ClassMethodsGet",
    &[("ClassID", "AC_FIN")],
    r#"<Response><Methods>
      <Method ID="721" Name="Choose account" ShortName="CHOOSE" Type="O" FormClassID="AC_FIN"
        Properties="" Distance="0" CallableShortName="CHOOSE" FormID="891" ScriptID="select"/>
      <Method ID="722" Name="Report account" ShortName="REPORT" Type="R" FormClassID=""
        Properties="" Distance="0" CallableShortName="REPORT"/>
    </Methods></Response>"#,
  ),
  Command::new("MethodClientScriptGet", &[("MethodID", "721")], SCRIPT),
  Command::new(
    "MethodControlsGet",
    &[("FormID", "891")],
    r#"<Response><Controls>
      <Control ID="39" MethodID="721" Qualifier="ACCOUNT" Control="TEXT" Caption="Account"
        ParentID="" Top="12" Left="2" Height="20" Width="85" TabIndex="1" Position="1" ValidateName="ACCOUNT"/>
    </Controls></Response>"#,
  ),
  Command::new("MethodParametersGet", &[("MethodID", "721")], PARAMETERS),
  Command::new(
    "MethodVariablesGet",
    &[("MethodID", "721")],
    r#"<Response><MethodVariables>
      <MethodVariable ShortName="SELECTION" ClassID="AC_FIN" Position="1" ReferenceType="T"/>
    </MethodVariables></Response>"#,
  ),
  Command::new(
    "MethodClientScriptGet",
    &[("MethodID", "722")],
    r#"<Response><ClientScript Text=""/></Response>"#,
  ),
  Command::new(
    "MethodControlsGet",
    &[("FormID", "722")],
    "<Response><Controls/></Response>",
  ),
  Command::new(
    "MethodParametersGet",
    &[("MethodID", "722")],
    "<Response><MethodParameters/></Response>",
  ),
  Command::new(
    "MethodVariablesGet",
    &[("MethodID", "722")],
    "<Response><MethodVariables/></Response>",
  ),
];

#[test]
fn populated_method_responses_retain_script_and_optional_parameter_fields() {
  use as2mca_api::responses::{Direction, Response, ResponseBody};

  let script: Response = quick_xml::de::from_str(SCRIPT).unwrap();
  let ResponseBody::ClientScript(script) = script.body else {
    panic!("expected ClientScript");
  };
  assert_eq!(script.text, "select();");

  let parameters: Response = quick_xml::de::from_str(PARAMETERS).unwrap();
  let ResponseBody::MethodParameters(parameters) = parameters.body else {
    panic!("expected MethodParameters");
  };
  let parameter = parameters.parameters.first().unwrap();
  assert_eq!(parameter.direction, Direction::In);
  assert_eq!(parameter.view_id, Some(53));
  assert_eq!(parameter.default_value.as_deref(), Some("default account"));
}
