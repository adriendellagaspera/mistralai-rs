pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AdminHeldByOut {
    /// `null` for an exemption.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<i64>,
    /// The limit that holds the user or key instead.
    #[serde(default)]
    pub limit_id: String,
    /// Whether Mistral set the limit: it can't be changed or deleted through this API.
    #[serde(default)]
    pub locked: bool,
    /// `user`, `api_key` or `user_group`.
    pub scope: LimitScope,
    /// What it counts for the user or key in its window, in its currency.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub used: Option<f64>,
}

impl AdminHeldByOut {
    pub fn builder() -> AdminHeldByOutBuilder {
        <AdminHeldByOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminHeldByOutBuilder {
    amount: Option<i64>,
    limit_id: Option<String>,
    locked: Option<bool>,
    scope: Option<LimitScope>,
    used: Option<f64>,
}

impl AdminHeldByOutBuilder {
    pub fn amount(mut self, value: i64) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn limit_id(mut self, value: impl Into<String>) -> Self {
        self.limit_id = Some(value.into());
        self
    }

    pub fn locked(mut self, value: bool) -> Self {
        self.locked = Some(value);
        self
    }

    pub fn scope(mut self, value: LimitScope) -> Self {
        self.scope = Some(value);
        self
    }

    pub fn used(mut self, value: f64) -> Self {
        self.used = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AdminHeldByOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`limit_id`](AdminHeldByOutBuilder::limit_id)
    /// - [`locked`](AdminHeldByOutBuilder::locked)
    /// - [`scope`](AdminHeldByOutBuilder::scope)
    pub fn build(self) -> Result<AdminHeldByOut, BuildError> {
        Ok(AdminHeldByOut {
            amount: self.amount,
            limit_id: self
                .limit_id
                .ok_or_else(|| BuildError::missing_field("limit_id"))?,
            locked: self
                .locked
                .ok_or_else(|| BuildError::missing_field("locked"))?,
            scope: self
                .scope
                .ok_or_else(|| BuildError::missing_field("scope"))?,
            used: self.used,
        })
    }
}
