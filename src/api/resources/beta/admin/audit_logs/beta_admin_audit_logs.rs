use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct AuditLogsClient {
    pub http_client: HttpClient,
}

impl AuditLogsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// List audit log entries for the Organization.
    ///
    /// **Deprecated.** Use `GET /v2/admin/audit-logs`, which pages with a cursor. Paging this route with
    /// `before` or `after` skips or repeats entries that share a creation time.
    ///
    /// Answers 500 with error code 16003 when the query exceeds its time limit; narrow the filters and retry.
    ///
    /// # Arguments
    ///
    /// * `actor_type` - Actor types to include in the audit log results.
    /// * `event_type` - Event types to include in the audit log results.
    /// * `target_type` - Target resource types to include in the audit log results.
    /// * `actor_user_uuid` - Filter logs by the UUID of the user who performed the action.
    /// * `actor_service_account_id` - Filter logs by the service account recorded in actor_metadata.service_account_id. Logs from services that do not record it are not matched.
    /// * `actor_api_key_id` - Filter logs by the ID of the API key that performed the action, whether a user or a service account used it.
    /// * `sort` - Sort order for audit log entries.
    /// * `after` - Return audit log entries after this time.
    /// * `before` - Return audit log entries before this time.
    /// * `limit` - Maximum number of results to return.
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
    ///         .audit_logs
    ///         .list(
    ///             &BetaAdminAuditLogsListQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        request: &BetaAdminAuditLogsListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<Vec<AuditLogOut>, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v1/admin/audit-logs",
                None,
                QueryBuilder::new()
                    .serialize("actor_type", request.actor_type.clone())
                    .serialize("event_type", request.event_type.clone())
                    .serialize("target_type", request.target_type.clone())
                    .serialize("actor_user_uuid", request.actor_user_uuid.clone())
                    .serialize(
                        "actor_service_account_id",
                        request.actor_service_account_id.clone(),
                    )
                    .serialize("actor_api_key_id", request.actor_api_key_id.clone())
                    .serialize("sort", request.sort.clone())
                    .serialize("after", request.after.clone())
                    .serialize("before", request.before.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }
}
