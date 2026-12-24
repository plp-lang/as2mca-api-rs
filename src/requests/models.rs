//! Общие объявления клиентских и серверных XML-моделей.

macro_rules! view_data_request {
  ($mode:ident, $name:ident, $doc:literal, [$($attrs:tt)*], $($row_fields:tt)*) => {
    request_struct! {
      $mode;
      #[doc = $doc]
      $($attrs)*
      borrowed []
      pub struct $name<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Короткое имя представления.
        #[serde(rename = "@ViewShortName")]
        pub view_short_name: text,
        /// Идентификатор класса.
        #[serde(rename = "@ClassID")]
        pub class_id: text,
        $($row_fields)*
        /// Запрашивает архивное представление.
        #[serde(
          rename = "@UseArchiveView",
          default,
          skip_serializing_if = "Option::is_none",
          deserialize_with = "string_as_option_bool::deserialize"
        )]
        pub use_archive_view: copy(Option<bool>),
        /// Фильтр по коллекции.
        #[serde(rename = "CollectionFilter", default, skip_serializing_if = "Option::is_none")]
        pub collection_filter: optional_nested(CollectionFilter),
        /// Фильтр по классу.
        #[serde(rename = "ClassFilter", default, skip_serializing_if = "Option::is_none")]
        pub class_filter: optional_nested(ClassFilter),
        /// Дополнительный фильтр.
        #[serde(rename = "AdditionalFilterBind", default, skip_serializing_if = "Option::is_none")]
        pub additional_filter_bind: optional_nested(AdditionalFilterBind),
        /// Фильтр по объекту.
        #[serde(rename = "ObjectFilter", default, skip_serializing_if = "Option::is_none")]
        pub object_filter: copy(Option<ObjectFilter>),
        /// Пользовательский фильтр.
        #[serde(rename = "UserFilter", default, skip_serializing_if = "Option::is_none")]
        pub user_filter: optional_nested(UserFilter),
        /// Фильтр по ссылкам на исходный объект.
        #[serde(rename = "ReferencingFilter", default, skip_serializing_if = "Option::is_none")]
        pub referencing_filter: optional_nested(ReferencingFilter),
      }
    }
  };
}

macro_rules! view_data_rows_request {
  ($mode:ident, $name:ident, $doc:literal) => {
    view_data_request! {
      $mode, $name, $doc, [],
      /// Необязательная подсказка для оптимизатора, например `FIRST_ROWS`.
      #[serde(rename = "@Hint", default, skip_serializing_if = "Option::is_none")]
      pub hint: optional_text,
      /// Разрешает миллисекунды в метках времени. По умолчанию включено.
      #[serde(rename = "@AllowTimestampMilliseconds")]
      pub allow_timestamp_milliseconds: copy(bool),
      /// Максимальное число строк. Значение по умолчанию: 10.
      #[serde(rename = "@RowsLimit", default, skip_serializing_if = "Option::is_none")]
      pub rows_limit: copy(Option<i64>),
      /// Сортировка по колонке (опционально, например, `"C_2 ASC"`).
      #[serde(rename = "@OrderBy", default, skip_serializing_if = "Option::is_none")]
      pub order_by: optional_text,
    }

    request_default!(
      $mode,
      $name,
      Self {
        session_id: Default::default(),
        view_short_name: Default::default(),
        class_id: Default::default(),
        hint: None,
        allow_timestamp_milliseconds: true,
        rows_limit: Some(10),
        order_by: None,
        use_archive_view: None,
        collection_filter: None,
        class_filter: None,
        additional_filter_bind: None,
        object_filter: None,
        user_filter: None,
        referencing_filter: None,
      }
    );
  };
}

macro_rules! view_data_sum_columns_request {
  ($mode:ident, $name:ident, $doc:literal) => {
    request_struct! {
      $mode;
      #[doc = $doc]
      #[derive(Default)]
      borrowed []
      pub struct $name<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID", default, skip_serializing_if = "Option::is_none")]
        pub session_id: optional_text,
        /// Короткое имя представления.
        #[serde(rename = "@ViewShortName", default, skip_serializing_if = "Option::is_none")]
        pub view_short_name: optional_text,
        /// Идентификатор класса.
        #[serde(rename = "@ClassID", default, skip_serializing_if = "Option::is_none")]
        pub class_id: optional_text,
        /// Сортировка результата по колонкам.
        #[serde(rename = "@GroupBy", default, skip_serializing_if = "Option::is_none")]
        pub group_by: optional_text,
        /// Запрашивать архивные данные.
        #[serde(
          rename = "@UseArchiveView",
          default,
          skip_serializing_if = "Option::is_none",
          deserialize_with = "string_as_option_bool::deserialize"
        )]
        pub use_archive_view: copy(Option<bool>),
        /// Разрешает миллисекунды в метках времени.
        #[serde(
          rename = "@AllowTimestampMilliseconds",
          default,
          skip_serializing_if = "Option::is_none",
          deserialize_with = "string_as_option_bool::deserialize"
        )]
        pub allow_timestamp_milliseconds: copy(Option<bool>),
        /// Фильтр данных представления.
        #[serde(rename = "Filter", default, skip_serializing_if = "Option::is_none")]
        pub filter: optional_nested(ViewDataFilter),
        /// Колонки для суммирования.
        #[serde(rename = "SumColumns", default, skip_serializing_if = "Option::is_none")]
        pub sum_columns: optional_nested(SumColumns),
        /// Колонки для группировки.
        #[serde(rename = "GroupColumns", default, skip_serializing_if = "Option::is_none")]
        pub group_columns: optional_nested(GroupColumns),
      }
    }
  };
}

