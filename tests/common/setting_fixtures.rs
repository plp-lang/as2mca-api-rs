use crate::dual_backend::{Command, DONE_RESPONSE};

pub const PROTOCOL_INFO: Command<'static> = Command::new(
  "ProtocolInfoGet",
  &[],
  r#"<Response><ProtocolInfo Version="9.54"/></Response>"#,
);
pub const SERVER_VERSION: Command<'static> = Command::new(
  "SystemServerVersionGet",
  &[],
  r#"<Response><ServerInfo Version="12.2.0.1"/></Response>"#,
);
pub const CONTEXT_INFO: Command<'static> = Command::new(
  "SystemContextInfoGet",
  &[],
  r#"<Response>
    <SystemContextInfo SystemDate="01/02/2026 03:04:05" SystemName="Тестовая система" SystemInfo="Read &amp; write"/>
  </Response>"#,
);

pub const SETTING_WITH_VALUE: &str = r#"<Response><Setting Name="SHOW_SYSTEM_MENU" Value="YES"/></Response>"#;
pub const SETTING_NO_VALUE: &str = r#"<Response><Setting Name="UNKNOWN"/></Response>"#;
pub const SETTING_EMPTY_VALUE: &str = r#"<Response><Setting Name="UNKNOWN" Value=""/></Response>"#;
pub const SETTINGS_NAMED: &str = r#"<Response>
  <Settings>
    <Setting Name="SHOW_SYSTEM_MENU" Value="YES"/>
    <Setting Name="UI_LANGUAGE" Value="ru"/>
    <Setting Name="UI_THEME"/>
  </Settings>
</Response>"#;
pub const SETTINGS_EMPTY: &str = "<Response><Settings/></Response>";

pub const AUTH_URL_RELATIVE: &str = r#"<Response><AuthenticationURL URL="/platform2mca/authbasic"/></Response>"#;
pub const AUTH_URL_EMPTY: &str = r#"<Response><AuthenticationURL URL=""/></Response>"#;

pub const NOVO_TRUE: &str = r#"<Response><NovoAllowedCheckResult Value="true"/></Response>"#;
pub const NOVO_FALSE: &str = r#"<Response><NovoAllowedCheckResult Value="false"/></Response>"#;
pub const NOVO_ONE: &str = r#"<Response><NovoAllowedCheckResult Value="1"/></Response>"#;
pub const NOVO_ZERO: &str = r#"<Response><NovoAllowedCheckResult Value="0"/></Response>"#;
pub const OPTION_TRUE: &str = r#"<Response><OptionInfo Enabled="true"/></Response>"#;
pub const OPTION_FALSE: &str = r#"<Response><OptionInfo Enabled="false"/></Response>"#;
pub const OPTION_ONE: &str = r#"<Response><OptionInfo Enabled="1"/></Response>"#;
pub const OPTION_ZERO: &str = r#"<Response><OptionInfo Enabled="0"/></Response>"#;

pub const INFO_NAME: &str = r#"<Response><SystemInfo Value="Test system"/></Response>"#;
pub const INFO_NOVO_VERSION: &str = r#"<Response><SystemInfo Value="6.2.1"/></Response>"#;
pub const INFO_EMPTY: &str = r#"<Response><SystemInfo Value=""/></Response>"#;
pub const INFO_OMITTED: &str = "<Response><SystemInfo/></Response>";

pub const LIMIT: Command<'static> = Command::new(
  "SystemLimitGet",
  &[("LimitName", "SYS_NAME")],
  r#"<Response><Limit Value="250"/></Response>"#,
);

pub const CONTEXT_VERSION: &str = r#"<Response><Attribute Value="7.6"/></Response>"#;
pub const CONTEXT_USER: &str = r#"<Response><Attribute Value="TEST_CONTEXT"/></Response>"#;
pub const CONTEXT_LOCK_OPEN: &str = r#"<Response><Attribute Value="YES"/></Response>"#;
pub const CONTEXT_BUILD_DATE: &str = r#"<Response><Attribute Value="2026-02-01"/></Response>"#;
pub const CONTEXT_EMPTY: &str = r#"<Response><Attribute Value=""/></Response>"#;
pub const CONTEXT_OMITTED: &str = "<Response><Attribute/></Response>";

pub const APPLICATION_NAME: Command<'static> = Command::new(
  "SystemApplicationNameGet",
  &[],
  r#"<Response><Application Name="Test Navigator"/></Response>"#,
);
pub const HELP_SYSTEM_INFO: Command<'static> = Command::new(
  "SystemHelpSystemInfoGet",
  &[],
  r#"<Response><HelpSystemInfo ItemsCount="42"/></Response>"#,
);
pub const CONTEXT_INFORMATION_AVAILABLE: Command<'static> = Command::new(
  "ContextInformationAvailableCheck",
  &[],
  r#"<Response><CheckResult Value="Контекстное информирование недоступно."/></Response>"#,
);

pub const EMBEDDED_AVAILABLE: Command<'static> = Command::new(
  "EmbeddedInteractionAvailableCheck",
  &[],
  r#"<Response><CheckResult Value="1"/></Response>"#,
);
pub const EMBEDDED_REQUIRED: Command<'static> = Command::new(
  "EmbeddedInteractionRequiredCheck",
  &[],
  r#"<Response><CheckResult Value="0"/></Response>"#,
);
pub const EMBEDDED_RESOURCE_URL: &str =
  r#"<Response><StreamData URL="/platform2mca/stream?id=42&amp;type=resource"/></Response>"#;
pub const EMBEDDED_RESOURCE_EMPTY: &str = r#"<Response><StreamData URL=""/></Response>"#;
pub const EMBEDDED_EXIT: Command<'static> = Command::new(
  "EmbeddedInteractionPost",
  &[("Request", "ExitApplication")],
  DONE_RESPONSE,
);
pub const EMBEDDED_VERSION: Command<'static> = Command::new(
  "EmbeddedInteractionGet",
  &[("Request", "VER")],
  r#"<Response><CheckResult Value='{"version":"28.07.2026 13:25:24","reloaded":"0"}'/></Response>"#,
);
