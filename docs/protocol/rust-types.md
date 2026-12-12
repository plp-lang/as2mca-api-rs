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

## `MethodType`

Rust: [`responses::MethodType`](../../src/responses.rs). Тип операции.

```rust
pub enum MethodType {
  /// `C` — конструктор.
  #[serde(rename = "C")]
  Constructor,
  /// `G` — списочная операция.
  #[serde(rename = "G")]
  Batch,
  /// `M` — простая операция.
  #[serde(rename = "M")]
  Method,
  /// `R` — отчёт.
  #[serde(rename = "R")]
  Report,
  /// `S` — групповая операция.
  #[serde(rename = "S")]
  Group,
  /// `Y` — деструктор.
  #[serde(rename = "Y")]
  Destructor,
  /// `O` — выбор.
  #[serde(rename = "O")]
  Choice,
  /// `P` — печать.
  #[serde(rename = "P")]
  Print,
}
```

## `ReferenceType`

Rust: [`responses::ReferenceType`](../../src/responses.rs). Тип ссылки.

```rust
pub enum ReferenceType {
  /// default
  #[serde(rename = "D")]
  Default,
  /// `table of`
  #[serde(rename = "T")]
  TableOf,
  /// `ref`
  #[serde(rename = "R")]
  Ref,
}
```

## `Direction`

Rust: [`responses::Direction`](../../src/responses.rs). Направление параметра.

```rust
pub enum Direction {
  /// `default`
  #[serde(rename = "D")]
  Default,
  /// `in`
  #[serde(rename = "I")]
  In,
  /// `in out`
  #[serde(rename = "B")]
  InOut,
  /// `out`
  #[serde(rename = "O")]
  Out,
}
```

## `ControlType`

Rust: [`responses::ControlType`](../../src/responses.rs). Тип элемента формы.

```rust
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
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
}
```

## `ColumnBase`

Rust: [`responses::ColumnBase`](../../src/responses.rs). Базовый тип данных колонки.

```rust
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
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
}
```

## `Align`

Rust: [`responses::Align`](../../src/responses.rs). Выравнивание.

```rust
pub enum Align {
  #[serde(rename = "0")]
  Left = 0,
  #[serde(rename = "1")]
  Center = 1,
  #[serde(rename = "2")]
  Right = 2,
}
```

`0` соответствует выравниванию по левому краю, `1` по центру, `2` по правому краю.

## `Invisible`

Rust: [`responses::Invisible`](../../src/responses.rs). Видимость.

```rust
pub enum Invisible {
  #[serde(rename = "0")]
  Visible = 0,
  #[serde(rename = "1")]
  Connection = 1,
  #[serde(rename = "2")]
  Invisible = 2,
}
```

Код `0` означает «видимо», `2` означает «скрыто». Коду `1` соответствует вариант `Connection`.

## `Logging`

Rust: [`responses::Logging`](../../src/responses.rs). Логирование.

```rust
pub enum Logging {
  #[serde(rename = "0")]
  No,
  #[serde(rename = "1")]
  Yes,
  #[serde(rename = "D")]
  D,
}
```

Код `0` отключает логирование, `1` включает его. `D` разбирается как отдельный вариант.

## `BaseClassID`

Rust: [`responses::BaseClassID`](../../src/responses.rs). Тип справочника.

```rust
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BaseClassID {
  Structure,
}
```

## `Flags`

Rust: [`responses::Flags`](../../src/responses.rs). Строковые флаги, представленные массивом из 25 значений. При разборе принимаются цифры от `0` до `3`.
Цифры `0`, `1` и `2` обозначают выключенный, включённый и специальный режим соответственно.

```rust
#[serde(try_from = "String", into = "String")]
pub struct Flags([u8; 25]);
```
