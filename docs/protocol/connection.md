# Подключение и прочие операции

[Содержание протокола](../protocol.md)

## Поддержка в Rust

| Запрос XML | Запрос Rust | Успешный ответ XML | Ответ Rust | Статус |
| --- | --- | --- | --- | :---: |
| [`AuthenticationKeyGet`](#xml-authenticationkeyget) | ❌ | [`AuthenticationKey`](#xml-authenticationkey) | ❌ | ❌ |
| [`AuthenticationURLGet`](#xml-authenticationurlget) | ✅ `AuthenticationURLGet` | [`AuthenticationURL`](#xml-authenticationurl) | ✅ `AuthenticationURL` | ✅ |
| [`AutoLogonAuthenticationURLGet`](#xml-autologonauthenticationurlget) | ❌ | [`AuthenticationURL`](#xml-authenticationurl) | ✅ `AuthenticationURL` | ❌ |
| [`BLOBLoadStream`](#xml-blobloadstream) | ❌ | [`StreamData`](xml-structures.md#xml-streamdata) | ✅ `StreamData` | ❌ |
| [`BLOBLoad`](#xml-blobload) | ❌ | [`BLOB`](#xml-blob) | ❌ | ❌ |
| [`BLOBSave`](#xml-blobsave) | ❌ | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ❌ |
| [`BLOBSaveStream`](#xml-blobsavestream) | ❌ | [`StreamData`](xml-structures.md#xml-streamdata) | ✅ `StreamData` | ❌ |
| [`CLOBLoadStream`](#xml-clobloadstream) | ❌ | [`StreamData`](xml-structures.md#xml-streamdata) | ✅ `StreamData` | ❌ |
| [`CLOBLoad`](#xml-clobload) | ❌ | [`CLOB`](#xml-clob) | ❌ | ❌ |
| [`Connect`](#xml-connect) | ❌ | [`Session`](#xml-session) | ⚠️ `Session` | ❌ |
| [`DSEExchange`](#xml-dseexchange) | ❌ | [`DSEResponse`](#xml-dseresponse) | ❌ | ❌ |
| [`DebugPipeNameGet`](#xml-debugpipenameget) | ❌ | [`DebugPipeName`](#xml-debugpipename) | ❌ | ❌ |
| [`DebugTextGet`](#xml-debugtextget) | ⚠️ `DebugTextGet` | [`DebugText`](#xml-debugtext) | ⚠️ `DebugText` | ⚠️ |
| [`Disconnect`](#xml-disconnect) | ✅ `Disconnect` | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ✅ |
| [`FileOnReportPathGet`](#xml-fileonreportpathget) | ❌ | [`FileOnReportPath`](#xml-fileonreportpath) | ❌ | ❌ |
| [`FileOnReportPathGetStream`](#xml-fileonreportpathgetstream) | ❌ | [`StreamData`](xml-structures.md#xml-streamdata) | ✅ `StreamData` | ❌ |
| [`HelpCommentGet`](#xml-helpcommentget) | ❌ | [`HelpComments`](#xml-helpcomments) | ❌ | ❌ |
| [`HelpObjectDataGet`](#xml-helpobjectdataget) | ❌ | [`HelpObjectData`](#xml-helpobjectdata) | ❌ | ❌ |
| [`NCLOBLoadStream`](#xml-nclobloadstream) | ❌ | [`StreamData`](xml-structures.md#xml-streamdata) | ✅ `StreamData` | ❌ |
| [`NovoAllowedCheck`](#xml-novoallowedcheck) | ✅ `NovoAllowedCheck` | [`NovoAllowedCheckResult`](#xml-novoallowedcheckresult) | ⚠️ `NovoAllowedCheckResult` | ⚠️ |
| [`OLEDelete`](#xml-oledelete) | ❌ | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ❌ |
| [`OLELoad`](#xml-oleload) | ❌ | [`OLEObject` (ответ на OLELoad)](#xml-oleobject-ответ-на-oleload) | ❌ | ❌ |
| [`OLESave`](#xml-olesave) | ❌ | [`OLEObject` (ответ на OLESave)](#xml-oleobject-ответ-на-olesave) | ❌ | ❌ |
| [`ObjectStateChange`](#xml-objectstatechange) | ❌ | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ❌ |
| [`PasswordChange`](#xml-passwordchange) | ❌ | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ❌ |
| [`PipeTextGet`](#xml-pipetextget) | ⚠️ `PipeTextGet` | [`PipeText`](#xml-pipetext) | ⚠️ `PipeText` | ⚠️ |
| [`PrintMacrosInfoGet`](#xml-printmacrosinfoget) | ❌ | [`PrintMacrosInfo`](#xml-printmacrosinfo) | ❌ | ❌ |
| [`PrintMacrosMacrosGet`](#xml-printmacrosmacrosget) | ❌ | [`PrintMacros`](#xml-printmacros) | ❌ | ❌ |
| [`PrintMacrosPrintersDriversGet`](#xml-printmacrosprintersdriversget) | ❌ | [`PrintersDrivers`](#xml-printersdrivers) | ❌ | ❌ |
| [`ProtocolInfoGet`](#xml-protocolinfoget) | ⚠️ `ProtocolInfoGet` | [`ProtocolInfo`](#xml-protocolinfo) | ⚠️ `ProtocolInfo` | ⚠️ |
| [`ServerDateGet`](#xml-serverdateget) | ❌ | [`ServerDate`](#xml-serverdate) | ❌ | ❌ |
| [`ServerErrorMessageCheck`](#xml-servererrormessagecheck) | ❌ | [`ServerErrorMessage`](#xml-servererrormessage) | ❌ | ❌ |
| [`SessionInit`](#xml-sessioninit) | ⚠️ `SessionInit` | [`Session`](#xml-session) | ⚠️ `Session` | ⚠️ |
| [`SessionTimeoutSet`](#xml-sessiontimeoutset) | ❌ | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ❌ |
| [`WebAuthenticationURLGet`](#xml-webauthenticationurlget) | ❌ | [`AuthenticationURL`](#xml-authenticationurl) | ✅ `AuthenticationURL` | ❌ |

## Команды

### `AuthenticationKeyGet`

Возвращает ключ аутентификации.

**Запрос**

```xml
<Request>
  <AuthenticationKeyGet/>
</Request>
```

**Успешный ответ**

```xml
<Response>
  <AuthenticationKey Key="text"/>
</Response>
```

| XML    | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------ | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Key` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-authenticationkeyget) и [ответа](#xml-authenticationkey).

### `AuthenticationURLGet`

Возвращает URL базовой аутентификации.

**Запрос**

```xml
<Request>
  <AuthenticationURLGet/>
</Request>
```

**Успешный ответ**

```xml
<Response>
  <AuthenticationURL URL="text"/>
</Response>
```

| XML    | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------ | -------- | -------- | :-------: | -------------------------------------------------- |
| `@URL` | `string` | `String` | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-authenticationurlget) и [ответа](#xml-authenticationurl).

### `AutoLogonAuthenticationURLGet`

Возвращает URL автоматического входа.

**Запрос**

```xml
<Request>
  <AutoLogonAuthenticationURLGet/>
</Request>
```

**Успешный ответ**

```xml
<Response>
  <AuthenticationURL URL="text"/>
</Response>
```

| XML    | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------ | -------- | -------- | :-------: | -------------------------------------------------- |
| `@URL` | `string` | `String` | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-autologonauthenticationurlget) и [ответа](#xml-authenticationurl).

### `BLOBLoadStream`

Возвращает URL для скачивания BLOB.

**Запрос**

```xml
<Request>
  <BLOBLoadStream
    SessionID="session-id" ObjectID="object-id" ClassID="class-id" Qualificator="text"
    ErrorResponseType="text"/>
</Request>
```

| XML                  | Тип XML  | Тип Rust | Кратность | Назначение / формат    |
| -------------------- | -------- | -------- | :-------: | ---------------------- |
| `@SessionID`         | `string` | —        | `0..1`    | Идентификатор сессии.  |
| `@ObjectID`          | `string` | —        | `0..1`    | Идентификатор объекта. |
| `@ClassID`           | `string` | —        | `0..1`    | Идентификатор класса.  |
| `@Qualificator`      | `string` | —        | `0..1`    |                        |
| `@ErrorResponseType` | `string` | —        | `0..1`    |                        |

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

Структура [запроса](#xml-blobloadstream) и [ответа](xml-structures.md#xml-streamdata).

### `BLOBLoad`

Возвращает содержимое BLOB.

**Запрос**

```xml
<Request>
  <BLOBLoad
    SessionID="session-id" ObjectID="object-id" ClassID="class-id" Qualificator="text"/>
</Request>
```

| XML             | Тип XML  | Тип Rust | Кратность | Назначение / формат    |
| --------------- | -------- | -------- | :-------: | ---------------------- |
| `@SessionID`    | `string` | —        | `0..1`    | Идентификатор сессии.  |
| `@ObjectID`     | `string` | —        | `0..1`    | Идентификатор объекта. |
| `@ClassID`      | `string` | —        | `0..1`    | Идентификатор класса.  |
| `@Qualificator` | `string` | —        | `0..1`    |                        |

**Успешный ответ**

```xml
<Response>
  <BLOB BLOBContent="text"/>
</Response>
```

| XML            | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| -------------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@BLOBContent` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-blobload) и [ответа](#xml-blob).

### `BLOBSave`

Сохраняет переданный BLOB.

**Запрос**

```xml
<Request>
  <BLOBSave
    SessionID="session-id" ObjectID="object-id" ClassID="class-id" Qualificator="text"
    Data="text"/>
</Request>
```

| XML             | Тип XML  | Тип Rust | Кратность | Назначение / формат    |
| --------------- | -------- | -------- | :-------: | ---------------------- |
| `@SessionID`    | `string` | —        | `0..1`    | Идентификатор сессии.  |
| `@ObjectID`     | `string` | —        | `0..1`    | Идентификатор объекта. |
| `@ClassID`      | `string` | —        | `0..1`    | Идентификатор класса.  |
| `@Qualificator` | `string` | —        | `0..1`    |                        |
| `@Data`         | `string` | —        | `0..1`    |                        |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Подтверждение выполнения.

Структура [запроса](#xml-blobsave) и [ответа](xml-structures.md#xml-done).

### `BLOBSaveStream`

Возвращает URL для загрузки BLOB.

**Запрос**

```xml
<Request>
  <BLOBSaveStream
    SessionID="session-id" ObjectID="object-id" ClassID="class-id" Qualificator="text"
    UploadFieldName="text"/>
</Request>
```

| XML                | Тип XML  | Тип Rust | Кратность | Назначение / формат    |
| ------------------ | -------- | -------- | :-------: | ---------------------- |
| `@SessionID`       | `string` | —        | `0..1`    | Идентификатор сессии.  |
| `@ObjectID`        | `string` | —        | `0..1`    | Идентификатор объекта. |
| `@ClassID`         | `string` | —        | `0..1`    | Идентификатор класса.  |
| `@Qualificator`    | `string` | —        | `0..1`    |                        |
| `@UploadFieldName` | `string` | —        | `0..1`    |                        |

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

Структура [запроса](#xml-blobsavestream) и [ответа](xml-structures.md#xml-streamdata).

### `CLOBLoadStream`

Возвращает URL для скачивания CLOB.

**Запрос**

```xml
<Request>
  <CLOBLoadStream
    SessionID="session-id" ObjectID="object-id" ClassID="class-id" Qualificator="text"
    ErrorResponseType="text"/>
</Request>
```

| XML                  | Тип XML  | Тип Rust | Кратность | Назначение / формат    |
| -------------------- | -------- | -------- | :-------: | ---------------------- |
| `@SessionID`         | `string` | —        | `0..1`    | Идентификатор сессии.  |
| `@ObjectID`          | `string` | —        | `0..1`    | Идентификатор объекта. |
| `@ClassID`           | `string` | —        | `0..1`    | Идентификатор класса.  |
| `@Qualificator`      | `string` | —        | `0..1`    |                        |
| `@ErrorResponseType` | `string` | —        | `0..1`    |                        |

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

Структура [запроса](#xml-clobloadstream) и [ответа](xml-structures.md#xml-streamdata).

### `CLOBLoad`

Возвращает текст CLOB.

**Запрос**

```xml
<Request>
  <CLOBLoad
    SessionID="session-id" ObjectID="object-id" ClassID="class-id" Qualificator="text"/>
</Request>
```

| XML             | Тип XML  | Тип Rust | Кратность | Назначение / формат    |
| --------------- | -------- | -------- | :-------: | ---------------------- |
| `@SessionID`    | `string` | —        | `0..1`    | Идентификатор сессии.  |
| `@ObjectID`     | `string` | —        | `0..1`    | Идентификатор объекта. |
| `@ClassID`      | `string` | —        | `0..1`    | Идентификатор класса.  |
| `@Qualificator` | `string` | —        | `0..1`    |                        |

**Успешный ответ**

```xml
<Response>
  <CLOB CLOBContent="text"/>
</Response>
```

| XML            | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| -------------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@CLOBContent` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-clobload) и [ответа](#xml-clob).

### `Connect`

Открывает пользовательское подключение.

**Запрос**

```xml
<Request>
  <Connect
    EnableExtraLogging="true" Login="text" Password="text" KillSessions="true"
    DoNotOpenSession="true">
    <clientInfo>text</clientInfo>
  </Connect>
</Request>
```

| XML                   | Тип XML                               | Тип Rust | Кратность | Назначение / формат         |
| --------------------- | ------------------------------------- | -------- | :-------: | --------------------------- |
| `@EnableExtraLogging` | `boolean` (формат зависит от сервера) | —        | `0..1`    |                             |
| `@Login`              | `string`                              | —        | `0..1`    | Имя пользователя для входа. |
| `@Password`           | `string`                              | —        | `0..1`    | Пароль пользователя.        |
| `@KillSessions`       | `boolean` (формат зависит от сервера) | —        | `0..1`    |                             |
| `@DoNotOpenSession`   | `boolean` (формат зависит от сервера) | —        | `0..1`    |                             |
| `clientInfo`          | `string`                              | —        | `0..1`    |                             |

**Успешный ответ**

```xml
<Response>
  <Session ID="text" DebugPipeName="text"/>
</Response>
```

Идентификатор сессии и, если доступно, имя отладочного канала.

| XML              | Тип XML  | Тип Rust | Кратность | Назначение / формат                                                               |
| ---------------- | -------- | -------- | :-------: | --------------------------------------------------------------------------------- |
| `@ID`            | `string` | `String` | `1`       | Идентификатор открытой сессии. Если значение не задано, передаётся пустая строка. |
| `@DebugPipeName` | `string` | `String` | `0..1`    | Имя отладочного канала.                                                           |

Структура [запроса](#xml-connect) и [ответа](#xml-session).

### `DSEExchange`

**Запрос**

```xml
<Request>
  <DSEExchange SessionID="session-id" DSEServer="text" InputDocument="text"/>
</Request>
```

| XML              | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ---------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`     | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@DSEServer`     | `string` | —        | `0..1`    |                       |
| `@InputDocument` | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <DSEResponse OutputDocument="text"/>
</Response>
```

| XML               | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| ----------------- | -------- | -------- | :-------: | ------------------- |
| `@OutputDocument` | `string` | —        | `0..1`    |                     |

Структура [запроса](#xml-dseexchange) и [ответа](#xml-dseresponse).

### `DebugPipeNameGet`

Возвращает имя отладочного канала.

**Запрос**

```xml
<Request>
  <DebugPipeNameGet SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <DebugPipeName Value="text"/>
</Response>
```

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| -------- | -------- | -------- | :-------: | ------------------- |
| `@Value` | `string` | —        | `0..1`    |                     |

Структура [запроса](#xml-debugpipenameget) и [ответа](#xml-debugpipename).

### `DebugTextGet`

Возвращает отладочный текст.

**Запрос**

```xml
<Request>
  <DebugTextGet SessionID="session-id" Direction="text"/>
</Request>
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |
| `@Direction` | `string` | `&'a str` | `0..1`    | Направление отладки. |

**Успешный ответ**

```xml
<Response>
  <DebugText Value="text"/>
</Response>
```

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| -------- | -------- | -------- | :-------: | ------------------- |
| `@Value` | `string` | `String` | `0..1`    | Отладочная информация (может быть пустой). |

Структура [запроса](#xml-debugtextget) и [ответа](#xml-debugtext).

### `Disconnect`

Завершает пользовательское подключение.

**Запрос**

```xml
<Request>
  <Disconnect SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Подтверждение выполнения.

Структура [запроса](#xml-disconnect) и [ответа](xml-structures.md#xml-done).

### `FileOnReportPathGet`

Возвращает файл из каталога отчётов.

**Запрос**

```xml
<Request>
  <FileOnReportPathGet SessionID="session-id" RemotePath="text" MD5Hash="text"/>
</Request>
```

| XML           | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`  | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@RemotePath` | `string` | —        | `0..1`    |                       |
| `@MD5Hash`    | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <FileOnReportPath Body="text">
    <fileName>text</fileName>
    <equalMD5>true</equalMD5>
  </FileOnReportPath>
</Response>
```

| XML        | Тип XML                               | Тип Rust | Кратность | Назначение / формат |
| ---------- | ------------------------------------- | -------- | :-------: | ------------------- |
| `@Body`    | `string`                              | —        | `0..1`    |                     |
| `fileName` | `string`                              | —        | `0..1`    |                     |
| `equalMD5` | `boolean` (формат зависит от сервера) | —        | `0..1`    |                     |

Структура [запроса](#xml-fileonreportpathget) и [ответа](#xml-fileonreportpath).

### `FileOnReportPathGetStream`

Возвращает URL файла из каталога отчётов.

**Запрос**

```xml
<Request>
  <FileOnReportPathGetStream SessionID="session-id" RemotePath="text" MD5Hash="text"/>
</Request>
```

| XML           | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`  | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@RemotePath` | `string` | —        | `0..1`    |                       |
| `@MD5Hash`    | `string` | —        | `0..1`    |                       |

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

Структура [запроса](#xml-fileonreportpathgetstream) и [ответа](xml-structures.md#xml-streamdata).

### `HelpCommentGet`

Возвращает справочный комментарий.

**Запрос**

```xml
<Request>
  <HelpCommentGet
    SessionID="session-id" HelpFileName="text" HelpTopicID="text"
    HelpFileNameColumn="text" HelpTopicIDColumn="text" HelpCommentsColumn="text"
    HelpCommentORGColumn="text" HelpCommentCreatedColumn="text"
    HelpCommentEditedColumn="text" HelpCommentFIOColumn="text"
    HelpCommentBodyColumn="text" HelpCommentInDocColumn="text"
    HelpCommentUserCanEditColumn="text" HelpCommentUserNameColumn="text"
    ShowCommentsOfOtherCompanies="true"/>
</Request>
```

| XML                             | Тип XML                               | Тип Rust | Кратность | Назначение / формат   |
| ------------------------------- | ------------------------------------- | -------- | :-------: | --------------------- |
| `@SessionID`                    | `string`                              | —        | `0..1`    | Идентификатор сессии. |
| `@HelpFileName`                 | `string`                              | —        | `0..1`    |                       |
| `@HelpTopicID`                  | `string`                              | —        | `0..1`    |                       |
| `@HelpFileNameColumn`           | `string`                              | —        | `0..1`    |                       |
| `@HelpTopicIDColumn`            | `string`                              | —        | `0..1`    |                       |
| `@HelpCommentsColumn`           | `string`                              | —        | `0..1`    |                       |
| `@HelpCommentORGColumn`         | `string`                              | —        | `0..1`    |                       |
| `@HelpCommentCreatedColumn`     | `string`                              | —        | `0..1`    |                       |
| `@HelpCommentEditedColumn`      | `string`                              | —        | `0..1`    |                       |
| `@HelpCommentFIOColumn`         | `string`                              | —        | `0..1`    |                       |
| `@HelpCommentBodyColumn`        | `string`                              | —        | `0..1`    |                       |
| `@HelpCommentInDocColumn`       | `string`                              | —        | `0..1`    |                       |
| `@HelpCommentUserCanEditColumn` | `string`                              | —        | `0..1`    |                       |
| `@HelpCommentUserNameColumn`    | `string`                              | —        | `0..1`    |                       |
| `@ShowCommentsOfOtherCompanies` | `boolean` (формат зависит от сервера) | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <HelpComments>
    <HelpComment
      ID="text" CollectionID="text" HelpCommentCreated="text" HelpCommentEdited="text"
      HelpCommentORG="text" HelpCommentFIO="text" HelpCommentBody="text"
      HelpCommentInDoc="text" HelpCommentUserCanEdit="text"/>
  </HelpComments>
</Response>
```

| XML           | Тип XML                           | Тип Rust | Кратность | Назначение / формат |
| ------------- | --------------------------------- | -------- | :-------: | ------------------- |
| `HelpComment` | [`HelpComment`](#xml-helpcomment) | —        | `0..*`    |                     |

Поля вложенных элементов: [`HelpComments`](#xml-helpcomments).

Структура [запроса](#xml-helpcommentget) и [ответа](#xml-helpcomments).

### `HelpObjectDataGet`

Возвращает справочные данные объекта.

**Запрос**

```xml
<Request>
  <HelpObjectDataGet
    SessionID="session-id" HelpID="text" HelpObjectType="text"
    HelpConditionIsNULL="true" HelpFileNameColumn="text" HelpTopicIDColumn="text"
    HelpConditionColumn="text" HelpIDColumn="text" HelpObjectTypeColumn="text"/>
</Request>
```

| XML                     | Тип XML                               | Тип Rust | Кратность | Назначение / формат   |
| ----------------------- | ------------------------------------- | -------- | :-------: | --------------------- |
| `@SessionID`            | `string`                              | —        | `0..1`    | Идентификатор сессии. |
| `@HelpID`               | `string`                              | —        | `0..1`    |                       |
| `@HelpObjectType`       | `string`                              | —        | `0..1`    |                       |
| `@HelpConditionIsNULL`  | `boolean` (формат зависит от сервера) | —        | `0..1`    |                       |
| `@HelpFileNameColumn`   | `string`                              | —        | `0..1`    |                       |
| `@HelpTopicIDColumn`    | `string`                              | —        | `0..1`    |                       |
| `@HelpConditionColumn`  | `string`                              | —        | `0..1`    |                       |
| `@HelpIDColumn`         | `string`                              | —        | `0..1`    |                       |
| `@HelpObjectTypeColumn` | `string`                              | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <HelpObjectData>
    <HelpData HelpFileName="text" HelpTopicID="text" HelpCondition="text"/>
  </HelpObjectData>
</Response>
```

| XML        | Тип XML                     | Тип Rust | Кратность | Назначение / формат |
| ---------- | --------------------------- | -------- | :-------: | ------------------- |
| `HelpData` | [`HelpData`](#xml-helpdata) | —        | `0..*`    |                     |

Поля вложенных элементов: [`HelpObjectData`](#xml-helpobjectdata).

Структура [запроса](#xml-helpobjectdataget) и [ответа](#xml-helpobjectdata).

### `NCLOBLoadStream`

Возвращает URL для скачивания NCLOB.

**Запрос**

```xml
<Request>
  <NCLOBLoadStream
    SessionID="session-id" ObjectID="object-id" ClassID="class-id" Qualificator="text"
    ErrorResponseType="text"/>
</Request>
```

| XML                  | Тип XML  | Тип Rust | Кратность | Назначение / формат    |
| -------------------- | -------- | -------- | :-------: | ---------------------- |
| `@SessionID`         | `string` | —        | `0..1`    | Идентификатор сессии.  |
| `@ObjectID`          | `string` | —        | `0..1`    | Идентификатор объекта. |
| `@ClassID`           | `string` | —        | `0..1`    | Идентификатор класса.  |
| `@Qualificator`      | `string` | —        | `0..1`    |                        |
| `@ErrorResponseType` | `string` | —        | `0..1`    |                        |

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

Структура [запроса](#xml-nclobloadstream) и [ответа](xml-structures.md#xml-streamdata).

### `NovoAllowedCheck`

Проверяет доступность NOVO.

**Запрос**

```xml
<Request>
  <NovoAllowedCheck SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <NovoAllowedCheckResult Value="text"/>
</Response>
```

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| -------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Value` | `string` | `bool`   | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-novoallowedcheck) и [ответа](#xml-novoallowedcheckresult).

### `OLEDelete`

Удаляет OLE-данные.

**Запрос**

```xml
<Request>
  <OLEDelete
    SessionID="session-id" ObjectID="object-id" ClassID="class-id" Qualificator="text"/>
</Request>
```

| XML             | Тип XML  | Тип Rust | Кратность | Назначение / формат    |
| --------------- | -------- | -------- | :-------: | ---------------------- |
| `@SessionID`    | `string` | —        | `0..1`    | Идентификатор сессии.  |
| `@ObjectID`     | `string` | —        | `0..1`    | Идентификатор объекта. |
| `@ClassID`      | `string` | —        | `0..1`    | Идентификатор класса.  |
| `@Qualificator` | `string` | —        | `0..1`    |                        |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Подтверждение выполнения.

Структура [запроса](#xml-oledelete) и [ответа](xml-structures.md#xml-done).

### `OLELoad`

Загружает OLE-данные.

**Запрос**

```xml
<Request>
  <OLELoad SessionID="session-id" LongDataID="1"/>
</Request>
```

| XML           | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`  | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@LongDataID` | `long`   | —        | `1`       |                       |

**Успешный ответ**

```xml
<Response>
  <OLEObject Data="text"/>
</Response>
```

| XML     | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Data` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-oleload) и [ответа](#xml-oleobject-ответ-на-oleload).

### `OLESave`

Сохраняет OLE-данные.

**Запрос**

```xml
<Request>
  <OLESave
    SessionID="session-id" ObjectID="object-id" ClassID="class-id" Qualificator="text"
    Data="text" DoCommit="true"/>
</Request>
```

| XML             | Тип XML                               | Тип Rust | Кратность | Назначение / формат    |
| --------------- | ------------------------------------- | -------- | :-------: | ---------------------- |
| `@SessionID`    | `string`                              | —        | `0..1`    | Идентификатор сессии.  |
| `@ObjectID`     | `string`                              | —        | `0..1`    | Идентификатор объекта. |
| `@ClassID`      | `string`                              | —        | `0..1`    | Идентификатор класса.  |
| `@Qualificator` | `string`                              | —        | `0..1`    |                        |
| `@Data`         | `string`                              | —        | `0..1`    |                        |
| `@DoCommit`     | `boolean` (формат зависит от сервера) | —        | `0..1`    |                        |

**Успешный ответ**

```xml
<Response>
  <OLEObject LongDataID="text"/>
</Response>
```

| XML           | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@LongDataID` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-olesave) и [ответа](#xml-oleobject-ответ-на-olesave).

### `ObjectStateChange`

Меняет состояние объекта.

**Запрос**

```xml
<Request>
  <ObjectStateChange
    SessionID="session-id" ObjectID="object-id" ClassID="class-id" TargetState="text"
    DebugLevel="text" DoCommit="true" TransitionMethodShortName="text"/>
</Request>
```

| XML                          | Тип XML                               | Тип Rust | Кратность | Назначение / формат    |
| ---------------------------- | ------------------------------------- | -------- | :-------: | ---------------------- |
| `@SessionID`                 | `string`                              | —        | `0..1`    | Идентификатор сессии.  |
| `@ObjectID`                  | `string`                              | —        | `0..1`    | Идентификатор объекта. |
| `@ClassID`                   | `string`                              | —        | `0..1`    | Идентификатор класса.  |
| `@TargetState`               | `string`                              | —        | `0..1`    |                        |
| `@DebugLevel`                | `string`                              | —        | `0..1`    |                        |
| `@DoCommit`                  | `boolean` (формат зависит от сервера) | —        | `0..1`    |                        |
| `@TransitionMethodShortName` | `string`                              | —        | `0..1`    |                        |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Подтверждение выполнения.

Структура [запроса](#xml-objectstatechange) и [ответа](xml-structures.md#xml-done).

### `PasswordChange`

Меняет пароль пользователя.

**Запрос**

```xml
<Request>
  <PasswordChange Login="text" OldPassword="text" NewPassword="text">
    <clientInfo>text</clientInfo>
  </PasswordChange>
</Request>
```

| XML            | Тип XML  | Тип Rust | Кратность | Назначение / формат         |
| -------------- | -------- | -------- | :-------: | --------------------------- |
| `@Login`       | `string` | —        | `0..1`    | Имя пользователя для входа. |
| `@OldPassword` | `string` | —        | `0..1`    | Текущий пароль.             |
| `@NewPassword` | `string` | —        | `0..1`    | Новый пароль.               |
| `clientInfo`   | `string` | —        | `0..1`    |                             |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Структура [запроса](#xml-passwordchange) и [ответа](xml-structures.md#xml-done).

### `PipeTextGet`

Читает текст из канала.

**Запрос**

```xml
<Request>
  <PipeTextGet SessionID="session-id" PipeName="text"/>
</Request>
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат                                       |
| ------------ | -------- | --------- | :-------: | --------------------------------------------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии.                                     |
| `@PipeName`  | `string` | `&'a str` | `0..1`    | Имя канала, например `DebugPipeName` из ответа `Session`. |

**Успешный ответ**

```xml
<Response>
  <PipeText Value="text"/>
</Response>
```

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| -------- | -------- | -------- | :-------: | ------------------- |
| `@Value` | `string` | `String` | `0..1`    | Текст из канала. |

Структура [запроса](#xml-pipetextget) и [ответа](#xml-pipetext).

### `PrintMacrosInfoGet`

Возвращает сведения о макросах печати.

**Запрос**

```xml
<Request>
  <PrintMacrosInfoGet SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <PrintMacrosInfo Count="1"/>
</Response>
```

| XML      | Тип XML | Тип Rust | Кратность | Назначение / формат |
| -------- | ------- | -------- | :-------: | ------------------- |
| `@Count` | `int`   | —        | `1`       |                     |

Структура [запроса](#xml-printmacrosinfoget) и [ответа](#xml-printmacrosinfo).

### `PrintMacrosMacrosGet`

Возвращает макросы печати.

**Запрос**

```xml
<Request>
  <PrintMacrosMacrosGet SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <PrintMacros>
    <PrintMacro DriverID="text" MacroName="text" MacroValue="text"/>
  </PrintMacros>
</Response>
```

| XML          | Тип XML                         | Тип Rust | Кратность | Назначение / формат |
| ------------ | ------------------------------- | -------- | :-------: | ------------------- |
| `PrintMacro` | [`PrintMacro`](#xml-printmacro) | —        | `0..*`    |                     |

Поля вложенных элементов: [`PrintMacros`](#xml-printmacros).

Структура [запроса](#xml-printmacrosmacrosget) и [ответа](#xml-printmacros).

### `PrintMacrosPrintersDriversGet`

Возвращает драйверы принтеров для печати.

**Запрос**

```xml
<Request>
  <PrintMacrosPrintersDriversGet SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <PrintersDrivers>
    <PrinterDriver DriverID="text" DriverName="text" Proxy="text"/>
  </PrintersDrivers>
</Response>
```

| XML             | Тип XML                               | Тип Rust | Кратность | Назначение / формат |
| --------------- | ------------------------------------- | -------- | :-------: | ------------------- |
| `PrinterDriver` | [`PrinterDriver`](#xml-printerdriver) | —        | `0..*`    |                     |

Поля вложенных элементов: [`PrintersDrivers`](#xml-printersdrivers).

Структура [запроса](#xml-printmacrosprintersdriversget) и [ответа](#xml-printersdrivers).

### `ProtocolInfoGet`

Возвращает сведения о версии протокола.

**Запрос**

```xml
<Request>
  <ProtocolInfoGet SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

Без `SessionID` сервер возвращает версию протокола без проверки сессии.

**Успешный ответ**

```xml
<Response>
  <ProtocolInfo Version="text"/>
</Response>
```

| XML        | Тип XML  | Тип Rust | Кратность | Назначение / формат                       |
| ---------- | -------- | -------- | :-------: | ----------------------------------------- |
| `@Version` | `string` | `String` | `0..1`    | Версия XML-протокола из настроек сервера. |

Структура [запроса](#xml-protocolinfoget) и [ответа](#xml-protocolinfo).

### `ServerDateGet`

Возвращает дату и время сервера.

**Запрос**

```xml
<Request>
  <ServerDateGet SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <ServerDate Value="01/01/2026 00:00:00"/>
</Response>
```

| XML      | Тип XML                          | Тип Rust | Кратность | Назначение / формат                                |
| -------- | -------------------------------- | -------- | :-------: | -------------------------------------------------- |
| `@Value` | `string` (`dd/MM/yyyy HH:mm:ss`) | —        | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-serverdateget) и [ответа](#xml-serverdate).

### `ServerErrorMessageCheck`

Проверяет наличие сообщения об ошибке сервера.

**Запрос**

```xml
<Request>
  <ServerErrorMessageCheck SessionID="session-id" ErrorText="text"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@ErrorText` | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <ServerErrorMessage ErrorNumber="text" ErrorText="text"/>
</Response>
```

| XML            | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| -------------- | -------- | -------- | :-------: | ------------------- |
| `@ErrorNumber` | `string` | —        | `0..1`    |                     |
| `@ErrorText`   | `string` | —        | `0..1`    |                     |

Структура [запроса](#xml-servererrormessagecheck) и [ответа](#xml-servererrormessage).

### `SessionInit`

Инициализирует сессию.

**Запрос**

```xml
<Request>
  <SessionInit
    EnableExtraLogging="true" KillSessions="true" DoNotOpenSession="true"
    DoNotOpenSessionIfPossible="true" AliveActiveSession="true"/>
</Request>
```

| XML                           | Тип XML                               | Тип Rust       | Кратность | Назначение / формат                                         |
| ----------------------------- | ------------------------------------- | -------------- | :-------: | ----------------------------------------------------------- |
| `@EnableExtraLogging`         | `boolean` (формат зависит от сервера) | —              | `0..1`    |                                                             |
| `@KillSessions`               | `boolean` (формат зависит от сервера) | —              | `0..1`    |                                                             |
| `@DoNotOpenSession`           | `boolean` (формат зависит от сервера) | —              | `0..1`    |                                                             |
| `@DoNotOpenSessionIfPossible` | `boolean` (формат зависит от сервера) | —              | `0..1`    |                                                             |
| `@AliveActiveSession`         | `boolean` (формат зависит от сервера) | `Option<bool>` | `0..1`    | Флаг, указывающий, следует ли поддерживать активную сессию. |

**Успешный ответ**

```xml
<Response>
  <Session ID="text" DebugPipeName="text"/>
</Response>
```

Идентификатор сессии и, если доступно, имя отладочного канала.

| XML              | Тип XML  | Тип Rust | Кратность | Назначение / формат                                                               |
| ---------------- | -------- | -------- | :-------: | --------------------------------------------------------------------------------- |
| `@ID`            | `string` | `String` | `1`       | Идентификатор открытой сессии. Если значение не задано, передаётся пустая строка. |
| `@DebugPipeName` | `string` | `String` | `0..1`    | Имя отладочного канала.                                                           |

Структура [запроса](#xml-sessioninit) и [ответа](#xml-session).

### `SessionTimeoutSet`

Меняет тайм-аут сессии.

**Запрос**

```xml
<Request>
  <SessionTimeoutSet SessionID="session-id" Timeout="text"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@Timeout`   | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Подтверждение выполнения.

Структура [запроса](#xml-sessiontimeoutset) и [ответа](xml-structures.md#xml-done).

### `WebAuthenticationURLGet`

Возвращает URL цепочки веб-аутентификации.

**Запрос**

```xml
<Request>
  <WebAuthenticationURLGet/>
</Request>
```

**Успешный ответ**

```xml
<Response>
  <AuthenticationURL URL="text"/>
</Response>
```

| XML    | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------ | -------- | -------- | :-------: | -------------------------------------------------- |
| `@URL` | `string` | `String` | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-webauthenticationurlget) и [ответа](#xml-authenticationurl).

## XML-структуры

<a name="xml-authenticationkeyget"></a>

### `AuthenticationKeyGet`

```xml
<AuthenticationKeyGet/>
```

Возвращает ключ аутентификации.

Отдельного типа в библиотеке нет.

<a name="xml-authenticationkey"></a>

### `AuthenticationKey`

```xml
<AuthenticationKey Key="text"/>
```

Отдельного типа в библиотеке нет.

| XML    | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------ | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Key` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-authenticationurlget"></a>

### `AuthenticationURLGet`

```xml
<AuthenticationURLGet/>
```

Возвращает URL базовой аутентификации.

Rust: [`requests::AuthenticationURLGet`](../../src/requests.rs). Запрос на получение URL для авторизации.

```rust
pub struct AuthenticationURLGet {}
```

<a name="xml-authenticationurl"></a>

### `AuthenticationURL`

```xml
<AuthenticationURL URL="text"/>
```

Rust: [`responses::AuthenticationURL`](../../src/responses.rs). Ответ с URL для авторизации.

```rust
pub struct AuthenticationURL {
  #[serde(rename = "@URL")]
  pub url: String,
}
```

| XML    | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------ | -------- | -------- | :-------: | -------------------------------------------------- |
| `@URL` | `string` | `String` | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-autologonauthenticationurlget"></a>

### `AutoLogonAuthenticationURLGet`

```xml
<AutoLogonAuthenticationURLGet/>
```

Возвращает URL автоматического входа.

Отдельного типа в библиотеке нет.

<a name="xml-blobloadstream"></a>

### `BLOBLoadStream`

```xml
<BLOBLoadStream
  SessionID="session-id" ObjectID="object-id" ClassID="class-id" Qualificator="text"
  ErrorResponseType="text"/>
```

Возвращает URL для скачивания BLOB.

Отдельного типа в библиотеке нет.

| XML                  | Тип XML  | Тип Rust | Кратность | Назначение / формат    |
| -------------------- | -------- | -------- | :-------: | ---------------------- |
| `@SessionID`         | `string` | —        | `0..1`    | Идентификатор сессии.  |
| `@ObjectID`          | `string` | —        | `0..1`    | Идентификатор объекта. |
| `@ClassID`           | `string` | —        | `0..1`    | Идентификатор класса.  |
| `@Qualificator`      | `string` | —        | `0..1`    |                        |
| `@ErrorResponseType` | `string` | —        | `0..1`    |                        |

<a name="xml-blobload"></a>

### `BLOBLoad`

```xml
<BLOBLoad
  SessionID="session-id" ObjectID="object-id" ClassID="class-id" Qualificator="text"/>
```

Возвращает содержимое BLOB.

Отдельного типа в библиотеке нет.

| XML             | Тип XML  | Тип Rust | Кратность | Назначение / формат    |
| --------------- | -------- | -------- | :-------: | ---------------------- |
| `@SessionID`    | `string` | —        | `0..1`    | Идентификатор сессии.  |
| `@ObjectID`     | `string` | —        | `0..1`    | Идентификатор объекта. |
| `@ClassID`      | `string` | —        | `0..1`    | Идентификатор класса.  |
| `@Qualificator` | `string` | —        | `0..1`    |                        |

<a name="xml-blob"></a>

### `BLOB`

```xml
<BLOB BLOBContent="text"/>
```

Отдельного типа в библиотеке нет.

| XML            | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| -------------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@BLOBContent` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-blobsave"></a>

### `BLOBSave`

```xml
<BLOBSave
  SessionID="session-id" ObjectID="object-id" ClassID="class-id" Qualificator="text"
  Data="text"/>
```

Сохраняет переданный BLOB.

Отдельного типа в библиотеке нет.

| XML             | Тип XML  | Тип Rust | Кратность | Назначение / формат    |
| --------------- | -------- | -------- | :-------: | ---------------------- |
| `@SessionID`    | `string` | —        | `0..1`    | Идентификатор сессии.  |
| `@ObjectID`     | `string` | —        | `0..1`    | Идентификатор объекта. |
| `@ClassID`      | `string` | —        | `0..1`    | Идентификатор класса.  |
| `@Qualificator` | `string` | —        | `0..1`    |                        |
| `@Data`         | `string` | —        | `0..1`    |                        |

<a name="xml-blobsavestream"></a>

### `BLOBSaveStream`

```xml
<BLOBSaveStream
  SessionID="session-id" ObjectID="object-id" ClassID="class-id" Qualificator="text"
  UploadFieldName="text"/>
```

Возвращает URL для загрузки BLOB.

Отдельного типа в библиотеке нет.

| XML                | Тип XML  | Тип Rust | Кратность | Назначение / формат    |
| ------------------ | -------- | -------- | :-------: | ---------------------- |
| `@SessionID`       | `string` | —        | `0..1`    | Идентификатор сессии.  |
| `@ObjectID`        | `string` | —        | `0..1`    | Идентификатор объекта. |
| `@ClassID`         | `string` | —        | `0..1`    | Идентификатор класса.  |
| `@Qualificator`    | `string` | —        | `0..1`    |                        |
| `@UploadFieldName` | `string` | —        | `0..1`    |                        |

<a name="xml-clobloadstream"></a>

### `CLOBLoadStream`

```xml
<CLOBLoadStream
  SessionID="session-id" ObjectID="object-id" ClassID="class-id" Qualificator="text"
  ErrorResponseType="text"/>
```

Возвращает URL для скачивания CLOB.

Отдельного типа в библиотеке нет.

| XML                  | Тип XML  | Тип Rust | Кратность | Назначение / формат    |
| -------------------- | -------- | -------- | :-------: | ---------------------- |
| `@SessionID`         | `string` | —        | `0..1`    | Идентификатор сессии.  |
| `@ObjectID`          | `string` | —        | `0..1`    | Идентификатор объекта. |
| `@ClassID`           | `string` | —        | `0..1`    | Идентификатор класса.  |
| `@Qualificator`      | `string` | —        | `0..1`    |                        |
| `@ErrorResponseType` | `string` | —        | `0..1`    |                        |

<a name="xml-clobload"></a>

### `CLOBLoad`

```xml
<CLOBLoad
  SessionID="session-id" ObjectID="object-id" ClassID="class-id" Qualificator="text"/>
```

Возвращает текст CLOB.

Отдельного типа в библиотеке нет.

| XML             | Тип XML  | Тип Rust | Кратность | Назначение / формат    |
| --------------- | -------- | -------- | :-------: | ---------------------- |
| `@SessionID`    | `string` | —        | `0..1`    | Идентификатор сессии.  |
| `@ObjectID`     | `string` | —        | `0..1`    | Идентификатор объекта. |
| `@ClassID`      | `string` | —        | `0..1`    | Идентификатор класса.  |
| `@Qualificator` | `string` | —        | `0..1`    |                        |

<a name="xml-clob"></a>

### `CLOB`

```xml
<CLOB CLOBContent="text"/>
```

Отдельного типа в библиотеке нет.

| XML            | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| -------------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@CLOBContent` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-connect"></a>

### `Connect`

```xml
<Connect
  EnableExtraLogging="true" Login="text" Password="text" KillSessions="true"
  DoNotOpenSession="true">
  <clientInfo>text</clientInfo>
</Connect>
```

Открывает пользовательское подключение.

Отдельного типа в библиотеке нет.

| XML                   | Тип XML                               | Тип Rust | Кратность | Назначение / формат         |
| --------------------- | ------------------------------------- | -------- | :-------: | --------------------------- |
| `@EnableExtraLogging` | `boolean` (формат зависит от сервера) | —        | `0..1`    |                             |
| `@Login`              | `string`                              | —        | `0..1`    | Имя пользователя для входа. |
| `@Password`           | `string`                              | —        | `0..1`    | Пароль пользователя.        |
| `@KillSessions`       | `boolean` (формат зависит от сервера) | —        | `0..1`    |                             |
| `@DoNotOpenSession`   | `boolean` (формат зависит от сервера) | —        | `0..1`    |                             |
| `clientInfo`          | `string`                              | —        | `0..1`    |                             |

<a name="xml-session"></a>

### `Session`

```xml
<Session ID="text" DebugPipeName="text"/>
```

Идентификатор сессии и, если доступно, имя отладочного канала.

Rust: [`responses::Session`](../../src/responses.rs). Ответ с данными успешно инициализированной сессии.

```rust
pub struct Session {
  #[serde(rename = "@ID")]
  pub session_id: String,
  #[serde(rename = "@DebugPipeName")]
  pub debug_pipe_name: String,
}
```

| XML              | Тип XML  | Тип Rust | Кратность | Назначение / формат                                                               |
| ---------------- | -------- | -------- | :-------: | --------------------------------------------------------------------------------- |
| `@ID`            | `string` | `String` | `1`       | Идентификатор открытой сессии. Если значение не задано, передаётся пустая строка. |
| `@DebugPipeName` | `string` | `String` | `0..1`    | Имя отладочного канала.                                                           |

<a name="xml-dseexchange"></a>

### `DSEExchange`

```xml
<DSEExchange SessionID="session-id" DSEServer="text" InputDocument="text"/>
```

Отдельного типа в библиотеке нет.

| XML              | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ---------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`     | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@DSEServer`     | `string` | —        | `0..1`    |                       |
| `@InputDocument` | `string` | —        | `0..1`    |                       |

<a name="xml-dseresponse"></a>

### `DSEResponse`

```xml
<DSEResponse OutputDocument="text"/>
```

Отдельного типа в библиотеке нет.

| XML               | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| ----------------- | -------- | -------- | :-------: | ------------------- |
| `@OutputDocument` | `string` | —        | `0..1`    |                     |

<a name="xml-debugpipenameget"></a>

### `DebugPipeNameGet`

```xml
<DebugPipeNameGet SessionID="session-id"/>
```

Возвращает имя отладочного канала.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

<a name="xml-debugpipename"></a>

### `DebugPipeName`

```xml
<DebugPipeName Value="text"/>
```

Отдельного типа в библиотеке нет.

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| -------- | -------- | -------- | :-------: | ------------------- |
| `@Value` | `string` | —        | `0..1`    |                     |

<a name="xml-debugtextget"></a>

### `DebugTextGet`

```xml
<DebugTextGet SessionID="session-id" Direction="text"/>
```

Возвращает отладочный текст.

Rust: [`requests::DebugTextGet`](../../src/requests.rs). Запрос отладочного текста.

```rust
pub struct DebugTextGet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  #[serde(rename = "@Direction")]
  pub direction: &'a str,
}
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |
| `@Direction` | `string` | `&'a str` | `0..1`    | Направление отладки. |

<a name="xml-debugtext"></a>

### `DebugText`

```xml
<DebugText Value="text"/>
```

Rust: [`responses::DebugText`](../../src/responses.rs). Отладочный текст.

```rust
pub struct DebugText {
  #[serde(rename = "@Value")]
  pub value: String,
}
```

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| -------- | -------- | -------- | :-------: | ------------------- |
| `@Value` | `string` | `String` | `0..1`    | Отладочная информация (может быть пустой). |

<a name="xml-disconnect"></a>

### `Disconnect`

```xml
<Disconnect SessionID="session-id"/>
```

Завершает пользовательское подключение.

Rust: [`requests::Disconnect`](../../src/requests.rs). Запрос на деактивацию (завершение) сессии.

```rust
pub struct Disconnect<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |

<a name="xml-fileonreportpathget"></a>

### `FileOnReportPathGet`

```xml
<FileOnReportPathGet SessionID="session-id" RemotePath="text" MD5Hash="text"/>
```

Возвращает файл из каталога отчётов.

Отдельного типа в библиотеке нет.

| XML           | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`  | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@RemotePath` | `string` | —        | `0..1`    |                       |
| `@MD5Hash`    | `string` | —        | `0..1`    |                       |

<a name="xml-fileonreportpath"></a>

### `FileOnReportPath`

```xml
<FileOnReportPath Body="text">
  <fileName>text</fileName>
  <equalMD5>true</equalMD5>
</FileOnReportPath>
```

Отдельного типа в библиотеке нет.

| XML        | Тип XML                               | Тип Rust | Кратность | Назначение / формат |
| ---------- | ------------------------------------- | -------- | :-------: | ------------------- |
| `@Body`    | `string`                              | —        | `0..1`    |                     |
| `fileName` | `string`                              | —        | `0..1`    |                     |
| `equalMD5` | `boolean` (формат зависит от сервера) | —        | `0..1`    |                     |

<a name="xml-fileonreportpathgetstream"></a>

### `FileOnReportPathGetStream`

```xml
<FileOnReportPathGetStream SessionID="session-id" RemotePath="text" MD5Hash="text"/>
```

Возвращает URL файла из каталога отчётов.

Отдельного типа в библиотеке нет.

| XML           | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`  | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@RemotePath` | `string` | —        | `0..1`    |                       |
| `@MD5Hash`    | `string` | —        | `0..1`    |                       |

<a name="xml-helpcomment"></a>

### `HelpComment`

```xml
<HelpComment
  ID="text" CollectionID="text" HelpCommentCreated="text" HelpCommentEdited="text"
  HelpCommentORG="text" HelpCommentFIO="text" HelpCommentBody="text"
  HelpCommentInDoc="text" HelpCommentUserCanEdit="text"/>
```

Отдельного типа в библиотеке нет.

| XML                       | Тип XML  | Тип Rust | Кратность | Назначение / формат                                                         |
| ------------------------- | -------- | -------- | :-------: | --------------------------------------------------------------------------- |
| `@ID`                     | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка.                          |
| `@CollectionID`           | `string` | —        | `1`       | Идентификатор коллекции. Если значение не задано, передаётся пустая строка. |
| `@HelpCommentCreated`     | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка.                          |
| `@HelpCommentEdited`      | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка.                          |
| `@HelpCommentORG`         | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка.                          |
| `@HelpCommentFIO`         | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка.                          |
| `@HelpCommentBody`        | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка.                          |
| `@HelpCommentInDoc`       | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка.                          |
| `@HelpCommentUserCanEdit` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка.                          |

<a name="xml-helpcommentget"></a>

### `HelpCommentGet`

```xml
<HelpCommentGet
  SessionID="session-id" HelpFileName="text" HelpTopicID="text"
  HelpFileNameColumn="text" HelpTopicIDColumn="text" HelpCommentsColumn="text"
  HelpCommentORGColumn="text" HelpCommentCreatedColumn="text"
  HelpCommentEditedColumn="text" HelpCommentFIOColumn="text"
  HelpCommentBodyColumn="text" HelpCommentInDocColumn="text"
  HelpCommentUserCanEditColumn="text" HelpCommentUserNameColumn="text"
  ShowCommentsOfOtherCompanies="true"/>
```

Возвращает справочный комментарий.

Отдельного типа в библиотеке нет.

| XML                             | Тип XML                               | Тип Rust | Кратность | Назначение / формат   |
| ------------------------------- | ------------------------------------- | -------- | :-------: | --------------------- |
| `@SessionID`                    | `string`                              | —        | `0..1`    | Идентификатор сессии. |
| `@HelpFileName`                 | `string`                              | —        | `0..1`    |                       |
| `@HelpTopicID`                  | `string`                              | —        | `0..1`    |                       |
| `@HelpFileNameColumn`           | `string`                              | —        | `0..1`    |                       |
| `@HelpTopicIDColumn`            | `string`                              | —        | `0..1`    |                       |
| `@HelpCommentsColumn`           | `string`                              | —        | `0..1`    |                       |
| `@HelpCommentORGColumn`         | `string`                              | —        | `0..1`    |                       |
| `@HelpCommentCreatedColumn`     | `string`                              | —        | `0..1`    |                       |
| `@HelpCommentEditedColumn`      | `string`                              | —        | `0..1`    |                       |
| `@HelpCommentFIOColumn`         | `string`                              | —        | `0..1`    |                       |
| `@HelpCommentBodyColumn`        | `string`                              | —        | `0..1`    |                       |
| `@HelpCommentInDocColumn`       | `string`                              | —        | `0..1`    |                       |
| `@HelpCommentUserCanEditColumn` | `string`                              | —        | `0..1`    |                       |
| `@HelpCommentUserNameColumn`    | `string`                              | —        | `0..1`    |                       |
| `@ShowCommentsOfOtherCompanies` | `boolean` (формат зависит от сервера) | —        | `0..1`    |                       |

<a name="xml-helpcomments"></a>

### `HelpComments`

```xml
<HelpComments>
  <HelpComment><!-- структура: HelpComment --></HelpComment>
</HelpComments>
```

Отдельного типа в библиотеке нет.

| XML           | Тип XML                           | Тип Rust | Кратность | Назначение / формат |
| ------------- | --------------------------------- | -------- | :-------: | ------------------- |
| `HelpComment` | [`HelpComment`](#xml-helpcomment) | —        | `0..*`    |                     |

<a name="xml-helpdata"></a>

### `HelpData`

```xml
<HelpData HelpFileName="text" HelpTopicID="text" HelpCondition="text"/>
```

Отдельного типа в библиотеке нет.

| XML              | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| ---------------- | -------- | -------- | :-------: | ------------------- |
| `@HelpFileName`  | `string` | —        | `0..1`    |                     |
| `@HelpTopicID`   | `string` | —        | `0..1`    |                     |
| `@HelpCondition` | `string` | —        | `0..1`    |                     |

<a name="xml-helpobjectdataget"></a>

### `HelpObjectDataGet`

```xml
<HelpObjectDataGet
  SessionID="session-id" HelpID="text" HelpObjectType="text"
  HelpConditionIsNULL="true" HelpFileNameColumn="text" HelpTopicIDColumn="text"
  HelpConditionColumn="text" HelpIDColumn="text" HelpObjectTypeColumn="text"/>
```

Возвращает справочные данные объекта.

Отдельного типа в библиотеке нет.

| XML                     | Тип XML                               | Тип Rust | Кратность | Назначение / формат   |
| ----------------------- | ------------------------------------- | -------- | :-------: | --------------------- |
| `@SessionID`            | `string`                              | —        | `0..1`    | Идентификатор сессии. |
| `@HelpID`               | `string`                              | —        | `0..1`    |                       |
| `@HelpObjectType`       | `string`                              | —        | `0..1`    |                       |
| `@HelpConditionIsNULL`  | `boolean` (формат зависит от сервера) | —        | `0..1`    |                       |
| `@HelpFileNameColumn`   | `string`                              | —        | `0..1`    |                       |
| `@HelpTopicIDColumn`    | `string`                              | —        | `0..1`    |                       |
| `@HelpConditionColumn`  | `string`                              | —        | `0..1`    |                       |
| `@HelpIDColumn`         | `string`                              | —        | `0..1`    |                       |
| `@HelpObjectTypeColumn` | `string`                              | —        | `0..1`    |                       |

<a name="xml-helpobjectdata"></a>

### `HelpObjectData`

```xml
<HelpObjectData>
  <HelpData><!-- структура: HelpData --></HelpData>
</HelpObjectData>
```

Отдельного типа в библиотеке нет.

| XML        | Тип XML                     | Тип Rust | Кратность | Назначение / формат |
| ---------- | --------------------------- | -------- | :-------: | ------------------- |
| `HelpData` | [`HelpData`](#xml-helpdata) | —        | `0..*`    |                     |

<a name="xml-nclobloadstream"></a>

### `NCLOBLoadStream`

```xml
<NCLOBLoadStream
  SessionID="session-id" ObjectID="object-id" ClassID="class-id" Qualificator="text"
  ErrorResponseType="text"/>
```

Возвращает URL для скачивания NCLOB.

Отдельного типа в библиотеке нет.

| XML                  | Тип XML  | Тип Rust | Кратность | Назначение / формат    |
| -------------------- | -------- | -------- | :-------: | ---------------------- |
| `@SessionID`         | `string` | —        | `0..1`    | Идентификатор сессии.  |
| `@ObjectID`          | `string` | —        | `0..1`    | Идентификатор объекта. |
| `@ClassID`           | `string` | —        | `0..1`    | Идентификатор класса.  |
| `@Qualificator`      | `string` | —        | `0..1`    |                        |
| `@ErrorResponseType` | `string` | —        | `0..1`    |                        |

<a name="xml-nclob"></a>

### `NCLOB`

```xml
<NCLOB NCLOBContent="text"/>
```

Отдельного типа в библиотеке нет.

| XML             | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| --------------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@NCLOBContent` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-novoallowedcheck"></a>

### `NovoAllowedCheck`

```xml
<NovoAllowedCheck SessionID="session-id"/>
```

Rust: [`requests::NovoAllowedCheck`](../../src/requests.rs). Проверяет доступность NOVO.

```rust
pub struct NovoAllowedCheck<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |

<a name="xml-novoallowedcheckresult"></a>

### `NovoAllowedCheckResult`

```xml
<NovoAllowedCheckResult Value="text"/>
```

Rust: [`responses::NovoAllowedCheckResult`](../../src/responses.rs). Результат проверки доступности NOVO.

```rust
pub struct NovoAllowedCheckResult {
  #[serde(rename = "@Value", with = "string_as_bool")]
  pub value: bool,
}
```

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| -------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Value` | `string` | `bool`   | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-oledelete"></a>

### `OLEDelete`

```xml
<OLEDelete
  SessionID="session-id" ObjectID="object-id" ClassID="class-id" Qualificator="text"/>
```

Удаляет OLE-данные.

Отдельного типа в библиотеке нет.

| XML             | Тип XML  | Тип Rust | Кратность | Назначение / формат    |
| --------------- | -------- | -------- | :-------: | ---------------------- |
| `@SessionID`    | `string` | —        | `0..1`    | Идентификатор сессии.  |
| `@ObjectID`     | `string` | —        | `0..1`    | Идентификатор объекта. |
| `@ClassID`      | `string` | —        | `0..1`    | Идентификатор класса.  |
| `@Qualificator` | `string` | —        | `0..1`    |                        |

<a name="xml-oleload"></a>

### `OLELoad`

```xml
<OLELoad SessionID="session-id" LongDataID="1"/>
```

Загружает OLE-данные.

Отдельного типа в библиотеке нет.

| XML           | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`  | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@LongDataID` | `long`   | —        | `1`       |                       |

<a name="xml-oleobject-ответ-на-oleload"></a>

### `OLEObject` (ответ на OLELoad)

```xml
<OLEObject Data="text"/>
```

Отдельного типа в библиотеке нет.

| XML     | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Data` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-olesave"></a>

### `OLESave`

```xml
<OLESave
  SessionID="session-id" ObjectID="object-id" ClassID="class-id" Qualificator="text"
  Data="text" DoCommit="true"/>
```

Сохраняет OLE-данные.

Отдельного типа в библиотеке нет.

| XML             | Тип XML                               | Тип Rust | Кратность | Назначение / формат    |
| --------------- | ------------------------------------- | -------- | :-------: | ---------------------- |
| `@SessionID`    | `string`                              | —        | `0..1`    | Идентификатор сессии.  |
| `@ObjectID`     | `string`                              | —        | `0..1`    | Идентификатор объекта. |
| `@ClassID`      | `string`                              | —        | `0..1`    | Идентификатор класса.  |
| `@Qualificator` | `string`                              | —        | `0..1`    |                        |
| `@Data`         | `string`                              | —        | `0..1`    |                        |
| `@DoCommit`     | `boolean` (формат зависит от сервера) | —        | `0..1`    |                        |

<a name="xml-oleobject-ответ-на-olesave"></a>

### `OLEObject` (ответ на OLESave)

```xml
<OLEObject LongDataID="text"/>
```

Отдельного типа в библиотеке нет.

| XML           | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@LongDataID` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-objectstatechange"></a>

### `ObjectStateChange`

```xml
<ObjectStateChange
  SessionID="session-id" ObjectID="object-id" ClassID="class-id" TargetState="text"
  DebugLevel="text" DoCommit="true" TransitionMethodShortName="text"/>
```

Меняет состояние объекта.

Отдельного типа в библиотеке нет.

| XML                          | Тип XML                               | Тип Rust | Кратность | Назначение / формат    |
| ---------------------------- | ------------------------------------- | -------- | :-------: | ---------------------- |
| `@SessionID`                 | `string`                              | —        | `0..1`    | Идентификатор сессии.  |
| `@ObjectID`                  | `string`                              | —        | `0..1`    | Идентификатор объекта. |
| `@ClassID`                   | `string`                              | —        | `0..1`    | Идентификатор класса.  |
| `@TargetState`               | `string`                              | —        | `0..1`    |                        |
| `@DebugLevel`                | `string`                              | —        | `0..1`    |                        |
| `@DoCommit`                  | `boolean` (формат зависит от сервера) | —        | `0..1`    |                        |
| `@TransitionMethodShortName` | `string`                              | —        | `0..1`    |                        |

<a name="xml-passwordchange"></a>

### `PasswordChange`

```xml
<PasswordChange Login="text" OldPassword="text" NewPassword="text">
  <clientInfo>text</clientInfo>
</PasswordChange>
```

Меняет пароль пользователя.

Отдельного типа в библиотеке нет.

| XML            | Тип XML  | Тип Rust | Кратность | Назначение / формат         |
| -------------- | -------- | -------- | :-------: | --------------------------- |
| `@Login`       | `string` | —        | `0..1`    | Имя пользователя для входа. |
| `@OldPassword` | `string` | —        | `0..1`    | Текущий пароль.             |
| `@NewPassword` | `string` | —        | `0..1`    | Новый пароль.               |
| `clientInfo`   | `string` | —        | `0..1`    |                             |

<a name="xml-pipetextget"></a>

### `PipeTextGet`

```xml
<PipeTextGet SessionID="session-id" PipeName="text"/>
```

Читает текст из канала.

Rust: [`requests::PipeTextGet`](../../src/requests.rs). Запрос текста из отладочного канала (Pipe).

```rust
pub struct PipeTextGet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  #[serde(rename = "@PipeName")]
  pub pipe_name: &'a str,
}
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат                                       |
| ------------ | -------- | --------- | :-------: | --------------------------------------------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии.                                     |
| `@PipeName`  | `string` | `&'a str` | `0..1`    | Имя канала, например `DebugPipeName` из ответа `Session`. |

<a name="xml-pipetext"></a>

### `PipeText`

```xml
<PipeText Value="text"/>
```

Rust: [`responses::PipeText`](../../src/responses.rs). Текст из отладочного канала.

```rust
pub struct PipeText {
  #[serde(rename = "@Value")]
  pub value: String,
}
```

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| -------- | -------- | -------- | :-------: | ------------------- |
| `@Value` | `string` | `String` | `0..1`    | Текст из канала. |

<a name="xml-printmacro"></a>

### `PrintMacro`

```xml
<PrintMacro DriverID="text" MacroName="text" MacroValue="text"/>
```

Отдельного типа в библиотеке нет.

| XML           | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@DriverID`   | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@MacroName`  | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@MacroValue` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-printmacrosinfoget"></a>

### `PrintMacrosInfoGet`

```xml
<PrintMacrosInfoGet SessionID="session-id"/>
```

Возвращает сведения о макросах печати.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

<a name="xml-printmacrosinfo"></a>

### `PrintMacrosInfo`

```xml
<PrintMacrosInfo Count="1"/>
```

Отдельного типа в библиотеке нет.

| XML      | Тип XML | Тип Rust | Кратность | Назначение / формат |
| -------- | ------- | -------- | :-------: | ------------------- |
| `@Count` | `int`   | —        | `1`       |                     |

<a name="xml-printmacrosmacrosget"></a>

### `PrintMacrosMacrosGet`

```xml
<PrintMacrosMacrosGet SessionID="session-id"/>
```

Возвращает макросы печати.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

<a name="xml-printmacros"></a>

### `PrintMacros`

```xml
<PrintMacros>
  <PrintMacro><!-- структура: PrintMacro --></PrintMacro>
</PrintMacros>
```

Отдельного типа в библиотеке нет.

| XML          | Тип XML                         | Тип Rust | Кратность | Назначение / формат |
| ------------ | ------------------------------- | -------- | :-------: | ------------------- |
| `PrintMacro` | [`PrintMacro`](#xml-printmacro) | —        | `0..*`    |                     |

<a name="xml-printmacrosprintersdriversget"></a>

### `PrintMacrosPrintersDriversGet`

```xml
<PrintMacrosPrintersDriversGet SessionID="session-id"/>
```

Возвращает драйверы принтеров для печати.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

<a name="xml-printersdrivers"></a>

### `PrintersDrivers`

```xml
<PrintersDrivers>
  <PrinterDriver><!-- структура: PrinterDriver --></PrinterDriver>
</PrintersDrivers>
```

Отдельного типа в библиотеке нет.

| XML             | Тип XML                               | Тип Rust | Кратность | Назначение / формат |
| --------------- | ------------------------------------- | -------- | :-------: | ------------------- |
| `PrinterDriver` | [`PrinterDriver`](#xml-printerdriver) | —        | `0..*`    |                     |

<a name="xml-printerdriver"></a>

### `PrinterDriver`

```xml
<PrinterDriver DriverID="text" DriverName="text" Proxy="text"/>
```

Отдельного типа в библиотеке нет.

| XML           | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@DriverID`   | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@DriverName` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@Proxy`      | `string` | —        | `0..1`    |                                                    |

<a name="xml-protocolinfoget"></a>

### `ProtocolInfoGet`

```xml
<ProtocolInfoGet SessionID="session-id"/>
```

Возвращает сведения о версии протокола.

Rust: [`requests::ProtocolInfoGet`](../../src/requests.rs). Запрос версии протокола API.

```rust
pub struct ProtocolInfoGet {}
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

<a name="xml-protocolinfo"></a>

### `ProtocolInfo`

```xml
<ProtocolInfo Version="text"/>
```

Rust: [`responses::ProtocolInfo`](../../src/responses.rs). Информация о версии протокола.

```rust
pub struct ProtocolInfo {
  #[serde(rename = "@Version")]
  pub version: String,
}
```

| XML        | Тип XML  | Тип Rust | Кратность | Назначение / формат                       |
| ---------- | -------- | -------- | :-------: | ----------------------------------------- |
| `@Version` | `string` | `String` | `0..1`    | Версия XML-протокола из настроек сервера. |

<a name="xml-serverdateget"></a>

### `ServerDateGet`

```xml
<ServerDateGet SessionID="session-id"/>
```

Возвращает дату и время сервера.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

<a name="xml-serverdate"></a>

### `ServerDate`

```xml
<ServerDate Value="01/01/2026 00:00:00"/>
```

Отдельного типа в библиотеке нет.

| XML      | Тип XML                          | Тип Rust | Кратность | Назначение / формат                                |
| -------- | -------------------------------- | -------- | :-------: | -------------------------------------------------- |
| `@Value` | `string` (`dd/MM/yyyy HH:mm:ss`) | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-servererrormessagecheck"></a>

### `ServerErrorMessageCheck`

```xml
<ServerErrorMessageCheck SessionID="session-id" ErrorText="text"/>
```

Проверяет наличие сообщения об ошибке сервера.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@ErrorText` | `string` | —        | `0..1`    |                       |

<a name="xml-servererrormessage"></a>

### `ServerErrorMessage`

```xml
<ServerErrorMessage ErrorNumber="text" ErrorText="text"/>
```

Отдельного типа в библиотеке нет.

| XML            | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| -------------- | -------- | -------- | :-------: | ------------------- |
| `@ErrorNumber` | `string` | —        | `0..1`    |                     |
| `@ErrorText`   | `string` | —        | `0..1`    |                     |

<a name="xml-sessioninit"></a>

### `SessionInit`

```xml
<SessionInit
  EnableExtraLogging="true" KillSessions="true" DoNotOpenSession="true"
  DoNotOpenSessionIfPossible="true" AliveActiveSession="true"/>
```

Инициализирует сессию.

Rust: [`requests::SessionInit`](../../src/requests.rs). Запрос на инициализацию (активацию) сессии.

```rust
pub struct SessionInit {
  #[serde(rename = "@AliveActiveSession", default, skip_serializing_if = "Option::is_none")]
  pub alive_active_session: Option<bool>,
}
```

| XML                           | Тип XML                               | Тип Rust       | Кратность | Назначение / формат                                         |
| ----------------------------- | ------------------------------------- | -------------- | :-------: | ----------------------------------------------------------- |
| `@EnableExtraLogging`         | `boolean` (формат зависит от сервера) | —              | `0..1`    |                                                             |
| `@KillSessions`               | `boolean` (формат зависит от сервера) | —              | `0..1`    |                                                             |
| `@DoNotOpenSession`           | `boolean` (формат зависит от сервера) | —              | `0..1`    |                                                             |
| `@DoNotOpenSessionIfPossible` | `boolean` (формат зависит от сервера) | —              | `0..1`    |                                                             |
| `@AliveActiveSession`         | `boolean` (формат зависит от сервера) | `Option<bool>` | `0..1`    | Флаг, указывающий, следует ли поддерживать активную сессию. |

<a name="xml-sessiontimeoutset"></a>

### `SessionTimeoutSet`

```xml
<SessionTimeoutSet SessionID="session-id" Timeout="text"/>
```

Меняет тайм-аут сессии.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@Timeout`   | `string` | —        | `0..1`    |                       |

<a name="xml-webauthenticationurlget"></a>

### `WebAuthenticationURLGet`

```xml
<WebAuthenticationURLGet/>
```

Возвращает URL цепочки веб-аутентификации.

Отдельного типа в библиотеке нет.
