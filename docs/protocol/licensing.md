# Лицензирование

[Содержание протокола](../protocol.md)

## Поддержка в Rust

| Запрос XML | Запрос Rust | Успешный ответ XML | Ответ Rust | Статус |
| --- | --- | --- | --- | :---: |
| [`LicensingInstallationIDGet`](#xml-licensinginstallationidget) | ❌ | [`InstallationID`](#xml-installationid) | ❌ | ❌ |
| [`LicensingIsGULCheck` (запрос)](#xml-licensingisgulcheck-запрос) | ❌ | [`LicensingIsGULCheck` (ответ)](#xml-licensingisgulcheck-ответ) | ❌ | ❌ |
| [`LicensingLicenseDataGet`](#xml-licensinglicensedataget) | ❌ | [`LicenseData`](#xml-licensedata) | ❌ | ❌ |
| [`LicensingLicenseDataIDsGet`](#xml-licensinglicensedataidsget) | ❌ | [`DataIDs`](#xml-dataids) | ❌ | ❌ |
| [`LicensingLicenseInfoSet`](#xml-licensinglicenseinfoset) | ❌ | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ❌ |
| [`LicensingSystemIDGet`](#xml-licensingsystemidget) | ❌ | [`SystemID`](#xml-systemid) | ❌ | ❌ |

## Команды

### `LicensingInstallationIDGet`

Возвращает идентификатор установки.

**Запрос**

```xml
<Request>
  <LicensingInstallationIDGet SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <InstallationID Value="text"/>
</Response>
```

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| -------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Value` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-licensinginstallationidget) и [ответа](#xml-installationid).

### `LicensingIsGULCheck`

**Запрос**

```xml
<Request>
  <LicensingIsGULCheck SessionID="session-id" SubjectDN="text" IssuerDN="text"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@SubjectDN` | `string` | —        | `0..1`    |                       |
| `@IssuerDN`  | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <LicensingIsGULCheck Value="text"/>
</Response>
```

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| -------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Value` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-licensingisgulcheck-запрос) и [ответа](#xml-licensingisgulcheck-ответ).

### `LicensingLicenseDataGet`

Возвращает данные лицензии.

**Запрос**

```xml
<Request>
  <LicensingLicenseDataGet SessionID="session-id" ID="text"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@ID`        | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <LicenseData Text="text"/>
</Response>
```

| XML     | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Text` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-licensinglicensedataget) и [ответа](#xml-licensedata).

### `LicensingLicenseDataIDsGet`

Возвращает идентификаторы записей с данными лицензии.

**Запрос**

```xml
<Request>
  <LicensingLicenseDataIDsGet SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <DataIDs>
    <DataID Value="text"/>
  </DataIDs>
</Response>
```

| XML      | Тип XML                 | Тип Rust | Кратность | Назначение / формат |
| -------- | ----------------------- | -------- | :-------: | ------------------- |
| `DataID` | [`DataID`](#xml-dataid) | —        | `0..*`    |                     |

Поля вложенных элементов: [`DataIDs`](#xml-dataids).

Структура [запроса](#xml-licensinglicensedataidsget) и [ответа](#xml-dataids).

### `LicensingLicenseInfoSet`

**Запрос**

```xml
<Request>
  <LicensingLicenseInfoSet
    SessionID="session-id" SubjectDN="text" IssuerDN="text" Level="text"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@SubjectDN` | `string` | —        | `0..1`    |                       |
| `@IssuerDN`  | `string` | —        | `0..1`    |                       |
| `@Level`     | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Подтверждение выполнения.

Структура [запроса](#xml-licensinglicenseinfoset) и [ответа](xml-structures.md#xml-done).

### `LicensingSystemIDGet`

Возвращает идентификатор системы лицензирования.

**Запрос**

```xml
<Request>
  <LicensingSystemIDGet SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <SystemID Value="text"/>
</Response>
```

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| -------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Value` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-licensingsystemidget) и [ответа](#xml-systemid).

## XML-структуры

<a name="xml-licensinginstallationidget"></a>

### `LicensingInstallationIDGet`

```xml
<LicensingInstallationIDGet SessionID="session-id"/>
```

Возвращает идентификатор установки.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

<a name="xml-installationid"></a>

### `InstallationID`

```xml
<InstallationID Value="text"/>
```

Отдельного типа в библиотеке нет.

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| -------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Value` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-licensingisgulcheck-запрос"></a>

### `LicensingIsGULCheck` (запрос)

```xml
<LicensingIsGULCheck SessionID="session-id" SubjectDN="text" IssuerDN="text"/>
```

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@SubjectDN` | `string` | —        | `0..1`    |                       |
| `@IssuerDN`  | `string` | —        | `0..1`    |                       |

<a name="xml-licensingisgulcheck-ответ"></a>

### `LicensingIsGULCheck` (ответ)

```xml
<LicensingIsGULCheck Value="text"/>
```

Отдельного типа в библиотеке нет.

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| -------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Value` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-licensinglicensedataget"></a>

### `LicensingLicenseDataGet`

```xml
<LicensingLicenseDataGet SessionID="session-id" ID="text"/>
```

Возвращает данные лицензии.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@ID`        | `string` | —        | `0..1`    |                       |

<a name="xml-dataid"></a>

### `DataID`

```xml
<DataID Value="text"/>
```

Отдельного типа в библиотеке нет.

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| -------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Value` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-licensinglicensedataidsget"></a>

### `LicensingLicenseDataIDsGet`

```xml
<LicensingLicenseDataIDsGet SessionID="session-id"/>
```

Возвращает идентификаторы записей с данными лицензии.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

<a name="xml-dataids"></a>

### `DataIDs`

```xml
<DataIDs>
  <DataID><!-- структура: DataID --></DataID>
</DataIDs>
```

Отдельного типа в библиотеке нет.

| XML      | Тип XML                 | Тип Rust | Кратность | Назначение / формат |
| -------- | ----------------------- | -------- | :-------: | ------------------- |
| `DataID` | [`DataID`](#xml-dataid) | —        | `0..*`    |                     |

<a name="xml-licensedata"></a>

### `LicenseData`

```xml
<LicenseData Text="text"/>
```

Отдельного типа в библиотеке нет.

| XML     | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Text` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-licensinglicenseinfoset"></a>

### `LicensingLicenseInfoSet`

```xml
<LicensingLicenseInfoSet
  SessionID="session-id" SubjectDN="text" IssuerDN="text" Level="text"/>
```

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@SubjectDN` | `string` | —        | `0..1`    |                       |
| `@IssuerDN`  | `string` | —        | `0..1`    |                       |
| `@Level`     | `string` | —        | `0..1`    |                       |

<a name="xml-licensingsystemidget"></a>

### `LicensingSystemIDGet`

```xml
<LicensingSystemIDGet SessionID="session-id"/>
```

Возвращает идентификатор системы лицензирования.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

<a name="xml-systemid"></a>

### `SystemID`

```xml
<SystemID Value="text"/>
```

Отдельного типа в библиотеке нет.

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| -------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Value` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
