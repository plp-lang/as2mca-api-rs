//! Модуль, описывающий XML‑ответы сервера.
//!
//! Ответ всегда обёрнут в контейнер [`Response`], внутри которого находится перечисление [`ResponseBody`].
//! Каждый вариант перечисления соответствует конкретному типу ответа (сессия, список операций, данные представления и т.п.).
//!
//! # Пример
//! ```no_run
//! use as2mca_api::responses::{Response, ResponseBody};
//! # let xml = r#"<Response><Session ID="sess" DebugPipeName="pipe"/></Response>"#;
//!
//! let parsed: Response = quick_xml::de::from_str(xml).unwrap();
//! if let ResponseBody::Session(session) = parsed.body {
//!     println!("Session ID: {}", session.session_id);
//! }
//! ```

use serde::{Deserialize, Serialize};

use crate::serde_helpers::{empty_string_as_none, string_as_bool, string_as_option_bool};

macro_rules! xml_string_enum {
  (
    $(#[$type_doc:meta])*
    pub enum $name:ident {
      $($(#[$variant_doc:meta])* $variant:ident => $code:literal,)+
    }
  ) => {
    $(#[$type_doc])*
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum $name {
      $($(#[$variant_doc])* $variant,)+
      /// Нераспознанное значение XML, сохранённое без изменений.
      Unknown(String),
    }

    impl $name {
      /// Возвращает строковое значение для XML.
      #[must_use]
      pub fn as_str(&self) -> &str {
        match self {
          $(Self::$variant => $code,)+
          Self::Unknown(value) => value,
        }
      }

      /// Возвращает `true`, если значение не распознано.
      #[must_use]
      pub const fn is_unknown(&self) -> bool {
        matches!(self, Self::Unknown(_))
      }
    }

    impl From<String> for $name {
      fn from(value: String) -> Self {
        match value.as_str() {
          $($code => Self::$variant,)+
          _ => Self::Unknown(value),
        }
      }
    }

    impl From<&str> for $name {
      fn from(value: &str) -> Self {
        match value {
          $($code => Self::$variant,)+
          _ => Self::Unknown(value.to_owned()),
        }
      }
    }

    impl Serialize for $name {
      fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
      }
    }

    impl<'de> Deserialize<'de> for $name {
      fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(Self::from)
      }
    }
  };
}

/// Базовая обертка XML-ответа от сервера.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename = "Response")]
pub struct Response {
  /// Результат команды внутри `<Response>`.
  #[serde(rename = "$value")]
  pub body: ResponseBody,
}

/// Тело ответа
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ResponseBody {
  ClientScript(ClientScript),
  Result(MethodResult),
  Validate(Validate),
  LockResult(LockResult),
  Class(Class),
  NotFound(NotFound),
  Classes(Classes),
  MethodVariables(MethodVariables),
  Controls(Controls),
  MethodParameters(MethodParameters),
  MethodFrame(MethodFrame),
  ObjectClassAndArchiveKey(ObjectClassAndArchiveKey),
  DebugText(DebugText),
  Setting(Setting),
  PipeText(PipeText),
  BackwardReferences(BackwardReferences),
  StatesHistory(StatesHistory),
  ValuesHistory(ValuesHistory),
  ViewData(ViewData),
  Count(Count),
  CountCancelable(CountCancelable),
  StatisticsOnColumnCancelable(StatisticsOnColumnCancelable),
  Transitions(Transitions),
  States(States),
  Columns(Columns),
  Methods(Methods),
  ChildClasses(ChildClasses),
  Views(Views),
  Guides(Guides),
  GuidesGroups(GuidesGroups),
  Types(Types),
  CheckResult(CheckResult),
  OptionInfo(OptionInfo),
  User(UserContent),
  UserProfileProperty(UserProfileProperty),
  NovoAllowedCheckResult(NovoAllowedCheckResult),
  AuthenticationURL(AuthenticationURL),
  ProtocolInfo(ProtocolInfo),
  Session(Session),
  Done(Done),
  Error(Error),
  ServerInfo(ServerInfo),
  SystemContextInfo(SystemContextInfo),
  CoreInfo(CoreInfo),
  Settings(Settings),
  SystemInfo(SystemInfo),
  Limit(Limit),
  Attribute(Attribute),
  Application(Application),
  HelpSystemInfo(HelpSystemInfo),
  StreamData(StreamData),
}

#[derive(Deserialize)]
#[serde(rename = "Response")]
pub(crate) struct LobResponse {
  #[serde(rename = "$value")]
  pub(crate) body: LobResponseBody,
}

#[derive(Debug, Deserialize)]
pub(crate) enum LobResponseBody {
  #[serde(rename = "CLOB")]
  Clob(CLOB),
  #[serde(rename = "BLOB")]
  Blob(BLOB),
  Error(Error),
}

/// Ответ "Not Found" (пустой).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotFound {}

/// Пустой ответ, подтверждающий успешное выполнение действия (например, отключение сессии).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Done {}

/// Структура ошибки API.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Error {
  /// Сообщение об ошибке. Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@Text")]
  pub text: String,
  /// Подробности ошибки, если сервер передал элемент `ServerErrorInfo`.
  #[serde(rename = "ServerErrorInfo", skip_serializing_if = "Option::is_none")]
  pub body: Option<ServerErrorInfo>,
}

/// Детали серверной ошибки.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerErrorInfo {
  /// Текст ошибки. Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@Text")]
  pub text: String,
}

//======================================================================================================================
// Сессия и авторизация
//======================================================================================================================

/// Ответ с данными успешно инициализированной сессии.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
  /// Идентификатор открытой сессии. Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@ID")]
  pub session_id: String,
  /// Имя отладочного канала.
  #[serde(rename = "@DebugPipeName")]
  pub debug_pipe_name: String,
}

/// Ответ с URL для авторизации.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthenticationURL {
  /// Относительный URL для авторизации. Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@URL")]
  pub url: String,
}

