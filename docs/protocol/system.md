# Системные операции

[Содержание протокола](../protocol.md)

## Поддержка в Rust

| Запрос XML | Запрос Rust | Успешный ответ XML | Ответ Rust | Статус |
| --- | --- | --- | --- | :---: |
| [`NetworkInformationSet`](#xml-networkinformationset) | ⚠️ `NetworkInformationSet` | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ⚠️ |
| [`SystemApplicationNameGet`](#xml-systemapplicationnameget) | ✅ `SystemApplicationNameGet` | [`Application`](#xml-application) | ⚠️ `Application` | ⚠️ |
| [`SystemContextGet`](#xml-systemcontextget) | ⚠️ `SystemContextGet` | [`Attribute`](#xml-attribute) | ✅ `Attribute` | ⚠️ |
| [`SystemContextInfoGet`](#xml-systemcontextinfoget) | ✅ `SystemContextInfoGet` | [`SystemContextInfo`](#xml-systemcontextinfo) | ⚠️ `SystemContextInfo` | ⚠️ |
| [`SystemCoreInfoGet`](#xml-systemcoreinfoget) | ✅ `SystemCoreInfoGet` | [`CoreInfo`](#xml-coreinfo) | ✅ `CoreInfo` | ✅ |
| [`SystemDateCheck`](#xml-systemdatecheck) | ❌ | [`CheckResult`](xml-structures.md#xml-checkresult) | ✅ `CheckResult` | ❌ |
| [`SystemHelpSystemInfoGet`](#xml-systemhelpsysteminfoget) | ✅ `SystemHelpSystemInfoGet` | [`HelpSystemInfo`](#xml-helpsysteminfo) | ✅ `HelpSystemInfo` | ✅ |
| [`SystemInfoGet`](#xml-systeminfoget) | ⚠️ `SystemInfoGet` | [`SystemInfo`](#xml-systeminfo) | ✅ `SystemInfo` | ⚠️ |
| [`SystemLegalNoticeGet`](#xml-systemlegalnoticeget) | ❌ | [`SystemLegalNotice`](#xml-systemlegalnotice) | ❌ | ❌ |
| [`SystemLimitGet`](#xml-systemlimitget) | ⚠️ `SystemLimitGet` | [`Limit`](#xml-limit) | ⚠️ `Limit` | ⚠️ |
| [`SystemLogWrite`](#xml-systemlogwrite) | ❌ | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ❌ |
| [`SystemMACAddressCheck`](#xml-systemmacaddresscheck) | ❌ | [`CheckResult`](xml-structures.md#xml-checkresult) | ✅ `CheckResult` | ❌ |
| [`SystemMenuGet`](#xml-systemmenuget) | ❌ | [`SystemMenu`](#xml-systemmenu) | ❌ | ❌ |
| [`SystemNetAddressSet`](#xml-systemnetaddressset) | ⚠️ `SystemNetAddressSet` | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ⚠️ |
| [`SystemNewIDGet`](#xml-systemnewidget) | ❌ | [`ID`](#xml-id) | ❌ | ❌ |
| [`SystemOptionEnabledCheck`](#xml-systemoptionenabledcheck) | ⚠️ `SystemOptionEnabledCheck` | [`OptionInfo`](#xml-optioninfo) | ✅ `OptionInfo` | ⚠️ |
| [`SystemOptionLimitCheck`](#xml-systemoptionlimitcheck) | ❌ | [`CheckResult`](xml-structures.md#xml-checkresult) | ✅ `CheckResult` | ❌ |
| [`SystemServerVersionGet`](#xml-systemserverversionget) | ✅ `SystemServerVersionGet` | [`ServerInfo`](#xml-serverinfo) | ⚠️ `ServerInfo` | ⚠️ |
| [`SystemSettingGet`](#xml-systemsettingget) | ⚠️ `SystemSettingGet` | [`Setting`](#xml-setting) | ⚠️ `Setting` | ⚠️ |
| [`SystemSettingsGet`](#xml-systemsettingsget) | ✅ `SystemSettingsGet` | [`Settings`](#xml-settings) | ⚠️ `Settings` | ⚠️ |
| [`SystemUserPrivilegedGet`](#xml-systemuserprivilegedget) | ✅ `SystemUserPrivilegedGet` | [`User` (ответ на SystemUserPrivilegedGet)](#xml-user-ответ-на-systemuserprivilegedget) | ⚠️ `UserPrivileged` | ⚠️ |

## Команды

### `NetworkInformationSet`

Передаёт сведения о сетевом окружении клиента.

**Запрос**

```xml
<Request>
  <NetworkInformationSet
    SessionID="session-id" ClientName="text" ClientIP="text" ClientUser="text"
    TerminalServerName="text" TerminalServerIP="text" TerminalServerUser="text"
    ModuleName="text"/>
</Request>
```

| XML                   | Тип XML  | Тип Rust  | Кратность | Назначение / формат                                              |
| --------------------- | -------- | --------- | :-------: | ---------------------------------------------------------------- |
| `@SessionID`          | `string` | `&'a str` | `0..1`    | Идентификатор сессии.                                            |
| `@ClientName`         | `string` | `&'a str` | `0..1`    | Сетевое имя устройства клиента.                                  |
| `@ClientIP`           | `string` | `&'a str` | `0..1`    | Локальный IP-адрес клиента.                                      |
| `@ClientUser`         | `string` | `&'a str` | `0..1`    | Имя пользователя ОС.                                             |
| `@TerminalServerName` | `string` | —         | `0..1`    |                                                                  |
| `@TerminalServerIP`   | `string` | —         | `0..1`    |                                                                  |
| `@TerminalServerUser` | `string` | —         | `0..1`    |                                                                  |
| `@ModuleName`         | `string` | `&'a str` | `0..1`    | Название клиентского приложения, например «ЦФТ - Навигатор 6.0». |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Подтверждение выполнения.

Структура [запроса](#xml-networkinformationset) и [ответа](xml-structures.md#xml-done).

### `SystemApplicationNameGet`

Возвращает имя приложения.

**Запрос**

```xml
<Request>
  <SystemApplicationNameGet SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <Application Name="text"/>
</Response>
```

| XML     | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| ------- | -------- | -------- | :-------: | ------------------- |
| `@Name` | `string` | `String` | `0..1`    | Имя приложения. |

Структура [запроса](#xml-systemapplicationnameget) и [ответа](#xml-application).

### `SystemContextGet`

Возвращает системный контекст.

**Запрос**

```xml
<Request>
  <SystemContextGet SessionID="session-id" Namespace="text" AttributeName="text"/>
</Request>
```

| XML              | Тип XML  | Тип Rust  | Кратность | Назначение / формат                     |
| ---------------- | -------- | --------- | :-------: | --------------------------------------- |
| `@SessionID`     | `string` | `&'a str` | `0..1`    | Идентификатор сессии.                   |
| `@Namespace`     | `string` | `&'a str` | `0..1`    | Пространство имён, например `SYS_NAME`. |
| `@AttributeName` | `string` | `&'a str` | `0..1`    | Имя атрибута, например `SYS_VERSION`.   |

**Успешный ответ**

```xml
<Response>
  <Attribute Value="text"/>
</Response>
```

| XML      | Тип XML  | Тип Rust         | Кратность | Назначение / формат |
| -------- | -------- | ---------------- | :-------: | ------------------- |
| `@Value` | `string` | `Option<String>` | `0..1`    |                     |

Структура [запроса](#xml-systemcontextget) и [ответа](#xml-attribute).

### `SystemContextInfoGet`

Возвращает сведения о системном контексте.

**Запрос**

```xml
<Request>
  <SystemContextInfoGet SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <SystemContextInfo SystemDate="text" SystemName="text" SystemInfo="text"/>
</Response>
```

| XML           | Тип XML  | Тип Rust | Кратность | Назначение / формат        |
| ------------- | -------- | -------- | :-------: | -------------------------- |
| `@SystemDate` | `string` | `String` | `0..1`    | Системная дата.            |
| `@SystemName` | `string` | `String` | `0..1`    | Системное имя.             |
| `@SystemInfo` | `string` | `String` | `0..1`    | Дополнительная информация. |

Структура [запроса](#xml-systemcontextinfoget) и [ответа](#xml-systemcontextinfo).

### `SystemCoreInfoGet`

Возвращает сведения о ядре.

**Запрос**

```xml
<Request>
  <SystemCoreInfoGet SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <CoreInfo
    Auditor="text" Owner="text" Version="text" Build="text" Revision="text"
    ASVersion="text" ASWARDate="01/01/2026 00:00:00"/>
</Response>
```

| XML          | Тип XML                          | Тип Rust | Кратность | Назначение / формат                                |
| ------------ | -------------------------------- | -------- | :-------: | -------------------------------------------------- |
| `@Auditor`   | `string`                         | `String` | `1`       | Если значение не задано, передаётся пустая строка. |
| `@Owner`     | `string`                         | `String` | `1`       | Если значение не задано, передаётся пустая строка. |
| `@Version`   | `string`                         | `String` | `1`       | Если значение не задано, передаётся пустая строка. |
| `@Build`     | `string`                         | `String` | `1`       | Если значение не задано, передаётся пустая строка. |
| `@Revision`  | `string`                         | `String` | `1`       | Если значение не задано, передаётся пустая строка. |
| `@ASVersion` | `string`                         | `String` | `1`       | Если значение не задано, передаётся пустая строка. |
| `@ASWARDate` | `string` (`dd/MM/yyyy HH:mm:ss`) | `String` | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-systemcoreinfoget) и [ответа](#xml-coreinfo).

### `SystemDateCheck`

Проверяет дату.

**Запрос**

```xml
<Request>
  <SystemDateCheck
    SessionID="session-id" DateFrom="01/01/2026 00:00:00" DateTo="01/01/2026 00:00:00"/>
</Request>
```

| XML          | Тип XML                          | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------------------------------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string`                         | —        | `0..1`    | Идентификатор сессии. |
| `@DateFrom`  | `string` (`dd/MM/yyyy HH:mm:ss`) | —        | `0..1`    |                       |
| `@DateTo`    | `string` (`dd/MM/yyyy HH:mm:ss`) | —        | `0..1`    |                       |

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

Структура [запроса](#xml-systemdatecheck) и [ответа](xml-structures.md#xml-checkresult).

### `SystemHelpSystemInfoGet`

Возвращает сведения о справочной системе.

**Запрос**

```xml
<Request>
  <SystemHelpSystemInfoGet SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <HelpSystemInfo ItemsCount="1"/>
</Response>
```

| XML           | Тип XML | Тип Rust | Кратность | Назначение / формат |
| ------------- | ------- | -------- | :-------: | ------------------- |
| `@ItemsCount` | `int`   | `u64`    | `1`       | Количество элементов в справочной системе. |

Структура [запроса](#xml-systemhelpsysteminfoget) и [ответа](#xml-helpsysteminfo).

### `SystemInfoGet`

Возвращает системные сведения.

**Запрос**

```xml
<Request>
  <SystemInfoGet SessionID="session-id" ParameterName="text"/>
</Request>
```

| XML              | Тип XML  | Тип Rust  | Кратность | Назначение / формат                 |
| ---------------- | -------- | --------- | :-------: | ----------------------------------- |
| `@SessionID`     | `string` | `&'a str` | `0..1`    | Идентификатор сессии.               |
| `@ParameterName` | `string` | `&'a str` | `0..1`    | Имя параметра, например `SYS_NAME`. |

**Успешный ответ**

```xml
<Response>
  <SystemInfo Value="text"/>
</Response>
```

| XML      | Тип XML  | Тип Rust         | Кратность | Назначение / формат |
| -------- | -------- | ---------------- | :-------: | ------------------- |
| `@Value` | `string` | `Option<String>` | `0..1`    | Значение системного параметра. |

Структура [запроса](#xml-systeminfoget) и [ответа](#xml-systeminfo).

### `SystemLegalNoticeGet`

Возвращает юридическое уведомление.

**Запрос**

```xml
<Request>
  <SystemLegalNoticeGet SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <SystemLegalNotice Value="text"/>
</Response>
```

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| -------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Value` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-systemlegalnoticeget) и [ответа](#xml-systemlegalnotice).

### `SystemLimitGet`

Возвращает системный лимит.

**Запрос**

```xml
<Request>
  <SystemLimitGet SessionID="session-id" LimitName="text"/>
</Request>
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат              |
| ------------ | -------- | --------- | :-------: | -------------------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии.            |
| `@LimitName` | `string` | `&'a str` | `0..1`    | Имя лимита, например `SYS_NAME`. |

**Успешный ответ**

```xml
<Response>
  <Limit Value="text"/>
</Response>
```

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| -------- | -------- | -------- | :-------: | ------------------- |
| `@Value` | `string` | `String` | `0..1`    | Значение системного лимита. |

Структура [запроса](#xml-systemlimitget) и [ответа](#xml-limit).

### `SystemLogWrite`

Добавляет запись в системный журнал.

**Запрос**

```xml
<Request>
  <SystemLogWrite SessionID="session-id" Topic="text" Text="text" Code="text"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@Topic`     | `string` | —        | `0..1`    |                       |
| `@Text`      | `string` | —        | `0..1`    |                       |
| `@Code`      | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Структура [запроса](#xml-systemlogwrite) и [ответа](xml-structures.md#xml-done).

### `SystemMACAddressCheck`

Проверяет MAC-адрес.

**Запрос**

```xml
<Request>
  <SystemMACAddressCheck SessionID="session-id" MACAddress="text" User="text"/>
</Request>
```

| XML           | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`  | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@MACAddress` | `string` | —        | `0..1`    |                       |
| `@User`       | `string` | —        | `0..1`    |                       |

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

Структура [запроса](#xml-systemmacaddresscheck) и [ответа](xml-structures.md#xml-checkresult).

### `SystemMenuGet`

Возвращает системное меню.

**Запрос**

```xml
<Request>
  <SystemMenuGet SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <SystemMenu>
    <SystemMenuItem
      ItemID="text" ItemName="text" ClassID="class-id" ViewID="view-id"
      MethodID="method-id" ParentID="text"/>
  </SystemMenu>
</Response>
```

| XML              | Тип XML                                 | Тип Rust | Кратность | Назначение / формат |
| ---------------- | --------------------------------------- | -------- | :-------: | ------------------- |
| `SystemMenuItem` | [`SystemMenuItem`](#xml-systemmenuitem) | —        | `0..*`    |                     |

Поля вложенных элементов: [`SystemMenu`](#xml-systemmenu).

Структура [запроса](#xml-systemmenuget) и [ответа](#xml-systemmenu).

### `SystemNetAddressSet`

Передаёт серверу сетевой адрес.

**Запрос**

```xml
<Request>
  <SystemNetAddressSet SessionID="session-id" MACAddress="text" IPAddress="text"/>
</Request>
```

| XML           | Тип XML  | Тип Rust  | Кратность | Назначение / формат                                 |
| ------------- | -------- | --------- | :-------: | --------------------------------------------------- |
| `@SessionID`  | `string` | `&'a str` | `0..1`    | Идентификатор сессии.                               |
| `@MACAddress` | `string` | `&'a str` | `0..1`    | MAC-адрес устройства, например `aa:bb:cc:dd:ee:ff`. |
| `@IPAddress`  | `string` | `&'a str` | `0..1`    | Локальный IP-адрес клиента.                         |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Структура [запроса](#xml-systemnetaddressset) и [ответа](xml-structures.md#xml-done).

### `SystemNewIDGet`

Возвращает новый идентификатор.

**Запрос**

```xml
<Request>
  <SystemNewIDGet SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <ID Value="1"/>
</Response>
```

| XML      | Тип XML | Тип Rust | Кратность | Назначение / формат |
| -------- | ------- | -------- | :-------: | ------------------- |
| `@Value` | `long`  | —        | `1`       |                     |

Структура [запроса](#xml-systemnewidget) и [ответа](#xml-id).

### `SystemOptionEnabledCheck`

Проверяет, включена ли системная опция.

**Запрос**

```xml
<Request>
  <SystemOptionEnabledCheck SessionID="session-id" OptionName="text"/>
</Request>
```

| XML           | Тип XML  | Тип Rust  | Кратность | Назначение / формат                       |
| ------------- | -------- | --------- | :-------: | ----------------------------------------- |
| `@SessionID`  | `string` | `&'a str` | `0..1`    | Идентификатор сессии.                     |
| `@OptionName` | `string` | `&'a str` | `0..1`    | Имя опции, например `NAV_SKIN_INTERFACE`. |

**Успешный ответ**

```xml
<Response>
  <OptionInfo Enabled="true"/>
</Response>
```

| XML        | Тип XML                               | Тип Rust | Кратность | Назначение / формат |
| ---------- | ------------------------------------- | -------- | :-------: | ------------------- |
| `@Enabled` | `boolean` (формат зависит от сервера) | `bool`   | `1`       | Признак включённой опции. |

Структура [запроса](#xml-systemoptionenabledcheck) и [ответа](#xml-optioninfo).

### `SystemOptionLimitCheck`

Проверяет лимит системной опции.

**Запрос**

```xml
<Request>
  <SystemOptionLimitCheck SessionID="session-id" OptionName="text"/>
</Request>
```

| XML           | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`  | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@OptionName` | `string` | —        | `0..1`    |                       |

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

Структура [запроса](#xml-systemoptionlimitcheck) и [ответа](xml-structures.md#xml-checkresult).

### `SystemServerVersionGet`

Возвращает версию сервера.

**Запрос**

```xml
<Request>
  <SystemServerVersionGet SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <ServerInfo Version="text"/>
</Response>
```

| XML        | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| ---------- | -------- | -------- | :-------: | ------------------- |
| `@Version` | `string` | `String` | `0..1`    | Версия базы данных (например, `12.2.0.1`). |

Структура [запроса](#xml-systemserverversionget) и [ответа](#xml-serverinfo).

### `SystemSettingGet`

Возвращает одну системную настройку.

**Запрос**

```xml
<Request>
  <SystemSettingGet SessionID="session-id" Name="text"/>
</Request>
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат                         |
| ------------ | -------- | --------- | :-------: | ------------------------------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии.                       |
| `@Name`      | `string` | `&'a str` | `0..1`    | Имя настройки, например `SHOW_SYSTEM_MENU`. |

**Успешный ответ**

```xml
<Response>
  <Setting Name="text" Value="text"/>
</Response>
```

| XML      | Тип XML  | Тип Rust         | Кратность | Назначение / формат |
| -------- | -------- | ---------------- | :-------: | ------------------- |
| `@Name`  | `string` | `String`         | `0..1`    | Имя настройки. |
| `@Value` | `string` | `Option<String>` | `0..1`    | Значение настройки. |

Структура [запроса](#xml-systemsettingget) и [ответа](#xml-setting).

### `SystemSettingsGet`

Возвращает системные настройки.

**Запрос**

```xml
<Request>
  <SystemSettingsGet SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <Settings>
    <Setting Name="text" Value="text"/>
  </Settings>
</Response>
```

| XML       | Тип XML                   | Тип Rust       | Кратность | Назначение / формат |
| --------- | ------------------------- | -------------- | :-------: | ------------------- |
| `Setting` | [`Setting`](#xml-setting) | `Vec<Setting>` | `0..*`    | Массив настроек (может быть пустым). |

Поля вложенных элементов: [`Settings`](#xml-settings).

Структура [запроса](#xml-systemsettingsget) и [ответа](#xml-settings).

### `SystemUserPrivilegedGet`

Проверяет привилегии пользователя.

**Запрос**

```xml
<Request>
  <SystemUserPrivilegedGet SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <User IsPrivileged="text"/>
</Response>
```

| XML             | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| --------------- | -------- | -------- | :-------: | ------------------- |
| `@IsPrivileged` | `string` | `bool`   | `0..1`    |                     |

Структура [запроса](#xml-systemuserprivilegedget) и [ответа](#xml-user-ответ-на-systemuserprivilegedget).

## XML-структуры

<a name="xml-networkinformationset"></a>

### `NetworkInformationSet`

```xml
<NetworkInformationSet
  SessionID="session-id" ClientName="text" ClientIP="text" ClientUser="text"
  TerminalServerName="text" TerminalServerIP="text" TerminalServerUser="text"
  ModuleName="text"/>
```

Rust: [`requests::NetworkInformationSet`](../../src/requests.rs). Передаёт сведения о сетевом окружении клиента.

```rust
pub struct NetworkInformationSet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  #[serde(rename = "@ClientName")]
  pub client_name: &'a str,
  #[serde(rename = "@ClientIP")]
  pub client_ip: &'a str,
  #[serde(rename = "@ClientUser")]
  pub client_user: &'a str,
  #[serde(rename = "@ModuleName")]
  pub module_name: &'a str,
}
```

| XML                   | Тип XML  | Тип Rust  | Кратность | Назначение / формат                                              |
| --------------------- | -------- | --------- | :-------: | ---------------------------------------------------------------- |
| `@SessionID`          | `string` | `&'a str` | `0..1`    | Идентификатор сессии.                                            |
| `@ClientName`         | `string` | `&'a str` | `0..1`    | Сетевое имя устройства клиента.                                  |
| `@ClientIP`           | `string` | `&'a str` | `0..1`    | Локальный IP-адрес клиента.                                      |
| `@ClientUser`         | `string` | `&'a str` | `0..1`    | Имя пользователя ОС.                                             |
| `@TerminalServerName` | `string` | —         | `0..1`    |                                                                  |
| `@TerminalServerIP`   | `string` | —         | `0..1`    |                                                                  |
| `@TerminalServerUser` | `string` | —         | `0..1`    |                                                                  |
| `@ModuleName`         | `string` | `&'a str` | `0..1`    | Название клиентского приложения, например «ЦФТ - Навигатор 6.0». |

<a name="xml-systemapplicationnameget"></a>

### `SystemApplicationNameGet`

```xml
<SystemApplicationNameGet SessionID="session-id"/>
```

Возвращает имя приложения.

Rust: [`requests::SystemApplicationNameGet`](../../src/requests.rs). Запрос имени текущего приложения.

```rust
pub struct SystemApplicationNameGet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |

<a name="xml-application"></a>

### `Application`

```xml
<Application Name="text"/>
```

Rust: [`responses::Application`](../../src/responses.rs). Имя приложения.

```rust
pub struct Application {
  #[serde(rename = "@Name")]
  pub name: String,
}
```

| XML     | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| ------- | -------- | -------- | :-------: | ------------------- |
| `@Name` | `string` | `String` | `0..1`    | Имя приложения. |

<a name="xml-systemcontextget"></a>

### `SystemContextGet`

```xml
<SystemContextGet SessionID="session-id" Namespace="text" AttributeName="text"/>
```

Возвращает системный контекст.

Rust: [`requests::SystemContextGet`](../../src/requests.rs). Запрос значения атрибута системного контекста.

```rust
pub struct SystemContextGet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  #[serde(rename = "@Namespace")]
  pub namespace: &'a str,
  #[serde(rename = "@AttributeName")]
  pub attribute_name: &'a str,
}
```

| XML              | Тип XML  | Тип Rust  | Кратность | Назначение / формат                     |
| ---------------- | -------- | --------- | :-------: | --------------------------------------- |
| `@SessionID`     | `string` | `&'a str` | `0..1`    | Идентификатор сессии.                   |
| `@Namespace`     | `string` | `&'a str` | `0..1`    | Пространство имён, например `SYS_NAME`. |
| `@AttributeName` | `string` | `&'a str` | `0..1`    | Имя атрибута, например `SYS_VERSION`.   |

<a name="xml-systemcontextinfoget"></a>

### `SystemContextInfoGet`

```xml
<SystemContextInfoGet SessionID="session-id"/>
```

Возвращает сведения о системном контексте.

Rust: [`requests::SystemContextInfoGet`](../../src/requests.rs). Запрос информации о системе.

```rust
pub struct SystemContextInfoGet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |

<a name="xml-systemcontextinfo"></a>

### `SystemContextInfo`

```xml
<SystemContextInfo SystemDate="text" SystemName="text" SystemInfo="text"/>
```

Rust: [`responses::SystemContextInfo`](../../src/responses.rs). Информация о системе.

```rust
pub struct SystemContextInfo {
  #[serde(rename = "@SystemDate")]
  pub system_date: String,
  #[serde(rename = "@SystemName")]
  pub system_name: String,
  #[serde(rename = "@SystemInfo")]
  pub system_info: String,
}
```

| XML           | Тип XML  | Тип Rust | Кратность | Назначение / формат        |
| ------------- | -------- | -------- | :-------: | -------------------------- |
| `@SystemDate` | `string` | `String` | `0..1`    | Системная дата.            |
| `@SystemName` | `string` | `String` | `0..1`    | Системное имя.             |
| `@SystemInfo` | `string` | `String` | `0..1`    | Дополнительная информация. |

<a name="xml-attribute"></a>

### `Attribute`

```xml
<Attribute Value="text"/>
```

Rust: [`responses::Attribute`](../../src/responses.rs). Значение атрибута системного контекста.

```rust
pub struct Attribute {
  #[serde(
    default,
    rename = "@Value",
    skip_serializing_if = "Option::is_none",
    deserialize_with = "empty_string_as_none::deserialize"
  )]
  pub value: Option<String>,
}
```

Пустая строка в `@Value` преобразуется в `None`.

| XML      | Тип XML  | Тип Rust         | Кратность | Назначение / формат |
| -------- | -------- | ---------------- | :-------: | ------------------- |
| `@Value` | `string` | `Option<String>` | `0..1`    | Значение атрибута системного контекста. |

<a name="xml-systemcoreinfoget"></a>

### `SystemCoreInfoGet`

```xml
<SystemCoreInfoGet SessionID="session-id"/>
```

Возвращает сведения о ядре.

Rust: [`requests::SystemCoreInfoGet`](../../src/requests.rs). Запрос информации о ядре системы.

```rust
pub struct SystemCoreInfoGet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |

<a name="xml-coreinfo"></a>

### `CoreInfo`

```xml
<CoreInfo
  Auditor="text" Owner="text" Version="text" Build="text" Revision="text"
  ASVersion="text" ASWARDate="01/01/2026 00:00:00"/>
```

Rust: [`responses::CoreInfo`](../../src/responses.rs). Информация о системе.

```rust
pub struct CoreInfo {
  #[serde(rename = "@Auditor")]
  pub auditor: String,
  #[serde(rename = "@Owner")]
  pub owner: String,
  #[serde(rename = "@Version")]
  pub version: String,
  #[serde(rename = "@Build")]
  pub build: String,
  #[serde(rename = "@Revision")]
  pub revision: String,
  #[serde(rename = "@ASVersion")]
  pub as_version: String,
  #[serde(rename = "@ASWARDate")]
  pub aswar_date: String,
}
```

| XML          | Тип XML                          | Тип Rust | Кратность | Назначение / формат                                |
| ------------ | -------------------------------- | -------- | :-------: | -------------------------------------------------- |
| `@Auditor`   | `string`                         | `String` | `1`       | Если значение не задано, передаётся пустая строка. |
| `@Owner`     | `string`                         | `String` | `1`       | Если значение не задано, передаётся пустая строка. |
| `@Version`   | `string`                         | `String` | `1`       | Если значение не задано, передаётся пустая строка. |
| `@Build`     | `string`                         | `String` | `1`       | Если значение не задано, передаётся пустая строка. |
| `@Revision`  | `string`                         | `String` | `1`       | Если значение не задано, передаётся пустая строка. |
| `@ASVersion` | `string`                         | `String` | `1`       | Если значение не задано, передаётся пустая строка. |
| `@ASWARDate` | `string` (`dd/MM/yyyy HH:mm:ss`) | `String` | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-systemdatecheck"></a>

### `SystemDateCheck`

```xml
<SystemDateCheck
  SessionID="session-id" DateFrom="01/01/2026 00:00:00" DateTo="01/01/2026 00:00:00"/>
```

Проверяет дату.

Отдельного типа в библиотеке нет.

| XML          | Тип XML                          | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------------------------------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string`                         | —        | `0..1`    | Идентификатор сессии. |
| `@DateFrom`  | `string` (`dd/MM/yyyy HH:mm:ss`) | —        | `0..1`    |                       |
| `@DateTo`    | `string` (`dd/MM/yyyy HH:mm:ss`) | —        | `0..1`    |                       |

<a name="xml-systemhelpsysteminfoget"></a>

### `SystemHelpSystemInfoGet`

```xml
<SystemHelpSystemInfoGet SessionID="session-id"/>
```

Возвращает сведения о справочной системе.

Rust: [`requests::SystemHelpSystemInfoGet`](../../src/requests.rs). Запрос количества элементов в справочной системе.

```rust
pub struct SystemHelpSystemInfoGet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |

<a name="xml-helpsysteminfo"></a>

### `HelpSystemInfo`

```xml
<HelpSystemInfo ItemsCount="1"/>
```

Rust: [`responses::HelpSystemInfo`](../../src/responses.rs). Количество элементов в справочной системе.

```rust
pub struct HelpSystemInfo {
  #[serde(rename = "@ItemsCount")]
  pub items_count: u64,
}
```

| XML           | Тип XML | Тип Rust | Кратность | Назначение / формат |
| ------------- | ------- | -------- | :-------: | ------------------- |
| `@ItemsCount` | `int`   | `u64`    | `1`       | Количество элементов в справочной системе. |

<a name="xml-systeminfoget"></a>

### `SystemInfoGet`

```xml
<SystemInfoGet SessionID="session-id" ParameterName="text"/>
```

Возвращает системные сведения.

Rust: [`requests::SystemInfoGet`](../../src/requests.rs). Запрос значения системного параметра.

```rust
pub struct SystemInfoGet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  #[serde(rename = "@ParameterName")]
  pub parameter_name: &'a str,
}
```

| XML              | Тип XML  | Тип Rust  | Кратность | Назначение / формат                 |
| ---------------- | -------- | --------- | :-------: | ----------------------------------- |
| `@SessionID`     | `string` | `&'a str` | `0..1`    | Идентификатор сессии.               |
| `@ParameterName` | `string` | `&'a str` | `0..1`    | Имя параметра, например `SYS_NAME`. |

<a name="xml-systeminfo"></a>

### `SystemInfo`

```xml
<SystemInfo Value="text"/>
```

Rust: [`responses::SystemInfo`](../../src/responses.rs). Значение системного параметра.

```rust
pub struct SystemInfo {
  #[serde(
    default,
    rename = "@Value",
    skip_serializing_if = "Option::is_none",
    deserialize_with = "empty_string_as_none::deserialize"
  )]
  pub value: Option<String>,
}
```

Пустая строка в `@Value` преобразуется в `None`.

| XML      | Тип XML  | Тип Rust         | Кратность | Назначение / формат |
| -------- | -------- | ---------------- | :-------: | ------------------- |
| `@Value` | `string` | `Option<String>` | `0..1`    | Значение системного параметра. |

<a name="xml-systemlegalnoticeget"></a>

### `SystemLegalNoticeGet`

```xml
<SystemLegalNoticeGet SessionID="session-id"/>
```

Возвращает юридическое уведомление.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

<a name="xml-systemlegalnotice"></a>

### `SystemLegalNotice`

```xml
<SystemLegalNotice Value="text"/>
```

Отдельного типа в библиотеке нет.

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| -------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Value` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-systemlimitget"></a>

### `SystemLimitGet`

```xml
<SystemLimitGet SessionID="session-id" LimitName="text"/>
```

Возвращает системный лимит.

Rust: [`requests::SystemLimitGet`](../../src/requests.rs). Запрос значения системного ограничения (лимита).

```rust
pub struct SystemLimitGet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  #[serde(rename = "@LimitName")]
  pub limit_name: &'a str,
}
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат              |
| ------------ | -------- | --------- | :-------: | -------------------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии.            |
| `@LimitName` | `string` | `&'a str` | `0..1`    | Имя лимита, например `SYS_NAME`. |

<a name="xml-limit"></a>

### `Limit`

```xml
<Limit Value="text"/>
```

Rust: [`responses::Limit`](../../src/responses.rs). Значение системного ограничения (лимита).

```rust
pub struct Limit {
  #[serde(rename = "@Value")]
  pub value: String,
}
```

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| -------- | -------- | -------- | :-------: | ------------------- |
| `@Value` | `string` | `String` | `0..1`    | Значение системного лимита. |

<a name="xml-systemlogwrite"></a>

### `SystemLogWrite`

```xml
<SystemLogWrite SessionID="session-id" Topic="text" Text="text" Code="text"/>
```

Добавляет запись в системный журнал.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@Topic`     | `string` | —        | `0..1`    |                       |
| `@Text`      | `string` | —        | `0..1`    |                       |
| `@Code`      | `string` | —        | `0..1`    |                       |

<a name="xml-systemmacaddresscheck"></a>

### `SystemMACAddressCheck`

```xml
<SystemMACAddressCheck SessionID="session-id" MACAddress="text" User="text"/>
```

Проверяет MAC-адрес.

Отдельного типа в библиотеке нет.

| XML           | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`  | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@MACAddress` | `string` | —        | `0..1`    |                       |
| `@User`       | `string` | —        | `0..1`    |                       |

<a name="xml-systemmenuget"></a>

### `SystemMenuGet`

```xml
<SystemMenuGet SessionID="session-id"/>
```

Возвращает системное меню.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

<a name="xml-systemmenuitem"></a>

### `SystemMenuItem`

```xml
<SystemMenuItem
  ItemID="text" ItemName="text" ClassID="class-id" ViewID="view-id"
  MethodID="method-id" ParentID="text"/>
```

Отдельного типа в библиотеке нет.

| XML         | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ----------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@ItemID`   | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@ItemName` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@ClassID`  | `string` | —        | `0..1`    | Идентификатор класса.                              |
| `@ViewID`   | `string` | —        | `0..1`    | Идентификатор представления.                       |
| `@MethodID` | `string` | —        | `0..1`    | Идентификатор метода.                              |
| `@ParentID` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-systemmenu"></a>

### `SystemMenu`

```xml
<SystemMenu>
  <SystemMenuItem><!-- структура: SystemMenuItem --></SystemMenuItem>
</SystemMenu>
```

Отдельного типа в библиотеке нет.

| XML              | Тип XML                                 | Тип Rust | Кратность | Назначение / формат |
| ---------------- | --------------------------------------- | -------- | :-------: | ------------------- |
| `SystemMenuItem` | [`SystemMenuItem`](#xml-systemmenuitem) | —        | `0..*`    |                     |

<a name="xml-systemnetaddressset"></a>

### `SystemNetAddressSet`

```xml
<SystemNetAddressSet SessionID="session-id" MACAddress="text" IPAddress="text"/>
```

Передаёт серверу сетевой адрес.

Rust: [`requests::SystemNetAddressSet`](../../src/requests.rs). Установка MAC и IP адресов клиента.

```rust
pub struct SystemNetAddressSet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  #[serde(rename = "@MACAddress")]
  pub mac_address: &'a str,
  #[serde(rename = "@IPAddress")]
  pub ip_address: &'a str,
}
```

| XML           | Тип XML  | Тип Rust  | Кратность | Назначение / формат                                 |
| ------------- | -------- | --------- | :-------: | --------------------------------------------------- |
| `@SessionID`  | `string` | `&'a str` | `0..1`    | Идентификатор сессии.                               |
| `@MACAddress` | `string` | `&'a str` | `0..1`    | MAC-адрес устройства, например `aa:bb:cc:dd:ee:ff`. |
| `@IPAddress`  | `string` | `&'a str` | `0..1`    | Локальный IP-адрес клиента.                         |

<a name="xml-systemnewidget"></a>

### `SystemNewIDGet`

```xml
<SystemNewIDGet SessionID="session-id"/>
```

Возвращает новый идентификатор.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

<a name="xml-id"></a>

### `ID`

```xml
<ID Value="1"/>
```

Отдельного типа в библиотеке нет.

| XML      | Тип XML | Тип Rust | Кратность | Назначение / формат |
| -------- | ------- | -------- | :-------: | ------------------- |
| `@Value` | `long`  | —        | `1`       |                     |

<a name="xml-systemoptionenabledcheck"></a>

### `SystemOptionEnabledCheck`

```xml
<SystemOptionEnabledCheck SessionID="session-id" OptionName="text"/>
```

Проверяет, включена ли системная опция.

Rust: [`requests::SystemOptionEnabledCheck`](../../src/requests.rs). Запрос проверки включения системной опции.

```rust
pub struct SystemOptionEnabledCheck<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  #[serde(rename = "@OptionName")]
  pub option_name: &'a str,
}
```

| XML           | Тип XML  | Тип Rust  | Кратность | Назначение / формат                       |
| ------------- | -------- | --------- | :-------: | ----------------------------------------- |
| `@SessionID`  | `string` | `&'a str` | `0..1`    | Идентификатор сессии.                     |
| `@OptionName` | `string` | `&'a str` | `0..1`    | Имя опции, например `NAV_SKIN_INTERFACE`. |

<a name="xml-optioninfo"></a>

### `OptionInfo`

```xml
<OptionInfo Enabled="true"/>
```

Rust: [`responses::OptionInfo`](../../src/responses.rs). Информация о включенности системной опции.

```rust
pub struct OptionInfo {
  #[serde(rename = "@Enabled", with = "string_as_bool")]
  pub enabled: bool,
}
```

| XML        | Тип XML                               | Тип Rust | Кратность | Назначение / формат |
| ---------- | ------------------------------------- | -------- | :-------: | ------------------- |
| `@Enabled` | `boolean` (формат зависит от сервера) | `bool`   | `1`       | Признак включённой опции. |

<a name="xml-systemoptionlimitcheck"></a>

### `SystemOptionLimitCheck`

```xml
<SystemOptionLimitCheck SessionID="session-id" OptionName="text"/>
```

Проверяет лимит системной опции.

Отдельного типа в библиотеке нет.

| XML           | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`  | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@OptionName` | `string` | —        | `0..1`    |                       |

<a name="xml-systemserverversionget"></a>

### `SystemServerVersionGet`

```xml
<SystemServerVersionGet SessionID="session-id"/>
```

Возвращает версию сервера.

Rust: [`requests::SystemServerVersionGet`](../../src/requests.rs). Запрос версии сервера приложений.

```rust
pub struct SystemServerVersionGet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |

<a name="xml-serverinfo"></a>

### `ServerInfo`

```xml
<ServerInfo Version="text"/>
```

Rust: [`responses::ServerInfo`](../../src/responses.rs). Информация о версии сервера.

```rust
pub struct ServerInfo {
  #[serde(rename = "@Version")]
  pub version: String,
}
```

| XML        | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| ---------- | -------- | -------- | :-------: | ------------------- |
| `@Version` | `string` | `String` | `0..1`    | Версия базы данных (например, `12.2.0.1`). |

<a name="xml-setting"></a>

### `Setting`

```xml
<Setting Name="text" Value="text"/>
```

Rust: [`responses::Setting`](../../src/responses.rs). Конкретная системная настройка (ключ-значение).

```rust
pub struct Setting {
  #[serde(rename = "@Name")]
  pub name: String,
  #[serde(default, rename = "@Value", skip_serializing_if = "Option::is_none")]
  pub value: Option<String>,
}
```

| XML      | Тип XML  | Тип Rust         | Кратность | Назначение / формат |
| -------- | -------- | ---------------- | :-------: | ------------------- |
| `@Name`  | `string` | `String`         | `0..1`    | Имя настройки. |
| `@Value` | `string` | `Option<String>` | `0..1`    | Значение настройки. |

<a name="xml-systemsettingget"></a>

### `SystemSettingGet`

```xml
<SystemSettingGet SessionID="session-id" Name="text"/>
```

Возвращает одну системную настройку.

Rust: [`requests::SystemSettingGet`](../../src/requests.rs). Запрос конкретной системной настройки по имени.

```rust
pub struct SystemSettingGet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  #[serde(rename = "@Name")]
  pub name: &'a str,
}
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат                         |
| ------------ | -------- | --------- | :-------: | ------------------------------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии.                       |
| `@Name`      | `string` | `&'a str` | `0..1`    | Имя настройки, например `SHOW_SYSTEM_MENU`. |

<a name="xml-systemsettingsget"></a>

### `SystemSettingsGet`

```xml
<SystemSettingsGet SessionID="session-id"/>
```

Возвращает системные настройки.

Rust: [`requests::SystemSettingsGet`](../../src/requests.rs). Запрос всех системных настроек.

```rust
pub struct SystemSettingsGet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |

<a name="xml-settings"></a>

### `Settings`

```xml
<Settings>
  <Setting><!-- структура: Setting --></Setting>
</Settings>
```

Rust: [`responses::Settings`](../../src/responses.rs). Список системных настроек.

```rust
pub struct Settings {
  #[serde(default, rename = "$value")]
  pub body: Vec<Setting>,
}
```

| XML       | Тип XML                   | Тип Rust       | Кратность | Назначение / формат |
| --------- | ------------------------- | -------------- | :-------: | ------------------- |
| `Setting` | [`Setting`](#xml-setting) | `Vec<Setting>` | `0..*`    | Массив настроек (может быть пустым). |

<a name="xml-systemuserprivilegedget"></a>

### `SystemUserPrivilegedGet`

```xml
<SystemUserPrivilegedGet SessionID="session-id"/>
```

Проверяет привилегии пользователя.

Rust: [`requests::SystemUserPrivilegedGet`](../../src/requests.rs). Запрос проверки привилегий пользователя.

```rust
pub struct SystemUserPrivilegedGet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |

<a name="xml-user-ответ-на-systemuserprivilegedget"></a>

### `User` (ответ на SystemUserPrivilegedGet)

```xml
<User IsPrivileged="text"/>
```

Признак привилегий пользователя.

Rust: [`responses::UserPrivileged`](../../src/responses.rs). Информация о привилегиях пользователя.

```rust
pub struct UserPrivileged {
  #[serde(rename = "@IsPrivileged", with = "string_as_bool")]
  pub is_privileged: bool,
}
```

| XML             | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| --------------- | -------- | -------- | :-------: | ------------------- |
| `@IsPrivileged` | `string` | `bool`   | `0..1`    |                     |
