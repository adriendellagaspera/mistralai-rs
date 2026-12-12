pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AdminWorkspaceMemberOut {
    /// Whether the user is a direct member of the Workspace. Members who only belong to it through a group are managed by changing the group.
    #[serde(default)]
    pub direct_member: bool,
    /// Email address of the Workspace member.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Whether the member is managed by an external identity provider, through SSO or SCIM.
    #[serde(default)]
    pub externally_managed: bool,
    /// Groups assigned to the Workspace that grant the member roles, with the roles each one grants.
    #[serde(default)]
    pub group_grants: Vec<AdminWorkspaceGroupGrantOut>,
    /// Name of the Workspace member.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Names of the Workspace roles assigned directly to the member.
    #[serde(default)]
    pub roles: Vec<AdminWorkspaceMemberOutRolesItem>,
    /// Account status of the member.
    pub status: MemberStatus,
    /// User ID of the Workspace member.
    #[serde(default)]
    pub user_id: String,
}

impl AdminWorkspaceMemberOut {
    pub fn builder() -> AdminWorkspaceMemberOutBuilder {
        <AdminWorkspaceMemberOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminWorkspaceMemberOutBuilder {
    direct_member: Option<bool>,
    email: Option<String>,
    externally_managed: Option<bool>,
    group_grants: Option<Vec<AdminWorkspaceGroupGrantOut>>,
    name: Option<String>,
    roles: Option<Vec<AdminWorkspaceMemberOutRolesItem>>,
    status: Option<MemberStatus>,
    user_id: Option<String>,
}

impl AdminWorkspaceMemberOutBuilder {
    pub fn direct_member(mut self, value: bool) -> Self {
        self.direct_member = Some(value);
        self
    }

    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn externally_managed(mut self, value: bool) -> Self {
        self.externally_managed = Some(value);
        self
    }

    pub fn group_grants(mut self, value: Vec<AdminWorkspaceGroupGrantOut>) -> Self {
        self.group_grants = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn roles(mut self, value: Vec<AdminWorkspaceMemberOutRolesItem>) -> Self {
        self.roles = Some(value);
        self
    }

    pub fn status(mut self, value: MemberStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AdminWorkspaceMemberOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`direct_member`](AdminWorkspaceMemberOutBuilder::direct_member)
    /// - [`externally_managed`](AdminWorkspaceMemberOutBuilder::externally_managed)
    /// - [`group_grants`](AdminWorkspaceMemberOutBuilder::group_grants)
    /// - [`roles`](AdminWorkspaceMemberOutBuilder::roles)
    /// - [`status`](AdminWorkspaceMemberOutBuilder::status)
    /// - [`user_id`](AdminWorkspaceMemberOutBuilder::user_id)
    pub fn build(self) -> Result<AdminWorkspaceMemberOut, BuildError> {
        Ok(AdminWorkspaceMemberOut {
            direct_member: self
                .direct_member
                .ok_or_else(|| BuildError::missing_field("direct_member"))?,
            email: self.email,
            externally_managed: self
                .externally_managed
                .ok_or_else(|| BuildError::missing_field("externally_managed"))?,
            group_grants: self
                .group_grants
                .ok_or_else(|| BuildError::missing_field("group_grants"))?,
            name: self.name,
            roles: self
                .roles
                .ok_or_else(|| BuildError::missing_field("roles"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            user_id: self
                .user_id
                .ok_or_else(|| BuildError::missing_field("user_id"))?,
        })
    }
}