//======================================================================================================================
// Информация о системе
//======================================================================================================================

/// Информация о версии протокола.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolInfo {
  /// Версия XML-протокола из настроек сервера.
  #[serde(rename = "@Version")]
  pub version: String,
}

/// Информация о версии сервера.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerInfo {
  /// Версия базы данных (например, "12.2.0.1").
  #[serde(rename = "@Version")]
  pub version: String,
}

/// Информация о ядре системы.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoreInfo {
  /// Код аудитора (например, "AUD"). Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@Auditor")]
  pub auditor: String,
  /// Владелец (например, "IBS"). Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@Owner")]
  pub owner: String,
  /// Версия ТЯ (например, "7.6"). Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@Version")]
  pub version: String,
  /// Номер сборки. Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@Build")]
  pub build: String,
  /// Ревизия. Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@Revision")]
  pub revision: String,
  /// Версия сервера приложений. Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@ASVersion")]
  pub as_version: String,
  /// Дата сборки сервера приложений в формате `dd/MM/yyyy HH:mm:ss`. Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@ASWARDate")]
  pub aswar_date: String,
}

/// Информация о системе.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemContextInfo {
  /// Системная дата
  #[serde(rename = "@SystemDate")]
  pub system_date: String,
  /// Системное имя
  #[serde(rename = "@SystemName")]
  pub system_name: String,
  /// Дополнительная информация
  #[serde(rename = "@SystemInfo")]
  pub system_info: String,
}

/// Список системных настроек.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
  /// Список настроек, в том числе пустой.
  #[serde(default, rename = "$value")]
  pub body: Vec<Setting>,
}

/// Конкретная системная настройка (ключ-значение).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Setting {
  /// Имя настройки.
  #[serde(rename = "@Name")]
  pub name: String,
  /// Значение настройки.
  #[serde(default, rename = "@Value", skip_serializing_if = "Option::is_none")]
  pub value: Option<String>,
}

/// Результат проверки доступности NOVO.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct NovoAllowedCheckResult {
  /// Признак доступности `NOVO`.
  #[serde(rename = "@Value", with = "string_as_bool")]
  pub value: bool,
}

/// Информация о включенности системной опции.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct OptionInfo {
  /// `true`, если опция включена.
  #[serde(rename = "@Enabled", with = "string_as_bool")]
  pub enabled: bool,
}

/// Значение системного параметра.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemInfo {
  /// Значение системного параметра. Пустая строка преобразуется в `None`.
  #[serde(
    default,
    rename = "@Value",
    skip_serializing_if = "Option::is_none",
    deserialize_with = "empty_string_as_none::deserialize"
  )]
  pub value: Option<String>,
}

/// Значение системного ограничения (лимита).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limit {
  /// Значение системного лимита.
  #[serde(rename = "@Value")]
  pub value: String,
}

/// Значение атрибута системного контекста.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attribute {
  /// Значение атрибута системного контекста. Пустая строка преобразуется в `None`.
  #[serde(
    default,
    rename = "@Value",
    skip_serializing_if = "Option::is_none",
    deserialize_with = "empty_string_as_none::deserialize"
  )]
  pub value: Option<String>,
}

/// Имя приложения
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Application {
  /// Имя приложения.
  #[serde(rename = "@Name")]
  pub name: String,
}

/// Количество элементов в справочной системе.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HelpSystemInfo {
  /// Количество элементов в справочной системе.
  #[serde(rename = "@ItemsCount")]
  pub items_count: u64,
}

/// URL-адрес ресурса WebView-модуля.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StreamData {
  /// Адрес отдельного запроса для передачи данных. Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@URL")]
  pub url: String,
}

//======================================================================================================================
// Информация о пользователе
//======================================================================================================================

/// Базовая информация о пользователе.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct User {
  /// Полное имя (ФИО). Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@Name")]
  pub name: String,
  /// Короткое имя в системе. Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@ShortName")]
  pub short_name: String,
  /// Строка параметров, разделённых `|`. Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@Properties")]
  pub properties: String,
}

/// Информация о привилегиях пользователя.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserPrivileged {
  /// `true`, если у пользователя есть привилегии.
  #[serde(rename = "@IsPrivileged", with = "string_as_bool")]
  pub is_privileged: bool,
}

/// Содержимое элемента `<User>` — зависит от метода API.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UserContent {
  /// Ответ `UserInfoGet`: `<User Name="..." ShortName="..." Properties="..."/>`
  Info(User),
  /// Ответ `SystemUserPrivilegedGet`: `<User IsPrivileged="..."/>`
  Privileged(UserPrivileged),
}

/// Значение свойства профиля пользователя.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserProfileProperty {
  /// Значение свойства. Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@Value")]
  pub value: String,
}

