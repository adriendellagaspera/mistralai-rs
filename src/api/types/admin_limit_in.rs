pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AdminLimitIn {
    /// The limit, a whole amount in the organization's currency. To exempt a user, an API key or a group's members from the defaults, use `/v1/admin/spending-limits/exemptions`.
    #[serde(default)]
    pub amount: i64,
    /// Where windows start: `calendar` (on the minute, on the hour, at midnight, on Monday, on the 1st, on January 1, in UTC), `start` (from `anchor_at`), or `first_use` (each subject's first spend after its last window ended). Left out: `calendar`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor: Option<LimitAnchor>,
    /// With anchor `start` only, and required with it: when the first window starts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor_at: Option<DateTime<FixedOffset>>,
    /// Whether the organization's admins (a workspace's admins, for a workspace limit) get an email at 90% and 100% of the limit. Left out: false for a user's limit and a group's allowance for each member, true for the others.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_admins: Option<bool>,
    /// Whether the user gets an email at 90% and 100% of the limit. A user's limit and a group's allowance for each member only. Left out: true for those.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_user: Option<bool>,
    /// The unit of the limit's window. `none` is a fixed amount, counted from when it's saved and never reset.
    pub period: LimitPeriod,
    /// How many periods a window lasts, for example 6 with `hour` for six hours. Left out: 1. A fixed amount takes none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_count: Option<i64>,
    /// The usage the limit counts: `api`, `vibe_and_studio`, one of its parts (`vibe_code`, `vibe_work`, `ai_studio`, `agents`, `workflows`, `document_library`), or `all` of it. A limit on `vibe_and_studio` counts its parts. The default every API key gets is on `api` only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<LimitProduct>,
    /// What the limit applies to.
    pub target: LimitTarget,
}

impl AdminLimitIn {
    pub fn builder() -> AdminLimitInBuilder {
        <AdminLimitInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminLimitInBuilder {
    amount: Option<i64>,
    anchor: Option<LimitAnchor>,
    anchor_at: Option<DateTime<FixedOffset>>,
    email_admins: Option<bool>,
    email_user: Option<bool>,
    period: Option<LimitPeriod>,
    period_count: Option<i64>,
    product: Option<LimitProduct>,
    target: Option<LimitTarget>,
}

impl AdminLimitInBuilder {
    pub fn amount(mut self, value: i64) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn anchor(mut self, value: LimitAnchor) -> Self {
        self.anchor = Some(value);
        self
    }

    pub fn anchor_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.anchor_at = Some(value);
        self
    }

    pub fn email_admins(mut self, value: bool) -> Self {
        self.email_admins = Some(value);
        self
    }

    pub fn email_user(mut self, value: bool) -> Self {
        self.email_user = Some(value);
        self
    }

    pub fn period(mut self, value: LimitPeriod) -> Self {
        self.period = Some(value);
        self
    }

    pub fn period_count(mut self, value: i64) -> Self {
        self.period_count = Some(value);
        self
    }

    pub fn product(mut self, value: LimitProduct) -> Self {
        self.product = Some(value);
        self
    }

    pub fn target(mut self, value: LimitTarget) -> Self {
        self.target = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AdminLimitIn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](AdminLimitInBuilder::amount)
    /// - [`period`](AdminLimitInBuilder::period)
    /// - [`target`](AdminLimitInBuilder::target)
    pub fn build(self) -> Result<AdminLimitIn, BuildError> {
        Ok(AdminLimitIn {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            anchor: self.anchor,
            anchor_at: self.anchor_at,
            email_admins: self.email_admins,
            email_user: self.email_user,
            period: self
                .period
                .ok_or_else(|| BuildError::missing_field("period"))?,
            period_count: self.period_count,
            product: self.product,
            target: self
                .target
                .ok_or_else(|| BuildError::missing_field("target"))?,
        })
    }
}
