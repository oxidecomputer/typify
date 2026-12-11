#![deny(warnings)]
#[doc = "`ArrayBs`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Debug,
    Default,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[serde(transparent)]
pub struct ArrayBs(pub ::std::vec::Vec<bool>);
impl ::std::ops::Deref for ArrayBs {
    type Target = ::std::vec::Vec<bool>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl ::std::convert::From<ArrayBs> for ::std::vec::Vec<bool> {
    fn from(value: ArrayBs) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::vec::Vec<bool>> for ArrayBs {
    fn from(value: ::std::vec::Vec<bool>) -> Self {
        Self(value)
    }
}
#[doc = "`IntegerBs`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Default,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[serde(transparent)]
pub struct IntegerBs(pub u64);
impl ::std::ops::Deref for IntegerBs {
    type Target = u64;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl ::std::convert::From<IntegerBs> for u64 {
    fn from(value: IntegerBs) -> Self {
        value.0
    }
}
impl ::std::convert::From<u64> for IntegerBs {
    fn from(value: u64) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for IntegerBs {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for IntegerBs {
    type Err = <u64 as ::std::str::FromStr>::Err;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.parse()?))
    }
}
#[doc = "`ObjectBs`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Default,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub struct ObjectBs {
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub ok: ::std::option::Option<bool>,
}
impl ObjectBs {
    pub fn builder() -> builder::ObjectBs {
        ::std::default::Default::default()
    }
}
#[doc = " Types for composing complex structures."]
pub mod builder {
    #[derive(Clone, Debug)]
    pub struct ObjectBs {
        ok: ::std::result::Result<::std::option::Option<bool>, ::std::string::String>,
    }
    impl ::std::default::Default for ObjectBs {
        fn default() -> Self {
            Self {
                ok: Ok(::std::default::Default::default()),
            }
        }
    }
    impl ObjectBs {
        pub fn ok<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<bool>>,
            T::Error: ::std::fmt::Display,
        {
            self.ok = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for ok: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<ObjectBs> for super::ObjectBs {
        type Error = super::error::ConversionError;
        fn try_from(value: ObjectBs) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self { ok: value.ok? })
        }
    }
    impl ::std::convert::From<super::ObjectBs> for ObjectBs {
        fn from(value: super::ObjectBs) -> Self {
            Self { ok: Ok(value.ok) }
        }
    }
}
#[doc = " Error types."]
pub mod error {
    #[doc = r" Error from a `TryFrom` or `FromStr` implementation."]
    pub struct ConversionError(::std::borrow::Cow<'static, str>);
    impl ::std::error::Error for ConversionError {}
    impl ::std::fmt::Display for ConversionError {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> Result<(), ::std::fmt::Error> {
            ::std::fmt::Display::fmt(&self.0, f)
        }
    }
    impl ::std::fmt::Debug for ConversionError {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> Result<(), ::std::fmt::Error> {
            ::std::fmt::Debug::fmt(&self.0, f)
        }
    }
    impl From<&'static str> for ConversionError {
        fn from(value: &'static str) -> Self {
            Self(value.into())
        }
    }
    impl From<String> for ConversionError {
        fn from(value: String) -> Self {
            Self(value.into())
        }
    }
}
fn main() {}
