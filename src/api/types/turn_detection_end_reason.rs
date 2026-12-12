pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TurnDetectionEndReason {
    Threshold,
    Timeout,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TurnDetectionEndReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Threshold => serializer.serialize_str("threshold"),
            Self::Timeout => serializer.serialize_str("timeout"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TurnDetectionEndReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "threshold" => Ok(Self::Threshold),
            "timeout" => Ok(Self::Timeout),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TurnDetectionEndReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Threshold => write!(f, "threshold"),
            Self::Timeout => write!(f, "timeout"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
