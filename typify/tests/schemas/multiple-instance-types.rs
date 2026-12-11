#![deny(warnings)]
#[doc = "`IntOrStr`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[serde(untagged)]
pub enum IntOrStr {
    Integer(i64),
    String(::std::string::String),
}
impl ::std::convert::From<i64> for IntOrStr {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
impl ::std::fmt::Display for IntOrStr {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Integer(x) => x.fmt(f),
            Self::String(x) => x.fmt(f),
        }
    }
}
#[doc = "`OneOfSeveral`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Eq, PartialEq)]
#[serde(untagged)]
pub enum OneOfSeveral {
    Null,
    Boolean(bool),
    Integer(i64),
    String(::std::string::String),
    Array(::std::vec::Vec<::serde_json::Value>),
    Object(::serde_json::Map<::std::string::String, ::serde_json::Value>),
}
impl ::std::convert::From<bool> for OneOfSeveral {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}
impl ::std::convert::From<i64> for OneOfSeveral {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
impl ::std::convert::From<::std::vec::Vec<::serde_json::Value>> for OneOfSeveral {
    fn from(value: ::std::vec::Vec<::serde_json::Value>) -> Self {
        Self::Array(value)
    }
}
impl ::std::convert::From<::serde_json::Map<::std::string::String, ::serde_json::Value>>
    for OneOfSeveral
{
    fn from(value: ::serde_json::Map<::std::string::String, ::serde_json::Value>) -> Self {
        Self::Object(value)
    }
}
#[doc = "`ReallyJustNull`"]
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
pub struct ReallyJustNull(pub ());
impl ::std::ops::Deref for ReallyJustNull {
    type Target = ();
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl ::std::convert::From<ReallyJustNull> for () {
    fn from(value: ReallyJustNull) -> Self {
        value.0
    }
}
impl ::std::convert::From<()> for ReallyJustNull {
    fn from(value: ()) -> Self {
        Self(value)
    }
}
#[doc = "`SeriouslyAnything`"]
#[derive(
    :: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default, Eq, Hash, PartialEq,
)]
#[serde(transparent)]
pub struct SeriouslyAnything(pub ::serde_json::Value);
impl ::std::ops::Deref for SeriouslyAnything {
    type Target = ::serde_json::Value;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl ::std::convert::From<SeriouslyAnything> for ::serde_json::Value {
    fn from(value: SeriouslyAnything) -> Self {
        value.0
    }
}
impl ::std::convert::From<::serde_json::Value> for SeriouslyAnything {
    fn from(value: ::serde_json::Value) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for SeriouslyAnything {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for SeriouslyAnything {
    type Err = <::serde_json::Value as ::std::str::FromStr>::Err;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.parse()?))
    }
}
#[doc = "`YesNoMaybe`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
#[serde(untagged)]
pub enum YesNoMaybe {
    Boolean(bool),
    Object {
        #[serde(
            default,
            deserialize_with = "::json_serde::deserialize_some",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        value: ::std::option::Option<::std::string::String>,
    },
}
impl ::std::convert::From<bool> for YesNoMaybe {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}
fn main() {}
