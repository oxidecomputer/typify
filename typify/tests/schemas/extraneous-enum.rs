#![deny(warnings)]
#[doc = "`LetterBox`"]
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
pub struct LetterBox {
    #[serde(
        default,
        deserialize_with = "::json_serde::deserialize_some",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub letter: ::std::option::Option<LetterBoxLetter>,
}
impl LetterBox {
    pub fn builder() -> builder::LetterBox {
        ::std::default::Default::default()
    }
}
#[doc = "`LetterBoxLetter`"]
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
pub enum LetterBoxLetter {
    #[serde(rename = "a")]
    A,
    #[serde(rename = "b")]
    B,
}
impl ::std::convert::TryFrom<&str> for LetterBoxLetter {
    type Error = self::error::ConversionError;
    fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for LetterBoxLetter {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::fmt::Display for LetterBoxLetter {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::A => f.write_str("a"),
            Self::B => f.write_str("b"),
        }
    }
}
impl ::std::str::FromStr for LetterBoxLetter {
    type Err = self::error::ConversionError;
    fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "a" => Ok(Self::A),
            "b" => Ok(Self::B),
            _ => Err("invalid value".into()),
        }
    }
}
#[doc = " Types for composing complex structures."]
pub mod builder {
    #[derive(Clone, Debug)]
    pub struct LetterBox {
        letter: ::std::result::Result<
            ::std::option::Option<super::LetterBoxLetter>,
            ::std::string::String,
        >,
    }
    impl ::std::default::Default for LetterBox {
        fn default() -> Self {
            Self {
                letter: Ok(::std::default::Default::default()),
            }
        }
    }
    impl LetterBox {
        pub fn letter<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::LetterBoxLetter>>,
            T::Error: ::std::fmt::Display,
        {
            self.letter = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for letter: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<LetterBox> for super::LetterBox {
        type Error = super::error::ConversionError;
        fn try_from(
            value: LetterBox,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                letter: value.letter?,
            })
        }
    }
    impl ::std::convert::From<super::LetterBox> for LetterBox {
        fn from(value: super::LetterBox) -> Self {
            Self {
                letter: Ok(value.letter),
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
