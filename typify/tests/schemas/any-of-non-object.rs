#![deny(warnings)]
#[doc = "A requirement, optionally accompanied by archive hashes."]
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
pub enum BuildConstraint {
    Requirement(Requirement),
    Object {
        hashes: ::std::vec::Vec<::std::string::String>,
        requirement: Requirement,
    },
}
impl ::std::convert::From<Requirement> for BuildConstraint {
    fn from(value: Requirement) -> Self {
        Self::Requirement(value)
    }
}
#[doc = "`DocstringCodeLineWidth`"]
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
#[serde(untagged)]
pub enum DocstringCodeLineWidth {
    Variant0(LineWidth),
    Variant1(DocstringCodeLineWidthVariant1),
}
impl ::std::convert::From<LineWidth> for DocstringCodeLineWidth {
    fn from(value: LineWidth) -> Self {
        Self::Variant0(value)
    }
}
impl ::std::convert::From<DocstringCodeLineWidthVariant1> for DocstringCodeLineWidth {
    fn from(value: DocstringCodeLineWidthVariant1) -> Self {
        Self::Variant1(value)
    }
}
impl ::std::convert::TryFrom<&str> for DocstringCodeLineWidth {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for DocstringCodeLineWidth {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::fmt::Display for DocstringCodeLineWidth {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Variant0(x) => x.fmt(f),
            Self::Variant1(x) => x.fmt(f),
        }
    }
}
impl ::std::str::FromStr for DocstringCodeLineWidth {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if let Ok(v) = value.parse() {
            Ok(Self::Variant0(v))
        } else if let Ok(v) = value.parse() {
            Ok(Self::Variant1(v))
        } else {
            Err("string conversion failed for all variants".into())
        }
    }
}
#[doc = "Respect the line length limit of the surrounding code."]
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
pub enum DocstringCodeLineWidthVariant1 {
    #[serde(rename = "dynamic")]
    Dynamic,
}
impl ::std::convert::TryFrom<&str> for DocstringCodeLineWidthVariant1 {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for DocstringCodeLineWidthVariant1 {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::fmt::Display for DocstringCodeLineWidthVariant1 {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Dynamic => f.write_str("dynamic"),
        }
    }
}
impl ::std::str::FromStr for DocstringCodeLineWidthVariant1 {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "dynamic" => Ok(Self::Dynamic),
            _ => Err("invalid value".into()),
        }
    }
}
#[doc = "Map keys constrained by an anyOf, directly and through a reference."]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Default, Eq, PartialEq)]
pub struct Env {
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub direct: ::std::collections::HashMap<EnvDirectKey, ::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub referenced: ::std::collections::HashMap<EnvKey, ::std::string::String>,
}
impl Env {
    pub fn builder() -> builder::Env {
        ::std::default::Default::default()
    }
}
#[doc = "`EnvDirectKey`"]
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
pub enum EnvDirectKey {
    Variant0(EnvDirectKeyVariant0),
    Variant1(EnvDirectKeyVariant1),
}
impl ::std::convert::From<EnvDirectKeyVariant0> for EnvDirectKey {
    fn from(value: EnvDirectKeyVariant0) -> Self {
        Self::Variant0(value)
    }
}
impl ::std::convert::From<EnvDirectKeyVariant1> for EnvDirectKey {
    fn from(value: EnvDirectKeyVariant1) -> Self {
        Self::Variant1(value)
    }
}
impl ::std::convert::TryFrom<&str> for EnvDirectKey {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for EnvDirectKey {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::fmt::Display for EnvDirectKey {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Variant0(x) => x.fmt(f),
            Self::Variant1(x) => x.fmt(f),
        }
    }
}
impl ::std::str::FromStr for EnvDirectKey {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if let Ok(v) = value.parse() {
            Ok(Self::Variant0(v))
        } else if let Ok(v) = value.parse() {
            Ok(Self::Variant1(v))
        } else {
            Err("string conversion failed for all variants".into())
        }
    }
}
#[doc = "`EnvDirectKeyVariant0`"]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct EnvDirectKeyVariant0(::std::string::String);
impl ::std::ops::Deref for EnvDirectKeyVariant0 {
    type Target = ::std::string::String;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl ::std::convert::From<EnvDirectKeyVariant0> for ::std::string::String {
    fn from(value: EnvDirectKeyVariant0) -> Self {
        value.0
    }
}
impl ::std::convert::TryFrom<&str> for EnvDirectKeyVariant0 {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
            ::std::sync::LazyLock::new(|| ::regress::Regex::with_flags("^[^$]", "u").unwrap());
        if PATTERN.find(value).is_none() {
            return Err("doesn't match pattern \"^[^$]\"".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for EnvDirectKeyVariant0 {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl ::std::fmt::Display for EnvDirectKeyVariant0 {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for EnvDirectKeyVariant0 {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl<'de> ::serde::Deserialize<'de> for EnvDirectKeyVariant0 {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(::std::string::String::deserialize(deserializer)?)
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "`EnvDirectKeyVariant1`"]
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
pub enum EnvDirectKeyVariant1 {
    #[serde(rename = "$schema")]
    Schema,
    #[serde(rename = "$comment")]
    Comment,
}
impl ::std::convert::TryFrom<&str> for EnvDirectKeyVariant1 {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for EnvDirectKeyVariant1 {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::fmt::Display for EnvDirectKeyVariant1 {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Schema => f.write_str("$schema"),
            Self::Comment => f.write_str("$comment"),
        }
    }
}
impl ::std::str::FromStr for EnvDirectKeyVariant1 {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "$schema" => Ok(Self::Schema),
            "$comment" => Ok(Self::Comment),
            _ => Err("invalid value".into()),
        }
    }
}
#[doc = "`EnvKey`"]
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
pub enum EnvKey {
    Variant0(EnvKeyVariant0),
    Variant1(EnvKeyVariant1),
}
impl ::std::convert::From<EnvKeyVariant0> for EnvKey {
    fn from(value: EnvKeyVariant0) -> Self {
        Self::Variant0(value)
    }
}
impl ::std::convert::From<EnvKeyVariant1> for EnvKey {
    fn from(value: EnvKeyVariant1) -> Self {
        Self::Variant1(value)
    }
}
impl ::std::convert::TryFrom<&str> for EnvKey {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for EnvKey {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::fmt::Display for EnvKey {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Variant0(x) => x.fmt(f),
            Self::Variant1(x) => x.fmt(f),
        }
    }
}
impl ::std::str::FromStr for EnvKey {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if let Ok(v) = value.parse() {
            Ok(Self::Variant0(v))
        } else if let Ok(v) = value.parse() {
            Ok(Self::Variant1(v))
        } else {
            Err("string conversion failed for all variants".into())
        }
    }
}
#[doc = "`EnvKeyVariant0`"]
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
pub enum EnvKeyVariant0 {
    #[serde(rename = "$schema")]
    Schema,
}
impl ::std::convert::TryFrom<&str> for EnvKeyVariant0 {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for EnvKeyVariant0 {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::fmt::Display for EnvKeyVariant0 {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Schema => f.write_str("$schema"),
        }
    }
}
impl ::std::str::FromStr for EnvKeyVariant0 {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "$schema" => Ok(Self::Schema),
            _ => Err("invalid value".into()),
        }
    }
}
#[doc = "`EnvKeyVariant1`"]
#[derive(:: serde :: Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct EnvKeyVariant1(::std::string::String);
impl ::std::ops::Deref for EnvKeyVariant1 {
    type Target = ::std::string::String;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl ::std::convert::From<EnvKeyVariant1> for ::std::string::String {
    fn from(value: EnvKeyVariant1) -> Self {
        value.0
    }
}
impl ::std::convert::TryFrom<&str> for EnvKeyVariant1 {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
            ::std::sync::LazyLock::new(|| ::regress::Regex::with_flags("^[A-Z_]+$", "u").unwrap());
        if PATTERN.find(value).is_none() {
            return Err("doesn't match pattern \"^[A-Z_]+$\"".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for EnvKeyVariant1 {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl ::std::fmt::Display for EnvKeyVariant1 {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for EnvKeyVariant1 {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl<'de> ::serde::Deserialize<'de> for EnvKeyVariant1 {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(::std::string::String::deserialize(deserializer)?)
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
#[doc = "`LineWidth`"]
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
#[serde(transparent)]
pub struct LineWidth(pub ::std::num::NonZeroU16);
impl ::std::ops::Deref for LineWidth {
    type Target = ::std::num::NonZeroU16;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl ::std::convert::From<LineWidth> for ::std::num::NonZeroU16 {
    fn from(value: LineWidth) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::num::NonZeroU16> for LineWidth {
    fn from(value: ::std::num::NonZeroU16) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for LineWidth {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for LineWidth {
    type Err = <::std::num::NonZeroU16 as ::std::str::FromStr>::Err;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.parse()?))
    }
}
#[doc = "A free-form platform name, or one of the well-known ones."]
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
pub enum PythonPlatform {
    Variant0(::std::string::String),
    Variant1(PythonPlatformVariant1),
    Variant2(PythonPlatformVariant2),
}
impl ::std::convert::From<PythonPlatformVariant1> for PythonPlatform {
    fn from(value: PythonPlatformVariant1) -> Self {
        Self::Variant1(value)
    }
}
impl ::std::convert::From<PythonPlatformVariant2> for PythonPlatform {
    fn from(value: PythonPlatformVariant2) -> Self {
        Self::Variant2(value)
    }
}
impl ::std::fmt::Display for PythonPlatform {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Variant0(x) => x.fmt(f),
            Self::Variant1(x) => x.fmt(f),
            Self::Variant2(x) => x.fmt(f),
        }
    }
}
#[doc = "Do not make any assumptions about the target platform."]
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
pub enum PythonPlatformVariant1 {
    #[serde(rename = "all")]
    All,
}
impl ::std::convert::TryFrom<&str> for PythonPlatformVariant1 {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for PythonPlatformVariant1 {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::fmt::Display for PythonPlatformVariant1 {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::All => f.write_str("all"),
        }
    }
}
impl ::std::str::FromStr for PythonPlatformVariant1 {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "all" => Ok(Self::All),
            _ => Err("invalid value".into()),
        }
    }
}
#[doc = "`PythonPlatformVariant2`"]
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
pub enum PythonPlatformVariant2 {
    #[serde(rename = "linux")]
    Linux,
}
impl ::std::convert::TryFrom<&str> for PythonPlatformVariant2 {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for PythonPlatformVariant2 {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::fmt::Display for PythonPlatformVariant2 {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Linux => f.write_str("linux"),
        }
    }
}
impl ::std::str::FromStr for PythonPlatformVariant2 {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "linux" => Ok(Self::Linux),
            _ => Err("invalid value".into()),
        }
    }
}
#[doc = "`Requirement`"]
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
pub struct Requirement(pub ::std::string::String);
impl ::std::ops::Deref for Requirement {
    type Target = ::std::string::String;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl ::std::convert::From<Requirement> for ::std::string::String {
    fn from(value: Requirement) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Requirement {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for Requirement {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for Requirement {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
#[doc = "Two subschemas can be objects, so this stays a struct of flattened members."]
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
pub struct TwoObjects {
    #[serde(flatten)]
    pub subtype_0: ::std::option::Option<TwoObjectsSubtype0>,
    #[serde(flatten)]
    pub subtype_1: ::std::option::Option<TwoObjectsSubtype1>,
}
impl TwoObjects {
    pub fn builder() -> builder::TwoObjects {
        ::std::default::Default::default()
    }
}
#[doc = "`TwoObjectsSubtype0`"]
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
pub struct TwoObjectsSubtype0 {
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub a: ::std::option::Option<::std::string::String>,
}
impl TwoObjectsSubtype0 {
    pub fn builder() -> builder::TwoObjectsSubtype0 {
        ::std::default::Default::default()
    }
}
#[doc = "`TwoObjectsSubtype1`"]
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
pub struct TwoObjectsSubtype1 {
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub b: ::std::option::Option<::std::string::String>,
}
impl TwoObjectsSubtype1 {
    pub fn builder() -> builder::TwoObjectsSubtype1 {
        ::std::default::Default::default()
    }
}
#[doc = " Types for composing complex structures."]
pub mod builder {
    #[derive(Clone, Debug)]
    pub struct Env {
        direct: ::std::result::Result<
            ::std::collections::HashMap<super::EnvDirectKey, ::std::string::String>,
            ::std::string::String,
        >,
        referenced: ::std::result::Result<
            ::std::collections::HashMap<super::EnvKey, ::std::string::String>,
            ::std::string::String,
        >,
    }
    impl ::std::default::Default for Env {
        fn default() -> Self {
            Self {
                direct: Ok(::std::default::Default::default()),
                referenced: Ok(::std::default::Default::default()),
            }
        }
    }
    impl Env {
        pub fn direct<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<
                ::std::collections::HashMap<super::EnvDirectKey, ::std::string::String>,
            >,
            T::Error: ::std::fmt::Display,
        {
            self.direct = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for direct: {e}"));
            self
        }
        pub fn referenced<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<
                ::std::collections::HashMap<super::EnvKey, ::std::string::String>,
            >,
            T::Error: ::std::fmt::Display,
        {
            self.referenced = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for referenced: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<Env> for super::Env {
        type Error = super::error::ConversionError;
        fn try_from(value: Env) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                direct: value.direct?,
                referenced: value.referenced?,
            })
        }
    }
    impl ::std::convert::From<super::Env> for Env {
        fn from(value: super::Env) -> Self {
            Self {
                direct: Ok(value.direct),
                referenced: Ok(value.referenced),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct TwoObjects {
        subtype_0: ::std::result::Result<
            ::std::option::Option<super::TwoObjectsSubtype0>,
            ::std::string::String,
        >,
        subtype_1: ::std::result::Result<
            ::std::option::Option<super::TwoObjectsSubtype1>,
            ::std::string::String,
        >,
    }
    impl ::std::default::Default for TwoObjects {
        fn default() -> Self {
            Self {
                subtype_0: Ok(::std::default::Default::default()),
                subtype_1: Ok(::std::default::Default::default()),
            }
        }
    }
    impl TwoObjects {
        pub fn subtype_0<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::TwoObjectsSubtype0>>,
            T::Error: ::std::fmt::Display,
        {
            self.subtype_0 = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for subtype_0: {e}"));
            self
        }
        pub fn subtype_1<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::TwoObjectsSubtype1>>,
            T::Error: ::std::fmt::Display,
        {
            self.subtype_1 = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for subtype_1: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<TwoObjects> for super::TwoObjects {
        type Error = super::error::ConversionError;
        fn try_from(
            value: TwoObjects,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                subtype_0: value.subtype_0?,
                subtype_1: value.subtype_1?,
            })
        }
    }
    impl ::std::convert::From<super::TwoObjects> for TwoObjects {
        fn from(value: super::TwoObjects) -> Self {
            Self {
                subtype_0: Ok(value.subtype_0),
                subtype_1: Ok(value.subtype_1),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct TwoObjectsSubtype0 {
        a: ::std::result::Result<
            ::std::option::Option<::std::string::String>,
            ::std::string::String,
        >,
    }
    impl ::std::default::Default for TwoObjectsSubtype0 {
        fn default() -> Self {
            Self {
                a: Ok(::std::default::Default::default()),
            }
        }
    }
    impl TwoObjectsSubtype0 {
        pub fn a<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.a = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for a: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<TwoObjectsSubtype0> for super::TwoObjectsSubtype0 {
        type Error = super::error::ConversionError;
        fn try_from(
            value: TwoObjectsSubtype0,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self { a: value.a? })
        }
    }
    impl ::std::convert::From<super::TwoObjectsSubtype0> for TwoObjectsSubtype0 {
        fn from(value: super::TwoObjectsSubtype0) -> Self {
            Self { a: Ok(value.a) }
        }
    }
    #[derive(Clone, Debug)]
    pub struct TwoObjectsSubtype1 {
        b: ::std::result::Result<
            ::std::option::Option<::std::string::String>,
            ::std::string::String,
        >,
    }
    impl ::std::default::Default for TwoObjectsSubtype1 {
        fn default() -> Self {
            Self {
                b: Ok(::std::default::Default::default()),
            }
        }
    }
    impl TwoObjectsSubtype1 {
        pub fn b<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.b = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for b: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<TwoObjectsSubtype1> for super::TwoObjectsSubtype1 {
        type Error = super::error::ConversionError;
        fn try_from(
            value: TwoObjectsSubtype1,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self { b: value.b? })
        }
    }
    impl ::std::convert::From<super::TwoObjectsSubtype1> for TwoObjectsSubtype1 {
        fn from(value: super::TwoObjectsSubtype1) -> Self {
            Self { b: Ok(value.b) }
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
