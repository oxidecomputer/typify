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
}
#[doc = " Generation of default values for serde."]
pub mod defaults {
    pub(super) fn doodad_when() -> ::chrono::DateTime<::chrono::offset::Utc> {
        ::serde_json::from_str::<::chrono::DateTime<::chrono::offset::Utc>>(
            "\"1970-01-01T00:00:00Z\"",
        )
        .expect("invalid default provided")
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
