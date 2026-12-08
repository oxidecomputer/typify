#![deny(warnings)]
#[doc = "`AdjacentUnitDescription`"]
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
    schemars :: JsonSchema,
)]
#[serde(tag = "action", content = "seconds")]
pub enum AdjacentUnitDescription {
    #[doc = "a unit variant"]
    #[serde(rename = "off")]
    Off,
    #[doc = "a variant with content"]
    #[serde(rename = "wait")]
    Wait(u32),
}
impl ::std::convert::From<u32> for AdjacentUnitDescription {
    fn from(value: u32) -> Self {
        Self::Wait(value)
    }
}
#[doc = "`AlternativeEnum`"]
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
    schemars :: JsonSchema,
)]
pub enum AlternativeEnum {
    Choice1,
    #[default]
    Choice2,
    Choice3,
}
impl ::std::fmt::Display for AlternativeEnum {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Choice1 => f.write_str("Choice1"),
            Self::Choice2 => f.write_str("Choice2"),
            Self::Choice3 => f.write_str("Choice3"),
        }
    }
}
impl ::std::str::FromStr for AlternativeEnum {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "Choice1" => Ok(Self::Choice1),
            "Choice2" => Ok(Self::Choice2),
            "Choice3" => Ok(Self::Choice3),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for AlternativeEnum {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for AlternativeEnum {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`AnyOfNoStrings`"]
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
    schemars :: JsonSchema,
)]
#[serde(deny_unknown_fields)]
pub enum AnyOfNoStrings {}
#[doc = "`AnyOfNothing`"]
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
    schemars :: JsonSchema,
)]
#[serde(deny_unknown_fields)]
pub enum AnyOfNothing {}
#[doc = "`BlockSize`"]
#[derive(
    :: serde :: Serialize, Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd,
)]
#[serde(transparent)]
pub struct BlockSize(i64);
impl ::std::ops::Deref for BlockSize {
    type Target = i64;
    fn deref(&self) -> &i64 {
        &self.0
    }
}
impl ::std::convert::From<BlockSize> for i64 {
    fn from(value: BlockSize) -> Self {
        value.0
    }
}
impl ::std::fmt::Display for BlockSize {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for BlockSize {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value
            .parse::<i64>()
            .map_err(|e| ::std::string::ToString::to_string(&e).into())
            .and_then(Self::try_from)
    }
}
impl ::std::convert::TryFrom<i64> for BlockSize {
    type Error = self::error::ConversionError;
    fn try_from(value: i64) -> ::std::result::Result<Self, self::error::ConversionError> {
        if ![512_i64, 2048_i64, 4096_i64].contains(&value) {
            Err("invalid value".into())
        } else {
            Ok(Self(value))
        }
    }
}
impl<'de> ::serde::Deserialize<'de> for BlockSize {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        Self::try_from(<i64>::deserialize(deserializer)?)
            .map_err(|e| <D::Error as ::serde::de::Error>::custom(e.to_string()))
    }
}
impl ::schemars::JsonSchema for BlockSize {
    fn schema_name() -> ::std::string::String {
        "BlockSize".to_string()
    }
    fn json_schema(g: &mut ::schemars::r#gen::SchemaGenerator) -> ::schemars::schema::Schema {
        let mut schema = <i64 as ::schemars::JsonSchema>::json_schema(g).into_object();
        schema.enum_values = ::std::option::Option::Some(
            [
                ::serde_json::Value::Number(::serde_json::Number::from(512i64)),
                ::serde_json::Value::Number(::serde_json::Number::from(2048i64)),
                ::serde_json::Value::Number(::serde_json::Number::from(4096i64)),
            ]
            .into_iter()
            .collect(),
        );
        schema.into()
    }
}
#[doc = "`CommentedVariants`"]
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
    schemars :: JsonSchema,
)]
pub enum CommentedVariants {
    #[doc = "An A"]
    A,
    #[doc = "A B"]
    B,
    #[doc = "a pirate's favorite letter"]
    C,
}
impl ::std::fmt::Display for CommentedVariants {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::A => f.write_str("A"),
            Self::B => f.write_str("B"),
            Self::C => f.write_str("C"),
        }
    }
}
impl ::std::str::FromStr for CommentedVariants {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "A" => Ok(Self::A),
            "B" => Ok(Self::B),
            "C" => Ok(Self::C),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CommentedVariants {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CommentedVariants {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`ConstInteger`"]
#[derive(
    :: serde :: Serialize, Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd,
)]
#[serde(transparent)]
pub struct ConstInteger(i64);
impl ::std::ops::Deref for ConstInteger {
    type Target = i64;
    fn deref(&self) -> &i64 {
        &self.0
    }
}
impl ::std::convert::From<ConstInteger> for i64 {
    fn from(value: ConstInteger) -> Self {
        value.0
    }
}
impl ::std::fmt::Display for ConstInteger {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for ConstInteger {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value
            .parse::<i64>()
            .map_err(|e| ::std::string::ToString::to_string(&e).into())
            .and_then(Self::try_from)
    }
}
impl ::std::convert::TryFrom<i64> for ConstInteger {
    type Error = self::error::ConversionError;
    fn try_from(value: i64) -> ::std::result::Result<Self, self::error::ConversionError> {
        if ![42_i64].contains(&value) {
            Err("invalid value".into())
        } else {
            Ok(Self(value))
        }
    }
}
impl<'de> ::serde::Deserialize<'de> for ConstInteger {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        Self::try_from(<i64>::deserialize(deserializer)?)
            .map_err(|e| <D::Error as ::serde::de::Error>::custom(e.to_string()))
    }
}
impl ::schemars::JsonSchema for ConstInteger {
    fn schema_name() -> ::std::string::String {
        "ConstInteger".to_string()
    }
    fn json_schema(g: &mut ::schemars::r#gen::SchemaGenerator) -> ::schemars::schema::Schema {
        let mut schema = <i64 as ::schemars::JsonSchema>::json_schema(g).into_object();
        schema.enum_values = ::std::option::Option::Some(
            [::serde_json::Value::Number(::serde_json::Number::from(
                42i64,
            ))]
            .into_iter()
            .collect(),
        );
        schema.into()
    }
}
#[doc = "`ConstProperty`"]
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
    schemars :: JsonSchema,
)]
pub struct ConstProperty {
    #[doc = "always a widget"]
    #[serde(default = "defaults::const_property_kind")]
    pub kind: ConstPropertyKind,
}
impl ::std::default::Default for ConstProperty {
    fn default() -> Self {
        Self {
            kind: defaults::const_property_kind(),
        }
    }
}
impl ConstProperty {
    pub fn builder() -> builder::ConstProperty {
        Default::default()
    }
}
#[doc = "always a widget"]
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
    schemars :: JsonSchema,
)]
pub enum ConstPropertyKind {
    #[serde(rename = "widget")]
    #[default]
    Widget,
}
impl ::std::fmt::Display for ConstPropertyKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Widget => f.write_str("widget"),
        }
    }
}
impl ::std::str::FromStr for ConstPropertyKind {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "widget" => Ok(Self::Widget),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ConstPropertyKind {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ConstPropertyKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`ConstString`"]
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
    schemars :: JsonSchema,
)]
pub enum ConstString {
    #[serde(rename = "fixed")]
    Fixed,
}
impl ::std::fmt::Display for ConstString {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Fixed => f.write_str("fixed"),
        }
    }
}
impl ::std::str::FromStr for ConstString {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "fixed" => Ok(Self::Fixed),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ConstString {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ConstString {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`DiskAttachment`"]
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
    schemars :: JsonSchema,
)]
pub struct DiskAttachment {
    pub alternate: AlternativeEnum,
    pub state: DiskAttachmentState,
}
impl DiskAttachment {
    pub fn builder() -> builder::DiskAttachment {
        Default::default()
    }
}
#[doc = "`DiskAttachmentState`"]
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
    schemars :: JsonSchema,
)]
pub enum DiskAttachmentState {
    #[default]
    Detached,
    Destroyed,
    Faulted,
}
impl ::std::fmt::Display for DiskAttachmentState {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Detached => f.write_str("Detached"),
            Self::Destroyed => f.write_str("Destroyed"),
            Self::Faulted => f.write_str("Faulted"),
        }
    }
}
impl ::std::str::FromStr for DiskAttachmentState {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "Detached" => Ok(Self::Detached),
            "Destroyed" => Ok(Self::Destroyed),
            "Faulted" => Ok(Self::Faulted),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for DiskAttachmentState {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for DiskAttachmentState {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`EmptyObject`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Debug,
    Default,
    Eq,
    PartialEq,
    schemars :: JsonSchema,
)]
pub struct EmptyObject {
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub prop: ::std::option::Option<EmptyObjectProp>,
}
impl EmptyObject {
    pub fn builder() -> builder::EmptyObject {
        Default::default()
    }
}
#[doc = "`EmptyObjectProp`"]
#[derive(:: serde :: Serialize, Clone, Debug, Default, Eq, PartialEq)]
#[serde(transparent)]
pub struct EmptyObjectProp(::serde_json::Map<::std::string::String, ::serde_json::Value>);
impl ::std::ops::Deref for EmptyObjectProp {
    type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
    fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
        &self.0
    }
}
impl ::std::convert::From<EmptyObjectProp>
    for ::serde_json::Map<::std::string::String, ::serde_json::Value>
{
    fn from(value: EmptyObjectProp) -> Self {
        value.0
    }
}
impl ::std::convert::TryFrom<::serde_json::Map<::std::string::String, ::serde_json::Value>>
    for EmptyObjectProp
{
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if ![[].into_iter().collect()].contains(&value) {
            Err("invalid value".into())
        } else {
            Ok(Self(value))
        }
    }
}
impl<'de> ::serde::Deserialize<'de> for EmptyObjectProp {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        Self::try_from(<::serde_json::Map<
            ::std::string::String,
            ::serde_json::Value,
        >>::deserialize(deserializer)?)
        .map_err(|e| <D::Error as ::serde::de::Error>::custom(e.to_string()))
    }
}
impl ::schemars::JsonSchema for EmptyObjectProp {
    fn schema_name() -> ::std::string::String {
        "EmptyObjectProp".to_string()
    }
    fn json_schema(g: &mut ::schemars::r#gen::SchemaGenerator) -> ::schemars::schema::Schema {
        let mut schema = < :: serde_json :: Map < :: std :: string :: String , :: serde_json :: Value > as :: schemars :: JsonSchema > :: json_schema (g) . into_object () ;
        schema.enum_values = ::std::option::Option::Some(
            [::serde_json::Value::Object(
                ::serde_json::Map::from_iter([]),
            )]
            .into_iter()
            .collect(),
        );
        schema.into()
    }
}
#[doc = "`EnumAndConstant`"]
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
    schemars :: JsonSchema,
)]
#[serde(tag = "petType")]
pub enum EnumAndConstant {
    #[serde(rename = "dog")]
    Dog { bark: ::std::string::String },
    #[serde(rename = "cat")]
    Cat { purr: ::std::string::String },
    #[serde(rename = "monkey")]
    Monkey { help: ::std::string::String },
    #[serde(rename = "fish")]
    Fish { float: ::std::string::String },
}
#[doc = "`InternalUnitDescription`"]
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
    schemars :: JsonSchema,
)]
#[serde(tag = "kind")]
pub enum InternalUnitDescription {
    #[doc = "a unit variant"]
    #[serde(rename = "off")]
    Off,
    #[doc = "a struct variant"]
    #[serde(rename = "wait")]
    Wait {
        reason: ::std::string::String,
        seconds: u32,
    },
}
#[doc = "`IpNet`"]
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
    schemars :: JsonSchema,
)]
#[serde(untagged)]
pub enum IpNet {
    V4(Ipv4Net),
    V6(Ipv6Net),
}
impl ::std::fmt::Display for IpNet {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::V4(x) => x.fmt(f),
            Self::V6(x) => x.fmt(f),
        }
    }
}
impl ::std::str::FromStr for IpNet {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        if let Ok(v) = value.parse() {
            Ok(Self::V4(v))
        } else if let Ok(v) = value.parse() {
            Ok(Self::V6(v))
        } else {
            Err("string conversion failed for all variants".into())
        }
    }
}
impl ::std::convert::TryFrom<&str> for IpNet {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for IpNet {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::From<Ipv4Net> for IpNet {
    fn from(value: Ipv4Net) -> Self {
        Self::V4(value)
    }
}
impl ::std::convert::From<Ipv6Net> for IpNet {
    fn from(value: Ipv6Net) -> Self {
        Self::V6(value)
    }
}
#[doc = "`Ipv4Net`"]
#[derive(:: serde :: Serialize, Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct Ipv4Net(::std::string::String);
impl ::std::ops::Deref for Ipv4Net {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Ipv4Net> for ::std::string::String {
    fn from(value: Ipv4Net) -> Self {
        value.0
    }
}
impl ::std::fmt::Display for Ipv4Net {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for Ipv4Net {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for Ipv4Net {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
            ::std::sync::LazyLock::new(|| ::regress::Regex::with_flags(".*", "u").unwrap());
        if PATTERN.find(value).is_none() {
            return Err("doesn't match pattern \".*\"".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for Ipv4Net {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for Ipv4Net {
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
impl ::schemars::JsonSchema for Ipv4Net {
    fn schema_name() -> ::std::string::String {
        "Ipv4Net".to_string()
    }
    fn json_schema(g: &mut ::schemars::r#gen::SchemaGenerator) -> ::schemars::schema::Schema {
        let mut schema =
            <::std::string::String as ::schemars::JsonSchema>::json_schema(g).into_object();
        schema.string().pattern = ::std::option::Option::Some(".*".to_string());
        schema.into()
    }
}
#[doc = "`Ipv6Net`"]
#[derive(:: serde :: Serialize, Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct Ipv6Net(::std::string::String);
impl ::std::ops::Deref for Ipv6Net {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Ipv6Net> for ::std::string::String {
    fn from(value: Ipv6Net) -> Self {
        value.0
    }
}
impl ::std::fmt::Display for Ipv6Net {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for Ipv6Net {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for Ipv6Net {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        static PATTERN: ::std::sync::LazyLock<::regress::Regex> =
            ::std::sync::LazyLock::new(|| ::regress::Regex::with_flags(".*", "u").unwrap());
        if PATTERN.find(value).is_none() {
            return Err("doesn't match pattern \".*\"".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for Ipv6Net {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for Ipv6Net {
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
impl ::schemars::JsonSchema for Ipv6Net {
    fn schema_name() -> ::std::string::String {
        "Ipv6Net".to_string()
    }
    fn json_schema(g: &mut ::schemars::r#gen::SchemaGenerator) -> ::schemars::schema::Schema {
        let mut schema =
            <::std::string::String as ::schemars::JsonSchema>::json_schema(g).into_object();
        schema.string().pattern = ::std::option::Option::Some(".*".to_string());
        schema.into()
    }
}
#[doc = "`JankNames`"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Debug,
    Eq,
    PartialEq,
    schemars :: JsonSchema,
)]
#[serde(untagged)]
pub enum JankNames {
    Variant0(::std::string::String),
    Variant1(::std::collections::HashMap<::std::string::String, ::std::string::String>),
    Variant2(::std::collections::HashMap<::std::string::String, i64>),
}
impl ::std::convert::From<::std::collections::HashMap<::std::string::String, ::std::string::String>>
    for JankNames
{
    fn from(
        value: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    ) -> Self {
        Self::Variant1(value)
    }
}
impl ::std::convert::From<::std::collections::HashMap<::std::string::String, i64>> for JankNames {
    fn from(value: ::std::collections::HashMap<::std::string::String, i64>) -> Self {
        Self::Variant2(value)
    }
}
#[doc = "`Never`"]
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
    schemars :: JsonSchema,
)]
#[serde(deny_unknown_fields)]
pub enum Never {}
#[doc = "`NeverEver`"]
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
    schemars :: JsonSchema,
)]
#[serde(deny_unknown_fields)]
pub enum NeverEver {}
#[doc = "`NeverEverForever`"]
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
    schemars :: JsonSchema,
)]
#[serde(deny_unknown_fields)]
pub enum NeverEverForever {}
#[doc = "`NotBlockSize`"]
#[derive(:: serde :: Serialize, Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct NotBlockSize(f64);
impl ::std::ops::Deref for NotBlockSize {
    type Target = f64;
    fn deref(&self) -> &f64 {
        &self.0
    }
}
impl ::std::convert::From<NotBlockSize> for f64 {
    fn from(value: NotBlockSize) -> Self {
        value.0
    }
}
impl ::std::fmt::Display for NotBlockSize {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for NotBlockSize {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value
            .parse::<f64>()
            .map_err(|e| ::std::string::ToString::to_string(&e).into())
            .and_then(Self::try_from)
    }
}
impl ::std::convert::TryFrom<f64> for NotBlockSize {
    type Error = self::error::ConversionError;
    fn try_from(value: f64) -> ::std::result::Result<Self, self::error::ConversionError> {
        if [512_f64, 2048_f64, 4096_f64].contains(&value) {
            Err("invalid value".into())
        } else {
            Ok(Self(value))
        }
    }
}
impl<'de> ::serde::Deserialize<'de> for NotBlockSize {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        Self::try_from(<f64>::deserialize(deserializer)?)
            .map_err(|e| <D::Error as ::serde::de::Error>::custom(e.to_string()))
    }
}
impl ::schemars::JsonSchema for NotBlockSize {
    fn schema_name() -> ::std::string::String {
        "NotBlockSize".to_string()
    }
    fn json_schema(g: &mut ::schemars::r#gen::SchemaGenerator) -> ::schemars::schema::Schema {
        let mut schema = <f64 as ::schemars::JsonSchema>::json_schema(g).into_object();
        let not = ::schemars::schema::SchemaObject {
            enum_values: ::std::option::Option::Some(
                [
                    ::serde_json::Value::Number(::serde_json::Number::from(512i64)),
                    ::serde_json::Value::Number(::serde_json::Number::from(2048i64)),
                    ::serde_json::Value::Number(::serde_json::Number::from(4096i64)),
                ]
                .into_iter()
                .collect(),
            ),
            ..::std::default::Default::default()
        };
        schema.subschemas().not = ::std::option::Option::Some(::std::boxed::Box::new(not.into()));
        schema.into()
    }
}
#[doc = "`NullStringEnumWithUnknownFormat`"]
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
    schemars :: JsonSchema,
)]
#[serde(transparent)]
pub struct NullStringEnumWithUnknownFormat(
    pub ::std::option::Option<NullStringEnumWithUnknownFormatInner>,
);
impl ::std::ops::Deref for NullStringEnumWithUnknownFormat {
    type Target = ::std::option::Option<NullStringEnumWithUnknownFormatInner>;
    fn deref(&self) -> &::std::option::Option<NullStringEnumWithUnknownFormatInner> {
        &self.0
    }
}
impl ::std::convert::From<NullStringEnumWithUnknownFormat>
    for ::std::option::Option<NullStringEnumWithUnknownFormatInner>
{
    fn from(value: NullStringEnumWithUnknownFormat) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<NullStringEnumWithUnknownFormatInner>>
    for NullStringEnumWithUnknownFormat
{
    fn from(value: ::std::option::Option<NullStringEnumWithUnknownFormatInner>) -> Self {
        Self(value)
    }
}
#[doc = "`NullStringEnumWithUnknownFormatInner`"]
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
    schemars :: JsonSchema,
)]
pub enum NullStringEnumWithUnknownFormatInner {
    #[serde(rename = "a")]
    A,
    #[serde(rename = "b")]
    B,
    #[serde(rename = "c")]
    C,
}
impl ::std::fmt::Display for NullStringEnumWithUnknownFormatInner {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::A => f.write_str("a"),
            Self::B => f.write_str("b"),
            Self::C => f.write_str("c"),
        }
    }
}
impl ::std::str::FromStr for NullStringEnumWithUnknownFormatInner {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "a" => Ok(Self::A),
            "b" => Ok(Self::B),
            "c" => Ok(Self::C),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for NullStringEnumWithUnknownFormatInner {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for NullStringEnumWithUnknownFormatInner {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
#[doc = "`OneOfMissingTitle`"]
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
    schemars :: JsonSchema,
)]
#[serde(untagged)]
pub enum OneOfMissingTitle {
    Variant0 {
        #[serde(
            default,
            deserialize_with = "::json_serde::deserialize_some",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        foo: ::std::option::Option<::std::string::String>,
    },
    Variant1 {
        #[serde(
            default,
            deserialize_with = "::json_serde::deserialize_some",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        bar: ::std::option::Option<i64>,
    },
    Variant2 {
        #[serde(
            default,
            deserialize_with = "::json_serde::deserialize_some",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        bar: ::std::option::Option<i64>,
        #[serde(
            default,
            deserialize_with = "::json_serde::deserialize_some",
            skip_serializing_if = "::std::option::Option::is_none"
        )]
        baz: ::std::option::Option<i64>,
    },
}
#[doc = "`OneOfRawType`"]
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
    schemars :: JsonSchema,
)]
#[serde(untagged)]
pub enum OneOfRawType {
    String(::std::string::String),
    Integer(i64),
}
impl ::std::fmt::Display for OneOfRawType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::String(x) => x.fmt(f),
            Self::Integer(x) => x.fmt(f),
        }
    }
}
impl ::std::convert::From<i64> for OneOfRawType {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
#[doc = "`OneOfTypes`"]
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
    schemars :: JsonSchema,
)]
pub enum OneOfTypes {
    #[serde(rename = "bar")]
    Bar(i64),
    #[serde(rename = "foo")]
    Foo(::std::string::String),
}
impl ::std::convert::From<i64> for OneOfTypes {
    fn from(value: i64) -> Self {
        Self::Bar(value)
    }
}
#[doc = "`OptionAnyofConst`"]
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
    schemars :: JsonSchema,
)]
#[serde(transparent)]
pub struct OptionAnyofConst(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for OptionAnyofConst {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<OptionAnyofConst> for ::std::option::Option<::std::string::String> {
    fn from(value: OptionAnyofConst) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>> for OptionAnyofConst {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
#[doc = "`OptionAnyofEnum`"]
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
    schemars :: JsonSchema,
)]
#[serde(transparent)]
pub struct OptionAnyofEnum(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for OptionAnyofEnum {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<OptionAnyofEnum> for ::std::option::Option<::std::string::String> {
    fn from(value: OptionAnyofEnum) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>> for OptionAnyofEnum {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
#[doc = "`OptionAnyofNull`"]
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
    schemars :: JsonSchema,
)]
#[serde(transparent)]
pub struct OptionAnyofNull(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for OptionAnyofNull {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<OptionAnyofNull> for ::std::option::Option<::std::string::String> {
    fn from(value: OptionAnyofNull) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>> for OptionAnyofNull {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
#[doc = "`OptionOneofConst`"]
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
    schemars :: JsonSchema,
)]
#[serde(transparent)]
pub struct OptionOneofConst(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for OptionOneofConst {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<OptionOneofConst> for ::std::option::Option<::std::string::String> {
    fn from(value: OptionOneofConst) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>> for OptionOneofConst {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
#[doc = "`OptionOneofEnum`"]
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
    schemars :: JsonSchema,
)]
#[serde(transparent)]
pub struct OptionOneofEnum(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for OptionOneofEnum {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<OptionOneofEnum> for ::std::option::Option<::std::string::String> {
    fn from(value: OptionOneofEnum) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>> for OptionOneofEnum {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
#[doc = "`OptionOneofNull`"]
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
    schemars :: JsonSchema,
)]
#[serde(transparent)]
pub struct OptionOneofNull(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for OptionOneofNull {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<OptionOneofNull> for ::std::option::Option<::std::string::String> {
    fn from(value: OptionOneofNull) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>> for OptionOneofNull {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
#[doc = "`ReferenceDef`"]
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
    schemars :: JsonSchema,
)]
#[serde(transparent)]
pub struct ReferenceDef(pub ::std::string::String);
impl ::std::ops::Deref for ReferenceDef {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ReferenceDef> for ::std::string::String {
    fn from(value: ReferenceDef) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for ReferenceDef {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for ReferenceDef {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for ReferenceDef {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
#[doc = "issue 280"]
#[derive(
    :: serde :: Deserialize,
    :: serde :: Serialize,
    Clone,
    Debug,
    Eq,
    PartialEq,
    schemars :: JsonSchema,
)]
#[serde(untagged)]
pub enum References {
    Array(::std::vec::Vec<::std::string::String>),
    Object(::std::collections::HashMap<::std::string::String, ReferencesObjectValue>),
}
impl ::std::convert::From<::std::vec::Vec<::std::string::String>> for References {
    fn from(value: ::std::vec::Vec<::std::string::String>) -> Self {
        Self::Array(value)
    }
}
impl ::std::convert::From<::std::collections::HashMap<::std::string::String, ReferencesObjectValue>>
    for References
{
    fn from(
        value: ::std::collections::HashMap<::std::string::String, ReferencesObjectValue>,
    ) -> Self {
        Self::Object(value)
    }
}
#[doc = "`ReferencesObjectValue`"]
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
    schemars :: JsonSchema,
)]
#[serde(untagged)]
pub enum ReferencesObjectValue {
    StringVersion(StringVersion),
    ReferenceDef(ReferenceDef),
}
impl ::std::fmt::Display for ReferencesObjectValue {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::StringVersion(x) => x.fmt(f),
            Self::ReferenceDef(x) => x.fmt(f),
        }
    }
}
impl ::std::convert::From<StringVersion> for ReferencesObjectValue {
    fn from(value: StringVersion) -> Self {
        Self::StringVersion(value)
    }
}
impl ::std::convert::From<ReferenceDef> for ReferencesObjectValue {
    fn from(value: ReferenceDef) -> Self {
        Self::ReferenceDef(value)
    }
}
#[doc = "`ShouldBeExclusive`"]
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
    schemars :: JsonSchema,
)]
#[serde(untagged)]
pub enum ShouldBeExclusive {
    Variant0 { id: ::std::string::String },
    Variant1 { reference: ::std::string::String },
}
#[doc = "`StringVersion`"]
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
    schemars :: JsonSchema,
)]
#[serde(transparent)]
pub struct StringVersion(pub ::std::string::String);
impl ::std::ops::Deref for StringVersion {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<StringVersion> for ::std::string::String {
    fn from(value: StringVersion) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for StringVersion {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for StringVersion {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for StringVersion {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.to_string()))
    }
}
#[doc = "`VariantsDifferByPunct`"]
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
    schemars :: JsonSchema,
)]
pub enum VariantsDifferByPunct {
    #[serde(rename = "2.5GBASE-T")]
    X2x5gbasext,
    #[serde(rename = "25GBASE-T")]
    X25gbasext,
    #[serde(rename = "2,5,GBASE,T")]
    X2x5xgbasext,
}
impl ::std::fmt::Display for VariantsDifferByPunct {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::X2x5gbasext => f.write_str("2.5GBASE-T"),
            Self::X25gbasext => f.write_str("25GBASE-T"),
            Self::X2x5xgbasext => f.write_str("2,5,GBASE,T"),
        }
    }
}
impl ::std::str::FromStr for VariantsDifferByPunct {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "2.5GBASE-T" => Ok(Self::X2x5gbasext),
            "25GBASE-T" => Ok(Self::X25gbasext),
            "2,5,GBASE,T" => Ok(Self::X2x5xgbasext),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for VariantsDifferByPunct {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for VariantsDifferByPunct {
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
    pub struct ConstProperty {
        kind: ::std::result::Result<super::ConstPropertyKind, ::std::string::String>,
    }
    impl ::std::default::Default for ConstProperty {
        fn default() -> Self {
            Self {
                kind: Ok(super::defaults::const_property_kind()),
            }
        }
    }
    impl ConstProperty {
        pub fn kind<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::ConstPropertyKind>,
            T::Error: ::std::fmt::Display,
        {
            self.kind = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for kind: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<ConstProperty> for super::ConstProperty {
        type Error = super::error::ConversionError;
        fn try_from(
            value: ConstProperty,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self { kind: value.kind? })
        }
    }
    impl ::std::convert::From<super::ConstProperty> for ConstProperty {
        fn from(value: super::ConstProperty) -> Self {
            Self {
                kind: Ok(value.kind),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct DiskAttachment {
        alternate: ::std::result::Result<super::AlternativeEnum, ::std::string::String>,
        state: ::std::result::Result<super::DiskAttachmentState, ::std::string::String>,
    }
    impl ::std::default::Default for DiskAttachment {
        fn default() -> Self {
            Self {
                alternate: Err("no value supplied for alternate".to_string()),
                state: Err("no value supplied for state".to_string()),
            }
        }
    }
    impl DiskAttachment {
        pub fn alternate<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::AlternativeEnum>,
            T::Error: ::std::fmt::Display,
        {
            self.alternate = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for alternate: {e}"));
            self
        }
        pub fn state<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::DiskAttachmentState>,
            T::Error: ::std::fmt::Display,
        {
            self.state = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for state: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<DiskAttachment> for super::DiskAttachment {
        type Error = super::error::ConversionError;
        fn try_from(
            value: DiskAttachment,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                alternate: value.alternate?,
                state: value.state?,
            })
        }
    }
    impl ::std::convert::From<super::DiskAttachment> for DiskAttachment {
        fn from(value: super::DiskAttachment) -> Self {
            Self {
                alternate: Ok(value.alternate),
                state: Ok(value.state),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct EmptyObject {
        prop: ::std::result::Result<
            ::std::option::Option<super::EmptyObjectProp>,
            ::std::string::String,
        >,
    }
    impl ::std::default::Default for EmptyObject {
        fn default() -> Self {
            Self {
                prop: Ok(Default::default()),
            }
        }
    }
    impl EmptyObject {
        pub fn prop<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::EmptyObjectProp>>,
            T::Error: ::std::fmt::Display,
        {
            self.prop = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for prop: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<EmptyObject> for super::EmptyObject {
        type Error = super::error::ConversionError;
        fn try_from(
            value: EmptyObject,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self { prop: value.prop? })
        }
    }
    impl ::std::convert::From<super::EmptyObject> for EmptyObject {
        fn from(value: super::EmptyObject) -> Self {
            Self {
                prop: Ok(value.prop),
            }
        }
    }
}
#[doc = " Generation of default values for serde."]
pub mod defaults {
    pub(super) fn const_property_kind() -> super::ConstPropertyKind {
        super::ConstPropertyKind::Widget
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
