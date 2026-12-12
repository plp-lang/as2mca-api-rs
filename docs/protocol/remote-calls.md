# Удалённые вызовы

[Содержание протокола](../protocol.md)

## Поддержка в Rust

| Запрос XML | Запрос Rust | Успешный ответ XML | Ответ Rust | Статус |
| --- | --- | --- | --- | :---: |
| [`RemoteProcedureCall`](#xml-remoteprocedurecall) | ❌ | [`RemoteProcedure`](#xml-remoteprocedure) | ❌ | ❌ |
| [`RemoteServiceCall`](#xml-remoteservicecall) | ❌ | [`RemoteService`](#xml-remoteservice) | ❌ | ❌ |

## Команды

### `RemoteProcedureCall`

Вызывает удалённую процедуру.

**Запрос**

```xml
<Request>
  <RemoteProcedureCall
    SessionID="session-id" ClassSN="text" MethodSN="text" ProcSN="text">
    <Params>
      <Param Type="text" Dir="text" Value="text"/>
    </Params>
  </RemoteProcedureCall>
</Request>
```

| XML            | Тип XML               | Тип Rust | Кратность | Назначение / формат                                                     |
| -------------- | --------------------- | -------- | :-------: | ----------------------------------------------------------------------- |
| `@SessionID`   | `string`              | —        | `0..1`    | Идентификатор сессии.                                                   |
| `@ClassSN`     | `string`              | —        | `1`       | Короткое имя класса. Если значение не задано, передаётся пустая строка. |
| `@MethodSN`    | `string`              | —        | `1`       | Короткое имя метода. Если значение не задано, передаётся пустая строка. |
| `@ProcSN`      | `string`              | —        | `1`       | Если значение не задано, передаётся пустая строка.                      |
| `Params`       | контейнер             | —        | `0..1`    |                                                                         |
| `Params/Param` | [`Param`](#xml-param) | —        | `0..*`    |                                                                         |

**Успешный ответ**

```xml
<Response>
  <RemoteProcedure>
    <Params>
      <Param Type="text" Dir="text" Value="text"/>
    </Params>
  </RemoteProcedure>
</Response>
```

| XML            | Тип XML               | Тип Rust | Кратность | Назначение / формат |
| -------------- | --------------------- | -------- | :-------: | ------------------- |
| `Params`       | контейнер             | —        | `0..1`    |                     |
| `Params/Param` | [`Param`](#xml-param) | —        | `0..*`    |                     |

Поля вложенных элементов: [`RemoteProcedure`](#xml-remoteprocedure).

Структура [запроса](#xml-remoteprocedurecall) и [ответа](#xml-remoteprocedure).

### `RemoteServiceCall`

Вызывает удалённый сервис.

**Запрос**

```xml
<Request>
  <RemoteServiceCall
    SessionID="session-id" ClassSN="text" MethodSN="text" ProcSN="text" Setting="true">
    <RequestParam>text</RequestParam>
    <ResponseParam>text</ResponseParam>
  </RemoteServiceCall>
</Request>
```

| XML             | Тип XML                               | Тип Rust | Кратность | Назначение / формат                                                     |
| --------------- | ------------------------------------- | -------- | :-------: | ----------------------------------------------------------------------- |
| `@SessionID`    | `string`                              | —        | `0..1`    | Идентификатор сессии.                                                   |
| `@ClassSN`      | `string`                              | —        | `1`       | Короткое имя класса. Если значение не задано, передаётся пустая строка. |
| `@MethodSN`     | `string`                              | —        | `1`       | Короткое имя метода. Если значение не задано, передаётся пустая строка. |
| `@ProcSN`       | `string`                              | —        | `1`       | Если значение не задано, передаётся пустая строка.                      |
| `@Setting`      | `boolean` (формат зависит от сервера) | —        | `0..1`    |                                                                         |
| `RequestParam`  | `string`                              | —        | `0..1`    |                                                                         |
| `ResponseParam` | `string`                              | —        | `0..1`    |                                                                         |

**Успешный ответ**

```xml
<Response>
  <RemoteService>
    <RequestParam>text</RequestParam>
    <ResponseParam>text</ResponseParam>
  </RemoteService>
</Response>
```

| XML             | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| --------------- | -------- | -------- | :-------: | ------------------- |
| `RequestParam`  | `string` | —        | `0..1`    |                     |
| `ResponseParam` | `string` | —        | `0..1`    |                     |

Структура [запроса](#xml-remoteservicecall) и [ответа](#xml-remoteservice).

## XML-структуры

<a name="xml-remoteprocedurecall"></a>

### `RemoteProcedureCall`

```xml
<RemoteProcedureCall
  SessionID="session-id" ClassSN="text" MethodSN="text" ProcSN="text">
  <Params>
    <Param><!-- структура: Param --></Param>
  </Params>
</RemoteProcedureCall>
```

Вызывает удалённую процедуру.

Отдельного типа в библиотеке нет.

| XML            | Тип XML               | Тип Rust | Кратность | Назначение / формат                                                     |
| -------------- | --------------------- | -------- | :-------: | ----------------------------------------------------------------------- |
| `@SessionID`   | `string`              | —        | `0..1`    | Идентификатор сессии.                                                   |
| `@ClassSN`     | `string`              | —        | `1`       | Короткое имя класса. Если значение не задано, передаётся пустая строка. |
| `@MethodSN`    | `string`              | —        | `1`       | Короткое имя метода. Если значение не задано, передаётся пустая строка. |
| `@ProcSN`      | `string`              | —        | `1`       | Если значение не задано, передаётся пустая строка.                      |
| `Params`       | контейнер             | —        | `0..1`    |                                                                         |
| `Params/Param` | [`Param`](#xml-param) | —        | `0..*`    |                                                                         |

<a name="xml-param"></a>

### `Param`

```xml
<Param Type="text" Dir="text" Value="text"/>
```

Отдельного типа в библиотеке нет.

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| -------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Type`  | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@Dir`   | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@Value` | `string` | —        | `0..1`    |                                                    |

<a name="xml-remoteprocedure"></a>

### `RemoteProcedure`

```xml
<RemoteProcedure>
  <Params>
    <Param><!-- структура: Param --></Param>
  </Params>
</RemoteProcedure>
```

Отдельного типа в библиотеке нет.

| XML            | Тип XML               | Тип Rust | Кратность | Назначение / формат |
| -------------- | --------------------- | -------- | :-------: | ------------------- |
| `Params`       | контейнер             | —        | `0..1`    |                     |
| `Params/Param` | [`Param`](#xml-param) | —        | `0..*`    |                     |

<a name="xml-remoteservicecall"></a>

### `RemoteServiceCall`

```xml
<RemoteServiceCall
  SessionID="session-id" ClassSN="text" MethodSN="text" ProcSN="text" Setting="true">
  <RequestParam>text</RequestParam>
  <ResponseParam>text</ResponseParam>
</RemoteServiceCall>
```

Вызывает удалённый сервис.

Отдельного типа в библиотеке нет.

| XML             | Тип XML                               | Тип Rust | Кратность | Назначение / формат                                                     |
| --------------- | ------------------------------------- | -------- | :-------: | ----------------------------------------------------------------------- |
| `@SessionID`    | `string`                              | —        | `0..1`    | Идентификатор сессии.                                                   |
| `@ClassSN`      | `string`                              | —        | `1`       | Короткое имя класса. Если значение не задано, передаётся пустая строка. |
| `@MethodSN`     | `string`                              | —        | `1`       | Короткое имя метода. Если значение не задано, передаётся пустая строка. |
| `@ProcSN`       | `string`                              | —        | `1`       | Если значение не задано, передаётся пустая строка.                      |
| `@Setting`      | `boolean` (формат зависит от сервера) | —        | `0..1`    |                                                                         |
| `RequestParam`  | `string`                              | —        | `0..1`    |                                                                         |
| `ResponseParam` | `string`                              | —        | `0..1`    |                                                                         |

<a name="xml-remoteservice"></a>

### `RemoteService`

```xml
<RemoteService>
  <RequestParam>text</RequestParam>
  <ResponseParam>text</ResponseParam>
</RemoteService>
```

Отдельного типа в библиотеке нет.

| XML             | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| --------------- | -------- | -------- | :-------: | ------------------- |
| `RequestParam`  | `string` | —        | `0..1`    |                     |
| `ResponseParam` | `string` | —        | `0..1`    |                     |
