# Общие XML-структуры

[Содержание протокола](../protocol.md)

В запросе или ответе имя вложенного тега задаёт родительская структура. Оно может отличаться от имени тега в отдельном примере.

## Поддержка в Rust: оболочки, ошибки и потоковые варианты

| XML / HTTP | Статус | Реализация |
| --- | :---: | --- |
| [`Request`](#xml-request) | ⚠️ | `Request<T>` отправляет одну команду; отдельного поля `clientInfo` нет. |
| [`Response` (результат команды)](#xml-response-результат-команды) | ⚠️ | `Response` разбирает варианты из `ResponseBody`. |
| [`CompositeRequest`](#xml-compositerequest) | ❌ | Нет пакетной отправки. |
| [`CompositeResponse`](#xml-compositeresponse) | ❌ | Нет разбора пакетного ответа. |
| [`Error`](#xml-error) | ⚠️ | `Error` читает `@Text` и требует `ServerErrorInfo`; `@Flags` не сохраняется. |
| [`ServerErrorInfo`](#xml-servererrorinfo) | ✅ | `ServerErrorInfo`. |
| [`NotFound`](#xml-notfound) | ✅ | `ResponseBody::NotFound`; `Client::class_get` возвращает `None`. |
| [`Response` (ошибка HTTP 500)](#xml-response-ошибка-http-500) | ⚠️ | HTTP-ошибка возвращается как `Error::Http`, XML не разбирается. |
| HTTP 406 `Invalid request` | ⚠️ | HTTP-ошибка возвращается как `Error::Http`, текст ответа не разбирается. |
| [`StreamData`](#xml-streamdata) | ✅ | `StreamData` разбирается; `Client::embedded_interaction_get_resource` возвращает URL. |
| [`CLOB`](connection.md#xml-clob), [`BLOB`](connection.md#xml-blob) | ✅ | Разбираются методами `Client::clob_load` и `Client::blob_load` через отдельную оболочку ответа. |
| [`Row`](views.md#xml-row) (потоковый) | ❌ | `Row` моделирует `RowItem`; отдельного потокового обработчика динамических колонок нет. |
| [`NCLOB`](connection.md#xml-nclob) | ❌ | Нет варианта `ResponseBody`; `NCLOBLoadStream` по протоколу возвращает `StreamData`. |

<a name="xml-checkresult"></a>

## `CheckResult`

```xml
<CheckResult Value="text"/>
```

Rust: [`responses::CheckResult`](../../src/responses.rs). Универсальный результат проверки (например, вхождения в группу).

```rust
pub struct CheckResult {
  #[serde(rename = "@Value")]
  pub value: String,
}
```

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат                                                                                           |
| -------- | -------- | -------- | :-------: | ------------------------------------------------------------------------------------------------------------- |
| `@Value` | `string` | `String` | `1`       | Результат проверки. Возможные значения зависят от команды. Если значение не задано, передаётся пустая строка. |

<a name="xml-compositerequest"></a>

## `CompositeRequest`

```xml
<CompositeRequest>
  <Request><!-- структура: Request --></Request>
</CompositeRequest>
```

Отдельного типа в библиотеке нет.

| XML       | Тип XML                   | Тип Rust | Кратность | Назначение / формат |
| --------- | ------------------------- | -------- | :-------: | ------------------- |
| `Request` | [`Request`](#xml-request) | —        | `0..*`    |                     |

<a name="xml-compositeresponse"></a>

## `CompositeResponse`

```xml
<CompositeResponse>
  <Response><!-- структура: Response (результат команды) --></Response>
</CompositeResponse>
```

Отдельного типа в библиотеке нет.

| XML        | Тип XML                                                           | Тип Rust | Кратность | Назначение / формат |
| ---------- | ----------------------------------------------------------------- | -------- | :-------: | ------------------- |
| `Response` | [`Response` (результат команды)](#xml-response-результат-команды) | —        | `0..*`    |                     |

<a name="xml-error"></a>

## `Error`

```xml
<Error Text="text" Flags="text">
  <ServerErrorInfo><!-- структура: ServerErrorInfo --></ServerErrorInfo>
</Error>
```

Ошибка выполнения команды.

Rust: [`responses::Error`](../../src/responses.rs). Структура ошибки API.

```rust
pub struct Error {
  #[serde(rename = "@Text")]
  pub text: String,
  #[serde(rename = "ServerErrorInfo")]
  pub body: ServerErrorInfo,
}
```

| XML               | Тип XML                                   | Тип Rust          | Кратность | Назначение / формат                                                                                                                            |
| ----------------- | ----------------------------------------- | ----------------- | :-------: | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| `@Text`           | `string`                                  | `String`          | `1`       | Сообщение об ошибке. Если значение не задано, передаётся пустая строка.                                                                        |
| `@Flags`          | `string`                                  | —                 | `0..1`    | Флаги через `\|`: `ObjectLocked`, `PasswordExpired`, `BadSession`, `SessionRemoved`, `SignRequired`, `SessionsExceed`, `UserDefinedException`. |
| `ServerErrorInfo` | [`ServerErrorInfo`](#xml-servererrorinfo) | `ServerErrorInfo` | `0..1`    | Подробности ошибки, если их добавил сервер.                                                                                                    |

<a name="xml-notfound"></a>

## `NotFound`

```xml
<NotFound/>
```

Rust: [`responses::NotFound`](../../src/responses.rs). Пустой ответ: запрошенные данные не найдены.

```rust
pub struct NotFound {}
```

<a name="xml-servererrorinfo"></a>

## `ServerErrorInfo`

```xml
<ServerErrorInfo Text="text"/>
```

Подробности ошибки выполнения команды.

Rust: [`responses::ServerErrorInfo`](../../src/responses.rs). Детали серверной ошибки.

```rust
pub struct ServerErrorInfo {
  #[serde(rename = "@Text")]
  pub text: String,
}
```

| XML     | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Text` | `string` | `String` | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-response-ошибка-http-500"></a>

## `Response` (ошибка HTTP 500)

```xml
<Response>
  <Error><!-- структура: Error --></Error>
</Response>
```

`Client` проверяет HTTP-статус до разбора XML. При HTTP 500 возвращается `Error::Http`, а XML-тело не разбирается.

| XML     | Тип XML               | Тип Rust | Кратность | Назначение / формат |
| ------- | --------------------- | -------- | :-------: | ------------------- |
| `Error` | [`Error`](#xml-error) | —        | `0..1`    |                     |

<a name="xml-request"></a>

## `Request`

```xml
<Request>
  <clientInfo>text</clientInfo>
  <!-- команда -->
</Request>
```

Rust: [`requests::Request`](../../src/requests.rs). Обёртка XML-запроса к API.

```rust
#[serde(rename = "Request")]
pub struct Request<T> {
  #[serde(rename = "$value")]
  pub body: T,
}
```

`Request<T>` сериализует одну команду через `body`. У обёртки нет отдельного поля `clientInfo`.

| XML          | Тип XML                     | Тип Rust | Кратность         | Назначение / формат                                           |
| ------------ | --------------------------- | -------- | :---------------: | ------------------------------------------------------------- |
| `clientInfo` | `string`                    | —        | `0..1`            | В одиночном запросе сервер заменяет значение адресом клиента. |
| команда      | [элемент команды](../protocol.md#команды) | `T`      | `1` (выполняется) | Сервер выполняет первую команду.                              |
<a name="xml-response-результат-команды"></a>

## `Response` (результат команды)

```xml
<Response>
  <!-- результат -->
</Response>
```

Rust: [`responses::Response`](../../src/responses.rs). Обёртка XML-ответа сервера.

```rust
#[serde(rename = "Response")]
pub struct Response {
  #[serde(rename = "$value")]
  pub body: ResponseBody,
}
```

Rust: [`responses::ResponseBody`](../../src/responses.rs). Тело ответа.

```rust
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
  CountCancelable(CountCancelable),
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
```

`body` содержит один вариант `ResponseBody`. Только перечисленные в Rust enum варианты разбираются библиотекой.

Возможные элементы внутри `<Response>`:

- [`AuthenticationKey`](connection.md#xml-authenticationkey)
- [`AuthenticationURL`](connection.md#xml-authenticationurl)
- `<Class>` [`Class` (описание класса)](classes-and-types.md#xml-class-описание-класса)
- [`BLOB`](connection.md#xml-blob)
- [`Done`](#xml-done)
- [`CheckResult`](#xml-checkresult)
- [`ClassAttributes`](classes-and-types.md#xml-classattributes)
- [`ChildClasses`](classes-and-types.md#xml-childclasses)
- `<Result>` [`Result` (ответ на ClassDefaultRequisiteGet)](objects.md#xml-result-ответ-на-classdefaultrequisiteget)
- [`Classes`](classes-and-types.md#xml-classes)
- `<MethodsGroups>` [`MethodsGroups` (системные группы)](methods.md#xml-methodsgroups-системные-группы)
- `<MethodsGroups>` [`MethodsGroups` (пользовательские группы)](methods.md#xml-methodsgroups-пользовательские-группы)
- [`MethodGroupMembers`](methods.md#xml-methodgroupmembers)
- [`MethodsGroupUser`](methods.md#xml-methodsgroupuser)
- `<Methods>` [`Methods` (методы класса)](methods.md#xml-methods-методы-класса)
- [`States`](classes-and-types.md#xml-states)
- [`Transitions`](classes-and-types.md#xml-transitions)
- `<Views>` [`Views` (представления класса)](views.md#xml-views-представления-класса)
- `<Views>` [`Views` (представления со ссылками)](views.md#xml-views-представления-со-ссылками)
- [`CLOB`](connection.md#xml-clob)
- [`CombosData`](views.md#xml-combosdata)
- [`Session`](connection.md#xml-session)
- [`ContextInformationDataGetResult`](context-information.md#xml-contextinformationdatagetresult)
- [`ContextInformationStandardCommentsGetResult`](context-information.md#xml-contextinformationstandardcommentsgetresult)
- [`DebugPipeName`](connection.md#xml-debugpipename)
- [`DebugText`](connection.md#xml-debugtext)
- [`DSEResponse`](connection.md#xml-dseresponse)
- [`Attributes`](electronic-documents.md#xml-attributes)
- [`EdocAvestSupport`](electronic-documents.md#xml-edocavestsupport)
- [`Certificates`](electronic-documents.md#xml-certificates)
- [`EdocEnabled`](electronic-documents.md#xml-edocenabled)
- [`EdocPKISupport`](electronic-documents.md#xml-edocpkisupport)
- `<User>` [`User` (ответ на EdocUserGet)](electronic-documents.md#xml-user-ответ-на-edocuserget)
- [`EdocVersion`](electronic-documents.md#xml-edocversion)
- [`Error`](#xml-error)
- [`FileOnReportPath`](connection.md#xml-fileonreportpath)
- [`Form`](forms.md#xml-form)
- [`FormControls`](forms.md#xml-formcontrols)
- [`GuidesGroups`](classes-and-types.md#xml-guidesgroups)
- [`Guides`](classes-and-types.md#xml-guides)
- [`HelpComments`](connection.md#xml-helpcomments)
- [`HelpObjectData`](connection.md#xml-helpobjectdata)
- [`InstallationID`](licensing.md#xml-installationid)
- `<LicensingIsGULCheck>` [`LicensingIsGULCheck` (ответ)](licensing.md#xml-licensingisgulcheck-ответ)
- [`DataIDs`](licensing.md#xml-dataids)
- [`LicenseData`](licensing.md#xml-licensedata)
- [`SystemID`](licensing.md#xml-systemid)
- [`LockResult`](objects.md#xml-lockresult)
- `<Method>` [`Method` (описание метода)](methods.md#xml-method-описание-метода)
- [`BindingsCheck`](methods.md#xml-bindingscheck)
- `<Result>` [`Result` (ответ на MethodExecute)](methods.md#xml-result-ответ-на-methodexecute)
- [`Validate`](methods.md#xml-validate)
- [`Aliases`](methods.md#xml-aliases)
- [`ClientScript`](methods.md#xml-clientscript)
- `<Comment>` [`Comment` (комментарий к методу)](methods.md#xml-comment-комментарий-к-методу)
- [`Controls`](methods.md#xml-controls)
- [`MethodFrame`](methods.md#xml-methodframe)
- [`MethodParameters`](methods.md#xml-methodparameters)
- `<Result>` [`Result` (ответ на MethodPLPCallItemValueGet)](methods.md#xml-result-ответ-на-methodplpcallitemvalueget)
- [`PrintMethodTemplate`](methods.md#xml-printmethodtemplate)
- [`QualificatorReferenceInfo`](methods.md#xml-qualificatorreferenceinfo)
- [`QualificatorInfo`](methods.md#xml-qualificatorinfo)
- [`MethodShortInfo`](methods.md#xml-methodshortinfo)
- [`MethodVariables`](methods.md#xml-methodvariables)
- [`NCLOB`](connection.md#xml-nclob)
- [`NotFound`](#xml-notfound)
- [`NovoAllowedCheckResult`](connection.md#xml-novoallowedcheckresult)
- [`BackwardReferences`](objects.md#xml-backwardreferences)
- [`ObjectClassAndArchiveKey`](objects.md#xml-objectclassandarchivekey)
- [`ObjectClass`](objects.md#xml-objectclass)
- `<Result>` [`Result` (ответ на ObjectDefaultRequisiteValueGet)](objects.md#xml-result-ответ-на-objectdefaultrequisitevalueget)
- `<Object>` [`Object` (ответ на ObjectEditValidate)](objects.md#xml-object-ответ-на-objecteditvalidate)
- `<ObjectLockInformationGet>` [`ObjectLockInformationGet` (ответ)](objects.md#xml-objectlockinformationget-ответ)
- `<Result>` [`Result` (ответ на ObjectRequisiteValueGet)](objects.md#xml-result-ответ-на-objectrequisitevalueget)
- [`StatesHistory`](objects.md#xml-stateshistory)
- [`ValuesHistory`](objects.md#xml-valueshistory)
- `<OLEObject>` [`OLEObject` (ответ на OLELoad)](connection.md#xml-oleobject-ответ-на-oleload)
- `<OLEObject>` [`OLEObject` (ответ на OLESave)](connection.md#xml-oleobject-ответ-на-olesave)
- [`PipeText`](connection.md#xml-pipetext)
- [`PrintMacrosInfo`](connection.md#xml-printmacrosinfo)
- [`PrintMacros`](connection.md#xml-printmacros)
- [`PrintersDrivers`](connection.md#xml-printersdrivers)
- [`ProtocolInfo`](connection.md#xml-protocolinfo)
- [`RemoteProcedure`](remote-calls.md#xml-remoteprocedure)
- [`RemoteService`](remote-calls.md#xml-remoteservice)
- [`Reports`](reports.md#xml-reports)
- [`ReportsStream`](reports.md#xml-reportsstream)
- `<Result>` [`Result` (ответ на ReportHasOutput)](reports.md#xml-result-ответ-на-reporthasoutput)
- [`ReportsList`](reports.md#xml-reportslist)
- [`ParametersRelations`](reports.md#xml-parametersrelations)
- [`ReportShortInfo`](reports.md#xml-reportshortinfo)
- [`SavePoint`](methods.md#xml-savepoint)
- [`ServerDate`](connection.md#xml-serverdate)
- [`ServerDirectoriesList`](files-and-directories.md#xml-serverdirectorieslist)
- [`ServerErrorMessage`](connection.md#xml-servererrormessage)
- [`FileAttributes`](files-and-directories.md#xml-fileattributes)
- [`ServerFileContent`](files-and-directories.md#xml-serverfilecontent)
- [`ServerFileExistsResult`](files-and-directories.md#xml-serverfileexistsresult)
- [`FilesStruct`](files-and-directories.md#xml-filesstruct)
- [`ServerFilesList`](files-and-directories.md#xml-serverfileslist)
- [`StreamData`](#xml-streamdata)
- [`SubMethodFrame`](methods.md#xml-submethodframe)
- [`Application`](system.md#xml-application)
- [`SystemContextInfo`](system.md#xml-systemcontextinfo)
- [`Attribute`](system.md#xml-attribute)
- [`CoreInfo`](system.md#xml-coreinfo)
- [`HelpSystemInfo`](system.md#xml-helpsysteminfo)
- [`SystemInfo`](system.md#xml-systeminfo)
- [`SystemLegalNotice`](system.md#xml-systemlegalnotice)
- [`Limit`](system.md#xml-limit)
- [`SystemMenu`](system.md#xml-systemmenu)
- [`ID`](system.md#xml-id)
- [`OptionInfo`](system.md#xml-optioninfo)
- [`ServerInfo`](system.md#xml-serverinfo)
- [`Setting`](system.md#xml-setting)
- [`Settings`](system.md#xml-settings)
- `<User>` [`User` (ответ на SystemUserPrivilegedGet)](system.md#xml-user-ответ-на-systemuserprivilegedget)
- [`Types`](classes-and-types.md#xml-types)
- [`TypeValidatorScript`](classes-and-types.md#xml-typevalidatorscript)
- `<User>` [`User` (ответ на UserInfoGet)](users.md#xml-user-ответ-на-userinfoget)
- [`UserLastSuccessfulLoginInfo`](users.md#xml-userlastsuccessfullogininfo)
- [`UserLoginInfos`](users.md#xml-userlogininfos)
- `<UserMenuItem>` [`UserMenuItem` (ответ на UserMenuItemAdd)](users.md#xml-usermenuitem-ответ-на-usermenuitemadd)
- [`UserMenu`](users.md#xml-usermenu)
- `<Columns>` [`Columns` (колонки пункта меню)](users.md#xml-columns-колонки-пункта-меню)
- `<Filter>` [`Filter` (фильтр пункта меню)](users.md#xml-filter-фильтр-пункта-меню)
- [`TextFilter`](users.md#xml-textfilter)
- [`UserProfileProperty`](users.md#xml-userprofileproperty)
- [`View`](views.md#xml-view)
- `<Methods>` [`Methods` (методы представления)](views.md#xml-methods-методы-представления)
- [`ViewClasses`](views.md#xml-viewclasses)
- `<Columns>` [`Columns` (колонки представления)](views.md#xml-columns-колонки-представления)
- `<Comment>` [`Comment` (комментарий к представлению)](views.md#xml-comment-комментарий-к-представлению)
- [`CountCancelable`](views.md#xml-countcancelable)
- [`Count`](views.md#xml-count)
- [`ViewData`](views.md#xml-viewdata)
- [`Rows`](views.md#xml-rows)
- [`Row`](views.md#xml-row)
- [`StatisticsOnColumnCancelable`](views.md#xml-statisticsoncolumncancelable)
- [`StatisticsOnColumn`](views.md#xml-statisticsoncolumn)
- [`PrintPatternColumns`](views.md#xml-printpatterncolumns)
- [`PrintPatterns`](views.md#xml-printpatterns)
- [`ViewShortInfo`](views.md#xml-viewshortinfo)

<a name="xml-streamdata"></a>

## `StreamData`

```xml
<StreamData URL="text"/>
```

URL отдельного запроса для передачи данных.

Rust: [`responses::StreamData`](../../src/responses.rs). URL-адрес ресурса WebView-модуля.

```rust
pub struct StreamData {
  #[serde(rename = "@URL")]
  pub url: String,
}
```

| XML    | Тип XML  | Тип Rust | Кратность | Назначение / формат                                                                              |
| ------ | -------- | -------- | :-------: | ------------------------------------------------------------------------------------------------ |
| `@URL` | `string` | `String` | `1`       | Адрес отдельного запроса для передачи данных. Если значение не задано, передаётся пустая строка. |

<a name="xml-done"></a>

## `Done`

```xml
<Done/>
```

Rust: [`responses::Done`](../../src/responses.rs). Пустой ответ, подтверждающий успешное выполнение действия (например, отключение сессии).

```rust
pub struct Done {}
```
