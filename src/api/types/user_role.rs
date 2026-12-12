pub use crate::prelude::*;

/// Deprecated role code. Use the role names that `GET /v1/admin/roles` returns.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UserRole {
    A,
    M,
    B,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for UserRole {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::A => serializer.serialize_str("A"),
            Self::M => serializer.serialize_str("M"),
            Self::B => serializer.serialize_str("B"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for UserRole {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "A" => Ok(Self::A),
            "M" => Ok(Self::M),
            "B" => Ok(Self::B),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for UserRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::A => write!(f, "A"),
            Self::M => write!(f, "M"),
            Self::B => write!(f, "B"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
