use crate::dual_backend::Command;

pub const OBJECT_CLASS_AND_ARCHIVE_KEY_XML: &str =
  r#"<Response><ObjectClassAndArchiveKey ClassID="USER" ArchiveKey="user-archive"/></Response>"#;

pub const OBJECT_CLASS_AND_ARCHIVE_KEY: Command<'static> = Command::new(
  "ObjectClassAndArchiveKeyGet",
  &[("ObjectID", "0"), ("BaseClassID", "USER")],
  OBJECT_CLASS_AND_ARCHIVE_KEY_XML,
);

pub const OBJECT_CLASS_WITHOUT_ARCHIVE_KEY: Command<'static> = Command::new(
  "ObjectClassAndArchiveKeyGet",
  &[("ObjectID", "0"), ("BaseClassID", "USER")],
  r#"<Response><ObjectClassAndArchiveKey ClassID="USER"/></Response>"#,
);

pub const BACKWARD_REFERENCES_XML: &str = r#"<Response>
  <BackwardReferences>
    <BackwardReference ClassID="ACCOUNT" ClassName="Счета" Qual="USER_OP" QualName="Создатель"/>
  </BackwardReferences>
</Response>"#;

pub const BACKWARD_REFERENCES: Command<'static> = Command::new(
  "ObjectBackwardReferencesGet",
  &[("ObjectID", "0"), ("ClassID", "USER")],
  BACKWARD_REFERENCES_XML,
);

pub const BACKWARD_REFERENCES_FILTERED: Command<'static> = Command::new(
  "ObjectBackwardReferencesGet",
  &[("ObjectID", "0"), ("ClassID", "USER"), ("ReferenceClassID", "ACCOUNT")],
  "<Response><BackwardReferences/></Response>",
);

pub const STATES_HISTORY_XML: &str = r#"<Response><StatesHistory>
    <StatesHistoryItem Time="01/01/2026 00:00:00" StateName="Открыт" UserName="Пользователь" UserID="12"/>
    <StatesHistoryItem Time="" StateName="" UserName="" UserID=""/>
  </StatesHistory></Response>"#;

pub const STATES_HISTORY: Command<'static> = Command::new(
  "ObjectStatesHistoryGet",
  &[("ObjectID", "0"), ("ClassID", "USER")],
  STATES_HISTORY_XML,
);

pub const STATES_HISTORY_EMPTY: Command<'static> = Command::new(
  "ObjectStatesHistoryGet",
  &[("ObjectID", "0"), ("ClassID", "USER")],
  "<Response><StatesHistory/></Response>",
);

pub const VALUES_HISTORY_XML: &str = r#"<Response><ValuesHistory>
    <ValuesHistoryItem Time="01/01/2026 00:00:00" Value="Новое имя" UserName="Пользователь" UserID="12"/>
    <ValuesHistoryItem Time="" Value="" UserName="" UserID=""/>
  </ValuesHistory></Response>"#;

pub const VALUES_HISTORY: Command<'static> = Command::new(
  "ObjectValuesHistoryGet",
  &[("ObjectID", "0"), ("ClassID", "AC_FIN"), ("Qual", "NAME")],
  VALUES_HISTORY_XML,
);

pub const VALUES_HISTORY_EMPTY: Command<'static> = Command::new(
  "ObjectValuesHistoryGet",
  &[("ObjectID", "0"), ("ClassID", "AC_FIN"), ("Qual", "NAME")],
  "<Response><ValuesHistory/></Response>",
);

pub const CLASS_TRANSITIONS: Command<'static> = Command::new(
  "ClassTransitionsGet",
  &[("ClassID", "VZ_CARDS")],
  r#"<Response>
    <Transitions>
      <Transition ID="123" Name="Открытие" MethodShortName="OPEN_CARD" InitialStateID="CRT" FinalStateID="WRK"/>
      <Transition ID="456" Name="Закрытие" MethodShortName="" InitialStateID="WRK" FinalStateID="ARC"/>
    </Transitions>
  </Response>"#,
);

pub const CLASS_STATES: Command<'static> = Command::new(
  "ClassStatesGet",
  &[("ClassID", "VZ_CARDS")],
  r#"<Response><States><State ID="WRK" Name="Рабочая" IndexUse="0"/></States></Response>"#,
);

pub const CLASS_NEEDS_COLLECTION_ID: Command<'static> = Command::new(
  "ClassNeedCollectionIDCheck",
  &[("ClassID", "VZ_CARDS")],
  r#"<Response><CheckResult Value="0"/></Response>"#,
);

pub const CLASS_NEEDS_COLLECTION_ID_EMPTY: Command<'static> = Command::new(
  "ClassNeedCollectionIDCheck",
  &[("ClassID", "VZ_CARDS")],
  r#"<Response><CheckResult Value=""/></Response>"#,
);

pub const CLASS_CHILDREN: Command<'static> = Command::new(
  "ClassChildrenGet",
  &[("ClassID", "DOCUMENT")],
  r#"<Response><ChildClasses><ChildClass ID="ASV_REEST_CLAIM"/></ChildClasses></Response>"#,
);

pub const CLASS_GET: Command<'static> = Command::new(
  "ClassGet",
  &[("ClassID", "DOCUMENT")],
  r#"<Response>
    <Class ID="DOCUMENT" Name="Документ" BaseClassID="" EntityID="DOCUMENT"
      IsKernelType="0" ClassInterface="" Flags="0123000000000000000000000" IsAccessible="1"/>
  </Response>"#,
);

pub const CLASS_NOT_FOUND: Command<'static> = Command::new(
  "ClassGet",
  &[("ClassID", "AS2MCA_NO_SUCH_CLASS")],
  "<Response><NotFound/></Response>",
);

pub const CLASSES: Command<'static> = Command::new(
  "ClassesGet",
  &[],
  r#"<Response>
    <Classes>
      <Class ID="DOCUMENT" Name="Документ" BaseClassID="" EntityID="DOCUMENT"
        IsKernelType="0" ClassInterface="" Flags="0000000000000000000000000" IsAccessible="1"/>
      <Class ID="CLIENT" Name="Клиент" BaseClassID="" EntityID="CLIENT"
        IsKernelType="0" ClassInterface="" Flags="0000000000000000000000000"/>
    </Classes>
  </Response>"#,
)
.with_children(r#"<ClassInfo ClassID="DOCUMENT"/><ClassInfo ClassID="CLIENT"/>"#);

pub const GUIDES: Command<'static> = Command::new(
  "GuidesGet",
  &[],
  r#"<Response>
    <Guides>
      <Class ID="CURRENCY" Name="Валюты" BaseClassID="" EntityID="CURRENCY" IsKernelType="0"
        ClassInterface="" Flags="0000000000000000000000000" GroupID="FINANCE" MenuCaption="Валюты"/>
    </Guides>
  </Response>"#,
);

pub const TYPES: Command<'static> = Command::new(
  "TypesGet",
  &[],
  r#"<Response>
    <Types>
      <Class ID="NUMBER" Name="Число" BaseClassID="" EntityID="" IsKernelType="1"
        ClassInterface="" Flags="0000000000000000000000000" DataSize="38" DataPrecision="2" PadLength="0"/>
    </Types>
  </Response>"#,
);

pub const GUIDES_GROUPS: Command<'static> = Command::new(
  "GuidesGroupsGet",
  &[],
  r#"<Response><GuidesGroups><GuidesGroup ID="FINANCE" Name="Финансы"/></GuidesGroups></Response>"#,
);
