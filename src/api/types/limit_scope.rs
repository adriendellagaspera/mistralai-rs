pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LimitScope {
    Org,
    Workspace,
    UserGroup,
    User,
    ApiKey,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for LimitScope {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Org => serializer.serialize_str("org"),
            Self::Workspace => serializer.serialize_str("workspace"),
            Self::UserGroup => serializer.serialize_str("user_group"),
            Self::User => serializer.serialize_str("user"),
            Self::ApiKey => serializer.serialize_str("api_key"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for LimitScope {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "org" => Ok(Self::Org),
            "workspace" => Ok(Self::Workspace),
            "user_group" => Ok(Self::UserGroup),
            "user" => Ok(Self::User),
            "api_key" => Ok(Self::ApiKey),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for LimitScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Org => write!(f, "org"),
            Self::Workspace => write!(f, "workspace"),
            Self::UserGroup => write!(f, "user_group"),
            Self::User => write!(f, "user"),
            Self::ApiKey => write!(f, "api_key"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
