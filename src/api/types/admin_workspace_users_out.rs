pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AdminWorkspaceUsersOut {
    /// Members of the Workspace on this page, direct or through a group.
    #[serde(default)]
    pub items: Vec<AdminWorkspaceMemberOut>,
    /// Page number returned.
    #[serde(default)]
    pub page: i64,
    /// Maximum number of results per page.
    #[serde(default)]
    pub page_size: i64,
    /// Total number of members of the Workspace.
    #[serde(default)]
    pub total: i64,
}

impl AdminWorkspaceUsersOut {
    pub fn builder() -> AdminWorkspaceUsersOutBuilder {
        <AdminWorkspaceUsersOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminWorkspaceUsersOutBuilder {
    items: Option<Vec<AdminWorkspaceMemberOut>>,
    page: Option<i64>,
    page_size: Option<i64>,
    total: Option<i64>,
}

impl AdminWorkspaceUsersOutBuilder {
    pub fn items(mut self, value: Vec<AdminWorkspaceMemberOut>) -> Self {
        self.items = Some(value);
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

    /// Consumes the builder and constructs a [`AdminWorkspaceUsersOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`items`](AdminWorkspaceUsersOutBuilder::items)
    /// - [`page`](AdminWorkspaceUsersOutBuilder::page)
    /// - [`page_size`](AdminWorkspaceUsersOutBuilder::page_size)
    /// - [`total`](AdminWorkspaceUsersOutBuilder::total)
    pub fn build(self) -> Result<AdminWorkspaceUsersOut, BuildError> {
        Ok(AdminWorkspaceUsersOut {
            items: self
                .items
                .ok_or_else(|| BuildError::missing_field("items"))?,
            page: self.page.ok_or_else(|| BuildError::missing_field("page"))?,
            page_size: self
                .page_size
                .ok_or_else(|| BuildError::missing_field("page_size"))?,
            total: self
                .total
                .ok_or_else(|| BuildError::missing_field("total"))?,
        })
    }
}
