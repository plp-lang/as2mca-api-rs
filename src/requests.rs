//! Модуль, содержащий все структуры, используемые для формирования XML‑тел запросов к API.
//!
//! Каждая структура соответствует одному методу API и сериализуется в XML с помощью `serde`.
//! Общим контейнером для всех запросов служит структура [`Request<T>`], которая оборачивает тело запроса.
//!
//! # Пример использования
//! ```no_run
//! use as2mca_api::requests::{Request, SystemServerVersionGet};
//!
//! let req = SystemServerVersionGet { session_id: "abc123" };
//! let xml = quick_xml::se::to_string(&Request { body: req }).unwrap();
//! println!("{}", xml);
//! ```
//!
//! # Примечание
//! Все структуры реализуют `Serialize` и рассчитаны на использование внутри [`crate::client::Client`].
//! Ручная сериализация обычно не требуется.

use core::fmt;

use serde::{Deserialize, Serialize};

use crate::serde_helpers::{comma_separated_numbers, string_as_option_bool, unwrap_list};

pub const XML_HEADER: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#;

/// Базовая обертка для любого XML-запроса к API.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename = "Request")]
pub struct Request<T> {
  /// Команда внутри `<Request>`. Сервер выполняет только первую команду.
  #[serde(rename = "$value")]
  pub body: T,
}

//====================================================================================================================
// Сессия и авторизация
//====================================================================================================================

/// Запрос на инициализацию (активацию) сессии.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionInit {
  #[serde(rename = "@AliveActiveSession", default, skip_serializing_if = "Option::is_none")]
  /// Флаг, указывающий, следует ли поддерживать активную сессию
  pub alive_active_session: Option<bool>,
}

/// Запрос на деактивацию (завершение) сессии.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Disconnect<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}

/// Запрос на получение URL для авторизации.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthenticationURLGet {}

//======================================================================================================================
// Информация о системе
//======================================================================================================================

/// Запрос версии протокола API.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolInfoGet {}

/// Запрос версии сервера приложений.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemServerVersionGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}

/// Запрос информации о ядре системы.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemCoreInfoGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}

/// Запрос информации о системе.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemContextInfoGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}

/// Запрос всех системных настроек.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemSettingsGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}

/// Запрос конкретной системной настройки по имени.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemSettingGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Имя настройки (например, `"SHOW_SYSTEM_MENU"`).
  #[serde(rename = "@Name")]
  pub name: &'a str,
}

/// Запрос проверки доступности NOVO.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct NovoAllowedCheck<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}

/// Запрос проверки включения системной опции.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemOptionEnabledCheck<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Имя опции (например, `"NAV_SKIN_INTERFACE"`).
  #[serde(rename = "@OptionName")]
  pub option_name: &'a str,
}

/// Установка информации о сетевом окружении клиента.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkInformationSet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Сетевое имя устройства пользователя.
  #[serde(rename = "@ClientName")]
  pub client_name: &'a str,
  /// Локальный IP‑адрес.
  #[serde(rename = "@ClientIP")]
  pub client_ip: &'a str,
  /// Имя пользователя ОС (например, из `whoami`).
  #[serde(rename = "@ClientUser")]
  pub client_user: &'a str,
  /// Название клиентского приложения, например «ЦФТ-Навигатор 6.0».
  #[serde(rename = "@ModuleName")]
  pub module_name: &'a str,
}

/// Установка MAC и IP адресов клиента.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemNetAddressSet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// MAC‑адрес устройства (например, "aa:bb:cc:dd:ee:ff").
  #[serde(rename = "@MACAddress")]
  pub mac_address: &'a str,
  /// Локальный IP‑адрес.
  #[serde(rename = "@IPAddress")]
  pub ip_address: &'a str,
}

/// Запрос значения системного параметра
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemInfoGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Имя параметра (например, `"SYS_NAME"`).
  #[serde(rename = "@ParameterName")]
  pub parameter_name: &'a str,
}

/// Запрос значения системного ограничения (лимита).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemLimitGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Имя лимита (например, `"SYS_NAME"`).
  #[serde(rename = "@LimitName")]
  pub limit_name: &'a str,
}

