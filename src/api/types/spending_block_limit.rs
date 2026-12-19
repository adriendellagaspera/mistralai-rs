pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SpendingBlockLimit {
    /// The limit, in `currency`.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub amount: f64,
    /// The limit's currency.
    #[serde(default)]
    pub currency: String,
    /// Whether Mistral set the limit: the organization's admins can't raise it.
    #[serde(default)]
    pub locked: bool,
    /// The unit of the limit's window.
    #[serde(default)]
    pub period: String,
    /// The usage the limit counts.
    #[serde(default)]
    pub product: String,
    /// When the limit's window ends. `null` for a limit that never resets.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub resets_at: Option<DateTime<FixedOffset>>,
}

impl SpendingBlockLimit {
    pub fn builder() -> SpendingBlockLimitBuilder {
        <SpendingBlockLimitBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SpendingBlockLimitBuilder {
    amount: Option<f64>,
    currency: Option<String>,
    locked: Option<bool>,
    period: Option<String>,
    product: Option<String>,
    resets_at: Option<DateTime<FixedOffset>>,
}

impl SpendingBlockLimitBuilder {
    pub fn amount(mut self, value: f64) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn locked(mut self, value: bool) -> Self {
        self.locked = Some(value);
        self
    }

    pub fn period(mut self, value: impl Into<String>) -> Self {
        self.period = Some(value.into());
        self
    }

    pub fn product(mut self, value: impl Into<String>) -> Self {
        self.product = Some(value.into());
        self
    }

    pub fn resets_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.resets_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SpendingBlockLimit`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](SpendingBlockLimitBuilder::amount)
    /// - [`currency`](SpendingBlockLimitBuilder::currency)
    /// - [`locked`](SpendingBlockLimitBuilder::locked)
    /// - [`period`](SpendingBlockLimitBuilder::period)
    /// - [`product`](SpendingBlockLimitBuilder::product)
    pub fn build(self) -> Result<SpendingBlockLimit, BuildError> {
        Ok(SpendingBlockLimit {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            currency: self
                .currency
                .ok_or_else(|| BuildError::missing_field("currency"))?,
            locked: self
                .locked
                .ok_or_else(|| BuildError::missing_field("locked"))?,
            period: self
                .period
                .ok_or_else(|| BuildError::missing_field("period"))?,
            product: self
                .product
                .ok_or_else(|| BuildError::missing_field("product"))?,
            resets_at: self.resets_at,
        })
    }
}
