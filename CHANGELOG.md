# История изменений

Формат основан на [Keep a Changelog](https://keepachangelog.com/ru/1.0.0/)

## [Unreleased]

## [0.7.0] - 2026-12-25

### Исправлено

- **Несовместимое изменение:** поле `hint` в `ViewDataGet` и `ViewDataGetCancelable` теперь имеет тип `Option<&str>` (в `requests::owned` — `Option<String>`). По умолчанию атрибут `Hint` не отправляется. Чтобы сохранить прежнее поведение, явно передайте `Some("FIRST_ROWS")` (или `Some("FIRST_ROWS".to_owned())` для владеющей модели).
- **Несовместимое изменение:** `Column::qual` теперь имеет тип `Option<String>`. Метаданные колонки успешно разбираются, даже если XML-атрибут `Qual` отсутствует.
- **Несовместимое изменение:** `responses::Error::body` теперь имеет тип `Option<ServerErrorInfo>`, а `Error::Api::details` — `Option<String>`. Если сервер не передал `ServerErrorInfo`, клиент возвращает `Error::Api` с `details: None`.

## [0.6.0] - 2026-12-23

### Добавлено

- `ReferencingFilter` и `ReferencingColumn` для выборки, подсчёта, статистики и сумм по объектам, ссылающимся на исходный объект. Фильтр поддерживают обычные и отменяемые запросы, включая модели `requests::owned`.
- Опциональный фильтр `ReferenceClassID` в запросе `ObjectBackwardReferencesGet`, включая модель `requests::owned`.

### Изменено

- **Несовместимое изменение:** `MethodType`, `ReferenceType`, `Direction`, `ControlType`, `ColumnBase`, `Align`, `Invisible`, `Logging` и `BaseClassID` сохраняют неизвестные значения метаданных как `Unknown(String)`. Типы больше не реализуют `Copy`, а `Align` и `Invisible` нельзя привести к `u8` через `as`. XML-коды известных вариантов не изменились.
- **Несовместимое изменение:** `Client::object_backward_references_get` и `Client::object_class_and_archive_key_get` принимают ссылки на `ObjectBackwardReferencesGet` и `ObjectClassAndArchiveKeyGet` вместо отдельных аргументов.
- **Несовместимое изменение:** поля `BackwardReference` теперь имеют тип `Option<String>`. `BackwardReferences` собирает только элементы `BackwardReference`; при их отсутствии список пуст.
- Обновлены зависимости `quick-xml` и `tokio`.

## [0.5.0] - 2026-12-19

### Добавлено

- Команды `ViewDataGet` и `ViewDataCountGet` для получения строк и их количества без создания отменяемого задания. `Client::view_data_count_get` возвращает `None`, если в ответе нет атрибута `Value` [@Falldot].
- Команды `ViewDataSumColumnsGet` и `ViewDataSumColumnsGetCancelable` для расчёта сумм по колонкам представления с фильтрацией и группировкой; `ViewDataStatisticsOnColumnGet` и `ViewDataStatisticsOnColumnGetCancelable` для получения статистики по одной колонке [@Falldot].
- Команды `ViewDataJobPing`, `ViewDataCountJobPing` и `ViewDataStatisticsOnColumnJobPing` для опроса отменяемых заданий представлений и `ViewDataJobDelete` для их отмены [@Falldot].
- Фильтры представлений `RoundFilter` и `DateFilter`, а также опциональное поле `use_archive_view` для чтения строк и подсчёта их количества, в том числе в отменяемых запросах [@Falldot].
- Методы `Client::clob_load` и `Client::blob_load` для чтения LOB: CLOB возвращается как текст, BLOB — как строка Base64 [@Falldot].
- Методы `Client::object_states_history_get` и `Client::object_values_history_get` для получения истории состояний объекта и значений его реквизита [@Falldot].

### Изменено

- **Несовместимое изменение:** `Client::view_data_get_cancelable` возвращает `ViewData` вместо `Vec<Row>`, а `Client::view_data_count_get_cancelable` — `CountCancelable` вместо `i64`. Оба ответа содержат опциональные `job` и `next_ping_timeout`; поле `CountCancelable::value` теперь имеет тип `Option<i64>` [@Falldot].
- **Несовместимое изменение:** новые варианты публичных перечислений запросов, ответов и фильтров нужно учесть при pattern matching [@Falldot].
- Обновлены справочник XML-протокола и примеры работы с представлениями [@Falldot].
- Теперь тесты запускаются с одинаковыми проверками через WireMock или локальный сервер приложений [@Falldot].
- Обновлены зависимости `serde`, `tracing`, `rstest`, `tokio` и `tracing-subscriber` [@Falldot].

## [0.4.0] - 2026-12-14

### Добавлено

- Метод `Client::view_data_count_get_cancelable` и запрос `ViewDataCountGetCancelable` для получения количества строк представления с учётом фильтров [@Falldot].
- Опциональное поле `order_by` в `ViewDataGetCancelable` для сортировки строк представления [@Falldot].
- Опциональные поля `collection_filter` и `class_filter` для фильтрации по коллекции и классам в `ViewDataGetCancelable` и `ViewDataCountGetCancelable` [@Falldot].
- Модуль `requests::owned` с владеющими типами для десериализации входящих XML-запросов. `owned::Request` определяет команду по первому элементу внутри `<Request>`. Для перехода между клиентскими и владеющими типами доступны `into_owned()` и `as_borrowed()` [@Falldot].
- [Справочник по XML-протоколу 2MCA и поддержке команд в Rust](docs/protocol.md) [@Falldot].

### Изменено

- **Несовместимое изменение:** `Client::classes_get` и `Client::objects_lock` теперь принимают `&ClassesGet<'_>` и `&ObjectsLock<'_>` соответственно вместо отдельных аргументов с идентификатором сессии и срезом. Поля `ClassesGet::class_info` и `ObjectsLock::objects` теперь хранят `Vec` вместо срезов [@Falldot].
- Уточнены описания параметров, возвращаемых значений и ошибок в документации API [@Falldot].
- Расширен список версий модулей, с которыми тестировалась библиотека [@Falldot].
- Обновлены зависимости: `quick-xml`, `reqwest` и `thiserror` [@Falldot].

### Исправлено

- Булевы значения в полях XML-ответов, использующих `string_as_bool`, теперь сериализуются как `true` и `false` вместо `1` и `0` [@Falldot].

## [0.3.0] - 2026-08-10

### Добавлено

- Новые методы API:
  `system_info_get`, `system_limit_get`, `system_context_get`, `system_application_name_get`, `system_help_system_info_get`
  `embedded_interaction_available_check`, `embedded_interaction_required_check`, `embedded_interaction_get_resource`
  `context_information_available_check`, `embedded_interaction_post`, `embedded_interaction_get` [@Falldot].

### Изменено

- `system_info_get` и `system_context_get` теперь возвращают `Option<String>` вместо `String` (может отсутствовать) [@Falldot].
- `user_belongs_group_check`, `class_need_collection_id_check` теперь возвращают `String` [@Falldot].
- Расширены допустимые значения для типов `Invisible` и `Logging` [@Falldot].
- Поле `parent_id` структуры `Control` теперь десериализуется как `String` [@Falldot].
- Десериализация булевых значений теперь регистронезависима [@Falldot].

### Исправлено

- Неправильная XML сериализация булевых значений для структур запросов и ответов [@Falldot].

## [0.2.0] - 2026-08-03

### Добавлено

- Метод API `SystemContextInfoGet` [@Falldot].

### Изменено

- Переход с срезов на владеющие `Vec` для структур запросов [@Falldot].
- Изменены значения по умолчанию для некоторых запросов [@Falldot]:
  - `is_called_from_another_method` теперь `false` для `MethodValidateDefault`;
  - `get_debug_text` теперь `false` для `MethodValidateDefault` и `MethodValidate`;
  - `optimized_grid_updates` теперь `false` для `MethodValidate`.
- Обновлен пример из `./examples/fp_tune.rs` в соответствии с последними изменениями API [@Falldot].
- Обновлены примеры из `README` в соответствии с последними изменениями API [@Falldot].
- Расширен список версий модулей, с которыми тестировалась библиотека [@Falldot].

### Исправлено

- Неправильная XML сериализация для структур запросов [@Falldot].

## [0.1.1] - 2026-07-28

### Изменено

- Больше стандартных derive-макросов всем структурам туда, где это возможно [@Falldot].
