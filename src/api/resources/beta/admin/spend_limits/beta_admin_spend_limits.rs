use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct SpendLimitsClient {
    pub http_client: HttpClient,
}

impl SpendLimitsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Get the organization's monthly cap on what it is billed beyond its included usage, with this month's usage.
    ///
    /// Deprecated: use `/v1/admin/spending-cap`, which this path will stop serving on 2027-03-31.
    ///
    /// The spending limits on all usage (organization, workspace, user group, user, API key) are at
    /// `/v1/admin/spending-limits`.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use mistralai_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = Mistral::new(config).expect("Failed to build client");
    ///     client.beta.admin.spend_limits.get(None).await;
    /// }
    /// ```
    pub async fn get(&self, options: Option<RequestOptions>) -> Result<LimitsOut, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v1/admin/spend-limit", None, None, options)
            .await
    }

    /// Set or remove the organization's monthly cap on what it is billed beyond its included usage.
    ///
    /// Deprecated: use `/v1/admin/spending-cap`, which this path will stop serving on 2027-03-31.
    ///
    /// The spending limits on all usage (organization, workspace, user group, user, API key) are at
    /// `/v1/admin/spending-limits`.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use mistralai_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = Mistral::new(config).expect("Failed to build client");
    ///     client
    ///         .beta
    ///         .admin
    ///         .spend_limits
    ///         .update(
    ///             &NewUsageLimitIn {
    ///                 amount: 1,
    ///                 no_monthly_limit: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update(
        &self,
        request: &NewUsageLimitIn,
        options: Option<RequestOptions>,
    ) -> Result<LimitsOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v1/admin/spend-limit",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
