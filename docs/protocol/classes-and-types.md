# Классы, типы и справочники

[Содержание протокола](../protocol.md)

## Поддержка в Rust

| Запрос XML | Запрос Rust | Успешный ответ XML | Ответ Rust | Статус |
| --- | --- | --- | --- | :---: |
| [`ClassAttributesGet`](#xml-classattributesget) | ❌ | [`ClassAttributes`](#xml-classattributes) | ❌ | ❌ |
| [`ClassChildrenGet`](#xml-classchildrenget) | ⚠️ `ClassChildrenGet` | [`ChildClasses`](#xml-childclasses) | ✅ `ChildClasses` | ⚠️ |
| [`ClassGet`](#xml-classget) | ⚠️ `ClassGet` | [`Class` (описание класса)](#xml-class-описание-класса) | ⚠️ `Class` | ⚠️ |
| [`ClassNeedCollectionIDCheck`](#xml-classneedcollectionidcheck) | ⚠️ `ClassNeedCollectionIDCheck` | [`CheckResult`](xml-structures.md#xml-checkresult) | ✅ `CheckResult` | ⚠️ |
| [`ClassStatesGet`](#xml-classstatesget) | ⚠️ `ClassStatesGet` | [`States`](#xml-states) | ⚠️ `States` | ⚠️ |
| [`ClassTransitionsGet`](#xml-classtransitionsget) | ⚠️ `ClassTransitionsGet` | [`Transitions`](#xml-transitions) | ⚠️ `Transitions` | ⚠️ |
| [`ClassesGet`](#xml-classesget) | ⚠️ `ClassesGet` | [`Classes`](#xml-classes) | ⚠️ `Classes` | ⚠️ |
| [`ClassesBelongHierarchyCheck`](#xml-classesbelonghierarchycheck) | ❌ | [`CheckResult`](xml-structures.md#xml-checkresult) | ✅ `CheckResult` | ❌ |
| [`GuidesGet`](#xml-guidesget) | ✅ `GuidesGet` | [`Guides`](#xml-guides) | ⚠️ `Guides` | ⚠️ |
| [`GuidesGroupsGet`](#xml-guidesgroupsget) | ✅ `GuidesGroupsGet` | [`GuidesGroups`](#xml-guidesgroups) | ⚠️ `GuidesGroups` | ⚠️ |
| [`TypeValidatorScriptGet`](#xml-typevalidatorscriptget) | ❌ | [`TypeValidatorScript`](#xml-typevalidatorscript) | ❌ | ❌ |
| [`TypesGet`](#xml-typesget) | ✅ `TypesGet` | [`Types`](#xml-types) | ⚠️ `Types` | ⚠️ |

## Команды

### `ClassAttributesGet`

Возвращает атрибуты класса.

**Запрос**

```xml
<Request>
  <ClassAttributesGet SessionID="session-id" ClassID="class-id" CheckParents="true"/>
</Request>
```

| XML             | Тип XML                               | Тип Rust | Кратность | Назначение / формат   |
| --------------- | ------------------------------------- | -------- | :-------: | --------------------- |
| `@SessionID`    | `string`                              | —        | `0..1`    | Идентификатор сессии. |
| `@ClassID`      | `string`                              | —        | `0..1`    | Идентификатор класса. |
| `@CheckParents` | `boolean` (формат зависит от сервера) | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <ClassAttributes>
    <ClassAttribute ID="text" ClassID="class-id"/>
  </ClassAttributes>
</Response>
```

| XML              | Тип XML                                 | Тип Rust | Кратность | Назначение / формат |
| ---------------- | --------------------------------------- | -------- | :-------: | ------------------- |
| `ClassAttribute` | [`ClassAttribute`](#xml-classattribute) | —        | `0..*`    |                     |

Поля вложенных элементов: [`ClassAttributes`](#xml-classattributes).

Структура [запроса](#xml-classattributesget) и [ответа](#xml-classattributes).

### `ClassChildrenGet`

Возвращает дочерние классы.

**Запрос**

```xml
<Request>
  <ClassChildrenGet SessionID="session-id" ClassID="class-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат                |
| ------------ | -------- | --------- | :-------: | ---------------------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии.              |
| `@ClassID`   | `string` | `&'a str` | `0..1`    | Короткое имя родительского класса. |

**Успешный ответ**

```xml
<Response>
  <ChildClasses>
    <ChildClass ID="text"/>
  </ChildClasses>
</Response>
```

| XML          | Тип XML                         | Тип Rust          | Кратность | Назначение / формат |
| ------------ | ------------------------------- | ----------------- | :-------: | ------------------- |
| `ChildClass` | [`ChildClass`](#xml-childclass) | `Vec<ChildClass>` | `0..*`    | Массив дочерних классов (может быть пустым). |

Поля вложенных элементов: [`ChildClasses`](#xml-childclasses).

Структура [запроса](#xml-classchildrenget) и [ответа](#xml-childclasses).

### `ClassGet`

Возвращает описание класса.

**Запрос**

```xml
<Request>
  <ClassGet SessionID="session-id" ClassID="class-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |
| `@ClassID`   | `string` | `&'a str` | `0..1`    | Короткое имя класса.  |

**Успешный ответ**

```xml
<Response>
  <Class
    ID="text" Name="text" BaseClassID="text" TargetClassID="text"
    TargetClassViewID="text" ValidatorID="text" EntityID="text" MenuCaption="text"
    IsKernelType="text" ClassInterface="text" PadStyle="text" PadChar="text"
    MinValue="text" MaxValue="text" DefaultValue="text" InputMask="text" PadLength="1"
    DataSize="1" DataPrecision="1" DataPrecisionMin="1" IsAccessible="text"
    Properties="text" Flags="text"/>
</Response>
```

| XML                  | Тип XML  | Тип Rust         | Кратность | Назначение / формат                                                               |
| -------------------- | -------- | ---------------- | :-------: | --------------------------------------------------------------------------------- |
| `@ID`                | `string` | `String`         | `1`       | Если значение не задано, передаётся пустая строка.                                |
| `@Name`              | `string` | `String`         | `1`       | Если значение не задано, передаётся пустая строка.                                |
| `@BaseClassID`       | `string` | `String`         | `1`       | Идентификатор базового класса. Если значение не задано, передаётся пустая строка. |
| `@TargetClassID`     | `string` | —                | `0..1`    | Идентификатор целевого класса.                                                    |
| `@TargetClassViewID` | `string` | —                | `0..1`    |                                                                                   |
| `@ValidatorID`       | `string` | —                | `0..1`    |                                                                                   |
| `@EntityID`          | `string` | `String`         | `0..1`    |                                                                                   |
| `@MenuCaption`       | `string` | `Option<String>` | `0..1`    |                                                                                   |
| `@IsKernelType`      | `string` | `bool`           | `0..1`    |                                                                                   |
| `@ClassInterface`    | `string` | `String`         | `0..1`    |                                                                                   |
| `@PadStyle`          | `string` | —                | `0..1`    |                                                                                   |
| `@PadChar`           | `string` | —                | `0..1`    |                                                                                   |
| `@MinValue`          | `string` | —                | `0..1`    |                                                                                   |
| `@MaxValue`          | `string` | —                | `0..1`    |                                                                                   |
| `@DefaultValue`      | `string` | —                | `0..1`    |                                                                                   |
| `@InputMask`         | `string` | —                | `0..1`    |                                                                                   |
| `@PadLength`         | `int`    | `Option<u8>`     | `0..1`    |                                                                                   |
| `@DataSize`          | `int`    | `Option<u32>`    | `0..1`    |                                                                                   |
| `@DataPrecision`     | `int`    | `Option<u8>`     | `0..1`    |                                                                                   |
| `@DataPrecisionMin`  | `int`    | —                | `0..1`    |                                                                                   |
| `@IsAccessible`      | `string` | `Option<bool>`   | `0..1`    |                                                                                   |
| `@Properties`        | `string` | `Option<String>` | `0..1`    |                                                                                   |
| `@Flags`             | `string` | `Flags`          | `0..1`    |                                                                                   |

Структура [запроса](#xml-classget) и [ответа](#xml-class-описание-класса).

### `ClassNeedCollectionIDCheck`

Проверяет, нужен ли идентификатор коллекции для класса.

**Запрос**

```xml
<Request>
  <ClassNeedCollectionIDCheck
    SessionID="session-id" ClassID="class-id" CheckChilds="text"/>
</Request>
```

| XML            | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| -------------- | -------- | --------- | :-------: | --------------------- |
| `@SessionID`   | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |
| `@ClassID`     | `string` | `&'a str` | `0..1`    | Короткое имя класса.  |
| `@CheckChilds` | `string` | —         | `0..1`    |                       |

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

Структура [запроса](#xml-classneedcollectionidcheck) и [ответа](xml-structures.md#xml-checkresult).

### `ClassStatesGet`

Возвращает состояния класса.

**Запрос**

```xml
<Request>
  <ClassStatesGet SessionID="session-id" ClassID="class-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |
| `@ClassID`   | `string` | `&'a str` | `0..1`    | Короткое имя класса.  |

**Успешный ответ**

```xml
<Response>
  <States>
    <State ID="text" Name="text" IndexUse="1"/>
  </States>
</Response>
```

Список состояний класса.

| XML     | Тип XML               | Тип Rust     | Кратность | Назначение / формат |
| ------- | --------------------- | ------------ | :-------: | ------------------- |
| `State` | [`State`](#xml-state) | `Vec<State>` | `0..*`    | Массив состояний (может быть пустым). |

Поля вложенных элементов: [`States`](#xml-states).

Структура [запроса](#xml-classstatesget) и [ответа](#xml-states).

### `ClassTransitionsGet`

Возвращает переходы между состояниями класса.

**Запрос**

```xml
<Request>
  <ClassTransitionsGet SessionID="session-id" ClassID="class-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |
| `@ClassID`   | `string` | `&'a str` | `0..1`    | Короткое имя класса.  |

**Успешный ответ**

```xml
<Response>
  <Transitions>
    <Transition
      ID="text" Name="text" MethodShortName="text" InitialStateID="text"
      FinalStateID="text"/>
  </Transitions>
</Response>
```

| XML          | Тип XML                         | Тип Rust          | Кратность | Назначение / формат |
| ------------ | ------------------------------- | ----------------- | :-------: | ------------------- |
| `Transition` | [`Transition`](#xml-transition) | `Vec<Transition>` | `0..*`    | Массив переходов (может быть пустым). |

Поля вложенных элементов: [`Transitions`](#xml-transitions).

Структура [запроса](#xml-classtransitionsget) и [ответа](#xml-transitions).

### `ClassesGet`

Возвращает список классов.

**Запрос**

```xml
<Request>
  <ClassesGet SessionID="session-id">
    <ClassInfo ClassID="class-id"/>
  </ClassesGet>
</Request>
```

| XML          | Тип XML                       | Тип Rust              | Кратность | Назначение / формат           |
| ------------ | ----------------------------- | --------------------- | :-------: | ----------------------------- |
| `@SessionID` | `string`                      | `&'a str`             | `0..1`    | Идентификатор сессии.         |
| `ClassInfo`  | [`ClassInfo`](#xml-classinfo) | `&'a [ClassInfo<'a>]` | `0..*`    | Список коротких имён классов. |

**Успешный ответ**

```xml
<Response>
  <Classes>
    <Class
      ID="text" Name="text" BaseClassID="text" TargetClassID="text"
      TargetClassViewID="text" ValidatorID="text" EntityID="text" MenuCaption="text"
      IsKernelType="text" ClassInterface="text" PadStyle="text" PadChar="text"
      MinValue="text" MaxValue="text" DefaultValue="text" InputMask="text"
      PadLength="1" DataSize="1" DataPrecision="1" DataPrecisionMin="1"
      IsAccessible="text" Properties="text" Flags="text"/>
  </Classes>
</Response>
```

| XML     | Тип XML                                                 | Тип Rust     | Кратность | Назначение / формат |
| ------- | ------------------------------------------------------- | ------------ | :-------: | ------------------- |
| `Class` | [`Class` (описание класса)](#xml-class-описание-класса) | `Vec<Class>` | `0..*`    | Массив классов (может быть пустым). |

Поля вложенных элементов: [`Classes`](#xml-classes).

Структура [запроса](#xml-classesget) и [ответа](#xml-classes).

### `ClassesBelongHierarchyCheck`

Проверяет принадлежность классов к иерархии.

**Запрос**

```xml
<Request>
  <ClassesBelongHierarchyCheck SessionID="session-id" ClassID1="text" ClassID2="text"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@ClassID1`  | `string` | —        | `0..1`    |                       |
| `@ClassID2`  | `string` | —        | `0..1`    |                       |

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

Структура [запроса](#xml-classesbelonghierarchycheck) и [ответа](xml-structures.md#xml-checkresult).

### `GuidesGet`

Возвращает справочники.

**Запрос**

```xml
<Request>
  <GuidesGet SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <Guides>
    <Class
      ID="text" Name="text" BaseClassID="text" TargetClassID="text"
      TargetClassViewID="text" ValidatorID="text" EntityID="text" MenuCaption="text"
      IsKernelType="text" ClassInterface="text" PadStyle="text" PadChar="text"
      MinValue="text" MaxValue="text" DefaultValue="text" InputMask="text"
      PadLength="1" DataSize="1" DataPrecision="1" DataPrecisionMin="1"
      IsAccessible="text" Properties="text" Flags="text" GroupID="text"/>
  </Guides>
</Response>
```

| XML     | Тип XML                                                           | Тип Rust     | Кратность | Назначение / формат |
| ------- | ----------------------------------------------------------------- | ------------ | :-------: | ------------------- |
| `Class` | [`Class` (описание справочника)](#xml-class-описание-справочника) | `Vec<Class>` | `0..*`    | Массив классов-справочников (может быть пустым). |

Поля вложенных элементов: [`Guides`](#xml-guides).

Структура [запроса](#xml-guidesget) и [ответа](#xml-guides).

### `GuidesGroupsGet`

Возвращает группы справочников.

**Запрос**

```xml
<Request>
  <GuidesGroupsGet SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <GuidesGroups>
    <GuidesGroup ID="text" Name="text"/>
  </GuidesGroups>
</Response>
```

| XML           | Тип XML                           | Тип Rust           | Кратность | Назначение / формат |
| ------------- | --------------------------------- | ------------------ | :-------: | ------------------- |
| `GuidesGroup` | [`GuidesGroup`](#xml-guidesgroup) | `Vec<GuidesGroup>` | `0..*`    | Массив групп (может быть пустым). |

Поля вложенных элементов: [`GuidesGroups`](#xml-guidesgroups).

Структура [запроса](#xml-guidesgroupsget) и [ответа](#xml-guidesgroups).

### `TypeValidatorScriptGet`

Возвращает скрипт проверки значения типа.

**Запрос**

```xml
<Request>
  <TypeValidatorScriptGet SessionID="session-id" TypeValidatorID="text"/>
</Request>
```

| XML                | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID`       | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@TypeValidatorID` | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <TypeValidatorScript Text="text"/>
</Response>
```

| XML     | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Text` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-typevalidatorscriptget) и [ответа](#xml-typevalidatorscript).

### `TypesGet`

Возвращает список типов.

**Запрос**

```xml
<Request>
  <TypesGet SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <Types>
    <Class
      ID="text" Name="text" BaseClassID="text" TargetClassID="text"
      TargetClassViewID="text" ValidatorID="text" EntityID="text" MenuCaption="text"
      IsKernelType="text" ClassInterface="text" PadStyle="text" PadChar="text"
      MinValue="text" MaxValue="text" DefaultValue="text" InputMask="text"
      PadLength="1" DataSize="1" DataPrecision="1" DataPrecisionMin="1"
      IsAccessible="text" Properties="text" Flags="text"/>
  </Types>
</Response>
```

| XML     | Тип XML                                             | Тип Rust     | Кратность | Назначение / формат |
| ------- | --------------------------------------------------- | ------------ | :-------: | ------------------- |
| `Class` | [`Class` (описание типа)](#xml-class-описание-типа) | `Vec<Class>` | `0..*`    | Массив классов (может быть пустым). |

Поля вложенных элементов: [`Types`](#xml-types).

Структура [запроса](#xml-typesget) и [ответа](#xml-types).

## XML-структуры

<a name="xml-class-описание-класса"></a>

### `Class` (описание класса)

```xml
<Class
  ID="text" Name="text" BaseClassID="text" TargetClassID="text"
  TargetClassViewID="text" ValidatorID="text" EntityID="text" MenuCaption="text"
  IsKernelType="text" ClassInterface="text" PadStyle="text" PadChar="text"
  MinValue="text" MaxValue="text" DefaultValue="text" InputMask="text" PadLength="1"
  DataSize="1" DataPrecision="1" DataPrecisionMin="1" IsAccessible="text"
  Properties="text" Flags="text"/>
```

Описание класса.

Rust: [`responses::Class`](../../src/responses.rs). Описание ТБП (типа).

```rust
pub struct Class {
  #[serde(rename = "@ID")]
  pub id: String,
  #[serde(rename = "@Name")]
  pub name: String,
  #[serde(rename = "@BaseClassID")]
  pub base_class_id: String,
  #[serde(rename = "@EntityID")]
  pub entity_id: String,
  #[serde(rename = "@IsKernelType", with = "string_as_bool")]
  pub is_kernel_type: bool,
  #[serde(rename = "@ClassInterface")]
  pub class_interface: String,
  #[serde(rename = "@Flags")]
  pub flags: Flags,

  #[serde(rename = "@MenuCaption", default, skip_serializing_if = "Option::is_none")]
  pub menu_caption: Option<String>,
  #[serde(
    rename = "@IsAccessible",
    default,
    skip_serializing_if = "Option::is_none",
    with = "string_as_option_bool"
  )]
  pub is_accessible: Option<bool>,
  #[serde(rename = "@PadLength", default, skip_serializing_if = "Option::is_none")]
  pub pad_length: Option<u8>,
  #[serde(rename = "@DataSize", default, skip_serializing_if = "Option::is_none")]
  pub data_size: Option<u32>,
  #[serde(rename = "@DataPrecision", default, skip_serializing_if = "Option::is_none")]
  pub data_precision: Option<u8>,
  #[serde(rename = "@Properties", default, skip_serializing_if = "Option::is_none")]
  pub properties: Option<String>,
  #[serde(rename = "@GroupID", default, skip_serializing_if = "Option::is_none")]
  pub group_id: Option<String>,
}
```

`Flags` разбирает строку длиной 25 символов; преобразование принимает цифры `0`, `1`, `2` и `3`. В общей модели `Class` есть также `group_id: Option<String>` для описания справочника.

| XML                  | Тип XML  | Тип Rust         | Кратность | Назначение / формат                                                               |
| -------------------- | -------- | ---------------- | :-------: | --------------------------------------------------------------------------------- |
| `@ID`                | `string` | `String`         | `1`       | Если значение не задано, передаётся пустая строка.                                |
| `@Name`              | `string` | `String`         | `1`       | Если значение не задано, передаётся пустая строка.                                |
| `@BaseClassID`       | `string` | `String`         | `1`       | Идентификатор базового класса. Если значение не задано, передаётся пустая строка. |
| `@TargetClassID`     | `string` | —                | `0..1`    | Идентификатор целевого класса.                                                    |
| `@TargetClassViewID` | `string` | —                | `0..1`    |                                                                                   |
| `@ValidatorID`       | `string` | —                | `0..1`    |                                                                                   |
| `@EntityID`          | `string` | `String`         | `0..1`    | Идентификатор сущности. |
| `@MenuCaption`       | `string` | `Option<String>` | `0..1`    | Заголовок в меню. |
| `@IsKernelType`      | `string` | `bool`           | `0..1`    | Признак типа ядра (`0` или `1`). |
| `@ClassInterface`    | `string` | `String`         | `0..1`    | Интерфейс класса. |
| `@PadStyle`          | `string` | —                | `0..1`    |                                                                                   |
| `@PadChar`           | `string` | —                | `0..1`    |                                                                                   |
| `@MinValue`          | `string` | —                | `0..1`    |                                                                                   |
| `@MaxValue`          | `string` | —                | `0..1`    |                                                                                   |
| `@DefaultValue`      | `string` | —                | `0..1`    |                                                                                   |
| `@InputMask`         | `string` | —                | `0..1`    |                                                                                   |
| `@PadLength`         | `int`    | `Option<u8>`     | `0..1`    | Длина отступа. |
| `@DataSize`          | `int`    | `Option<u32>`    | `0..1`    | Размер данных. |
| `@DataPrecision`     | `int`    | `Option<u8>`     | `0..1`    | Точность данных. |
| `@DataPrecisionMin`  | `int`    | —                | `0..1`    |                                                                                   |
| `@IsAccessible`      | `string` | `Option<bool>`   | `0..1`    | Признак доступности (`0` или `1`). |
| `@Properties`        | `string` | `Option<String>` | `0..1`    | Свойства. |
| `@Flags`             | `string` | `Flags`          | `0..1`    | Флаги (строка из 25 символов). |

<a name="xml-childclass"></a>

### `ChildClass`

```xml
<ChildClass ID="text"/>
```

Rust: [`responses::ChildClass`](../../src/responses.rs). Дочерний ТБП.

```rust
pub struct ChildClass {
  #[serde(rename = "@ID")]
  pub id: String,
}
```

| XML   | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ----- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@ID` | `string` | `String` | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-classattribute"></a>

### `ClassAttribute`

```xml
<ClassAttribute ID="text" ClassID="class-id"/>
```

Отдельного типа в библиотеке нет.

| XML        | Тип XML  | Тип Rust | Кратность | Назначение / формат                                                      |
| ---------- | -------- | -------- | :-------: | ------------------------------------------------------------------------ |
| `@ID`      | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка.                       |
| `@ClassID` | `string` | —        | `1`       | Идентификатор класса. Если значение не задано, передаётся пустая строка. |

<a name="xml-classattributesget"></a>

### `ClassAttributesGet`

```xml
<ClassAttributesGet SessionID="session-id" ClassID="class-id" CheckParents="true"/>
```

Возвращает атрибуты класса.

Отдельного типа в библиотеке нет.

| XML             | Тип XML                               | Тип Rust | Кратность | Назначение / формат   |
| --------------- | ------------------------------------- | -------- | :-------: | --------------------- |
| `@SessionID`    | `string`                              | —        | `0..1`    | Идентификатор сессии. |
| `@ClassID`      | `string`                              | —        | `0..1`    | Идентификатор класса. |
| `@CheckParents` | `boolean` (формат зависит от сервера) | —        | `0..1`    |                       |

<a name="xml-classattributes"></a>

### `ClassAttributes`

```xml
<ClassAttributes>
  <ClassAttribute><!-- структура: ClassAttribute --></ClassAttribute>
</ClassAttributes>
```

Отдельного типа в библиотеке нет.

| XML              | Тип XML                                 | Тип Rust | Кратность | Назначение / формат |
| ---------------- | --------------------------------------- | -------- | :-------: | ------------------- |
| `ClassAttribute` | [`ClassAttribute`](#xml-classattribute) | —        | `0..*`    |                     |

<a name="xml-classchildrenget"></a>

### `ClassChildrenGet`

```xml
<ClassChildrenGet SessionID="session-id" ClassID="class-id"/>
```

Возвращает дочерние классы.

Rust: [`requests::ClassChildrenGet`](../../src/requests.rs). Запрос дочерних ТБП.

```rust
pub struct ClassChildrenGet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  #[serde(rename = "@ClassID")]
  pub class_id: &'a str,
}
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат                |
| ------------ | -------- | --------- | :-------: | ---------------------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии.              |
| `@ClassID`   | `string` | `&'a str` | `0..1`    | Короткое имя родительского класса. |

<a name="xml-childclasses"></a>

### `ChildClasses`

```xml
<ChildClasses>
  <ChildClass><!-- структура: ChildClass --></ChildClass>
</ChildClasses>
```

Rust: [`responses::ChildClasses`](../../src/responses.rs). Список дочерних ТБП.

```rust
pub struct ChildClasses {
  #[serde(default, rename = "$value")]
  pub child_classes: Vec<ChildClass>,
}
```

| XML          | Тип XML                         | Тип Rust          | Кратность | Назначение / формат |
| ------------ | ------------------------------- | ----------------- | :-------: | ------------------- |
| `ChildClass` | [`ChildClass`](#xml-childclass) | `Vec<ChildClass>` | `0..*`    | Массив дочерних классов (может быть пустым). |

<a name="xml-classget"></a>

### `ClassGet`

```xml
<ClassGet SessionID="session-id" ClassID="class-id"/>
```

Возвращает описание класса.

Rust: [`requests::ClassGet`](../../src/requests.rs). Запрос на получение информации об ТБП.

```rust
pub struct ClassGet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  #[serde(rename = "@ClassID")]
  pub class_id: &'a str,
}
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |
| `@ClassID`   | `string` | `&'a str` | `0..1`    | Короткое имя класса.  |

<a name="xml-classneedcollectionidcheck"></a>

### `ClassNeedCollectionIDCheck`

```xml
<ClassNeedCollectionIDCheck
  SessionID="session-id" ClassID="class-id" CheckChilds="text"/>
```

Проверяет, нужен ли идентификатор коллекции для класса.

Rust: [`requests::ClassNeedCollectionIDCheck`](../../src/requests.rs). Запрос проверки необходимости `CollectionID` для ТБП.

```rust
pub struct ClassNeedCollectionIDCheck<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  #[serde(rename = "@ClassID")]
  pub class_id: &'a str,
}
```

| XML            | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| -------------- | -------- | --------- | :-------: | --------------------- |
| `@SessionID`   | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |
| `@ClassID`     | `string` | `&'a str` | `0..1`    | Короткое имя класса.  |
| `@CheckChilds` | `string` | —         | `0..1`    |                       |

<a name="xml-classstatesget"></a>

### `ClassStatesGet`

```xml
<ClassStatesGet SessionID="session-id" ClassID="class-id"/>
```

Возвращает состояния класса.

Rust: [`requests::ClassStatesGet`](../../src/requests.rs). Запрос состояний ТБП.

```rust
pub struct ClassStatesGet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  #[serde(rename = "@ClassID")]
  pub class_id: &'a str,
}
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |
| `@ClassID`   | `string` | `&'a str` | `0..1`    | Короткое имя класса.  |

<a name="xml-states"></a>

### `States`

```xml
<States>
  <State><!-- структура: State --></State>
</States>
```

Rust: [`responses::States`](../../src/responses.rs). Список состояний.

```rust
pub struct States {
  #[serde(default, rename = "$value")]
  pub states: Vec<State>,
}
```

| XML     | Тип XML               | Тип Rust     | Кратность | Назначение / формат |
| ------- | --------------------- | ------------ | :-------: | ------------------- |
| `State` | [`State`](#xml-state) | `Vec<State>` | `0..*`    | Массив состояний (может быть пустым). |

<a name="xml-classtransitionsget"></a>

### `ClassTransitionsGet`

```xml
<ClassTransitionsGet SessionID="session-id" ClassID="class-id"/>
```

Возвращает переходы между состояниями класса.

Rust: [`requests::ClassTransitionsGet`](../../src/requests.rs). Запрос переходов состояний ТБП.

```rust
pub struct ClassTransitionsGet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  #[serde(rename = "@ClassID")]
  pub class_id: &'a str,
}
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |
| `@ClassID`   | `string` | `&'a str` | `0..1`    | Короткое имя класса.  |

<a name="xml-transitions"></a>

### `Transitions`

```xml
<Transitions>
  <Transition><!-- структура: Transition --></Transition>
</Transitions>
```

Rust: [`responses::Transitions`](../../src/responses.rs). Список переходов.

```rust
pub struct Transitions {
  #[serde(default, rename = "$value")]
  pub transitions: Vec<Transition>,
}
```

| XML          | Тип XML                         | Тип Rust          | Кратность | Назначение / формат |
| ------------ | ------------------------------- | ----------------- | :-------: | ------------------- |
| `Transition` | [`Transition`](#xml-transition) | `Vec<Transition>` | `0..*`    | Массив переходов (может быть пустым). |

<a name="xml-classesget"></a>

### `ClassesGet`

```xml
<ClassesGet SessionID="session-id">
  <ClassInfo><!-- структура: ClassInfo --></ClassInfo>
</ClassesGet>
```

Возвращает список классов.

Rust: [`requests::ClassesGet`](../../src/requests.rs). Запрос на получение списка ТБП.

```rust
pub struct ClassesGet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  #[serde(rename = "ClassInfo", default)]
  pub class_info: Vec<ClassInfo<'a>>,
}
```

| XML          | Тип XML                       | Тип Rust              | Кратность | Назначение / формат           |
| ------------ | ----------------------------- | --------------------- | :-------: | ----------------------------- |
| `@SessionID` | `string`                      | `&'a str`             | `0..1`    | Идентификатор сессии.         |
| `ClassInfo`  | [`ClassInfo`](#xml-classinfo) | `Vec<ClassInfo<'a>>` | `0..*`    | Список коротких имён классов. |

<a name="xml-classesbelonghierarchycheck"></a>

### `ClassesBelongHierarchyCheck`

```xml
<ClassesBelongHierarchyCheck SessionID="session-id" ClassID1="text" ClassID2="text"/>
```

Проверяет принадлежность классов к иерархии.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@ClassID1`  | `string` | —        | `0..1`    |                       |
| `@ClassID2`  | `string` | —        | `0..1`    |                       |

<a name="xml-classes"></a>

### `Classes`

```xml
<Classes>
  <Class><!-- структура: Class (описание класса) --></Class>
</Classes>
```

Rust: [`responses::Classes`](../../src/responses.rs). Список cправочников.

```rust
pub struct Classes {
  #[serde(default, rename = "$value")]
  pub body: Vec<Class>,
}
```

| XML     | Тип XML                                                 | Тип Rust     | Кратность | Назначение / формат |
| ------- | ------------------------------------------------------- | ------------ | :-------: | ------------------- |
| `Class` | [`Class` (описание класса)](#xml-class-описание-класса) | `Vec<Class>` | `0..*`    | Массив классов (может быть пустым). |

<a name="xml-class-описание-справочника"></a>

### `Class` (описание справочника)

```xml
<Class
  ID="text" Name="text" BaseClassID="text" TargetClassID="text"
  TargetClassViewID="text" ValidatorID="text" EntityID="text" MenuCaption="text"
  IsKernelType="text" ClassInterface="text" PadStyle="text" PadChar="text"
  MinValue="text" MaxValue="text" DefaultValue="text" InputMask="text" PadLength="1"
  DataSize="1" DataPrecision="1" DataPrecisionMin="1" IsAccessible="text"
  Properties="text" Flags="text" GroupID="text"/>
```

Описание класса справочника.

Rust: [`responses::Class`](../../src/responses.rs). Описание ТБП (типа).

```rust
pub struct Class {
  #[serde(rename = "@ID")]
  pub id: String,
  #[serde(rename = "@Name")]
  pub name: String,
  #[serde(rename = "@BaseClassID")]
  pub base_class_id: String,
  #[serde(rename = "@EntityID")]
  pub entity_id: String,
  #[serde(rename = "@IsKernelType", with = "string_as_bool")]
  pub is_kernel_type: bool,
  #[serde(rename = "@ClassInterface")]
  pub class_interface: String,
  #[serde(rename = "@Flags")]
  pub flags: Flags,

  #[serde(rename = "@MenuCaption", default, skip_serializing_if = "Option::is_none")]
  pub menu_caption: Option<String>,
  #[serde(
    rename = "@IsAccessible",
    default,
    skip_serializing_if = "Option::is_none",
    with = "string_as_option_bool"
  )]
  pub is_accessible: Option<bool>,
  #[serde(rename = "@PadLength", default, skip_serializing_if = "Option::is_none")]
  pub pad_length: Option<u8>,
  #[serde(rename = "@DataSize", default, skip_serializing_if = "Option::is_none")]
  pub data_size: Option<u32>,
  #[serde(rename = "@DataPrecision", default, skip_serializing_if = "Option::is_none")]
  pub data_precision: Option<u8>,
  #[serde(rename = "@Properties", default, skip_serializing_if = "Option::is_none")]
  pub properties: Option<String>,
  #[serde(rename = "@GroupID", default, skip_serializing_if = "Option::is_none")]
  pub group_id: Option<String>,
}
```

Библиотека использует тот же тип `responses::Class`, что и для описания класса.

| XML                  | Тип XML  | Тип Rust         | Кратность | Назначение / формат                                                               |
| -------------------- | -------- | ---------------- | :-------: | --------------------------------------------------------------------------------- |
| `@ID`                | `string` | `String`         | `1`       | Если значение не задано, передаётся пустая строка.                                |
| `@Name`              | `string` | `String`         | `1`       | Если значение не задано, передаётся пустая строка.                                |
| `@BaseClassID`       | `string` | `String`         | `1`       | Идентификатор базового класса. Если значение не задано, передаётся пустая строка. |
| `@TargetClassID`     | `string` | —                | `0..1`    | Идентификатор целевого класса.                                                    |
| `@TargetClassViewID` | `string` | —                | `0..1`    |                                                                                   |
| `@ValidatorID`       | `string` | —                | `0..1`    |                                                                                   |
| `@EntityID`          | `string` | `String`         | `0..1`    | Идентификатор сущности. |
| `@MenuCaption`       | `string` | `Option<String>` | `0..1`    | Заголовок в меню. |
| `@IsKernelType`      | `string` | `bool`           | `0..1`    | Признак типа ядра (`0` или `1`). |
| `@ClassInterface`    | `string` | `String`         | `0..1`    | Интерфейс класса. |
| `@PadStyle`          | `string` | —                | `0..1`    |                                                                                   |
| `@PadChar`           | `string` | —                | `0..1`    |                                                                                   |
| `@MinValue`          | `string` | —                | `0..1`    |                                                                                   |
| `@MaxValue`          | `string` | —                | `0..1`    |                                                                                   |
| `@DefaultValue`      | `string` | —                | `0..1`    |                                                                                   |
| `@InputMask`         | `string` | —                | `0..1`    |                                                                                   |
| `@PadLength`         | `int`    | `Option<u8>`     | `0..1`    | Длина отступа. |
| `@DataSize`          | `int`    | `Option<u32>`    | `0..1`    | Размер данных. |
| `@DataPrecision`     | `int`    | `Option<u8>`     | `0..1`    | Точность данных. |
| `@DataPrecisionMin`  | `int`    | —                | `0..1`    |                                                                                   |
| `@IsAccessible`      | `string` | `Option<bool>`   | `0..1`    | Признак доступности (`0` или `1`). |
| `@Properties`        | `string` | `Option<String>` | `0..1`    | Свойства. |
| `@Flags`             | `string` | `Flags`          | `0..1`    | Флаги (строка из 25 символов). |
| `@GroupID`           | `string` | `Option<String>` | `0..1`    | Идентификатор группы.                                                             |

<a name="xml-guidesget"></a>

### `GuidesGet`

```xml
<GuidesGet SessionID="session-id"/>
```

Возвращает справочники.

Rust: [`requests::GuidesGet`](../../src/requests.rs). Запрос списка справочников.

```rust
pub struct GuidesGet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |

<a name="xml-guidesgroup"></a>

### `GuidesGroup`

```xml
<GuidesGroup ID="text" Name="text"/>
```

Rust: [`responses::GuidesGroup`](../../src/responses.rs). Группа справочников.

```rust
pub struct GuidesGroup {
  #[serde(rename = "@ID")]
  pub id: String,
  #[serde(rename = "@Name")]
  pub name: String,
}
```

| XML     | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| ------- | -------- | -------- | :-------: | ------------------- |
| `@ID`   | `string` | `String` | `0..1`    | Идентификатор группы. |
| `@Name` | `string` | `String` | `0..1`    | Название группы. |

<a name="xml-guidesgroupsget"></a>

### `GuidesGroupsGet`

```xml
<GuidesGroupsGet SessionID="session-id"/>
```

Возвращает группы справочников.

Rust: [`requests::GuidesGroupsGet`](../../src/requests.rs). Запрос групп справочников.

```rust
pub struct GuidesGroupsGet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |

<a name="xml-guidesgroups"></a>

### `GuidesGroups`

```xml
<GuidesGroups>
  <GuidesGroup><!-- структура: GuidesGroup --></GuidesGroup>
</GuidesGroups>
```

Rust: [`responses::GuidesGroups`](../../src/responses.rs). Список групп справочников.

```rust
pub struct GuidesGroups {
  #[serde(default, rename = "$value")]
  pub body: Vec<GuidesGroup>,
}
```

| XML           | Тип XML                           | Тип Rust           | Кратность | Назначение / формат |
| ------------- | --------------------------------- | ------------------ | :-------: | ------------------- |
| `GuidesGroup` | [`GuidesGroup`](#xml-guidesgroup) | `Vec<GuidesGroup>` | `0..*`    | Массив групп (может быть пустым). |

<a name="xml-guides"></a>

### `Guides`

```xml
<Guides>
  <Class><!-- структура: Class (описание справочника) --></Class>
</Guides>
```

Rust: [`responses::Guides`](../../src/responses.rs). Список справочников.

```rust
pub struct Guides {
  #[serde(default, rename = "$value")]
  pub body: Vec<Class>,
}
```

| XML     | Тип XML                                                           | Тип Rust     | Кратность | Назначение / формат |
| ------- | ----------------------------------------------------------------- | ------------ | :-------: | ------------------- |
| `Class` | [`Class` (описание справочника)](#xml-class-описание-справочника) | `Vec<Class>` | `0..*`    | Массив классов-справочников (может быть пустым). |

<a name="xml-state"></a>

### `State`

```xml
<State ID="text" Name="text" IndexUse="1"/>
```

Rust: [`responses::State`](../../src/responses.rs). Состояние ТБП.

```rust
pub struct State {
  #[serde(rename = "@ID")]
  pub id: String,
  #[serde(rename = "@Name")]
  pub name: String,
  #[serde(rename = "@IndexUse")]
  pub index_use: i64,
}
```

| XML         | Тип XML  | Тип Rust | Кратность | Назначение / формат                                                                                                        |
| ----------- | -------- | -------- | :-------: | -------------------------------------------------------------------------------------------------------------------------- |
| `@ID`       | `string` | `String` | `1`       | Идентификатор состояния. Если значение не задано, передаётся пустая строка.                                                |
| `@Name`     | `string` | `String` | `1`       | Название состояния. Если значение не задано, передаётся пустая строка.                                                     |
| `@IndexUse` | `string` | `i64`    | `1`       | `"1"`, если фильтр класса поддерживает проверку на `NULL`, иначе `"0"`. Если значение не задано, передаётся пустая строка. |

<a name="xml-transition"></a>

### `Transition`

```xml
<Transition
  ID="text" Name="text" MethodShortName="text" InitialStateID="text"
  FinalStateID="text"/>
```

Rust: [`responses::Transition`](../../src/responses.rs). Переход состояний ТБП.

```rust
pub struct Transition {
  #[serde(rename = "@ID")]
  pub id: i64,
  #[serde(rename = "@Name")]
  pub name: String,
  #[serde(rename = "@MethodShortName", deserialize_with = "empty_string_as_none::deserialize")]
  pub method_short_name: Option<String>,
  #[serde(rename = "@InitialStateID")]
  pub initial_state_id: String,
  #[serde(rename = "@FinalStateID")]
  pub final_state_id: String,
}
```

| XML                | Тип XML  | Тип Rust         | Кратность | Назначение / формат                                |
| ------------------ | -------- | ---------------- | :-------: | -------------------------------------------------- |
| `@ID`              | `string` | `i64`            | `1`       | Если значение не задано, передаётся пустая строка. |
| `@Name`            | `string` | `String`         | `1`       | Если значение не задано, передаётся пустая строка. |
| `@MethodShortName` | `string` | `Option<String>` | `1`       | Если значение не задано, передаётся пустая строка. |
| `@InitialStateID`  | `string` | `String`         | `1`       | Если значение не задано, передаётся пустая строка. |
| `@FinalStateID`    | `string` | `String`         | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-class-описание-типа"></a>

### `Class` (описание типа)

```xml
<Class
  ID="text" Name="text" BaseClassID="text" TargetClassID="text"
  TargetClassViewID="text" ValidatorID="text" EntityID="text" MenuCaption="text"
  IsKernelType="text" ClassInterface="text" PadStyle="text" PadChar="text"
  MinValue="text" MaxValue="text" DefaultValue="text" InputMask="text" PadLength="1"
  DataSize="1" DataPrecision="1" DataPrecisionMin="1" IsAccessible="text"
  Properties="text" Flags="text"/>
```

Описание типа.

Rust: [`responses::Class`](../../src/responses.rs). Описание ТБП (типа).

```rust
pub struct Class {
  #[serde(rename = "@ID")]
  pub id: String,
  #[serde(rename = "@Name")]
  pub name: String,
  #[serde(rename = "@BaseClassID")]
  pub base_class_id: String,
  #[serde(rename = "@EntityID")]
  pub entity_id: String,
  #[serde(rename = "@IsKernelType", with = "string_as_bool")]
  pub is_kernel_type: bool,
  #[serde(rename = "@ClassInterface")]
  pub class_interface: String,
  #[serde(rename = "@Flags")]
  pub flags: Flags,

  #[serde(rename = "@MenuCaption", default, skip_serializing_if = "Option::is_none")]
  pub menu_caption: Option<String>,
  #[serde(
    rename = "@IsAccessible",
    default,
    skip_serializing_if = "Option::is_none",
    with = "string_as_option_bool"
  )]
  pub is_accessible: Option<bool>,
  #[serde(rename = "@PadLength", default, skip_serializing_if = "Option::is_none")]
  pub pad_length: Option<u8>,
  #[serde(rename = "@DataSize", default, skip_serializing_if = "Option::is_none")]
  pub data_size: Option<u32>,
  #[serde(rename = "@DataPrecision", default, skip_serializing_if = "Option::is_none")]
  pub data_precision: Option<u8>,
  #[serde(rename = "@Properties", default, skip_serializing_if = "Option::is_none")]
  pub properties: Option<String>,
  #[serde(rename = "@GroupID", default, skip_serializing_if = "Option::is_none")]
  pub group_id: Option<String>,
}
```

Библиотека использует тот же тип `responses::Class`, что и для описания класса. Поле `group_id` относится к описанию справочника.

| XML                  | Тип XML  | Тип Rust         | Кратность | Назначение / формат                                                               |
| -------------------- | -------- | ---------------- | :-------: | --------------------------------------------------------------------------------- |
| `@ID`                | `string` | `String`         | `1`       | Если значение не задано, передаётся пустая строка.                                |
| `@Name`              | `string` | `String`         | `1`       | Если значение не задано, передаётся пустая строка.                                |
| `@BaseClassID`       | `string` | `String`         | `1`       | Идентификатор базового класса. Если значение не задано, передаётся пустая строка. |
| `@TargetClassID`     | `string` | —                | `0..1`    | Идентификатор целевого класса.                                                    |
| `@TargetClassViewID` | `string` | —                | `0..1`    |                                                                                   |
| `@ValidatorID`       | `string` | —                | `0..1`    |                                                                                   |
| `@EntityID`          | `string` | `String`         | `0..1`    | Идентификатор сущности. |
| `@MenuCaption`       | `string` | `Option<String>` | `0..1`    | Заголовок в меню. |
| `@IsKernelType`      | `string` | `bool`           | `0..1`    | Признак типа ядра (`0` или `1`). |
| `@ClassInterface`    | `string` | `String`         | `0..1`    | Интерфейс класса. |
| `@PadStyle`          | `string` | —                | `0..1`    |                                                                                   |
| `@PadChar`           | `string` | —                | `0..1`    |                                                                                   |
| `@MinValue`          | `string` | —                | `0..1`    |                                                                                   |
| `@MaxValue`          | `string` | —                | `0..1`    |                                                                                   |
| `@DefaultValue`      | `string` | —                | `0..1`    |                                                                                   |
| `@InputMask`         | `string` | —                | `0..1`    |                                                                                   |
| `@PadLength`         | `int`    | `Option<u8>`     | `0..1`    | Длина отступа. |
| `@DataSize`          | `int`    | `Option<u32>`    | `0..1`    | Размер данных. |
| `@DataPrecision`     | `int`    | `Option<u8>`     | `0..1`    | Точность данных. |
| `@DataPrecisionMin`  | `int`    | —                | `0..1`    |                                                                                   |
| `@IsAccessible`      | `string` | `Option<bool>`   | `0..1`    | Признак доступности (`0` или `1`). |
| `@Properties`        | `string` | `Option<String>` | `0..1`    | Свойства. |
| `@Flags`             | `string` | `Flags`          | `0..1`    | Флаги (строка из 25 символов). |

<a name="xml-typevalidatorscriptget"></a>

### `TypeValidatorScriptGet`

```xml
<TypeValidatorScriptGet SessionID="session-id" TypeValidatorID="text"/>
```

Возвращает скрипт проверки значения типа.

Отдельного типа в библиотеке нет.

| XML                | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID`       | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@TypeValidatorID` | `string` | —        | `0..1`    |                       |

<a name="xml-typevalidatorscript"></a>

### `TypeValidatorScript`

```xml
<TypeValidatorScript Text="text"/>
```

Отдельного типа в библиотеке нет.

| XML     | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Text` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-typesget"></a>

### `TypesGet`

```xml
<TypesGet SessionID="session-id"/>
```

Возвращает список типов.

Rust: [`requests::TypesGet`](../../src/requests.rs). Запрос списка всех ТБП (не справочников) системы.

```rust
pub struct TypesGet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
}
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |

<a name="xml-types"></a>

### `Types`

```xml
<Types>
  <Class><!-- структура: Class (описание типа) --></Class>
</Types>
```

Rust: [`responses::Types`](../../src/responses.rs). Список ТПБ (не справочников).

```rust
pub struct Types {
  #[serde(default, rename = "$value")]
  pub body: Vec<Class>,
}
```

| XML     | Тип XML                                             | Тип Rust     | Кратность | Назначение / формат |
| ------- | --------------------------------------------------- | ------------ | :-------: | ------------------- |
| `Class` | [`Class` (описание типа)](#xml-class-описание-типа) | `Vec<Class>` | `0..*`    | Массив классов (может быть пустым). |

<a name="xml-classinfo"></a>

### `ClassInfo`

```xml
<ClassInfo ClassID="class-id"/>
```

Rust: [`requests::ClassInfo`](../../src/requests.rs). Информация о ТБП для запроса списка ТБП.

```rust
pub struct ClassInfo<'a> {
  #[serde(rename = "@ClassID")]
  pub class_id: &'a str,
}
```

| XML        | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ---------- | -------- | --------- | :-------: | --------------------- |
| `@ClassID` | `string` | `&'a str` | `0..1`    | Идентификатор класса. |
