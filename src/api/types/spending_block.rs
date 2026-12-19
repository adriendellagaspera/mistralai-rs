pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SpendingBlock {
    /// The spending limit behind a `spend_limit_*` reason. `null` for the other reasons.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<SpendingBlockLimit>,
    /// The message a refused request carries.
    #[serde(default)]
    pub message: String,
    /// Why requests are refused, for example `spend_limit_user`, `spend_limit_api_key`, `spend_limit_workspace`, `spend_limit_org` or `api_budget_exhausted`. More reasons may be added.
    #[serde(default)]
    pub reason: String,
}

impl SpendingBlock {
    pub fn builder() -> SpendingBlockBuilder {
        <SpendingBlockBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SpendingBlockBuilder {
    limit: Option<SpendingBlockLimit>,
    message: Option<String>,
    reason: Option<String>,
}

impl SpendingBlockBuilder {
    pub fn limit(mut self, value: SpendingBlockLimit) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn reason(mut self, value: impl Into<String>) -> Self {
        self.reason = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SpendingBlock`].
    /// This method will fail if any of the following fields are not set:
    /// - [`message`](SpendingBlockBuilder::message)
    /// - [`reason`](SpendingBlockBuilder::reason)
    pub fn build(self) -> Result<SpendingBlock, BuildError> {
        Ok(SpendingBlock {
            limit: self.limit,
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
            reason: self
                .reason
                .ok_or_else(|| BuildError::missing_field("reason"))?,
        })
    }
}
