pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AdminMemberWorkspaceInfo {
    /// Whether this is the default Workspace for the Organization.
    #[serde(default)]
    pub is_default: bool,
    /// Workspace name.
    #[serde(default)]
    pub name: String,
    /// Deprecated first role of 'raw_roles'. Use 'raw_roles' instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw_role: Option<StaticWorkspaceRoles>,
    /// Workspace roles assigned to the member.
    #[serde(default)]
    pub raw_roles: Vec<StaticWorkspaceRoles>,
    /// Deprecated name of the first role of 'raw_roles'. Use 'raw_roles' instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    /// Workspace ID.
    #[serde(default)]
    pub uuid: String,
}

impl AdminMemberWorkspaceInfo {
    pub fn builder() -> AdminMemberWorkspaceInfoBuilder {
        <AdminMemberWorkspaceInfoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminMemberWorkspaceInfoBuilder {
    is_default: Option<bool>,
    name: Option<String>,
    raw_role: Option<StaticWorkspaceRoles>,
    raw_roles: Option<Vec<StaticWorkspaceRoles>>,
    role: Option<String>,
    uuid: Option<String>,
}

impl AdminMemberWorkspaceInfoBuilder {
    pub fn is_default(mut self, value: bool) -> Self {
        self.is_default = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn raw_role(mut self, value: StaticWorkspaceRoles) -> Self {
        self.raw_role = Some(value);
        self
    }

    pub fn raw_roles(mut self, value: Vec<StaticWorkspaceRoles>) -> Self {
        self.raw_roles = Some(value);
        self
    }

    pub fn role(mut self, value: impl Into<String>) -> Self {
        self.role = Some(value.into());
        self
    }

    pub fn uuid(mut self, value: impl Into<String>) -> Self {
        self.uuid = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AdminMemberWorkspaceInfo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`is_default`](AdminMemberWorkspaceInfoBuilder::is_default)
    /// - [`name`](AdminMemberWorkspaceInfoBuilder::name)
    /// - [`raw_roles`](AdminMemberWorkspaceInfoBuilder::raw_roles)
    /// - [`uuid`](AdminMemberWorkspaceInfoBuilder::uuid)
    pub fn build(self) -> Result<AdminMemberWorkspaceInfo, BuildError> {
        Ok(AdminMemberWorkspaceInfo {
            is_default: self
                .is_default
                .ok_or_else(|| BuildError::missing_field("is_default"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            raw_role: self.raw_role,
            raw_roles: self
                .raw_roles
                .ok_or_else(|| BuildError::missing_field("raw_roles"))?,
            role: self.role,
            uuid: self.uuid.ok_or_else(|| BuildError::missing_field("uuid"))?,
        })
    }
}
