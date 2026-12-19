pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AdminErrorOut {
    /// Human-readable explanation of the error.
    #[serde(default)]
    pub detail: String,
    /// Stable numeric code identifying the error.
    #[serde(default)]
    pub error_code: i64,
}

impl AdminErrorOut {
    pub fn builder() -> AdminErrorOutBuilder {
        <AdminErrorOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminErrorOutBuilder {
    detail: Option<String>,
    error_code: Option<i64>,
}

impl AdminErrorOutBuilder {
    pub fn detail(mut self, value: impl Into<String>) -> Self {
        self.detail = Some(value.into());
        self
    }

    pub fn error_code(mut self, value: i64) -> Self {
        self.error_code = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AdminErrorOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](AdminErrorOutBuilder::detail)
    /// - [`error_code`](AdminErrorOutBuilder::error_code)
    pub fn build(self) -> Result<AdminErrorOut, BuildError> {
        Ok(AdminErrorOut {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            error_code: self
                .error_code
                .ok_or_else(|| BuildError::missing_field("error_code"))?,
        })
    }
}
