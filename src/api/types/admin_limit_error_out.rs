pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AdminLimitErrorOut {
    /// What went wrong. The wording may change: rely on `error_code`.
    #[serde(default)]
    pub detail: String,
    /// What went wrong, as a stable code.
    #[serde(default)]
    pub error_code: LimitErrorCode,
    /// On a 409: the limit the subject already has on that product and window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit_id: Option<String>,
}

impl AdminLimitErrorOut {
    pub fn builder() -> AdminLimitErrorOutBuilder {
        <AdminLimitErrorOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminLimitErrorOutBuilder {
    detail: Option<String>,
    error_code: Option<LimitErrorCode>,
    limit_id: Option<String>,
}

impl AdminLimitErrorOutBuilder {
    pub fn detail(mut self, value: impl Into<String>) -> Self {
        self.detail = Some(value.into());
        self
    }

    pub fn error_code(mut self, value: LimitErrorCode) -> Self {
        self.error_code = Some(value);
        self
    }

    pub fn limit_id(mut self, value: impl Into<String>) -> Self {
        self.limit_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AdminLimitErrorOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](AdminLimitErrorOutBuilder::detail)
    /// - [`error_code`](AdminLimitErrorOutBuilder::error_code)
    pub fn build(self) -> Result<AdminLimitErrorOut, BuildError> {
        Ok(AdminLimitErrorOut {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            error_code: self
                .error_code
                .ok_or_else(|| BuildError::missing_field("error_code"))?,
            limit_id: self.limit_id,
        })
    }
}
