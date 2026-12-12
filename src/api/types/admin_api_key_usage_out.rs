pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AdminApiKeyUsageOut {
    /// The API key.
    #[serde(default)]
    pub api_key_id: String,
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
}

impl AdminApiKeyUsageOut {
    pub fn builder() -> AdminApiKeyUsageOutBuilder {
        <AdminApiKeyUsageOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminApiKeyUsageOutBuilder {
    api_key_id: Option<String>,
    held_by: Option<AdminHeldByOut>,
    products: Option<Vec<String>>,
    resets_at: Option<DateTime<FixedOffset>>,
    used: Option<f64>,
}

impl AdminApiKeyUsageOutBuilder {
    pub fn api_key_id(mut self, value: impl Into<String>) -> Self {
        self.api_key_id = Some(value.into());
        self
    }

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

    /// Consumes the builder and constructs a [`AdminApiKeyUsageOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`api_key_id`](AdminApiKeyUsageOutBuilder::api_key_id)
    /// - [`products`](AdminApiKeyUsageOutBuilder::products)
    /// - [`used`](AdminApiKeyUsageOutBuilder::used)
    pub fn build(self) -> Result<AdminApiKeyUsageOut, BuildError> {
        Ok(AdminApiKeyUsageOut {
            api_key_id: self
                .api_key_id
                .ok_or_else(|| BuildError::missing_field("api_key_id"))?,
            held_by: self.held_by,
            products: self
                .products
                .ok_or_else(|| BuildError::missing_field("products"))?,
            resets_at: self.resets_at,
            used: self.used.ok_or_else(|| BuildError::missing_field("used"))?,
        })
    }
}
