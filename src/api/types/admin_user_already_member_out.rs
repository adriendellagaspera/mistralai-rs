pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AdminUserAlreadyMemberOut {
    /// Human-readable error message.
    #[serde(default)]
    pub detail: String,
    /// Machine-readable error code.
    #[serde(default)]
    pub error_code: i64,
}

impl AdminUserAlreadyMemberOut {
    pub fn builder() -> AdminUserAlreadyMemberOutBuilder {
        <AdminUserAlreadyMemberOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminUserAlreadyMemberOutBuilder {
    detail: Option<String>,
    error_code: Option<i64>,
}

impl AdminUserAlreadyMemberOutBuilder {
    pub fn detail(mut self, value: impl Into<String>) -> Self {
        self.detail = Some(value.into());
        self
    }

    pub fn error_code(mut self, value: i64) -> Self {
        self.error_code = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AdminUserAlreadyMemberOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](AdminUserAlreadyMemberOutBuilder::detail)
    /// - [`error_code`](AdminUserAlreadyMemberOutBuilder::error_code)
    pub fn build(self) -> Result<AdminUserAlreadyMemberOut, BuildError> {
        Ok(AdminUserAlreadyMemberOut {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            error_code: self
                .error_code
                .ok_or_else(|| BuildError::missing_field("error_code"))?,
        })
    }
}
