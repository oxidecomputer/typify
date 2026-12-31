#![deny(warnings)]
#[doc = "`Doodad`"]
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
pub struct Doodad {
    #[serde(default = "defaults::doodad_when")]
    pub when: ::chrono::DateTime<::chrono::offset::Utc>,
}
impl Doodad {
    pub fn builder() -> builder::Doodad {
        ::std::default::Default::default()
    }
}
impl ::std::default::Default for Doodad {
    fn default() -> Self {
        Self {
            when: defaults::doodad_when(),
        }
    }
}
#[doc = "`MrDefaultNumbers`"]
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
pub struct MrDefaultNumbers {
    #[serde(default = "defaults::mr_default_numbers_big_nullable")]
    pub big_nullable: ::std::option::Option<::std::num::NonZeroU64>,
    #[serde(default = "defaults::default_nzu64::<::std::num::NonZeroU16, 3>")]
    pub little_u16: ::std::num::NonZeroU16,
    #[serde(default = "defaults::default_nzu64::<::std::num::NonZeroU8, 2>")]
    pub little_u8: ::std::num::NonZeroU8,
}
impl MrDefaultNumbers {
    pub fn builder() -> builder::MrDefaultNumbers {
        ::std::default::Default::default()
    }
}
impl ::std::default::Default for MrDefaultNumbers {
    fn default() -> Self {
        Self {
            big_nullable: defaults::mr_default_numbers_big_nullable(),
            little_u16: defaults::default_nzu64::<::std::num::NonZeroU16, 3>(),
            little_u8: defaults::default_nzu64::<::std::num::NonZeroU8, 2>(),
        }
    }
}
#[doc = "`NullDefaults`"]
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
pub struct NullDefaults {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub nullable_bounded_int: ::std::option::Option<::std::num::NonZeroU64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub nullable_int: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub nullable_object: ::std::option::Option<NullDefaultsNullableObject>,
}
impl NullDefaults {
    pub fn builder() -> builder::NullDefaults {
        ::std::default::Default::default()
    }
}
#[doc = "`NullDefaultsNullableObject`"]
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
pub struct NullDefaultsNullableObject {
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub a: ::std::option::Option<i64>,
}
impl NullDefaultsNullableObject {
    pub fn builder() -> builder::NullDefaultsNullableObject {
        ::std::default::Default::default()
    }
}
#[doc = "`OuterThing`"]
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
pub struct OuterThing {
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub thing: ::std::option::Option<ThingWithDefaults>,
}
impl OuterThing {
    pub fn builder() -> builder::OuterThing {
        ::std::default::Default::default()
    }
}
#[doc = "`TestBed`"]
#[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug, Eq, Hash, PartialEq)]
pub struct TestBed {
    #[serde(default = "defaults::test_bed_any")]
    pub any: ::std::vec::Vec<::serde_json::Value>,
    #[serde(default = "defaults::test_bed_id")]
    pub id: ::uuid::Uuid,
}
impl TestBed {
    pub fn builder() -> builder::TestBed {
        ::std::default::Default::default()
    }
}
impl ::std::default::Default for TestBed {
    fn default() -> Self {
        Self {
            any: defaults::test_bed_any(),
            id: defaults::test_bed_id(),
        }
    }
}
#[doc = "`ThingWithDefaults`"]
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
#[serde(deny_unknown_fields)]
pub struct ThingWithDefaults {
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub a: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "type",
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub type_: ::std::option::Option<::std::string::String>,
}
impl ThingWithDefaults {
    pub fn builder() -> builder::ThingWithDefaults {
        ::std::default::Default::default()
    }
}
impl ::std::default::Default for ThingWithDefaults {
    fn default() -> Self {
        ThingWithDefaults {
            a: ::std::default::Default::default(),
            type_: ::std::option::Option::Some("bee".to_string()),
        }
    }
}
#[doc = "`UInt`"]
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
pub struct UInt(pub i64);
impl ::std::ops::Deref for UInt {
    type Target = i64;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl ::std::convert::From<UInt> for i64 {
    fn from(value: UInt) -> Self {
        value.0
    }
}
impl ::std::convert::From<i64> for UInt {
    fn from(value: i64) -> Self {
        Self(value)
    }
}
impl ::std::fmt::Display for UInt {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        self.0.fmt(f)
    }
}
impl ::std::str::FromStr for UInt {
    type Err = <i64 as ::std::str::FromStr>::Err;
    fn from_str(value: &str) -> ::std::result::Result<Self, Self::Err> {
        Ok(Self(value.parse()?))
    }
}
#[doc = "`UIntContainer`"]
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
pub struct UIntContainer {
    #[serde(default = "defaults::u_int_container_max_path")]
    pub max_path: UInt,
}
impl UIntContainer {
    pub fn builder() -> builder::UIntContainer {
        ::std::default::Default::default()
    }
}
impl ::std::default::Default for UIntContainer {
    fn default() -> Self {
        Self {
            max_path: defaults::u_int_container_max_path(),
        }
    }
}
#[doc = " Types for composing complex structures."]
pub mod builder {
    #[derive(Clone, Debug)]
    pub struct Doodad {
        when:
            ::std::result::Result<::chrono::DateTime<::chrono::offset::Utc>, ::std::string::String>,
    }
    impl ::std::default::Default for Doodad {
        fn default() -> Self {
            Self {
                when: Ok(super::defaults::doodad_when()),
            }
        }
    }
    impl Doodad {
        pub fn when<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::chrono::DateTime<::chrono::offset::Utc>>,
            T::Error: ::std::fmt::Display,
        {
            self.when = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for when: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<Doodad> for super::Doodad {
        type Error = super::error::ConversionError;
        fn try_from(value: Doodad) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self { when: value.when? })
        }
    }
    impl ::std::convert::From<super::Doodad> for Doodad {
        fn from(value: super::Doodad) -> Self {
            Self {
                when: Ok(value.when),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct MrDefaultNumbers {
        big_nullable: ::std::result::Result<
            ::std::option::Option<::std::num::NonZeroU64>,
            ::std::string::String,
        >,
        little_u16: ::std::result::Result<::std::num::NonZeroU16, ::std::string::String>,
        little_u8: ::std::result::Result<::std::num::NonZeroU8, ::std::string::String>,
    }
    impl ::std::default::Default for MrDefaultNumbers {
        fn default() -> Self {
            Self {
                big_nullable: Ok(super::defaults::mr_default_numbers_big_nullable()),
                little_u16: Ok(super::defaults::default_nzu64::<::std::num::NonZeroU16, 3>()),
                little_u8: Ok(super::defaults::default_nzu64::<::std::num::NonZeroU8, 2>()),
            }
        }
    }
    impl MrDefaultNumbers {
        pub fn big_nullable<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<::std::num::NonZeroU64>>,
            T::Error: ::std::fmt::Display,
        {
            self.big_nullable = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for big_nullable: {e}"));
            self
        }
        pub fn little_u16<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::num::NonZeroU16>,
            T::Error: ::std::fmt::Display,
        {
            self.little_u16 = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for little_u16: {e}"));
            self
        }
        pub fn little_u8<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::num::NonZeroU8>,
            T::Error: ::std::fmt::Display,
        {
            self.little_u8 = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for little_u8: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<MrDefaultNumbers> for super::MrDefaultNumbers {
        type Error = super::error::ConversionError;
        fn try_from(
            value: MrDefaultNumbers,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                big_nullable: value.big_nullable?,
                little_u16: value.little_u16?,
                little_u8: value.little_u8?,
            })
        }
    }
    impl ::std::convert::From<super::MrDefaultNumbers> for MrDefaultNumbers {
        fn from(value: super::MrDefaultNumbers) -> Self {
            Self {
                big_nullable: Ok(value.big_nullable),
                little_u16: Ok(value.little_u16),
                little_u8: Ok(value.little_u8),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct NullDefaults {
        nullable_bounded_int: ::std::result::Result<
            ::std::option::Option<::std::num::NonZeroU64>,
            ::std::string::String,
        >,
        nullable_int: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
        nullable_object: ::std::result::Result<
            ::std::option::Option<super::NullDefaultsNullableObject>,
            ::std::string::String,
        >,
    }
    impl ::std::default::Default for NullDefaults {
        fn default() -> Self {
            Self {
                nullable_bounded_int: Ok(::std::default::Default::default()),
                nullable_int: Ok(::std::default::Default::default()),
                nullable_object: Ok(::std::default::Default::default()),
            }
        }
    }
    impl NullDefaults {
        pub fn nullable_bounded_int<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<::std::num::NonZeroU64>>,
            T::Error: ::std::fmt::Display,
        {
            self.nullable_bounded_int = value.try_into().map_err(|e| {
                format!("error converting supplied value for nullable_bounded_int: {e}")
            });
            self
        }
        pub fn nullable_int<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<i64>>,
            T::Error: ::std::fmt::Display,
        {
            self.nullable_int = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for nullable_int: {e}"));
            self
        }
        pub fn nullable_object<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::NullDefaultsNullableObject>>,
            T::Error: ::std::fmt::Display,
        {
            self.nullable_object = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for nullable_object: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<NullDefaults> for super::NullDefaults {
        type Error = super::error::ConversionError;
        fn try_from(
            value: NullDefaults,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                nullable_bounded_int: value.nullable_bounded_int?,
                nullable_int: value.nullable_int?,
                nullable_object: value.nullable_object?,
            })
        }
    }
    impl ::std::convert::From<super::NullDefaults> for NullDefaults {
        fn from(value: super::NullDefaults) -> Self {
            Self {
                nullable_bounded_int: Ok(value.nullable_bounded_int),
                nullable_int: Ok(value.nullable_int),
                nullable_object: Ok(value.nullable_object),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct NullDefaultsNullableObject {
        a: ::std::result::Result<::std::option::Option<i64>, ::std::string::String>,
    }
    impl ::std::default::Default for NullDefaultsNullableObject {
        fn default() -> Self {
            Self {
                a: Ok(::std::default::Default::default()),
            }
        }
    }
    impl NullDefaultsNullableObject {
        pub fn a<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<i64>>,
            T::Error: ::std::fmt::Display,
        {
            self.a = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for a: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<NullDefaultsNullableObject> for super::NullDefaultsNullableObject {
        type Error = super::error::ConversionError;
        fn try_from(
            value: NullDefaultsNullableObject,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self { a: value.a? })
        }
    }
    impl ::std::convert::From<super::NullDefaultsNullableObject> for NullDefaultsNullableObject {
        fn from(value: super::NullDefaultsNullableObject) -> Self {
            Self { a: Ok(value.a) }
        }
    }
    #[derive(Clone, Debug)]
    pub struct OuterThing {
        thing: ::std::result::Result<
            ::std::option::Option<super::ThingWithDefaults>,
            ::std::string::String,
        >,
    }
    impl ::std::default::Default for OuterThing {
        fn default() -> Self {
            Self {
                thing: Ok(::std::default::Default::default()),
            }
        }
    }
    impl OuterThing {
        pub fn thing<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::ThingWithDefaults>>,
            T::Error: ::std::fmt::Display,
        {
            self.thing = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for thing: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<OuterThing> for super::OuterThing {
        type Error = super::error::ConversionError;
        fn try_from(
            value: OuterThing,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                thing: value.thing?,
            })
        }
    }
    impl ::std::convert::From<super::OuterThing> for OuterThing {
        fn from(value: super::OuterThing) -> Self {
            Self {
                thing: Ok(value.thing),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct TestBed {
        any: ::std::result::Result<::std::vec::Vec<::serde_json::Value>, ::std::string::String>,
        id: ::std::result::Result<::uuid::Uuid, ::std::string::String>,
    }
    impl ::std::default::Default for TestBed {
        fn default() -> Self {
            Self {
                any: Ok(super::defaults::test_bed_any()),
                id: Ok(super::defaults::test_bed_id()),
            }
        }
    }
    impl TestBed {
        pub fn any<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::vec::Vec<::serde_json::Value>>,
            T::Error: ::std::fmt::Display,
        {
            self.any = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for any: {e}"));
            self
        }
        pub fn id<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::uuid::Uuid>,
            T::Error: ::std::fmt::Display,
        {
            self.id = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for id: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<TestBed> for super::TestBed {
        type Error = super::error::ConversionError;
        fn try_from(value: TestBed) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                any: value.any?,
                id: value.id?,
            })
        }
    }
    impl ::std::convert::From<super::TestBed> for TestBed {
        fn from(value: super::TestBed) -> Self {
            Self {
                any: Ok(value.any),
                id: Ok(value.id),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct ThingWithDefaults {
        a: ::std::result::Result<
            ::std::option::Option<::std::string::String>,
            ::std::string::String,
        >,
        type_: ::std::result::Result<
            ::std::option::Option<::std::string::String>,
            ::std::string::String,
        >,
    }
    impl ::std::default::Default for ThingWithDefaults {
        fn default() -> Self {
            Self {
                a: Ok(::std::default::Default::default()),
                type_: Ok(::std::default::Default::default()),
            }
        }
    }
    impl ThingWithDefaults {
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
        pub fn type_<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.type_ = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for type_: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<ThingWithDefaults> for super::ThingWithDefaults {
        type Error = super::error::ConversionError;
        fn try_from(
            value: ThingWithDefaults,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                a: value.a?,
                type_: value.type_?,
            })
        }
    }
    impl ::std::convert::From<super::ThingWithDefaults> for ThingWithDefaults {
        fn from(value: super::ThingWithDefaults) -> Self {
            Self {
                a: Ok(value.a),
                type_: Ok(value.type_),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct UIntContainer {
        max_path: ::std::result::Result<super::UInt, ::std::string::String>,
    }
    impl ::std::default::Default for UIntContainer {
        fn default() -> Self {
            Self {
                max_path: Ok(super::defaults::u_int_container_max_path()),
            }
        }
    }
    impl UIntContainer {
        pub fn max_path<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<super::UInt>,
            T::Error: ::std::fmt::Display,
        {
            self.max_path = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for max_path: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<UIntContainer> for super::UIntContainer {
        type Error = super::error::ConversionError;
        fn try_from(
            value: UIntContainer,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                max_path: value.max_path?,
            })
        }
    }
    impl ::std::convert::From<super::UIntContainer> for UIntContainer {
        fn from(value: super::UIntContainer) -> Self {
            Self {
                max_path: Ok(value.max_path),
            }
        }
    }
}
#[doc = " Generation of default values for serde."]
pub mod defaults {
    pub(super) fn default_nzu64<T, const V: u64>() -> T
    where
        T: ::std::convert::TryFrom<::std::num::NonZeroU64>,
        <T as ::std::convert::TryFrom<::std::num::NonZeroU64>>::Error: ::std::fmt::Debug,
    {
        T::try_from(::std::num::NonZeroU64::try_from(V).unwrap()).unwrap()
    }
    pub(super) fn doodad_when() -> ::chrono::DateTime<::chrono::offset::Utc> {
        ::serde_json::from_str::<::chrono::DateTime<::chrono::offset::Utc>>(
            "\"1970-01-01T00:00:00Z\"",
        )
        .expect("invalid default provided")
    }
    pub(super) fn mr_default_numbers_big_nullable() -> ::std::option::Option<::std::num::NonZeroU64>
    {
        ::std::option::Option::Some(::std::num::NonZeroU64::new(1).unwrap())
    }
    pub(super) fn test_bed_any() -> ::std::vec::Vec<::serde_json::Value> {
        [
            ::serde_json::Value::Array(
                [
                    ::serde_json::Value::Number(::serde_json::Number::from(8i64)),
                    ::serde_json::Value::Number(::serde_json::Number::from(6i64)),
                    ::serde_json::Value::Number(::serde_json::Number::from(7i64)),
                ]
                .into_iter()
                .collect(),
            ),
            ::serde_json::Value::Array(
                [
                    ::serde_json::Value::Number(::serde_json::Number::from(5i64)),
                    ::serde_json::Value::Number(::serde_json::Number::from(3i64)),
                    ::serde_json::Value::Number(::serde_json::Number::from(0i64)),
                    ::serde_json::Value::Number(::serde_json::Number::from(9i64)),
                ]
                .into_iter()
                .collect(),
            ),
        ]
        .into_iter()
        .collect()
    }
    pub(super) fn test_bed_id() -> ::uuid::Uuid {
        ::serde_json::from_str::<::uuid::Uuid>("\"abc123-is-this-a-uuid\"")
            .expect("invalid default provided")
    }
    pub(super) fn u_int_container_max_path() -> super::UInt {
        super::UInt(1_i64)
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