/// Запрос значения атрибута системного контекста.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemContextGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Именное пространство атрибута (например, `"SYS_NAME"`).
  #[serde(rename = "@Namespace")]
  pub namespace: &'a str,
  /// Имя атрибута (например, `"SYS_VERSION"`).
  #[serde(rename = "@AttributeName")]
  pub attribute_name: &'a str,
}

/// Запрос имени текущего приложения
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemApplicationNameGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}

/// Запрос на доступность контекстной информации.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextInformationAvailableCheck<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}

/// Запрос количества элементов в справочной системе.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemHelpSystemInfoGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}

/// Запрос доступности встроенного в "ЦФТ - Нафигатор" WebView-модуля.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmbeddedInteractionAvailableCheck<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}

/// Запрос на требование WebView-модуля в текущем контексте.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmbeddedInteractionRequiredCheck<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}

/// Запрос URL-адреса ресурса WebView-модуля.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmbeddedInteractionGetResource<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Тип ответа при ошибке.
  #[serde(rename = "@ErrorResponseType", default, skip_serializing_if = "Option::is_none")]
  pub error_response_type: Option<&'a str>,
}

/// Отправка сообщения в WebView-модуль.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmbeddedInteractionPost<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Наименование события запроса.
  #[serde(rename = "@Request", default, skip_serializing_if = "Option::is_none")]
  pub request: Option<&'a str>,
}

/// Получение сообщения из WebView-модуля.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmbeddedInteractionGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Наименование события запроса.
  #[serde(rename = "@Request", default, skip_serializing_if = "Option::is_none")]
  pub request: Option<&'a str>,
}

//======================================================================================================================
// Информация о пользователе
//======================================================================================================================

/// Запрос базовой информации о пользователе.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserInfoGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}

/// Запрос проверки привилегий пользователя.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemUserPrivilegedGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}

/// Запрос свойства профиля пользователя.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserProfilePropertyGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Имя свойства (например, `"SESSIONS_PER_USER"`).
  #[serde(rename = "@PropertyName")]
  pub property_name: &'a str,
}

/// Запрос проверки вхождения пользователя в группу.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserBelongsGroupCheck<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Идентификатор группы.
  #[serde(rename = "@GroupID")]
  pub group_id: &'a str,
}

//====================================================================================================================
// Отладка
//====================================================================================================================

/// Запрос текста из отладочного канала (Pipe).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PipeTextGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Имя канала, например из поля `debug_pipe_name` ответа `Session`.
  #[serde(rename = "@PipeName")]
  pub pipe_name: &'a str,
}

/// Запрос отладочного текста.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DebugTextGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Направление отладки.
  #[serde(rename = "@Direction")]
  pub direction: &'a str,
}

//======================================================================================================================
// ТБП и их экземпляры
//======================================================================================================================

/// Запрос ТБП и ключа архива для экземпляра.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObjectClassAndArchiveKeyGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Идентификатор объекта.
  #[serde(rename = "@ObjectID")]
  pub object_id: i64,
  /// Идентификатор базового класса.
  #[serde(rename = "@BaseClassID")]
  pub base_class_id: &'a str,
}

/// Запрос обратных ссылок на экземпляр.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObjectBackwardReferencesGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Идентификатор объекта.
  #[serde(rename = "@ObjectID")]
  pub object_id: i64,
  /// Идентификатор класса.
  #[serde(rename = "@ClassID")]
  pub class_id: &'a str,
}

/// Запрос переходов состояний ТБП.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassTransitionsGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Идентификатор класса.
  #[serde(rename = "@ClassID")]
  pub class_id: &'a str,
}

/// Запрос состояний ТБП.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassStatesGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Идентификатор класса.
  #[serde(rename = "@ClassID")]
  pub class_id: &'a str,
}

/// Запрос проверки необходимости `CollectionID` для ТБП.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassNeedCollectionIDCheck<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Идентификатор класса.
  #[serde(rename = "@ClassID")]
  pub class_id: &'a str,
}

/// Запрос дочерних ТБП.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassChildrenGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Идентификатор класса.
  #[serde(rename = "@ClassID")]
  pub class_id: &'a str,
}

/// Запрос на получения списка ТБП.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ClassesGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Классы, сведения о которых нужно получить.
  #[serde(rename = "$value")]
  pub class_info: &'a [ClassInfo<'a>],
}

