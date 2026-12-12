pub use crate::prelude::*;

/// Query parameters for list_spending_limits
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListSpendingLimitsQueryRequest {
    /// What the limit applies to: the organization, a workspace, a user group, a user or an API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<LimitScope>,
    /// Needs a scope.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject_id: Option<String>,
    /// The page to return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// The most results on a page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

impl ListSpendingLimitsQueryRequest {
    pub fn builder() -> ListSpendingLimitsQueryRequestBuilder {
        <ListSpendingLimitsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListSpendingLimitsQueryRequestBuilder {
    scope: Option<LimitScope>,
    subject_id: Option<String>,
    page: Option<i64>,
    page_size: Option<i64>,
}

impl ListSpendingLimitsQueryRequestBuilder {
    pub fn scope(mut self, value: LimitScope) -> Self {
        self.scope = Some(value);
        self
    }

    pub fn subject_id(mut self, value: impl Into<String>) -> Self {
        self.subject_id = Some(value.into());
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

    /// Consumes the builder and constructs a [`ListSpendingLimitsQueryRequest`].
    pub fn build(self) -> Result<ListSpendingLimitsQueryRequest, BuildError> {
        Ok(ListSpendingLimitsQueryRequest {
            scope: self.scope,
            subject_id: self.subject_id,
            page: self.page,
            page_size: self.page_size,
        })
    }
}
