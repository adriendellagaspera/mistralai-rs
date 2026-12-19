pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SeatBudgetJson {
    /// The seat's month on the budget, the organization's billing period: `name` is `seat_month`, `counts_for` is `seat`. It counts the usage of whoever holds the seat. Null when the plan gives no month per seat on this budget.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api: Option<BudgetWindow>,
    /// The seat.
    #[serde(default)]
    pub seat_uuid: String,
    /// The user who holds the seat now. Null for an empty seat.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    /// The seat's month on the budget, the organization's billing period: `name` is `seat_month`, `counts_for` is `seat`. It counts the usage of whoever holds the seat. Null when the plan gives no month per seat on this budget.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vibe: Option<BudgetWindow>,
}

impl SeatBudgetJson {
    pub fn builder() -> SeatBudgetJsonBuilder {
        <SeatBudgetJsonBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SeatBudgetJsonBuilder {
    api: Option<BudgetWindow>,
    seat_uuid: Option<String>,
    user_id: Option<String>,
    vibe: Option<BudgetWindow>,
}

impl SeatBudgetJsonBuilder {
    pub fn api(mut self, value: BudgetWindow) -> Self {
        self.api = Some(value);
        self
    }

    pub fn seat_uuid(mut self, value: impl Into<String>) -> Self {
        self.seat_uuid = Some(value.into());
        self
    }

    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    pub fn vibe(mut self, value: BudgetWindow) -> Self {
        self.vibe = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SeatBudgetJson`].
    /// This method will fail if any of the following fields are not set:
    /// - [`seat_uuid`](SeatBudgetJsonBuilder::seat_uuid)
    pub fn build(self) -> Result<SeatBudgetJson, BuildError> {
        Ok(SeatBudgetJson {
            api: self.api,
            seat_uuid: self
                .seat_uuid
                .ok_or_else(|| BuildError::missing_field("seat_uuid"))?,
            user_id: self.user_id,
            vibe: self.vibe,
        })
    }
}
