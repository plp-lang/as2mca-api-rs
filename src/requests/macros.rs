// Field kinds define both Rust representations and the conversions between them.
macro_rules! request_field_type {
  (borrowed, $lt:lifetime, text) => { &$lt str };
  (owned, $lt:lifetime, text) => { String };
  (borrowed, $lt:lifetime, optional_text) => { Option<&$lt str> };
  (owned, $lt:lifetime, optional_text) => { Option<String> };
  ($mode:ident, $lt:lifetime, copy($ty:ty)) => { $ty };
  (borrowed, $lt:lifetime, slice($item:ty)) => { &$lt [$item] };
  (owned, $lt:lifetime, slice($item:ty)) => { Vec<$item> };
  (borrowed, $lt:lifetime, list($item:ident)) => { Vec<$item<$lt>> };
  (owned, $lt:lifetime, list($item:ident)) => { Vec<$item> };
  (borrowed, $lt:lifetime, nested($item:ident)) => { $item<$lt> };
  (owned, $lt:lifetime, nested($item:ident)) => { $item };
  (borrowed, $lt:lifetime, optional_nested($item:ident)) => { Option<$item<$lt>> };
  (owned, $lt:lifetime, optional_nested($item:ident)) => { Option<$item> };
}

macro_rules! borrow_request_field {
  ($value:expr, text) => {
    $value.as_str()
  };
  ($value:expr, optional_text) => {
    $value.as_deref()
  };
  ($value:expr, copy($ty:ty)) => {
    $value
  };
  ($value:expr, slice($item:ty)) => {
    $value.as_slice()
  };
  ($value:expr, list($item:ident)) => {
    $value.iter().map($item::as_borrowed).collect()
  };
  ($value:expr, nested($item:ident)) => {
    $value.as_borrowed()
  };
  ($value:expr, optional_nested($item:ident)) => {
    $value.as_ref().map($item::as_borrowed)
  };
}

macro_rules! own_request_field {
  ($value:expr, text) => {
    $value.to_owned()
  };
  ($value:expr, optional_text) => {
    $value.map(str::to_owned)
  };
  ($value:expr, copy($ty:ty)) => {
    $value
  };
  ($value:expr, slice($item:ty)) => {
    $value.to_vec()
  };
  ($value:expr, list($item:ident)) => {
    $value.into_iter().map($item::into_owned).collect()
  };
  ($value:expr, nested($item:ident)) => {
    $value.into_owned()
  };
  ($value:expr, optional_nested($item:ident)) => {
    $value.map($item::into_owned)
  };
}

macro_rules! own_typed_request {
  ($($qualifier:ident)?; $borrowed:ty, $owned:ty) => {
    impl Request<$borrowed> {
      /// Преобразует тело запроса во владеющий тип.
      #[must_use]
      pub $($qualifier)? fn into_owned(self) -> Request<$owned> {
        Request {
          body: self.body.into_owned(),
        }
      }
    }
  };
}

