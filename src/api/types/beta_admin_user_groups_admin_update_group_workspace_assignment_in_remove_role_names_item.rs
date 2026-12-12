pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AdminUpdateGroupWorkspaceAssignmentInRemoveRoleNamesItem {
    User,
    Dev,
    MistralCodeUser,
    CloudUser,
    WorkspaceContributor,
    WorkspaceAdmin,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for AdminUpdateGroupWorkspaceAssignmentInRemoveRoleNamesItem {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::User => serializer.serialize_str("user"),
            Self::Dev => serializer.serialize_str("dev"),
            Self::MistralCodeUser => serializer.serialize_str("mistral_code_user"),
            Self::CloudUser => serializer.serialize_str("cloud_user"),
            Self::WorkspaceContributor => serializer.serialize_str("workspace_contributor"),
            Self::WorkspaceAdmin => serializer.serialize_str("workspace_admin"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for AdminUpdateGroupWorkspaceAssignmentInRemoveRoleNamesItem {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "user" => Ok(Self::User),
            "dev" => Ok(Self::Dev),
            "mistral_code_user" => Ok(Self::MistralCodeUser),
            "cloud_user" => Ok(Self::CloudUser),
            "workspace_contributor" => Ok(Self::WorkspaceContributor),
            "workspace_admin" => Ok(Self::WorkspaceAdmin),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for AdminUpdateGroupWorkspaceAssignmentInRemoveRoleNamesItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::User => write!(f, "user"),
            Self::Dev => write!(f, "dev"),
            Self::MistralCodeUser => write!(f, "mistral_code_user"),
            Self::CloudUser => write!(f, "cloud_user"),
            Self::WorkspaceContributor => write!(f, "workspace_contributor"),
            Self::WorkspaceAdmin => write!(f, "workspace_admin"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