/// Универсальный результат проверки (например, вхождения в группу).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckResult {
  /// Результат проверки. Возможные значения зависят от команды. Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@Value")]
  pub value: String,
}

//======================================================================================================================
// Отладка
//======================================================================================================================

/// Текст из отладочного канала.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PipeText {
  /// Текст из канала.
  #[serde(rename = "@Value")]
  pub value: String,
}

/// Отладочный текст.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DebugText {
  /// Отладочная информация (может быть пустой).
  #[serde(rename = "@Value")]
  pub value: String,
}

/// Текст, возвращённый командой `CLOBLoad`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CLOB {
  /// Текстовое содержимое CLOB.
  #[serde(rename = "@CLOBContent")]
  pub content: String,
}

/// Содержимое BLOB в Base64, возвращённое командой `BLOBLoad`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BLOB {
  /// Строка Base64 из атрибута `BLOBContent`, без декодирования.
  #[serde(rename = "@BLOBContent")]
  pub content: String,
}

//======================================================================================================================
// ТБП и их экземпляры
//======================================================================================================================

/// Идентификатор ТБП и ключ архива экземпляра.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObjectClassAndArchiveKey {
  /// Короткое имя текущего ТБП экземпляра.
  #[serde(rename = "@ClassID", default, skip_serializing_if = "Option::is_none")]
  pub class_id: Option<String>,
  /// Ключ архива.
  #[serde(rename = "@ArchiveKey", default, skip_serializing_if = "Option::is_none")]
  pub archive_key: Option<String>,
}

/// Тип ссылающегося объекта и реквизит, через который он ссылается на запрошенный объект.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackwardReference {
  /// Короткое имя типа ссылающегося объекта.
  #[serde(rename = "@ClassID", default, skip_serializing_if = "Option::is_none")]
  pub class_id: Option<String>,
  /// Полное имя типа ссылающегося объекта.
  #[serde(rename = "@ClassName", default, skip_serializing_if = "Option::is_none")]
  pub class_name: Option<String>,
  /// Короткое имя реквизита, содержащего ссылку.
  #[serde(rename = "@Qual", default, skip_serializing_if = "Option::is_none")]
  pub qual: Option<String>,
  /// Полное имя реквизита, содержащего ссылку.
  #[serde(rename = "@QualName", default, skip_serializing_if = "Option::is_none")]
  pub qual_name: Option<String>,
}

/// Список обратных ссылок.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackwardReferences {
  /// Список обратных ссылок, в том числе пустой.
  #[serde(rename = "BackwardReference", default)]
  pub body: Vec<BackwardReference>,
}

/// История состояний объекта.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatesHistory {
  /// Записи истории в порядке, возвращённом сервером.
  #[serde(rename = "StatesHistoryItem", default)]
  pub items: Vec<StatesHistoryItem>,
}

/// Запись истории состояний объекта.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatesHistoryItem {
  /// Время изменения в формате `dd/MM/yyyy HH:mm:ss` или пустая строка.
  #[serde(rename = "@Time")]
  pub time: String,
  /// Название состояния.
  #[serde(rename = "@StateName")]
  pub state_name: String,
  /// Имя пользователя.
  #[serde(rename = "@UserName")]
  pub user_name: String,
  /// Идентификатор пользователя.
  #[serde(rename = "@UserID")]
  pub user_id: String,
}

/// История значений реквизита объекта.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValuesHistory {
  /// Записи истории в порядке, возвращённом сервером.
  #[serde(rename = "ValuesHistoryItem", default)]
  pub items: Vec<ValuesHistoryItem>,
}

/// Запись истории значений реквизита объекта.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ValuesHistoryItem {
  /// Время изменения в формате `dd/MM/yyyy HH:mm:ss` или пустая строка.
  #[serde(rename = "@Time")]
  pub time: String,
  /// Значение реквизита.
  #[serde(rename = "@Value")]
  pub value: String,
  /// Имя пользователя.
  #[serde(rename = "@UserName")]
  pub user_name: String,
  /// Идентификатор пользователя.
  #[serde(rename = "@UserID")]
  pub user_id: String,
}

/// Переход состояний ТБП.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transition {
  /// Идентификатор перехода.
  #[serde(rename = "@ID")]
  pub id: i64,
  /// Название перехода. Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@Name")]
  pub name: String,
  /// Короткое имя операции.
  #[serde(rename = "@MethodShortName", deserialize_with = "empty_string_as_none::deserialize")]
  pub method_short_name: Option<String>,
  /// Идентификатор начального состояния. Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@InitialStateID")]
  pub initial_state_id: String,
  /// Идентификатор конечного состояния. Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@FinalStateID")]
  pub final_state_id: String,
}

/// Список переходов.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transitions {
  /// Список переходов, в том числе пустой.
  #[serde(default, rename = "$value")]
  pub transitions: Vec<Transition>,
}

/// Состояние ТБП.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
  /// Идентификатор состояния. Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@ID")]
  pub id: String,
  /// Название состояния. Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@Name")]
  pub name: String,
  /// `"1"`, если фильтр класса поддерживает проверку на `NULL`, иначе `"0"`.
  #[serde(rename = "@IndexUse")]
  pub index_use: i64,
}

/// Список состояний.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct States {
  /// Список состояний, в том числе пустой.
  #[serde(default, rename = "$value")]
  pub states: Vec<State>,
}