macro_rules! view_data_statistics_request {
  ($mode:ident, $name:ident, $doc:literal) => {
    request_struct! {
      $mode;
      #[doc = $doc]
      #[derive(Default)]
      #[serde(deny_unknown_fields)]
      borrowed []
      pub struct $name<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID", default, skip_serializing_if = "Option::is_none")]
        pub session_id: optional_text,
        /// Короткое имя представления.
        #[serde(rename = "@ViewShortName", default, skip_serializing_if = "Option::is_none")]
        pub view_short_name: optional_text,
        /// Имя колонки.
        #[serde(rename = "@ColumnName", default, skip_serializing_if = "Option::is_none")]
        pub column_name: optional_text,
        /// Точность в формате сервера.
        #[serde(rename = "@Precision", default, skip_serializing_if = "Option::is_none")]
        pub precision: optional_text,
        /// Запрашивает архивное представление.
        #[serde(
          rename = "@UseArchiveView",
          default,
          skip_serializing_if = "Option::is_none",
          deserialize_with = "string_as_option_bool::deserialize"
        )]
        pub use_archive_view: copy(Option<bool>),
        /// Идентификатор класса.
        #[serde(rename = "@ClassID", default, skip_serializing_if = "Option::is_none")]
        pub class_id: optional_text,
        /// Фильтр по коллекции.
        #[serde(rename = "CollectionFilter", default, skip_serializing_if = "Option::is_none")]
        pub collection_filter: optional_nested(CollectionFilter),
        /// Фильтр по объекту.
        #[serde(rename = "ObjectFilter", default, skip_serializing_if = "Option::is_none")]
        pub object_filter: copy(Option<ObjectFilter>),
        /// Фильтр по классам.
        #[serde(rename = "ClassFilter", default, skip_serializing_if = "Option::is_none")]
        pub class_filter: optional_nested(ClassFilter),
        /// Пользовательский фильтр.
        #[serde(rename = "UserFilter", default, skip_serializing_if = "Option::is_none")]
        pub user_filter: optional_nested(UserFilter),
        /// Дополнительная привязка фильтра.
        #[serde(rename = "AdditionalFilterBind", default, skip_serializing_if = "Option::is_none")]
        pub additional_filter_bind: optional_nested(AdditionalFilterBind),
        /// Фильтр по ссылкам на исходный объект.
        #[serde(rename = "ReferencingFilter", default, skip_serializing_if = "Option::is_none")]
        pub referencing_filter: optional_nested(ReferencingFilter),
      }
    }
  };
}

macro_rules! view_data_job_request {
  ($mode:ident, $name:ident, $doc:literal) => {
    request_struct! {
      $mode;
      #[doc = $doc]
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct $name<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID", default, skip_serializing_if = "Option::is_none")]
        pub session_id: optional_text,
        /// Идентификатор задания.
        #[serde(rename = "@Job")]
        pub job: copy(i32),
      }
    }
  };
}