macro_rules! request_struct {
  (
    borrowed;
    $(#[$meta:meta])*
    borrowed [$(#[$borrowed:meta])*]
    pub struct $name:ident<$lt:lifetime> {
      $(
        $(#[$field_meta:meta])*
        pub $field:ident: $kind:ident $(($($item:tt)+))?,
      )*
    }
  ) => {
    $(#[$meta])*
    #[derive(Debug, Clone, PartialEq, Eq, Serialize)]
    // The derive cannot infer the lifetime bound from a type macro expanding to `&str`.
    #[serde(bound(deserialize = "'de: 'a"))]
    $(#[$borrowed])*
    pub struct $name<$lt> {
      $(
        $(#[$field_meta])*
        pub $field: request_field_type!(borrowed, $lt, $kind $(($($item)+))?),
      )*
    }

    impl $name<'_> {
      /// Преобразует запрос во владеющий тип, копируя заимствованные данные.
      #[must_use]
      pub fn into_owned(self) -> owned::$name {
        self.into()
      }
    }

    impl From<$name<'_>> for owned::$name {
      fn from(request: $name<'_>) -> Self {
        Self {
          $(
            $field: own_request_field!(request.$field, $kind $(($($item)+))?),
          )*
        }
      }
    }
  };
  (
    owned;
    $(#[$meta:meta])*
    borrowed [$(#[$borrowed:meta])*]
    pub struct $name:ident<$lt:lifetime> {
      $(
        $(#[$field_meta:meta])*
        pub $field:ident: $kind:ident $(($($item:tt)+))?,
      )*
    }
  ) => {
    $(#[$meta])*
    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub struct $name {
      $(
        $(#[$field_meta])*
        pub $field: request_field_type!(owned, $lt, $kind $(($($item)+))?),
      )*
    }

    impl $name {
      #[doc = "Преобразует запрос в клиентский тип без копирования строк."]
      #[doc = "Вложенные списки клиентских элементов при необходимости создаются заново."]
      #[must_use]
      #[allow(clippy::missing_const_for_fn, reason = "Request fields can evolve to require non-const conversions")]
      pub fn as_borrowed(&self) -> super::$name<'_> {
        super::$name {
          $(
            $field: borrow_request_field!(self.$field, $kind $(($($item)+))?),
          )*
        }
      }
    }
  };
}

macro_rules! request_enum {
  (
    borrowed; $(#[$meta:meta])* borrowed [$(#[$borrowed:meta])*]
    pub enum $name:ident<$lt:lifetime> {
      $(
        $(#[$variant_meta:meta])*
        borrowed [$(#[$variant_borrowed:meta])*]
        owned [$(#[$variant_owned:meta])*]
        $variant:ident($kind:ident($item:ident)),
      )*
    }
  ) => {
    $(#[$meta])*
    #[derive(Debug, Clone, PartialEq, Eq, Serialize)]
    $(#[$borrowed])*
    pub enum $name<$lt> {
      $(
        $(#[$variant_meta])*
        $(#[$variant_borrowed])*
        $variant(request_field_type!(borrowed, $lt, $kind($item))),
      )*
    }

    impl $name<'_> {
      /// Преобразует значение во владеющий тип, копируя заимствованные данные.
      #[must_use]
      pub fn into_owned(self) -> owned::$name {
        self.into()
      }
    }

    impl From<$name<'_>> for owned::$name {
      fn from(value: $name<'_>) -> Self {
        match value {
          $(
            $name::$variant(value) => Self::$variant(own_request_field!(value, $kind($item))),
          )*
        }
      }
    }
  };
  (
    owned; $(#[$meta:meta])* borrowed [$(#[$borrowed:meta])*]
    pub enum $name:ident<$lt:lifetime> {
      $(
        $(#[$variant_meta:meta])*
        borrowed [$(#[$variant_borrowed:meta])*]
        owned [$(#[$variant_owned:meta])*]
        $variant:ident($kind:ident($item:ident)),
      )*
    }
  ) => {
    $(#[$meta])*
    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub enum $name {
      $(
        $(#[$variant_meta])*
        $(#[$variant_owned])*
        $variant(request_field_type!(owned, $lt, $kind($item))),
      )*
    }

    impl $name {
      #[doc = "Преобразует значение в клиентский тип без копирования строк."]
      #[doc = "Вложенные списки клиентских элементов при необходимости создаются заново."]
      #[must_use]
      pub fn as_borrowed(&self) -> super::$name<'_> {
        match self {
          $(
            Self::$variant(value) => super::$name::$variant(borrow_request_field!(value, $kind($item))),
          )*
        }
      }
    }
  };
}

macro_rules! request_default {
  (borrowed, $name:ident, $value:expr) => {
    impl Default for $name<'_> {
      fn default() -> Self {
        $value
      }
    }
  };
  (owned, $name:ident, $value:expr) => {
    impl Default for $name {
      fn default() -> Self {
        $value
      }
    }
  };
}

macro_rules! request_default_text {
  (borrowed, $value:literal) => {
    $value
  };
  (owned, $value:literal) => {
    $value.to_owned()
  };
}

macro_rules! request_body {
  (borrowed; shared [$($shared:ident),* $(,)?]; paired [$($paired:ident),* $(,)?]) => {
    /// Команда в исходящем XML-запросе.
    #[derive(Debug, Clone, PartialEq, Eq, Serialize)]
    #[non_exhaustive]
    pub enum RequestBody<'a> {
      $($shared($shared),)*
      $($paired($paired<'a>),)*
    }

    impl RequestBody<'_> {
      /// Преобразует команду во владеющий тип, копируя заимствованные данные.
      #[must_use]
      pub fn into_owned(self) -> owned::RequestBody {
        self.into()
      }
    }

    impl From<RequestBody<'_>> for owned::RequestBody {
      fn from(body: RequestBody<'_>) -> Self {
        match body {
          $(RequestBody::$shared(value) => Self::$shared(value),)*
          $(RequestBody::$paired(value) => Self::$paired(value.into_owned()),)*
        }
      }
    }

    $(own_typed_request!(const; $shared, $shared);)*
    $(own_typed_request!(; $paired<'_>, owned::$paired);)*
  };
  (owned; shared [$($shared:ident),* $(,)?]; paired [$($paired:ident),* $(,)?]) => {
    /// Команда во входящем XML-запросе; вариант определяется по имени XML-элемента.
    #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
    #[non_exhaustive]
    pub enum RequestBody {
      $($shared($shared),)*
      $($paired($paired),)*
    }

    impl RequestBody {
      /// Преобразует команду в клиентский тип без копирования строк.
      ///
      /// Вложенные списки клиентских элементов при необходимости создаются заново.
      #[must_use]
      pub fn as_borrowed(&self) -> super::RequestBody<'_> {
        match self {
          $(Self::$shared(value) => super::RequestBody::$shared(value.as_borrowed()),)*
          $(Self::$paired(value) => super::RequestBody::$paired(value.as_borrowed()),)*
        }
      }
    }
  };
}
