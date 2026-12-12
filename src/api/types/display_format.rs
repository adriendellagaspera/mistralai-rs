pub use crate::prelude::*;

/// How an evaluator's numeric values render: ``percent``, ``integer`` or ``number``.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DisplayFormat {
    Number,
    Percent,
    Integer,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for DisplayFormat {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Number => serializer.serialize_str("number"),
            Self::Percent => serializer.serialize_str("percent"),
            Self::Integer => serializer.serialize_str("integer"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for DisplayFormat {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "number" => Ok(Self::Number),
            "percent" => Ok(Self::Percent),
            "integer" => Ok(Self::Integer),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for DisplayFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Number => write!(f, "number"),
            Self::Percent => write!(f, "percent"),
            Self::Integer => write!(f, "integer"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
