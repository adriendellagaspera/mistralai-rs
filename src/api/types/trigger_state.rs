pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TriggerState {
    Active,
    DeactivatedByUser,
    DeactivatedAfterRepeatedFailures,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TriggerState {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Active => serializer.serialize_str("active"),
            Self::DeactivatedByUser => serializer.serialize_str("deactivated_by_user"),
            Self::DeactivatedAfterRepeatedFailures => {
                serializer.serialize_str("deactivated_after_repeated_failures")
            }
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TriggerState {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "active" => Ok(Self::Active),
            "deactivated_by_user" => Ok(Self::DeactivatedByUser),
            "deactivated_after_repeated_failures" => Ok(Self::DeactivatedAfterRepeatedFailures),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TriggerState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Active => write!(f, "active"),
            Self::DeactivatedByUser => write!(f, "deactivated_by_user"),
            Self::DeactivatedAfterRepeatedFailures => {
                write!(f, "deactivated_after_repeated_failures")
            }
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