/// Дочерний ТБП.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChildClass {
  /// Короткое имя дочернего ТБП. Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@ID")]
  pub id: String,
}

/// Список дочерних ТБП.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChildClasses {
  /// Список дочерних классов, в том числе пустой.
  #[serde(default, rename = "$value")]
  pub child_classes: Vec<ChildClass>,
}

//======================================================================================================================
// Операции
//======================================================================================================================

/// Структура операции.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Method {
  /// ID операции.
  #[serde(rename = "@ID")]
  pub id: i64,

  /// Полное наименование.
  #[serde(rename = "@Name")]
  pub name: String,

  /// Короткое имя.
  #[serde(rename = "@ShortName")]
  pub short_name: String,

  /// Тип операции.
  #[serde(rename = "@Type")]
  pub r#type: MethodType,

  /// Идентификатор класса формы. Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@FormClassID")]
  pub form_class_id: String,
  /// Свойства.
  #[serde(rename = "@Properties")]
  pub properties: String,
  #[serde(rename = "@Distance")]
  pub distance: u8,
  /// Короткое имя вызываемого объекта.
  #[serde(rename = "@CallableShortName")]
  pub callable_short_name: String,

  /// Идентификатор клиент-скрипта.
  #[serde(rename = "@ScriptID", default, skip_serializing_if = "Option::is_none")]
  pub script_id: Option<String>,

  /// Короткое имя возвращаемого типа операцией.
  #[serde(rename = "@ResultClassID", default, skip_serializing_if = "Option::is_none")]
  pub result_class_id: Option<String>,

  /// Вызывается пользователем.
  #[serde(rename = "@UserDriven", default, skip_serializing_if = "Option::is_none")]
  pub user_driven: Option<u8>,
  /// Идентификатор формы.
  #[serde(rename = "@FormID", default, skip_serializing_if = "Option::is_none")]
  pub form_id: Option<i64>,
  /// Тип отчёта.
  #[serde(rename = "@ReportType", default, skip_serializing_if = "Option::is_none")]
  pub report_type: Option<String>,
  /// Шаблон отчёта.
  #[serde(rename = "@ReportTemplate", default, skip_serializing_if = "Option::is_none")]
  pub report_template: Option<String>,
}

xml_string_enum! {
  /// Тип операции.
  pub enum MethodType {
    /// `C` — конструктор.
    Constructor => "C",
    /// `G` — списочная операция.
    Batch => "G",
    /// `M` — простая операция.
    Method => "M",
    /// `R` — отчёт.
    Report => "R",
    /// `S` — групповая операция.
    Group => "S",
    /// `Y` — деструктор.
    Destructor => "Y",
    /// `O` — выбор.
    Choice => "O",
    /// `P` — печать.
    Print => "P",
  }
}

/// Список операций.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Methods {
  /// Список операций, в том числе пустой.
  #[serde(default, rename = "$value")]
  pub body: Vec<Method>,
}

/// Описание входного параметра операции.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MethodParameter {
  /// Короткое имя параметра.
  #[serde(rename = "@ShortName")]
  pub short_name: String,
  /// Идентификатор класса. Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@ClassID")]
  pub class_id: String,
  /// Позиция.
  #[serde(rename = "@Position")]
  pub position: u32,
  /// Тип ссылки.
  #[serde(rename = "@ReferenceType")]
  pub reference_type: ReferenceType,
  /// Направление.
  #[serde(rename = "@Direction")]
  pub direction: Direction,

  /// Идентификатор представления.
  #[serde(rename = "@ViewID", default, skip_serializing_if = "Option::is_none")]
  pub view_id: Option<i64>,
  /// Класс представления.
  #[serde(rename = "@ViewClassID", default, skip_serializing_if = "Option::is_none")]
  pub view_class_id: Option<String>,
  /// Фильтр представления.
  #[serde(rename = "@ViewFilter", default, skip_serializing_if = "Option::is_none")]
  pub view_filter: Option<String>,

  /// Значение по умолчанию.
  #[serde(rename = "@DefaultValue", default, skip_serializing_if = "Option::is_none")]
  pub default_value: Option<String>,
}

xml_string_enum! {
  /// Тип ссылки.
  pub enum ReferenceType {
    /// default
    Default => "D",
    /// `table of`
    TableOf => "T",
    /// `ref`
    Ref => "R",
  }
}

xml_string_enum! {
  /// Направление параметра.
  pub enum Direction {
    /// `default`
    Default => "D",
    /// `in`
    In => "I",
    /// `in out`
    InOut => "B",
    /// `out`
    Out => "O",
  }
}

/// Список входных параметров.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MethodParameters {
  /// Список параметров, в том числе пустой.
  #[serde(default, rename = "$value")]
  pub parameters: Vec<MethodParameter>,
}

/// Описание публичной переменной операции.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MethodVariable {
  /// Имя переменной.
  #[serde(rename = "@ShortName")]
  pub short_name: String,
  /// ТБП переменной.
  #[serde(rename = "@ClassID")]
  pub class_id: String,
  /// Позиция.
  #[serde(rename = "@Position")]
  pub position: u32,
  /// Тип ссылки.
  #[serde(rename = "@ReferenceType")]
  pub reference_type: ReferenceType,
}

