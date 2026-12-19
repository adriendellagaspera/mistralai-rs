pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AdminLimitOut {
    /// The limit, in `currency`. `null` for an exemption.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<i64>,
    /// Where windows start.
    pub anchor: LimitAnchor,
    /// With anchor `start`: when windows start.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub anchor_at: Option<DateTime<FixedOffset>>,
    /// The limit's currency.
    pub currency: Currency,
    /// Whether the admins get the limit's emails.
    #[serde(default)]
    pub email_admins: bool,
    /// Whether the user gets the limit's emails.
    #[serde(default)]
    pub email_user: bool,
    /// Deprecated: read `target`. User group limits only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_kind: Option<GroupLimitKind>,
    /// The limit's ID.
    #[serde(default)]
    pub id: String,
    /// Whether Mistral set the limit: it can't be changed or deleted through this API.
    #[serde(default)]
    pub locked: bool,
    /// The unit of the limit's window.
    pub period: LimitPeriod,
    /// How many periods a window lasts.
    #[serde(default)]
    pub period_count: i64,
    /// The usage the limit counts.
    pub product: LimitProduct,
    /// When the current window ends. `null` for a fixed amount, which never resets, and for windows from first use that aren't one subject's. Deprecated: read it from `/v1/admin/spending-limits/{limit_id}/spend`. `null` while the spend can't be read.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub resets_at: Option<DateTime<FixedOffset>>,
    /// Deprecated: read `target`. What the limit applies to: the organization, a workspace, a user group, a user or an API key.
    pub scope: LimitScope,
    /// Who last saved the limit: their IDs.
    #[serde(default)]
    pub set_by_actor_metadata: HashMap<String, String>,
    /// Who last saved the limit.
    pub set_by_actor_type: ActorType,
    /// When the limit was saved: spend from before may not count toward it.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub starts_at: DateTime<FixedOffset>,
    /// Deprecated: read `target`. The workspace, user group, user or API key the limit applies to. Left out for the organization, and for the default every user (scope `user`), or every API key (scope `api_key`), without a limit of their own gets.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject_id: Option<String>,
    /// What the limit applies to.
    pub target: LimitTarget,
    /// When the limit was last saved.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub updated_at: DateTime<FixedOffset>,
    /// Spent in the current window, in `currency`. `null` when each user or key is counted on their own (the defaults, a group's allowance for each member) and for an exemption. Deprecated: read it from `/v1/admin/spending-limits/{limit_id}/spend`. `null` while the spend can't be read.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub used: Option<f64>,
}

impl AdminLimitOut {
    pub fn builder() -> AdminLimitOutBuilder {
        <AdminLimitOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminLimitOutBuilder {
    amount: Option<i64>,
    anchor: Option<LimitAnchor>,
    anchor_at: Option<DateTime<FixedOffset>>,
    currency: Option<Currency>,
    email_admins: Option<bool>,
    email_user: Option<bool>,
    group_kind: Option<GroupLimitKind>,
    id: Option<String>,
    locked: Option<bool>,
    period: Option<LimitPeriod>,
    period_count: Option<i64>,
    product: Option<LimitProduct>,
    resets_at: Option<DateTime<FixedOffset>>,
    scope: Option<LimitScope>,
    set_by_actor_metadata: Option<HashMap<String, String>>,
    set_by_actor_type: Option<ActorType>,
    starts_at: Option<DateTime<FixedOffset>>,
    subject_id: Option<String>,
    target: Option<LimitTarget>,
    updated_at: Option<DateTime<FixedOffset>>,
    used: Option<f64>,
}

impl AdminLimitOutBuilder {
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

    pub fn currency(mut self, value: Currency) -> Self {
        self.currency = Some(value);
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

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn locked(mut self, value: bool) -> Self {
        self.locked = Some(value);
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

    pub fn resets_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.resets_at = Some(value);
        self
    }

    pub fn scope(mut self, value: LimitScope) -> Self {
        self.scope = Some(value);
        self
    }

    pub fn set_by_actor_metadata(mut self, value: HashMap<String, String>) -> Self {
        self.set_by_actor_metadata = Some(value);
        self
    }

    pub fn set_by_actor_type(mut self, value: ActorType) -> Self {
        self.set_by_actor_type = Some(value);
        self
    }

    pub fn starts_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.starts_at = Some(value);
        self
    }

    pub fn subject_id(mut self, value: impl Into<String>) -> Self {
        self.subject_id = Some(value.into());
        self
    }

    pub fn target(mut self, value: LimitTarget) -> Self {
        self.target = Some(value);
        self
    }

    pub fn updated_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.updated_at = Some(value);
        self
    }

    pub fn used(mut self, value: f64) -> Self {
        self.used = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AdminLimitOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`anchor`](AdminLimitOutBuilder::anchor)
    /// - [`currency`](AdminLimitOutBuilder::currency)
    /// - [`email_admins`](AdminLimitOutBuilder::email_admins)
    /// - [`email_user`](AdminLimitOutBuilder::email_user)
    /// - [`id`](AdminLimitOutBuilder::id)
    /// - [`locked`](AdminLimitOutBuilder::locked)
    /// - [`period`](AdminLimitOutBuilder::period)
    /// - [`period_count`](AdminLimitOutBuilder::period_count)
    /// - [`product`](AdminLimitOutBuilder::product)
    /// - [`scope`](AdminLimitOutBuilder::scope)
    /// - [`set_by_actor_metadata`](AdminLimitOutBuilder::set_by_actor_metadata)
    /// - [`set_by_actor_type`](AdminLimitOutBuilder::set_by_actor_type)
    /// - [`starts_at`](AdminLimitOutBuilder::starts_at)
    /// - [`target`](AdminLimitOutBuilder::target)
    /// - [`updated_at`](AdminLimitOutBuilder::updated_at)
    pub fn build(self) -> Result<AdminLimitOut, BuildError> {
        Ok(AdminLimitOut {
            amount: self.amount,
            anchor: self
                .anchor
                .ok_or_else(|| BuildError::missing_field("anchor"))?,
            anchor_at: self.anchor_at,
            currency: self
                .currency
                .ok_or_else(|| BuildError::missing_field("currency"))?,
            email_admins: self
                .email_admins
                .ok_or_else(|| BuildError::missing_field("email_admins"))?,
            email_user: self
                .email_user
                .ok_or_else(|| BuildError::missing_field("email_user"))?,
            group_kind: self.group_kind,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            locked: self
                .locked
                .ok_or_else(|| BuildError::missing_field("locked"))?,
            period: self
                .period
                .ok_or_else(|| BuildError::missing_field("period"))?,
            period_count: self
                .period_count
                .ok_or_else(|| BuildError::missing_field("period_count"))?,
            product: self
                .product
                .ok_or_else(|| BuildError::missing_field("product"))?,
            resets_at: self.resets_at,
            scope: self
                .scope
                .ok_or_else(|| BuildError::missing_field("scope"))?,
            set_by_actor_metadata: self
                .set_by_actor_metadata
                .ok_or_else(|| BuildError::missing_field("set_by_actor_metadata"))?,
            set_by_actor_type: self
                .set_by_actor_type
                .ok_or_else(|| BuildError::missing_field("set_by_actor_type"))?,
            starts_at: self
                .starts_at
                .ok_or_else(|| BuildError::missing_field("starts_at"))?,
            subject_id: self.subject_id,
            target: self
                .target
                .ok_or_else(|| BuildError::missing_field("target"))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| BuildError::missing_field("updated_at"))?,
            used: self.used,
        })
    }
}
