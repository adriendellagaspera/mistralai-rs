pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AdminOrganizationInviteOut {
    /// Time when the invitation was created.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    /// Email address invited to the Organization.
    #[serde(default)]
    pub email: String,
    /// Whether the invitation has expired.
    #[serde(default)]
    pub expired: bool,
    /// Deprecated first role of 'raw_roles'. Use 'raw_roles' instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw_role: Option<StaticOrganizationRoles>,
    /// Organization roles assigned by the invite.
    #[serde(default)]
    pub raw_roles: Vec<StaticOrganizationRoles>,
    /// Deprecated name of the first role of 'raw_roles'. Use 'raw_roles' instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    /// Organization invitation ID.
    #[serde(default)]
    pub uuid: String,
    /// Workspace IDs the invited user will join.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workspace_uuids: Option<Vec<String>>,
}

impl AdminOrganizationInviteOut {
    pub fn builder() -> AdminOrganizationInviteOutBuilder {
        <AdminOrganizationInviteOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminOrganizationInviteOutBuilder {
    created_at: Option<DateTime<FixedOffset>>,
    email: Option<String>,
    expired: Option<bool>,
    raw_role: Option<StaticOrganizationRoles>,
    raw_roles: Option<Vec<StaticOrganizationRoles>>,
    role: Option<String>,
    uuid: Option<String>,
    workspace_uuids: Option<Vec<String>>,
}

impl AdminOrganizationInviteOutBuilder {
    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn expired(mut self, value: bool) -> Self {
        self.expired = Some(value);
        self
    }

    pub fn raw_role(mut self, value: StaticOrganizationRoles) -> Self {
        self.raw_role = Some(value);
        self
    }

    pub fn raw_roles(mut self, value: Vec<StaticOrganizationRoles>) -> Self {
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

    pub fn workspace_uuids(mut self, value: Vec<String>) -> Self {
        self.workspace_uuids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AdminOrganizationInviteOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`created_at`](AdminOrganizationInviteOutBuilder::created_at)
    /// - [`email`](AdminOrganizationInviteOutBuilder::email)
    /// - [`expired`](AdminOrganizationInviteOutBuilder::expired)
    /// - [`raw_roles`](AdminOrganizationInviteOutBuilder::raw_roles)
    /// - [`uuid`](AdminOrganizationInviteOutBuilder::uuid)
    pub fn build(self) -> Result<AdminOrganizationInviteOut, BuildError> {
        Ok(AdminOrganizationInviteOut {
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            email: self
                .email
                .ok_or_else(|| BuildError::missing_field("email"))?,
            expired: self
                .expired
                .ok_or_else(|| BuildError::missing_field("expired"))?,
            raw_role: self.raw_role,
            raw_roles: self
                .raw_roles
                .ok_or_else(|| BuildError::missing_field("raw_roles"))?,
            role: self.role,
            uuid: self.uuid.ok_or_else(|| BuildError::missing_field("uuid"))?,
            workspace_uuids: self.workspace_uuids,
        })
    }
}
