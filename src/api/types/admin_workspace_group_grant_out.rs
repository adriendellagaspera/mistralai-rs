pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AdminWorkspaceGroupGrantOut {
    /// ID of the group assigned to the Workspace.
    #[serde(default)]
    pub group_id: String,
    /// Name of the group assigned to the Workspace.
    #[serde(default)]
    pub group_name: String,
    /// Names of the Workspace roles the group assignment grants.
    #[serde(default)]
    pub roles: Vec<AdminWorkspaceGroupGrantOutRolesItem>,
}

impl AdminWorkspaceGroupGrantOut {
    pub fn builder() -> AdminWorkspaceGroupGrantOutBuilder {
        <AdminWorkspaceGroupGrantOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminWorkspaceGroupGrantOutBuilder {
    group_id: Option<String>,
    group_name: Option<String>,
    roles: Option<Vec<AdminWorkspaceGroupGrantOutRolesItem>>,
}

impl AdminWorkspaceGroupGrantOutBuilder {
    pub fn group_id(mut self, value: impl Into<String>) -> Self {
        self.group_id = Some(value.into());
        self
    }

    pub fn group_name(mut self, value: impl Into<String>) -> Self {
        self.group_name = Some(value.into());
        self
    }

    pub fn roles(mut self, value: Vec<AdminWorkspaceGroupGrantOutRolesItem>) -> Self {
        self.roles = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AdminWorkspaceGroupGrantOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`group_id`](AdminWorkspaceGroupGrantOutBuilder::group_id)
    /// - [`group_name`](AdminWorkspaceGroupGrantOutBuilder::group_name)
    /// - [`roles`](AdminWorkspaceGroupGrantOutBuilder::roles)
    pub fn build(self) -> Result<AdminWorkspaceGroupGrantOut, BuildError> {
        Ok(AdminWorkspaceGroupGrantOut {
            group_id: self
                .group_id
                .ok_or_else(|| BuildError::missing_field("group_id"))?,
            group_name: self
                .group_name
                .ok_or_else(|| BuildError::missing_field("group_name"))?,
            roles: self
                .roles
                .ok_or_else(|| BuildError::missing_field("roles"))?,
        })
    }
}
