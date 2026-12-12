pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AdminApiKeysUsageOut {
    /// This page, largest spend first.
    #[serde(default)]
    pub api_keys: Vec<AdminApiKeyUsageOut>,
    /// The page returned.
    #[serde(default)]
    pub page: i64,
    /// The most API keys on a page.
    #[serde(default)]
    pub page_size: i64,
    /// How many API keys spent in the window.
    #[serde(default)]
    pub total: i64,
}

impl AdminApiKeysUsageOut {
    pub fn builder() -> AdminApiKeysUsageOutBuilder {
        <AdminApiKeysUsageOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminApiKeysUsageOutBuilder {
    api_keys: Option<Vec<AdminApiKeyUsageOut>>,
    page: Option<i64>,
    page_size: Option<i64>,
    total: Option<i64>,
}

impl AdminApiKeysUsageOutBuilder {
    pub fn api_keys(mut self, value: Vec<AdminApiKeyUsageOut>) -> Self {
        self.api_keys = Some(value);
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

    pub fn total(mut self, value: i64) -> Self {
        self.total = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AdminApiKeysUsageOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`api_keys`](AdminApiKeysUsageOutBuilder::api_keys)
    /// - [`page`](AdminApiKeysUsageOutBuilder::page)
    /// - [`page_size`](AdminApiKeysUsageOutBuilder::page_size)
    /// - [`total`](AdminApiKeysUsageOutBuilder::total)
    pub fn build(self) -> Result<AdminApiKeysUsageOut, BuildError> {
        Ok(AdminApiKeysUsageOut {
            api_keys: self
                .api_keys
                .ok_or_else(|| BuildError::missing_field("api_keys"))?,
            page: self.page.ok_or_else(|| BuildError::missing_field("page"))?,
            page_size: self
                .page_size
                .ok_or_else(|| BuildError::missing_field("page_size"))?,
            total: self
                .total
                .ok_or_else(|| BuildError::missing_field("total"))?,
        })
    }
}
