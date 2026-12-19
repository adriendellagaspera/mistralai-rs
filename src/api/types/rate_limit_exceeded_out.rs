pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RateLimitExceededOut {
    /// Which limit was exceeded and when to retry.
    #[serde(default)]
    pub detail: String,
    /// Stable code identifying the error: 16002 (`ADMIN_API_RATE_LIMIT_EXCEEDED`) when the organization exceeded the Admin API limit, or 16001 (`RATE_LIMIT_EXCEEDED`) when the identity provider rate limited a user creation.
    #[serde(default)]
    pub error_code: i64,
    /// Seconds to wait before retrying, same as the `Retry-After` header. Only sent with error code 16002.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_after: Option<i64>,
}

impl RateLimitExceededOut {
    pub fn builder() -> RateLimitExceededOutBuilder {
        <RateLimitExceededOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RateLimitExceededOutBuilder {
    detail: Option<String>,
    error_code: Option<i64>,
    retry_after: Option<i64>,
}

impl RateLimitExceededOutBuilder {
    pub fn detail(mut self, value: impl Into<String>) -> Self {
        self.detail = Some(value.into());
        self
    }

    pub fn error_code(mut self, value: i64) -> Self {
        self.error_code = Some(value);
        self
    }

    pub fn retry_after(mut self, value: i64) -> Self {
        self.retry_after = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RateLimitExceededOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](RateLimitExceededOutBuilder::detail)
    /// - [`error_code`](RateLimitExceededOutBuilder::error_code)
    pub fn build(self) -> Result<RateLimitExceededOut, BuildError> {
        Ok(RateLimitExceededOut {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
            error_code: self
                .error_code
                .ok_or_else(|| BuildError::missing_field("error_code"))?,
            retry_after: self.retry_after,
        })
    }
}