/// Информация о ТБП для запроса списка ТБП.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassInfo<'a> {
  /// Идентификатор класса.
  #[serde(rename = "@ClassID")]
  pub class_id: &'a str,
}

/// Запрос на получения информации об ТБП
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Идентификатор класса.
  #[serde(rename = "@ClassID")]
  pub class_id: &'a str,
}

//======================================================================================================================
// Операции
//======================================================================================================================

/// Запрос операций ТБП.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassMethodsGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Идентификатор класса.
  #[serde(rename = "@ClassID")]
  pub class_id: &'a str,
}

/// Запрос на открытие формы операции
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MethodBegin<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Идентификатор метода.
  #[serde(rename = "@MethodID")]
  pub method_id: i64,
}

/// Запрос списка входных параметров операции
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MethodParametersGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Идентификатор метода.
  #[serde(rename = "@MethodID")]
  pub method_id: i64,
}

/// Запрос списка публичных переменных операции
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MethodVariablesGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Идентификатор метода.
  #[serde(rename = "@MethodID")]
  pub method_id: i64,
}

/// Запрос списка элементов формы операции
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MethodControlsGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Идентификатор формы.
  #[serde(rename = "@FormID")]
  pub form_id: i64,
}

/// Запрос на получение клиент-скрипта операции
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MethodClientScriptGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Идентификатор метода.
  #[serde(rename = "@MethodID")]
  pub method_id: i64,
}

/// Запрос вызова блока `Validate` операции (по умолчанию, при открытии формы).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[allow(clippy::struct_excessive_bools)]
pub struct MethodValidateDefault<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Идентификатор метода.
  #[serde(rename = "@MethodID")]
  pub method_id: i64,
  /// Значение переменной `P_INFO`.
  #[serde(rename = "@Info")]
  pub info: &'a str,
  /// Флаг подтверждения транзакции.
  #[serde(rename = "@DoCommit")]
  pub do_commit: bool,
  /// Идентификаторы экземпляров. В XML передаются через запятую.
  #[serde(rename = "@ObjectID", with = "comma_separated_numbers")]
  pub object_id: &'a [i64],
  /// Идентификатор класса.
  #[serde(rename = "@ClassID")]
  pub class_id: &'a str,
  /// Уровень отладки.
  #[serde(rename = "@DebugLevel")]
  pub debug_level: u8,
  /// Вызывается ли операция из другой операции.
  #[serde(rename = "@IsCalledFromAnotherMethod")]
  pub is_called_from_another_method: bool,
  /// Флаг только для чтения.
  #[serde(rename = "@ReadOnly")]
  pub read_only: bool,
  /// Идентификатор ТБП для блокировки.
  #[serde(rename = "@LockObjectClassID", default, skip_serializing_if = "Option::is_none")]
  pub lock_object_class_id: Option<&'a str>,
  /// Получать ли отладочный текст.
  #[serde(rename = "@GetDebugText")]
  pub get_debug_text: bool,
  /// Оптимизированные обновления грида.
  #[serde(rename = "@OptimizedGridUpdates")]
  pub optimized_grid_updates: bool,
}

impl Default for MethodValidateDefault<'_> {
  fn default() -> Self {
    Self {
      session_id: Default::default(),
      method_id: Default::default(),
      class_id: Default::default(),
      info: "",
      do_commit: true,
      object_id: &[],
      debug_level: 0,
      is_called_from_another_method: false,
      lock_object_class_id: None,
      read_only: false,
      get_debug_text: false,
      optimized_grid_updates: false,
    }
  }
}

