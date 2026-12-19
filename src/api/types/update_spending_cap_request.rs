pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateSpendingCapRequest {
    /// The monthly cap on what the organization is billed beyond its included usage.
    #[serde(default)]
    pub amount: i64,
    /// Whether to remove the cap. `amount` is then ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_monthly_limit: Option<bool>,
}

impl UpdateSpendingCapRequest {
    pub fn builder() -> UpdateSpendingCapRequestBuilder {
        <UpdateSpendingCapRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateSpendingCapRequestBuilder {
    amount: Option<i64>,
    no_monthly_limit: Option<bool>,
}

impl UpdateSpendingCapRequestBuilder {
    pub fn amount(mut self, value: i64) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn no_monthly_limit(mut self, value: bool) -> Self {
        self.no_monthly_limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateSpendingCapRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](UpdateSpendingCapRequestBuilder::amount)
    pub fn build(self) -> Result<UpdateSpendingCapRequest, BuildError> {
        Ok(UpdateSpendingCapRequest {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            no_monthly_limit: self.no_monthly_limit,
        })
    }
}
