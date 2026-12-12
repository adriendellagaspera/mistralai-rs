pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AdminLimitsOut {
    /// The limits on this page.
    #[serde(default)]
    pub limits: Vec<AdminLimitOut>,
    /// The page returned.
    #[serde(default)]
    pub page: i64,
    /// The most limits on a page.
    #[serde(default)]
    pub page_size: i64,
    /// How many limits match the request.
    #[serde(default)]
    pub total: i64,
}

impl AdminLimitsOut {
    pub fn builder() -> AdminLimitsOutBuilder {
        <AdminLimitsOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminLimitsOutBuilder {
    limits: Option<Vec<AdminLimitOut>>,
    page: Option<i64>,
    page_size: Option<i64>,
    total: Option<i64>,
}

impl AdminLimitsOutBuilder {
    pub fn limits(mut self, value: Vec<AdminLimitOut>) -> Self {
        self.limits = Some(value);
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

    /// Consumes the builder and constructs a [`AdminLimitsOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`limits`](AdminLimitsOutBuilder::limits)
    /// - [`page`](AdminLimitsOutBuilder::page)
    /// - [`page_size`](AdminLimitsOutBuilder::page_size)
    /// - [`total`](AdminLimitsOutBuilder::total)
    pub fn build(self) -> Result<AdminLimitsOut, BuildError> {
        Ok(AdminLimitsOut {
            limits: self
                .limits
                .ok_or_else(|| BuildError::missing_field("limits"))?,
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
