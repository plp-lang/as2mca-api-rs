# Контекстная информация

[Содержание протокола](../protocol.md)

## Поддержка в Rust

| Запрос XML | Запрос Rust | Успешный ответ XML | Ответ Rust | Статус |
| --- | --- | --- | --- | :---: |
| [`ContextInformationAvailableCheck`](#xml-contextinformationavailablecheck) | ✅ `ContextInformationAvailableCheck` | [`CheckResult`](xml-structures.md#xml-checkresult) | ✅ `CheckResult` | ✅ |
| [`ContextInformationDataGet`](#xml-contextinformationdataget) | ❌ | [`ContextInformationDataGetResult`](#xml-contextinformationdatagetresult) | ❌ | ❌ |
| [`ContextInformationFeedbackSet`](#xml-contextinformationfeedbackset) | ❌ | [`CheckResult`](xml-structures.md#xml-checkresult) | ✅ `CheckResult` | ❌ |
| [`ContextInformationRemindLater`](#xml-contextinformationremindlater) | ❌ | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ❌ |
| [`ContextInformationStandardCommentsGet`](#xml-contextinformationstandardcommentsget) | ❌ | [`ContextInformationStandardCommentsGetResult`](#xml-contextinformationstandardcommentsgetresult) | ❌ | ❌ |

## Команды

### `ContextInformationAvailableCheck`

Проверяет доступность контекстной информации.

**Запрос**

```xml
<Request>
  <ContextInformationAvailableCheck SessionID="session-id"/>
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

Структура [запроса](#xml-contextinformationavailablecheck) и [ответа](xml-structures.md#xml-checkresult).

### `ContextInformationDataGet`

Возвращает контекстную информацию.

**Запрос**

```xml
<Request>
  <ContextInformationDataGet SessionID="session-id" MethodID="method-id" Types="text"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@MethodID`  | `string` | —        | `0..1`    | Идентификатор метода. |
| `@Types`     | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <ContextInformationDataGetResult>
    <ContextInformationData
      ControlID="text" Headline="text" Description="text" Link="text" Settings="text"
      Context="text"/>
  </ContextInformationDataGetResult>
</Response>
```

| XML                      | Тип XML                                                 | Тип Rust | Кратность | Назначение / формат |
| ------------------------ | ------------------------------------------------------- | -------- | :-------: | ------------------- |
| `ContextInformationData` | [`ContextInformationData`](#xml-contextinformationdata) | —        | `0..*`    |                     |

Поля вложенных элементов: [`ContextInformationDataGetResult`](#xml-contextinformationdatagetresult).

Структура [запроса](#xml-contextinformationdataget) и [ответа](#xml-contextinformationdatagetresult).

### `ContextInformationFeedbackSet`

Сохраняет отзыв о контекстной информации.

**Запрос**

```xml
<Request>
  <ContextInformationFeedbackSet
    SessionID="session-id" Context="text" Feedback="text" FeedbackOther="text"
    Rating="1" ClassID="class-id" ShortName="text" ControlID="text"/>
</Request>
```

| XML              | Тип XML  | Тип Rust | Кратность | Назначение / формат                |
| ---------------- | -------- | -------- | :-------: | ---------------------------------- |
| `@SessionID`     | `string` | —        | `0..1`    | Идентификатор сессии.              |
| `@Context`       | `string` | —        | `0..1`    |                                    |
| `@Feedback`      | `string` | —        | `0..1`    |                                    |
| `@FeedbackOther` | `string` | —        | `0..1`    |                                    |
| `@Rating`        | `int`    | —        | `1`       |                                    |
| `@ClassID`       | `string` | —        | `0..1`    | Идентификатор класса.              |
| `@ShortName`     | `string` | —        | `0..1`    |                                    |
| `@ControlID`     | `string` | —        | `0..1`    | Идентификатор элемента управления. |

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

Структура [запроса](#xml-contextinformationfeedbackset) и [ответа](xml-structures.md#xml-checkresult).

### `ContextInformationRemindLater`

Откладывает напоминание.

**Запрос**

```xml
<Request>
  <ContextInformationRemindLater
    SessionID="session-id" Context="text" ClassID="class-id" ShortName="text"
    ControlID="text"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат                |
| ------------ | -------- | -------- | :-------: | ---------------------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии.              |
| `@Context`   | `string` | —        | `0..1`    |                                    |
| `@ClassID`   | `string` | —        | `0..1`    | Идентификатор класса.              |
| `@ShortName` | `string` | —        | `0..1`    |                                    |
| `@ControlID` | `string` | —        | `0..1`    | Идентификатор элемента управления. |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Подтверждение выполнения.

Структура [запроса](#xml-contextinformationremindlater) и [ответа](xml-structures.md#xml-done).

### `ContextInformationStandardCommentsGet`

Возвращает стандартные комментарии для отзыва.

**Запрос**

```xml
<Request>
  <ContextInformationStandardCommentsGet SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <ContextInformationStandardCommentsGetResult StandardComments="text"/>
</Response>
```

| XML                 | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------------------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@StandardComments` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-contextinformationstandardcommentsget) и [ответа](#xml-contextinformationstandardcommentsgetresult).

## XML-структуры

<a name="xml-contextinformationavailablecheck"></a>

### `ContextInformationAvailableCheck`

```xml
<ContextInformationAvailableCheck SessionID="session-id"/>
```

Проверяет доступность контекстной информации.

Rust: [`requests::ContextInformationAvailableCheck`](../../src/requests.rs). Запрос на доступность контекстной информации.

```rust
pub struct ContextInformationAvailableCheck<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |

<a name="xml-contextinformationdata"></a>

### `ContextInformationData`

```xml
<ContextInformationData
  ControlID="text" Headline="text" Description="text" Link="text" Settings="text"
  Context="text"/>
```

Отдельного типа в библиотеке нет.

| XML            | Тип XML  | Тип Rust | Кратность | Назначение / формат                                                                   |
| -------------- | -------- | -------- | :-------: | ------------------------------------------------------------------------------------- |
| `@ControlID`   | `string` | —        | `1`       | Идентификатор элемента управления. Если значение не задано, передаётся пустая строка. |
| `@Headline`    | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка.                                    |
| `@Description` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка.                                    |
| `@Link`        | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка.                                    |
| `@Settings`    | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка.                                    |
| `@Context`     | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка.                                    |

<a name="xml-contextinformationdataget"></a>

### `ContextInformationDataGet`

```xml
<ContextInformationDataGet SessionID="session-id" MethodID="method-id" Types="text"/>
```

Возвращает контекстную информацию.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@MethodID`  | `string` | —        | `0..1`    | Идентификатор метода. |
| `@Types`     | `string` | —        | `0..1`    |                       |

<a name="xml-contextinformationdatagetresult"></a>

### `ContextInformationDataGetResult`

```xml
<ContextInformationDataGetResult>
  <ContextInformationData><!-- структура: ContextInformationData --></ContextInformationData>
</ContextInformationDataGetResult>
```

Отдельного типа в библиотеке нет.

| XML                      | Тип XML                                                 | Тип Rust | Кратность | Назначение / формат |
| ------------------------ | ------------------------------------------------------- | -------- | :-------: | ------------------- |
| `ContextInformationData` | [`ContextInformationData`](#xml-contextinformationdata) | —        | `0..*`    |                     |

<a name="xml-contextinformationfeedbackset"></a>

### `ContextInformationFeedbackSet`

```xml
<ContextInformationFeedbackSet
  SessionID="session-id" Context="text" Feedback="text" FeedbackOther="text"
  Rating="1" ClassID="class-id" ShortName="text" ControlID="text"/>
```

Сохраняет отзыв о контекстной информации.

Отдельного типа в библиотеке нет.

| XML              | Тип XML  | Тип Rust | Кратность | Назначение / формат                |
| ---------------- | -------- | -------- | :-------: | ---------------------------------- |
| `@SessionID`     | `string` | —        | `0..1`    | Идентификатор сессии.              |
| `@Context`       | `string` | —        | `0..1`    |                                    |
| `@Feedback`      | `string` | —        | `0..1`    |                                    |
| `@FeedbackOther` | `string` | —        | `0..1`    |                                    |
| `@Rating`        | `int`    | —        | `1`       |                                    |
| `@ClassID`       | `string` | —        | `0..1`    | Идентификатор класса.              |
| `@ShortName`     | `string` | —        | `0..1`    |                                    |
| `@ControlID`     | `string` | —        | `0..1`    | Идентификатор элемента управления. |

<a name="xml-contextinformationremindlater"></a>

### `ContextInformationRemindLater`

```xml
<ContextInformationRemindLater
  SessionID="session-id" Context="text" ClassID="class-id" ShortName="text"
  ControlID="text"/>
```

Откладывает напоминание.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат                |
| ------------ | -------- | -------- | :-------: | ---------------------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии.              |
| `@Context`   | `string` | —        | `0..1`    |                                    |
| `@ClassID`   | `string` | —        | `0..1`    | Идентификатор класса.              |
| `@ShortName` | `string` | —        | `0..1`    |                                    |
| `@ControlID` | `string` | —        | `0..1`    | Идентификатор элемента управления. |

<a name="xml-contextinformationstandardcommentsget"></a>

### `ContextInformationStandardCommentsGet`

```xml
<ContextInformationStandardCommentsGet SessionID="session-id"/>
```

Возвращает стандартные комментарии для отзыва.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

<a name="xml-contextinformationstandardcommentsgetresult"></a>

### `ContextInformationStandardCommentsGetResult`

```xml
<ContextInformationStandardCommentsGetResult StandardComments="text"/>
```

Отдельного типа в библиотеке нет.

| XML                 | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------------------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@StandardComments` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