/// Список публичных переменных.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MethodVariables {
  /// Список переменных, в том числе пустой.
  #[serde(default, rename = "$value")]
  pub variables: Vec<MethodVariable>,
}

/// Описание элемента формы.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Control {
  ///  Идентификатор элемента.
  #[serde(rename = "@ID")]
  pub id: i64,

  /// Идентификатор операции.
  #[serde(rename = "@MethodID")]
  pub method_id: i64,

  /// Квалификатор
  #[serde(rename = "@Qualifier")]
  pub qualifier: String,

  /// Тип элемента формы. Наример тестовое поле или кнопка.
  #[serde(rename = "@Control")]
  pub control: ControlType,

  /// Заголовок.
  #[serde(rename = "@Caption")]
  pub caption: String,

  /// Кол-во пикселей отступа от верхнего края формы.
  #[serde(rename = "@Top")]
  pub top: i32,

  /// Кол-во пикселей отступа от левого края формы.
  #[serde(rename = "@Left")]
  pub left: i32,

  /// Высота элемента в пикселях.
  #[serde(rename = "@Height")]
  pub height: u32,

  /// Ширины элемента в пикселях.
  #[serde(rename = "@Width")]
  pub width: u32,

  /// Индекс табуляции.
  #[serde(rename = "@TabIndex")]
  pub tab_index: i32,

  /// Позиция.
  #[serde(rename = "@Position")]
  pub position: u32,

  /// Имя для валидации.
  #[serde(rename = "@ValidateName")]
  pub validate_name: String,

  /// Идентификатор родительского элемента.
  /// Это число, но иногда приходит как `ParentID=""`.
  #[serde(rename = "@ParentID")]
  pub parent_id: String,

  /// ТБП значения.
  #[serde(rename = "@ClassID", default, skip_serializing_if = "Option::is_none")]
  pub class_id: Option<String>,

  /// Зависимость.
  #[serde(rename = "@Depend", default, skip_serializing_if = "Option::is_none")]
  pub depend: Option<i64>,

  /// Свойства
  #[serde(rename = "@Properties", default, skip_serializing_if = "Option::is_none")]
  pub properties: Option<String>,

  /// Подсказка.
  #[serde(rename = "@Tips", default, skip_serializing_if = "Option::is_none")]
  pub tips: Option<String>,
}

xml_string_enum! {
  /// Тип элемента формы.
  pub enum ControlType {
    Form => "FORM",
    Label => "LABEL",
    Text => "TEXT",
    Object => "OBJECT",
    Check => "CHECK",
    Button => "BUTTON",
    Subform => "SUBFORM",
    Line => "LINE",
    Memo => "MEMO",
    Frame => "FRAME",
    Date => "DATE",
    Variant => "VARIANT",
    Array => "ARRAY",
    Panel => "PANEL",
    Combo => "COMBO",
    Number => "NUMBER",
    Depend => "DEPEND",
    Tabbed => "TABBED",
    Grid => "GRID",
    Gridcol => "GRIDCOL",
    Table => "TABLE",
  }
}

/// Спиcок элементов на форме.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Controls {
  /// Список элементов, в том числе пустой.
  #[serde(default, rename = "$value")]
  pub controls: Vec<Control>,
}

/// Результат выполнения блока `Validate`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Validate {
  /// Отладочный текст.
  #[serde(default, rename = "@DebugText", skip_serializing_if = "Option::is_none")]
  pub debug_text: Option<String>,
  /// Идентификатор объекта.
  #[serde(rename = "@ObjectID", default, skip_serializing_if = "Option::is_none")]
  pub object_id: Option<i64>,
  /// Состояния элементов формы.
  #[serde(rename = "ControlsStates", skip_serializing_if = "Option::is_none")]
  pub controls_states: Option<ControlsStates>,
}

/// Состояние элемента на форме.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControlState {
  /// Идентификатор элемента формы.
  #[serde(rename = "@ID")]
  pub id: i64,
  /// Значение элемента формы.
  #[serde(rename = "@Value")]
  pub value: String,
}

/// Результат выполнения блока `Execute`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename = "Result")]
pub struct MethodResult {
  /// Возвращаемое значение метода в строковом виде.
  #[serde(default, rename = "@Value", skip_serializing_if = "Option::is_none")]
  pub value: Option<String>,
  /// Состояния элементов формы.
  #[serde(rename = "ControlsStates", skip_serializing_if = "Option::is_none")]
  pub controls_states: Option<ControlsStates>,
}

/// Состояния элементов управления формы.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControlsStates {
  /// Состояния элементов управления формы.
  #[serde(rename = "ControlState", default, skip_serializing_if = "Vec::is_empty")]
  pub items: Vec<ControlState>,
}

/// Клиент-скрипт
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClientScript {
  /// Текст скрипта. Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@Text")]
  pub text: String,
}

/// Информация об открытой форме.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MethodFrame {
  /// Идентификатор формы.
  #[serde(rename = "@FrameID", default, skip_serializing_if = "Option::is_none")]
  pub frame_id: Option<i64>,
}

//======================================================================================================================
// Представления и данные
//======================================================================================================================

