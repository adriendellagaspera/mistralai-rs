pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AdminSeatBudgetsOut {
    /// What the API budget pays at most for each seat in its month, the same for every seat, in the budget currency. Null when the plan gives no month per seat on the API budget, or doesn't enforce it yet.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub api_amount: Option<f64>,
    /// ISO 4217 currency code of the amounts.
    #[serde(default)]
    pub currency: String,
    /// The page returned.
    #[serde(default)]
    pub page: i64,
    /// The most seats on a page.
    #[serde(default)]
    pub page_size: i64,
    /// What seats removed since used of their months this period, in no row: the rows and this add up to the organization's seat use (a seat two users hold counts in each of their rows). Before Dashboard sends the organization's seats, also what seats no one holds used, as those aren't rows then. Null when no month per seat applies.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub removed_seats_used: Option<SeatsUseJson>,
    /// When every seat's month resets: the end of the organization's billing period.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub resets_at: DateTime<FixedOffset>,
    /// This page of the organization's seats, $0 used included: held ones with their holder (a seat two users hold has a row for each), empty ones with a null `user_id` and what they used before their holder left; largest use first, in the budget currency on both budgets.
    #[serde(default)]
    pub seats: Vec<SeatBudgetJson>,
    /// How many seats there are to list, the `user_id` filter applied.
    #[serde(default)]
    pub total: i64,
    /// How many of the organization's seats are empty: the rows with a null `user_id`, all pages and no filter. Before Dashboard sends the organization's seats, the seats less the held ones, with no row of their own. Null when no month per seat applies.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unassigned_seats: Option<i64>,
    /// What the Vibe budget pays at most for each seat in its month, as `api_amount` for the API budget.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub vibe_amount: Option<f64>,
}

impl AdminSeatBudgetsOut {
    pub fn builder() -> AdminSeatBudgetsOutBuilder {
        <AdminSeatBudgetsOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminSeatBudgetsOutBuilder {
    api_amount: Option<f64>,
    currency: Option<String>,
    page: Option<i64>,
    page_size: Option<i64>,
    removed_seats_used: Option<SeatsUseJson>,
    resets_at: Option<DateTime<FixedOffset>>,
    seats: Option<Vec<SeatBudgetJson>>,
    total: Option<i64>,
    unassigned_seats: Option<i64>,
    vibe_amount: Option<f64>,
}

impl AdminSeatBudgetsOutBuilder {
    pub fn api_amount(mut self, value: f64) -> Self {
        self.api_amount = Some(value);
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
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

    pub fn removed_seats_used(mut self, value: SeatsUseJson) -> Self {
        self.removed_seats_used = Some(value);
        self
    }

    pub fn resets_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.resets_at = Some(value);
        self
    }

    pub fn seats(mut self, value: Vec<SeatBudgetJson>) -> Self {
        self.seats = Some(value);
        self
    }

    pub fn total(mut self, value: i64) -> Self {
        self.total = Some(value);
        self
    }

    pub fn unassigned_seats(mut self, value: i64) -> Self {
        self.unassigned_seats = Some(value);
        self
    }

    pub fn vibe_amount(mut self, value: f64) -> Self {
        self.vibe_amount = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AdminSeatBudgetsOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`currency`](AdminSeatBudgetsOutBuilder::currency)
    /// - [`page`](AdminSeatBudgetsOutBuilder::page)
    /// - [`page_size`](AdminSeatBudgetsOutBuilder::page_size)
    /// - [`resets_at`](AdminSeatBudgetsOutBuilder::resets_at)
    /// - [`seats`](AdminSeatBudgetsOutBuilder::seats)
    /// - [`total`](AdminSeatBudgetsOutBuilder::total)
    pub fn build(self) -> Result<AdminSeatBudgetsOut, BuildError> {
        Ok(AdminSeatBudgetsOut {
            api_amount: self.api_amount,
            currency: self
                .currency
                .ok_or_else(|| BuildError::missing_field("currency"))?,
            page: self.page.ok_or_else(|| BuildError::missing_field("page"))?,
            page_size: self
                .page_size
                .ok_or_else(|| BuildError::missing_field("page_size"))?,
            removed_seats_used: self.removed_seats_used,
            resets_at: self
                .resets_at
                .ok_or_else(|| BuildError::missing_field("resets_at"))?,
            seats: self
                .seats
                .ok_or_else(|| BuildError::missing_field("seats"))?,
            total: self
                .total
                .ok_or_else(|| BuildError::missing_field("total"))?,
            unassigned_seats: self.unassigned_seats,
            vibe_amount: self.vibe_amount,
        })
    }
}
