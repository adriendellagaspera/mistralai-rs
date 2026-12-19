pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AdminExemptionsOut {
    /// The exemptions on this page.
    #[serde(default)]
    pub exemptions: Vec<AdminExemptionOut>,
    /// The page returned.
    #[serde(default)]
    pub page: i64,
    /// The most exemptions on a page.
    #[serde(default)]
    pub page_size: i64,
    /// How many exemptions the organization has.
    #[serde(default)]
    pub total: i64,
}

impl AdminExemptionsOut {
    pub fn builder() -> AdminExemptionsOutBuilder {
        <AdminExemptionsOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminExemptionsOutBuilder {
    exemptions: Option<Vec<AdminExemptionOut>>,
    page: Option<i64>,
    page_size: Option<i64>,
    total: Option<i64>,
}

impl AdminExemptionsOutBuilder {
    pub fn exemptions(mut self, value: Vec<AdminExemptionOut>) -> Self {
        self.exemptions = Some(value);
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

    /// Consumes the builder and constructs a [`AdminExemptionsOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`exemptions`](AdminExemptionsOutBuilder::exemptions)
    /// - [`page`](AdminExemptionsOutBuilder::page)
    /// - [`page_size`](AdminExemptionsOutBuilder::page_size)
    /// - [`total`](AdminExemptionsOutBuilder::total)
    pub fn build(self) -> Result<AdminExemptionsOut, BuildError> {
        Ok(AdminExemptionsOut {
            exemptions: self
                .exemptions
                .ok_or_else(|| BuildError::missing_field("exemptions"))?,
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
