# Формы

[Содержание протокола](../protocol.md)

## Поддержка в Rust

| Запрос XML | Запрос Rust | Успешный ответ XML | Ответ Rust | Статус |
| --- | --- | --- | --- | :---: |
| [`FormGet`](#xml-formget) | ❌ | [`Form`](#xml-form) | ❌ | ❌ |
| [`FormControlsGet`](#xml-formcontrolsget) | ❌ | [`FormControls`](#xml-formcontrols) | ❌ | ❌ |

## Команды

### `FormGet`

Возвращает описание формы.

**Запрос**

```xml
<Request>
  <FormGet
    SessionID="session-id" ClassID="class-id" FormShortName="text" WithMethod="true"/>
</Request>
```

| XML              | Тип XML                               | Тип Rust | Кратность | Назначение / формат   |
| ---------------- | ------------------------------------- | -------- | :-------: | --------------------- |
| `@SessionID`     | `string`                              | —        | `0..1`    | Идентификатор сессии. |
| `@ClassID`       | `string`                              | —        | `0..1`    | Идентификатор класса. |
| `@FormShortName` | `string`                              | —        | `0..1`    |                       |
| `@WithMethod`    | `boolean` (формат зависит от сервера) | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <Form
    ID="text" ShortName="text" formatVersion="text" formType="text"
    MethodID="method-id">
    <MainPanelParameters>
      <FormControlParameter ShortName="text" Value="text"/>
    </MainPanelParameters>
  </Form>
</Response>
```

| XML                                        | Тип XML                                             | Тип Rust | Кратность | Назначение / формат                                |
| ------------------------------------------ | --------------------------------------------------- | -------- | :-------: | -------------------------------------------------- |
| `@ID`                                      | `string`                                            | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@ShortName`                               | `string`                                            | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@formatVersion`                           | `string`                                            | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@formType`                                | `string`                                            | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@MethodID`                                | `string`                                            | —        | `0..1`    | Идентификатор метода.                              |
| `MainPanelParameters`                      | контейнер                                           | —        | `0..1`    |                                                    |
| `MainPanelParameters/FormControlParameter` | [`FormControlParameter`](#xml-formcontrolparameter) | —        | `0..*`    |                                                    |

Поля вложенных элементов: [`Form`](#xml-form).

Структура [запроса](#xml-formget) и [ответа](#xml-form).

### `FormControlsGet`

Возвращает элементы управления формы.

**Запрос**

```xml
<Request>
  <FormControlsGet SessionID="session-id" ClassID="class-id" FormShortName="text"/>
</Request>
```

| XML              | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ---------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`     | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@ClassID`       | `string` | —        | `0..1`    | Идентификатор класса. |
| `@FormShortName` | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <FormControls>
    <FormControl ID="text" Position="1" Type="text" ParentID="text">
      <Parameters>
        <FormControlParameter><!-- структура: FormControlParameter --></FormControlParameter>
      </Parameters>
    </FormControl>
  </FormControls>
</Response>
```

| XML           | Тип XML                           | Тип Rust | Кратность | Назначение / формат |
| ------------- | --------------------------------- | -------- | :-------: | ------------------- |
| `FormControl` | [`FormControl`](#xml-formcontrol) | —        | `0..*`    |                     |

Поля вложенных элементов: [`FormControls`](#xml-formcontrols).

Структура [запроса](#xml-formcontrolsget) и [ответа](#xml-formcontrols).

## XML-структуры

<a name="xml-form"></a>

### `Form`

```xml
<Form
  ID="text" ShortName="text" formatVersion="text" formType="text" MethodID="method-id">
  <MainPanelParameters>
    <FormControlParameter><!-- структура: FormControlParameter --></FormControlParameter>
  </MainPanelParameters>
</Form>
```

Отдельного типа в библиотеке нет.

| XML                                        | Тип XML                                             | Тип Rust | Кратность | Назначение / формат                                |
| ------------------------------------------ | --------------------------------------------------- | -------- | :-------: | -------------------------------------------------- |
| `@ID`                                      | `string`                                            | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@ShortName`                               | `string`                                            | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@formatVersion`                           | `string`                                            | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@formType`                                | `string`                                            | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@MethodID`                                | `string`                                            | —        | `0..1`    | Идентификатор метода.                              |
| `MainPanelParameters`                      | контейнер                                           | —        | `0..1`    |                                                    |
| `MainPanelParameters/FormControlParameter` | [`FormControlParameter`](#xml-formcontrolparameter) | —        | `0..*`    |                                                    |

<a name="xml-formget"></a>

### `FormGet`

```xml
<FormGet
  SessionID="session-id" ClassID="class-id" FormShortName="text" WithMethod="true"/>
```

Возвращает описание формы.

Отдельного типа в библиотеке нет.

| XML              | Тип XML                               | Тип Rust | Кратность | Назначение / формат   |
| ---------------- | ------------------------------------- | -------- | :-------: | --------------------- |
| `@SessionID`     | `string`                              | —        | `0..1`    | Идентификатор сессии. |
| `@ClassID`       | `string`                              | —        | `0..1`    | Идентификатор класса. |
| `@FormShortName` | `string`                              | —        | `0..1`    |                       |
| `@WithMethod`    | `boolean` (формат зависит от сервера) | —        | `0..1`    |                       |

<a name="xml-formcontrol"></a>

### `FormControl`

```xml
<FormControl ID="text" Position="1" Type="text" ParentID="text">
  <Parameters>
    <FormControlParameter><!-- структура: FormControlParameter --></FormControlParameter>
  </Parameters>
</FormControl>
```

Отдельного типа в библиотеке нет.

| XML                               | Тип XML                                             | Тип Rust | Кратность | Назначение / формат                                |
| --------------------------------- | --------------------------------------------------- | -------- | :-------: | -------------------------------------------------- |
| `@ID`                             | `string`                                            | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@Position`                       | `int`                                               | —        | `1`       |                                                    |
| `@Type`                           | `string`                                            | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `Parameters`                      | контейнер                                           | —        | `0..1`    |                                                    |
| `Parameters/FormControlParameter` | [`FormControlParameter`](#xml-formcontrolparameter) | —        | `0..*`    |                                                    |
| `@ParentID`                       | `string`                                            | —        | `0..1`    |                                                    |

<a name="xml-formcontrolparameter"></a>

### `FormControlParameter`

```xml
<FormControlParameter ShortName="text" Value="text"/>
```

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| ------------ | -------- | -------- | :-------: | ------------------- |
| `@ShortName` | `string` | —        | `0..1`    |                     |
| `@Value`     | `string` | —        | `0..1`    |                     |

<a name="xml-formcontrolsget"></a>

### `FormControlsGet`

```xml
<FormControlsGet SessionID="session-id" ClassID="class-id" FormShortName="text"/>
```

Возвращает элементы управления формы.

Отдельного типа в библиотеке нет.

| XML              | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ---------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`     | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@ClassID`       | `string` | —        | `0..1`    | Идентификатор класса. |
| `@FormShortName` | `string` | —        | `0..1`    |                       |

<a name="xml-formcontrols"></a>

### `FormControls`

```xml
<FormControls>
  <FormControl><!-- структура: FormControl --></FormControl>
</FormControls>
```

Отдельного типа в библиотеке нет.

| XML           | Тип XML                           | Тип Rust | Кратность | Назначение / формат |
| ------------- | --------------------------------- | -------- | :-------: | ------------------- |
| `FormControl` | [`FormControl`](#xml-formcontrol) | —        | `0..*`    |                     |
