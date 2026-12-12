pub use crate::prelude::*;

/// Workspace member to add or update, either by setting its roles or by adding and removing some.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AdminWorkspaceMemberUpsertSingleIn {
    /// Simplified role names to add to the existing roles. Mutually exclusive with 'add_roles'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub add_role_names: Option<Vec<AdminWorkspaceMemberUpsertSingleInAddRoleNamesItem>>,
    /// Role values to add to the existing roles. Mutually exclusive with 'add_role_names'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub add_roles: Option<Vec<StaticWorkspaceRoles>>,
    /// Simplified role names to remove from the existing roles. Mutually exclusive with 'remove_roles'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remove_role_names: Option<Vec<AdminWorkspaceMemberUpsertSingleInRemoveRoleNamesItem>>,
    /// Role values to remove from the existing roles. Mutually exclusive with 'remove_role_names'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remove_roles: Option<Vec<StaticWorkspaceRoles>>,
    /// Deprecated legacy single role value, kept for backward compatibility. Mutually exclusive with 'role_name'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<AdminWorkspaceMemberUpsertSingleInRole>,
    /// Deprecated single role name, kept for backward compatibility. Mutually exclusive with 'role'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role_name: Option<AdminWorkspaceMemberUpsertSingleInRoleName>,
    /// Simplified role names to assign. Mutually exclusive with 'roles'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role_names: Option<Vec<AdminWorkspaceMemberUpsertSingleInRoleNamesItem>>,
    /// Role values to assign. Mutually exclusive with 'role_names'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roles: Option<AdminWorkspaceMemberUpsertSingleInRoles>,
    /// User ID of the Workspace member.
    #[serde(default)]
    pub user_uuid: String,
}

impl AdminWorkspaceMemberUpsertSingleIn {
    pub fn builder() -> AdminWorkspaceMemberUpsertSingleInBuilder {
        <AdminWorkspaceMemberUpsertSingleInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminWorkspaceMemberUpsertSingleInBuilder {
    add_role_names: Option<Vec<AdminWorkspaceMemberUpsertSingleInAddRoleNamesItem>>,
    add_roles: Option<Vec<StaticWorkspaceRoles>>,
    remove_role_names: Option<Vec<AdminWorkspaceMemberUpsertSingleInRemoveRoleNamesItem>>,
    remove_roles: Option<Vec<StaticWorkspaceRoles>>,
    role: Option<AdminWorkspaceMemberUpsertSingleInRole>,
    role_name: Option<AdminWorkspaceMemberUpsertSingleInRoleName>,
    role_names: Option<Vec<AdminWorkspaceMemberUpsertSingleInRoleNamesItem>>,
    roles: Option<AdminWorkspaceMemberUpsertSingleInRoles>,
    user_uuid: Option<String>,
}

impl AdminWorkspaceMemberUpsertSingleInBuilder {
    pub fn add_role_names(
        mut self,
        value: Vec<AdminWorkspaceMemberUpsertSingleInAddRoleNamesItem>,
    ) -> Self {
        self.add_role_names = Some(value);
        self
    }

    pub fn add_roles(mut self, value: Vec<StaticWorkspaceRoles>) -> Self {
        self.add_roles = Some(value);
        self
    }

    pub fn remove_role_names(
        mut self,
        value: Vec<AdminWorkspaceMemberUpsertSingleInRemoveRoleNamesItem>,
    ) -> Self {
        self.remove_role_names = Some(value);
        self
    }

    pub fn remove_roles(mut self, value: Vec<StaticWorkspaceRoles>) -> Self {
        self.remove_roles = Some(value);
        self
    }

    pub fn role(mut self, value: AdminWorkspaceMemberUpsertSingleInRole) -> Self {
        self.role = Some(value);
        self
    }

    pub fn role_name(mut self, value: AdminWorkspaceMemberUpsertSingleInRoleName) -> Self {
        self.role_name = Some(value);
        self
    }

    pub fn role_names(
        mut self,
        value: Vec<AdminWorkspaceMemberUpsertSingleInRoleNamesItem>,
    ) -> Self {
        self.role_names = Some(value);
        self
    }

    pub fn roles(mut self, value: AdminWorkspaceMemberUpsertSingleInRoles) -> Self {
        self.roles = Some(value);
        self
    }

    pub fn user_uuid(mut self, value: impl Into<String>) -> Self {
        self.user_uuid = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AdminWorkspaceMemberUpsertSingleIn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`user_uuid`](AdminWorkspaceMemberUpsertSingleInBuilder::user_uuid)
    pub fn build(self) -> Result<AdminWorkspaceMemberUpsertSingleIn, BuildError> {
        Ok(AdminWorkspaceMemberUpsertSingleIn {
            add_role_names: self.add_role_names,
            add_roles: self.add_roles,
            remove_role_names: self.remove_role_names,
            remove_roles: self.remove_roles,
            role: self.role,
            role_name: self.role_name,
            role_names: self.role_names,
            roles: self.roles,
            user_uuid: self
                .user_uuid
                .ok_or_else(|| BuildError::missing_field("user_uuid"))?,
        })
    }
}