/// Данные представления.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewData {
  /// Идентификатор задания, если сервер его вернул.
  #[serde(rename = "@Job", default, skip_serializing_if = "Option::is_none")]
  pub job: Option<i32>,
  /// Интервал до следующего опроса в миллисекундах.
  #[serde(rename = "@NextPingTimeout", default, skip_serializing_if = "Option::is_none")]
  pub next_ping_timeout: Option<i32>,
  /// Строки данных. Список пуст, если сервер не вернул ни одной строки.
  #[serde(default, rename = "$value")]
  pub row: Vec<Row>,
}

#[derive(Deserialize)]
pub(crate) enum ViewDataResponse<B> {
  Response {
    #[serde(rename = "$value")]
    body: B,
  },
}

#[derive(Debug, Deserialize)]
pub(crate) enum ViewDataStatisticsResponseBody {
  StatisticsOnColumn(StatisticsOnColumn),
  Error(Error),
  #[serde(other)]
  Other,
}

#[derive(Debug, Deserialize)]
pub(crate) enum ViewRowsResponseBody {
  Rows(ViewData),
  Error(Error),
  #[serde(other)]
  Other,
}

#[cfg(test)]
mod view_rows_tests {
  use super::{ViewDataResponse, ViewRowsResponseBody};

  #[test]
  fn rows_response_requires_response_envelope() {
    let xml = "<Unrelated><Rows/></Unrelated>";
    assert!(quick_xml::de::from_str::<ViewDataResponse<ViewRowsResponseBody>>(xml).is_err());
  }
}

/// Результат подсчёта строк представления.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Count {
  /// Количество строк, если сервер прислал `Value`.
  #[serde(rename = "@Value", default, skip_serializing_if = "Option::is_none")]
  pub value: Option<i64>,
}

/// Результат отменяемого подсчёта строк представления.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CountCancelable {
  /// Количество строк, если сервер прислал `Value`.
  #[serde(rename = "@Value", default, skip_serializing_if = "Option::is_none")]
  pub value: Option<i64>,
  /// Идентификатор задания, если сервер его вернул.
  #[serde(rename = "@Job", default, skip_serializing_if = "Option::is_none")]
  pub job: Option<i32>,
  /// Интервал до следующего опроса в миллисекундах.
  #[serde(rename = "@NextPingTimeout", default, skip_serializing_if = "Option::is_none")]
  pub next_ping_timeout: Option<i32>,
}

/// Статистика по колонке представления в строковом формате сервера.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatisticsOnColumn {
  /// Среднее значение.
  #[serde(rename = "@Average", default, skip_serializing_if = "Option::is_none")]
  pub average: Option<String>,
  /// Минимальное значение.
  #[serde(rename = "@Minimum", default, skip_serializing_if = "Option::is_none")]
  pub minimum: Option<String>,
  /// Максимальное значение.
  #[serde(rename = "@Maximum", default, skip_serializing_if = "Option::is_none")]
  pub maximum: Option<String>,
  /// Сумма значений.
  #[serde(rename = "@Sum", default, skip_serializing_if = "Option::is_none")]
  pub sum: Option<String>,
  /// Количество значений.
  #[serde(rename = "@Count", default, skip_serializing_if = "Option::is_none")]
  pub count: Option<String>,
}

/// Результат отменяемого расчёта статистики по колонке.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatisticsOnColumnCancelable {
  /// Среднее значение.
  #[serde(rename = "@Average", default, skip_serializing_if = "Option::is_none")]
  pub average: Option<String>,
  /// Минимальное значение.
  #[serde(rename = "@Minimum", default, skip_serializing_if = "Option::is_none")]
  pub minimum: Option<String>,
  /// Максимальное значение.
  #[serde(rename = "@Maximum", default, skip_serializing_if = "Option::is_none")]
  pub maximum: Option<String>,
  /// Сумма значений.
  #[serde(rename = "@Sum", default, skip_serializing_if = "Option::is_none")]
  pub sum: Option<String>,
  /// Количество значений.
  #[serde(rename = "@Count", default, skip_serializing_if = "Option::is_none")]
  pub count: Option<String>,
  /// Идентификатор задания, если сервер его вернул.
  #[serde(rename = "@Job", default, skip_serializing_if = "Option::is_none")]
  pub job: Option<i32>,
  /// Интервал до следующего опроса в миллисекундах.
  #[serde(rename = "@NextPingTimeout", default, skip_serializing_if = "Option::is_none")]
  pub next_ping_timeout: Option<i32>,
}

/// Строка данных представления.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
  /// Значения колонок одной строки.
  #[serde(default, rename = "$value")]
  pub row_item: Vec<RowItem>,
}

/// Значение колонки в строке.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RowItem {
  /// Имя колонки.
  #[serde(rename = "@ColumnName")]
  pub column_name: String,
  /// Строковое значение колонки.
  #[serde(rename = "@Value")]
  pub value: String,
}

