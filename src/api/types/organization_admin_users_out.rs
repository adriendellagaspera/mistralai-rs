pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct OrganizationAdminUsersOut {
    /// Pending Organization invitations on this page.
    #[serde(default)]
    pub invites: Vec<AdminOrganizationInviteOut>,
    /// Organization members on this page.
    #[serde(default)]
    pub members: Vec<AdminOrganizationMemberOut>,
    /// Opaque token to pass as `cursor` to get the next page. `null` when there are no more members and invitations. Members and invitations are each ordered by a stable, unique key, so following the cursor returns each membership and each invitation at most once even if the organization changes between requests. Rows removed before the walk reaches them are not returned, and a member removed and added back during the walk can appear again under the same `uuid`: key on `uuid` and ignore repeats.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    /// Page number returned. `null` when paginating with a cursor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// Maximum number of results per page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    /// Total number of Organization members that match the request. Pending invitations are not counted. `null` when paginating with a cursor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<i64>,
}

impl OrganizationAdminUsersOut {
    pub fn builder() -> OrganizationAdminUsersOutBuilder {
        <OrganizationAdminUsersOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OrganizationAdminUsersOutBuilder {
    invites: Option<Vec<AdminOrganizationInviteOut>>,
    members: Option<Vec<AdminOrganizationMemberOut>>,
    next_cursor: Option<String>,
    page: Option<i64>,
    page_size: Option<i64>,
    total: Option<i64>,
}

impl OrganizationAdminUsersOutBuilder {
    pub fn invites(mut self, value: Vec<AdminOrganizationInviteOut>) -> Self {
        self.invites = Some(value);
        self
    }

    pub fn members(mut self, value: Vec<AdminOrganizationMemberOut>) -> Self {
        self.members = Some(value);
        self
    }

    pub fn next_cursor(mut self, value: impl Into<String>) -> Self {
        self.next_cursor = Some(value.into());
        self
    }

    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }

    pub fn total(mut self, value: i64) -> Self {
        self.total = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`OrganizationAdminUsersOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`invites`](OrganizationAdminUsersOutBuilder::invites)
    /// - [`members`](OrganizationAdminUsersOutBuilder::members)
    pub fn build(self) -> Result<OrganizationAdminUsersOut, BuildError> {
        Ok(OrganizationAdminUsersOut {
            invites: self
                .invites
                .ok_or_else(|| BuildError::missing_field("invites"))?,
            members: self
                .members
                .ok_or_else(|| BuildError::missing_field("members"))?,
            next_cursor: self.next_cursor,
            page: self.page,
            page_size: self.page_size,
            total: self.total,
        })
    }
}
