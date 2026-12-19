pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SpendingCapUsage {
    /// Whether this month's billed usage has reached the cap.
    #[serde(default)]
    pub monthly_limit_reached: bool,
    /// Whether no spending cap is set.
    #[serde(default)]
    pub no_monthly_limit: bool,
    /// Usage billed this month beyond the included usage.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub total_usage: f64,
    /// Usage billed this month beyond the included usage.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub usage: f64,
    /// The spending cap, or null when none is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub usage_limit: Option<f64>,
    /// Always 0: Vibe usage is included in `usage`.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub vibe_usage: f64,
}

impl SpendingCapUsage {
    pub fn builder() -> SpendingCapUsageBuilder {
        <SpendingCapUsageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SpendingCapUsageBuilder {
    monthly_limit_reached: Option<bool>,
    no_monthly_limit: Option<bool>,
    total_usage: Option<f64>,
    usage: Option<f64>,
    usage_limit: Option<f64>,
    vibe_usage: Option<f64>,
}

impl SpendingCapUsageBuilder {
    pub fn monthly_limit_reached(mut self, value: bool) -> Self {
        self.monthly_limit_reached = Some(value);
        self
    }

    pub fn no_monthly_limit(mut self, value: bool) -> Self {
        self.no_monthly_limit = Some(value);
        self
    }

    pub fn total_usage(mut self, value: f64) -> Self {
        self.total_usage = Some(value);
        self
    }

    pub fn usage(mut self, value: f64) -> Self {
        self.usage = Some(value);
        self
    }

    pub fn usage_limit(mut self, value: f64) -> Self {
        self.usage_limit = Some(value);
        self
    }

    pub fn vibe_usage(mut self, value: f64) -> Self {
        self.vibe_usage = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SpendingCapUsage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`monthly_limit_reached`](SpendingCapUsageBuilder::monthly_limit_reached)
    /// - [`no_monthly_limit`](SpendingCapUsageBuilder::no_monthly_limit)
    /// - [`total_usage`](SpendingCapUsageBuilder::total_usage)
    /// - [`usage`](SpendingCapUsageBuilder::usage)
    /// - [`vibe_usage`](SpendingCapUsageBuilder::vibe_usage)
    pub fn build(self) -> Result<SpendingCapUsage, BuildError> {
        Ok(SpendingCapUsage {
            monthly_limit_reached: self
                .monthly_limit_reached
                .ok_or_else(|| BuildError::missing_field("monthly_limit_reached"))?,
            no_monthly_limit: self
                .no_monthly_limit
                .ok_or_else(|| BuildError::missing_field("no_monthly_limit"))?,
            total_usage: self
                .total_usage
                .ok_or_else(|| BuildError::missing_field("total_usage"))?,
            usage: self
                .usage
                .ok_or_else(|| BuildError::missing_field("usage"))?,
            usage_limit: self.usage_limit,
            vibe_usage: self
                .vibe_usage
                .ok_or_else(|| BuildError::missing_field("vibe_usage"))?,
        })
    }
}
