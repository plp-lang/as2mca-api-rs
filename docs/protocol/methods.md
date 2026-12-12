# Методы

[Содержание протокола](../protocol.md)

## Поддержка в Rust

| Запрос XML | Запрос Rust | Успешный ответ XML | Ответ Rust | Статус |
| --- | --- | --- | --- | :---: |
| [`ChangesRollback`](#xml-changesrollback) | ❌ | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ❌ |
| [`ClassMethodsGet`](#xml-classmethodsget) | ⚠️ `ClassMethodsGet` | [`Methods` (методы класса)](#xml-methods-методы-класса) | ⚠️ `Methods` | ⚠️ |
| [`ClassMethodsGroupSystemMembersGet`](#xml-classmethodsgroupsystemmembersget) | ❌ | [`MethodGroupMembers`](#xml-methodgroupmembers) | ❌ | ❌ |
| [`ClassMethodsGroupUserAdd`](#xml-classmethodsgroupuseradd) | ❌ | [`MethodsGroupUser`](#xml-methodsgroupuser) | ❌ | ❌ |
| [`ClassMethodsGroupUserDelete`](#xml-classmethodsgroupuserdelete) | ❌ | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ❌ |
| [`ClassMethodsGroupUserMemberAdd`](#xml-classmethodsgroupusermemberadd) | ❌ | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ❌ |
| [`ClassMethodsGroupUserMemberDelete`](#xml-classmethodsgroupusermemberdelete) | ❌ | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ❌ |
| [`ClassMethodsGroupUserUpdate`](#xml-classmethodsgroupuserupdate) | ❌ | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ❌ |
| [`ClassMethodsGroupsSystemGet`](#xml-classmethodsgroupssystemget) | ❌ | [`MethodsGroups` (системные группы)](#xml-methodsgroups-системные-группы) | ❌ | ❌ |
| [`ClassMethodsGroupsUserGet`](#xml-classmethodsgroupsuserget) | ❌ | [`MethodsGroups` (пользовательские группы)](#xml-methodsgroups-пользовательские-группы) | ❌ | ❌ |
| [`MethodAliasesGet`](#xml-methodaliasesget) | ❌ | [`Aliases`](#xml-aliases) | ❌ | ❌ |
| [`MethodBegin`](#xml-methodbegin) | ⚠️ `MethodBegin` | [`MethodFrame`](#xml-methodframe) | ⚠️ `MethodFrame` | ⚠️ |
| [`MethodBindingsCheck`](#xml-methodbindingscheck) | ❌ | [`BindingsCheck`](#xml-bindingscheck) | ❌ | ❌ |
| [`MethodClientScriptGet`](#xml-methodclientscriptget) | ⚠️ `MethodClientScriptGet` | [`ClientScript`](#xml-clientscript) | ✅ `ClientScript` | ⚠️ |
| [`MethodGet`](#xml-methodget) | ❌ | [`Method` (описание метода)](#xml-method-описание-метода) | ⚠️ `Method` | ❌ |
| [`MethodCommentGet`](#xml-methodcommentget) | ❌ | [`Comment` (комментарий к методу)](#xml-comment-комментарий-к-методу) | ❌ | ❌ |
| [`MethodControlsGet`](#xml-methodcontrolsget) | ⚠️ `MethodControlsGet` | [`Controls`](#xml-controls) | ⚠️ `Controls` | ⚠️ |
| [`MethodDefaultDestructorExecute`](#xml-methoddefaultdestructorexecute) | ❌ | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ❌ |
| [`MethodEnd`](#xml-methodend) | ⚠️ `MethodEnd` | [`MethodFrame`](#xml-methodframe) | ⚠️ `MethodFrame` | ⚠️ |
| [`MethodExecute`](#xml-methodexecute) | ⚠️ `MethodExecute` | [`Result` (ответ на MethodExecute)](#xml-result-ответ-на-methodexecute) | ⚠️ `MethodResult` | ⚠️ |
| [`MethodGridStateChange`](#xml-methodgridstatechange) | ❌ | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ❌ |
| [`MethodPLPCallItemValueGet`](#xml-methodplpcallitemvalueget) | ❌ | [`Result` (ответ на MethodPLPCallItemValueGet)](#xml-result-ответ-на-methodplpcallitemvalueget) | ❌ | ❌ |
| [`MethodParametersGet`](#xml-methodparametersget) | ⚠️ `MethodParametersGet` | [`MethodParameters`](#xml-methodparameters) | ⚠️ `MethodParameters` | ⚠️ |
| [`MethodPrintTemplateGet`](#xml-methodprinttemplateget) | ❌ | [`PrintMethodTemplate`](#xml-printmethodtemplate) | ❌ | ❌ |
| [`MethodQualificatorContainsReferenceCheck`](#xml-methodqualificatorcontainsreferencecheck) | ❌ | [`QualificatorReferenceInfo`](#xml-qualificatorreferenceinfo) | ❌ | ❌ |
| [`MethodQualificatorInfoGet`](#xml-methodqualificatorinfoget) | ❌ | [`QualificatorInfo`](#xml-qualificatorinfo) | ❌ | ❌ |
| [`MethodShortInfoGet`](#xml-methodshortinfoget) | ❌ | [`MethodShortInfo`](#xml-methodshortinfo) | ❌ | ❌ |
| [`MethodValidate`](#xml-methodvalidate) | ⚠️ `MethodValidate` | [`Validate`](#xml-validate) | ⚠️ `Validate` | ⚠️ |
| [`MethodValidateDefault`](#xml-methodvalidatedefault) | ⚠️ `MethodValidateDefault` | [`Validate`](#xml-validate) | ⚠️ `Validate` | ⚠️ |
| [`MethodVariablesGet`](#xml-methodvariablesget) | ⚠️ `MethodVariablesGet` | [`MethodVariables`](#xml-methodvariables) | ⚠️ `MethodVariables` | ⚠️ |
| [`SavePointDelete`](#xml-savepointdelete) | ❌ | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ❌ |
| [`SavePointRollback`](#xml-savepointrollback) | ❌ | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ❌ |
| [`SavePointSet`](#xml-savepointset) | ❌ | [`SavePoint`](#xml-savepoint) | ❌ | ❌ |
| [`SubMethodBegin`](#xml-submethodbegin) | ❌ | [`SubMethodFrame`](#xml-submethodframe) | ❌ | ❌ |
| [`SubMethodEnd`](#xml-submethodend) | ❌ | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ❌ |

## Команды

### `ChangesRollback`

Откатывает изменения.

**Запрос**

```xml
<Request>
  <ChangesRollback SessionID="session-id" UnlockObjects="true"/>
</Request>
```

| XML              | Тип XML                               | Тип Rust | Кратность | Назначение / формат   |
| ---------------- | ------------------------------------- | -------- | :-------: | --------------------- |
| `@SessionID`     | `string`                              | —        | `0..1`    | Идентификатор сессии. |
| `@UnlockObjects` | `boolean` (формат зависит от сервера) | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Структура [запроса](#xml-changesrollback) и [ответа](xml-structures.md#xml-done).

### `ClassMethodsGet`

Возвращает методы класса.

**Запрос**

```xml
<Request>
  <ClassMethodsGet SessionID="session-id" ClassID="class-id" WithGroups="true"/>
</Request>
```

| XML           | Тип XML                               | Тип Rust  | Кратность | Назначение / формат   |
| ------------- | ------------------------------------- | --------- | :-------: | --------------------- |
| `@SessionID`  | `string`                              | `&'a str` | `0..1`    | Идентификатор сессии. |
| `@ClassID`    | `string`                              | `&'a str` | `0..1`    | Короткое имя класса.  |
| `@WithGroups` | `boolean` (формат зависит от сервера) | —         | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <Methods>
    <Method
      ID="text" Name="text" ShortName="text" Type="text" FormClassID="text"
      Properties="text" ExtensionProperties="text" Destructor="text" ReportType="text"
      ReportTemplate="text" ScriptID="text" ResultClassID="text" UserDriven="text"
      Distance="1" GroupID="text" FormID="text" BodyWhere="text" SourceID="text"
      ExtensionID="text" CallableShortName="text"/>
  </Methods>
</Response>
```

| XML      | Тип XML                                                   | Тип Rust      | Кратность | Назначение / формат |
| -------- | --------------------------------------------------------- | ------------- | :-------: | ------------------- |
| `Method` | [`Method` (описание метода)](#xml-method-описание-метода) | `Vec<Method>` | `0..*`    | Массив операций (может быть пустым). |

Поля вложенных элементов: [`Methods` (методы класса)](#xml-methods-методы-класса).

Структура [запроса](#xml-classmethodsget) и [ответа](#xml-methods-методы-класса).

### `ClassMethodsGroupSystemMembersGet`

Возвращает методы системной группы.

**Запрос**

```xml
<Request>
  <ClassMethodsGroupSystemMembersGet SessionID="session-id" GroupID="text"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@GroupID`   | `string` | —        | `0..1`    | Идентификатор группы. |

**Успешный ответ**

```xml
<Response>
  <MethodGroupMembers>
    <MethodInfo
      MethodID="method-id" MethodClassID="text" MethodName="text" Position="1"/>
  </MethodGroupMembers>
</Response>
```

| XML          | Тип XML                         | Тип Rust | Кратность | Назначение / формат |
| ------------ | ------------------------------- | -------- | :-------: | ------------------- |
| `MethodInfo` | [`MethodInfo`](#xml-methodinfo) | —        | `0..*`    |                     |

Поля вложенных элементов: [`MethodGroupMembers`](#xml-methodgroupmembers).

Структура [запроса](#xml-classmethodsgroupsystemmembersget) и [ответа](#xml-methodgroupmembers).

### `ClassMethodsGroupUserAdd`

Создаёт пользовательскую группу методов.

**Запрос**

```xml
<Request>
  <ClassMethodsGroupUserAdd SessionID="session-id" ClassID="class-id" Name="text"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@ClassID`   | `string` | —        | `0..1`    | Идентификатор класса. |
| `@Name`      | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <MethodsGroupUser ID="text"/>
</Response>
```

| XML   | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ----- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@ID` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-classmethodsgroupuseradd) и [ответа](#xml-methodsgroupuser).

### `ClassMethodsGroupUserDelete`

Удаляет пользовательскую группу методов.

**Запрос**

```xml
<Request>
  <ClassMethodsGroupUserDelete SessionID="session-id" ID="text"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@ID`        | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Подтверждение выполнения.

Структура [запроса](#xml-classmethodsgroupuserdelete) и [ответа](xml-structures.md#xml-done).

### `ClassMethodsGroupUserMemberAdd`

Добавляет метод в пользовательскую группу.

**Запрос**

```xml
<Request>
  <ClassMethodsGroupUserMemberAdd
    SessionID="session-id" GroupID="text" MethodID="method-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@GroupID`   | `string` | —        | `0..1`    | Идентификатор группы. |
| `@MethodID`  | `string` | —        | `0..1`    | Идентификатор метода. |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Подтверждение выполнения.

Структура [запроса](#xml-classmethodsgroupusermemberadd) и [ответа](xml-structures.md#xml-done).

### `ClassMethodsGroupUserMemberDelete`

Убирает метод из пользовательской группы.

**Запрос**

```xml
<Request>
  <ClassMethodsGroupUserMemberDelete
    SessionID="session-id" GroupID="text" MethodID="method-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@GroupID`   | `string` | —        | `0..1`    | Идентификатор группы. |
| `@MethodID`  | `string` | —        | `0..1`    | Идентификатор метода. |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Подтверждение выполнения.

Структура [запроса](#xml-classmethodsgroupusermemberdelete) и [ответа](xml-structures.md#xml-done).

### `ClassMethodsGroupUserUpdate`

Обновляет пользовательскую группу методов.

**Запрос**

```xml
<Request>
  <ClassMethodsGroupUserUpdate SessionID="session-id" ID="text" Name="text"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@ID`        | `string` | —        | `0..1`    |                       |
| `@Name`      | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Подтверждение выполнения.

Структура [запроса](#xml-classmethodsgroupuserupdate) и [ответа](xml-structures.md#xml-done).

### `ClassMethodsGroupsSystemGet`

Возвращает системные группы методов класса.

**Запрос**

```xml
<Request>
  <ClassMethodsGroupsSystemGet SessionID="session-id" ClassID="class-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@ClassID`   | `string` | —        | `0..1`    | Идентификатор класса. |

**Успешный ответ**

```xml
<Response>
  <MethodsGroups>
    <MethodsGroup ID="text" Name="text" ParentID="text" Position="1"/>
  </MethodsGroups>
</Response>
```

| XML            | Тип XML                             | Тип Rust | Кратность | Назначение / формат |
| -------------- | ----------------------------------- | -------- | :-------: | ------------------- |
| `MethodsGroup` | [`MethodsGroup`](#xml-methodsgroup) | —        | `0..*`    |                     |

Поля вложенных элементов: [`MethodsGroups` (системные группы)](#xml-methodsgroups-системные-группы).

Структура [запроса](#xml-classmethodsgroupssystemget) и [ответа](#xml-methodsgroups-системные-группы).

### `ClassMethodsGroupsUserGet`

Возвращает пользовательские группы методов класса.

**Запрос**

```xml
<Request>
  <ClassMethodsGroupsUserGet SessionID="session-id" ClassID="class-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@ClassID`   | `string` | —        | `0..1`    | Идентификатор класса. |

**Успешный ответ**

```xml
<Response>
  <MethodsGroups>
    <MethodsGroup ID="text" Name="text" ParentID="text" Position="1"/>
  </MethodsGroups>
</Response>
```

| XML            | Тип XML                             | Тип Rust | Кратность | Назначение / формат |
| -------------- | ----------------------------------- | -------- | :-------: | ------------------- |
| `MethodsGroup` | [`MethodsGroup`](#xml-methodsgroup) | —        | `0..*`    |                     |

Поля вложенных элементов: [`MethodsGroups` (пользовательские группы)](#xml-methodsgroups-пользовательские-группы).

Структура [запроса](#xml-classmethodsgroupsuserget) и [ответа](#xml-methodsgroups-пользовательские-группы).

### `MethodAliasesGet`

Возвращает псевдонимы метода.

**Запрос**

```xml
<Request>
  <MethodAliasesGet SessionID="session-id" MethodID="method-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@MethodID`  | `string` | —        | `0..1`    | Идентификатор метода. |

**Успешный ответ**

```xml
<Response>
  <Aliases>
    <Alias
      Alias="text" Type="text" Properties="text" ClassID="class-id"
      Qualificator="text" Position="1"/>
  </Aliases>
</Response>
```

| XML     | Тип XML               | Тип Rust | Кратность | Назначение / формат |
| ------- | --------------------- | -------- | :-------: | ------------------- |
| `Alias` | [`Alias`](#xml-alias) | —        | `0..*`    |                     |

Поля вложенных элементов: [`Aliases`](#xml-aliases).

Структура [запроса](#xml-methodaliasesget) и [ответа](#xml-aliases).

### `MethodBegin`

Открывает контекст выполнения метода.

**Запрос**

```xml
<Request>
  <MethodBegin SessionID="session-id" MethodID="method-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |
| `@MethodID`  | `string` | `i64`     | `0..1`    | Идентификатор метода. |

**Успешный ответ**

```xml
<Response>
  <MethodFrame FrameID="text"/>
</Response>
```

| XML        | Тип XML  | Тип Rust      | Кратность | Назначение / формат |
| ---------- | -------- | ------------- | :-------: | ------------------- |
| `@FrameID` | `string` | `Option<i64>` | `0..1`    | Идентификатор формы (может отсутствовать). |

Структура [запроса](#xml-methodbegin) и [ответа](#xml-methodframe).

### `MethodBindingsCheck`

Проверяет привязки метода.

**Запрос**

```xml
<Request>
  <MethodBindingsCheck
    SessionID="session-id" MethodID="method-id" SubMethodKey="text" ClassID="class-id"
    ObjectID="object-id" OptimizedGridUpdates="true" RefillState="true" BindMode="text"
    ForUnderTop="true">
    <ControlsStates>
      <ControlState ID="text" Value="text">
        <GridEvents>
          <!-- варианты элемента: см. таблицу -->
        </GridEvents>
      </ControlState>
    </ControlsStates>
    <InPLPCallParameters>
      <PLPCallParameter>
        <SourcePLPCallItem><!-- структура: PLPCallItem --></SourcePLPCallItem>
        <TargetPLPCallItem><!-- структура: PLPCallItem --></TargetPLPCallItem>
      </PLPCallParameter>
    </InPLPCallParameters>
    <OutPLPCallParameters>
      <PLPCallParameter>
        <SourcePLPCallItem><!-- структура: PLPCallItem --></SourcePLPCallItem>
        <TargetPLPCallItem><!-- структура: PLPCallItem --></TargetPLPCallItem>
      </PLPCallParameter>
    </OutPLPCallParameters>
  </MethodBindingsCheck>
</Request>
```

| XML                                     | Тип XML                                     | Тип Rust | Кратность | Назначение / формат       |
| --------------------------------------- | ------------------------------------------- | -------- | :-------: | ------------------------- |
| `@SessionID`                            | `string`                                    | —        | `0..1`    | Идентификатор сессии.     |
| `@MethodID`                             | `string`                                    | —        | `0..1`    | Идентификатор метода.     |
| `@SubMethodKey`                         | `string`                                    | —        | `0..1`    | Ключ контекста подметода. |
| `@ClassID`                              | `string`                                    | —        | `0..1`    | Идентификатор класса.     |
| `@ObjectID`                             | `string`                                    | —        | `0..1`    | Идентификатор объекта.    |
| `@OptimizedGridUpdates`                 | `boolean` (формат зависит от сервера)       | —        | `0..1`    |                           |
| `ControlsStates`                        | [`ControlsStates`](#xml-controlsstates)     | —        | `0..1`    |                           |
| `ControlsStates/ControlState`           | [`ControlState`](#xml-controlstate)         | —        | `0..*`    |                           |
| `@RefillState`                          | `boolean` (формат зависит от сервера)       | —        | `0..1`    |                           |
| `@BindMode`                             | `string`                                    | —        | `0..1`    |                           |
| `@ForUnderTop`                          | `boolean` (формат зависит от сервера)       | —        | `0..1`    |                           |
| `InPLPCallParameters`                   | контейнер                                   | —        | `0..1`    |                           |
| `InPLPCallParameters/PLPCallParameter`  | [`PLPCallParameter`](#xml-plpcallparameter) | —        | `0..*`    |                           |
| `OutPLPCallParameters`                  | контейнер                                   | —        | `0..1`    |                           |
| `OutPLPCallParameters/PLPCallParameter` | [`PLPCallParameter`](#xml-plpcallparameter) | —        | `0..*`    |                           |

**Успешный ответ**

```xml
<Response>
  <BindingsCheck>
    <ControlsStates>
      <ControlState ID="text" Value="text">
        <GridEvents>
          <!-- варианты элемента: см. таблицу -->
        </GridEvents>
      </ControlState>
    </ControlsStates>
    <MethodParameterValue>
      <parameter><!-- структура: MethodParameter --></parameter>
      <value>value</value>
    </MethodParameterValue>
    <BindingsErrors>
      <BindingsError DrivenStatement="text" LeadingStatement="text" Relation="text"/>
    </BindingsErrors>
  </BindingsCheck>
</Response>
```

| XML                            | Тип XML                                             | Тип Rust | Кратность | Назначение / формат |
| ------------------------------ | --------------------------------------------------- | -------- | :-------: | ------------------- |
| `ControlsStates`               | [`ControlsStates`](#xml-controlsstates)             | —        | `0..1`    |                     |
| `ControlsStates/ControlState`  | [`ControlState`](#xml-controlstate)                 | —        | `0..*`    |                     |
| `MethodParameterValue`         | [`MethodParameterValue`](#xml-methodparametervalue) | —        | `0..*`    |                     |
| `BindingsErrors`               | контейнер                                           | —        | `0..1`    |                     |
| `BindingsErrors/BindingsError` | [`BindingsError`](#xml-bindingserror)               | —        | `0..*`    |                     |

Поля вложенных элементов: [`BindingsCheck`](#xml-bindingscheck).

Структура [запроса](#xml-methodbindingscheck) и [ответа](#xml-bindingscheck).

### `MethodClientScriptGet`

Возвращает клиентский скрипт метода.

**Запрос**

```xml
<Request>
  <MethodClientScriptGet SessionID="session-id" MethodID="method-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |
| `@MethodID`  | `string` | `i64`     | `0..1`    | Идентификатор метода. |

**Успешный ответ**

```xml
<Response>
  <ClientScript Text="text"/>
</Response>
```

| XML     | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Text` | `string` | `String` | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-methodclientscriptget) и [ответа](#xml-clientscript).

### `MethodGet`

Возвращает описание метода.

**Запрос**

```xml
<Request>
  <MethodGet
    SessionID="session-id" ClassID="class-id" MethodID="method-id"
    MethodShortName="text"/>
</Request>
```

| XML                | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID`       | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@ClassID`         | `string` | —        | `0..1`    | Идентификатор класса. |
| `@MethodID`        | `string` | —        | `0..1`    | Идентификатор метода. |
| `@MethodShortName` | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <Method
    ID="text" Name="text" ShortName="text" Type="text" FormClassID="text"
    Properties="text" ExtensionProperties="text" Destructor="text" ReportType="text"
    ReportTemplate="text" ScriptID="text" ResultClassID="text" UserDriven="text"
    Distance="1" GroupID="text" FormID="text" BodyWhere="text" SourceID="text"
    ExtensionID="text" CallableShortName="text"/>
</Response>
```

| XML                    | Тип XML  | Тип Rust         | Кратность | Назначение / формат                                                     |
| ---------------------- | -------- | ---------------- | :-------: | ----------------------------------------------------------------------- |
| `@ID`                  | `string` | `i64`            | `1`       | ID операции. Если значение не задано, передаётся пустая строка.         |
| `@Name`                | `string` | `String`         | `1`       | Полное наименование. Если значение не задано, передаётся пустая строка. |
| `@ShortName`           | `string` | `String`         | `1`       | Короткое имя. Если значение не задано, передаётся пустая строка.        |
| `@Type`                | `string` | `MethodType`     | `1`       | Тип операции. Если значение не задано, передаётся пустая строка.        |
| `@FormClassID`         | `string` | `String`         | `1`       | Если значение не задано, передаётся пустая строка.                      |
| `@Properties`          | `string` | `String`         | `0..1`    |                                                                         |
| `@ExtensionProperties` | `string` | —                | `0..1`    |                                                                         |
| `@Destructor`          | `string` | —                | `0..1`    |                                                                         |
| `@ReportType`          | `string` | `Option<String>` | `0..1`    |                                                                         |
| `@ReportTemplate`      | `string` | `Option<String>` | `0..1`    |                                                                         |
| `@ScriptID`            | `string` | `Option<String>` | `0..1`    |                                                                         |
| `@ResultClassID`       | `string` | `Option<String>` | `0..1`    | Короткое имя возвращаемого типа операцией.                              |
| `@UserDriven`          | `string` | `Option<u8>`     | `0..1`    |                                                                         |
| `@Distance`            | `int`    | `u8`             | `0..1`    |                                                                         |
| `@GroupID`             | `string` | —                | `0..1`    | Идентификатор группы.                                                   |
| `@FormID`              | `string` | `Option<i64>`    | `0..1`    |                                                                         |
| `@BodyWhere`           | `string` | —                | `0..1`    |                                                                         |
| `@SourceID`            | `string` | —                | `0..1`    |                                                                         |
| `@ExtensionID`         | `string` | —                | `0..1`    |                                                                         |
| `@CallableShortName`   | `string` | `String`         | `0..1`    |                                                                         |

Структура [запроса](#xml-methodget) и [ответа](#xml-method-описание-метода).

### `MethodCommentGet`

Возвращает комментарий к методу.

**Запрос**

```xml
<Request>
  <MethodCommentGet SessionID="session-id" MethodID="method-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@MethodID`  | `string` | —        | `0..1`    | Идентификатор метода. |

**Успешный ответ**

```xml
<Response>
  <Comment Text="text"/>
</Response>
```

| XML     | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Text` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-methodcommentget) и [ответа](#xml-comment-комментарий-к-методу).

### `MethodControlsGet`

Возвращает элементы управления метода.

**Запрос**

```xml
<Request>
  <MethodControlsGet SessionID="session-id" FormID="text"/>
</Request>
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |
| `@FormID`    | `string` | `i64`     | `0..1`    | Идентификатор формы. |

**Успешный ответ**

```xml
<Response>
  <Controls>
    <Control
      ID="text" MethodID="method-id" Qualifier="text" Control="text" Caption="text"
      ParentID="text" Top="1" Left="1" Height="1" Width="1" TabIndex="1" Position="1"
      Properties="text" ValidateName="text" ClassID="class-id" Depend="text"
      ViewClassID="text" ViewID="view-id" ViewAlias="text" Tips="text"/>
  </Controls>
</Response>
```

| XML       | Тип XML                   | Тип Rust       | Кратность | Назначение / формат |
| --------- | ------------------------- | -------------- | :-------: | ------------------- |
| `Control` | [`Control`](#xml-control) | `Vec<Control>` | `0..*`    | Массив элементов (может быть пустым). |

Поля вложенных элементов: [`Controls`](#xml-controls).

Структура [запроса](#xml-methodcontrolsget) и [ответа](#xml-controls).

### `MethodDefaultDestructorExecute`

Выполняет деструктор по умолчанию.

**Запрос**

```xml
<Request>
  <MethodDefaultDestructorExecute
    SessionID="session-id" MethodID="method-id" ObjectID="object-id"
    ClassID="class-id" DoCommit="true"/>
</Request>
```

| XML          | Тип XML                               | Тип Rust | Кратность | Назначение / формат    |
| ------------ | ------------------------------------- | -------- | :-------: | ---------------------- |
| `@SessionID` | `string`                              | —        | `0..1`    | Идентификатор сессии.  |
| `@MethodID`  | `string`                              | —        | `0..1`    | Идентификатор метода.  |
| `@ObjectID`  | `string`                              | —        | `0..1`    | Идентификатор объекта. |
| `@ClassID`   | `string`                              | —        | `0..1`    | Идентификатор класса.  |
| `@DoCommit`  | `boolean` (формат зависит от сервера) | —        | `0..1`    |                        |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Подтверждение выполнения.

Структура [запроса](#xml-methoddefaultdestructorexecute) и [ответа](xml-structures.md#xml-done).

### `MethodEnd`

Завершает контекст выполнения метода.

**Запрос**

```xml
<Request>
  <MethodEnd SessionID="session-id" FrameID="text" HoldSession="true"/>
</Request>
```

| XML            | Тип XML                               | Тип Rust  | Кратность | Назначение / формат                                 |
| -------------- | ------------------------------------- | --------- | :-------: | --------------------------------------------------- |
| `@SessionID`   | `string`                              | `&'a str` | `0..1`    | Идентификатор сессии.                               |
| `@FrameID`     | `string`                              | `i64`     | `0..1`    | Идентификатор контекста из ответа на `MethodBegin`. |
| `@HoldSession` | `boolean` (формат зависит от сервера) | —         | `0..1`    |                                                     |

**Успешный ответ**

```xml
<Response>
  <MethodFrame FrameID="text"/>
</Response>
```

| XML        | Тип XML  | Тип Rust      | Кратность | Назначение / формат |
| ---------- | -------- | ------------- | :-------: | ------------------- |
| `@FrameID` | `string` | `Option<i64>` | `0..1`    | Идентификатор формы (может отсутствовать). |

Структура [запроса](#xml-methodend) и [ответа](#xml-methodframe).

### `MethodExecute`

Выполняет метод.

**Запрос**

```xml
<Request>
  <MethodExecute
    SessionID="session-id" MethodID="method-id" SubMethodKey="text" ClassID="class-id"
    ObjectID="object-id" OptimizedGridUpdates="true" RefillState="true" DoCommit="true"
    RefreshInterfacePackage="true" FillOutParameters="true" AssignLobParameters="true"
    ResultValueAsObject="true">
    <ControlsStates>
      <ControlState ID="text" Value="text">
        <GridEvents>
          <!-- варианты элемента: см. таблицу -->
        </GridEvents>
      </ControlState>
    </ControlsStates>
    <PLPCallParameters>
      <PLPCallParameter>
        <SourcePLPCallItem><!-- структура: PLPCallItem --></SourcePLPCallItem>
        <TargetPLPCallItem><!-- структура: PLPCallItem --></TargetPLPCallItem>
      </PLPCallParameter>
    </PLPCallParameters>
  </MethodExecute>
</Request>
```

| XML                                  | Тип XML                                     | Тип Rust                    | Кратность | Назначение / формат       |
| ------------------------------------ | ------------------------------------------- | --------------------------- | :-------: | ------------------------- |
| `@SessionID`                         | `string`                                    | `&'a str`                   | `0..1`    | Идентификатор сессии.     |
| `@MethodID`                          | `string`                                    | `i64`                       | `0..1`    | Идентификатор метода.     |
| `@SubMethodKey`                      | `string`                                    | —                           | `0..1`    | Ключ контекста подметода. |
| `@ClassID`                           | `string`                                    | —                           | `0..1`    | Идентификатор класса.     |
| `@ObjectID`                          | `string`                                    | —                           | `0..1`    | Идентификатор объекта.    |
| `@OptimizedGridUpdates`              | `boolean` (формат зависит от сервера)       | `bool`                      | `0..1`    | Оптимизированные обновления грида. |
| `ControlsStates`                     | [`ControlsStates`](#xml-controlsstates)     | `Vec<ControlState<'a>>`     | `0..1`    | Состояния элементов формы. |
| `ControlsStates/ControlState`        | [`ControlState`](#xml-controlstate)         | `ControlState<'a>`          | `0..*`    |                           |
| `@RefillState`                       | `boolean` (формат зависит от сервера)       | —                           | `0..1`    |                           |
| `@DoCommit`                          | `boolean` (формат зависит от сервера)       | `bool`                      | `0..1`    | Флаг подтверждения транзакции. |
| `@RefreshInterfacePackage`           | `boolean` (формат зависит от сервера)       | —                           | `0..1`    |                           |
| `@FillOutParameters`                 | `boolean` (формат зависит от сервера)       | —                           | `0..1`    |                           |
| `@AssignLobParameters`               | `boolean` (формат зависит от сервера)       | —                           | `0..1`    |                           |
| `PLPCallParameters`                  | контейнер                                   | `Vec<PLPCallParameter<'a>>` | `0..1`    | Параметры PLP-вызовов (может быть один или несколько). |
| `PLPCallParameters/PLPCallParameter` | [`PLPCallParameter`](#xml-plpcallparameter) | `PLPCallParameter<'a>`      | `0..*`    |                           |
| `@ResultValueAsObject`               | `boolean` (формат зависит от сервера)       | —                           | `0..1`    |                           |

**Успешный ответ**

```xml
<Response>
  <Result Value="text">
    <ControlsStates>
      <ControlState ID="text" Value="text">
        <GridEvents>
          <!-- варианты элемента: см. таблицу -->
        </GridEvents>
      </ControlState>
    </ControlsStates>
    <MethodParameterValue>
      <parameter><!-- структура: MethodParameter --></parameter>
      <value>value</value>
    </MethodParameterValue>
  </Result>
</Response>
```

| XML                           | Тип XML                                             | Тип Rust                 | Кратность | Назначение / формат                                                                               |
| ----------------------------- | --------------------------------------------------- | ------------------------ | :-------: | ------------------------------------------------------------------------------------------------- |
| `ControlsStates`              | [`ControlsStates`](#xml-controlsstates)             | `Option<ControlsStates>` | `0..1`    | Состояния элементов (может быть один или несколько). |
| `ControlsStates/ControlState` | [`ControlState`](#xml-controlstate)                 | `Vec<ControlState>`      | `0..*`    |                                                                                                   |
| `MethodParameterValue`        | [`MethodParameterValue`](#xml-methodparametervalue) | —                        | `0..*`    |                                                                                                   |
| `@Value`                      | `string`                                            | `Option<String>`         | `1`       | Возвращаемое значение метода в строковом виде. Если значение не задано, передаётся пустая строка. |

Поля вложенных элементов: [`Result` (ответ на MethodExecute)](#xml-result-ответ-на-methodexecute).

Структура [запроса](#xml-methodexecute) и [ответа](#xml-result-ответ-на-methodexecute).

### `MethodGridStateChange`

Обновляет состояние таблицы метода.

**Запрос**

```xml
<Request>
  <MethodGridStateChange SessionID="session-id" MethodID="method-id" ControlID="text">
    <GridCommands>
      <GridCommand Command="text" Index="1" Count="1"/>
    </GridCommands>
  </MethodGridStateChange>
</Request>
```

| XML                        | Тип XML                           | Тип Rust | Кратность | Назначение / формат                |
| -------------------------- | --------------------------------- | -------- | :-------: | ---------------------------------- |
| `@SessionID`               | `string`                          | —        | `0..1`    | Идентификатор сессии.              |
| `@MethodID`                | `string`                          | —        | `0..1`    | Идентификатор метода.              |
| `@ControlID`               | `string`                          | —        | `0..1`    | Идентификатор элемента управления. |
| `GridCommands`             | контейнер                         | —        | `0..1`    |                                    |
| `GridCommands/GridCommand` | [`GridCommand`](#xml-gridcommand) | —        | `0..*`    |                                    |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Подтверждение выполнения.

Структура [запроса](#xml-methodgridstatechange) и [ответа](xml-structures.md#xml-done).

### `MethodPLPCallItemValueGet`

Возвращает значение элемента PLP-вызова.

**Запрос**

```xml
<Request>
  <MethodPLPCallItemValueGet SessionID="session-id">
    <PLPCallItem>
      <!-- варианты элемента: см. таблицу -->
    </PLPCallItem>
  </MethodPLPCallItemValueGet>
</Request>
```

| XML           | Тип XML                           | Тип Rust | Кратность | Назначение / формат   |
| ------------- | --------------------------------- | -------- | :-------: | --------------------- |
| `@SessionID`  | `string`                          | —        | `0..1`    | Идентификатор сессии. |
| `PLPCallItem` | [`PLPCallItem`](#xml-plpcallitem) | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <Result Value="text"/>
</Response>
```

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| -------- | -------- | -------- | :-------: | ------------------- |
| `@Value` | `string` | —        | `0..1`    |                     |

Структура [запроса](#xml-methodplpcallitemvalueget) и [ответа](#xml-result-ответ-на-methodplpcallitemvalueget).

### `MethodParametersGet`

Возвращает параметры метода.

**Запрос**

```xml
<Request>
  <MethodParametersGet SessionID="session-id" MethodID="method-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |
| `@MethodID`  | `string` | `i64`     | `0..1`    | Идентификатор метода. |

**Успешный ответ**

```xml
<Response>
  <MethodParameters>
    <MethodParameter
      ShortName="text" ClassID="class-id" Position="1" ReferenceType="text"
      Bindings="text" DefaultValue="text" ViewID="view-id" ViewClassID="text"
      ViewFilter="text" Direction="text"/>
  </MethodParameters>
</Response>
```

| XML               | Тип XML                                   | Тип Rust               | Кратность | Назначение / формат |
| ----------------- | ----------------------------------------- | ---------------------- | :-------: | ------------------- |
| `MethodParameter` | [`MethodParameter`](#xml-methodparameter) | `Vec<MethodParameter>` | `0..*`    | Массив параметров (может быть пустым). |

Поля вложенных элементов: [`MethodParameters`](#xml-methodparameters).

Структура [запроса](#xml-methodparametersget) и [ответа](#xml-methodparameters).

### `MethodPrintTemplateGet`

Возвращает шаблон печати метода.

**Запрос**

```xml
<Request>
  <MethodPrintTemplateGet SessionID="session-id" PrintMethodTemplateID="text"/>
</Request>
```

| XML                      | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID`             | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@PrintMethodTemplateID` | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <PrintMethodTemplate Text="text"/>
</Response>
```

| XML     | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Text` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-methodprinttemplateget) и [ответа](#xml-printmethodtemplate).

### `MethodQualificatorContainsReferenceCheck`

Проверяет наличие ссылки в квалификаторе.

**Запрос**

```xml
<Request>
  <MethodQualificatorContainsReferenceCheck
    SessionID="session-id" MethodID="method-id" ClassID="class-id" Qualificator="text"/>
</Request>
```

| XML             | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| --------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`    | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@MethodID`     | `string` | —        | `0..1`    | Идентификатор метода. |
| `@ClassID`      | `string` | —        | `0..1`    | Идентификатор класса. |
| `@Qualificator` | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <QualificatorReferenceInfo ClassID="class-id" DelimiterPosInQualificator="text"/>
</Response>
```

| XML                           | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ----------------------------- | -------- | -------- | :-------: | --------------------- |
| `@ClassID`                    | `string` | —        | `0..1`    | Идентификатор класса. |
| `@DelimiterPosInQualificator` | `string` | —        | `0..1`    |                       |

Структура [запроса](#xml-methodqualificatorcontainsreferencecheck) и [ответа](#xml-qualificatorreferenceinfo).

### `MethodQualificatorInfoGet`

Возвращает сведения о квалификаторе метода.

**Запрос**

```xml
<Request>
  <MethodQualificatorInfoGet
    SessionID="session-id" MethodID="method-id" ClassID="class-id" Qualificator="text"/>
</Request>
```

| XML             | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| --------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`    | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@MethodID`     | `string` | —        | `0..1`    | Идентификатор метода. |
| `@ClassID`      | `string` | —        | `0..1`    | Идентификатор класса. |
| `@Qualificator` | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <QualificatorInfo
    ClassID="class-id" BaseClassID="text" Name="text" TargetClassID="text"/>
</Response>
```

| XML              | Тип XML  | Тип Rust | Кратность | Назначение / формат            |
| ---------------- | -------- | -------- | :-------: | ------------------------------ |
| `@ClassID`       | `string` | —        | `0..1`    | Идентификатор класса.          |
| `@BaseClassID`   | `string` | —        | `0..1`    | Идентификатор базового класса. |
| `@Name`          | `string` | —        | `0..1`    |                                |
| `@TargetClassID` | `string` | —        | `0..1`    | Идентификатор целевого класса. |

Структура [запроса](#xml-methodqualificatorinfoget) и [ответа](#xml-qualificatorinfo).

### `MethodShortInfoGet`

Возвращает краткие сведения о методе.

**Запрос**

```xml
<Request>
  <MethodShortInfoGet
    SessionID="session-id" ClassID="class-id" MethodID="method-id"
    MethodShortName="text"/>
</Request>
```

| XML                | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID`       | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@ClassID`         | `string` | —        | `0..1`    | Идентификатор класса. |
| `@MethodID`        | `string` | —        | `0..1`    | Идентификатор метода. |
| `@MethodShortName` | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <MethodShortInfo ID="text" Name="text" ShortName="text"/>
</Response>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------------ | -------- | -------- | :-------: | -------------------------------------------------- |
| `@ID`        | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@Name`      | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@ShortName` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-methodshortinfoget) и [ответа](#xml-methodshortinfo).

### `MethodValidate`

Запускает проверку метода.

**Запрос**

```xml
<Request>
  <MethodValidate
    SessionID="session-id" MethodID="method-id" SubMethodKey="text" ClassID="class-id"
    ObjectID="object-id" OptimizedGridUpdates="true" RefillState="true" DoCommit="true"
    RefreshInterfacePackage="true" FillOutParameters="true" AssignLobParameters="true"
    GetDebugText="true" Type="text" Info="text">
    <ControlsStates>
      <ControlState ID="text" Value="text">
        <GridEvents>
          <!-- варианты элемента: см. таблицу -->
        </GridEvents>
      </ControlState>
    </ControlsStates>
    <PLPCallParameters>
      <PLPCallParameter>
        <SourcePLPCallItem><!-- структура: PLPCallItem --></SourcePLPCallItem>
        <TargetPLPCallItem><!-- структура: PLPCallItem --></TargetPLPCallItem>
      </PLPCallParameter>
    </PLPCallParameters>
    <OutPLPCallParameters>
      <PLPCallParameter>
        <SourcePLPCallItem><!-- структура: PLPCallItem --></SourcePLPCallItem>
        <TargetPLPCallItem><!-- структура: PLPCallItem --></TargetPLPCallItem>
      </PLPCallParameter>
    </OutPLPCallParameters>
  </MethodValidate>
</Request>
```

| XML                                     | Тип XML                                     | Тип Rust                    | Кратность | Назначение / формат       |
| --------------------------------------- | ------------------------------------------- | --------------------------- | :-------: | ------------------------- |
| `@SessionID`                            | `string`                                    | `&'a str`                   | `0..1`    | Идентификатор сессии.     |
| `@MethodID`                             | `string`                                    | `i64`                       | `0..1`    | Идентификатор метода.     |
| `@SubMethodKey`                         | `string`                                    | —                           | `0..1`    | Ключ контекста подметода. |
| `@ClassID`                              | `string`                                    | —                           | `0..1`    | Идентификатор класса.     |
| `@ObjectID`                             | `string`                                    | —                           | `0..1`    | Идентификатор объекта.    |
| `@OptimizedGridUpdates`                 | `boolean` (формат зависит от сервера)       | `bool`                      | `0..1`    | Оптимизированные обновления грида. |
| `ControlsStates`                        | [`ControlsStates`](#xml-controlsstates)     | `Vec<ControlState<'a>>`     | `0..1`    | Состояния элементов формы. |
| `ControlsStates/ControlState`           | [`ControlState`](#xml-controlstate)         | `ControlState<'a>`          | `0..*`    |                           |
| `@RefillState`                          | `boolean` (формат зависит от сервера)       | —                           | `0..1`    |                           |
| `@DoCommit`                             | `boolean` (формат зависит от сервера)       | `bool`                      | `0..1`    | Флаг подтверждения транзакции. |
| `@RefreshInterfacePackage`              | `boolean` (формат зависит от сервера)       | —                           | `0..1`    |                           |
| `@FillOutParameters`                    | `boolean` (формат зависит от сервера)       | —                           | `0..1`    |                           |
| `@AssignLobParameters`                  | `boolean` (формат зависит от сервера)       | —                           | `0..1`    |                           |
| `@GetDebugText`                         | `boolean` (формат зависит от сервера)       | `bool`                      | `0..1`    | Получать ли отладочный текст. |
| `@Type`                                 | `string`                                    | `ValidateType`              | `0..1`    | Тип события валидации. Клиент поддерживает `VALIDATE`. |
| `@Info`                                 | `string`                                    | `&'a str`                   | `0..1`    | Значение переменной `P_INFO`. |
| `PLPCallParameters`                     | контейнер                                   | `Vec<PLPCallParameter<'a>>` | `0..1`    | Параметры PLP-вызовов. |
| `PLPCallParameters/PLPCallParameter`    | [`PLPCallParameter`](#xml-plpcallparameter) | `PLPCallParameter<'a>`      | `0..*`    |                           |
| `OutPLPCallParameters`                  | контейнер                                   | —                           | `0..1`    |                           |
| `OutPLPCallParameters/PLPCallParameter` | [`PLPCallParameter`](#xml-plpcallparameter) | —                           | `0..*`    |                           |

**Успешный ответ**

```xml
<Response>
  <Validate Info="text" DebugText="text" ObjectID="object-id">
    <ControlsStates>
      <ControlState ID="text" Value="text">
        <GridEvents>
          <!-- варианты элемента: см. таблицу -->
        </GridEvents>
      </ControlState>
    </ControlsStates>
    <MethodParameterValue>
      <parameter><!-- структура: MethodParameter --></parameter>
      <value>value</value>
    </MethodParameterValue>
  </Validate>
</Response>
```

| XML                           | Тип XML                                             | Тип Rust                 | Кратность | Назначение / формат    |
| ----------------------------- | --------------------------------------------------- | ------------------------ | :-------: | ---------------------- |
| `ControlsStates`              | [`ControlsStates`](#xml-controlsstates)             | `Option<ControlsStates>` | `0..1`    | Состояния элементов (может быть один или несколько). |
| `ControlsStates/ControlState` | [`ControlState`](#xml-controlstate)                 | `Vec<ControlState>`      | `0..*`    |                        |
| `MethodParameterValue`        | [`MethodParameterValue`](#xml-methodparametervalue) | —                        | `0..*`    |                        |
| `@Info`                       | `string`                                            | —                        | `0..1`    |                        |
| `@DebugText`                  | `string`                                            | `Option<String>`         | `0..1`    | Отладочный текст. |
| `@ObjectID`                   | `string`                                            | `Option<i64>`            | `0..1`    | Идентификатор объекта. |

Поля вложенных элементов: [`Validate`](#xml-validate).

Структура [запроса](#xml-methodvalidate) и [ответа](#xml-validate).

### `MethodValidateDefault`

Запускает проверку метода по умолчанию.

**Запрос**

```xml
<Request>
  <MethodValidateDefault
    SessionID="session-id" MethodID="method-id" SubMethodKey="text" ClassID="class-id"
    ObjectID="object-id" OptimizedGridUpdates="true" DoCommit="true" Info="text"
    DebugLevel="text" IsCalledFromAnotherMethod="true" ReadOnly="true"
    LockObjectClassID="text" GetDebugText="true"/>
</Request>
```

| XML                          | Тип XML                               | Тип Rust          | Кратность | Назначение / формат       |
| ---------------------------- | ------------------------------------- | ----------------- | :-------: | ------------------------- |
| `@SessionID`                 | `string`                              | `&'a str`         | `0..1`    | Идентификатор сессии.     |
| `@MethodID`                  | `string`                              | `i64`             | `0..1`    | Идентификатор метода.     |
| `@SubMethodKey`              | `string`                              | —                 | `0..1`    | Ключ контекста подметода. |
| `@ClassID`                   | `string`                              | `&'a str`         | `0..1`    | Идентификатор класса.     |
| `@ObjectID`                  | `string`                              | `&'a [i64]`       | `0..1`    | Идентификатор объекта.    |
| `@OptimizedGridUpdates`      | `boolean` (формат зависит от сервера) | `bool`            | `0..1`    | Оптимизированные обновления грида. |
| `@DoCommit`                  | `boolean` (формат зависит от сервера) | `bool`            | `0..1`    | Флаг подтверждения транзакции. |
| `@Info`                      | `string`                              | `&'a str`         | `0..1`    | Значение переменной `P_INFO`. |
| `@DebugLevel`                | `string`                              | `u8`              | `0..1`    | Уровень отладки. |
| `@IsCalledFromAnotherMethod` | `boolean` (формат зависит от сервера) | `bool`            | `0..1`    | Вызывается ли операция из другой операции. |
| `@ReadOnly`                  | `boolean` (формат зависит от сервера) | `bool`            | `0..1`    | Флаг только для чтения. |
| `@LockObjectClassID`         | `string`                              | `Option<&'a str>` | `0..1`    | Идентификатор ТБП для блокировки. |
| `@GetDebugText`              | `boolean` (формат зависит от сервера) | `bool`            | `0..1`    | Получать ли отладочный текст. |

**Успешный ответ**

```xml
<Response>
  <Validate Info="text" DebugText="text" ObjectID="object-id">
    <ControlsStates>
      <ControlState ID="text" Value="text">
        <GridEvents>
          <!-- варианты элемента: см. таблицу -->
        </GridEvents>
      </ControlState>
    </ControlsStates>
    <MethodParameterValue>
      <parameter><!-- структура: MethodParameter --></parameter>
      <value>value</value>
    </MethodParameterValue>
  </Validate>
</Response>
```

| XML                           | Тип XML                                             | Тип Rust                 | Кратность | Назначение / формат    |
| ----------------------------- | --------------------------------------------------- | ------------------------ | :-------: | ---------------------- |
| `ControlsStates`              | [`ControlsStates`](#xml-controlsstates)             | `Option<ControlsStates>` | `0..1`    | Состояния элементов (может быть один или несколько). |
| `ControlsStates/ControlState` | [`ControlState`](#xml-controlstate)                 | `Vec<ControlState>`      | `0..*`    |                        |
| `MethodParameterValue`        | [`MethodParameterValue`](#xml-methodparametervalue) | —                        | `0..*`    |                        |
| `@Info`                       | `string`                                            | —                        | `0..1`    |                        |
| `@DebugText`                  | `string`                                            | `Option<String>`         | `0..1`    | Отладочный текст. |
| `@ObjectID`                   | `string`                                            | `Option<i64>`            | `0..1`    | Идентификатор объекта. |

Поля вложенных элементов: [`Validate`](#xml-validate).

Структура [запроса](#xml-methodvalidatedefault) и [ответа](#xml-validate).

### `MethodVariablesGet`

Возвращает переменные метода.

**Запрос**

```xml
<Request>
  <MethodVariablesGet SessionID="session-id" MethodID="method-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |
| `@MethodID`  | `string` | `i64`     | `0..1`    | Идентификатор метода. |

**Успешный ответ**

```xml
<Response>
  <MethodVariables>
    <MethodVariable
      ShortName="text" ClassID="class-id" Position="1" ReferenceType="text"
      Bindings="text" DefaultValue="text" ViewID="view-id" ViewClassID="text"
      ViewFilter="text" Direction="text"/>
  </MethodVariables>
</Response>
```

| XML              | Тип XML                                 | Тип Rust              | Кратность | Назначение / формат |
| ---------------- | --------------------------------------- | --------------------- | :-------: | ------------------- |
| `MethodVariable` | [`MethodVariable`](#xml-methodvariable) | `Vec<MethodVariable>` | `0..*`    | Массив переменных (может быть пустым). |

Поля вложенных элементов: [`MethodVariables`](#xml-methodvariables).

Структура [запроса](#xml-methodvariablesget) и [ответа](#xml-methodvariables).

### `SavePointDelete`

Удаляет точку сохранения.

**Запрос**

```xml
<Request>
  <SavePointDelete SessionID="session-id" SavePoint="1"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@SavePoint` | `int`    | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Структура [запроса](#xml-savepointdelete) и [ответа](xml-structures.md#xml-done).

### `SavePointRollback`

Откатывает изменения до точки сохранения.

**Запрос**

```xml
<Request>
  <SavePointRollback SessionID="session-id" SavePoint="1"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@SavePoint` | `int`    | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Структура [запроса](#xml-savepointrollback) и [ответа](xml-structures.md#xml-done).

### `SavePointSet`

Создаёт точку сохранения.

**Запрос**

```xml
<Request>
  <SavePointSet SessionID="session-id"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

**Успешный ответ**

```xml
<Response>
  <SavePoint Value="1"/>
</Response>
```

| XML      | Тип XML | Тип Rust | Кратность | Назначение / формат |
| -------- | ------- | -------- | :-------: | ------------------- |
| `@Value` | `int`   | —        | `0..1`    |                     |

Структура [запроса](#xml-savepointset) и [ответа](#xml-savepoint).

### `SubMethodBegin`

Открывает контекст подметода.

**Запрос**

```xml
<Request>
  <SubMethodBegin SessionID="session-id" MethodID="method-id" SubMethodID="text"/>
</Request>
```

| XML            | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| -------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`   | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@MethodID`    | `string` | —        | `0..1`    | Идентификатор метода. |
| `@SubMethodID` | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <SubMethodFrame SubMethodKey="text"/>
</Response>
```

| XML             | Тип XML  | Тип Rust | Кратность | Назначение / формат       |
| --------------- | -------- | -------- | :-------: | ------------------------- |
| `@SubMethodKey` | `string` | —        | `0..1`    | Ключ контекста подметода. |

Структура [запроса](#xml-submethodbegin) и [ответа](#xml-submethodframe).

### `SubMethodEnd`

Завершает контекст подметода.

**Запрос**

```xml
<Request>
  <SubMethodEnd SessionID="session-id" MethodID="method-id" SubMethodKey="text"/>
</Request>
```

| XML             | Тип XML  | Тип Rust | Кратность | Назначение / формат       |
| --------------- | -------- | -------- | :-------: | ------------------------- |
| `@SessionID`    | `string` | —        | `0..1`    | Идентификатор сессии.     |
| `@MethodID`     | `string` | —        | `0..1`    | Идентификатор метода.     |
| `@SubMethodKey` | `string` | —        | `0..1`    | Ключ контекста подметода. |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Подтверждение выполнения.

Структура [запроса](#xml-submethodend) и [ответа](xml-structures.md#xml-done).

## XML-структуры

<a name="xml-bindingserror"></a>

### `BindingsError`

```xml
<BindingsError DrivenStatement="text" LeadingStatement="text" Relation="text"/>
```

Отдельного типа в библиотеке нет.

| XML                 | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------------------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@DrivenStatement`  | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@LeadingStatement` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@Relation`         | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-changesrollback"></a>

### `ChangesRollback`

```xml
<ChangesRollback SessionID="session-id" UnlockObjects="true"/>
```

Откатывает изменения.

Отдельного типа в библиотеке нет.

| XML              | Тип XML                               | Тип Rust | Кратность | Назначение / формат   |
| ---------------- | ------------------------------------- | -------- | :-------: | --------------------- |
| `@SessionID`     | `string`                              | —        | `0..1`    | Идентификатор сессии. |
| `@UnlockObjects` | `boolean` (формат зависит от сервера) | —        | `0..1`    |                       |

<a name="xml-classmethodsget"></a>

### `ClassMethodsGet`

```xml
<ClassMethodsGet SessionID="session-id" ClassID="class-id" WithGroups="true"/>
```

Возвращает методы класса.

Rust: [`requests::ClassMethodsGet`](../../src/requests.rs). Запрос операций ТБП.

```rust
pub struct ClassMethodsGet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  #[serde(rename = "@ClassID")]
  pub class_id: &'a str,
}
```

| XML           | Тип XML                               | Тип Rust  | Кратность | Назначение / формат   |
| ------------- | ------------------------------------- | --------- | :-------: | --------------------- |
| `@SessionID`  | `string`                              | `&'a str` | `0..1`    | Идентификатор сессии. |
| `@ClassID`    | `string`                              | `&'a str` | `0..1`    | Короткое имя класса.  |
| `@WithGroups` | `boolean` (формат зависит от сервера) | —         | `0..1`    |                       |

<a name="xml-classmethodsgroupsystemmembersget"></a>

### `ClassMethodsGroupSystemMembersGet`

```xml
<ClassMethodsGroupSystemMembersGet SessionID="session-id" GroupID="text"/>
```

Возвращает методы системной группы.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@GroupID`   | `string` | —        | `0..1`    | Идентификатор группы. |

<a name="xml-methodgroupmembers"></a>

### `MethodGroupMembers`

```xml
<MethodGroupMembers>
  <MethodInfo><!-- структура: MethodInfo --></MethodInfo>
</MethodGroupMembers>
```

Отдельного типа в библиотеке нет.

| XML          | Тип XML                         | Тип Rust | Кратность | Назначение / формат |
| ------------ | ------------------------------- | -------- | :-------: | ------------------- |
| `MethodInfo` | [`MethodInfo`](#xml-methodinfo) | —        | `0..*`    |                     |

<a name="xml-classmethodsgroupuseradd"></a>

### `ClassMethodsGroupUserAdd`

```xml
<ClassMethodsGroupUserAdd SessionID="session-id" ClassID="class-id" Name="text"/>
```

Создаёт пользовательскую группу методов.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@ClassID`   | `string` | —        | `0..1`    | Идентификатор класса. |
| `@Name`      | `string` | —        | `0..1`    |                       |

<a name="xml-methodsgroupuser"></a>

### `MethodsGroupUser`

```xml
<MethodsGroupUser ID="text"/>
```

Отдельного типа в библиотеке нет.

| XML   | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ----- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@ID` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-classmethodsgroupuserdelete"></a>

### `ClassMethodsGroupUserDelete`

```xml
<ClassMethodsGroupUserDelete SessionID="session-id" ID="text"/>
```

Удаляет пользовательскую группу методов.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@ID`        | `string` | —        | `0..1`    |                       |

<a name="xml-classmethodsgroupusermemberadd"></a>

### `ClassMethodsGroupUserMemberAdd`

```xml
<ClassMethodsGroupUserMemberAdd
  SessionID="session-id" GroupID="text" MethodID="method-id"/>
```

Добавляет метод в пользовательскую группу.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@GroupID`   | `string` | —        | `0..1`    | Идентификатор группы. |
| `@MethodID`  | `string` | —        | `0..1`    | Идентификатор метода. |

<a name="xml-classmethodsgroupusermemberdelete"></a>

### `ClassMethodsGroupUserMemberDelete`

```xml
<ClassMethodsGroupUserMemberDelete
  SessionID="session-id" GroupID="text" MethodID="method-id"/>
```

Убирает метод из пользовательской группы.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@GroupID`   | `string` | —        | `0..1`    | Идентификатор группы. |
| `@MethodID`  | `string` | —        | `0..1`    | Идентификатор метода. |

<a name="xml-classmethodsgroupuserupdate"></a>

### `ClassMethodsGroupUserUpdate`

```xml
<ClassMethodsGroupUserUpdate SessionID="session-id" ID="text" Name="text"/>
```

Обновляет пользовательскую группу методов.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@ID`        | `string` | —        | `0..1`    |                       |
| `@Name`      | `string` | —        | `0..1`    |                       |

<a name="xml-classmethodsgroupssystemget"></a>

### `ClassMethodsGroupsSystemGet`

```xml
<ClassMethodsGroupsSystemGet SessionID="session-id" ClassID="class-id"/>
```

Возвращает системные группы методов класса.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@ClassID`   | `string` | —        | `0..1`    | Идентификатор класса. |

<a name="xml-methodsgroups-системные-группы"></a>

### `MethodsGroups` (системные группы)

```xml
<MethodsGroups>
  <MethodsGroup><!-- структура: MethodsGroup --></MethodsGroup>
</MethodsGroups>
```

Отдельного типа в библиотеке нет.

| XML            | Тип XML                             | Тип Rust | Кратность | Назначение / формат |
| -------------- | ----------------------------------- | -------- | :-------: | ------------------- |
| `MethodsGroup` | [`MethodsGroup`](#xml-methodsgroup) | —        | `0..*`    |                     |

<a name="xml-classmethodsgroupsuserget"></a>

### `ClassMethodsGroupsUserGet`

```xml
<ClassMethodsGroupsUserGet SessionID="session-id" ClassID="class-id"/>
```

Возвращает пользовательские группы методов класса.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@ClassID`   | `string` | —        | `0..1`    | Идентификатор класса. |

<a name="xml-methodsgroups-пользовательские-группы"></a>

### `MethodsGroups` (пользовательские группы)

```xml
<MethodsGroups>
  <MethodsGroup><!-- структура: MethodsGroup --></MethodsGroup>
</MethodsGroups>
```

Отдельного типа в библиотеке нет.

| XML            | Тип XML                             | Тип Rust | Кратность | Назначение / формат |
| -------------- | ----------------------------------- | -------- | :-------: | ------------------- |
| `MethodsGroup` | [`MethodsGroup`](#xml-methodsgroup) | —        | `0..*`    |                     |

<a name="xml-methods-методы-класса"></a>

### `Methods` (методы класса)

```xml
<Methods>
  <Method><!-- структура: Method (описание метода) --></Method>
</Methods>
```

Rust: [`responses::Methods`](../../src/responses.rs). Список операций.

```rust
pub struct Methods {
  #[serde(default, rename = "$value")]
  pub body: Vec<Method>,
}
```

| XML      | Тип XML                                                   | Тип Rust      | Кратность | Назначение / формат |
| -------- | --------------------------------------------------------- | ------------- | :-------: | ------------------- |
| `Method` | [`Method` (описание метода)](#xml-method-описание-метода) | `Vec<Method>` | `0..*`    | Массив операций (может быть пустым). |

<a name="xml-control"></a>

### `Control`

```xml
<Control
  ID="text" MethodID="method-id" Qualifier="text" Control="text" Caption="text"
  ParentID="text" Top="1" Left="1" Height="1" Width="1" TabIndex="1" Position="1"
  Properties="text" ValidateName="text" ClassID="class-id" Depend="text"
  ViewClassID="text" ViewID="view-id" ViewAlias="text" Tips="text"/>
```

Rust: [`responses::Control`](../../src/responses.rs). Описание элемента формы.

```rust
pub struct Control {
  #[serde(rename = "@ID")]
  pub id: i64,

  #[serde(rename = "@MethodID")]
  pub method_id: i64,

  #[serde(rename = "@Qualifier")]
  pub qualifier: String,

  #[serde(rename = "@Control")]
  pub control: ControlType,

  #[serde(rename = "@Caption")]
  pub caption: String,

  #[serde(rename = "@Top")]
  pub top: i32,

  #[serde(rename = "@Left")]
  pub left: i32,

  #[serde(rename = "@Height")]
  pub height: u32,

  #[serde(rename = "@Width")]
  pub width: u32,

  #[serde(rename = "@TabIndex")]
  pub tab_index: i32,

  #[serde(rename = "@Position")]
  pub position: u32,

  #[serde(rename = "@ValidateName")]
  pub validate_name: String,

  #[serde(rename = "@ParentID")]
  pub parent_id: String,

  #[serde(rename = "@ClassID", default, skip_serializing_if = "Option::is_none")]
  pub class_id: Option<String>,

  #[serde(rename = "@Depend", default, skip_serializing_if = "Option::is_none")]
  pub depend: Option<i64>,

  #[serde(rename = "@Properties", default, skip_serializing_if = "Option::is_none")]
  pub properties: Option<String>,

  #[serde(rename = "@Tips", default, skip_serializing_if = "Option::is_none")]
  pub tips: Option<String>,
}
```

| XML             | Тип XML  | Тип Rust         | Кратность | Назначение / формат                                                                                                                       |
| --------------- | -------- | ---------------- | :-------: | ----------------------------------------------------------------------------------------------------------------------------------------- |
| `@ID`           | `string` | `i64`            | `1`       | Идентификатор элемента. Если значение не задано, передаётся пустая строка.                                                                |
| `@MethodID`     | `string` | `i64`            | `1`       | Идентификатор метода. Если значение не задано, передаётся пустая строка.                                                                  |
| `@Qualifier`    | `string` | `String`         | `1`       | Квалификатор. Если значение не задано, передаётся пустая строка.                                                                          |
| `@Control`      | `string` | `ControlType`    | `1`       | Тип элемента формы. Например, текстовое поле или кнопка. Если значение не задано, передаётся пустая строка.                               |
| `@Caption`      | `string` | `String`         | `1`       | Заголовок. Если значение не задано, передаётся пустая строка.                                                                             |
| `@ParentID`     | `string` | `String`         | `1`       | Идентификатор родительского элемента. Это число, но иногда приходит как `ParentID=""`. Если значение не задано, передаётся пустая строка. |
| `@Top`          | `int`    | `i32`            | `1`       | Количество пикселей отступа от верхнего края формы.                                                                                       |
| `@Left`         | `int`    | `i32`            | `1`       | Количество пикселей отступа от левого края формы.                                                                                         |
| `@Height`       | `int`    | `u32`            | `1`       | Высота элемента в пикселях.                                                                                                               |
| `@Width`        | `int`    | `u32`            | `1`       | Ширина элемента в пикселях.                                                                                                               |
| `@TabIndex`     | `int`    | `i32`            | `1`       | Индекс табуляции.                                                                                                                         |
| `@Position`     | `int`    | `u32`            | `1`       | Позиция.                                                                                                                                  |
| `@Properties`   | `string` | `Option<String>` | `0..1`    | Свойства.                                                                                                                                 |
| `@ValidateName` | `string` | `String`         | `0..1`    | Имя для валидации.                                                                                                                        |
| `@ClassID`      | `string` | `Option<String>` | `0..1`    | Идентификатор класса.                                                                                                                     |
| `@Depend`       | `string` | `Option<i64>`    | `0..1`    | Зависимость.                                                                                                                              |
| `@ViewClassID`  | `string` | —                | `0..1`    |                                                                                                                                           |
| `@ViewID`       | `string` | —                | `0..1`    | Идентификатор представления.                                                                                                              |
| `@ViewAlias`    | `string` | —                | `0..1`    |                                                                                                                                           |
| `@Tips`         | `string` | `Option<String>` | `0..1`    | Подсказка.                                                                                                                                |

<a name="xml-controlstate"></a>

### `ControlState`

```xml
<ControlState ID="text" Value="text">
  <GridEvents>
    <!-- варианты элемента: см. таблицу -->
  </GridEvents>
</ControlState>
```

Rust: [`requests::ControlState`](../../src/requests.rs). Состояние элемента управления на форме.

```rust
pub struct ControlState<'a> {
  #[serde(rename = "@ID")]
  pub id: i64,
  #[serde(rename = "@Value")]
  pub value: &'a str,
}
```

Rust: [`responses::ControlState`](../../src/responses.rs). Состояние элемента на форме.

```rust
pub struct ControlState {
  #[serde(rename = "@ID")]
  pub id: i64,
  #[serde(rename = "@Value")]
  pub value: String,
}
```

| XML                     | Тип XML                                                                         | Тип Rust                             | Кратность | Назначение / формат                                |
| ----------------------- | ------------------------------------------------------------------------------- | ------------------------------------ | :-------: | -------------------------------------------------- |
| `@ID`                   | `string`                                                                        | `i64`                                | `1`       | Если значение не задано, передаётся пустая строка. |
| `@Value`                | `string`                                                                        | `&'a str` (запрос); `String` (ответ) | `0..1`    | Значение элемента. |
| `GridEvents`            | контейнер                                                                       | —                                    | `0..1`    |                                                    |
| `GridEvents/(варианты)` | `<RowDelete>` [`RowDelete`](#xml-rowdelete), `<RowSet>` [`RowSet`](#xml-rowset) | —                                    | `0..*`    |                                                    |

<a name="xml-cell"></a>

### `Cell`

```xml
<Cell ControlID="text" Value="text"/>
```

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат                                                                   |
| ------------ | -------- | -------- | :-------: | ------------------------------------------------------------------------------------- |
| `@ControlID` | `string` | —        | `1`       | Идентификатор элемента управления. Если значение не задано, передаётся пустая строка. |
| `@Value`     | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка.                                    |

<a name="xml-gridcommand"></a>

### `GridCommand`

```xml
<GridCommand Command="text" Index="1" Count="1"/>
```

Отдельного типа в библиотеке нет.

| XML        | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| ---------- | -------- | -------- | :-------: | ------------------- |
| `@Command` | `string` | —        | `0..1`    |                     |
| `@Index`   | `long`   | —        | `0..1`    |                     |
| `@Count`   | `int`    | —        | `1`       |                     |

<a name="xml-rowdelete"></a>

### `RowDelete`

```xml
<RowDelete Index="1"/>
```

Отдельного типа в библиотеке нет.

| XML      | Тип XML | Тип Rust | Кратность | Назначение / формат |
| -------- | ------- | -------- | :-------: | ------------------- |
| `@Index` | `long`  | —        | `1`       |                     |

<a name="xml-rowset"></a>

### `RowSet`

```xml
<RowSet Index="1">
  <Cell><!-- структура: Cell --></Cell>
</RowSet>
```

Отдельного типа в библиотеке нет.

| XML      | Тип XML             | Тип Rust | Кратность | Назначение / формат |
| -------- | ------------------- | -------- | :-------: | ------------------- |
| `@Index` | `long`              | —        | `1`       |                     |
| `Cell`   | [`Cell`](#xml-cell) | —        | `0..*`    |                     |

<a name="xml-method-описание-метода"></a>

### `Method` (описание метода)

```xml
<Method
  ID="text" Name="text" ShortName="text" Type="text" FormClassID="text"
  Properties="text" ExtensionProperties="text" Destructor="text" ReportType="text"
  ReportTemplate="text" ScriptID="text" ResultClassID="text" UserDriven="text"
  Distance="1" GroupID="text" FormID="text" BodyWhere="text" SourceID="text"
  ExtensionID="text" CallableShortName="text"/>
```

Описание метода.

Rust: [`responses::Method`](../../src/responses.rs). Структура операции.

```rust
pub struct Method {
  #[serde(rename = "@ID")]
  pub id: i64,

  #[serde(rename = "@Name")]
  pub name: String,

  #[serde(rename = "@ShortName")]
  pub short_name: String,

  #[serde(rename = "@Type")]
  pub r#type: MethodType,

  #[serde(rename = "@FormClassID")]
  pub form_class_id: String,
  #[serde(rename = "@Properties")]
  pub properties: String,
  #[serde(rename = "@Distance")]
  pub distance: u8,
  #[serde(rename = "@CallableShortName")]
  pub callable_short_name: String,

  #[serde(rename = "@ScriptID", default, skip_serializing_if = "Option::is_none")]
  pub script_id: Option<String>,

  #[serde(rename = "@ResultClassID", default, skip_serializing_if = "Option::is_none")]
  pub result_class_id: Option<String>,

  #[serde(rename = "@UserDriven", default, skip_serializing_if = "Option::is_none")]
  pub user_driven: Option<u8>,
  #[serde(rename = "@FormID", default, skip_serializing_if = "Option::is_none")]
  pub form_id: Option<i64>,
  #[serde(rename = "@ReportType", default, skip_serializing_if = "Option::is_none")]
  pub report_type: Option<String>,
  #[serde(rename = "@ReportTemplate", default, skip_serializing_if = "Option::is_none")]
  pub report_template: Option<String>,
}
```

| XML                    | Тип XML  | Тип Rust         | Кратность | Назначение / формат                                                     |
| ---------------------- | -------- | ---------------- | :-------: | ----------------------------------------------------------------------- |
| `@ID`                  | `string` | `i64`            | `1`       | ID операции. Если значение не задано, передаётся пустая строка.         |
| `@Name`                | `string` | `String`         | `1`       | Полное наименование. Если значение не задано, передаётся пустая строка. |
| `@ShortName`           | `string` | `String`         | `1`       | Короткое имя. Если значение не задано, передаётся пустая строка.        |
| `@Type`                | `string` | `MethodType`     | `1`       | Тип операции. Если значение не задано, передаётся пустая строка.        |
| `@FormClassID`         | `string` | `String`         | `1`       | Если значение не задано, передаётся пустая строка.                      |
| `@Properties`          | `string` | `String`         | `0..1`    | Свойства. |
| `@ExtensionProperties` | `string` | —                | `0..1`    |                                                                         |
| `@Destructor`          | `string` | —                | `0..1`    |                                                                         |
| `@ReportType`          | `string` | `Option<String>` | `0..1`    | Тип отчёта. |
| `@ReportTemplate`      | `string` | `Option<String>` | `0..1`    | Шаблон отчёта. |
| `@ScriptID`            | `string` | `Option<String>` | `0..1`    | Идентификатор клиент-скрипта. |
| `@ResultClassID`       | `string` | `Option<String>` | `0..1`    | Короткое имя возвращаемого типа операцией.                              |
| `@UserDriven`          | `string` | `Option<u8>`     | `0..1`    | Вызывается пользователем. |
| `@Distance`            | `int`    | `u8`             | `0..1`    |                                                                         |
| `@GroupID`             | `string` | —                | `0..1`    | Идентификатор группы.                                                   |
| `@FormID`              | `string` | `Option<i64>`    | `0..1`    | Идентификатор формы. |
| `@BodyWhere`           | `string` | —                | `0..1`    |                                                                         |
| `@SourceID`            | `string` | —                | `0..1`    |                                                                         |
| `@ExtensionID`         | `string` | —                | `0..1`    |                                                                         |
| `@CallableShortName`   | `string` | `String`         | `0..1`    | Короткое имя вызываемого объекта. |

<a name="xml-methodaliasesget"></a>

### `MethodAliasesGet`

```xml
<MethodAliasesGet SessionID="session-id" MethodID="method-id"/>
```

Возвращает псевдонимы метода.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@MethodID`  | `string` | —        | `0..1`    | Идентификатор метода. |

<a name="xml-aliases"></a>

### `Aliases`

```xml
<Aliases>
  <Alias><!-- структура: Alias --></Alias>
</Aliases>
```

Отдельного типа в библиотеке нет.

| XML     | Тип XML               | Тип Rust | Кратность | Назначение / формат |
| ------- | --------------------- | -------- | :-------: | ------------------- |
| `Alias` | [`Alias`](#xml-alias) | —        | `0..*`    |                     |

<a name="xml-alias"></a>

### `Alias`

```xml
<Alias
  Alias="text" Type="text" Properties="text" ClassID="class-id" Qualificator="text"
  Position="1"/>
```

Отдельного типа в библиотеке нет.

| XML             | Тип XML  | Тип Rust | Кратность | Назначение / формат                                                      |
| --------------- | -------- | -------- | :-------: | ------------------------------------------------------------------------ |
| `@Alias`        | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка.                       |
| `@Type`         | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка.                       |
| `@Properties`   | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка.                       |
| `@ClassID`      | `string` | —        | `1`       | Идентификатор класса. Если значение не задано, передаётся пустая строка. |
| `@Qualificator` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка.                       |
| `@Position`     | `int`    | —        | `1`       |                                                                          |

<a name="xml-methodbegin"></a>

### `MethodBegin`

```xml
<MethodBegin SessionID="session-id" MethodID="method-id"/>
```

Открывает контекст выполнения метода.

Rust: [`requests::MethodBegin`](../../src/requests.rs). Запрос на открытие формы операции.

```rust
pub struct MethodBegin<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  #[serde(rename = "@MethodID")]
  pub method_id: i64,
}
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |
| `@MethodID`  | `string` | `i64`     | `0..1`    | Идентификатор метода. |

<a name="xml-methodbindingscheck"></a>

### `MethodBindingsCheck`

```xml
<MethodBindingsCheck
  SessionID="session-id" MethodID="method-id" SubMethodKey="text" ClassID="class-id"
  ObjectID="object-id" OptimizedGridUpdates="true" RefillState="true" BindMode="text"
  ForUnderTop="true">
  <ControlsStates>
    <ControlState><!-- структура: ControlState --></ControlState>
  </ControlsStates>
  <InPLPCallParameters>
    <PLPCallParameter><!-- структура: PLPCallParameter --></PLPCallParameter>
  </InPLPCallParameters>
  <OutPLPCallParameters>
    <PLPCallParameter><!-- структура: PLPCallParameter --></PLPCallParameter>
  </OutPLPCallParameters>
</MethodBindingsCheck>
```

Проверяет привязки метода.

Отдельного типа в библиотеке нет.

| XML                                     | Тип XML                                     | Тип Rust | Кратность | Назначение / формат       |
| --------------------------------------- | ------------------------------------------- | -------- | :-------: | ------------------------- |
| `@SessionID`                            | `string`                                    | —        | `0..1`    | Идентификатор сессии.     |
| `@MethodID`                             | `string`                                    | —        | `0..1`    | Идентификатор метода.     |
| `@SubMethodKey`                         | `string`                                    | —        | `0..1`    | Ключ контекста подметода. |
| `@ClassID`                              | `string`                                    | —        | `0..1`    | Идентификатор класса.     |
| `@ObjectID`                             | `string`                                    | —        | `0..1`    | Идентификатор объекта.    |
| `@OptimizedGridUpdates`                 | `boolean` (формат зависит от сервера)       | —        | `0..1`    |                           |
| `ControlsStates`                        | [`ControlsStates`](#xml-controlsstates)     | —        | `0..1`    |                           |
| `ControlsStates/ControlState`           | [`ControlState`](#xml-controlstate)         | —        | `0..*`    |                           |
| `@RefillState`                          | `boolean` (формат зависит от сервера)       | —        | `0..1`    |                           |
| `@BindMode`                             | `string`                                    | —        | `0..1`    |                           |
| `@ForUnderTop`                          | `boolean` (формат зависит от сервера)       | —        | `0..1`    |                           |
| `InPLPCallParameters`                   | контейнер                                   | —        | `0..1`    |                           |
| `InPLPCallParameters/PLPCallParameter`  | [`PLPCallParameter`](#xml-plpcallparameter) | —        | `0..*`    |                           |
| `OutPLPCallParameters`                  | контейнер                                   | —        | `0..1`    |                           |
| `OutPLPCallParameters/PLPCallParameter` | [`PLPCallParameter`](#xml-plpcallparameter) | —        | `0..*`    |                           |

<a name="xml-bindingscheck"></a>

### `BindingsCheck`

```xml
<BindingsCheck>
  <ControlsStates>
    <ControlState><!-- структура: ControlState --></ControlState>
  </ControlsStates>
  <MethodParameterValue><!-- структура: MethodParameterValue --></MethodParameterValue>
  <BindingsErrors>
    <BindingsError><!-- структура: BindingsError --></BindingsError>
  </BindingsErrors>
</BindingsCheck>
```

Отдельного типа в библиотеке нет.

| XML                            | Тип XML                                             | Тип Rust | Кратность | Назначение / формат |
| ------------------------------ | --------------------------------------------------- | -------- | :-------: | ------------------- |
| `ControlsStates`               | [`ControlsStates`](#xml-controlsstates)             | —        | `0..1`    |                     |
| `ControlsStates/ControlState`  | [`ControlState`](#xml-controlstate)                 | —        | `0..*`    |                     |
| `MethodParameterValue`         | [`MethodParameterValue`](#xml-methodparametervalue) | —        | `0..*`    |                     |
| `BindingsErrors`               | контейнер                                           | —        | `0..1`    |                     |
| `BindingsErrors/BindingsError` | [`BindingsError`](#xml-bindingserror)               | —        | `0..*`    |                     |

<a name="xml-methodclientscriptget"></a>

### `MethodClientScriptGet`

```xml
<MethodClientScriptGet SessionID="session-id" MethodID="method-id"/>
```

Возвращает клиентский скрипт метода.

Rust: [`requests::MethodClientScriptGet`](../../src/requests.rs). Запрос на получение клиент-скрипта операции.

```rust
pub struct MethodClientScriptGet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  #[serde(rename = "@MethodID")]
  pub method_id: i64,
}
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |
| `@MethodID`  | `string` | `i64`     | `0..1`    | Идентификатор метода. |

<a name="xml-clientscript"></a>

### `ClientScript`

```xml
<ClientScript Text="text"/>
```

Rust: [`responses::ClientScript`](../../src/responses.rs). Клиент-скрипт.

```rust
pub struct ClientScript {
  #[serde(rename = "@Text")]
  pub text: String,
}
```

| XML     | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Text` | `string` | `String` | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-methodget"></a>

### `MethodGet`

```xml
<MethodGet
  SessionID="session-id" ClassID="class-id" MethodID="method-id"
  MethodShortName="text"/>
```

Возвращает описание метода.

Отдельного типа в библиотеке нет.

| XML                | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID`       | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@ClassID`         | `string` | —        | `0..1`    | Идентификатор класса. |
| `@MethodID`        | `string` | —        | `0..1`    | Идентификатор метода. |
| `@MethodShortName` | `string` | —        | `0..1`    |                       |

<a name="xml-methodcommentget"></a>

### `MethodCommentGet`

```xml
<MethodCommentGet SessionID="session-id" MethodID="method-id"/>
```

Возвращает комментарий к методу.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@MethodID`  | `string` | —        | `0..1`    | Идентификатор метода. |

<a name="xml-comment-комментарий-к-методу"></a>

### `Comment` (комментарий к методу)

```xml
<Comment Text="text"/>
```

Отдельного типа в библиотеке нет.

| XML     | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Text` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-methodcontrolsget"></a>

### `MethodControlsGet`

```xml
<MethodControlsGet SessionID="session-id" FormID="text"/>
```

Возвращает элементы управления метода.

Rust: [`requests::MethodControlsGet`](../../src/requests.rs). Запрос списка элементов формы операции.

```rust
pub struct MethodControlsGet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  #[serde(rename = "@FormID")]
  pub form_id: i64,
}
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |
| `@FormID`    | `string` | `i64`     | `0..1`    | Идентификатор формы. |

<a name="xml-controls"></a>

### `Controls`

```xml
<Controls>
  <Control><!-- структура: Control --></Control>
</Controls>
```

Rust: [`responses::Controls`](../../src/responses.rs). Спиcок элементов на форме.

```rust
pub struct Controls {
  #[serde(default, rename = "$value")]
  pub controls: Vec<Control>,
}
```

| XML       | Тип XML                   | Тип Rust       | Кратность | Назначение / формат |
| --------- | ------------------------- | -------------- | :-------: | ------------------- |
| `Control` | [`Control`](#xml-control) | `Vec<Control>` | `0..*`    | Массив элементов (может быть пустым). |

<a name="xml-methoddefaultdestructorexecute"></a>

### `MethodDefaultDestructorExecute`

```xml
<MethodDefaultDestructorExecute
  SessionID="session-id" MethodID="method-id" ObjectID="object-id" ClassID="class-id"
  DoCommit="true"/>
```

Выполняет деструктор по умолчанию.

Отдельного типа в библиотеке нет.

| XML          | Тип XML                               | Тип Rust | Кратность | Назначение / формат    |
| ------------ | ------------------------------------- | -------- | :-------: | ---------------------- |
| `@SessionID` | `string`                              | —        | `0..1`    | Идентификатор сессии.  |
| `@MethodID`  | `string`                              | —        | `0..1`    | Идентификатор метода.  |
| `@ObjectID`  | `string`                              | —        | `0..1`    | Идентификатор объекта. |
| `@ClassID`   | `string`                              | —        | `0..1`    | Идентификатор класса.  |
| `@DoCommit`  | `boolean` (формат зависит от сервера) | —        | `0..1`    |                        |

<a name="xml-methodend"></a>

### `MethodEnd`

```xml
<MethodEnd SessionID="session-id" FrameID="text" HoldSession="true"/>
```

Завершает контекст выполнения метода.

Rust: [`requests::MethodEnd`](../../src/requests.rs). Запрос на завершение выполнения операции (закрытие формы).

```rust
pub struct MethodEnd<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  #[serde(rename = "@FrameID")]
  pub frame_id: i64,
}
```

| XML            | Тип XML                               | Тип Rust  | Кратность | Назначение / формат                                 |
| -------------- | ------------------------------------- | --------- | :-------: | --------------------------------------------------- |
| `@SessionID`   | `string`                              | `&'a str` | `0..1`    | Идентификатор сессии.                               |
| `@FrameID`     | `string`                              | `i64`     | `0..1`    | Идентификатор контекста из ответа на `MethodBegin`. |
| `@HoldSession` | `boolean` (формат зависит от сервера) | —         | `0..1`    |                                                     |

<a name="xml-methodexecute"></a>

### `MethodExecute`

```xml
<MethodExecute
  SessionID="session-id" MethodID="method-id" SubMethodKey="text" ClassID="class-id"
  ObjectID="object-id" OptimizedGridUpdates="true" RefillState="true" DoCommit="true"
  RefreshInterfacePackage="true" FillOutParameters="true" AssignLobParameters="true"
  ResultValueAsObject="true">
  <ControlsStates>
    <ControlState><!-- структура: ControlState --></ControlState>
  </ControlsStates>
  <PLPCallParameters>
    <PLPCallParameter><!-- структура: PLPCallParameter --></PLPCallParameter>
  </PLPCallParameters>
</MethodExecute>
```

Выполняет метод.

Rust: [`requests::MethodExecute`](../../src/requests.rs). Запрос на вызов блока `Execute` операции.

```rust
pub struct MethodExecute<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  #[serde(rename = "@MethodID")]
  pub method_id: i64,
  #[serde(rename = "@DoCommit")]
  pub do_commit: bool,
  #[serde(rename = "@OptimizedGridUpdates")]
  pub optimized_grid_updates: bool,
  #[serde(rename = "ControlsStates", with = "unwrap_list")]
  pub controls_states: Vec<ControlState<'a>>,
  #[serde(rename = "PLPCallParameters", with = "unwrap_list")]
  pub plpcall_parameters: Vec<PLPCallParameter<'a>>,
}
```

| XML                                  | Тип XML                                     | Тип Rust                    | Кратность | Назначение / формат       |
| ------------------------------------ | ------------------------------------------- | --------------------------- | :-------: | ------------------------- |
| `@SessionID`                         | `string`                                    | `&'a str`                   | `0..1`    | Идентификатор сессии.     |
| `@MethodID`                          | `string`                                    | `i64`                       | `0..1`    | Идентификатор метода.     |
| `@SubMethodKey`                      | `string`                                    | —                           | `0..1`    | Ключ контекста подметода. |
| `@ClassID`                           | `string`                                    | —                           | `0..1`    | Идентификатор класса.     |
| `@ObjectID`                          | `string`                                    | —                           | `0..1`    | Идентификатор объекта.    |
| `@OptimizedGridUpdates`              | `boolean` (формат зависит от сервера)       | `bool`                      | `0..1`    | Оптимизированные обновления грида. |
| `ControlsStates`                     | [`ControlsStates`](#xml-controlsstates)     | `Vec<ControlState<'a>>`     | `0..1`    | Состояния элементов формы. |
| `ControlsStates/ControlState`        | [`ControlState`](#xml-controlstate)         | `ControlState<'a>`          | `0..*`    |                           |
| `@RefillState`                       | `boolean` (формат зависит от сервера)       | —                           | `0..1`    |                           |
| `@DoCommit`                          | `boolean` (формат зависит от сервера)       | `bool`                      | `0..1`    | Флаг подтверждения транзакции. |
| `@RefreshInterfacePackage`           | `boolean` (формат зависит от сервера)       | —                           | `0..1`    |                           |
| `@FillOutParameters`                 | `boolean` (формат зависит от сервера)       | —                           | `0..1`    |                           |
| `@AssignLobParameters`               | `boolean` (формат зависит от сервера)       | —                           | `0..1`    |                           |
| `PLPCallParameters`                  | контейнер                                   | `Vec<PLPCallParameter<'a>>` | `0..1`    | Параметры PLP-вызовов (может быть один или несколько). |
| `PLPCallParameters/PLPCallParameter` | [`PLPCallParameter`](#xml-plpcallparameter) | `PLPCallParameter<'a>`      | `0..*`    |                           |
| `@ResultValueAsObject`               | `boolean` (формат зависит от сервера)       | —                           | `0..1`    |                           |

<a name="xml-result-ответ-на-methodexecute"></a>

### `Result` (ответ на MethodExecute)

```xml
<Result Value="text">
  <ControlsStates>
    <ControlState><!-- структура: ControlState --></ControlState>
  </ControlsStates>
  <MethodParameterValue><!-- структура: MethodParameterValue --></MethodParameterValue>
</Result>
```

Rust: [`responses::MethodResult`](../../src/responses.rs). Результат выполнения блока `Execute`.

```rust
#[serde(rename = "Result")]
pub struct MethodResult {
  #[serde(default, rename = "@Value", skip_serializing_if = "Option::is_none")]
  pub value: Option<String>,
  #[serde(rename = "ControlsStates", skip_serializing_if = "Option::is_none")]
  pub controls_states: Option<ControlsStates>,
}
```

| XML                           | Тип XML                                             | Тип Rust                 | Кратность | Назначение / формат                                                                               |
| ----------------------------- | --------------------------------------------------- | ------------------------ | :-------: | ------------------------------------------------------------------------------------------------- |
| `ControlsStates`              | [`ControlsStates`](#xml-controlsstates)             | `Option<ControlsStates>` | `0..1`    | Состояния элементов (может быть один или несколько). |
| `ControlsStates/ControlState` | [`ControlState`](#xml-controlstate)                 | `Vec<ControlState>`      | `0..*`    |                                                                                                   |
| `MethodParameterValue`        | [`MethodParameterValue`](#xml-methodparametervalue) | —                        | `0..*`    |                                                                                                   |
| `@Value`                      | `string`                                            | `Option<String>`         | `1`       | Возвращаемое значение метода в строковом виде. Если значение не задано, передаётся пустая строка. |

<a name="xml-methodframe"></a>

### `MethodFrame`

```xml
<MethodFrame FrameID="text"/>
```

Rust: [`responses::MethodFrame`](../../src/responses.rs). Информация об открытой форме.

```rust
pub struct MethodFrame {
  #[serde(rename = "@FrameID", default, skip_serializing_if = "Option::is_none")]
  pub frame_id: Option<i64>,
}
```

| XML        | Тип XML  | Тип Rust      | Кратность | Назначение / формат |
| ---------- | -------- | ------------- | :-------: | ------------------- |
| `@FrameID` | `string` | `Option<i64>` | `0..1`    | Идентификатор формы (может отсутствовать). |

<a name="xml-methodgridstatechange"></a>

### `MethodGridStateChange`

```xml
<MethodGridStateChange SessionID="session-id" MethodID="method-id" ControlID="text">
  <GridCommands>
    <GridCommand><!-- структура: GridCommand --></GridCommand>
  </GridCommands>
</MethodGridStateChange>
```

Обновляет состояние таблицы метода.

Отдельного типа в библиотеке нет.

| XML                        | Тип XML                           | Тип Rust | Кратность | Назначение / формат                |
| -------------------------- | --------------------------------- | -------- | :-------: | ---------------------------------- |
| `@SessionID`               | `string`                          | —        | `0..1`    | Идентификатор сессии.              |
| `@MethodID`                | `string`                          | —        | `0..1`    | Идентификатор метода.              |
| `@ControlID`               | `string`                          | —        | `0..1`    | Идентификатор элемента управления. |
| `GridCommands`             | контейнер                         | —        | `0..1`    |                                    |
| `GridCommands/GridCommand` | [`GridCommand`](#xml-gridcommand) | —        | `0..*`    |                                    |

<a name="xml-methodinfo"></a>

### `MethodInfo`

```xml
<MethodInfo MethodID="method-id" MethodClassID="text" MethodName="text" Position="1"/>
```

Отдельного типа в библиотеке нет.

| XML              | Тип XML  | Тип Rust | Кратность | Назначение / формат                                                      |
| ---------------- | -------- | -------- | :-------: | ------------------------------------------------------------------------ |
| `@MethodID`      | `string` | —        | `1`       | Идентификатор метода. Если значение не задано, передаётся пустая строка. |
| `@MethodClassID` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка.                       |
| `@MethodName`    | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка.                       |
| `@Position`      | `int`    | —        | `1`       |                                                                          |

<a name="xml-methodplpcallitemvalueget"></a>

### `MethodPLPCallItemValueGet`

```xml
<MethodPLPCallItemValueGet SessionID="session-id">
  <PLPCallItem><!-- структура: PLPCallItem --></PLPCallItem>
</MethodPLPCallItemValueGet>
```

Возвращает значение элемента PLP-вызова.

Отдельного типа в библиотеке нет.

| XML           | Тип XML                           | Тип Rust | Кратность | Назначение / формат   |
| ------------- | --------------------------------- | -------- | :-------: | --------------------- |
| `@SessionID`  | `string`                          | —        | `0..1`    | Идентификатор сессии. |
| `PLPCallItem` | [`PLPCallItem`](#xml-plpcallitem) | —        | `0..1`    |                       |

<a name="xml-result-ответ-на-methodplpcallitemvalueget"></a>

### `Result` (ответ на MethodPLPCallItemValueGet)

```xml
<Result Value="text"/>
```

Отдельного типа в библиотеке нет.

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| -------- | -------- | -------- | :-------: | ------------------- |
| `@Value` | `string` | —        | `0..1`    |                     |

<a name="xml-methodparameter"></a>

### `MethodParameter`

```xml
<MethodParameter
  ShortName="text" ClassID="class-id" Position="1" ReferenceType="text"
  Bindings="text" DefaultValue="text" ViewID="view-id" ViewClassID="text"
  ViewFilter="text" Direction="text"/>
```

Rust: [`responses::MethodParameter`](../../src/responses.rs). Описание входного параметра операции.

```rust
pub struct MethodParameter {
  #[serde(rename = "@ShortName")]
  pub short_name: String,
  #[serde(rename = "@ClassID")]
  pub class_id: String,
  #[serde(rename = "@Position")]
  pub position: u32,
  #[serde(rename = "@ReferenceType")]
  pub reference_type: ReferenceType,
  #[serde(rename = "@Direction")]
  pub direction: Direction,

  #[serde(rename = "@ViewID", default, skip_serializing_if = "Option::is_none")]
  pub view_id: Option<i64>,
  #[serde(rename = "@ViewClassID", default, skip_serializing_if = "Option::is_none")]
  pub view_class_id: Option<String>,
  #[serde(rename = "@ViewFilter", default, skip_serializing_if = "Option::is_none")]
  pub view_filter: Option<String>,

  #[serde(rename = "@DefaultValue", default, skip_serializing_if = "Option::is_none")]
  pub default_value: Option<String>,
}
```

| XML              | Тип XML  | Тип Rust         | Кратность | Назначение / формат                                                        |
| ---------------- | -------- | ---------------- | :-------: | -------------------------------------------------------------------------- |
| `@ShortName`     | `string` | `String`         | `1`       | Короткое имя параметра. Если значение не задано, передаётся пустая строка. |
| `@ClassID`       | `string` | `String`         | `1`       | Идентификатор класса. Если значение не задано, передаётся пустая строка.   |
| `@Position`      | `int`    | `u32`            | `1`       | Позиция. |
| `@ReferenceType` | `string` | `ReferenceType`  | `0..1`    | Тип ссылки. |
| `@Bindings`      | `string` | —                | `0..1`    |                                                                            |
| `@DefaultValue`  | `string` | `Option<String>` | `0..1`    | Значение по умолчанию.                                                     |
| `@ViewID`        | `string` | `Option<i64>`    | `0..1`    | Идентификатор представления.                                               |
| `@ViewClassID`   | `string` | `Option<String>` | `0..1`    | Класс представления. |
| `@ViewFilter`    | `string` | `Option<String>` | `0..1`    | Фильтр представления. |
| `@Direction`     | `string` | `Direction`      | `0..1`    | Направление. |

<a name="xml-methodparametervalue"></a>

### `MethodParameterValue`

```xml
<MethodParameterValue>
  <parameter><!-- структура: MethodParameter --></parameter>
  <value>value</value>
</MethodParameterValue>
```

Отдельного типа в библиотеке нет.

| XML         | Тип XML                                   | Тип Rust | Кратность | Назначение / формат                                          |
| ----------- | ----------------------------------------- | -------- | :-------: | ------------------------------------------------------------ |
| `parameter` | [`MethodParameter`](#xml-methodparameter) | —        | `0..1`    |                                                              |
| `value`     | `anyType`                                 | —        | `0..1`    | Значение параметра. XML-тип зависит от переданного значения. |

<a name="xml-methodparametersget"></a>

### `MethodParametersGet`

```xml
<MethodParametersGet SessionID="session-id" MethodID="method-id"/>
```

Возвращает параметры метода.

Rust: [`requests::MethodParametersGet`](../../src/requests.rs). Запрос списка входных параметров операции.

```rust
pub struct MethodParametersGet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  #[serde(rename = "@MethodID")]
  pub method_id: i64,
}
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |
| `@MethodID`  | `string` | `i64`     | `0..1`    | Идентификатор метода. |

<a name="xml-methodparameters"></a>

### `MethodParameters`

```xml
<MethodParameters>
  <MethodParameter><!-- структура: MethodParameter --></MethodParameter>
</MethodParameters>
```

Rust: [`responses::MethodParameters`](../../src/responses.rs). Список входных параметров.

```rust
pub struct MethodParameters {
  #[serde(default, rename = "$value")]
  pub parameters: Vec<MethodParameter>,
}
```

| XML               | Тип XML                                   | Тип Rust               | Кратность | Назначение / формат |
| ----------------- | ----------------------------------------- | ---------------------- | :-------: | ------------------- |
| `MethodParameter` | [`MethodParameter`](#xml-methodparameter) | `Vec<MethodParameter>` | `0..*`    | Массив параметров (может быть пустым). |

<a name="xml-methodprinttemplateget"></a>

### `MethodPrintTemplateGet`

```xml
<MethodPrintTemplateGet SessionID="session-id" PrintMethodTemplateID="text"/>
```

Возвращает шаблон печати метода.

Отдельного типа в библиотеке нет.

| XML                      | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID`             | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@PrintMethodTemplateID` | `string` | —        | `0..1`    |                       |

<a name="xml-printmethodtemplate"></a>

### `PrintMethodTemplate`

```xml
<PrintMethodTemplate Text="text"/>
```

Отдельного типа в библиотеке нет.

| XML     | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Text` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-methodqualificatorcontainsreferencecheck"></a>

### `MethodQualificatorContainsReferenceCheck`

```xml
<MethodQualificatorContainsReferenceCheck
  SessionID="session-id" MethodID="method-id" ClassID="class-id" Qualificator="text"/>
```

Проверяет наличие ссылки в квалификаторе.

Отдельного типа в библиотеке нет.

| XML             | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| --------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`    | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@MethodID`     | `string` | —        | `0..1`    | Идентификатор метода. |
| `@ClassID`      | `string` | —        | `0..1`    | Идентификатор класса. |
| `@Qualificator` | `string` | —        | `0..1`    |                       |

<a name="xml-qualificatorreferenceinfo"></a>

### `QualificatorReferenceInfo`

```xml
<QualificatorReferenceInfo ClassID="class-id" DelimiterPosInQualificator="text"/>
```

Отдельного типа в библиотеке нет.

| XML                           | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ----------------------------- | -------- | -------- | :-------: | --------------------- |
| `@ClassID`                    | `string` | —        | `0..1`    | Идентификатор класса. |
| `@DelimiterPosInQualificator` | `string` | —        | `0..1`    |                       |

<a name="xml-methodqualificatorinfoget"></a>

### `MethodQualificatorInfoGet`

```xml
<MethodQualificatorInfoGet
  SessionID="session-id" MethodID="method-id" ClassID="class-id" Qualificator="text"/>
```

Возвращает сведения о квалификаторе метода.

Отдельного типа в библиотеке нет.

| XML             | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| --------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`    | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@MethodID`     | `string` | —        | `0..1`    | Идентификатор метода. |
| `@ClassID`      | `string` | —        | `0..1`    | Идентификатор класса. |
| `@Qualificator` | `string` | —        | `0..1`    |                       |

<a name="xml-qualificatorinfo"></a>

### `QualificatorInfo`

```xml
<QualificatorInfo
  ClassID="class-id" BaseClassID="text" Name="text" TargetClassID="text"/>
```

Отдельного типа в библиотеке нет.

| XML              | Тип XML  | Тип Rust | Кратность | Назначение / формат            |
| ---------------- | -------- | -------- | :-------: | ------------------------------ |
| `@ClassID`       | `string` | —        | `0..1`    | Идентификатор класса.          |
| `@BaseClassID`   | `string` | —        | `0..1`    | Идентификатор базового класса. |
| `@Name`          | `string` | —        | `0..1`    |                                |
| `@TargetClassID` | `string` | —        | `0..1`    | Идентификатор целевого класса. |

<a name="xml-methodshortinfoget"></a>

### `MethodShortInfoGet`

```xml
<MethodShortInfoGet
  SessionID="session-id" ClassID="class-id" MethodID="method-id"
  MethodShortName="text"/>
```

Возвращает краткие сведения о методе.

Отдельного типа в библиотеке нет.

| XML                | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID`       | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@ClassID`         | `string` | —        | `0..1`    | Идентификатор класса. |
| `@MethodID`        | `string` | —        | `0..1`    | Идентификатор метода. |
| `@MethodShortName` | `string` | —        | `0..1`    |                       |

<a name="xml-methodshortinfo"></a>

### `MethodShortInfo`

```xml
<MethodShortInfo ID="text" Name="text" ShortName="text"/>
```

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------------ | -------- | -------- | :-------: | -------------------------------------------------- |
| `@ID`        | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@Name`      | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@ShortName` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-methodvalidate"></a>

### `MethodValidate`

```xml
<MethodValidate
  SessionID="session-id" MethodID="method-id" SubMethodKey="text" ClassID="class-id"
  ObjectID="object-id" OptimizedGridUpdates="true" RefillState="true" DoCommit="true"
  RefreshInterfacePackage="true" FillOutParameters="true" AssignLobParameters="true"
  GetDebugText="true" Type="text" Info="text">
  <ControlsStates>
    <ControlState><!-- структура: ControlState --></ControlState>
  </ControlsStates>
  <PLPCallParameters>
    <PLPCallParameter><!-- структура: PLPCallParameter --></PLPCallParameter>
  </PLPCallParameters>
  <OutPLPCallParameters>
    <PLPCallParameter><!-- структура: PLPCallParameter --></PLPCallParameter>
  </OutPLPCallParameters>
</MethodValidate>
```

Запускает проверку метода.

Rust: [`requests::MethodValidate`](../../src/requests.rs). Запрос на вызов блока `Validate` операции при событии элемента формы.

```rust
pub struct MethodValidate<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  #[serde(rename = "@MethodID")]
  pub method_id: i64,
  #[serde(rename = "@Type")]
  pub r#type: ValidateType,
  #[serde(rename = "@Info")]
  pub info: &'a str,
  #[serde(rename = "@DoCommit")]
  pub do_commit: bool,
  #[serde(rename = "@GetDebugText")]
  pub get_debug_text: bool,
  #[serde(rename = "@OptimizedGridUpdates")]
  pub optimized_grid_updates: bool,
  #[serde(rename = "ControlsStates", serialize_with = "unwrap_list::serialize")]
  pub controls_states: Vec<ControlState<'a>>,
  #[serde(rename = "PLPCallParameters", serialize_with = "unwrap_list::serialize")]
  pub plpcall_parameters: Vec<PLPCallParameter<'a>>,
}
```

| XML                                     | Тип XML                                     | Тип Rust                    | Кратность | Назначение / формат       |
| --------------------------------------- | ------------------------------------------- | --------------------------- | :-------: | ------------------------- |
| `@SessionID`                            | `string`                                    | `&'a str`                   | `0..1`    | Идентификатор сессии.     |
| `@MethodID`                             | `string`                                    | `i64`                       | `0..1`    | Идентификатор метода.     |
| `@SubMethodKey`                         | `string`                                    | —                           | `0..1`    | Ключ контекста подметода. |
| `@ClassID`                              | `string`                                    | —                           | `0..1`    | Идентификатор класса.     |
| `@ObjectID`                             | `string`                                    | —                           | `0..1`    | Идентификатор объекта.    |
| `@OptimizedGridUpdates`                 | `boolean` (формат зависит от сервера)       | `bool`                      | `0..1`    | Оптимизированные обновления грида. |
| `ControlsStates`                        | [`ControlsStates`](#xml-controlsstates)     | `Vec<ControlState<'a>>`     | `0..1`    | Состояния элементов формы. |
| `ControlsStates/ControlState`           | [`ControlState`](#xml-controlstate)         | `ControlState<'a>`          | `0..*`    |                           |
| `@RefillState`                          | `boolean` (формат зависит от сервера)       | —                           | `0..1`    |                           |
| `@DoCommit`                             | `boolean` (формат зависит от сервера)       | `bool`                      | `0..1`    | Флаг подтверждения транзакции. |
| `@RefreshInterfacePackage`              | `boolean` (формат зависит от сервера)       | —                           | `0..1`    |                           |
| `@FillOutParameters`                    | `boolean` (формат зависит от сервера)       | —                           | `0..1`    |                           |
| `@AssignLobParameters`                  | `boolean` (формат зависит от сервера)       | —                           | `0..1`    |                           |
| `@GetDebugText`                         | `boolean` (формат зависит от сервера)       | `bool`                      | `0..1`    | Получать ли отладочный текст. |
| `@Type`                                 | `string`                                    | `ValidateType`              | `0..1`    | Тип события валидации. Клиент поддерживает `VALIDATE`. |
| `@Info`                                 | `string`                                    | `&'a str`                   | `0..1`    | Значение переменной `P_INFO`. |
| `PLPCallParameters`                     | контейнер                                   | `Vec<PLPCallParameter<'a>>` | `0..1`    | Параметры PLP-вызовов. |
| `PLPCallParameters/PLPCallParameter`    | [`PLPCallParameter`](#xml-plpcallparameter) | `PLPCallParameter<'a>`      | `0..*`    |                           |
| `OutPLPCallParameters`                  | контейнер                                   | —                           | `0..1`    |                           |
| `OutPLPCallParameters/PLPCallParameter` | [`PLPCallParameter`](#xml-plpcallparameter) | —                           | `0..*`    |                           |

<a name="xml-methodvalidatedefault"></a>

### `MethodValidateDefault`

```xml
<MethodValidateDefault
  SessionID="session-id" MethodID="method-id" SubMethodKey="text" ClassID="class-id"
  ObjectID="object-id" OptimizedGridUpdates="true" DoCommit="true" Info="text"
  DebugLevel="text" IsCalledFromAnotherMethod="true" ReadOnly="true"
  LockObjectClassID="text" GetDebugText="true"/>
```

Запускает проверку метода по умолчанию.

Rust: [`requests::MethodValidateDefault`](../../src/requests.rs). Запрос вызова блока `Validate` операции (по умолчанию, при открытии формы).

```rust
pub struct MethodValidateDefault<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  #[serde(rename = "@MethodID")]
  pub method_id: i64,
  #[serde(rename = "@Info")]
  pub info: &'a str,
  #[serde(rename = "@DoCommit")]
  pub do_commit: bool,
  #[serde(rename = "@ObjectID", with = "comma_separated_numbers")]
  pub object_id: &'a [i64],
  #[serde(rename = "@ClassID")]
  pub class_id: &'a str,
  #[serde(rename = "@DebugLevel")]
  pub debug_level: u8,
  #[serde(rename = "@IsCalledFromAnotherMethod")]
  pub is_called_from_another_method: bool,
  #[serde(rename = "@ReadOnly")]
  pub read_only: bool,
  #[serde(rename = "@LockObjectClassID", default, skip_serializing_if = "Option::is_none")]
  pub lock_object_class_id: Option<&'a str>,
  #[serde(rename = "@GetDebugText")]
  pub get_debug_text: bool,
  #[serde(rename = "@OptimizedGridUpdates")]
  pub optimized_grid_updates: bool,
}
```

Список `object_id` сериализуется в `@ObjectID` как числа через запятую.

| XML                          | Тип XML                               | Тип Rust          | Кратность | Назначение / формат       |
| ---------------------------- | ------------------------------------- | ----------------- | :-------: | ------------------------- |
| `@SessionID`                 | `string`                              | `&'a str`         | `0..1`    | Идентификатор сессии.     |
| `@MethodID`                  | `string`                              | `i64`             | `0..1`    | Идентификатор метода.     |
| `@SubMethodKey`              | `string`                              | —                 | `0..1`    | Ключ контекста подметода. |
| `@ClassID`                   | `string`                              | `&'a str`         | `0..1`    | Идентификатор класса.     |
| `@ObjectID`                  | `string`                              | `&'a [i64]`       | `0..1`    | Идентификатор объекта.    |
| `@OptimizedGridUpdates`      | `boolean` (формат зависит от сервера) | `bool`            | `0..1`    | Оптимизированные обновления грида. |
| `@DoCommit`                  | `boolean` (формат зависит от сервера) | `bool`            | `0..1`    | Флаг подтверждения транзакции. |
| `@Info`                      | `string`                              | `&'a str`         | `0..1`    | Значение переменной `P_INFO`. |
| `@DebugLevel`                | `string`                              | `u8`              | `0..1`    | Уровень отладки. |
| `@IsCalledFromAnotherMethod` | `boolean` (формат зависит от сервера) | `bool`            | `0..1`    | Вызывается ли операция из другой операции. |
| `@ReadOnly`                  | `boolean` (формат зависит от сервера) | `bool`            | `0..1`    | Флаг только для чтения. |
| `@LockObjectClassID`         | `string`                              | `Option<&'a str>` | `0..1`    | Идентификатор ТБП для блокировки. |
| `@GetDebugText`              | `boolean` (формат зависит от сервера) | `bool`            | `0..1`    | Получать ли отладочный текст. |

<a name="xml-methodvariablesget"></a>

### `MethodVariablesGet`

```xml
<MethodVariablesGet SessionID="session-id" MethodID="method-id"/>
```

Возвращает переменные метода.

Rust: [`requests::MethodVariablesGet`](../../src/requests.rs). Запрос списка публичных переменных операции.

```rust
pub struct MethodVariablesGet<'a> {
  #[serde(rename = "@SessionID")]
  pub session_id: &'a str,
  #[serde(rename = "@MethodID")]
  pub method_id: i64,
}
```

| XML          | Тип XML  | Тип Rust  | Кратность | Назначение / формат   |
| ------------ | -------- | --------- | :-------: | --------------------- |
| `@SessionID` | `string` | `&'a str` | `0..1`    | Идентификатор сессии. |
| `@MethodID`  | `string` | `i64`     | `0..1`    | Идентификатор метода. |

<a name="xml-methodvariables"></a>

### `MethodVariables`

```xml
<MethodVariables>
  <MethodVariable><!-- структура: MethodParameter --></MethodVariable>
</MethodVariables>
```

Rust: [`responses::MethodVariables`](../../src/responses.rs). Список публичных переменных.

```rust
pub struct MethodVariables {
  #[serde(default, rename = "$value")]
  pub variables: Vec<MethodVariable>,
}
```

| XML              | Тип XML                                 | Тип Rust              | Кратность | Назначение / формат |
| ---------------- | --------------------------------------- | --------------------- | :-------: | ------------------- |
| `MethodVariable` | [`MethodVariable`](#xml-methodvariable) | `Vec<MethodVariable>` | `0..*`    | Массив переменных (может быть пустым). |

<a name="xml-methodsgroup"></a>

### `MethodsGroup`

```xml
<MethodsGroup ID="text" Name="text" ParentID="text" Position="1"/>
```

Отдельного типа в библиотеке нет.

| XML         | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ----------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@ID`       | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@Name`     | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@ParentID` | `string` | —        | `0..1`    |                                                    |
| `@Position` | `int`    | —        | `0..1`    |                                                    |

<a name="xml-savepointdelete"></a>

### `SavePointDelete`

```xml
<SavePointDelete SessionID="session-id" SavePoint="1"/>
```

Удаляет точку сохранения.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@SavePoint` | `int`    | —        | `0..1`    |                       |

<a name="xml-savepoint"></a>

### `SavePoint`

```xml
<SavePoint Value="1"/>
```

Отдельного типа в библиотеке нет.

| XML      | Тип XML | Тип Rust | Кратность | Назначение / формат |
| -------- | ------- | -------- | :-------: | ------------------- |
| `@Value` | `int`   | —        | `0..1`    |                     |

<a name="xml-savepointrollback"></a>

### `SavePointRollback`

```xml
<SavePointRollback SessionID="session-id" SavePoint="1"/>
```

Откатывает изменения до точки сохранения.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@SavePoint` | `int`    | —        | `0..1`    |                       |

<a name="xml-savepointset"></a>

### `SavePointSet`

```xml
<SavePointSet SessionID="session-id"/>
```

Создаёт точку сохранения.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |

<a name="xml-submethodbegin"></a>

### `SubMethodBegin`

```xml
<SubMethodBegin SessionID="session-id" MethodID="method-id" SubMethodID="text"/>
```

Открывает контекст подметода.

Отдельного типа в библиотеке нет.

| XML            | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| -------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`   | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@MethodID`    | `string` | —        | `0..1`    | Идентификатор метода. |
| `@SubMethodID` | `string` | —        | `0..1`    |                       |

<a name="xml-submethodend"></a>

### `SubMethodEnd`

```xml
<SubMethodEnd SessionID="session-id" MethodID="method-id" SubMethodKey="text"/>
```

Завершает контекст подметода.

Отдельного типа в библиотеке нет.

| XML             | Тип XML  | Тип Rust | Кратность | Назначение / формат       |
| --------------- | -------- | -------- | :-------: | ------------------------- |
| `@SessionID`    | `string` | —        | `0..1`    | Идентификатор сессии.     |
| `@MethodID`     | `string` | —        | `0..1`    | Идентификатор метода.     |
| `@SubMethodKey` | `string` | —        | `0..1`    | Ключ контекста подметода. |

<a name="xml-submethodframe"></a>

### `SubMethodFrame`

```xml
<SubMethodFrame SubMethodKey="text"/>
```

Отдельного типа в библиотеке нет.

| XML             | Тип XML  | Тип Rust | Кратность | Назначение / формат       |
| --------------- | -------- | -------- | :-------: | ------------------------- |
| `@SubMethodKey` | `string` | —        | `0..1`    | Ключ контекста подметода. |

<a name="xml-validate"></a>

### `Validate`

```xml
<Validate Info="text" DebugText="text" ObjectID="object-id">
  <ControlsStates>
    <ControlState><!-- структура: ControlState --></ControlState>
  </ControlsStates>
  <MethodParameterValue><!-- структура: MethodParameterValue --></MethodParameterValue>
</Validate>
```

Rust: [`responses::Validate`](../../src/responses.rs). Результат выполнения блока `Validate`.

```rust
pub struct Validate {
  #[serde(default, rename = "@DebugText", skip_serializing_if = "Option::is_none")]
  pub debug_text: Option<String>,
  #[serde(rename = "@ObjectID", default, skip_serializing_if = "Option::is_none")]
  pub object_id: Option<i64>,
  #[serde(rename = "ControlsStates", skip_serializing_if = "Option::is_none")]
  pub controls_states: Option<ControlsStates>,
}
```

| XML                           | Тип XML                                             | Тип Rust                 | Кратность | Назначение / формат    |
| ----------------------------- | --------------------------------------------------- | ------------------------ | :-------: | ---------------------- |
| `ControlsStates`              | [`ControlsStates`](#xml-controlsstates)             | `Option<ControlsStates>` | `0..1`    | Состояния элементов (может быть один или несколько). |
| `ControlsStates/ControlState` | [`ControlState`](#xml-controlstate)                 | `Vec<ControlState>`      | `0..*`    |                        |
| `MethodParameterValue`        | [`MethodParameterValue`](#xml-methodparametervalue) | —                        | `0..*`    |                        |
| `@Info`                       | `string`                                            | —                        | `0..1`    |                        |
| `@DebugText`                  | `string`                                            | `Option<String>`         | `0..1`    | Отладочный текст. |
| `@ObjectID`                   | `string`                                            | `Option<i64>`            | `0..1`    | Идентификатор объекта. |

<a name="xml-plpbinding"></a>

### `PLPBinding`

```xml
<PLPBinding
  MethodID="method-id" SubMethodKey="text" ClassID="class-id" ObjectQualificator="text">
  <PLPParameter><!-- структура: PLPParameter --></PLPParameter>
  <PLPVariable><!-- структура: PLPVariable --></PLPVariable>
</PLPBinding>
```

Отдельного типа в библиотеке нет.

| XML                   | Тип XML                             | Тип Rust | Кратность | Назначение / формат       |
| --------------------- | ----------------------------------- | -------- | :-------: | ------------------------- |
| `@MethodID`           | `string`                            | —        | `0..1`    | Идентификатор метода.     |
| `@SubMethodKey`       | `string`                            | —        | `0..1`    | Ключ контекста подметода. |
| `@ClassID`            | `string`                            | —        | `0..1`    | Идентификатор класса.     |
| `@ObjectQualificator` | `string`                            | —        | `0..1`    |                           |
| `PLPParameter`        | [`PLPParameter`](#xml-plpparameter) | —        | `0..1`    |                           |
| `PLPVariable`         | [`PLPVariable`](#xml-plpvariable)   | —        | `0..1`    |                           |

<a name="xml-plpboolean"></a>

### `PLPBoolean`

```xml
<PLPBoolean Value="text"/>
```

Отдельного типа в библиотеке нет.

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| -------- | -------- | -------- | :-------: | ------------------- |
| `@Value` | `string` | —        | `0..1`    |                     |

<a name="xml-plpconstant"></a>

### `PLPConstant`

```xml
<PLPConstant Value="text"/>
```

Rust: [`requests::PLPConstant`](../../src/requests.rs). Константа для PLP-вызова.

```rust
pub struct PLPConstant<'a> {
  #[serde(rename = "@Value")]
  pub value: &'a str,
}
```

| XML      | Тип XML  | Тип Rust  | Кратность | Назначение / формат |
| -------- | -------- | --------- | :-------: | ------------------- |
| `@Value` | `string` | `&'a str` | `0..1`    | Значение константы. |

<a name="xml-plpdate"></a>

### `PLPDate`

```xml
<PLPDate Value="text"/>
```

Отдельного типа в библиотеке нет.

| XML      | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| -------- | -------- | -------- | :-------: | ------------------- |
| `@Value` | `string` | —        | `0..1`    |                     |

<a name="xml-plpcallparameter"></a>

### `PLPCallParameter`

```xml
<PLPCallParameter>
  <SourcePLPCallItem><!-- структура: PLPCallItem --></SourcePLPCallItem>
  <TargetPLPCallItem><!-- структура: PLPCallItem --></TargetPLPCallItem>
</PLPCallParameter>
```

Rust: [`requests::PLPCallParameter`](../../src/requests.rs). Параметр PLP-вызова (источник и цель).

```rust
pub struct PLPCallParameter<'a> {
  #[serde(rename = "TargetPLPCallItem", with = "unwrap_list")]
  pub target: Vec<PLPEntity<'a>>,
  #[serde(rename = "SourcePLPCallItem", with = "unwrap_list")]
  pub source: Vec<PLPEntity<'a>>,
}
```

| XML                 | Тип XML                           | Тип Rust             | Кратность | Назначение / формат |
| ------------------- | --------------------------------- | -------------------- | :-------: | ------------------- |
| `SourcePLPCallItem` | [`PLPCallItem`](#xml-plpcallitem) | `Vec<PLPEntity<'a>>` | `0..1`    | Одна или несколько исходных сущностей PLP. |
| `TargetPLPCallItem` | [`PLPCallItem`](#xml-plpcallitem) | `Vec<PLPEntity<'a>>` | `0..1`    | Одна или несколько целевых сущностей PLP. |

<a name="xml-plpcallitem"></a>

### `PLPCallItem`

```xml
<PLPCallItem>
  <!-- варианты элемента: см. таблицу -->
</PLPCallItem>
```

Контейнер вариантов элемента PLP-вызова.

Rust: [`requests::PLPEntity`](../../src/requests.rs). Объединённый тип сущности для PLP-вызова.

```rust
#[serde(untagged)]
pub enum PLPEntity<'a> {
  PLPConstant(PLPConstant<'a>),
  PLPVariable(PLPVariable<'a>),
  PLPParameter(PLPParameter<'a>),
}
```

В Rust отдельной структуры-обёртки нет. В `PLPCallParameter` источник и цель хранятся как `Vec<PLPEntity<'a>>`.

| XML          | Тип XML                                                                                                                                                                                                                                                                                                                                                                                           | Тип Rust        | Кратность | Назначение / формат |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------- | :-------: | ------------------- |
| `(варианты)` | `<PLPBoolean>` [`PLPBoolean`](#xml-plpboolean), `<PLPConstant>` [`PLPConstant`](#xml-plpconstant), `<PLPDate>` [`PLPDate`](#xml-plpdate), `<PLPBinding>` [`PLPBinding`](#xml-plpbinding), `<PLPParameter>` [`PLPParameter`](#xml-plpparameter), `<PLPVariable>` [`PLPVariable`](#xml-plpvariable), `<PLPResult>` [`PLPResult`](#xml-plpresult), `<PLPCallItem>` [`PLPCallItem`](#xml-plpcallitem) | `PLPEntity<'a>` | `0..*`    |                     |

<a name="xml-plpparameter"></a>

### `PLPParameter`

```xml
<PLPParameter
  MethodID="method-id" SubMethodKey="text" GridIndex="1" StructItem="text" Name="text"/>
```

Rust: [`requests::PLPParameter`](../../src/requests.rs). Параметр для PLP-вызова.

```rust
pub struct PLPParameter<'a> {
  #[serde(rename = "@MethodID")]
  pub method_id: i64,
  #[serde(rename = "@Name")]
  pub name: &'a str,
}
```

| XML             | Тип XML  | Тип Rust  | Кратность | Назначение / формат       |
| --------------- | -------- | --------- | :-------: | ------------------------- |
| `@MethodID`     | `string` | `i64`     | `0..1`    | Идентификатор метода.     |
| `@SubMethodKey` | `string` | —         | `0..1`    | Ключ контекста подметода. |
| `@GridIndex`    | `int`    | —         | `0..1`    |                           |
| `@StructItem`   | `string` | —         | `0..1`    |                           |
| `@Name`         | `string` | `&'a str` | `0..1`    | Имя параметра. |

<a name="xml-plpresult"></a>

### `PLPResult`

```xml
<PLPResult MethodID="method-id" SubMethodKey="text"/>
```

Отдельного типа в библиотеке нет.

| XML             | Тип XML  | Тип Rust | Кратность | Назначение / формат       |
| --------------- | -------- | -------- | :-------: | ------------------------- |
| `@MethodID`     | `string` | —        | `0..1`    | Идентификатор метода.     |
| `@SubMethodKey` | `string` | —        | `0..1`    | Ключ контекста подметода. |

<a name="xml-plpvariable"></a>

### `PLPVariable`

```xml
<PLPVariable
  MethodID="method-id" SubMethodKey="text" GridIndex="1" StructItem="text" Name="text"/>
```

Rust: [`requests::PLPVariable`](../../src/requests.rs). Переменная для PLP-вызова.

```rust
pub struct PLPVariable<'a> {
  #[serde(rename = "@MethodID")]
  pub method_id: i64,
  #[serde(rename = "@Name")]
  pub name: &'a str,
}
```

| XML             | Тип XML  | Тип Rust  | Кратность | Назначение / формат       |
| --------------- | -------- | --------- | :-------: | ------------------------- |
| `@MethodID`     | `string` | `i64`     | `0..1`    | Идентификатор метода.     |
| `@SubMethodKey` | `string` | —         | `0..1`    | Ключ контекста подметода. |
| `@GridIndex`    | `int`    | —         | `0..1`    |                           |
| `@StructItem`   | `string` | —         | `0..1`    |                           |
| `@Name`         | `string` | `&'a str` | `0..1`    | Имя переменной. |

<a name="xml-controlsstates"></a>

### `ControlsStates`

```xml
<ControlsStates>
  <ControlState><!-- структура: ControlState --></ControlState>
</ControlsStates>
```

Состояния элементов управления формы.

Rust: [`responses::ControlsStates`](../../src/responses.rs).

```rust
pub struct ControlsStates {
  #[serde(rename = "ControlState", default, skip_serializing_if = "Vec::is_empty")]
  pub items: Vec<ControlState>,
}
```

| XML            | Тип XML                             | Тип Rust            | Кратность | Назначение / формат                  |
| -------------- | ----------------------------------- | ------------------- | :-------: | ------------------------------------ |
| `ControlState` | [`ControlState`](#xml-controlstate) | `Vec<ControlState>` | `0..*`    | Состояние элемента управления формы. |

<a name="xml-methodvariable"></a>

### `MethodVariable`

```xml
<MethodVariable ShortName="text" ClassID="class-id" Position="1" ReferenceType="text"
  Bindings="text" DefaultValue="text" ViewID="view-id" ViewClassID="text"
  ViewFilter="text" Direction="text"/>
```

Rust: [`responses::MethodVariable`](../../src/responses.rs). Описание публичной переменной операции.

```rust
pub struct MethodVariable {
  #[serde(rename = "@ShortName")]
  pub short_name: String,
  #[serde(rename = "@ClassID")]
  pub class_id: String,
  #[serde(rename = "@Position")]
  pub position: u32,
  #[serde(rename = "@ReferenceType")]
  pub reference_type: ReferenceType,
}
```

| XML              | Тип XML  | Тип Rust        | Кратность | Назначение / формат                                                      |
| ---------------- | -------- | --------------- | :-------: | ------------------------------------------------------------------------ |
| `@ShortName`     | `string` | `String`        | `1`       | Имя переменной. Если значение не задано, передаётся пустая строка.       |
| `@ClassID`       | `string` | `String`        | `1`       | Идентификатор класса. Если значение не задано, передаётся пустая строка. |
| `@Position`      | `int`    | `u32`           | `1`       | Позиция. |
| `@ReferenceType` | `string` | `ReferenceType` | `0..1`    | Тип ссылки. |
| `@Bindings`      | `string` | —               | `0..1`    |                                                                          |
| `@DefaultValue`  | `string` | —               | `0..1`    |                                                                          |
| `@ViewID`        | `string` | —               | `0..1`    | Идентификатор представления.                                             |
| `@ViewClassID`   | `string` | —               | `0..1`    |                                                                          |
| `@ViewFilter`    | `string` | —               | `0..1`    |                                                                          |
| `@Direction`     | `string` | —               | `0..1`    |                                                                          |