/// Запрос на вызов блока `Validate` операции при событии элемента формы.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MethodValidate<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Идентификатор метода.
  #[serde(rename = "@MethodID")]
  pub method_id: i64,
  /// Тип события валидации. В XML передаётся `VALIDATE`.
  #[serde(rename = "@Type")]
  pub r#type: ValidateType,
  /// Значение переменной `P_INFO`.
  #[serde(rename = "@Info")]
  pub info: &'a str,
  /// Флаг подтверждения транзакции.
  #[serde(rename = "@DoCommit")]
  pub do_commit: bool,
  /// Получать ли отладочный текст.
  #[serde(rename = "@GetDebugText")]
  pub get_debug_text: bool,
  /// Оптимизированные обновления грида.
  #[serde(rename = "@OptimizedGridUpdates")]
  pub optimized_grid_updates: bool,
  /// Состояния элементов формы.
  #[serde(rename = "ControlsStates", serialize_with = "unwrap_list::serialize")]
  pub controls_states: Vec<ControlState<'a>>,
  /// Параметры PLP-вызовов.
  #[serde(rename = "PLPCallParameters", serialize_with = "unwrap_list::serialize")]
  pub plpcall_parameters: Vec<PLPCallParameter<'a>>,
}

impl Default for MethodValidate<'_> {
  fn default() -> Self {
    Self {
      session_id: Default::default(),
      method_id: Default::default(),
      info: Default::default(),
      r#type: ValidateType::Validate,
      controls_states: Vec::new(),
      plpcall_parameters: Vec::new(),
      do_commit: true,
      get_debug_text: false,
      optimized_grid_updates: false,
    }
  }
}

/// Тип события в запросе [`MethodValidate`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ValidateType {
  /// Событие `VALIDATE` в XML.
  Validate,
}

impl fmt::Display for ValidateType {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Validate => write!(f, "Validate"),
    }
  }
}

/// Запрос на вызов блока `Execute` операции.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MethodExecute<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Идентификатор метода.
  #[serde(rename = "@MethodID")]
  pub method_id: i64,
  /// Флаг подтверждения транзакции.
  #[serde(rename = "@DoCommit")]
  pub do_commit: bool,
  /// Оптимизированные обновления грида.
  #[serde(rename = "@OptimizedGridUpdates")]
  pub optimized_grid_updates: bool,
  /// Состояния элементов формы.
  #[serde(rename = "ControlsStates", with = "unwrap_list")]
  pub controls_states: Vec<ControlState<'a>>,
  /// Параметры PLP-вызовов.
  #[serde(rename = "PLPCallParameters", with = "unwrap_list")]
  pub plpcall_parameters: Vec<PLPCallParameter<'a>>,
}

impl Default for MethodExecute<'_> {
  fn default() -> Self {
    Self {
      session_id: Default::default(),
      method_id: Default::default(),
      do_commit: true,
      optimized_grid_updates: false,
      controls_states: Vec::new(),
      plpcall_parameters: Vec::new(),
    }
  }
}

/// Состояние элемента управления на форме.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ControlState<'a> {
  /// Идентификатор элемента.
  #[serde(rename = "@ID")]
  pub id: i64,
  /// Значение элемента.
  #[serde(rename = "@Value")]
  pub value: &'a str,
}

/// Константа для PLP-вызова.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PLPConstant<'a> {
  /// Значение константы.
  #[serde(rename = "@Value")]
  pub value: &'a str,
}

/// Переменная для PLP-вызова.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PLPVariable<'a> {
  /// Идентификатор метода.
  #[serde(rename = "@MethodID")]
  pub method_id: i64,
  /// Имя переменной.
  #[serde(rename = "@Name")]
  pub name: &'a str,
}

/// Параметр для PLP-вызова.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PLPParameter<'a> {
  /// Идентификатор метода.
  #[serde(rename = "@MethodID")]
  pub method_id: i64,
  /// Имя параметра.
  #[serde(rename = "@Name")]
  pub name: &'a str,
}

/// Объединённый тип сущности для PLP вызова.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum PLPEntity<'a> {
  PLPConstant(PLPConstant<'a>),
  PLPVariable(PLPVariable<'a>),
  PLPParameter(PLPParameter<'a>),
}

/// Параметр PLP-вызова (источник и цель).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PLPCallParameter<'a> {
  /// Целевые сущности PLP.
  #[serde(rename = "TargetPLPCallItem", with = "unwrap_list")]
  pub target: Vec<PLPEntity<'a>>,
  /// Исходные сущности PLP.
  #[serde(rename = "SourcePLPCallItem", with = "unwrap_list")]
  pub source: Vec<PLPEntity<'a>>,
}

/// Запрос на завершение выполнения операции (закрытие формы).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MethodEnd<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Идентификатор формы, полученный из `MethodBegin`.
  #[serde(rename = "@FrameID")]
  pub frame_id: i64,
}

