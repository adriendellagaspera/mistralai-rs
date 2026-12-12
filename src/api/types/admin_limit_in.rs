pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AdminLimitIn {
    /// The limit, a whole amount in the organization's currency. `null` exempts a user from the default and their groups' allowances, an API key from the default, or a group's members (`per_member`) from the default; an exemption is on `all` usage with period `none`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<i64>,
    /// Where windows start: `calendar` (on the minute, on the hour, at midnight, on Monday, on the 1st, on January 1, in UTC), `start` (from `anchor_at`), or `first_use` (each subject's first spend after its last window ended). Left out: `calendar`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor: Option<LimitAnchor>,
    /// With anchor `start` only: when the first window starts. Left out: when the limit is saved.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor_at: Option<DateTime<FixedOffset>>,
    /// Whether the organization's admins (a workspace's admins, for a workspace limit) get an email at 90% and 100% of the limit. Left out: false for a user's limit and a group's allowance for each member, true for the others.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_admins: Option<bool>,
    /// Whether the user gets an email at 90% and 100% of the limit. A user's limit and a group's allowance for each member only. Left out: true for those.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_user: Option<bool>,
    /// User group limits only: `pool` when the members share the limit, `per_member` when each member gets it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_kind: Option<GroupLimitKind>,
    /// The unit of the limit's window. `none` is a fixed amount, counted from when it's saved and never reset.
    pub period: LimitPeriod,
    /// How many periods a window lasts, for example 6 with `hour` for six hours. Left out: 1. A fixed amount takes none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_count: Option<i64>,
    /// The usage the limit counts: `api`, `vibe_code`, or `all` of it. The default every API key gets is on `api` only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<LimitProduct>,
    /// What the limit applies to: the organization, a workspace, a user group, a user or an API key.
    pub scope: LimitScope,
    /// The workspace, user group, user or API key the limit applies to. Left out for the organization, and for the default every user (scope `user`), or every API key (scope `api_key`), without a limit of their own gets.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject_id: Option<String>,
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
    group_kind: Option<GroupLimitKind>,
    period: Option<LimitPeriod>,
    period_count: Option<i64>,
    product: Option<LimitProduct>,
    scope: Option<LimitScope>,
    subject_id: Option<String>,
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

    pub fn group_kind(mut self, value: GroupLimitKind) -> Self {
        self.group_kind = Some(value);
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

    pub fn scope(mut self, value: LimitScope) -> Self {
        self.scope = Some(value);
        self
    }

    pub fn subject_id(mut self, value: impl Into<String>) -> Self {
        self.subject_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AdminLimitIn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`period`](AdminLimitInBuilder::period)
    /// - [`scope`](AdminLimitInBuilder::scope)
    pub fn build(self) -> Result<AdminLimitIn, BuildError> {
        Ok(AdminLimitIn {
            amount: self.amount,
            anchor: self.anchor,
            anchor_at: self.anchor_at,
            email_admins: self.email_admins,
            email_user: self.email_user,
            group_kind: self.group_kind,
            period: self
                .period
                .ok_or_else(|| BuildError::missing_field("period"))?,
            period_count: self.period_count,
            product: self.product,
            scope: self
                .scope
                .ok_or_else(|| BuildError::missing_field("scope"))?,
            subject_id: self.subject_id,
        })
    }
}
