#![deny(warnings)]
#[doc = "`AnyOfNull`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct AnyOfNull(pub ::std::option::Option<AnyOfNullInner>);
impl ::std::ops::Deref for AnyOfNull {
    type Target = ::std::option::Option<AnyOfNullInner>;
    fn deref(&self) -> &::std::option::Option<AnyOfNullInner> {
        &self.0
    }
}
impl ::std::convert::From<AnyOfNull> for ::std::option::Option<AnyOfNullInner> {
    fn from(value: AnyOfNull) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<AnyOfNullInner>> for AnyOfNull {
    fn from(value: ::std::option::Option<AnyOfNullInner>) -> Self {
        Self(value)
    }
}
#[doc = "`AnyOfNullInner`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum AnyOfNullInner {
    #[serde(rename = "clear")]
    Clear,
    #[serde(rename = "set")]
    Set,
}
impl ::std::fmt::Display for AnyOfNullInner {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Clear => f.write_str("clear"),
            Self::Set => f.write_str("set"),
        }
    }
}
impl ::std::str::FromStr for AnyOfNullInner {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "clear" => Ok(Self::Clear),
            "set" => Ok(Self::Set),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for AnyOfNullInner {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for AnyOfNullInner {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`EnumWithNull`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct EnumWithNull(pub ::std::option::Option<EnumWithNullInner>);
impl ::std::ops::Deref for EnumWithNull {
    type Target = ::std::option::Option<EnumWithNullInner>;
    fn deref(&self) -> &::std::option::Option<EnumWithNullInner> {
        &self.0
    }
}
impl ::std::convert::From<EnumWithNull> for ::std::option::Option<EnumWithNullInner> {
    fn from(value: EnumWithNull) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<EnumWithNullInner>> for EnumWithNull {
    fn from(value: ::std::option::Option<EnumWithNullInner>) -> Self {
        Self(value)
    }
}
#[doc = "`EnumWithNullInner`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum EnumWithNullInner {
    #[serde(rename = "clear")]
    Clear,
    #[serde(rename = "set")]
    Set,
}
impl ::std::fmt::Display for EnumWithNullInner {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Clear => f.write_str("clear"),
            Self::Set => f.write_str("set"),
        }
    }
}
impl ::std::str::FromStr for EnumWithNullInner {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "clear" => Ok(Self::Clear),
            "set" => Ok(Self::Set),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for EnumWithNullInner {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for EnumWithNullInner {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`SimpleUser`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default)]
pub struct SimpleUser {
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub login: ::std::option::Option<::std::string::String>,
}
impl SimpleUser {
    pub fn builder() -> builder::SimpleUser {
        Default::default()
    }
}
#[doc = "`TitledNullableObject`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct TitledNullableObject(pub ::std::option::Option<TitledNullableObjectInner>);
impl ::std::ops::Deref for TitledNullableObject {
    type Target = ::std::option::Option<TitledNullableObjectInner>;
    fn deref(&self) -> &::std::option::Option<TitledNullableObjectInner> {
        &self.0
    }
}
impl ::std::convert::From<TitledNullableObject>
    for ::std::option::Option<TitledNullableObjectInner>
{
    fn from(value: TitledNullableObject) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<TitledNullableObjectInner>>
    for TitledNullableObject
{
    fn from(value: ::std::option::Option<TitledNullableObjectInner>) -> Self {
        Self(value)
    }
}
#[doc = "`TitledNullableObjectInner`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
pub struct TitledNullableObjectInner {
    pub enabled_by: SimpleUser,
}
impl TitledNullableObjectInner {
    pub fn builder() -> builder::TitledNullableObjectInner {
        Default::default()
    }
}
#[doc = "`UntypedEnumWithNull`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct UntypedEnumWithNull(pub ::std::option::Option<UntypedEnumWithNullInner>);
impl ::std::ops::Deref for UntypedEnumWithNull {
    type Target = ::std::option::Option<UntypedEnumWithNullInner>;
    fn deref(&self) -> &::std::option::Option<UntypedEnumWithNullInner> {
        &self.0
    }
}
impl ::std::convert::From<UntypedEnumWithNull> for ::std::option::Option<UntypedEnumWithNullInner> {
    fn from(value: UntypedEnumWithNull) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<UntypedEnumWithNullInner>> for UntypedEnumWithNull {
    fn from(value: ::std::option::Option<UntypedEnumWithNullInner>) -> Self {
        Self(value)
    }
}
#[doc = "`UntypedEnumWithNullInner`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd,
)]
pub enum UntypedEnumWithNullInner {
    #[serde(rename = "clear")]
    Clear,
    #[serde(rename = "set")]
    Set,
}
impl ::std::fmt::Display for UntypedEnumWithNullInner {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Clear => f.write_str("clear"),
            Self::Set => f.write_str("set"),
        }
    }
}
impl ::std::str::FromStr for UntypedEnumWithNullInner {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "clear" => Ok(Self::Clear),
            "set" => Ok(Self::Set),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for UntypedEnumWithNullInner {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UntypedEnumWithNullInner {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = " Types for composing complex structures."]
pub mod builder {
    #[derive(Clone, Debug)]
    pub struct SimpleUser {
        login: ::std::result::Result<
            ::std::option::Option<::std::string::String>,
            ::std::string::String,
        >,
    }
    impl ::std::default::Default for SimpleUser {
        fn default() -> Self {
            Self {
                login: Ok(Default::default()),
            }
        }
    }
    impl SimpleUser {
        pub fn login<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.login = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for login: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<SimpleUser> for super::SimpleUser {
        type Error = super::error::ConversionError;
        fn try_from(
            value: SimpleUser,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                login: value.login?,
            })
        }
    }
    impl ::std::convert::From<super::SimpleUser> for SimpleUser {
        fn from(value: super::SimpleUser) -> Self {
            Self {
                login: Ok(value.login),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct TitledNullableObjectInner {
        enabled_by: ::std::result::Result<super::SimpleUser, ::std::string::String>,
    }
    impl ::std::default::Default for TitledNullableObjectInner {
        fn default() -> Self {
            Self {
                enabled_by: Err("no value supplied for enabled_by".to_string()),
            }
        }
    }
    impl TitledNullableObjectInner {
        pub fn enabled_by<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::SimpleUser>,
            T::Error: ::std::fmt::Display,
        {
            self.enabled_by = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for enabled_by: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<TitledNullableObjectInner> for super::TitledNullableObjectInner {
        type Error = super::error::ConversionError;
        fn try_from(
            value: TitledNullableObjectInner,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                enabled_by: value.enabled_by?,
            })
        }
    }
    impl ::std::convert::From<super::TitledNullableObjectInner> for TitledNullableObjectInner {
        fn from(value: super::TitledNullableObjectInner) -> Self {
            Self {
                enabled_by: Ok(value.enabled_by),
            }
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
