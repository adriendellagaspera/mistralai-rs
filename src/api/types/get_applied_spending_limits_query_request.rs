pub use crate::prelude::*;

/// Query parameters for get_applied_spending_limits
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetAppliedSpendingLimitsQueryRequest {
    /// The user.
    #[serde(default)]
    pub user_id: String,
}

impl GetAppliedSpendingLimitsQueryRequest {
    pub fn builder() -> GetAppliedSpendingLimitsQueryRequestBuilder {
        <GetAppliedSpendingLimitsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetAppliedSpendingLimitsQueryRequestBuilder {
    user_id: Option<String>,
}

impl GetAppliedSpendingLimitsQueryRequestBuilder {
    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetAppliedSpendingLimitsQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`user_id`](GetAppliedSpendingLimitsQueryRequestBuilder::user_id)
    pub fn build(self) -> Result<GetAppliedSpendingLimitsQueryRequest, BuildError> {
        Ok(GetAppliedSpendingLimitsQueryRequest {
            user_id: self
                .user_id
                .ok_or_else(|| BuildError::missing_field("user_id"))?,
        })
    }
}
