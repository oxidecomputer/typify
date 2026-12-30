#![deny(warnings)]
#[doc = "`Address`"]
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
pub struct Address {
    pub street: ::std::string::String,
}
impl Address {
    pub fn builder() -> builder::Address {
        ::std::default::Default::default()
    }
}
#[doc = "`Choice`"]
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
pub enum Choice {
    Object { inner: ChoiceObjectInner },
    String(::std::string::String),
}
#[doc = "`ChoiceObjectInner`"]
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
pub struct ChoiceObjectInner {
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub id: ::std::option::Option<i64>,
}
impl ChoiceObjectInner {
    pub fn builder() -> builder::ChoiceObjectInner {
        ::std::default::Default::default()
    }
}
#[doc = "who to call"]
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
pub struct Contact {
    #[doc = "work address"]
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub email: ::std::option::Option<::std::string::String>,
}
impl Contact {
    pub fn builder() -> builder::Contact {
        ::std::default::Default::default()
    }
}
#[doc = "`Data`"]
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
pub struct Data {
    pub data: DataData,
}
impl Data {
    pub fn builder() -> builder::Data {
        ::std::default::Default::default()
    }
}
#[doc = "`DataData`"]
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
pub struct DataData {
    pub value: i64,
}
impl DataData {
    pub fn builder() -> builder::DataData {
        ::std::default::Default::default()
    }
}
#[doc = "`Merged`"]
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
pub struct Merged {
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub extra: ::std::option::Option<i64>,
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub inner: ::std::option::Option<MergedInner>,
}
impl Merged {
    pub fn builder() -> builder::Merged {
        ::std::default::Default::default()
    }
}
#[doc = "`MergedInner`"]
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
pub struct MergedInner {
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub id: ::std::option::Option<i64>,
}
impl MergedInner {
    pub fn builder() -> builder::MergedInner {
        ::std::default::Default::default()
    }
}
#[doc = "`Mode`"]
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
pub enum Mode {
    #[serde(rename = "fast")]
    Fast,
    #[serde(rename = "other")]
    Other,
}
impl ::std::convert::TryFrom<&str> for Mode {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for Mode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::fmt::Display for Mode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Fast => f.write_str("fast"),
            Self::Other => f.write_str("other"),
        }
    }
}
impl ::std::str::FromStr for Mode {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "fast" => Ok(Self::Fast),
            "other" => Ok(Self::Other),
            _ => Err("invalid value".into()),
        }
    }
}
#[doc = "`NestedInParent`"]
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
pub struct NestedInParent {
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub choice: ::std::option::Option<Choice>,
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub merged: ::std::option::Option<Merged>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub nullable: ::std::option::Option<Nullable>,
}
impl NestedInParent {
    pub fn builder() -> builder::NestedInParent {
        ::std::default::Default::default()
    }
}
#[doc = "`Nullable`"]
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
pub struct Nullable {
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub inner: ::std::option::Option<NullableInner>,
}
impl Nullable {
    pub fn builder() -> builder::Nullable {
        ::std::default::Default::default()
    }
}
#[doc = "`NullableForms`"]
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
pub struct NullableForms {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub nullable: ::std::option::Option<Record>,
    #[serde(
        rename = "one-of",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub one_of: ::std::option::Option<Record>,
    #[serde(
        rename = "other-all-of",
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub other_all_of: ::std::option::Option<NullableFormsOtherAllOf>,
    #[serde(
        rename = "other-one-of",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub other_one_of: ::std::option::Option<NullableFormsOtherOneOf>,
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub plain: ::std::option::Option<Record>,
}
impl NullableForms {
    pub fn builder() -> builder::NullableForms {
        ::std::default::Default::default()
    }
}
#[doc = "`NullableFormsOtherAllOf`"]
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
pub struct NullableFormsOtherAllOf {
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub weight: ::std::option::Option<i64>,
}
impl NullableFormsOtherAllOf {
    pub fn builder() -> builder::NullableFormsOtherAllOf {
        ::std::default::Default::default()
    }
}
#[doc = "`NullableFormsOtherOneOf`"]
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
pub struct NullableFormsOtherOneOf {
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub size: ::std::option::Option<i64>,
}
impl NullableFormsOtherOneOf {
    pub fn builder() -> builder::NullableFormsOtherOneOf {
        ::std::default::Default::default()
    }
}
#[doc = "`NullableInner`"]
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
pub struct NullableInner {
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub id: ::std::option::Option<i64>,
}
impl NullableInner {
    pub fn builder() -> builder::NullableInner {
        ::std::default::Default::default()
    }
}
#[doc = "`PayAgreement`"]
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
pub enum PayAgreement {
    #[serde(rename = "Per component")]
    PerComponent,
}
impl ::std::convert::TryFrom<&str> for PayAgreement {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for PayAgreement {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::fmt::Display for PayAgreement {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::PerComponent => f.write_str("Per component"),
        }
    }
}
impl ::std::str::FromStr for PayAgreement {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "Per component" => Ok(Self::PerComponent),
            _ => Err("invalid value".into()),
        }
    }
}
#[doc = "`PerComponentProject`"]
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
pub struct PerComponentProject {
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub address: ::std::option::Option<Address>,
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub contact: ::std::option::Option<Contact>,
    #[serde(rename = "payAgreement")]
    pub pay_agreement: PayAgreement,
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub region: ::std::option::Option<PerComponentProjectRegion>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub stage: ::std::option::Option<Stage>,
}
impl PerComponentProject {
    pub fn builder() -> builder::PerComponentProject {
        ::std::default::Default::default()
    }
}
#[doc = "`PerComponentProjectRegion`"]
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
pub enum PerComponentProjectRegion {
    #[serde(rename = "north")]
    North,
    #[serde(rename = "south")]
    South,
}
impl ::std::convert::TryFrom<&str> for PerComponentProjectRegion {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for PerComponentProjectRegion {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::fmt::Display for PerComponentProjectRegion {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::North => f.write_str("north"),
            Self::South => f.write_str("south"),
        }
    }
}
impl ::std::str::FromStr for PerComponentProjectRegion {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "north" => Ok(Self::North),
            "south" => Ok(Self::South),
            _ => Err("invalid value".into()),
        }
    }
}
#[doc = "`Record`"]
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
pub struct Record {
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub id: ::std::option::Option<i64>,
}
impl Record {
    pub fn builder() -> builder::Record {
        ::std::default::Default::default()
    }
}
#[doc = "`Region`"]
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
pub enum Region {
    #[serde(rename = "east")]
    East,
    #[serde(rename = "west")]
    West,
}
impl ::std::convert::TryFrom<&str> for Region {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for Region {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::fmt::Display for Region {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::East => f.write_str("east"),
            Self::West => f.write_str("west"),
        }
    }
}
impl ::std::str::FromStr for Region {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "east" => Ok(Self::East),
            "west" => Ok(Self::West),
            _ => Err("invalid value".into()),
        }
    }
}
#[doc = "`SinglePayProject`"]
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
pub struct SinglePayProject {
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub address: ::std::option::Option<SinglePayProjectAddress>,
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub contact: ::std::option::Option<Contact>,
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub data: ::std::option::Option<Data>,
    #[serde(rename = "payAgreement")]
    pub pay_agreement: SinglePayProjectPayAgreement,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub stage: ::std::option::Option<SinglePayProjectStage>,
}
impl SinglePayProject {
    pub fn builder() -> builder::SinglePayProject {
        ::std::default::Default::default()
    }
}
#[doc = "`SinglePayProjectAddress`"]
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
pub struct SinglePayProjectAddress {
    pub suite: i64,
}
impl SinglePayProjectAddress {
    pub fn builder() -> builder::SinglePayProjectAddress {
        ::std::default::Default::default()
    }
}
#[doc = "`SinglePayProjectPayAgreement`"]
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
pub enum SinglePayProjectPayAgreement {
    #[serde(rename = "Single pay")]
    SinglePay,
}
impl ::std::convert::TryFrom<&str> for SinglePayProjectPayAgreement {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SinglePayProjectPayAgreement {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::fmt::Display for SinglePayProjectPayAgreement {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::SinglePay => f.write_str("Single pay"),
        }
    }
}
impl ::std::str::FromStr for SinglePayProjectPayAgreement {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "Single pay" => Ok(Self::SinglePay),
            _ => Err("invalid value".into()),
        }
    }
}
#[doc = "`SinglePayProjectStage`"]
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
pub enum SinglePayProjectStage {
    #[serde(rename = "open")]
    Open,
    #[serde(rename = "closed")]
    Closed,
}
impl ::std::convert::TryFrom<&str> for SinglePayProjectStage {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SinglePayProjectStage {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::fmt::Display for SinglePayProjectStage {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Open => f.write_str("open"),
            Self::Closed => f.write_str("closed"),
        }
    }
}
impl ::std::str::FromStr for SinglePayProjectStage {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "open" => Ok(Self::Open),
            "closed" => Ok(Self::Closed),
            _ => Err("invalid value".into()),
        }
    }
}
#[doc = "`Stage`"]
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
pub enum Stage {
    #[serde(rename = "draft")]
    Draft,
    #[serde(rename = "final")]
    Final,
}
impl ::std::convert::TryFrom<&str> for Stage {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for Stage {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::fmt::Display for Stage {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Draft => f.write_str("draft"),
            Self::Final => f.write_str("final"),
        }
    }
}
impl ::std::str::FromStr for Stage {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "draft" => Ok(Self::Draft),
            "final" => Ok(Self::Final),
            _ => Err("invalid value".into()),
        }
    }
}
#[doc = "`TaggedModes`"]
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
pub enum TaggedModes {
    #[serde(rename = "fast")]
    Fast(Mode),
    #[serde(rename = "slow")]
    Slow(TaggedModesSlow),
}
impl ::std::convert::From<Mode> for TaggedModes {
    fn from(value: Mode) -> Self {
        Self::Fast(value)
    }
}
impl ::std::convert::From<TaggedModesSlow> for TaggedModes {
    fn from(value: TaggedModesSlow) -> Self {
        Self::Slow(value)
    }
}
#[doc = "`TaggedModesSlow`"]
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
pub enum TaggedModesSlow {
    #[serde(rename = "slow")]
    Slow,
    #[serde(rename = "other")]
    Other,
}
impl ::std::convert::TryFrom<&str> for TaggedModesSlow {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for TaggedModesSlow {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::fmt::Display for TaggedModesSlow {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Slow => f.write_str("slow"),
            Self::Other => f.write_str("other"),
        }
    }
}
impl ::std::str::FromStr for TaggedModesSlow {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "slow" => Ok(Self::Slow),
            "other" => Ok(Self::Other),
            _ => Err("invalid value".into()),
        }
    }
}
#[doc = " Types for composing complex structures."]
pub mod builder {
    #[derive(Clone, Debug)]
    pub struct Address {
        street: ::std::result::Result<::std::string::String, ::std::string::String>,
    }
    impl ::std::default::Default for Address {
        fn default() -> Self {
            Self {
                street: Err("no value supplied for street".to_string()),
            }
        }
    }
    impl Address {
        pub fn street<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::string::String>,
            T::Error: ::std::fmt::Display,
        {
            self.street = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for street: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<Address> for super::Address {
        type Error = super::error::ConversionError;
        fn try_from(value: Address) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                street: value.street?,
            })
        }
    }
    impl ::std::convert::From<super::Address> for Address {
        fn from(value: super::Address) -> Self {
            Self {
                street: Ok(value.street),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct ChoiceObjectInner {
        id: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
    }
    impl ::std::default::Default for ChoiceObjectInner {
        fn default() -> Self {
            Self {
                id: Ok(::std::default::Default::default()),
            }
        }
    }
    impl ChoiceObjectInner {
        pub fn id<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<i64>>,
            T::Error: ::std::fmt::Display,
        {
            self.id = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for id: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<ChoiceObjectInner> for super::ChoiceObjectInner {
        type Error = super::error::ConversionError;
        fn try_from(
            value: ChoiceObjectInner,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self { id: value.id? })
        }
    }
    impl ::std::convert::From<super::ChoiceObjectInner> for ChoiceObjectInner {
        fn from(value: super::ChoiceObjectInner) -> Self {
            Self { id: Ok(value.id) }
        }
    }
    #[derive(Clone, Debug)]
    pub struct Contact {
        email: ::std::result::Result<
            ::std::option::Option<::std::string::String>,
            ::std::string::String,
        >,
    }
    impl ::std::default::Default for Contact {
        fn default() -> Self {
            Self {
                email: Ok(::std::default::Default::default()),
            }
        }
    }
    impl Contact {
        pub fn email<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.email = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for email: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<Contact> for super::Contact {
        type Error = super::error::ConversionError;
        fn try_from(value: Contact) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                email: value.email?,
            })
        }
    }
    impl ::std::convert::From<super::Contact> for Contact {
        fn from(value: super::Contact) -> Self {
            Self {
                email: Ok(value.email),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct Data {
        data: ::std::result::Result<super::DataData, ::std::string::String>,
    }
    impl ::std::default::Default for Data {
        fn default() -> Self {
            Self {
                data: Err("no value supplied for data".to_string()),
            }
        }
    }
    impl Data {
        pub fn data<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::DataData>,
            T::Error: ::std::fmt::Display,
        {
            self.data = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for data: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<Data> for super::Data {
        type Error = super::error::ConversionError;
        fn try_from(value: Data) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self { data: value.data? })
        }
    }
    impl ::std::convert::From<super::Data> for Data {
        fn from(value: super::Data) -> Self {
            Self {
                data: Ok(value.data),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct DataData {
        value: ::std::result::Result<i64, ::std::string::String>,
    }
    impl ::std::default::Default for DataData {
        fn default() -> Self {
            Self {
                value: Err("no value supplied for value".to_string()),
            }
        }
    }
    impl DataData {
        pub fn value<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<i64>,
            T::Error: ::std::fmt::Display,
        {
            self.value = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for value: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<DataData> for super::DataData {
        type Error = super::error::ConversionError;
        fn try_from(value: DataData) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                value: value.value?,
            })
        }
    }
    impl ::std::convert::From<super::DataData> for DataData {
        fn from(value: super::DataData) -> Self {
            Self {
                value: Ok(value.value),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct Merged {
        extra: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
        inner:
            ::std::result::Result<::std::option::Option<super::MergedInner>, ::std::string::String>,
    }
    impl ::std::default::Default for Merged {
        fn default() -> Self {
            Self {
                extra: Ok(::std::default::Default::default()),
                inner: Ok(::std::default::Default::default()),
            }
        }
    }
    impl Merged {
        pub fn extra<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<i64>>,
            T::Error: ::std::fmt::Display,
        {
            self.extra = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for extra: {e}"));
            self
        }
        pub fn inner<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::MergedInner>>,
            T::Error: ::std::fmt::Display,
        {
            self.inner = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for inner: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<Merged> for super::Merged {
        type Error = super::error::ConversionError;
        fn try_from(value: Merged) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                extra: value.extra?,
                inner: value.inner?,
            })
        }
    }
    impl ::std::convert::From<super::Merged> for Merged {
        fn from(value: super::Merged) -> Self {
            Self {
                extra: Ok(value.extra),
                inner: Ok(value.inner),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct MergedInner {
        id: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
    }
    impl ::std::default::Default for MergedInner {
        fn default() -> Self {
            Self {
                id: Ok(::std::default::Default::default()),
            }
        }
    }
    impl MergedInner {
        pub fn id<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<i64>>,
            T::Error: ::std::fmt::Display,
        {
            self.id = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for id: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<MergedInner> for super::MergedInner {
        type Error = super::error::ConversionError;
        fn try_from(
            value: MergedInner,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self { id: value.id? })
        }
    }
    impl ::std::convert::From<super::MergedInner> for MergedInner {
        fn from(value: super::MergedInner) -> Self {
            Self { id: Ok(value.id) }
        }
    }
    #[derive(Clone, Debug)]
    pub struct NestedInParent {
        choice: ::std::result::Result<::std::option::Option<super::Choice>, ::std::string::String>,
        merged: ::std::result::Result<::std::option::Option<super::Merged>, ::std::string::String>,
        nullable:
            ::std::result::Result<::std::option::Option<super::Nullable>, ::std::string::String>,
    }
    impl ::std::default::Default for NestedInParent {
        fn default() -> Self {
            Self {
                choice: Ok(::std::default::Default::default()),
                merged: Ok(::std::default::Default::default()),
                nullable: Ok(::std::default::Default::default()),
            }
        }
    }
    impl NestedInParent {
        pub fn choice<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::Choice>>,
            T::Error: ::std::fmt::Display,
        {
            self.choice = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for choice: {e}"));
            self
        }
        pub fn merged<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::Merged>>,
            T::Error: ::std::fmt::Display,
        {
            self.merged = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for merged: {e}"));
            self
        }
        pub fn nullable<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::Nullable>>,
            T::Error: ::std::fmt::Display,
        {
            self.nullable = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for nullable: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<NestedInParent> for super::NestedInParent {
        type Error = super::error::ConversionError;
        fn try_from(
            value: NestedInParent,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                choice: value.choice?,
                merged: value.merged?,
                nullable: value.nullable?,
            })
        }
    }
    impl ::std::convert::From<super::NestedInParent> for NestedInParent {
        fn from(value: super::NestedInParent) -> Self {
            Self {
                choice: Ok(value.choice),
                merged: Ok(value.merged),
                nullable: Ok(value.nullable),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct Nullable {
        inner: ::std::result::Result<
            ::std::option::Option<super::NullableInner>,
            ::std::string::String,
        >,
    }
    impl ::std::default::Default for Nullable {
        fn default() -> Self {
            Self {
                inner: Ok(::std::default::Default::default()),
            }
        }
    }
    impl Nullable {
        pub fn inner<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::NullableInner>>,
            T::Error: ::std::fmt::Display,
        {
            self.inner = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for inner: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<Nullable> for super::Nullable {
        type Error = super::error::ConversionError;
        fn try_from(value: Nullable) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                inner: value.inner?,
            })
        }
    }
    impl ::std::convert::From<super::Nullable> for Nullable {
        fn from(value: super::Nullable) -> Self {
            Self {
                inner: Ok(value.inner),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct NullableForms {
        nullable:
            ::std::result::Result<::std::option::Option<super::Record>, ::std::string::String>,
        one_of: ::std::result::Result<::std::option::Option<super::Record>, ::std::string::String>,
        other_all_of: ::std::result::Result<
            ::std::option::Option<super::NullableFormsOtherAllOf>,
            ::std::string::String,
        >,
        other_one_of: ::std::result::Result<
            ::std::option::Option<super::NullableFormsOtherOneOf>,
            ::std::string::String,
        >,
        plain: ::std::result::Result<::std::option::Option<super::Record>, ::std::string::String>,
    }
    impl ::std::default::Default for NullableForms {
        fn default() -> Self {
            Self {
                nullable: Ok(::std::default::Default::default()),
                one_of: Ok(::std::default::Default::default()),
                other_all_of: Ok(::std::default::Default::default()),
                other_one_of: Ok(::std::default::Default::default()),
                plain: Ok(::std::default::Default::default()),
            }
        }
    }
    impl NullableForms {
        pub fn nullable<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::Record>>,
            T::Error: ::std::fmt::Display,
        {
            self.nullable = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for nullable: {e}"));
            self
        }
        pub fn one_of<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::Record>>,
            T::Error: ::std::fmt::Display,
        {
            self.one_of = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for one_of: {e}"));
            self
        }
        pub fn other_all_of<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::NullableFormsOtherAllOf>>,
            T::Error: ::std::fmt::Display,
        {
            self.other_all_of = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for other_all_of: {e}"));
            self
        }
        pub fn other_one_of<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::NullableFormsOtherOneOf>>,
            T::Error: ::std::fmt::Display,
        {
            self.other_one_of = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for other_one_of: {e}"));
            self
        }
        pub fn plain<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::Record>>,
            T::Error: ::std::fmt::Display,
        {
            self.plain = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for plain: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<NullableForms> for super::NullableForms {
        type Error = super::error::ConversionError;
        fn try_from(
            value: NullableForms,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                nullable: value.nullable?,
                one_of: value.one_of?,
                other_all_of: value.other_all_of?,
                other_one_of: value.other_one_of?,
                plain: value.plain?,
            })
        }
    }
    impl ::std::convert::From<super::NullableForms> for NullableForms {
        fn from(value: super::NullableForms) -> Self {
            Self {
                nullable: Ok(value.nullable),
                one_of: Ok(value.one_of),
                other_all_of: Ok(value.other_all_of),
                other_one_of: Ok(value.other_one_of),
                plain: Ok(value.plain),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct NullableFormsOtherAllOf {
        weight: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
    }
    impl ::std::default::Default for NullableFormsOtherAllOf {
        fn default() -> Self {
            Self {
                weight: Ok(::std::default::Default::default()),
            }
        }
    }
    impl NullableFormsOtherAllOf {
        pub fn weight<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<i64>>,
            T::Error: ::std::fmt::Display,
        {
            self.weight = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for weight: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<NullableFormsOtherAllOf> for super::NullableFormsOtherAllOf {
        type Error = super::error::ConversionError;
        fn try_from(
            value: NullableFormsOtherAllOf,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                weight: value.weight?,
            })
        }
    }
    impl ::std::convert::From<super::NullableFormsOtherAllOf> for NullableFormsOtherAllOf {
        fn from(value: super::NullableFormsOtherAllOf) -> Self {
            Self {
                weight: Ok(value.weight),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct NullableFormsOtherOneOf {
        size: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
    }
    impl ::std::default::Default for NullableFormsOtherOneOf {
        fn default() -> Self {
            Self {
                size: Ok(::std::default::Default::default()),
            }
        }
    }
    impl NullableFormsOtherOneOf {
        pub fn size<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<i64>>,
            T::Error: ::std::fmt::Display,
        {
            self.size = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for size: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<NullableFormsOtherOneOf> for super::NullableFormsOtherOneOf {
        type Error = super::error::ConversionError;
        fn try_from(
            value: NullableFormsOtherOneOf,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self { size: value.size? })
        }
    }
    impl ::std::convert::From<super::NullableFormsOtherOneOf> for NullableFormsOtherOneOf {
        fn from(value: super::NullableFormsOtherOneOf) -> Self {
            Self {
                size: Ok(value.size),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct NullableInner {
        id: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
    }
    impl ::std::default::Default for NullableInner {
        fn default() -> Self {
            Self {
                id: Ok(::std::default::Default::default()),
            }
        }
    }
    impl NullableInner {
        pub fn id<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<i64>>,
            T::Error: ::std::fmt::Display,
        {
            self.id = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for id: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<NullableInner> for super::NullableInner {
        type Error = super::error::ConversionError;
        fn try_from(
            value: NullableInner,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self { id: value.id? })
        }
    }
    impl ::std::convert::From<super::NullableInner> for NullableInner {
        fn from(value: super::NullableInner) -> Self {
            Self { id: Ok(value.id) }
        }
    }
    #[derive(Clone, Debug)]
    pub struct PerComponentProject {
        address:
            ::std::result::Result<::std::option::Option<super::Address>, ::std::string::String>,
        contact:
            ::std::result::Result<::std::option::Option<super::Contact>, ::std::string::String>,
        pay_agreement: ::std::result::Result<super::PayAgreement, ::std::string::String>,
        region: ::std::result::Result<
            ::std::option::Option<super::PerComponentProjectRegion>,
            ::std::string::String,
        >,
        stage: ::std::result::Result<::std::option::Option<super::Stage>, ::std::string::String>,
    }
    impl ::std::default::Default for PerComponentProject {
        fn default() -> Self {
            Self {
                address: Ok(::std::default::Default::default()),
                contact: Ok(::std::default::Default::default()),
                pay_agreement: Err("no value supplied for pay_agreement".to_string()),
                region: Ok(::std::default::Default::default()),
                stage: Ok(::std::default::Default::default()),
            }
        }
    }
    impl PerComponentProject {
        pub fn address<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::Address>>,
            T::Error: ::std::fmt::Display,
        {
            self.address = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for address: {e}"));
            self
        }
        pub fn contact<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::Contact>>,
            T::Error: ::std::fmt::Display,
        {
            self.contact = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for contact: {e}"));
            self
        }
        pub fn pay_agreement<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::PayAgreement>,
            T::Error: ::std::fmt::Display,
        {
            self.pay_agreement = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for pay_agreement: {e}"));
            self
        }
        pub fn region<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::PerComponentProjectRegion>>,
            T::Error: ::std::fmt::Display,
        {
            self.region = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for region: {e}"));
            self
        }
        pub fn stage<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::Stage>>,
            T::Error: ::std::fmt::Display,
        {
            self.stage = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for stage: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<PerComponentProject> for super::PerComponentProject {
        type Error = super::error::ConversionError;
        fn try_from(
            value: PerComponentProject,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                address: value.address?,
                contact: value.contact?,
                pay_agreement: value.pay_agreement?,
                region: value.region?,
                stage: value.stage?,
            })
        }
    }
    impl ::std::convert::From<super::PerComponentProject> for PerComponentProject {
        fn from(value: super::PerComponentProject) -> Self {
            Self {
                address: Ok(value.address),
                contact: Ok(value.contact),
                pay_agreement: Ok(value.pay_agreement),
                region: Ok(value.region),
                stage: Ok(value.stage),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct Record {
        id: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
    }
    impl ::std::default::Default for Record {
        fn default() -> Self {
            Self {
                id: Ok(::std::default::Default::default()),
            }
        }
    }
    impl Record {
        pub fn id<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<i64>>,
            T::Error: ::std::fmt::Display,
        {
            self.id = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for id: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<Record> for super::Record {
        type Error = super::error::ConversionError;
        fn try_from(value: Record) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self { id: value.id? })
        }
    }
    impl ::std::convert::From<super::Record> for Record {
        fn from(value: super::Record) -> Self {
            Self { id: Ok(value.id) }
        }
    }
    #[derive(Clone, Debug)]
    pub struct SinglePayProject {
        address: ::std::result::Result<
            ::std::option::Option<super::SinglePayProjectAddress>,
            ::std::string::String,
        >,
        contact:
            ::std::result::Result<::std::option::Option<super::Contact>, ::std::string::String>,
        data: ::std::result::Result<::std::option::Option<super::Data>, ::std::string::String>,
        pay_agreement:
            ::std::result::Result<super::SinglePayProjectPayAgreement, ::std::string::String>,
        stage: ::std::result::Result<
            ::std::option::Option<super::SinglePayProjectStage>,
            ::std::string::String,
        >,
    }
    impl ::std::default::Default for SinglePayProject {
        fn default() -> Self {
            Self {
                address: Ok(::std::default::Default::default()),
                contact: Ok(::std::default::Default::default()),
                data: Ok(::std::default::Default::default()),
                pay_agreement: Err("no value supplied for pay_agreement".to_string()),
                stage: Ok(::std::default::Default::default()),
            }
        }
    }
    impl SinglePayProject {
        pub fn address<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::SinglePayProjectAddress>>,
            T::Error: ::std::fmt::Display,
        {
            self.address = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for address: {e}"));
            self
        }
        pub fn contact<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::Contact>>,
            T::Error: ::std::fmt::Display,
        {
            self.contact = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for contact: {e}"));
            self
        }
        pub fn data<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::Data>>,
            T::Error: ::std::fmt::Display,
        {
            self.data = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for data: {e}"));
            self
        }
        pub fn pay_agreement<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::SinglePayProjectPayAgreement>,
            T::Error: ::std::fmt::Display,
        {
            self.pay_agreement = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for pay_agreement: {e}"));
            self
        }
        pub fn stage<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::SinglePayProjectStage>>,
            T::Error: ::std::fmt::Display,
        {
            self.stage = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for stage: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<SinglePayProject> for super::SinglePayProject {
        type Error = super::error::ConversionError;
        fn try_from(
            value: SinglePayProject,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                address: value.address?,
                contact: value.contact?,
                data: value.data?,
                pay_agreement: value.pay_agreement?,
                stage: value.stage?,
            })
        }
    }
    impl ::std::convert::From<super::SinglePayProject> for SinglePayProject {
        fn from(value: super::SinglePayProject) -> Self {
            Self {
                address: Ok(value.address),
                contact: Ok(value.contact),
                data: Ok(value.data),
                pay_agreement: Ok(value.pay_agreement),
                stage: Ok(value.stage),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct SinglePayProjectAddress {
        suite: ::std::result::Result<i64, ::std::string::String>,
    }
    impl ::std::default::Default for SinglePayProjectAddress {
        fn default() -> Self {
            Self {
                suite: Err("no value supplied for suite".to_string()),
            }
        }
    }
    impl SinglePayProjectAddress {
        pub fn suite<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<i64>,
            T::Error: ::std::fmt::Display,
        {
            self.suite = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for suite: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<SinglePayProjectAddress> for super::SinglePayProjectAddress {
        type Error = super::error::ConversionError;
        fn try_from(
            value: SinglePayProjectAddress,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                suite: value.suite?,
            })
        }
    }
    impl ::std::convert::From<super::SinglePayProjectAddress> for SinglePayProjectAddress {
        fn from(value: super::SinglePayProjectAddress) -> Self {
            Self {
                suite: Ok(value.suite),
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
