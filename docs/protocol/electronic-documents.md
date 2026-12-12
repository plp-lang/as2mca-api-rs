# Электронные документы

[Содержание протокола](../protocol.md)

## Поддержка в Rust

| Запрос XML | Запрос Rust | Успешный ответ XML | Ответ Rust | Статус |
| --- | --- | --- | --- | :---: |
| [`EdocAttributesGet`](#xml-edocattributesget) | ❌ | [`Attributes`](#xml-attributes) | ❌ | ❌ |
| [`EdocAvestSupportCheck`](#xml-edocavestsupportcheck) | ❌ | [`EdocAvestSupport`](#xml-edocavestsupport) | ❌ | ❌ |
| [`EdocCertificatesGet`](#xml-edoccertificatesget) | ❌ | [`Certificates`](#xml-certificates) | ❌ | ❌ |
| [`EdocEnabledCheck`](#xml-edocenabledcheck) | ❌ | [`EdocEnabled`](#xml-edocenabled) | ❌ | ❌ |
| [`EdocErrorLog`](#xml-edocerrorlog) | ❌ | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ❌ |
| [`EdocPKISupportCheck`](#xml-edocpkisupportcheck) | ❌ | [`EdocPKISupport`](#xml-edocpkisupport) | ❌ | ❌ |
| [`EdocSignatureAdd`](#xml-edocsignatureadd) | ❌ | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ❌ |
| [`EdocUserGet`](#xml-edocuserget) | ❌ | [`User` (ответ на EdocUserGet)](#xml-user-ответ-на-edocuserget) | ❌ | ❌ |
| [`EdocVersionCheck`](#xml-edocversioncheck) | ❌ | [`EdocVersion`](#xml-edocversion) | ❌ | ❌ |

## Команды

### `EdocAttributesGet`

Возвращает атрибуты электронного документа.

**Запрос**

```xml
<Request>
  <EdocAttributesGet SessionID="session-id" EDOCClassID="text"/>
</Request>
```

| XML            | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| -------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`   | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@EDOCClassID` | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <Attributes Value="text"/>
</Response>
```

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| -------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Value` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-edocattributesget) и [ответа](#xml-attributes).

### `EdocAvestSupportCheck`

Проверяет поддержку Avest.

**Запрос**

```xml
<Request>
  <EdocAvestSupportCheck SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <EdocAvestSupport Value="text"/>
</Response>
```

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| -------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Value` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-edocavestsupportcheck) и [ответа](#xml-edocavestsupport).

### `EdocCertificatesGet`

Возвращает сертификаты для ЭДО.

**Запрос**

```xml
<Request>
  <EdocCertificatesGet SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <Certificates>
    <Certificate ID="text" Subject="text" Issuer="text"/>
  </Certificates>
</Response>
```

| XML           | Тип XML                           | Тип Rust | Кратность | Назначение / формат |
| ------------- | --------------------------------- | -------- | :-------: | ------------------- |
| `Certificate` | [`Certificate`](#xml-certificate) | —        | `0..*`    |                     |

Поля вложенных элементов: [`Certificates`](#xml-certificates).

Структура [запроса](#xml-edoccertificatesget) и [ответа](#xml-certificates).

### `EdocEnabledCheck`

Проверяет, включён ли ЭДО.

**Запрос**

```xml
<Request>
  <EdocEnabledCheck SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <EdocEnabled Value="text"/>
</Response>
```

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| -------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Value` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-edocenabledcheck) и [ответа](#xml-edocenabled).

### `EdocErrorLog`

Записывает ошибку ЭДО в журнал.

**Запрос**

```xml
<Request>
  <EdocErrorLog
    SessionID="session-id" EDOCObjectID="text" ClassID="class-id" EDOCClassID="text"
    ErrorReason="text" Properties="text" DoCommit="true"/>
</Request>
```

| XML             | Тип XML                               | Тип Rust | Кратность | Назначение / формат   |
| --------------- | ------------------------------------- | -------- | :-------: | --------------------- |
| `@SessionID`    | `string`                              | —        | `0..1`    | Идентификатор сессии. |
| `@EDOCObjectID` | `string`                              | —        | `0..1`    |                       |
| `@ClassID`      | `string`                              | —        | `0..1`    | Идентификатор класса. |
| `@EDOCClassID`  | `string`                              | —        | `0..1`    |                       |
| `@ErrorReason`  | `string`                              | —        | `0..1`    |                       |
| `@Properties`   | `string`                              | —        | `0..1`    |                       |
| `@DoCommit`     | `boolean` (формат зависит от сервера) | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Подтверждение выполнения.

Структура [запроса](#xml-edocerrorlog) и [ответа](xml-structures.md#xml-done).

### `EdocPKISupportCheck`

Проверяет поддержку PKI.

**Запрос**

```xml
<Request>
  <EdocPKISupportCheck SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <EdocPKISupport Value="text"/>
</Response>
```

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| -------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Value` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-edocpkisupportcheck) и [ответа](#xml-edocpkisupport).

### `EdocSignatureAdd`

Добавляет электронную подпись.

**Запрос**

```xml
<Request>
  <EdocSignatureAdd
    SessionID="session-id" EDOCObjectID="text" EDOCData="text" EDOCClassID="text"
    Sign="text" EDOCStateID="text" CommitSign="true"/>
</Request>
```

| XML             | Тип XML                               | Тип Rust | Кратность | Назначение / формат   |
| --------------- | ------------------------------------- | -------- | :-------: | --------------------- |
| `@SessionID`    | `string`                              | —        | `0..1`    | Идентификатор сессии. |
| `@EDOCObjectID` | `string`                              | —        | `0..1`    |                       |
| `@EDOCData`     | `string`                              | —        | `0..1`    |                       |
| `@EDOCClassID`  | `string`                              | —        | `0..1`    |                       |
| `@Sign`         | `string`                              | —        | `0..1`    |                       |
| `@EDOCStateID`  | `string`                              | —        | `0..1`    |                       |
| `@CommitSign`   | `boolean` (формат зависит от сервера) | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Подтверждение выполнения.

Структура [запроса](#xml-edocsignatureadd) и [ответа](xml-structures.md#xml-done).

### `EdocUserGet`

Возвращает данные пользователя ЭДО.

**Запрос**

```xml
<Request>
  <EdocUserGet SessionID="session-id" KeyID="text"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@KeyID`     | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <User ShortName="text"/>
</Response>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------------ | -------- | -------- | :-------: | -------------------------------------------------- |
| `@ShortName` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-edocuserget) и [ответа](#xml-user-ответ-на-edocuserget).

### `EdocVersionCheck`

Проверяет версию ЭДО.

**Запрос**

```xml
<Request>
  <EdocVersionCheck SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <EdocVersion Value="text"/>
</Response>
```

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| -------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Value` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-edocversioncheck) и [ответа](#xml-edocversion).

## XML-структуры

<a name="xml-edocattributesget"></a>

### `EdocAttributesGet`

```xml
<EdocAttributesGet SessionID="session-id" EDOCClassID="text"/>
```

Возвращает атрибуты электронного документа.

Отдельного типа в библиотеке нет.

| XML            | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| -------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`   | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@EDOCClassID` | `string` | —        | `0..1`    |                       |

<a name="xml-attributes"></a>

### `Attributes`

```xml
<Attributes Value="text"/>
```

Отдельного типа в библиотеке нет.

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| -------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Value` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-edocavestsupportcheck"></a>

### `EdocAvestSupportCheck`

```xml
<EdocAvestSupportCheck SessionID="session-id"/>
```

Проверяет поддержку Avest.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

<a name="xml-edocavestsupport"></a>

### `EdocAvestSupport`

```xml
<EdocAvestSupport Value="text"/>
```

Отдельного типа в библиотеке нет.

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| -------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Value` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-edoccertificatesget"></a>

### `EdocCertificatesGet`

```xml
<EdocCertificatesGet SessionID="session-id"/>
```

Возвращает сертификаты для ЭДО.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

<a name="xml-certificates"></a>

### `Certificates`

```xml
<Certificates>
  <Certificate><!-- структура: Certificate --></Certificate>
</Certificates>
```

Отдельного типа в библиотеке нет.

| XML           | Тип XML                           | Тип Rust | Кратность | Назначение / формат |
| ------------- | --------------------------------- | -------- | :-------: | ------------------- |
| `Certificate` | [`Certificate`](#xml-certificate) | —        | `0..*`    |                     |

<a name="xml-certificate"></a>

### `Certificate`

```xml
<Certificate ID="text" Subject="text" Issuer="text"/>
```

Отдельного типа в библиотеке нет.

| XML        | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ---------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@ID`      | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@Subject` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@Issuer`  | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-edocenabledcheck"></a>

### `EdocEnabledCheck`

```xml
<EdocEnabledCheck SessionID="session-id"/>
```

Проверяет, включён ли ЭДО.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

<a name="xml-edocenabled"></a>

### `EdocEnabled`

```xml
<EdocEnabled Value="text"/>
```

Отдельного типа в библиотеке нет.

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| -------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Value` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-edocerrorlog"></a>

### `EdocErrorLog`

```xml
<EdocErrorLog
  SessionID="session-id" EDOCObjectID="text" ClassID="class-id" EDOCClassID="text"
  ErrorReason="text" Properties="text" DoCommit="true"/>
```

Записывает ошибку ЭДО в журнал.

Отдельного типа в библиотеке нет.

| XML             | Тип XML                               | Тип Rust | Кратность | Назначение / формат   |
| --------------- | ------------------------------------- | -------- | :-------: | --------------------- |
| `@SessionID`    | `string`                              | —        | `0..1`    | Идентификатор сессии. |
| `@EDOCObjectID` | `string`                              | —        | `0..1`    |                       |
| `@ClassID`      | `string`                              | —        | `0..1`    | Идентификатор класса. |
| `@EDOCClassID`  | `string`                              | —        | `0..1`    |                       |
| `@ErrorReason`  | `string`                              | —        | `0..1`    |                       |
| `@Properties`   | `string`                              | —        | `0..1`    |                       |
| `@DoCommit`     | `boolean` (формат зависит от сервера) | —        | `0..1`    |                       |

<a name="xml-edocpkisupportcheck"></a>

### `EdocPKISupportCheck`

```xml
<EdocPKISupportCheck SessionID="session-id"/>
```

Проверяет поддержку PKI.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

<a name="xml-edocpkisupport"></a>

### `EdocPKISupport`

```xml
<EdocPKISupport Value="text"/>
```

Отдельного типа в библиотеке нет.

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| -------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Value` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-edocsignatureadd"></a>

### `EdocSignatureAdd`

```xml
<EdocSignatureAdd
  SessionID="session-id" EDOCObjectID="text" EDOCData="text" EDOCClassID="text"
  Sign="text" EDOCStateID="text" CommitSign="true"/>
```

Добавляет электронную подпись.

Отдельного типа в библиотеке нет.

| XML             | Тип XML                               | Тип Rust | Кратность | Назначение / формат   |
| --------------- | ------------------------------------- | -------- | :-------: | --------------------- |
| `@SessionID`    | `string`                              | —        | `0..1`    | Идентификатор сессии. |
| `@EDOCObjectID` | `string`                              | —        | `0..1`    |                       |
| `@EDOCData`     | `string`                              | —        | `0..1`    |                       |
| `@EDOCClassID`  | `string`                              | —        | `0..1`    |                       |
| `@Sign`         | `string`                              | —        | `0..1`    |                       |
| `@EDOCStateID`  | `string`                              | —        | `0..1`    |                       |
| `@CommitSign`   | `boolean` (формат зависит от сервера) | —        | `0..1`    |                       |

<a name="xml-edocuserget"></a>

### `EdocUserGet`

```xml
<EdocUserGet SessionID="session-id" KeyID="text"/>
```

Возвращает данные пользователя ЭДО.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@KeyID`     | `string` | —        | `0..1`    |                       |

<a name="xml-user-ответ-на-edocuserget"></a>

### `User` (ответ на EdocUserGet)

```xml
<User ShortName="text"/>
```

В `ResponseBody::User` нет отдельного варианта для ответа с одним атрибутом `ShortName`.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------------ | -------- | -------- | :-------: | -------------------------------------------------- |
| `@ShortName` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-edocversioncheck"></a>

### `EdocVersionCheck`

```xml
<EdocVersionCheck SessionID="session-id"/>
```

Проверяет версию ЭДО.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

<a name="xml-edocversion"></a>

### `EdocVersion`

```xml
<EdocVersion Value="text"/>
```

Отдельного типа в библиотеке нет.

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| -------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Value` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
