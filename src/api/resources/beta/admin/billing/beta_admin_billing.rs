use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct BillingClient2 {
    pub http_client: HttpClient,
}

impl BillingClient2 {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// List the organization's spending limits, each with its usage in the current window.
    ///
    /// These limits count all usage, the included usage too. The monthly cap on what the organization is billed beyond its
    /// included usage is a different limit: `/v1/admin/spend-limit`.
    ///
    /// # Arguments
    ///
    /// * `scope` - What the limit applies to: the organization, a workspace, a user group, a user or an API key.
    /// * `subject_id` - Needs a scope.
    /// * `page` - The page to return.
    /// * `page_size` - The most results on a page.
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
    ///         .billing
    ///         .list_spending_limits(
    ///             &ListSpendingLimitsQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list_spending_limits(
        &self,
        request: &ListSpendingLimitsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<AdminLimitsOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v1/admin/spending-limits",
                None,
                QueryBuilder::new()
                    .serialize("scope", request.scope.clone())
                    .serialize("subject_id", request.subject_id.clone())
                    .int("page", request.page.clone())
                    .int("page_size", request.page_size.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Create a spending limit. A 409 names the limit the subject already has on that product and window.
    ///
    /// These limits count all usage, the included usage too. The monthly cap on what the organization is billed beyond its
    /// included usage is a different limit: `/v1/admin/spend-limit`.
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
    ///         .billing
    ///         .create_spending_limit(
    ///             &AdminLimitIn {
    ///                 period: LimitPeriod::Minute,
    ///                 scope: LimitScope::Org,
    ///                 amount: None,
    ///                 anchor: None,
    ///                 anchor_at: None,
    ///                 email_admins: None,
    ///                 email_user: None,
    ///                 group_kind: None,
    ///                 period_count: None,
    ///                 product: None,
    ///                 subject_id: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create_spending_limit(
        &self,
        request: &AdminLimitIn,
        options: Option<RequestOptions>,
    ) -> Result<AdminLimitOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v1/admin/spending-limits",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// The spending limits that hold a user, as requests are checked against them, with the user's usage.
    ///
    /// # Arguments
    ///
    /// * `user_id` - The user.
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
    ///         .billing
    ///         .get_applied_spending_limits(
    ///             &GetAppliedSpendingLimitsQueryRequest {
    ///                 user_id: "user_id".to_string(),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn get_applied_spending_limits(
        &self,
        request: &GetAppliedSpendingLimitsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<AppliedLimitsOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v1/admin/spending-limits/applied",
                None,
                QueryBuilder::new()
                    .string("user_id", request.user_id.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Get a spending limit with its usage in the current window.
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
    ///         .billing
    ///         .get_spending_limit(&"limit_id".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get_spending_limit(
        &self,
        limit_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<AdminLimitOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v1/admin/spending-limits/{}", limit_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Delete a spending limit.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// Empty response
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
    ///         .billing
    ///         .delete_spending_limit(&"limit_id".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete_spending_limit(
        &self,
        limit_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<(), ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v1/admin/spending-limits/{}", limit_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Change a spending limit's amount, or who gets its emails. To change its window, delete it and create another.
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
    ///         .billing
    ///         .update_spending_limit(
    ///             &"limit_id".to_string(),
    ///             &AdminLimitUpdateIn {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update_spending_limit(
        &self,
        limit_id: &str,
        request: &AdminLimitUpdateIn,
        options: Option<RequestOptions>,
    ) -> Result<AdminLimitOut, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("v1/admin/spending-limits/{}", limit_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Each API key's usage of the default every API key gets, largest first.
    ///
    /// # Arguments
    ///
    /// * `api_key_id` - Only these API keys.
    /// * `page` - The page to return.
    /// * `page_size` - The most results on a page.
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
    ///         .billing
    ///         .get_spending_limit_api_keys(
    ///             &"limit_id".to_string(),
    ///             &GetSpendingLimitAPIKeysQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn get_spending_limit_api_keys(
        &self,
        limit_id: &str,
        request: &GetSpendingLimitApiKeysQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<AdminApiKeysUsageOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v1/admin/spending-limits/{}/api-keys", limit_id),
                None,
                QueryBuilder::new()
                    .serialize("api_key_id", request.api_key_id.clone())
                    .int("page", request.page.clone())
                    .int("page_size", request.page_size.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Each user's usage of the default every user gets, or of a group's allowance for each member, largest first.
    ///
    /// # Arguments
    ///
    /// * `user_id` - Only these users.
    /// * `page` - The page to return.
    /// * `page_size` - The most results on a page.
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
    ///         .billing
    ///         .get_spending_limit_users(
    ///             &"limit_id".to_string(),
    ///             &GetSpendingLimitUsersQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn get_spending_limit_users(
        &self,
        limit_id: &str,
        request: &GetSpendingLimitUsersQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<AdminUsersUsageOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v1/admin/spending-limits/{}/users", limit_id),
                None,
                QueryBuilder::new()
                    .serialize("user_id", request.user_id.clone())
                    .int("page", request.page.clone())
                    .int("page_size", request.page_size.clone())
                    .build(),
                options,
            )
            .await
    }
}
