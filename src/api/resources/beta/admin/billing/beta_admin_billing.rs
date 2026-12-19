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

    /// List each seat's month on the organization's API and Vibe budgets, with the user who holds it: what it used, its
    /// cap and when it resets, largest use first.
    ///
    /// On a plan with seats (Team). Every seat is listed, $0 used included: held ones with their holder, empty ones with
    /// none (`unassigned_seats` counts them). What seats removed since used is in `removed_seats_used`. Before the plan
    /// enforces each seat's month, the list is empty and the amounts are null.
    ///
    /// # Arguments
    ///
    /// * `user_id` - Only the seats these users hold (up to 100).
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
    ///         .list_seat_budgets(
    ///             &ListSeatBudgetsQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list_seat_budgets(
        &self,
        request: &ListSeatBudgetsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<AdminSeatBudgetsOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v1/admin/budget/seats",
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

    /// Get the organization's spending cap, the monthly cap on what it is billed beyond its included usage, with
    /// this month's billed usage.
    ///
    /// The spending limits, which count all usage, are at `/v1/admin/spending-limits`.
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
    ///     client.beta.admin.billing.get_spending_cap(None).await;
    /// }
    /// ```
    pub async fn get_spending_cap(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<SpendingCapResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v1/admin/spending-cap", None, None, options)
            .await
    }

    /// Set or remove the organization's spending cap, the monthly cap on what it is billed beyond its included usage.
    ///
    /// The spending limits, which count all usage, are at `/v1/admin/spending-limits`.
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
    ///         .update_spending_cap(
    ///             &UpdateSpendingCapRequest {
    ///                 amount: 1,
    ///                 no_monthly_limit: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update_spending_cap(
        &self,
        request: &UpdateSpendingCapRequest,
        options: Option<RequestOptions>,
    ) -> Result<SpendingCapResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v1/admin/spending-cap",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// List the organization's spending limits. Each one's spend is at `/v1/admin/spending-limits/{limit_id}/spend`.
    /// Exemptions are listed at `/v1/admin/spending-limits/exemptions`.
    ///
    /// These limits count all usage, the included usage too. The monthly cap on what the organization is billed beyond its
    /// included usage is a different limit, the spending cap: `/v1/admin/spending-cap`.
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
    /// included usage is a different limit, the spending cap: `/v1/admin/spending-cap`.
    ///
    /// The flat `scope`, `subject_id` and `group_kind` fields, with a null `amount` for an exemption, are still accepted
    /// in place of `target`, but deprecated.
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
    ///                 amount: 100,
    ///                 period: LimitPeriod::Minute,
    ///                 target: LimitTarget {
    ///                     group_kind: None,
    ///                     id: None,
    ///                     r#type: TargetType::User,
    ///                 },
    ///                 anchor: None,
    ///                 anchor_at: None,
    ///                 email_admins: None,
    ///                 email_user: None,
    ///                 period_count: None,
    ///                 product: None,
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

    /// List the organization's exemptions: the users, API keys and user groups' members freed from the defaults.
    ///
    /// # Arguments
    ///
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
    ///         .list_spending_limit_exemptions(
    ///             &ListSpendingLimitExemptionsQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list_spending_limit_exemptions(
        &self,
        request: &ListSpendingLimitExemptionsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<AdminExemptionsOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v1/admin/spending-limits/exemptions",
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .int("page_size", request.page_size.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Exempt a user or an API key from the default, or a user group's members from the default every user gets.
    ///
    /// A user's exemption also frees them from their groups' limits for each member. A 409 names the exemption already
    /// saved, or answers `error_code` 40021 when the subject has limits of its own: delete them first.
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
    ///         .create_spending_limit_exemption(
    ///             &AdminExemptionIn {
    ///                 target: ExemptionTarget {
    ///                     id: "3fa85f64-5717-4562-b3fc-2c963f66afa6".to_string(),
    ///                     r#type: ExemptionTargetType::User,
    ///                 },
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create_spending_limit_exemption(
        &self,
        request: &AdminExemptionIn,
        options: Option<RequestOptions>,
    ) -> Result<AdminExemptionOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v1/admin/spending-limits/exemptions",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Get an exemption.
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
    ///         .get_spending_limit_exemption(&"exemption_id".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get_spending_limit_exemption(
        &self,
        exemption_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<AdminExemptionOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v1/admin/spending-limits/exemptions/{}", exemption_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Delete an exemption: the subject is held by the defaults again. One Mistral set (`locked`) can't be deleted:
    /// 403 with `error_code` 40040.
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
    ///         .delete_spending_limit_exemption(&"exemption_id".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete_spending_limit_exemption(
        &self,
        exemption_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<(), ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v1/admin/spending-limits/exemptions/{}", exemption_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Get a spending limit. Its spend is at `/v1/admin/spending-limits/{limit_id}/spend`.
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

    /// Delete a spending limit. A limit Mistral set (`locked`) can't be deleted: 403 with `error_code` 40040.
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
    /// A limit Mistral set (`locked`) can't be changed: 403 with `error_code` 40040.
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

    /// Get a spending limit's spend in its current window, and when the window resets.
    ///
    /// For the default every user or API key gets, and a group's allowance for each member, each user or key is counted
    /// on their own: `/users` and `/api-keys` list their spend.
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
    ///         .get_spending_limit_spend(&"limit_id".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get_spending_limit_spend(
        &self,
        limit_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<AdminLimitSpendOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v1/admin/spending-limits/{}/spend", limit_id),
                None,
                None,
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
