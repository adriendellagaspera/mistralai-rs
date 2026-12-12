pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum AdminWorkspaceEnrichedOutRawRolesItem {
    StaticWorkspaceRoles(StaticWorkspaceRoles),

    StaticOrganizationRoles(StaticOrganizationRoles),
}

impl AdminWorkspaceEnrichedOutRawRolesItem {
    pub fn is_static_workspace_roles(&self) -> bool {
        matches!(self, Self::StaticWorkspaceRoles(_))
    }

    pub fn is_static_organization_roles(&self) -> bool {
        matches!(self, Self::StaticOrganizationRoles(_))
    }

    pub fn as_static_workspace_roles(&self) -> Option<&StaticWorkspaceRoles> {
        match self {
            Self::StaticWorkspaceRoles(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_static_workspace_roles(self) -> Option<StaticWorkspaceRoles> {
        match self {
            Self::StaticWorkspaceRoles(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_static_organization_roles(&self) -> Option<&StaticOrganizationRoles> {
        match self {
            Self::StaticOrganizationRoles(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_static_organization_roles(self) -> Option<StaticOrganizationRoles> {
        match self {
            Self::StaticOrganizationRoles(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for AdminWorkspaceEnrichedOutRawRolesItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StaticWorkspaceRoles(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::StaticOrganizationRoles(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
