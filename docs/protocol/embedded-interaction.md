# Встроенное взаимодействие

[Содержание протокола](../protocol.md)

## Поддержка в Rust

| Запрос XML | Запрос Rust | Успешный ответ XML | Ответ Rust | Статус |
| --- | --- | --- | --- | :---: |
| [`EmbeddedInteractionAvailableCheck`](#xml-embeddedinteractionavailablecheck) | ✅ `EmbeddedInteractionAvailableCheck` | [`CheckResult`](xml-structures.md#xml-checkresult) | ✅ `CheckResult` | ✅ |
| [`EmbeddedInteractionGet`](#xml-embeddedinteractionget) | ⚠️ `EmbeddedInteractionGet` | [`CheckResult`](xml-structures.md#xml-checkresult) | ✅ `CheckResult` | ⚠️ |
| [`EmbeddedInteractionGetResource`](#xml-embeddedinteractiongetresource) | ✅ `EmbeddedInteractionGetResource` | [`StreamData`](xml-structures.md#xml-streamdata) | ✅ `StreamData` | ✅ |
| [`EmbeddedInteractionPost`](#xml-embeddedinteractionpost) | ⚠️ `EmbeddedInteractionPost` | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ⚠️ |
| [`EmbeddedInteractionRequiredCheck`](#xml-embeddedinteractionrequiredcheck) | ✅ `EmbeddedInteractionRequiredCheck` | [`CheckResult`](xml-structures.md#xml-checkresult) | ✅ `CheckResult` | ✅ |

## Команды

### `EmbeddedInteractionAvailableCheck`

Проверяет доступность встроенного взаимодействия.

**Запрос**

```xml
<Request>
  <EmbeddedInteractionAvailableCheck SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <CheckResult Value="text"/>
</Response>
```

Результат проверки.

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат                                                                                           |
| -------- | -------- | -------- | :-------: | ------------------------------------------------------------------------------------------------------------- |
| `@Value` | `string` | `String` | `1`       | Результат проверки. Возможные значения зависят от команды. Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-embeddedinteractionavailablecheck) и [ответа](xml-structures.md#xml-checkresult).

### `EmbeddedInteractionGet`

Получает сообщение из WebView-модуля.

**Запрос**

```xml
<Request>
  <EmbeddedInteractionGet SessionID="session-id" Request="text"/>
</Request>
```

| XML          | Тип XML  | Тип Rust          | Кратность | Назначение / формат                           |
| ------------ | -------- | ----------------- | :-------: | --------------------------------------------- |
| `@SessionID` | `string` | `&'a str`         | `0..1`    | Идентификатор сессии.                         |
| `@Request`   | `string` | `Option<&'a str>` | `0..1`    | Тип запроса к WebView-модулю, например `VER`. |

**Успешный ответ**

```xml
<Response>
  <CheckResult Value="text"/>
</Response>
```

Результат проверки.

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат                                                                                           |
| -------- | -------- | -------- | :-------: | ------------------------------------------------------------------------------------------------------------- |
| `@Value` | `string` | `String` | `1`       | Результат проверки. Возможные значения зависят от команды. Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-embeddedinteractionget) и [ответа](xml-structures.md#xml-checkresult).

### `EmbeddedInteractionGetResource`

Возвращает URL ресурса для встроенного взаимодействия.

**Запрос**

```xml
<Request>
  <EmbeddedInteractionGetResource SessionID="session-id"/>
</Request>
```

| XML                  | Тип XML  | Тип Rust          | Кратность | Назначение / формат                             |
| -------------------- | -------- | ----------------- | :-------: | ----------------------------------------------- |
| `@SessionID`         | `string` | `&'a str`         | `0..1`    | Идентификатор сессии.                           |
| `@ErrorResponseType` | `string` | `Option<&'a str>` | `0..1`    | Тип ответа при ошибке. Поле есть в Rust-модели. |

**Успешный ответ**

```xml
<Response>
  <StreamData URL="text"/>
</Response>
```

URL передачи данных.

| XML    | Тип XML  | Тип Rust | Кратность | Назначение / формат                                                                              |
| ------ | -------- | -------- | :-------: | ------------------------------------------------------------------------------------------------ |
| `@URL` | `string` | `String` | `1`       | Адрес отдельного запроса для передачи данных. Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-embeddedinteractiongetresource) и [ответа](xml-structures.md#xml-streamdata).

### `EmbeddedInteractionPost`

Отправляет сообщение в WebView-модуль.

**Запрос**

```xml
<Request>
  <EmbeddedInteractionPost SessionID="session-id" Request="text"/>
</Request>
```

| XML          | Тип XML  | Тип Rust          | Кратность | Назначение / формат                                           |
| ------------ | -------- | ----------------- | :-------: | ------------------------------------------------------------- |
| `@SessionID` | `string` | `&'a str`         | `0..1`    | Идентификатор сессии.                                         |
| `@Request`   | `string` | `Option<&'a str>` | `0..1`    | Тип сообщения для WebView-модуля, например `ExitApplication`. |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Подтверждение выполнения.

Структура [запроса](#xml-embeddedinteractionpost) и [ответа](xml-structures.md#xml-done).

### `EmbeddedInteractionRequiredCheck`

Проверяет, требуется ли встроенное взаимодействие.

**Запрос**

```xml
<Request>
  <EmbeddedInteractionRequiredCheck SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <CheckResult Value="text"/>
</Response>
```

Результат проверки.

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат                                                                                           |
| -------- | -------- | -------- | :-------: | ------------------------------------------------------------------------------------------------------------- |
| `@Value` | `string` | `String` | `1`       | Результат проверки. Возможные значения зависят от команды. Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-embeddedinteractionrequiredcheck) и [ответа](xml-structures.md#xml-checkresult).

## XML-структуры

<a name="xml-embeddedinteractionavailablecheck"></a>

### `EmbeddedInteractionAvailableCheck`

```xml
<EmbeddedInteractionAvailableCheck SessionID="session-id"/>
```

Проверяет доступность встроенного взаимодействия.

Rust: [`requests::EmbeddedInteractionAvailableCheck`](../../src/requests.rs). Запрос доступности встроенного в "ЦФТ - Нафигатор" WebView-модуля.

```rust
pub struct EmbeddedInteractionAvailableCheck<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |

<a name="xml-embeddedinteractionget"></a>

### `EmbeddedInteractionGet`

```xml
<EmbeddedInteractionGet SessionID="session-id" Request="text"/>
```

Rust: [`requests::EmbeddedInteractionGet`](../../src/requests.rs). Получает сообщение из WebView-модуля.

```rust
pub struct EmbeddedInteractionGet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  #[serde(rename = "@Request", default, skip_serializing_if = "Option::is_none")]
  pub request: Option<&'a str>,
}
```

| XML          | Тип XML  | Тип Rust          | Кратность | Назначение / формат                           |
| ------------ | -------- | ----------------- | :-------: | --------------------------------------------- |
| `@SessionID` | `string` | `&'a str`         | `0..1`    | Идентификатор сессии.                         |
| `@Request`   | `string` | `Option<&'a str>` | `0..1`    | Тип запроса к WebView-модулю, например `VER`. |

<a name="xml-embeddedinteractiongetresource"></a>

### `EmbeddedInteractionGetResource`

```xml
<EmbeddedInteractionGetResource SessionID="session-id"/>
```

Возвращает URL ресурса для встроенного взаимодействия.

Rust: [`requests::EmbeddedInteractionGetResource`](../../src/requests.rs). Запрос URL-адреса ресурса WebView-модуля.

```rust
pub struct EmbeddedInteractionGetResource<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  #[serde(rename = "@ErrorResponseType", default, skip_serializing_if = "Option::is_none")]
  pub error_response_type: Option<&'a str>,
}
```

| XML                  | Тип XML  | Тип Rust          | Кратность | Назначение / формат                             |
| -------------------- | -------- | ----------------- | :-------: | ----------------------------------------------- |
| `@SessionID`         | `string` | `&'a str`         | `0..1`    | Идентификатор сессии.                           |
| `@ErrorResponseType` | `string` | `Option<&'a str>` | `0..1`    | Тип ответа при ошибке. Поле есть в Rust-модели. |

<a name="xml-embeddedinteractionpost"></a>

### `EmbeddedInteractionPost`

```xml
<EmbeddedInteractionPost SessionID="session-id" Request="text"/>
```

Rust: [`requests::EmbeddedInteractionPost`](../../src/requests.rs). Отправляет сообщение в WebView-модуль.

```rust
pub struct EmbeddedInteractionPost<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  #[serde(rename = "@Request", default, skip_serializing_if = "Option::is_none")]
  pub request: Option<&'a str>,
}
```

| XML          | Тип XML  | Тип Rust          | Кратность | Назначение / формат                                           |
| ------------ | -------- | ----------------- | :-------: | ------------------------------------------------------------- |
| `@SessionID` | `string` | `&'a str`         | `0..1`    | Идентификатор сессии.                                         |
| `@Request`   | `string` | `Option<&'a str>` | `0..1`    | Тип сообщения для WebView-модуля, например `ExitApplication`. |

<a name="xml-embeddedinteractionrequiredcheck"></a>

### `EmbeddedInteractionRequiredCheck`

```xml
<EmbeddedInteractionRequiredCheck SessionID="session-id"/>
```

Проверяет, требуется ли встроенное взаимодействие.

Rust: [`requests::EmbeddedInteractionRequiredCheck`](../../src/requests.rs). Запрос на требование WebView-модуля в текущем контексте.

```rust
pub struct EmbeddedInteractionRequiredCheck<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |
