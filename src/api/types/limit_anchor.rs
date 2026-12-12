pub use crate::prelude::*;

/// Where a limit's windows are counted from.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LimitAnchor {
    Calendar,
    Start,
    FirstUse,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for LimitAnchor {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Calendar => serializer.serialize_str("calendar"),
            Self::Start => serializer.serialize_str("start"),
            Self::FirstUse => serializer.serialize_str("first_use"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for LimitAnchor {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "calendar" => Ok(Self::Calendar),
            "start" => Ok(Self::Start),
            "first_use" => Ok(Self::FirstUse),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for LimitAnchor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Calendar => write!(f, "calendar"),
            Self::Start => write!(f, "start"),
            Self::FirstUse => write!(f, "first_use"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
