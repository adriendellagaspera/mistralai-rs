pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AdminBudgetErrorOut {
    /// What went wrong.
    #[serde(default)]
    pub detail: String,
}

impl AdminBudgetErrorOut {
    pub fn builder() -> AdminBudgetErrorOutBuilder {
        <AdminBudgetErrorOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminBudgetErrorOutBuilder {
    detail: Option<String>,
}

impl AdminBudgetErrorOutBuilder {
    pub fn detail(mut self, value: impl Into<String>) -> Self {
        self.detail = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AdminBudgetErrorOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](AdminBudgetErrorOutBuilder::detail)
    pub fn build(self) -> Result<AdminBudgetErrorOut, BuildError> {
        Ok(AdminBudgetErrorOut {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
        })
    }
}