//======================================================================================================================
// Представления и данные
//======================================================================================================================

/// Запрос данных представления с возможностью отмены.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ViewDataGetCancelable<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Короткое имя представления.
  #[serde(rename = "@ViewShortName")]
  pub view_short_name: &'a str,
  /// Идентификатор класса.
  #[serde(rename = "@ClassID")]
  pub class_id: &'a str,
  /// Подсказка для оптимизатора. Значение по умолчанию: `FIRST_ROWS`.
  #[serde(rename = "@Hint")]
  pub hint: &'a str,
  /// Разрешает миллисекунды в метках времени. По умолчанию включено.
  #[serde(rename = "@AllowTimestampMilliseconds")]
  pub allow_timestamp_milliseconds: bool,
  /// Максимальное число строк. Значение по умолчанию: 10.
  #[serde(rename = "@RowsLimit", default, skip_serializing_if = "Option::is_none")]
  pub rows_limit: Option<i64>,
  /// Сортировка по колонке (опционально, например, `"C_2 ASC"`).
  #[serde(rename = "@OrderBy", default, skip_serializing_if = "Option::is_none")]
  pub order_by: Option<&'a str>,
  /// Фильтр по коллекции.
  #[serde(rename = "CollectionFilter", default, skip_serializing_if = "Option::is_none")]
  pub collection_filter: Option<CollectionFilter<'a>>,
  /// Фильтр по классу.
  #[serde(rename = "ClassFilter", default, skip_serializing_if = "Option::is_none")]
  pub class_filter: Option<ClassFilter<'a>>,
  /// Дополнительный фильтр.
  #[serde(rename = "AdditionalFilterBind", default, skip_serializing_if = "Option::is_none")]
  pub additional_filter_bind: Option<AdditionalFilterBind<'a>>,
  /// Фильтр по объекту.
  #[serde(rename = "ObjectFilter", default, skip_serializing_if = "Option::is_none")]
  pub object_filter: Option<ObjectFilter>,
  /// Пользовательский фильтр.
  #[serde(rename = "UserFilter", default, skip_serializing_if = "Option::is_none")]
  pub user_filter: Option<UserFilter<'a>>,
}

impl Default for ViewDataGetCancelable<'_> {
  fn default() -> Self {
    Self {
      session_id: Default::default(),
      view_short_name: Default::default(),
      class_id: Default::default(),
      hint: "FIRST_ROWS",
      allow_timestamp_milliseconds: true,
      rows_limit: Some(10),
      order_by: None,
      collection_filter: None,
      class_filter: None,
      additional_filter_bind: None,
      object_filter: None,
      user_filter: None,
    }
  }
}

/// Запрос количества строк представления с возможностью отмены.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Default)]
pub struct ViewDataCountGetCancelable<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Короткое имя представления.
  #[serde(rename = "@ViewShortName")]
  pub view_short_name: &'a str,
  /// Идентификатор класса.
  #[serde(rename = "@ClassID")]
  pub class_id: &'a str,
  /// Фильтр по коллекции.
  #[serde(rename = "CollectionFilter", default, skip_serializing_if = "Option::is_none")]
  pub collection_filter: Option<CollectionFilter<'a>>,
  /// Фильтр по классу.
  #[serde(rename = "ClassFilter", default, skip_serializing_if = "Option::is_none")]
  pub class_filter: Option<ClassFilter<'a>>,
  /// Дополнительный фильтр.
  #[serde(rename = "AdditionalFilterBind", default, skip_serializing_if = "Option::is_none")]
  pub additional_filter_bind: Option<AdditionalFilterBind<'a>>,
  /// Фильтр по объекту.
  #[serde(rename = "ObjectFilter", default, skip_serializing_if = "Option::is_none")]
  pub object_filter: Option<ObjectFilter>,
  /// Пользовательский фильтр.
  #[serde(rename = "UserFilter", default, skip_serializing_if = "Option::is_none")]
  pub user_filter: Option<UserFilter<'a>>,
}

/// Фильтр по коллекции.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectionFilter<'a> {
  /// Идентификатор коллекции.
  #[serde(rename = "@CollectionID")]
  pub collection_id: &'a str,
}