macro_rules! request_models {
  ($mode:ident) => {
    // Сессия и авторизация

    request_struct! {
      $mode;
      /// Запрос на деактивацию (завершение) сессии.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct Disconnect<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
      }
    }

    // Информация о системе

    request_struct! {
      $mode;
      /// Запрос версии сервера приложений.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct SystemServerVersionGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос информации о ядре системы.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct SystemCoreInfoGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос информации о системе.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct SystemContextInfoGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос всех системных настроек.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct SystemSettingsGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос конкретной системной настройки по имени.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct SystemSettingGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Имя настройки (например, `"SHOW_SYSTEM_MENU"`).
        #[serde(rename = "@Name")]
        pub name: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос проверки доступности NOVO.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct NovoAllowedCheck<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос проверки включения системной опции.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct SystemOptionEnabledCheck<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Имя опции (например, `"NAV_SKIN_INTERFACE"`).
        #[serde(rename = "@OptionName")]
        pub option_name: text,
      }
    }

    request_struct! {
      $mode;
      /// Установка информации о сетевом окружении клиента.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct NetworkInformationSet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Сетевое имя устройства пользователя.
        #[serde(rename = "@ClientName")]
        pub client_name: text,
        /// Локальный IP‑адрес.
        #[serde(rename = "@ClientIP")]
        pub client_ip: text,
        /// Имя пользователя ОС (например, из `whoami`).
        #[serde(rename = "@ClientUser")]
        pub client_user: text,
        /// Название клиентского приложения, например «ЦФТ-Навигатор 6.0».
        #[serde(rename = "@ModuleName")]
        pub module_name: text,
      }
    }

    request_struct! {
      $mode;
      /// Установка MAC и IP адресов клиента.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct SystemNetAddressSet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// MAC‑адрес устройства (например, "aa:bb:cc:dd:ee:ff").
        #[serde(rename = "@MACAddress")]
        pub mac_address: text,
        /// Локальный IP‑адрес.
        #[serde(rename = "@IPAddress")]
        pub ip_address: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос значения системного параметра
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct SystemInfoGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Имя параметра (например, `"SYS_NAME"`).
        #[serde(rename = "@ParameterName")]
        pub parameter_name: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос значения системного ограничения (лимита).
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct SystemLimitGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Имя лимита (например, `"SYS_NAME"`).
        #[serde(rename = "@LimitName")]
        pub limit_name: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос значения атрибута системного контекста.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct SystemContextGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Именное пространство атрибута (например, `"SYS_NAME"`).
        #[serde(rename = "@Namespace")]
        pub namespace: text,
        /// Имя атрибута (например, `"SYS_VERSION"`).
        #[serde(rename = "@AttributeName")]
        pub attribute_name: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос имени текущего приложения
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct SystemApplicationNameGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос на доступность контекстной информации.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct ContextInformationAvailableCheck<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос количества элементов в справочной системе.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct SystemHelpSystemInfoGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос доступности встроенного в "ЦФТ - Нафигатор" WebView-модуля.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct EmbeddedInteractionAvailableCheck<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос на требование WebView-модуля в текущем контексте.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct EmbeddedInteractionRequiredCheck<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос URL-адреса ресурса WebView-модуля.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct EmbeddedInteractionGetResource<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Тип ответа при ошибке.
        #[serde(rename = "@ErrorResponseType", default, skip_serializing_if = "Option::is_none")]
        pub error_response_type: optional_text,
      }
    }

    request_struct! {
      $mode;
      /// Отправка сообщения в WebView-модуль.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct EmbeddedInteractionPost<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Наименование события запроса.
        #[serde(rename = "@Request", default, skip_serializing_if = "Option::is_none")]
        pub request: optional_text,
      }
    }

    request_struct! {
      $mode;
      /// Получение сообщения из WebView-модуля.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct EmbeddedInteractionGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Наименование события запроса.
        #[serde(rename = "@Request", default, skip_serializing_if = "Option::is_none")]
        pub request: optional_text,
      }
    }

    // Информация о пользователе

    request_struct! {
      $mode;
      /// Запрос базовой информации о пользователе.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct UserInfoGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос проверки привилегий пользователя.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct SystemUserPrivilegedGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос свойства профиля пользователя.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct UserProfilePropertyGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Имя свойства (например, `"SESSIONS_PER_USER"`).
        #[serde(rename = "@PropertyName")]
        pub property_name: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос проверки вхождения пользователя в группу.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct UserBelongsGroupCheck<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Идентификатор группы.
        #[serde(rename = "@GroupID")]
        pub group_id: text,
      }
    }

    // Отладка

    request_struct! {
      $mode;
      /// Запрос текста из отладочного канала (Pipe).
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct PipeTextGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Имя канала, например из поля `debug_pipe_name` ответа `Session`.
        #[serde(rename = "@PipeName")]
        pub pipe_name: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос отладочного текста.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct DebugTextGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Направление отладки.
        #[serde(rename = "@Direction")]
        pub direction: text,
      }
    }

    // Чтение LOB

    request_struct! {
      $mode;
      /// Запрос текстового содержимого CLOB.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct CLOBLoad<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Идентификатор объекта.
        #[serde(rename = "@ObjectID")]
        pub object_id: text,
        /// Короткое имя ТБП.
        #[serde(rename = "@ClassID")]
        pub class_id: text,
        /// Короткое имя колонки представления.
        #[serde(rename = "@Qualificator")]
        pub qualificator: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос бинарного содержимого BLOB.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct BLOBLoad<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Идентификатор объекта.
        #[serde(rename = "@ObjectID")]
        pub object_id: text,
        /// Короткое имя ТБП.
        #[serde(rename = "@ClassID")]
        pub class_id: text,
        /// Короткое имя колонки представления.
        #[serde(rename = "@Qualificator")]
        pub qualificator: text,
      }
    }

    // ТБП и их экземпляры

    request_struct! {
      $mode;
      /// Запрос ТБП и ключа архива для экземпляра.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct ObjectClassAndArchiveKeyGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Идентификатор объекта.
        #[serde(rename = "@ObjectID")]
        pub object_id: copy(i64),
        /// Идентификатор базового класса.
        #[serde(rename = "@BaseClassID")]
        pub base_class_id: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос обратных ссылок на экземпляр.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct ObjectBackwardReferencesGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Идентификатор объекта.
        #[serde(rename = "@ObjectID")]
        pub object_id: copy(i64),
        /// Идентификатор класса.
        #[serde(rename = "@ClassID")]
        pub class_id: text,
        /// Короткое имя ссылающегося класса, по которому фильтруются обратные ссылки.
        #[serde(rename = "@ReferenceClassID", default, skip_serializing_if = "Option::is_none")]
        pub reference_class_id: optional_text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос истории состояний объекта.
      #[derive(Default)]
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct ObjectStatesHistoryGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID", default, skip_serializing_if = "Option::is_none")]
        pub session_id: optional_text,
        /// Идентификатор объекта.
        #[serde(rename = "@ObjectID", default, skip_serializing_if = "Option::is_none")]
        pub object_id: copy(Option<i64>),
        /// Идентификатор класса.
        #[serde(rename = "@ClassID", default, skip_serializing_if = "Option::is_none")]
        pub class_id: optional_text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос истории значений реквизита объекта.
      #[derive(Default)]
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct ObjectValuesHistoryGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID", default, skip_serializing_if = "Option::is_none")]
        pub session_id: optional_text,
        /// Идентификатор объекта.
        #[serde(rename = "@ObjectID", default, skip_serializing_if = "Option::is_none")]
        pub object_id: copy(Option<i64>),
        /// Короткое имя реквизита.
        #[serde(rename = "@Qual", default, skip_serializing_if = "Option::is_none")]
        pub qual: optional_text,
        /// Идентификатор класса.
        #[serde(rename = "@ClassID", default, skip_serializing_if = "Option::is_none")]
        pub class_id: optional_text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос переходов состояний ТБП.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct ClassTransitionsGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Идентификатор класса.
        #[serde(rename = "@ClassID")]
        pub class_id: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос состояний ТБП.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct ClassStatesGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Идентификатор класса.
        #[serde(rename = "@ClassID")]
        pub class_id: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос проверки необходимости `CollectionID` для ТБП.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct ClassNeedCollectionIDCheck<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Идентификатор класса.
        #[serde(rename = "@ClassID")]
        pub class_id: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос дочерних ТБП.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct ClassChildrenGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Идентификатор класса.
        #[serde(rename = "@ClassID")]
        pub class_id: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос на получения списка ТБП.
      borrowed []
      pub struct ClassesGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Классы, сведения о которых нужно получить.
        #[serde(rename = "ClassInfo", default)]
        pub class_info: list(ClassInfo),
      }
    }

    request_struct! {
      $mode;
      /// Информация о ТБП для запроса списка ТБП.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct ClassInfo<'a> {
        /// Идентификатор класса.
        #[serde(rename = "@ClassID")]
        pub class_id: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос на получения информации об ТБП
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct ClassGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Идентификатор класса.
        #[serde(rename = "@ClassID")]
        pub class_id: text,
      }
    }

    // Операции

    request_struct! {
      $mode;
      /// Запрос операций ТБП.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct ClassMethodsGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Идентификатор класса.
        #[serde(rename = "@ClassID")]
        pub class_id: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос на открытие формы операции
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct MethodBegin<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Идентификатор метода.
        #[serde(rename = "@MethodID")]
        pub method_id: copy(i64),
      }
    }

    request_struct! {
      $mode;
      /// Запрос списка входных параметров операции
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct MethodParametersGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Идентификатор метода.
        #[serde(rename = "@MethodID")]
        pub method_id: copy(i64),
      }
    }

    request_struct! {
      $mode;
      /// Запрос списка публичных переменных операции
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct MethodVariablesGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Идентификатор метода.
        #[serde(rename = "@MethodID")]
        pub method_id: copy(i64),
      }
    }

    request_struct! {
      $mode;
      /// Запрос списка элементов формы операции
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct MethodControlsGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Идентификатор формы.
        #[serde(rename = "@FormID")]
        pub form_id: copy(i64),
      }
    }

    request_struct! {
      $mode;
      /// Запрос на получение клиент-скрипта операции
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct MethodClientScriptGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Идентификатор метода.
        #[serde(rename = "@MethodID")]
        pub method_id: copy(i64),
      }
    }

    request_struct! {
      $mode;
      /// Запрос вызова блока `Validate` операции (по умолчанию, при открытии формы).
      #[allow(clippy::struct_excessive_bools)]
      borrowed [#[derive(Copy)]]
      pub struct MethodValidateDefault<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Идентификатор метода.
        #[serde(rename = "@MethodID")]
        pub method_id: copy(i64),
        /// Значение переменной `P_INFO`.
        #[serde(rename = "@Info")]
        pub info: text,
        /// Флаг подтверждения транзакции.
        #[serde(rename = "@DoCommit")]
        pub do_commit: copy(bool),
        /// Идентификаторы экземпляров. В XML передаются через запятую.
        #[serde(rename = "@ObjectID", with = "comma_separated_numbers")]
        pub object_id: slice(i64),
        /// Идентификатор класса.
        #[serde(rename = "@ClassID")]
        pub class_id: text,
        /// Уровень отладки.
        #[serde(rename = "@DebugLevel")]
        pub debug_level: copy(u8),
        /// Вызывается ли операция из другой операции.
        #[serde(rename = "@IsCalledFromAnotherMethod")]
        pub is_called_from_another_method: copy(bool),
        /// Флаг только для чтения.
        #[serde(rename = "@ReadOnly")]
        pub read_only: copy(bool),
        /// Идентификатор ТБП для блокировки.
        #[serde(rename = "@LockObjectClassID", default, skip_serializing_if = "Option::is_none")]
        pub lock_object_class_id: optional_text,
        /// Получать ли отладочный текст.
        #[serde(rename = "@GetDebugText")]
        pub get_debug_text: copy(bool),
        /// Оптимизированные обновления грида.
        #[serde(rename = "@OptimizedGridUpdates")]
        pub optimized_grid_updates: copy(bool),
      }
    }

    request_default!(
      $mode,
      MethodValidateDefault,
      Self {
        session_id: Default::default(),
        method_id: Default::default(),
        class_id: Default::default(),
        info: Default::default(),
        do_commit: true,
        object_id: Default::default(),
        debug_level: 0,
        is_called_from_another_method: false,
        lock_object_class_id: None,
        read_only: false,
        get_debug_text: false,
        optimized_grid_updates: false,
      }
    );

    request_struct! {
      $mode;
      /// Запрос на вызов блока `Validate` операции при событии элемента формы.
      borrowed []
      pub struct MethodValidate<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Идентификатор метода.
        #[serde(rename = "@MethodID")]
        pub method_id: copy(i64),
        /// Тип события валидации. В XML передаётся `VALIDATE`.
        #[serde(rename = "@Type")]
        pub r#type: copy(ValidateType),
        /// Значение переменной `P_INFO`.
        #[serde(rename = "@Info")]
        pub info: text,
        /// Флаг подтверждения транзакции.
        #[serde(rename = "@DoCommit")]
        pub do_commit: copy(bool),
        /// Получать ли отладочный текст.
        #[serde(rename = "@GetDebugText")]
        pub get_debug_text: copy(bool),
        /// Оптимизированные обновления грида.
        #[serde(rename = "@OptimizedGridUpdates")]
        pub optimized_grid_updates: copy(bool),
        /// Состояния элементов формы.
        #[serde(
          rename = "ControlsStates",
          default,
          serialize_with = "unwrap_list::serialize",
          deserialize_with = "deserialize_control_states"
        )]
        pub controls_states: list(ControlState),
        /// Параметры PLP-вызовов.
        #[serde(
          rename = "PLPCallParameters",
          default,
          serialize_with = "unwrap_list::serialize",
          deserialize_with = "deserialize_plp_parameters"
        )]
        pub plpcall_parameters: list(PLPCallParameter),
      }
    }

    request_default!(
      $mode,
      MethodValidate,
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
    );

    request_struct! {
      $mode;
      /// Запрос на вызов блока `Execute` операции.
      borrowed []
      pub struct MethodExecute<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Идентификатор метода.
        #[serde(rename = "@MethodID")]
        pub method_id: copy(i64),
        /// Флаг подтверждения транзакции.
        #[serde(rename = "@DoCommit")]
        pub do_commit: copy(bool),
        /// Оптимизированные обновления грида.
        #[serde(rename = "@OptimizedGridUpdates")]
        pub optimized_grid_updates: copy(bool),
        /// Состояния элементов формы.
        #[serde(
          rename = "ControlsStates",
          default,
          serialize_with = "unwrap_list::serialize",
          deserialize_with = "deserialize_control_states"
        )]
        pub controls_states: list(ControlState),
        /// Параметры PLP-вызовов.
        #[serde(
          rename = "PLPCallParameters",
          default,
          serialize_with = "unwrap_list::serialize",
          deserialize_with = "deserialize_plp_parameters"
        )]
        pub plpcall_parameters: list(PLPCallParameter),
      }
    }

    request_default!(
      $mode,
      MethodExecute,
      Self {
        session_id: Default::default(),
        method_id: Default::default(),
        do_commit: true,
        optimized_grid_updates: false,
        controls_states: Vec::new(),
        plpcall_parameters: Vec::new(),
      }
    );

    request_struct! {
      $mode;
      /// Состояние элемента управления на форме.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct ControlState<'a> {
        /// Идентификатор элемента.
        #[serde(rename = "@ID")]
        pub id: copy(i64),
        /// Значение элемента.
        #[serde(rename = "@Value")]
        pub value: text,
      }
    }

    request_struct! {
      $mode;
      /// Константа для PLP-вызова.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct PLPConstant<'a> {
        /// Значение константы.
        #[serde(rename = "@Value")]
        pub value: text,
      }
    }

    request_struct! {
      $mode;
      /// Переменная для PLP-вызова.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct PLPVariable<'a> {
        /// Идентификатор метода.
        #[serde(rename = "@MethodID")]
        pub method_id: copy(i64),
        /// Имя переменной.
        #[serde(rename = "@Name")]
        pub name: text,
      }
    }

    request_struct! {
      $mode;
      /// Параметр для PLP-вызова.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct PLPParameter<'a> {
        /// Идентификатор метода.
        #[serde(rename = "@MethodID")]
        pub method_id: copy(i64),
        /// Имя параметра.
        #[serde(rename = "@Name")]
        pub name: text,
      }
    }

    request_enum! {
      $mode;
      /// Объединённый тип сущности для PLP вызова.
      borrowed [#[derive(Copy)]]
      pub enum PLPEntity<'a> {
        borrowed [#[serde(untagged)]]
        owned []
        PLPConstant(nested(PLPConstant)),
        borrowed [#[serde(untagged)]]
        owned []
        PLPVariable(nested(PLPVariable)),
        borrowed [#[serde(untagged)]]
        owned []
        PLPParameter(nested(PLPParameter)),
      }
    }

    request_struct! {
      $mode;
      /// Параметр PLP-вызова (источник и цель).
      borrowed []
      pub struct PLPCallParameter<'a> {
        /// Целевые сущности PLP.
        #[serde(rename = "TargetPLPCallItem", default, with = "unwrap_list")]
        pub target: list(PLPEntity),
        /// Исходные сущности PLP.
        #[serde(rename = "SourcePLPCallItem", default, with = "unwrap_list")]
        pub source: list(PLPEntity),
      }
    }

    request_struct! {
      $mode;
      /// Запрос на завершение выполнения операции (закрытие формы).
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct MethodEnd<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Идентификатор формы, полученный из `MethodBegin`.
        #[serde(rename = "@FrameID")]
        pub frame_id: copy(i64),
      }
    }

    // Представления и данные

    view_data_rows_request!($mode, ViewDataGet, "Запрос строк представления.");
    view_data_rows_request!(
      $mode,
      ViewDataGetCancelable,
      "Запрос строк представления с возможностью отмены."
    );
    view_data_request!($mode, ViewDataCountGet, "Запрос количества строк представления.", [#[derive(Default)]],);
    view_data_request!(
      $mode,
      ViewDataCountGetCancelable,
      "Запрос количества строк представления с возможностью отмены.",
      [#[derive(Default)]],
    );

    view_data_statistics_request!($mode, ViewDataStatisticsOnColumnGet, "Запрос статистики по колонке представления.");
    view_data_statistics_request!(
      $mode,
      ViewDataStatisticsOnColumnGetCancelable,
      "Запрос статистики по колонке представления с возможностью отмены."
    );

    view_data_job_request!($mode, ViewDataJobPing, "Проверка готовности строк представления.");
    view_data_job_request!($mode, ViewDataJobDelete, "Удаление задания выборки.");
    view_data_job_request!($mode, ViewDataCountJobPing, "Проверка готовности подсчёта строк.");
    view_data_job_request!($mode, ViewDataStatisticsOnColumnJobPing, "Проверка готовности статистики по колонке.");

    view_data_sum_columns_request!($mode, ViewDataSumColumnsGet, "Запрос сумм по колонкам представления.");
    view_data_sum_columns_request!(
      $mode,
      ViewDataSumColumnsGetCancelable,
      "Запрос сумм по колонкам представления с возможностью отмены."
    );

    request_struct! {
      $mode;
      /// Фильтр строк перед суммированием.
      #[derive(Default)]
      #[serde(deny_unknown_fields)]
      borrowed []
      pub struct ViewDataFilter<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID", default, skip_serializing_if = "Option::is_none")]
        pub session_id: optional_text,
        /// Фильтр по коллекции.
        #[serde(rename = "CollectionFilter", default, skip_serializing_if = "Option::is_none")]
        pub collection_filter: optional_nested(CollectionFilter),
        /// Фильтр по объекту.
        #[serde(rename = "ObjectFilter", default, skip_serializing_if = "Option::is_none")]
        pub object_filter: copy(Option<ObjectFilter>),
        /// Фильтр по классу.
        #[serde(rename = "ClassFilter", default, skip_serializing_if = "Option::is_none")]
        pub class_filter: optional_nested(ClassFilter),
        /// Пользовательский фильтр.
        #[serde(rename = "UserFilter", default, skip_serializing_if = "Option::is_none")]
        pub user_filter: optional_nested(UserFilter),
        /// Дополнительный фильтр.
        #[serde(rename = "AdditionalFilterBind", default, skip_serializing_if = "Option::is_none")]
        pub additional_filter_bind: optional_nested(AdditionalFilterBind),
        /// Фильтр по ссылкам на исходный объект.
        #[serde(rename = "ReferencingFilter", default, skip_serializing_if = "Option::is_none")]
        pub referencing_filter: optional_nested(ReferencingFilter),
      }
    }

    request_struct! {
      $mode;
      /// Фильтр строк, ссылающихся на исходный объект.
      #[derive(Default)]
      borrowed []
      pub struct ReferencingFilter<'a> {
        /// Идентификатор объекта, на который ссылаются строки.
        #[serde(rename = "@ReferencingObjectID", default, skip_serializing_if = "Option::is_none")]
        pub referencing_object_id: copy(Option<i64>),
        /// Колонки представления, содержащие ссылки.
        #[serde(rename = "ReferencingColumn", default, skip_serializing_if = "Vec::is_empty")]
        pub columns: list(ReferencingColumn),
      }
    }

    request_struct! {
      $mode;
      /// Колонка представления со ссылкой на исходный объект.
      #[derive(Default)]
      borrowed []
      pub struct ReferencingColumn<'a> {
        /// Имя колонки в представлении.
        #[serde(rename = "@Name", default, skip_serializing_if = "Option::is_none")]
        pub name: optional_text,
      }
    }

    request_struct! {
      $mode;
      /// Колонки, значения которых надо просуммировать.
      #[derive(Default)]
      borrowed []
      pub struct SumColumns<'a> {
        /// Список колонок для суммирования.
        #[serde(rename = "SumColumn", default, skip_serializing_if = "Vec::is_empty")]
        pub columns: list(SumColumn),
      }
    }

    request_struct! {
      $mode;
      /// Колонка для суммирования.
      #[derive(Default)]
      borrowed []
      pub struct SumColumn<'a> {
        /// Имя колонки в представлении.
        #[serde(rename = "@NameInView", default, skip_serializing_if = "Option::is_none")]
        pub name_in_view: optional_text,
        /// Имя колонки в результате.
        #[serde(rename = "@NameInSelect", default, skip_serializing_if = "Option::is_none")]
        pub name_in_select: optional_text,
        /// Точность суммы в формате сервера.
        #[serde(rename = "@Precision", default, skip_serializing_if = "Option::is_none")]
        pub precision: optional_text,
      }
    }

    request_struct! {
      $mode;
      /// Колонки, по которым надо сгруппировать строки.
      #[derive(Default)]
      borrowed []
      pub struct GroupColumns<'a> {
        /// Список колонок для группировки.
        #[serde(rename = "GroupColumn", default, skip_serializing_if = "Vec::is_empty")]
        pub columns: list(GroupColumn),
      }
    }

    request_struct! {
      $mode;
      /// Колонка для группировки.
      #[derive(Default)]
      borrowed []
      pub struct GroupColumn<'a> {
        /// Имя колонки в представлении.
        #[serde(rename = "@NameInView", default, skip_serializing_if = "Option::is_none")]
        pub name_in_view: optional_text,
        /// Имя колонки в результате.
        #[serde(rename = "@NameInSelect", default, skip_serializing_if = "Option::is_none")]
        pub name_in_select: optional_text,
      }
    }

    request_struct! {
      $mode;
      /// Фильтр по коллекции.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct CollectionFilter<'a> {
        /// Идентификатор коллекции.
        #[serde(rename = "@CollectionID")]
        pub collection_id: text,
      }
    }

    request_struct! {
      $mode;
      /// Фильтр по классам.
      borrowed []
      pub struct ClassFilter<'a> {
        /// Классы, по которым выполняется фильтрация.
        #[serde(rename = "ClassInfo", default)]
        pub class_info: list(ClassInfo),
      }
    }

    request_struct! {
      $mode;
      /// Дополнительная привязка фильтра для представления.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct AdditionalFilterBind<'a> {
        /// Условие фильтрации (SQL-подобное выражение).
        #[serde(rename = "@Clause")]
        pub clause: text,
      }
    }

    request_struct! {
      $mode;
      /// Простой фильтр для представления.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct SimpleFilter<'a> {
        /// Имя колонки.
        #[serde(rename = "@ColumnName")]
        pub column_name: text,
        /// Оператор сравнения (например, "=", "LIKE").
        #[serde(rename = "@Operator")]
        pub operator: text,
        /// Значение для сравнения.
        #[serde(rename = "@Value", default, skip_serializing_if = "Option::is_none")]
        pub value: optional_text,
      }
    }

    request_struct! {
      $mode;
      /// Регистронезависимый фильтр для представления.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct CaseInsensitiveFilter<'a> {
        /// Имя колонки.
        #[serde(rename = "@ColumnName")]
        pub column_name: text,
        /// Оператор сравнения.
        #[serde(rename = "@Operator")]
        pub operator: text,
        /// Значение для сравнения.
        #[serde(rename = "@Value", default, skip_serializing_if = "Option::is_none")]
        pub value: optional_text,
      }
    }

    request_struct! {
      $mode;
      /// Фильтр для сравнения числовых значений с округлением.
      borrowed [#[derive(Deserialize)]]
      pub struct RoundFilter<'a> {
        /// Имя колонки.
        #[serde(rename = "@ColumnName")]
        pub column_name: text,
        /// Оператор сравнения.
        #[serde(rename = "@Operator")]
        pub operator: text,
        /// Значение для сравнения.
        #[serde(rename = "@Value", default, skip_serializing_if = "Option::is_none")]
        pub value: optional_text,
        /// Точность округления.
        #[serde(rename = "@Precision", default, skip_serializing_if = "Option::is_none")]
        pub precision: optional_text,
      }
    }

    request_struct! {
      $mode;
      /// Фильтр для сравнения дат.
      borrowed [#[derive(Deserialize)]]
      pub struct DateFilter<'a> {
        /// Имя колонки.
        #[serde(rename = "@ColumnName")]
        pub column_name: text,
        /// Оператор сравнения.
        #[serde(rename = "@Operator")]
        pub operator: text,
        /// Значение для сравнения.
        #[serde(rename = "@Value", default, skip_serializing_if = "Option::is_none")]
        pub value: optional_text,
        /// Формат даты в значении для сравнения.
        #[serde(rename = "@Format", default, skip_serializing_if = "Option::is_none")]
        pub format: optional_text,
      }
    }

    request_enum! {
      $mode;
      /// Объединённый тип фильтра для представления.
      borrowed []
      pub enum Filter<'a> {
        /// Логический фильтр "AND".
        #[serde(rename = "AND", with = "unwrap_list")]
        borrowed []
        owned []
        And(list(Filter)),
        /// Логический фильтр "OR".
        #[serde(rename = "OR", with = "unwrap_list")]
        borrowed []
        owned []
        Or(list(Filter)),
        borrowed [#[serde(untagged)]]
        owned [#[serde(rename = "SimpleFilter")]]
        Simple(nested(SimpleFilter)),
        borrowed [#[serde(untagged)]]
        owned [#[serde(rename = "CaseInsensitiveFilter")]]
        CaseInsensitive(nested(CaseInsensitiveFilter)),
        /// Фильтр с округлением.
        borrowed [#[serde(untagged)]]
        owned [#[serde(rename = "RoundFilter")]]
        Round(nested(RoundFilter)),
        /// Фильтр по дате.
        borrowed [#[serde(untagged)]]
        owned [#[serde(rename = "DateFilter")]]
        Date(nested(DateFilter)),
      }
    }

    request_struct! {
      $mode;
      /// Пользовательский фильтр для представления.
      borrowed []
      pub struct UserFilter<'a> {
        /// Дополнительное условие фильтрации.
        #[serde(rename = "@ExtraFilter", default, skip_serializing_if = "Option::is_none")]
        pub extra_filter: optional_text,
        /// Условия по колонкам, в том числе группы `AND` и `OR`.
        #[serde(rename = "$value", default)]
        pub filters: list(Filter),
      }
    }

    request_struct! {
      $mode;
      /// Запрос колонок представления.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct ViewColumnsGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Идентификатор представления.
        #[serde(rename = "@ViewID")]
        pub view_id: copy(i64),
      }
    }

    request_struct! {
      $mode;
      /// Запрос представлений ТБП.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct ClassViewsGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Идентификатор класса.
        #[serde(rename = "@ClassID")]
        pub class_id: text,
      }
    }

    // Навигация, справочники и меню

    request_struct! {
      $mode;
      /// Запрос списка справочников.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct GuidesGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос групп справочников.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct GuidesGroupsGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос списка всех ТБП (не справочников) системы.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct TypesGet<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
      }
    }

    // Блокировки

    request_struct! {
      $mode;
      /// Описание экземпляра для блокировки.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct Object<'a> {
        /// Идентификатор экземпляра.
        #[serde(rename = "@ID")]
        pub id: copy(i64),
        /// Идентификатор класса.
        #[serde(rename = "@ClassID")]
        pub class_id: text,
      }
    }

    request_struct! {
      $mode;
      /// Запрос на блокировку одного или нескольких экземпляров.
      borrowed []
      pub struct ObjectsLock<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// Объекты для блокировки (один или несколько).
        #[serde(rename = "Object", default)]
        pub objects: list(Object),
      }
    }

    request_struct! {
      $mode;
      /// Запрос на разблокировку экземпляров.
      borrowed [#[derive(Copy, Deserialize)]]
      pub struct ObjectsUnlock<'a> {
        /// Идентификатор сессии.
        #[serde(rename = "@SessionID")]
        pub session_id: text,
        /// `true` снимает все блокировки, `false` снимает только блокировки текущей сессии.
        #[serde(
          rename = "@ClearAllLocks",
          default,
          skip_serializing_if = "Option::is_none",
          with = "string_as_option_bool"
        )]
        pub clear_all_locks: copy(Option<bool>),
      }
    }

    request_body! { $mode;
      shared [AuthenticationURLGet, ProtocolInfoGet, SessionInit];
      paired [
        Disconnect,
        SystemServerVersionGet,
        SystemCoreInfoGet,
        SystemContextInfoGet,
        SystemSettingsGet,
        SystemSettingGet,
        NovoAllowedCheck,
        SystemOptionEnabledCheck,
        NetworkInformationSet,
        SystemNetAddressSet,
        SystemInfoGet,
        SystemLimitGet,
        SystemContextGet,
        SystemApplicationNameGet,
        ContextInformationAvailableCheck,
        SystemHelpSystemInfoGet,
        EmbeddedInteractionAvailableCheck,
        EmbeddedInteractionRequiredCheck,
        EmbeddedInteractionGetResource,
        EmbeddedInteractionPost,
        EmbeddedInteractionGet,
        UserInfoGet,
        SystemUserPrivilegedGet,
        UserProfilePropertyGet,
        UserBelongsGroupCheck,
        PipeTextGet,
        DebugTextGet,
        ObjectClassAndArchiveKeyGet,
        ObjectBackwardReferencesGet,
        ObjectStatesHistoryGet,
        ObjectValuesHistoryGet,
        ClassTransitionsGet,
        ClassStatesGet,
        ClassNeedCollectionIDCheck,
        ClassChildrenGet,
        ClassesGet,
        ClassGet,
        ClassMethodsGet,
        MethodBegin,
        MethodParametersGet,
        MethodVariablesGet,
        MethodControlsGet,
        MethodClientScriptGet,
        MethodValidateDefault,
        MethodValidate,
        MethodExecute,
        MethodEnd,
        ViewDataGet,
        ViewDataGetCancelable,
        ViewDataCountGet,
        ViewDataCountGetCancelable,
        ViewDataStatisticsOnColumnGet,
        ViewDataStatisticsOnColumnGetCancelable,
        ViewDataStatisticsOnColumnJobPing,
        ViewDataCountJobPing,
        ViewDataJobPing,
        ViewDataJobDelete,
        ViewDataSumColumnsGet,
        ViewDataSumColumnsGetCancelable,
        ViewColumnsGet,
        ClassViewsGet,
        GuidesGet,
        GuidesGroupsGet,
        TypesGet,
        ObjectsLock,
        ObjectsUnlock,
      ]
    }
  };
}
