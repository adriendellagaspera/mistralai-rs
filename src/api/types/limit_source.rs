pub use crate::prelude::*;

/// Where a limit that holds a user or an API key on their own comes from (see `resolve_holding`).
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LimitSource {
    Override,
    Group,
    Default,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for LimitSource {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Override => serializer.serialize_str("override"),
            Self::Group => serializer.serialize_str("group"),
            Self::Default => serializer.serialize_str("default"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for LimitSource {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "override" => Ok(Self::Override),
            "group" => Ok(Self::Group),
            "default" => Ok(Self::Default),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for LimitSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Override => write!(f, "override"),
            Self::Group => write!(f, "group"),
            Self::Default => write!(f, "default"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
