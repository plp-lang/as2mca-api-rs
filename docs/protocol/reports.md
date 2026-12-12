# Отчёты

[Содержание протокола](../protocol.md)

## Поддержка в Rust

| Запрос XML | Запрос Rust | Успешный ответ XML | Ответ Rust | Статус |
| --- | --- | --- | --- | :---: |
| [`ReportGet`](#xml-reportget) | ❌ | [`Reports`](#xml-reports) | ❌ | ❌ |
| [`ReportGetStream`](#xml-reportgetstream) | ❌ | [`ReportsStream`](#xml-reportsstream) | ❌ | ❌ |
| [`ReportDelete`](#xml-reportdelete) | ❌ | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ❌ |
| [`ReportHasOutput`](#xml-reporthasoutput) | ❌ | [`Result` (ответ на ReportHasOutput)](#xml-result-ответ-на-reporthasoutput) | ❌ | ❌ |
| [`ReportsListGet`](#xml-reportslistget) | ❌ | [`ReportsList`](#xml-reportslist) | ❌ | ❌ |
| [`ReportParametersRelationsGet`](#xml-reportparametersrelationsget) | ❌ | [`ParametersRelations`](#xml-parametersrelations) | ❌ | ❌ |
| [`ReportQueue`](#xml-reportqueue) | ❌ | [`ReportShortInfo`](#xml-reportshortinfo) | ❌ | ❌ |

## Команды

### `ReportGet`

Возвращает содержимое отчёта.

**Запрос**

```xml
<Request>
  <ReportGet SessionID="session-id" OutType="text" Job="1" Pos="1"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@OutType`   | `string` | —        | `0..1`    |                       |
| `@Job`       | `long`   | —        | `0..1`    |                       |
| `@Pos`       | `int`    | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <Reports>
    <ReportBody Data="text" ClientPath="text"/>
  </Reports>
</Response>
```

| XML          | Тип XML                         | Тип Rust | Кратность | Назначение / формат |
| ------------ | ------------------------------- | -------- | :-------: | ------------------- |
| `ReportBody` | [`ReportBody`](#xml-reportbody) | —        | `0..*`    |                     |

Поля вложенных элементов: [`Reports`](#xml-reports).

Структура [запроса](#xml-reportget) и [ответа](#xml-reports).

### `ReportGetStream`

Возвращает ссылку для скачивания отчёта.

**Запрос**

```xml
<Request>
  <ReportGetStream
    SessionID="session-id" OutType="text" Job="1" Pos="1" ContentType="text"
    Filename="text"/>
</Request>
```

| XML            | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| -------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`   | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@OutType`     | `string` | —        | `0..1`    |                       |
| `@Job`         | `long`   | —        | `0..1`    |                       |
| `@Pos`         | `int`    | —        | `0..1`    |                       |
| `@ContentType` | `string` | —        | `0..1`    |                       |
| `@Filename`    | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <ReportsStream>
    <ReportBodyStream Body="text" ClientPath="text"/>
  </ReportsStream>
</Response>
```

| XML                | Тип XML                                     | Тип Rust | Кратность | Назначение / формат |
| ------------------ | ------------------------------------------- | -------- | :-------: | ------------------- |
| `ReportBodyStream` | [`ReportBodyStream`](#xml-reportbodystream) | —        | `0..*`    |                     |

Поля вложенных элементов: [`ReportsStream`](#xml-reportsstream).

Структура [запроса](#xml-reportgetstream) и [ответа](#xml-reportsstream).

### `ReportDelete`

Удаляет отчёт.

**Запрос**

```xml
<Request>
  <ReportDelete SessionID="session-id" Job="1" Pos="1"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@Job`       | `int`    | —        | `1`       |                       |
| `@Pos`       | `int`    | —        | `1`       |                       |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Структура [запроса](#xml-reportdelete) и [ответа](xml-structures.md#xml-done).

### `ReportHasOutput`

Проверяет, есть ли результат формирования отчёта.

**Запрос**

```xml
<Request>
  <ReportHasOutput SessionID="session-id" Job="1" Pos="1"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@Job`       | `long`   | —        | `1`       |                       |
| `@Pos`       | `int`    | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <Result HasOutput="true"/>
</Response>
```

| XML          | Тип XML                               | Тип Rust | Кратность | Назначение / формат |
| ------------ | ------------------------------------- | -------- | :-------: | ------------------- |
| `@HasOutput` | `boolean` (формат зависит от сервера) | —        | `1`       |                     |

Структура [запроса](#xml-reporthasoutput) и [ответа](#xml-result-ответ-на-reporthasoutput).

### `ReportsListGet`

Возвращает список отчётов.

**Запрос**

```xml
<Request>
  <ReportsListGet SessionID="session-id" Job="1" Pos="1"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@Job`       | `long`   | —        | `0..1`    |                       |
| `@Pos`       | `int`    | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <ReportsList>
    <ReportInfo
      Job="1" Pos="1" OutName="text" ReportDrv="text" DatePost="01/01/2026 00:00:00"
      DateSchedule="01/01/2026 00:00:00" DateRun="01/01/2026 00:00:00"
      DateExecuted="01/01/2026 00:00:00" StateCode="1" StateMessage="text"
      Properties="text" Engine="text"/>
  </ReportsList>
</Response>
```

| XML          | Тип XML                         | Тип Rust | Кратность | Назначение / формат |
| ------------ | ------------------------------- | -------- | :-------: | ------------------- |
| `ReportInfo` | [`ReportInfo`](#xml-reportinfo) | —        | `0..*`    |                     |

Поля вложенных элементов: [`ReportsList`](#xml-reportslist).

Структура [запроса](#xml-reportslistget) и [ответа](#xml-reportslist).

### `ReportParametersRelationsGet`

Возвращает связи между параметрами отчёта.

**Запрос**

```xml
<Request>
  <ReportParametersRelationsGet SessionID="session-id" MethodID="method-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@MethodID`  | `string` | —        | `0..1`    | Идентификатор метода. |

**Успешный ответ**

```xml
<Response>
  <ParametersRelations>
    <ParametersRelation MethodParameter="text" ReportParameter="text"/>
  </ParametersRelations>
</Response>
```

| XML                  | Тип XML                                         | Тип Rust | Кратность | Назначение / формат |
| -------------------- | ----------------------------------------------- | -------- | :-------: | ------------------- |
| `ParametersRelation` | [`ParametersRelation`](#xml-parametersrelation) | —        | `0..*`    |                     |

Поля вложенных элементов: [`ParametersRelations`](#xml-parametersrelations).

Структура [запроса](#xml-reportparametersrelationsget) и [ответа](#xml-parametersrelations).

### `ReportQueue`

Ставит отчёт в очередь.

**Запрос**

```xml
<Request>
  <ReportQueue
    SessionID="session-id" Job="1" Pos="1" ClassID="class-id" MethodID="method-id"
    Parameters="text" ReportName="text" OutName="text" Properties="text"
    ReportDrv="text" TraceOptions="text" DateShedule="01/01/2026 00:00:00"
    Priority="1"/>
</Request>
```

| XML             | Тип XML                          | Тип Rust | Кратность | Назначение / формат   |
| --------------- | -------------------------------- | -------- | :-------: | --------------------- |
| `@SessionID`    | `string`                         | —        | `0..1`    | Идентификатор сессии. |
| `@Job`          | `int`                            | —        | `1`       |                       |
| `@Pos`          | `int`                            | —        | `1`       |                       |
| `@ClassID`      | `string`                         | —        | `0..1`    | Идентификатор класса. |
| `@MethodID`     | `string`                         | —        | `0..1`    | Идентификатор метода. |
| `@Parameters`   | `string`                         | —        | `0..1`    |                       |
| `@ReportName`   | `string`                         | —        | `0..1`    |                       |
| `@OutName`      | `string`                         | —        | `0..1`    |                       |
| `@Properties`   | `string`                         | —        | `0..1`    |                       |
| `@ReportDrv`    | `string`                         | —        | `0..1`    |                       |
| `@TraceOptions` | `string`                         | —        | `0..1`    |                       |
| `@DateShedule`  | `string` (`dd/MM/yyyy HH:mm:ss`) | —        | `0..1`    |                       |
| `@Priority`     | `int`                            | —        | `1`       |                       |

**Успешный ответ**

```xml
<Response>
  <ReportShortInfo Job="1" Pos="1"/>
</Response>
```

| XML    | Тип XML | Тип Rust | Кратность | Назначение / формат |
| ------ | ------- | -------- | :-------: | ------------------- |
| `@Job` | `int`   | —        | `1`       |                     |
| `@Pos` | `int`   | —        | `1`       |                     |

Структура [запроса](#xml-reportqueue) и [ответа](#xml-reportshortinfo).

## XML-структуры

<a name="xml-reportbody"></a>

### `ReportBody`

```xml
<ReportBody Data="text" ClientPath="text"/>
```

Отдельного типа в библиотеке нет.

| XML           | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Data`       | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@ClientPath` | `string` | —        | `0..1`    |                                                    |

<a name="xml-reportget"></a>

### `ReportGet`

```xml
<ReportGet SessionID="session-id" OutType="text" Job="1" Pos="1"/>
```

Возвращает содержимое отчёта.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@OutType`   | `string` | —        | `0..1`    |                       |
| `@Job`       | `long`   | —        | `0..1`    |                       |
| `@Pos`       | `int`    | —        | `0..1`    |                       |

<a name="xml-reports"></a>

### `Reports`

```xml
<Reports>
  <ReportBody><!-- структура: ReportBody --></ReportBody>
</Reports>
```

Отдельного типа в библиотеке нет.

| XML          | Тип XML                         | Тип Rust | Кратность | Назначение / формат |
| ------------ | ------------------------------- | -------- | :-------: | ------------------- |
| `ReportBody` | [`ReportBody`](#xml-reportbody) | —        | `0..*`    |                     |

<a name="xml-reportbodystream"></a>

### `ReportBodyStream`

```xml
<ReportBodyStream Body="text" ClientPath="text"/>
```

Отдельного типа в библиотеке нет.

| XML           | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Body`       | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@ClientPath` | `string` | —        | `0..1`    |                                                    |

<a name="xml-reportgetstream"></a>

### `ReportGetStream`

```xml
<ReportGetStream
  SessionID="session-id" OutType="text" Job="1" Pos="1" ContentType="text"
  Filename="text"/>
```

Возвращает ссылку для скачивания отчёта.

Отдельного типа в библиотеке нет.

| XML            | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| -------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`   | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@OutType`     | `string` | —        | `0..1`    |                       |
| `@Job`         | `long`   | —        | `0..1`    |                       |
| `@Pos`         | `int`    | —        | `0..1`    |                       |
| `@ContentType` | `string` | —        | `0..1`    |                       |
| `@Filename`    | `string` | —        | `0..1`    |                       |

<a name="xml-reportsstream"></a>

### `ReportsStream`

```xml
<ReportsStream>
  <ReportBodyStream><!-- структура: ReportBodyStream --></ReportBodyStream>
</ReportsStream>
```

Отдельного типа в библиотеке нет.

| XML                | Тип XML                                     | Тип Rust | Кратность | Назначение / формат |
| ------------------ | ------------------------------------------- | -------- | :-------: | ------------------- |
| `ReportBodyStream` | [`ReportBodyStream`](#xml-reportbodystream) | —        | `0..*`    |                     |

<a name="xml-reportdelete"></a>

### `ReportDelete`

```xml
<ReportDelete SessionID="session-id" Job="1" Pos="1"/>
```

Удаляет отчёт.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@Job`       | `int`    | —        | `1`       |                       |
| `@Pos`       | `int`    | —        | `1`       |                       |

<a name="xml-reporthasoutput"></a>

### `ReportHasOutput`

```xml
<ReportHasOutput SessionID="session-id" Job="1" Pos="1"/>
```

Проверяет, есть ли результат формирования отчёта.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@Job`       | `long`   | —        | `1`       |                       |
| `@Pos`       | `int`    | —        | `0..1`    |                       |

<a name="xml-result-ответ-на-reporthasoutput"></a>

### `Result` (ответ на ReportHasOutput)

```xml
<Result HasOutput="true"/>
```

Отдельного типа в библиотеке нет.

| XML          | Тип XML                               | Тип Rust | Кратность | Назначение / формат |
| ------------ | ------------------------------------- | -------- | :-------: | ------------------- |
| `@HasOutput` | `boolean` (формат зависит от сервера) | —        | `1`       |                     |

<a name="xml-reportinfo"></a>

### `ReportInfo`

```xml
<ReportInfo
  Job="1" Pos="1" OutName="text" ReportDrv="text" DatePost="01/01/2026 00:00:00"
  DateSchedule="01/01/2026 00:00:00" DateRun="01/01/2026 00:00:00"
  DateExecuted="01/01/2026 00:00:00" StateCode="1" StateMessage="text"
  Properties="text" Engine="text"/>
```

Отдельного типа в библиотеке нет.

| XML             | Тип XML                          | Тип Rust | Кратность | Назначение / формат                                |
| --------------- | -------------------------------- | -------- | :-------: | -------------------------------------------------- |
| `@Job`          | `long`                           | —        | `1`       |                                                    |
| `@Pos`          | `int`                            | —        | `1`       |                                                    |
| `@OutName`      | `string`                         | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@ReportDrv`    | `string`                         | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@DatePost`     | `string` (`dd/MM/yyyy HH:mm:ss`) | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@DateSchedule` | `string` (`dd/MM/yyyy HH:mm:ss`) | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@DateRun`      | `string` (`dd/MM/yyyy HH:mm:ss`) | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@DateExecuted` | `string` (`dd/MM/yyyy HH:mm:ss`) | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@StateCode`    | `string` (целое число)           | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@StateMessage` | `string`                         | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@Properties`   | `string`                         | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@Engine`       | `string`                         | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-reportslistget"></a>

### `ReportsListGet`

```xml
<ReportsListGet SessionID="session-id" Job="1" Pos="1"/>
```

Возвращает список отчётов.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@Job`       | `long`   | —        | `0..1`    |                       |
| `@Pos`       | `int`    | —        | `0..1`    |                       |

<a name="xml-reportslist"></a>

### `ReportsList`

```xml
<ReportsList>
  <ReportInfo><!-- структура: ReportInfo --></ReportInfo>
</ReportsList>
```

Отдельного типа в библиотеке нет.

| XML          | Тип XML                         | Тип Rust | Кратность | Назначение / формат |
| ------------ | ------------------------------- | -------- | :-------: | ------------------- |
| `ReportInfo` | [`ReportInfo`](#xml-reportinfo) | —        | `0..*`    |                     |

<a name="xml-reportparametersrelationsget"></a>

### `ReportParametersRelationsGet`

```xml
<ReportParametersRelationsGet SessionID="session-id" MethodID="method-id"/>
```

Возвращает связи между параметрами отчёта.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@MethodID`  | `string` | —        | `0..1`    | Идентификатор метода. |

<a name="xml-parametersrelations"></a>

### `ParametersRelations`

```xml
<ParametersRelations>
  <ParametersRelation><!-- структура: ParametersRelation --></ParametersRelation>
</ParametersRelations>
```

Отдельного типа в библиотеке нет.

| XML                  | Тип XML                                         | Тип Rust | Кратность | Назначение / формат |
| -------------------- | ----------------------------------------------- | -------- | :-------: | ------------------- |
| `ParametersRelation` | [`ParametersRelation`](#xml-parametersrelation) | —        | `0..*`    |                     |

<a name="xml-parametersrelation"></a>

### `ParametersRelation`

```xml
<ParametersRelation MethodParameter="text" ReportParameter="text"/>
```

Отдельного типа в библиотеке нет.

| XML                | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------------------ | -------- | -------- | :-------: | -------------------------------------------------- |
| `@MethodParameter` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@ReportParameter` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-reportqueue"></a>

### `ReportQueue`

```xml
<ReportQueue
  SessionID="session-id" Job="1" Pos="1" ClassID="class-id" MethodID="method-id"
  Parameters="text" ReportName="text" OutName="text" Properties="text"
  ReportDrv="text" TraceOptions="text" DateShedule="01/01/2026 00:00:00" Priority="1"/>
```

Ставит отчёт в очередь.

Отдельного типа в библиотеке нет.

| XML             | Тип XML                          | Тип Rust | Кратность | Назначение / формат   |
| --------------- | -------------------------------- | -------- | :-------: | --------------------- |
| `@SessionID`    | `string`                         | —        | `0..1`    | Идентификатор сессии. |
| `@Job`          | `int`                            | —        | `1`       |                       |
| `@Pos`          | `int`                            | —        | `1`       |                       |
| `@ClassID`      | `string`                         | —        | `0..1`    | Идентификатор класса. |
| `@MethodID`     | `string`                         | —        | `0..1`    | Идентификатор метода. |
| `@Parameters`   | `string`                         | —        | `0..1`    |                       |
| `@ReportName`   | `string`                         | —        | `0..1`    |                       |
| `@OutName`      | `string`                         | —        | `0..1`    |                       |
| `@Properties`   | `string`                         | —        | `0..1`    |                       |
| `@ReportDrv`    | `string`                         | —        | `0..1`    |                       |
| `@TraceOptions` | `string`                         | —        | `0..1`    |                       |
| `@DateShedule`  | `string` (`dd/MM/yyyy HH:mm:ss`) | —        | `0..1`    |                       |
| `@Priority`     | `int`                            | —        | `1`       |                       |

<a name="xml-reportshortinfo"></a>

### `ReportShortInfo`

```xml
<ReportShortInfo Job="1" Pos="1"/>
```

Отдельного типа в библиотеке нет.

| XML    | Тип XML | Тип Rust | Кратность | Назначение / формат |
| ------ | ------- | -------- | :-------: | ------------------- |
| `@Job` | `int`   | —        | `1`       |                     |
| `@Pos` | `int`   | —        | `1`       |                     |
