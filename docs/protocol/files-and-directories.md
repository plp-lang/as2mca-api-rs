# Файлы и каталоги

[Содержание протокола](../protocol.md)

## Поддержка в Rust

| Запрос XML | Запрос Rust | Успешный ответ XML | Ответ Rust | Статус |
| --- | --- | --- | --- | :---: |
| [`ServerDirectoriesListGet`](#xml-serverdirectorieslistget) | ❌ | [`ServerDirectoriesList`](#xml-serverdirectorieslist) | ❌ | ❌ |
| [`ServerDirectoryCreate`](#xml-serverdirectorycreate) | ❌ | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ❌ |
| [`ServerFileAppend`](#xml-serverfileappend) | ❌ | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ❌ |
| [`ServerFileAttributesGet`](#xml-serverfileattributesget) | ❌ | [`FileAttributes`](#xml-fileattributes) | ❌ | ❌ |
| [`ServerFileCopy`](#xml-serverfilecopy) | ❌ | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ❌ |
| [`ServerFileDelete`](#xml-serverfiledelete) | ❌ | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ❌ |
| [`ServerFileDownload`](#xml-serverfiledownload) | ❌ | [`ServerFileContent`](#xml-serverfilecontent) | ❌ | ❌ |
| [`ServerFileDownloadStream`](#xml-serverfiledownloadstream) | ❌ | [`StreamData`](xml-structures.md#xml-streamdata) | ✅ `StreamData` | ❌ |
| [`ServerFileExists`](#xml-serverfileexists) | ❌ | [`ServerFileExistsResult`](#xml-serverfileexistsresult) | ❌ | ❌ |
| [`ServerFileMove`](#xml-serverfilemove) | ❌ | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ❌ |
| [`ServerFileUpload`](#xml-serverfileupload) | ❌ | [`Done`](xml-structures.md#xml-done) | ✅ `Done` | ❌ |
| [`ServerFileUploadStream`](#xml-serverfileuploadstream) | ❌ | [`StreamData`](xml-structures.md#xml-streamdata) | ✅ `StreamData` | ❌ |
| [`ServerFilesCheck`](#xml-serverfilescheck) | ❌ | [`FilesStruct`](#xml-filesstruct) | ❌ | ❌ |
| [`ServerFilesListGet`](#xml-serverfileslistget) | ❌ | [`ServerFilesList`](#xml-serverfileslist) | ❌ | ❌ |

## Команды

### `ServerDirectoriesListGet`

Возвращает список каталогов.

**Запрос**

```xml
<Request>
  <ServerDirectoriesListGet SessionID="session-id" DirectoryName="text"/>
</Request>
```

| XML              | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ---------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`     | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@DirectoryName` | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <ServerDirectoriesList DirectoriesList="text"/>
</Response>
```

| XML                | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------------------ | -------- | -------- | :-------: | -------------------------------------------------- |
| `@DirectoriesList` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-serverdirectorieslistget) и [ответа](#xml-serverdirectorieslist).

### `ServerDirectoryCreate`

Создаёт каталог на сервере.

**Запрос**

```xml
<Request>
  <ServerDirectoryCreate SessionID="session-id" DirectoryName="text"/>
</Request>
```

| XML              | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ---------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`     | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@DirectoryName` | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Подтверждение выполнения.

Структура [запроса](#xml-serverdirectorycreate) и [ответа](xml-structures.md#xml-done).

### `ServerFileAppend`

Дописывает данные в файл.

**Запрос**

```xml
<Request>
  <ServerFileAppend SessionID="session-id" SourceFileName="text" DestFileName="text"/>
</Request>
```

| XML               | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ----------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`      | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@SourceFileName` | `string` | —        | `0..1`    |                       |
| `@DestFileName`   | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Подтверждение выполнения.

Структура [запроса](#xml-serverfileappend) и [ответа](xml-structures.md#xml-done).

### `ServerFileAttributesGet`

Возвращает атрибуты файла.

**Запрос**

```xml
<Request>
  <ServerFileAttributesGet SessionID="session-id" FileName="file.txt"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@FileName`  | `string` | —        | `0..1`    | Имя файла.            |

**Успешный ответ**

```xml
<Response>
  <FileAttributes Size="text" IsDirectory="text"/>
</Response>
```

| XML            | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| -------------- | -------- | -------- | :-------: | ------------------- |
| `@Size`        | `string` | —        | `0..1`    |                     |
| `@IsDirectory` | `string` | —        | `0..1`    |                     |

Структура [запроса](#xml-serverfileattributesget) и [ответа](#xml-fileattributes).

### `ServerFileCopy`

Копирует файл.

**Запрос**

```xml
<Request>
  <ServerFileCopy SessionID="session-id" OldFileName="text" NewFileName="text"/>
</Request>
```

| XML            | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| -------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`   | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@OldFileName` | `string` | —        | `0..1`    |                       |
| `@NewFileName` | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Подтверждение выполнения.

Структура [запроса](#xml-serverfilecopy) и [ответа](xml-structures.md#xml-done).

### `ServerFileDelete`

Удаляет файл.

**Запрос**

```xml
<Request>
  <ServerFileDelete SessionID="session-id" FileName="file.txt"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@FileName`  | `string` | —        | `0..1`    | Имя файла.            |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Подтверждение выполнения.

Структура [запроса](#xml-serverfiledelete) и [ответа](xml-structures.md#xml-done).

### `ServerFileDownload`

Возвращает содержимое файла.

**Запрос**

```xml
<Request>
  <ServerFileDownload SessionID="session-id" FileName="file.txt"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@FileName`  | `string` | —        | `0..1`    | Имя файла.            |

**Успешный ответ**

```xml
<Response>
  <ServerFileContent Content="text"/>
</Response>
```

| XML        | Тип XML  | Тип Rust | Кратность | Назначение / формат                                                                          |
| ---------- | -------- | -------- | :-------: | -------------------------------------------------------------------------------------------- |
| `@Content` | `string` | —        | `1`       | Содержимое файла, прочитанное на сервере. Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-serverfiledownload) и [ответа](#xml-serverfilecontent).

### `ServerFileDownloadStream`

Возвращает URL для скачивания файла.

**Запрос**

```xml
<Request>
  <ServerFileDownloadStream SessionID="session-id" FileName="file.txt" Offset="text"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@FileName`  | `string` | —        | `0..1`    | Имя файла.            |
| `@Offset`    | `string` | —        | `0..1`    |                       |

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

Структура [запроса](#xml-serverfiledownloadstream) и [ответа](xml-structures.md#xml-streamdata).

### `ServerFileExists`

Проверяет наличие файла.

**Запрос**

```xml
<Request>
  <ServerFileExists SessionID="session-id" FileName="file.txt"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@FileName`  | `string` | —        | `0..1`    | Имя файла.            |

**Успешный ответ**

```xml
<Response>
  <ServerFileExistsResult Exists="text"/>
</Response>
```

| XML       | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| --------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Exists` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-serverfileexists) и [ответа](#xml-serverfileexistsresult).

### `ServerFileMove`

Перемещает файл.

**Запрос**

```xml
<Request>
  <ServerFileMove SessionID="session-id" OldFileName="text" NewFileName="text"/>
</Request>
```

| XML            | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| -------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`   | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@OldFileName` | `string` | —        | `0..1`    |                       |
| `@NewFileName` | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Подтверждение выполнения.

Структура [запроса](#xml-serverfilemove) и [ответа](xml-structures.md#xml-done).

### `ServerFileUpload`

Записывает переданные данные в файл.

**Запрос**

```xml
<Request>
  <ServerFileUpload SessionID="session-id" FileName="file.txt" FileContent="text"/>
</Request>
```

| XML            | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| -------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`   | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@FileName`    | `string` | —        | `0..1`    | Имя файла.            |
| `@FileContent` | `string` | —        | `0..1`    | Содержимое файла.     |

**Успешный ответ**

```xml
<Response>
  <Done/>
</Response>
```

Подтверждение выполнения.

Структура [запроса](#xml-serverfileupload) и [ответа](xml-structures.md#xml-done).

### `ServerFileUploadStream`

Возвращает URL для загрузки файла на сервер.

**Запрос**

```xml
<Request>
  <ServerFileUploadStream SessionID="session-id" FileName="file.txt" Append="text"/>
</Request>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@FileName`  | `string` | —        | `0..1`    | Имя файла.            |
| `@Append`    | `string` | —        | `0..1`    |                       |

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

Структура [запроса](#xml-serverfileuploadstream) и [ответа](xml-structures.md#xml-streamdata).

### `ServerFilesCheck`

Проверяет наличие файлов.

**Запрос**

```xml
<Request>
  <ServerFilesCheck SessionID="session-id" MethodID="method-id">
    <PLPCallItem>
      <!-- варианты элемента: см. таблицу -->
    </PLPCallItem>
    <ControlsStates>
      <ControlState ID="text" Value="text">
        <GridEvents>
          <!-- варианты элемента: см. таблицу -->
        </GridEvents>
      </ControlState>
    </ControlsStates>
  </ServerFilesCheck>
</Request>
```

| XML                           | Тип XML                                 | Тип Rust | Кратность | Назначение / формат   |
| ----------------------------- | --------------------------------------- | -------- | :-------: | --------------------- |
| `@SessionID`                  | `string`                                | —        | `0..1`    | Идентификатор сессии. |
| `@MethodID`                   | `string`                                | —        | `0..1`    | Идентификатор метода. |
| `PLPCallItem`                 | [`PLPCallItem`](methods.md#xml-plpcallitem)       | —        | `0..1`    |                       |
| `ControlsStates`              | [`ControlsStates`](methods.md#xml-controlsstates) | —        | `0..1`    |                       |
| `ControlsStates/ControlState` | [`ControlState`](methods.md#xml-controlstate)     | —        | `0..*`    |                       |

**Успешный ответ**

```xml
<Response>
  <FilesStruct
    SourceFileName="text" SourceFilePath="text" SourceFileMask="text"
    SourceFileLocation="text" SourceFileDelete="text" TargetFileName="text"
    TargetFilePath="text" TargetFileMask="text" TargetFileLocation="text"
    TargetFileDelete="text" IsFileExist="text"/>
</Response>
```

| XML                   | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| --------------------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@SourceFileName`     | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@SourceFilePath`     | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@SourceFileMask`     | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@SourceFileLocation` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@SourceFileDelete`   | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@TargetFileName`     | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@TargetFilePath`     | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@TargetFileMask`     | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@TargetFileLocation` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@TargetFileDelete`   | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@IsFileExist`        | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-serverfilescheck) и [ответа](#xml-filesstruct).

### `ServerFilesListGet`

Возвращает список файлов.

**Запрос**

```xml
<Request>
  <ServerFilesListGet SessionID="session-id" DirectoryName="text" Mask="text"/>
</Request>
```

| XML              | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ---------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`     | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@DirectoryName` | `string` | —        | `0..1`    |                       |
| `@Mask`          | `string` | —        | `0..1`    |                       |

**Успешный ответ**

```xml
<Response>
  <ServerFilesList FilesList="text"/>
</Response>
```

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------------ | -------- | -------- | :-------: | -------------------------------------------------- |
| `@FilesList` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

Структура [запроса](#xml-serverfileslistget) и [ответа](#xml-serverfileslist).

## XML-структуры

<a name="xml-serverdirectorieslistget"></a>

### `ServerDirectoriesListGet`

```xml
<ServerDirectoriesListGet SessionID="session-id" DirectoryName="text"/>
```

Возвращает список каталогов.

Отдельного типа в библиотеке нет.

| XML              | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ---------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`     | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@DirectoryName` | `string` | —        | `0..1`    |                       |

<a name="xml-serverdirectorieslist"></a>

### `ServerDirectoriesList`

```xml
<ServerDirectoriesList DirectoriesList="text"/>
```

Отдельного типа в библиотеке нет.

| XML                | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------------------ | -------- | -------- | :-------: | -------------------------------------------------- |
| `@DirectoriesList` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-serverdirectorycreate"></a>

### `ServerDirectoryCreate`

```xml
<ServerDirectoryCreate SessionID="session-id" DirectoryName="text"/>
```

Создаёт каталог на сервере.

Отдельного типа в библиотеке нет.

| XML              | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ---------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`     | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@DirectoryName` | `string` | —        | `0..1`    |                       |

<a name="xml-serverfileappend"></a>

### `ServerFileAppend`

```xml
<ServerFileAppend SessionID="session-id" SourceFileName="text" DestFileName="text"/>
```

Дописывает данные в файл.

Отдельного типа в библиотеке нет.

| XML               | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ----------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`      | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@SourceFileName` | `string` | —        | `0..1`    |                       |
| `@DestFileName`   | `string` | —        | `0..1`    |                       |

<a name="xml-serverfileattributesget"></a>

### `ServerFileAttributesGet`

```xml
<ServerFileAttributesGet SessionID="session-id" FileName="file.txt"/>
```

Возвращает атрибуты файла.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@FileName`  | `string` | —        | `0..1`    | Имя файла.            |

<a name="xml-fileattributes"></a>

### `FileAttributes`

```xml
<FileAttributes Size="text" IsDirectory="text"/>
```

Отдельного типа в библиотеке нет.

| XML            | Тип XML  | Тип Rust | Кратность | Назначение / формат |
| -------------- | -------- | -------- | :-------: | ------------------- |
| `@Size`        | `string` | —        | `0..1`    |                     |
| `@IsDirectory` | `string` | —        | `0..1`    |                     |

<a name="xml-serverfilecopy"></a>

### `ServerFileCopy`

```xml
<ServerFileCopy SessionID="session-id" OldFileName="text" NewFileName="text"/>
```

Копирует файл.

Отдельного типа в библиотеке нет.

| XML            | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| -------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`   | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@OldFileName` | `string` | —        | `0..1`    |                       |
| `@NewFileName` | `string` | —        | `0..1`    |                       |

<a name="xml-serverfiledelete"></a>

### `ServerFileDelete`

```xml
<ServerFileDelete SessionID="session-id" FileName="file.txt"/>
```

Удаляет файл.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@FileName`  | `string` | —        | `0..1`    | Имя файла.            |

<a name="xml-serverfiledownload"></a>

### `ServerFileDownload`

```xml
<ServerFileDownload SessionID="session-id" FileName="file.txt"/>
```

Возвращает содержимое файла.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@FileName`  | `string` | —        | `0..1`    | Имя файла.            |

<a name="xml-serverfilecontent"></a>

### `ServerFileContent`

```xml
<ServerFileContent Content="text"/>
```

Отдельного типа в библиотеке нет.

| XML        | Тип XML  | Тип Rust | Кратность | Назначение / формат                                                                          |
| ---------- | -------- | -------- | :-------: | -------------------------------------------------------------------------------------------- |
| `@Content` | `string` | —        | `1`       | Содержимое файла, прочитанное на сервере. Если значение не задано, передаётся пустая строка. |

<a name="xml-serverfiledownloadstream"></a>

### `ServerFileDownloadStream`

```xml
<ServerFileDownloadStream SessionID="session-id" FileName="file.txt" Offset="text"/>
```

Возвращает URL для скачивания файла.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@FileName`  | `string` | —        | `0..1`    | Имя файла.            |
| `@Offset`    | `string` | —        | `0..1`    |                       |

<a name="xml-serverfileexists"></a>

### `ServerFileExists`

```xml
<ServerFileExists SessionID="session-id" FileName="file.txt"/>
```

Проверяет наличие файла.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@FileName`  | `string` | —        | `0..1`    | Имя файла.            |

<a name="xml-serverfileexistsresult"></a>

### `ServerFileExistsResult`

```xml
<ServerFileExistsResult Exists="text"/>
```

Отдельного типа в библиотеке нет.

| XML       | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| --------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@Exists` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-serverfilemove"></a>

### `ServerFileMove`

```xml
<ServerFileMove SessionID="session-id" OldFileName="text" NewFileName="text"/>
```

Перемещает файл.

Отдельного типа в библиотеке нет.

| XML            | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| -------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`   | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@OldFileName` | `string` | —        | `0..1`    |                       |
| `@NewFileName` | `string` | —        | `0..1`    |                       |

<a name="xml-serverfileupload"></a>

### `ServerFileUpload`

```xml
<ServerFileUpload SessionID="session-id" FileName="file.txt" FileContent="text"/>
```

Записывает переданные данные в файл.

Отдельного типа в библиотеке нет.

| XML            | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| -------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`   | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@FileName`    | `string` | —        | `0..1`    | Имя файла.            |
| `@FileContent` | `string` | —        | `0..1`    | Содержимое файла.     |

<a name="xml-serverfileuploadstream"></a>

### `ServerFileUploadStream`

```xml
<ServerFileUploadStream SessionID="session-id" FileName="file.txt" Append="text"/>
```

Возвращает URL для загрузки файла на сервер.

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ------------ | -------- | -------- | :-------: | --------------------- |
| `@SessionID` | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@FileName`  | `string` | —        | `0..1`    | Имя файла.            |
| `@Append`    | `string` | —        | `0..1`    |                       |

<a name="xml-serverfilescheck"></a>

### `ServerFilesCheck`

```xml
<ServerFilesCheck SessionID="session-id" MethodID="method-id">
  <PLPCallItem><!-- структура: PLPCallItem --></PLPCallItem>
  <ControlsStates>
    <ControlState><!-- структура: ControlState --></ControlState>
  </ControlsStates>
</ServerFilesCheck>
```

Проверяет наличие файлов.

Отдельного типа в библиотеке нет.

| XML                           | Тип XML                                 | Тип Rust | Кратность | Назначение / формат   |
| ----------------------------- | --------------------------------------- | -------- | :-------: | --------------------- |
| `@SessionID`                  | `string`                                | —        | `0..1`    | Идентификатор сессии. |
| `@MethodID`                   | `string`                                | —        | `0..1`    | Идентификатор метода. |
| `PLPCallItem`                 | [`PLPCallItem`](methods.md#xml-plpcallitem)       | —        | `0..1`    |                       |
| `ControlsStates`              | [`ControlsStates`](methods.md#xml-controlsstates) | —        | `0..1`    |                       |
| `ControlsStates/ControlState` | [`ControlState`](methods.md#xml-controlstate)     | —        | `0..*`    |                       |

<a name="xml-filesstruct"></a>

### `FilesStruct`

```xml
<FilesStruct
  SourceFileName="text" SourceFilePath="text" SourceFileMask="text"
  SourceFileLocation="text" SourceFileDelete="text" TargetFileName="text"
  TargetFilePath="text" TargetFileMask="text" TargetFileLocation="text"
  TargetFileDelete="text" IsFileExist="text"/>
```

Отдельного типа в библиотеке нет.

| XML                   | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| --------------------- | -------- | -------- | :-------: | -------------------------------------------------- |
| `@SourceFileName`     | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@SourceFilePath`     | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@SourceFileMask`     | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@SourceFileLocation` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@SourceFileDelete`   | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@TargetFileName`     | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@TargetFilePath`     | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@TargetFileMask`     | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@TargetFileLocation` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@TargetFileDelete`   | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
| `@IsFileExist`        | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |

<a name="xml-serverfileslistget"></a>

### `ServerFilesListGet`

```xml
<ServerFilesListGet SessionID="session-id" DirectoryName="text" Mask="text"/>
```

Возвращает список файлов.

Отдельного типа в библиотеке нет.

| XML              | Тип XML  | Тип Rust | Кратность | Назначение / формат   |
| ---------------- | -------- | -------- | :-------: | --------------------- |
| `@SessionID`     | `string` | —        | `0..1`    | Идентификатор сессии. |
| `@DirectoryName` | `string` | —        | `0..1`    |                       |
| `@Mask`          | `string` | —        | `0..1`    |                       |

<a name="xml-serverfileslist"></a>

### `ServerFilesList`

```xml
<ServerFilesList FilesList="text"/>
```

Отдельного типа в библиотеке нет.

| XML          | Тип XML  | Тип Rust | Кратность | Назначение / формат                                |
| ------------ | -------- | -------- | :-------: | -------------------------------------------------- |
| `@FilesList` | `string` | —        | `1`       | Если значение не задано, передаётся пустая строка. |
