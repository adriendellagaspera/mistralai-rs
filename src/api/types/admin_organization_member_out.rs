pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AdminOrganizationMemberOut {
    /// Date the member was added to the Organization.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    /// Email address of the Organization member.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Whether the member is outside the SSO domain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_sso_outsider: Option<bool>,
    /// Last time the member signed in to the Organization, accurate to about 30 minutes. Null if they never signed in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_login_at: Option<DateTime<FixedOffset>>,
    /// Name of the Organization member.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Identity provider ID for the member.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oid_id: Option<String>,
    /// Deprecated first role of 'raw_roles'. Use 'raw_roles' instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw_role: Option<StaticOrganizationRoles>,
    /// Organization roles assigned to the member.
    #[serde(default)]
    pub raw_roles: Vec<StaticOrganizationRoles>,
    /// Deprecated name of the first role of 'raw_roles'. Use 'raw_roles' instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    /// Names of the Organization roles assigned to the member, in the form 'role_names' accepts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role_names: Option<Vec<String>>,
    /// Names of the Organization roles assigned to the member.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roles: Option<Vec<String>>,
    /// Account status of the member. Deactivated and blocked members cannot access the Organization.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<MemberStatus>,
    /// Product seats assigned to the member.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_types: Option<Vec<AdminOrganizationMemberOutSubscriptionTypesItem>>,
    /// Subscriptions assigned to the member.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscriptions: Option<Vec<MemberSubscriptionOut>>,
    /// Organization member ID.
    #[serde(default)]
    pub uuid: String,
    /// Deprecated: limited to the first 100 Workspaces the member belongs to, ordered by name. Use GET /users/{user_id}/workspaces instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workspaces: Option<Vec<AdminMemberWorkspaceInfo>>,
    /// Total number of Workspaces the member belongs to, including those not returned in 'workspaces'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workspaces_total: Option<i64>,
}

impl AdminOrganizationMemberOut {
    pub fn builder() -> AdminOrganizationMemberOutBuilder {
        <AdminOrganizationMemberOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminOrganizationMemberOutBuilder {
    created_at: Option<DateTime<FixedOffset>>,
    email: Option<String>,
    is_sso_outsider: Option<bool>,
    last_login_at: Option<DateTime<FixedOffset>>,
    name: Option<String>,
    oid_id: Option<String>,
    raw_role: Option<StaticOrganizationRoles>,
    raw_roles: Option<Vec<StaticOrganizationRoles>>,
    role: Option<String>,
    role_names: Option<Vec<String>>,
    roles: Option<Vec<String>>,
    status: Option<MemberStatus>,
    subscription_types: Option<Vec<AdminOrganizationMemberOutSubscriptionTypesItem>>,
    subscriptions: Option<Vec<MemberSubscriptionOut>>,
    uuid: Option<String>,
    workspaces: Option<Vec<AdminMemberWorkspaceInfo>>,
    workspaces_total: Option<i64>,
}

impl AdminOrganizationMemberOutBuilder {
    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn is_sso_outsider(mut self, value: bool) -> Self {
        self.is_sso_outsider = Some(value);
        self
    }

    pub fn last_login_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.last_login_at = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn oid_id(mut self, value: impl Into<String>) -> Self {
        self.oid_id = Some(value.into());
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

    pub fn role_names(mut self, value: Vec<String>) -> Self {
        self.role_names = Some(value);
        self
    }

    pub fn roles(mut self, value: Vec<String>) -> Self {
        self.roles = Some(value);
        self
    }

    pub fn status(mut self, value: MemberStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn subscription_types(
        mut self,
        value: Vec<AdminOrganizationMemberOutSubscriptionTypesItem>,
    ) -> Self {
        self.subscription_types = Some(value);
        self
    }

    pub fn subscriptions(mut self, value: Vec<MemberSubscriptionOut>) -> Self {
        self.subscriptions = Some(value);
        self
    }

    pub fn uuid(mut self, value: impl Into<String>) -> Self {
        self.uuid = Some(value.into());
        self
    }

    pub fn workspaces(mut self, value: Vec<AdminMemberWorkspaceInfo>) -> Self {
        self.workspaces = Some(value);
        self
    }

    pub fn workspaces_total(mut self, value: i64) -> Self {
        self.workspaces_total = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AdminOrganizationMemberOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`created_at`](AdminOrganizationMemberOutBuilder::created_at)
    /// - [`raw_roles`](AdminOrganizationMemberOutBuilder::raw_roles)
    /// - [`uuid`](AdminOrganizationMemberOutBuilder::uuid)
    pub fn build(self) -> Result<AdminOrganizationMemberOut, BuildError> {
        Ok(AdminOrganizationMemberOut {
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            email: self.email,
            is_sso_outsider: self.is_sso_outsider,
            last_login_at: self.last_login_at,
            name: self.name,
            oid_id: self.oid_id,
            raw_role: self.raw_role,
            raw_roles: self
                .raw_roles
                .ok_or_else(|| BuildError::missing_field("raw_roles"))?,
            role: self.role,
            role_names: self.role_names,
            roles: self.roles,
            status: self.status,
            subscription_types: self.subscription_types,
            subscriptions: self.subscriptions,
            uuid: self.uuid.ok_or_else(|| BuildError::missing_field("uuid"))?,
            workspaces: self.workspaces,
            workspaces_total: self.workspaces_total,
        })
    }
}
