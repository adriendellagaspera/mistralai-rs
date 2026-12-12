pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AdminUpdateGroupWorkspaceAssignmentIn {
    /// Simplified role names to add to the existing roles. Mutually exclusive with 'add_roles'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub add_role_names: Option<Vec<AdminUpdateGroupWorkspaceAssignmentInAddRoleNamesItem>>,
    /// Role values to add to the existing roles. Mutually exclusive with 'add_role_names'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub add_roles: Option<Vec<StaticWorkspaceRoles>>,
    /// Simplified role names to remove from the existing roles. Mutually exclusive with 'remove_roles'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remove_role_names: Option<Vec<AdminUpdateGroupWorkspaceAssignmentInRemoveRoleNamesItem>>,
    /// Role values to remove from the existing roles. Mutually exclusive with 'remove_role_names'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remove_roles: Option<Vec<StaticWorkspaceRoles>>,
    /// Deprecated single role value. Use 'role_names' instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<AdminUpdateGroupWorkspaceAssignmentInRole>,
    /// Simplified role names to assign. Mutually exclusive with 'roles'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role_names: Option<Vec<AdminUpdateGroupWorkspaceAssignmentInRoleNamesItem>>,
    /// Role values to assign. Mutually exclusive with 'role_names'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roles: Option<Vec<AdminUpdateGroupWorkspaceAssignmentInRolesItem>>,
}

impl AdminUpdateGroupWorkspaceAssignmentIn {
    pub fn builder() -> AdminUpdateGroupWorkspaceAssignmentInBuilder {
        <AdminUpdateGroupWorkspaceAssignmentInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminUpdateGroupWorkspaceAssignmentInBuilder {
    add_role_names: Option<Vec<AdminUpdateGroupWorkspaceAssignmentInAddRoleNamesItem>>,
    add_roles: Option<Vec<StaticWorkspaceRoles>>,
    remove_role_names: Option<Vec<AdminUpdateGroupWorkspaceAssignmentInRemoveRoleNamesItem>>,
    remove_roles: Option<Vec<StaticWorkspaceRoles>>,
    role: Option<AdminUpdateGroupWorkspaceAssignmentInRole>,
    role_names: Option<Vec<AdminUpdateGroupWorkspaceAssignmentInRoleNamesItem>>,
    roles: Option<Vec<AdminUpdateGroupWorkspaceAssignmentInRolesItem>>,
}

impl AdminUpdateGroupWorkspaceAssignmentInBuilder {
    pub fn add_role_names(
        mut self,
        value: Vec<AdminUpdateGroupWorkspaceAssignmentInAddRoleNamesItem>,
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
        value: Vec<AdminUpdateGroupWorkspaceAssignmentInRemoveRoleNamesItem>,
    ) -> Self {
        self.remove_role_names = Some(value);
        self
    }

    pub fn remove_roles(mut self, value: Vec<StaticWorkspaceRoles>) -> Self {
        self.remove_roles = Some(value);
        self
    }

    pub fn role(mut self, value: AdminUpdateGroupWorkspaceAssignmentInRole) -> Self {
        self.role = Some(value);
        self
    }

    pub fn role_names(
        mut self,
        value: Vec<AdminUpdateGroupWorkspaceAssignmentInRoleNamesItem>,
    ) -> Self {
        self.role_names = Some(value);
        self
    }

    pub fn roles(mut self, value: Vec<AdminUpdateGroupWorkspaceAssignmentInRolesItem>) -> Self {
        self.roles = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AdminUpdateGroupWorkspaceAssignmentIn`].
    pub fn build(self) -> Result<AdminUpdateGroupWorkspaceAssignmentIn, BuildError> {
        Ok(AdminUpdateGroupWorkspaceAssignmentIn {
            add_role_names: self.add_role_names,
            add_roles: self.add_roles,
            remove_role_names: self.remove_role_names,
            remove_roles: self.remove_roles,
            role: self.role,
            role_names: self.role_names,
            roles: self.roles,
        })
    }
}
