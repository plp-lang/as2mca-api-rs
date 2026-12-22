# Вспомогательные типы Rust

[Содержание протокола](../protocol.md)

Эти типы описывают значения полей и не образуют самостоятельных команд или ответов.

## `ValidateType`

Rust: [`requests::ValidateType`](../../src/requests.rs).

```rust
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ValidateType {
  Validate,
}
```

## Перечисления метаданных ответов

Перечисления ниже распознают известные XML-коды. Любое другое значение,
включая пустую строку, сохраняется в `Unknown(String)` и записывается обратно
в XML как строковое значение. Отсутствующий необязательный атрибут по-прежнему
представлен как `None`.

`as_str()` возвращает XML-код, `is_unknown()` проверяет вариант `Unknown`.
Для создания значения из строки доступны `From<&str>` и `From<String>`.

### `MethodType`

Rust: [`responses::MethodType`](../../src/responses.rs). Тип операции.

```rust
pub enum MethodType {
  /// `C` — конструктор.
  Constructor,
  /// `G` — списочная операция.
  Batch,
  /// `M` — простая операция.
  Method,
  /// `R` — отчёт.
  Report,
  /// `S` — групповая операция.
  Group,
  /// `Y` — деструктор.
  Destructor,
  /// `O` — выбор.
  Choice,
  /// `P` — печать.
  Print,
  Unknown(String),
}
```

### `ReferenceType`

Rust: [`responses::ReferenceType`](../../src/responses.rs). Тип ссылки.

```rust
pub enum ReferenceType {
  /// `D` — default.
  Default,
  /// `T` — table of.
  TableOf,
  /// `R` — ref.
  Ref,
  Unknown(String),
}
```

### `Direction`

Rust: [`responses::Direction`](../../src/responses.rs). Направление параметра.

```rust
pub enum Direction {
  /// `D` — default.
  Default,
  /// `I` — in.
  In,
  /// `B` — in out.
  InOut,
  /// `O` — out.
  Out,
  Unknown(String),
}
```

### `ControlType`

Rust: [`responses::ControlType`](../../src/responses.rs). Тип элемента формы.
XML-коды — имена известных вариантов в верхнем регистре, например `GRIDCOL`.

```rust
pub enum ControlType {
  Form,
  Label,
  Text,
  Object,
  Check,
  Button,
  Subform,
  Line,
  Memo,
  Frame,
  Date,
  Variant,
  Array,
  Panel,
  Combo,
  Number,
  Depend,
  Tabbed,
  Grid,
  Gridcol,
  Table,
  Unknown(String),
}
```

### `ColumnBase`

Rust: [`responses::ColumnBase`](../../src/responses.rs). Базовый тип данных колонки.
XML-коды — имена известных вариантов в верхнем регистре, например `STRING`.

```rust
pub enum ColumnBase {
  Memo,
  Date,
  String,
  Number,
  Boolean,
  Reference,
  Collection,
  Ole,
  Null,
  State,
  Unknown(String),
}
```

### `Align`

Rust: [`responses::Align`](../../src/responses.rs). Выравнивание.

```rust
pub enum Align {
  Left,
  Center,
  Right,
  Unknown(String),
}
```

`0` соответствует выравниванию по левому краю, `1` по центру, `2` по правому краю.

### `Invisible`

Rust: [`responses::Invisible`](../../src/responses.rs). Видимость.

```rust
pub enum Invisible {
  Visible,
  Connection,
  Invisible,
  Unknown(String),
}
```

Код `0` означает «видимо», `2` означает «скрыто». Коду `1` соответствует вариант `Connection`.

### `Logging`

Rust: [`responses::Logging`](../../src/responses.rs). Логирование.

```rust
pub enum Logging {
  No,
  Yes,
  D,
  Unknown(String),
}
```

Код `0` отключает логирование, `1` включает его. `D` разбирается как отдельный вариант.
Например, `Logging="10"` разбирается как `Logging::Unknown("10".into())`.

### `BaseClassID`

Rust: [`responses::BaseClassID`](../../src/responses.rs). Тип справочника. Известный XML-код — `STRUCTURE`.

```rust
pub enum BaseClassID {
  Structure,
  Unknown(String),
}
```

## `Flags`

Rust: [`responses::Flags`](../../src/responses.rs). Строковые флаги, представленные массивом из 25 значений. При разборе принимаются цифры от `0` до `3`.
Цифры `0`, `1` и `2` обозначают выключенный, включённый и специальный режим соответственно.

```rust
#[serde(try_from = "String", into = "String")]
pub struct Flags([u8; 25]);
```
