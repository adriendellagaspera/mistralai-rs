pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GetMySpendingLimitsResponse {
    /// The limits of the caller's API keys, or of the key the request is made with: only the keys that have one.
    #[serde(default)]
    pub api_keys: Vec<MyApiKeySpendingLimits>,
    /// Whether requests made now would be refused on each product, and why: by any spending limit, the organization's and workspaces' included, or by any other rule, such as a used-up budget.
    #[serde(default)]
    pub blocked: SpendingBlocksByProduct,
    /// The user's limits: the caller's, or the API key's owner's. `null` for a service account's key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<MyUserSpendingLimits>,
}

impl GetMySpendingLimitsResponse {
    pub fn builder() -> GetMySpendingLimitsResponseBuilder {
        <GetMySpendingLimitsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetMySpendingLimitsResponseBuilder {
    api_keys: Option<Vec<MyApiKeySpendingLimits>>,
    blocked: Option<SpendingBlocksByProduct>,
    user: Option<MyUserSpendingLimits>,
}

impl GetMySpendingLimitsResponseBuilder {
    pub fn api_keys(mut self, value: Vec<MyApiKeySpendingLimits>) -> Self {
        self.api_keys = Some(value);
        self
    }

    pub fn blocked(mut self, value: SpendingBlocksByProduct) -> Self {
        self.blocked = Some(value);
        self
    }

    pub fn user(mut self, value: MyUserSpendingLimits) -> Self {
        self.user = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetMySpendingLimitsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`api_keys`](GetMySpendingLimitsResponseBuilder::api_keys)
    /// - [`blocked`](GetMySpendingLimitsResponseBuilder::blocked)
    pub fn build(self) -> Result<GetMySpendingLimitsResponse, BuildError> {
        Ok(GetMySpendingLimitsResponse {
            api_keys: self
                .api_keys
                .ok_or_else(|| BuildError::missing_field("api_keys"))?,
            blocked: self
                .blocked
                .ok_or_else(|| BuildError::missing_field("blocked"))?,
            user: self.user,
        })
    }
}