/// Описание колонки представления.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Column {
  /// Имя колонки. Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@Name")]
  pub name: String,
  /// Ширина.
  #[serde(rename = "@Width")]
  pub width: u32,
  /// Выравнивание.
  #[serde(rename = "@Align")]
  pub align: Align,
  /// Позиция.
  #[serde(rename = "@Position")]
  pub position: u32,
  /// Квалификатор.
  #[serde(rename = "@Qual", default, skip_serializing_if = "Option::is_none")]
  pub qual: Option<String>,
  /// Псевдоним.
  #[serde(rename = "@Alias")]
  pub alias: String,
  /// Базовый тип.
  #[serde(rename = "@Base")]
  pub base: ColumnBase,
  /// Указывает, можно ли менять ширину колонки.
  #[serde(rename = "@IsSizeable", with = "string_as_bool")]
  pub is_sizeable: bool,
  /// Видимость.
  #[serde(rename = "@IsInvisible")]
  pub is_invisible: Invisible,
  /// Возможность выполнения операции.
  #[serde(rename = "@AbilityPerformOperation")]
  pub ability_perform_operation: bool,
  /// Признак колонки со стилями ячеек.
  #[serde(
    rename = "@IsCellStyle",
    default,
    with = "string_as_option_bool",
    skip_serializing_if = "Option::is_none"
  )]
  pub is_cell_style: Option<bool>,
  /// Указывает, можно ли редактировать ячейки колонки.
  #[serde(
    rename = "@IsEditable",
    default,
    with = "string_as_option_bool",
    skip_serializing_if = "Option::is_none"
  )]
  pub is_editable: Option<bool>,
  /// Идентификатор ссылки.
  #[serde(rename = "@ReferenceID", default, skip_serializing_if = "Option::is_none")]
  pub reference_id: Option<String>,
  /// Идентификатор целевого класса.
  #[serde(rename = "@TargetClassID", default, skip_serializing_if = "Option::is_none")]
  pub target_class_id: Option<String>,
  /// Тип ссылки.
  #[serde(rename = "@ReferenceType", default, skip_serializing_if = "Option::is_none")]
  pub reference_type: Option<u8>,
  /// Логирование.
  #[serde(rename = "@Logging", default, skip_serializing_if = "Option::is_none")]
  pub logging: Option<Logging>,
}

xml_string_enum! {
  /// Базовый тип данных колонки.
  pub enum ColumnBase {
    Memo => "MEMO",
    Date => "DATE",
    String => "STRING",
    Number => "NUMBER",
    Boolean => "BOOLEAN",
    Reference => "REFERENCE",
    Collection => "COLLECTION",
    Ole => "OLE",
    Null => "NULL",
    State => "STATE",
  }
}

xml_string_enum! {
  /// Выравнивание.
  pub enum Align {
    /// `0`: по левому краю.
    Left => "0",
    /// `1`: по центру.
    Center => "1",
    /// `2`: по правому краю.
    Right => "2",
  }
}

xml_string_enum! {
  /// Видимость.
  pub enum Invisible {
    /// `0`: колонка видна.
    Visible => "0",
    Connection => "1",
    /// `2`: колонка скрыта.
    Invisible => "2",
  }
}

xml_string_enum! {
  /// Логирование.
  pub enum Logging {
    /// `0`: логирование отключено.
    No => "0",
    /// `1`: логирование включено.
    Yes => "1",
    D => "D",
  }
}

/// Список колонок.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Columns {
  /// Список колонок, в том числе пустой.
  #[serde(default, rename = "$value")]
  pub body: Vec<Column>,
}

/// Описание представления.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct View {
  /// Идентификатор представления.
  #[serde(rename = "@ID")]
  pub id: i64,
  /// Название представления. Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@Name")]
  pub name: String,
  /// Короткое имя представления. Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@ShortName")]
  pub short_name: String,
  /// Признак представления по умолчанию.
  #[serde(rename = "@IsDefault")]
  pub is_default: bool,
  /// Свойства.
  #[serde(rename = "@Properties")]
  pub properties: String,
  /// Расстояние.
  #[serde(rename = "@Distance")]
  pub distance: u8,
  /// Права объекта.
  #[serde(rename = "@ObjectRights")]
  pub object_rights: u8,
  /// Признак вывода на принтер.
  #[serde(rename = "@ToPrinter")]
  pub to_printer: bool,
  /// Признак вывода в файл.
  #[serde(rename = "@ToFile")]
  pub to_file: bool,

  /// Сортировка.
  #[serde(rename = "@OrderBy", default, skip_serializing_if = "Option::is_none")]
  pub order_by: Option<String>,
  /// Подсказки.
  #[serde(rename = "@Hints", default, skip_serializing_if = "Option::is_none")]
  pub hints: Option<String>,
  /// Скрипт стиля ячеек.
  #[serde(rename = "@CellStyleScript", default, skip_serializing_if = "Option::is_none")]
  pub cell_style_script: Option<String>,
  /// Идентификатор источника.
  #[serde(rename = "@SourceID", default, skip_serializing_if = "Option::is_none")]
  pub source_id: Option<i64>,
  /// Идентификатор расширения.
  #[serde(rename = "@ExtensionID", default, skip_serializing_if = "Option::is_none")]
  pub extension_id: Option<i64>,
  /// Короткое имя метода фильтра.
  #[serde(rename = "@FilterMethodShortName", default, skip_serializing_if = "Option::is_none")]
  pub filter_method_short_name: Option<String>,
  /// Свойства метода фильтра.
  #[serde(rename = "@FilterMethodProperties", default, skip_serializing_if = "Option::is_none")]
  pub filter_method_properties: Option<String>,
}

/// Список представлений.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Views {
  /// Список представлений, в том числе пустой.
  #[serde(default, rename = "$value")]
  pub body: Vec<View>,
}

//======================================================================================================================
// Навигация, справочники и меню
//======================================================================================================================

