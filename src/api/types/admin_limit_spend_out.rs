pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AdminLimitSpendOut {
    /// The limit's currency.
    pub currency: Currency,
    /// The limit.
    #[serde(default)]
    pub limit_id: String,
    /// When the current window ends. `null` for a fixed amount, which never resets, and for windows from first use that aren't one subject's.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub resets_at: Option<DateTime<FixedOffset>>,
    /// Spent in the current window, in `currency`. `null` when each user or key is counted on their own (the defaults, a group's allowance for each member) and for an exemption.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub used: Option<f64>,
}

impl AdminLimitSpendOut {
    pub fn builder() -> AdminLimitSpendOutBuilder {
        <AdminLimitSpendOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminLimitSpendOutBuilder {
    currency: Option<Currency>,
    limit_id: Option<String>,
    resets_at: Option<DateTime<FixedOffset>>,
    used: Option<f64>,
}

impl AdminLimitSpendOutBuilder {
    pub fn currency(mut self, value: Currency) -> Self {
        self.currency = Some(value);
        self
    }

    pub fn limit_id(mut self, value: impl Into<String>) -> Self {
        self.limit_id = Some(value.into());
        self
    }

    pub fn resets_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.resets_at = Some(value);
        self
    }

    pub fn used(mut self, value: f64) -> Self {
        self.used = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AdminLimitSpendOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`currency`](AdminLimitSpendOutBuilder::currency)
    /// - [`limit_id`](AdminLimitSpendOutBuilder::limit_id)
    pub fn build(self) -> Result<AdminLimitSpendOut, BuildError> {
        Ok(AdminLimitSpendOut {
            currency: self
                .currency
                .ok_or_else(|| BuildError::missing_field("currency"))?,
            limit_id: self
                .limit_id
                .ok_or_else(|| BuildError::missing_field("limit_id"))?,
            resets_at: self.resets_at,
            used: self.used,
        })
    }
}
