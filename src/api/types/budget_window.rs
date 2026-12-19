pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BudgetWindow {
    /// What the budget pays at most in the window, in the budget currency.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub amount: Option<f64>,
    /// Whose usage the window counts: `customer` (the organization), `seat` (one seat, on a plan with seats: the seat the user asking holds, or the seat listed) or `user` (the user asking, alone).
    #[serde(default)]
    pub counts_for: String,
    /// The window: `month` for the budget's billing period (a member's seat month included, there), `seat_month` for a seat's own month in the list of the organization's seats, or a window inside the month, such as `week` or `5h`. A name this list doesn't show today may come later.
    #[serde(default)]
    pub name: String,
    /// When the window resets. Null for a user's window that starts with their next request.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub resets_at: Option<DateTime<FixedOffset>>,
    /// Percentage of the window's amount used (0-100).
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub usage_percentage: f64,
    /// What the budget has paid in the window, in the budget currency.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub used: Option<f64>,
}

impl BudgetWindow {
    pub fn builder() -> BudgetWindowBuilder {
        <BudgetWindowBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BudgetWindowBuilder {
    amount: Option<f64>,
    counts_for: Option<String>,
    name: Option<String>,
    resets_at: Option<DateTime<FixedOffset>>,
    usage_percentage: Option<f64>,
    used: Option<f64>,
}

impl BudgetWindowBuilder {
    pub fn amount(mut self, value: f64) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn counts_for(mut self, value: impl Into<String>) -> Self {
        self.counts_for = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn resets_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.resets_at = Some(value);
        self
    }

    pub fn usage_percentage(mut self, value: f64) -> Self {
        self.usage_percentage = Some(value);
        self
    }

    pub fn used(mut self, value: f64) -> Self {
        self.used = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BudgetWindow`].
    /// This method will fail if any of the following fields are not set:
    /// - [`counts_for`](BudgetWindowBuilder::counts_for)
    /// - [`name`](BudgetWindowBuilder::name)
    /// - [`usage_percentage`](BudgetWindowBuilder::usage_percentage)
    pub fn build(self) -> Result<BudgetWindow, BuildError> {
        Ok(BudgetWindow {
            amount: self.amount,
            counts_for: self
                .counts_for
                .ok_or_else(|| BuildError::missing_field("counts_for"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            resets_at: self.resets_at,
            usage_percentage: self
                .usage_percentage
                .ok_or_else(|| BuildError::missing_field("usage_percentage"))?,
            used: self.used,
        })
    }
}
