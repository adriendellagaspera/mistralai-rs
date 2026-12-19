pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MySpendingLimit {
    /// The limit, a whole amount in `currency`.
    #[serde(default)]
    pub amount: i64,
    /// Where windows start.
    pub anchor: LimitAnchor,
    /// The limit's currency.
    pub currency: Currency,
    /// The limit's ID.
    #[serde(default)]
    pub id: String,
    /// Whether Mistral set the limit: the organization's admins can't change or delete it.
    #[serde(default)]
    pub locked: bool,
    /// The unit of the limit's window. `none` is a fixed amount, never reset.
    pub period: LimitPeriod,
    /// How many periods a window lasts.
    #[serde(default)]
    pub period_count: i64,
    /// The usage the limit counts: `all`, `api`, `vibe_and_studio` (all of Vibe), or one of Vibe's parts, such as `vibe_code`.
    pub product: LimitProduct,
    /// The products `used` counts: fewer than `product` covers when a more specific limit holds the rest, such as the caller's own monthly limit on `api` beside a group's limit on `all`.
    #[serde(default)]
    pub products: Vec<String>,
    /// Whether `used` has reached `amount`.
    #[serde(default)]
    pub reached: bool,
    /// When the current window ends. `null` for a fixed amount, which never resets, and for a window from first use that hasn't started.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub resets_at: Option<DateTime<FixedOffset>>,
    /// Where it comes from: `override` for the user's or key's own limit, `group` for a user group's allowance for each member, `default` for the default every user, or every API key, gets.
    pub source: LimitSource,
    /// Spent in the current window, in `currency`.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub used: f64,
    /// For a group's allowance for each member: the user group.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_group_id: Option<String>,
}

impl MySpendingLimit {
    pub fn builder() -> MySpendingLimitBuilder {
        <MySpendingLimitBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MySpendingLimitBuilder {
    amount: Option<i64>,
    anchor: Option<LimitAnchor>,
    currency: Option<Currency>,
    id: Option<String>,
    locked: Option<bool>,
    period: Option<LimitPeriod>,
    period_count: Option<i64>,
    product: Option<LimitProduct>,
    products: Option<Vec<String>>,
    reached: Option<bool>,
    resets_at: Option<DateTime<FixedOffset>>,
    source: Option<LimitSource>,
    used: Option<f64>,
    user_group_id: Option<String>,
}

impl MySpendingLimitBuilder {
    pub fn amount(mut self, value: i64) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn anchor(mut self, value: LimitAnchor) -> Self {
        self.anchor = Some(value);
        self
    }

    pub fn currency(mut self, value: Currency) -> Self {
        self.currency = Some(value);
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

    pub fn products(mut self, value: Vec<String>) -> Self {
        self.products = Some(value);
        self
    }

    pub fn reached(mut self, value: bool) -> Self {
        self.reached = Some(value);
        self
    }

    pub fn resets_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.resets_at = Some(value);
        self
    }

    pub fn source(mut self, value: LimitSource) -> Self {
        self.source = Some(value);
        self
    }

    pub fn used(mut self, value: f64) -> Self {
        self.used = Some(value);
        self
    }

    pub fn user_group_id(mut self, value: impl Into<String>) -> Self {
        self.user_group_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`MySpendingLimit`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](MySpendingLimitBuilder::amount)
    /// - [`anchor`](MySpendingLimitBuilder::anchor)
    /// - [`currency`](MySpendingLimitBuilder::currency)
    /// - [`id`](MySpendingLimitBuilder::id)
    /// - [`locked`](MySpendingLimitBuilder::locked)
    /// - [`period`](MySpendingLimitBuilder::period)
    /// - [`period_count`](MySpendingLimitBuilder::period_count)
    /// - [`product`](MySpendingLimitBuilder::product)
    /// - [`products`](MySpendingLimitBuilder::products)
    /// - [`reached`](MySpendingLimitBuilder::reached)
    /// - [`source`](MySpendingLimitBuilder::source)
    /// - [`used`](MySpendingLimitBuilder::used)
    pub fn build(self) -> Result<MySpendingLimit, BuildError> {
        Ok(MySpendingLimit {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            anchor: self
                .anchor
                .ok_or_else(|| BuildError::missing_field("anchor"))?,
            currency: self
                .currency
                .ok_or_else(|| BuildError::missing_field("currency"))?,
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
            products: self
                .products
                .ok_or_else(|| BuildError::missing_field("products"))?,
            reached: self
                .reached
                .ok_or_else(|| BuildError::missing_field("reached"))?,
            resets_at: self.resets_at,
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
            used: self.used.ok_or_else(|| BuildError::missing_field("used"))?,
            user_group_id: self.user_group_id,
        })
    }
}