/// Список справочников.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Guides {
  /// Список классов-справочников, в том числе пустой.
  #[serde(default, rename = "$value")]
  pub body: Vec<Class>,
}

/// Группа справочников.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuidesGroup {
  /// Идентификатор группы.
  #[serde(rename = "@ID")]
  pub id: String,
  /// Название группы.
  #[serde(rename = "@Name")]
  pub name: String,
}

/// Список групп справочников.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuidesGroups {
  /// Список групп справочников, в том числе пустой.
  #[serde(default, rename = "$value")]
  pub body: Vec<GuidesGroup>,
}

/// Список cправочников.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Classes {
  /// Список классов, в том числе пустой.
  #[serde(default, rename = "$value")]
  pub body: Vec<Class>,
}

/// Список ТПБ (не справочников).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Types {
  /// Список классов, в том числе пустой.
  #[serde(default, rename = "$value")]
  pub body: Vec<Class>,
}

/// Описание ТБП (типа).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Class {
  /// Короткое имя ТБП. Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@ID")]
  pub id: String,
  /// Полное имя ТБП. Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@Name")]
  pub name: String,
  /// Идентификатор базового класса. Если значение не задано, передаётся пустая строка.
  #[serde(rename = "@BaseClassID")]
  pub base_class_id: String,
  /// Идентификатор сущности.
  #[serde(rename = "@EntityID")]
  pub entity_id: String,
  /// Признак типа ядра.
  #[serde(rename = "@IsKernelType", with = "string_as_bool")]
  pub is_kernel_type: bool,
  /// Интерфейс класса.
  #[serde(rename = "@ClassInterface")]
  pub class_interface: String,
  /// Флаги класса. В XML передаются строкой из 25 цифр.
  #[serde(rename = "@Flags")]
  pub flags: Flags,

  /// Заголовок в меню.
  #[serde(rename = "@MenuCaption", default, skip_serializing_if = "Option::is_none")]
  pub menu_caption: Option<String>,
  /// Признак доступности класса.
  #[serde(
    rename = "@IsAccessible",
    default,
    skip_serializing_if = "Option::is_none",
    with = "string_as_option_bool"
  )]
  pub is_accessible: Option<bool>,
  /// Длина отступа.
  #[serde(rename = "@PadLength", default, skip_serializing_if = "Option::is_none")]
  pub pad_length: Option<u8>,
  /// Размер данных.
  #[serde(rename = "@DataSize", default, skip_serializing_if = "Option::is_none")]
  pub data_size: Option<u32>,
  /// Точность данных.
  #[serde(rename = "@DataPrecision", default, skip_serializing_if = "Option::is_none")]
  pub data_precision: Option<u8>,
  /// Свойства.
  #[serde(rename = "@Properties", default, skip_serializing_if = "Option::is_none")]
  pub properties: Option<String>,
  /// Идентификатор группы.
  #[serde(rename = "@GroupID", default, skip_serializing_if = "Option::is_none")]
  pub group_id: Option<String>,
}

xml_string_enum! {
  /// Тип справочника.
  pub enum BaseClassID {
    Structure => "STRUCTURE",
  }
}

//======================================================================================================================
// Блокировки
//======================================================================================================================

/// Результат блокировки экземпляра
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LockResult {
  /// Сообщение об ошибке (если блокировка не удалась).
  #[serde(rename = "@Message", default, skip_serializing_if = "Option::is_none")]
  pub message: Option<String>,
}

/// Строковые флаги, представленные массивом из 25 значений.
///
/// При разборе принимаются цифры от `0` до `3`. Значения `0`, `1` и `2` обозначают
/// выключенный, включённый и специальный режим соответственно.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Flags([u8; 25]);

impl Flags {
  pub const LEN: usize = 25;

  /// Создаёт флаги из массива значений
  #[must_use]
  pub const fn new(values: [u8; 25]) -> Self {
    Self(values)
  }

  /// Получает значение флага по индексу
  #[must_use]
  pub const fn get(&self, index: usize) -> u8 {
    self.0[index]
  }

  /// Проверяет, установлен ли флаг (значение != 0)
  #[must_use]
  pub const fn has_flag(&self, index: usize) -> bool {
    self.0[index] != 0
  }

  /// Проверяет, что флаг имеет конкретное значение
  #[must_use]
  pub const fn is(&self, index: usize, value: u8) -> bool {
    self.0[index] == value
  }
}

impl TryFrom<String> for Flags {
  type Error = String;

  fn try_from(value: String) -> Result<Self, Self::Error> {
    if value.len() != Self::LEN {
      return Err(format!(
        "Invalid flags length: expected {}, got {}",
        Self::LEN,
        value.len()
      ));
    }

    let mut result = [0u8; 25];
    for (i, c) in value.chars().enumerate() {
      result[i] = match c {
        '0' => 0,
        '1' => 1,
        '2' => 2,
        '3' => 3,
        _ => {
          return Err(format!("Invalid character '{c}' at position {i} in flags '{value}'"));
        }
      };
    }

    Ok(Self(result))
  }
}

impl From<Flags> for String {
  #[allow(clippy::cast_lossless)]
  fn from(flags: Flags) -> Self {
    flags
      .0
      .iter()
      .map(|&b| char::from_digit(b as u32, 10).unwrap())
      .collect()
  }
}