/// Фильтр по классу. Rust-модель содержит один элемент `ClassInfo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ClassFilter<'a> {
  /// Класс, по которому выполняется фильтрация.
  #[serde(rename = "$value")]
  pub class_info: &'a ClassInfo<'a>,
}

/// Дополнительная привязка фильтра для представления.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdditionalFilterBind<'a> {
  /// Условие фильтрации (SQL-подобное выражение).
  #[serde(rename = "@Clause")]
  pub clause: &'a str,
}

/// Фильтр по идентификатору экземпляра.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObjectFilter {
  /// Идентификатор объекта.
  #[serde(rename = "@ObjectID")]
  pub object_id: i64,
}

/// Простой фильтр для представления.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SimpleFilter<'a> {
  /// Имя колонки.
  #[serde(rename = "@ColumnName")]
  pub column_name: &'a str,
  /// Оператор сравнения (например, "=", "LIKE").
  #[serde(rename = "@Operator")]
  pub operator: &'a str,
  /// Значение для сравнения.
  #[serde(rename = "@Value", default, skip_serializing_if = "Option::is_none")]
  pub value: Option<&'a str>,
}

/// Регистронезависимый фильтр для представления.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaseInsensitiveFilter<'a> {
  /// Имя колонки.
  #[serde(rename = "@ColumnName")]
  pub column_name: &'a str,
  /// Оператор сравнения.
  #[serde(rename = "@Operator")]
  pub operator: &'a str,
  /// Значение для сравнения.
  #[serde(rename = "@Value", default, skip_serializing_if = "Option::is_none")]
  pub value: Option<&'a str>,
}

/// Объединённый тип фильтра для представления.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Filter<'a> {
  /// Логический фильтр "AND".
  #[serde(rename = "AND", with = "unwrap_list")]
  And(Vec<Self>),
  /// Логический фильтр "OR".
  #[serde(rename = "OR", with = "unwrap_list")]
  Or(Vec<Self>),
  #[serde(untagged)]
  Simple(SimpleFilter<'a>),
  #[serde(untagged)]
  CaseInsensitive(CaseInsensitiveFilter<'a>),
}

/// Пользовательский фильтр для представления.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UserFilter<'a> {
  /// Дополнительное условие фильтрации.
  #[serde(rename = "@ExtraFilter", default, skip_serializing_if = "Option::is_none")]
  pub extra_filter: Option<&'a str>,
  /// Условия по колонкам, в том числе группы `AND` и `OR`.
  #[serde(rename = "$value", default)]
  pub filters: Vec<Filter<'a>>,
}

/// Запрос колонок представления.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewColumnsGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Идентификатор представления.
  #[serde(rename = "@ViewID")]
  pub view_id: i64,
}

/// Запрос представлений ТБП.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassViewsGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Идентификатор класса.
  #[serde(rename = "@ClassID")]
  pub class_id: &'a str,
}

//======================================================================================================================
// Навигация, справочники и меню
//======================================================================================================================

/// Запрос списка справочников.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuidesGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}

/// Запрос групп справочников.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuidesGroupsGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}

/// Запрос списка всех ТБП (не справочников) системы.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypesGet<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}

//======================================================================================================================
// Блокировки
//======================================================================================================================

/// Описание экземпляра для блокировки.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Object<'a> {
  /// Идентификатор экземпляра.
  #[serde(rename = "@ID")]
  pub id: i64,
  /// Идентификатор класса.
  #[serde(rename = "@ClassID")]
  pub class_id: &'a str,
}

/// Запрос на блокировку одного или нескольких экземпляров.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ObjectsLock<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// Объекты для блокировки (один или несколько).
  #[serde(rename = "$value")]
  pub objects: &'a [Object<'a>],
}

/// Запрос на разблокировку экземпляров.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObjectsUnlock<'a> {
  /// Идентификатор сессии.
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  /// `true` снимает все блокировки, `false` снимает только блокировки текущей сессии.
  #[serde(
    rename = "@ClearAllLocks",
    default,
    skip_serializing_if = "Option::is_none",
    with = "string_as_option_bool"
  )]
  pub clear_all_locks: Option<bool>,
}
