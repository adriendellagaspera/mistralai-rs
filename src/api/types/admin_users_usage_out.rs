pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AdminUsersUsageOut {
    /// The page returned.
    #[serde(default)]
    pub page: i64,
    /// The most users on a page.
    #[serde(default)]
    pub page_size: i64,
    /// How many users spent in the window.
    #[serde(default)]
    pub total: i64,
    /// This page, largest spend first.
    #[serde(default)]
    pub users: Vec<AdminUserUsageOut>,
}

impl AdminUsersUsageOut {
    pub fn builder() -> AdminUsersUsageOutBuilder {
        <AdminUsersUsageOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminUsersUsageOutBuilder {
    page: Option<i64>,
    page_size: Option<i64>,
    total: Option<i64>,
    users: Option<Vec<AdminUserUsageOut>>,
}

impl AdminUsersUsageOutBuilder {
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

    pub fn users(mut self, value: Vec<AdminUserUsageOut>) -> Self {
        self.users = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AdminUsersUsageOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`page`](AdminUsersUsageOutBuilder::page)
    /// - [`page_size`](AdminUsersUsageOutBuilder::page_size)
    /// - [`total`](AdminUsersUsageOutBuilder::total)
    /// - [`users`](AdminUsersUsageOutBuilder::users)
    pub fn build(self) -> Result<AdminUsersUsageOut, BuildError> {
        Ok(AdminUsersUsageOut {
            page: self.page.ok_or_else(|| BuildError::missing_field("page"))?,
            page_size: self
                .page_size
                .ok_or_else(|| BuildError::missing_field("page_size"))?,
            total: self
                .total
                .ok_or_else(|| BuildError::missing_field("total"))?,
            users: self
                .users
                .ok_or_else(|| BuildError::missing_field("users"))?,
        })
    }
}
