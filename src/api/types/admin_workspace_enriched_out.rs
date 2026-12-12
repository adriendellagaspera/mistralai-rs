pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AdminWorkspaceEnrichedOut {
    /// Workspace description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Number of groups assigned to the Workspace.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub groups_count: Option<i64>,
    /// Workspace icon.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Whether this is the default Workspace for the Organization.
    #[serde(default)]
    pub is_default: bool,
    /// Number of members in the Workspace.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub members_count: Option<i64>,
    /// Workspace name.
    #[serde(default)]
    pub name: String,
    /// Deprecated first role of 'raw_roles'. Use 'raw_roles' instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw_role: Option<AdminWorkspaceEnrichedOutRawRole>,
    /// Roles granted for the Workspace.
    #[serde(default)]
    pub raw_roles: Vec<AdminWorkspaceEnrichedOutRawRolesItem>,
    /// Deprecated name of the first role of 'raw_roles'. Use 'raw_roles' instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    /// Workspace spending limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spend_limit: Option<WorkspaceSpendLimitOut>,
    /// Workspace ID.
    #[serde(default)]
    pub uuid: String,
}

impl AdminWorkspaceEnrichedOut {
    pub fn builder() -> AdminWorkspaceEnrichedOutBuilder {
        <AdminWorkspaceEnrichedOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminWorkspaceEnrichedOutBuilder {
    description: Option<String>,
    groups_count: Option<i64>,
    icon: Option<String>,
    is_default: Option<bool>,
    members_count: Option<i64>,
    name: Option<String>,
    raw_role: Option<AdminWorkspaceEnrichedOutRawRole>,
    raw_roles: Option<Vec<AdminWorkspaceEnrichedOutRawRolesItem>>,
    role: Option<String>,
    spend_limit: Option<WorkspaceSpendLimitOut>,
    uuid: Option<String>,
}

impl AdminWorkspaceEnrichedOutBuilder {
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn groups_count(mut self, value: i64) -> Self {
        self.groups_count = Some(value);
        self
    }

    pub fn icon(mut self, value: impl Into<String>) -> Self {
        self.icon = Some(value.into());
        self
    }

    pub fn is_default(mut self, value: bool) -> Self {
        self.is_default = Some(value);
        self
    }

    pub fn members_count(mut self, value: i64) -> Self {
        self.members_count = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn raw_role(mut self, value: AdminWorkspaceEnrichedOutRawRole) -> Self {
        self.raw_role = Some(value);
        self
    }

    pub fn raw_roles(mut self, value: Vec<AdminWorkspaceEnrichedOutRawRolesItem>) -> Self {
        self.raw_roles = Some(value);
        self
    }

    pub fn role(mut self, value: impl Into<String>) -> Self {
        self.role = Some(value.into());
        self
    }

    pub fn spend_limit(mut self, value: WorkspaceSpendLimitOut) -> Self {
        self.spend_limit = Some(value);
        self
    }

    pub fn uuid(mut self, value: impl Into<String>) -> Self {
        self.uuid = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AdminWorkspaceEnrichedOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`is_default`](AdminWorkspaceEnrichedOutBuilder::is_default)
    /// - [`name`](AdminWorkspaceEnrichedOutBuilder::name)
    /// - [`raw_roles`](AdminWorkspaceEnrichedOutBuilder::raw_roles)
    /// - [`uuid`](AdminWorkspaceEnrichedOutBuilder::uuid)
    pub fn build(self) -> Result<AdminWorkspaceEnrichedOut, BuildError> {
        Ok(AdminWorkspaceEnrichedOut {
            description: self.description,
            groups_count: self.groups_count,
            icon: self.icon,
            is_default: self
                .is_default
                .ok_or_else(|| BuildError::missing_field("is_default"))?,
            members_count: self.members_count,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            raw_role: self.raw_role,
            raw_roles: self
                .raw_roles
                .ok_or_else(|| BuildError::missing_field("raw_roles"))?,
            role: self.role,
            spend_limit: self.spend_limit,
            uuid: self.uuid.ok_or_else(|| BuildError::missing_field("uuid"))?,
        })
    }
}
