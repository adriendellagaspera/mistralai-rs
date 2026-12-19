pub use crate::prelude::*;

/// Query parameters for list_spending_limit_exemptions
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListSpendingLimitExemptionsQueryRequest {
    /// The page to return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// The most results on a page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

impl ListSpendingLimitExemptionsQueryRequest {
    pub fn builder() -> ListSpendingLimitExemptionsQueryRequestBuilder {
        <ListSpendingLimitExemptionsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListSpendingLimitExemptionsQueryRequestBuilder {
    page: Option<i64>,
    page_size: Option<i64>,
}

impl ListSpendingLimitExemptionsQueryRequestBuilder {
    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListSpendingLimitExemptionsQueryRequest`].
    pub fn build(self) -> Result<ListSpendingLimitExemptionsQueryRequest, BuildError> {
        Ok(ListSpendingLimitExemptionsQueryRequest {
            page: self.page,
            page_size: self.page_size,
        })
    }
}
