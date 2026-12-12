pub use crate::prelude::*;

/// Query parameters for get_spending_limit_users
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetSpendingLimitUsersQueryRequest {
    /// Only these users.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<Vec<String>>,
    /// The page to return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// The most results on a page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

impl GetSpendingLimitUsersQueryRequest {
    pub fn builder() -> GetSpendingLimitUsersQueryRequestBuilder {
        <GetSpendingLimitUsersQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetSpendingLimitUsersQueryRequestBuilder {
    user_id: Option<Vec<String>>,
    page: Option<i64>,
    page_size: Option<i64>,
}

impl GetSpendingLimitUsersQueryRequestBuilder {
    pub fn user_id(mut self, value: Vec<String>) -> Self {
        self.user_id = Some(value);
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

    /// Consumes the builder and constructs a [`GetSpendingLimitUsersQueryRequest`].
    pub fn build(self) -> Result<GetSpendingLimitUsersQueryRequest, BuildError> {
        Ok(GetSpendingLimitUsersQueryRequest {
            user_id: self.user_id,
            page: self.page,
            page_size: self.page_size,
        })
    }
}
