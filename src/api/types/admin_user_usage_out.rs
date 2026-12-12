pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AdminUserUsageOut {
    /// For the default: the limit that holds this user or key instead of it, when one does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub held_by: Option<AdminHeldByOut>,
    /// The products `used` counts.
    #[serde(default)]
    pub products: Vec<String>,
    /// When this window ends, for windows from first use.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub resets_at: Option<DateTime<FixedOffset>>,
    /// Spent in the current window, in the limit's currency.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub used: f64,
    /// The user.
    #[serde(default)]
    pub user_id: String,
}

impl AdminUserUsageOut {
    pub fn builder() -> AdminUserUsageOutBuilder {
        <AdminUserUsageOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminUserUsageOutBuilder {
    held_by: Option<AdminHeldByOut>,
    products: Option<Vec<String>>,
    resets_at: Option<DateTime<FixedOffset>>,
    used: Option<f64>,
    user_id: Option<String>,
}

impl AdminUserUsageOutBuilder {
    pub fn held_by(mut self, value: AdminHeldByOut) -> Self {
        self.held_by = Some(value);
        self
    }

    pub fn products(mut self, value: Vec<String>) -> Self {
        self.products = Some(value);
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

    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AdminUserUsageOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`products`](AdminUserUsageOutBuilder::products)
    /// - [`used`](AdminUserUsageOutBuilder::used)
    /// - [`user_id`](AdminUserUsageOutBuilder::user_id)
    pub fn build(self) -> Result<AdminUserUsageOut, BuildError> {
        Ok(AdminUserUsageOut {
            held_by: self.held_by,
            products: self
                .products
                .ok_or_else(|| BuildError::missing_field("products"))?,
            resets_at: self.resets_at,
            used: self.used.ok_or_else(|| BuildError::missing_field("used"))?,
            user_id: self
                .user_id
                .ok_or_else(|| BuildError::missing_field("user_id"))?,
        })
    }
}
