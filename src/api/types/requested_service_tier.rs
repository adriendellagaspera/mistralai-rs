pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RequestedServiceTier {
    Auto,
    Priority,
    Fast,
    StandardOnly,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for RequestedServiceTier {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Auto => serializer.serialize_str("auto"),
            Self::Priority => serializer.serialize_str("priority"),
            Self::Fast => serializer.serialize_str("fast"),
            Self::StandardOnly => serializer.serialize_str("standard_only"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for RequestedServiceTier {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "auto" => Ok(Self::Auto),
            "priority" => Ok(Self::Priority),
            "fast" => Ok(Self::Fast),
            "standard_only" => Ok(Self::StandardOnly),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for RequestedServiceTier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Auto => write!(f, "auto"),
            Self::Priority => write!(f, "priority"),
            Self::Fast => write!(f, "fast"),
            Self::StandardOnly => write!(f, "standard_only"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
