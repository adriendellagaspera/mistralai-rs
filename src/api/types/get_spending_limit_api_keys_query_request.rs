pub use crate::prelude::*;

/// Query parameters for get_spending_limit_api_keys
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetSpendingLimitApiKeysQueryRequest {
    /// Only these API keys.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key_id: Option<Vec<String>>,
    /// The page to return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// The most results on a page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

impl GetSpendingLimitApiKeysQueryRequest {
    pub fn builder() -> GetSpendingLimitApiKeysQueryRequestBuilder {
        <GetSpendingLimitApiKeysQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetSpendingLimitApiKeysQueryRequestBuilder {
    api_key_id: Option<Vec<String>>,
    page: Option<i64>,
    page_size: Option<i64>,
}

impl GetSpendingLimitApiKeysQueryRequestBuilder {
    pub fn api_key_id(mut self, value: Vec<String>) -> Self {
        self.api_key_id = Some(value);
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

    /// Consumes the builder and constructs a [`GetSpendingLimitApiKeysQueryRequest`].
    pub fn build(self) -> Result<GetSpendingLimitApiKeysQueryRequest, BuildError> {
        Ok(GetSpendingLimitApiKeysQueryRequest {
            api_key_id: self.api_key_id,
            page: self.page,
            page_size: self.page_size,
        })
    }
}
