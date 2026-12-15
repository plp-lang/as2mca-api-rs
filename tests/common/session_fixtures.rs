use crate::dual_backend::{Command, DONE_RESPONSE};

pub const PRIVILEGED_ONE: &str = r#"<Response><User IsPrivileged="1"/></Response>"#;
pub const PRIVILEGED_ZERO: &str = r#"<Response><User IsPrivileged="0"/></Response>"#;
pub const PRIVILEGED_TRUE: &str = r#"<Response><User IsPrivileged="true"/></Response>"#;
pub const PRIVILEGED_FALSE: &str = r#"<Response><User IsPrivileged="false"/></Response>"#;

pub const USER_INFO: Command<'static> = Command::new(
  "UserInfoGet",
  &[],
  r#"<Response><User Name="Тестовый пользователь" ShortName="TEST" Properties="|ADMIN|"/></Response>"#,
);

pub const USER_BELONGS_GROUP: Command<'static> = Command::new(
  "UserBelongsGroupCheck",
  &[("GroupID", "ADMIN_GRP")],
  r#"<Response><CheckResult Value="1"/></Response>"#,
);

pub const USER_BELONGS_GROUP_EMPTY: Command<'static> = Command::new(
  "UserBelongsGroupCheck",
  &[("GroupID", "ADMIN_GRP")],
  r#"<Response><CheckResult Value=""/></Response>"#,
);

pub const USER_PROFILE_PROPERTY: Command<'static> = Command::new(
  "UserProfilePropertyGet",
  &[("PropertyName", "SESSIONS_PER_USER")],
  r#"<Response><UserProfileProperty Value="UNLIMITED"/></Response>"#,
);

pub const NETWORK_INFORMATION: Command<'static> = Command::new(
  "NetworkInformationSet",
  &[
    ("ClientName", "as2mca-test"),
    ("ClientIP", "192.0.2.10"),
    ("ClientUser", "integration-test"),
    ("ModuleName", "as2mca-api integration tests"),
  ],
  DONE_RESPONSE,
);

pub const SYSTEM_NET_ADDRESS: Command<'static> = Command::new(
  "SystemNetAddressSet",
  &[("MACAddress", "aabbccddeeff"), ("IPAddress", "192.0.2.10")],
  DONE_RESPONSE,
);
