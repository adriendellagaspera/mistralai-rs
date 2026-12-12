use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions, SseStream};
use reqwest::Method;

pub struct DeploymentsClient {
    pub http_client: HttpClient,
}

impl DeploymentsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// List Deployments
    ///
    /// # Arguments
    ///
    /// * `is_hardened` - Filter deployments by hardened status
    /// * `created_by` - Filter deployments by creator's user id
    /// * `owner` - Filter deployments by owner's user id
    /// * `location_types` - Filter deployments with at least one worker on any of these location types (OR)
    /// * `search` - Filter deployments by name or ID prefix
    /// * `order_by` - Field to sort by. When omitted, active and managed deployments are grouped first, then sorted by created_at. When set, results are sorted purely by the specified field with no grouping.
    /// * `order` - Sort direction. Applied to order_by when set, or within each activity group when omitted.
    /// * `limit` - Maximum number of deployments to return
    /// * `cursor` - Cursor from a previous response for pagination
    /// * `workspace_id` - Workspace ID to scope the request to. Defaults to the caller's context.
    /// * `repository_url` - Filter managed deployments by source repository URL (exact match)
    /// * `dockerfile_path` - Filter managed deployments by Dockerfile path (exact match)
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
    ///         .workflows
    ///         .deployments
    ///         .list_deployments(
    ///             &ListDeploymentsQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list_deployments(
        &self,
        request: &ListDeploymentsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<DeploymentListResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v1/workflows/deployments",
                None,
                QueryBuilder::new()
                    .bool("active_only", request.active_only.clone())
                    .serialize("is_hardened", request.is_hardened.clone())
                    .serialize("workflow_name", request.workflow_name.clone())
                    .serialize("created_by", request.created_by.clone())
                    .serialize("owner", request.owner.clone())
                    .serialize("location_types", request.location_types.clone())
                    .serialize("search", request.search.clone())
                    .serialize("order_by", request.order_by.clone())
                    .serialize("order", request.order.clone())
                    .int("limit", request.limit.clone())
                    .serialize("cursor", request.cursor.clone())
                    .serialize("workspace_id", request.workspace_id.clone())
                    .serialize("repository_url", request.repository_url.clone())
                    .serialize("dockerfile_path", request.dockerfile_path.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Create Deployment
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
    ///         .workflows
    ///         .deployments
    ///         .create_deployment(
    ///             &CreateDeploymentRequest {
    ///                 name: "name".to_string(),
    ///                 spec: DeploymentWorkerSpecInput {
    ///                     ..Default::default()
    ///                 },
    ///                 hardened: None,
    ///                 resources: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create_deployment(
        &self,
        request: &CreateDeploymentRequest,
        options: Option<RequestOptions>,
    ) -> Result<ManagedDeploymentResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v1/workflows/deployments",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Create an empty archive, with a signed URL to upload the tarball a managed deployment builds from.
    ///
    /// PUT the gzipped tar to `upload_url` with `upload_headers`, then pass `archive_id` in the spec on create or update.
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
    ///         .workflows
    ///         .deployments
    ///         .create_deployment_archive(&CreateDeploymentArchiveRequest { size: 1 }, None)
    ///         .await;
    /// }
    /// ```
    pub async fn create_deployment_archive(
        &self,
        request: &CreateDeploymentArchiveRequest,
        options: Option<RequestOptions>,
    ) -> Result<DeploymentArchiveUploadResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v1/workflows/deployments/archives",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Unharden Deployment
    ///
    /// # Arguments
    ///
    /// * `workspace_id` - Workspace ID to scope the request to. Defaults to the caller's context.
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
    ///         .workflows
    ///         .deployments
    ///         .unharden_deployment(
    ///             &"deployment_id".to_string(),
    ///             &UnhardenDeploymentQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn unharden_deployment(
        &self,
        deployment_id: &str,
        request: &UnhardenDeploymentQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<(), ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v1/workflows/deployments/{}/unharden", deployment_id),
                None,
                QueryBuilder::new()
                    .serialize("workspace_id", request.workspace_id.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Get Deployment
    ///
    /// # Arguments
    ///
    /// * `workflow_name` - Scope serving status to this workflow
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
    ///         .workflows
    ///         .deployments
    ///         .get_deployment(
    ///             &"name".to_string(),
    ///             &GetDeploymentQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn get_deployment(
        &self,
        name: &str,
        request: &GetDeploymentQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<DeploymentDetailResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v1/workflows/deployments/{}", name),
                None,
                QueryBuilder::new()
                    .serialize("workflow_name", request.workflow_name.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Delete Deployment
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
    ///         .workflows
    ///         .deployments
    ///         .delete_deployment(&"name".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete_deployment(
        &self,
        name: &str,
        options: Option<RequestOptions>,
    ) -> Result<ManagedDeploymentResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v1/workflows/deployments/{}", name),
                None,
                None,
                options,
            )
            .await
    }

    /// Update Deployment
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
    ///         .workflows
    ///         .deployments
    ///         .update_deployment(
    ///             &"name".to_string(),
    ///             &UpdateDeploymentRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update_deployment(
        &self,
        name: &str,
        request: &UpdateDeploymentRequest,
        options: Option<RequestOptions>,
    ) -> Result<ManagedDeploymentResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("v1/workflows/deployments/{}", name),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Get the archive a managed deployment builds from, with a signed URL to download it.
    ///
    /// `download_url` expires within 24 hours, and is null once Mistral Cloud has deleted the archive.
    /// A deployment that builds from a repository answers 404.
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
    ///         .workflows
    ///         .deployments
    ///         .get_deployment_archive(&"name".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get_deployment_archive(
        &self,
        name: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeploymentArchiveResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v1/workflows/deployments/{}/archive", name),
                None,
                None,
                options,
            )
            .await
    }

    /// Retrieve logs for a deployment (across all of its workers).
    ///
    /// Use `after`/`before`/`order` on the first request to set the time range and sort order; for
    /// the next pages pass the `cursor` from the previous response (it remembers the range and order).
    ///
    /// `log_type=build` serves the managed build pipeline's output instead. It pages the same way,
    /// and a null `next_cursor` means the window is drained.
    ///
    /// # Arguments
    ///
    /// * `log_type` - Which stream to read. 'runtime' is the workers' own logs; 'build' reads the image build output and requires a managed deployment.
    /// * `worker_name` - Filter logs by worker name
    /// * `workflow_name` - Filter logs by workflow name
    /// * `after` - Only return logs at or after this timestamp
    /// * `before` - Only return logs before this timestamp
    /// * `order` - First-page sort order: 'asc' (oldest first) or 'desc'. Ignored when `cursor` is set.
    /// * `cursor` - Pagination cursor from a previous response's `next_cursor`; carries the window and order
    /// * `limit` - Maximum number of logs to return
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
    ///         .workflows
    ///         .deployments
    ///         .get_logs(
    ///             &"name".to_string(),
    ///             &WorkflowsDeploymentsGetLogsQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn get_logs(
        &self,
        name: &str,
        request: &WorkflowsDeploymentsGetLogsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<DeploymentLogSearchResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v1/workflows/deployments/{}/logs", name),
                None,
                QueryBuilder::new()
                    .serialize("log_type", request.log_type.clone())
                    .serialize("worker_name", request.worker_name.clone())
                    .serialize("workflow_name", request.workflow_name.clone())
                    .serialize("after", request.after.clone())
                    .serialize("before", request.before.clone())
                    .serialize("order", request.order.clone())
                    .serialize("cursor", request.cursor.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Stream logs for a deployment (all of its workers) via SSE.
    ///
    /// Resume cursor comes from the `Last-Event-ID` header or `last_event_id` query param (header wins)
    /// and takes precedence over `after`; omit all to tail from the deployment start.
    ///
    /// # Arguments
    ///
    /// * `worker_name` - Filter logs by worker name
    /// * `workflow_name` - Filter logs by workflow name
    /// * `after` - Start a fresh stream at this timestamp (ignored when resuming via last_event_id)
    /// * `last_event_id` - Resume from this cursor (a prior response's SSE id)
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// Server-Sent Events stream (use futures::StreamExt to iterate)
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
    ///         .workflows
    ///         .deployments
    ///         .stream_logs(
    ///             &"name".to_string(),
    ///             &WorkflowsDeploymentsStreamLogsQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             Some(RequestOptions::new()),
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn stream_logs(
        &self,
        name: &str,
        request: &WorkflowsDeploymentsStreamLogsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<SseStream<StreamLogsDeploymentsResponse>, ApiError> {
        self.http_client
            .execute_sse_request(
                Method::GET,
                &format!("v1/workflows/deployments/{}/logs/stream", name),
                None,
                QueryBuilder::new()
                    .serialize("worker_name", request.worker_name.clone())
                    .serialize("workflow_name", request.workflow_name.clone())
                    .serialize("after", request.after.clone())
                    .serialize("last_event_id", request.last_event_id.clone())
                    .build(),
                options,
                None,
            )
            .await
    }

    /// Restart Deployment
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
    ///         .workflows
    ///         .deployments
    ///         .restart_deployment(&"name".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn restart_deployment(
        &self,
        name: &str,
        options: Option<RequestOptions>,
    ) -> Result<ManagedDeploymentResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v1/workflows/deployments/{}/restart", name),
                None,
                None,
                options,
            )
            .await
    }

    /// Start Deployment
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
    ///         .workflows
    ///         .deployments
    ///         .start_deployment(&"name".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn start_deployment(
        &self,
        name: &str,
        options: Option<RequestOptions>,
    ) -> Result<ManagedDeploymentResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v1/workflows/deployments/{}/start", name),
                None,
                None,
                options,
            )
            .await
    }

    /// Stop Deployment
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
    ///         .workflows
    ///         .deployments
    ///         .stop_deployment(&"name".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn stop_deployment(
        &self,
        name: &str,
        options: Option<RequestOptions>,
    ) -> Result<ManagedDeploymentResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v1/workflows/deployments/{}/stop", name),
                None,
                None,
                options,
            )
            .await
    }

    /// List Deployment Workers
    ///
    /// # Arguments
    ///
    /// * `worker_status` - Filter by worker activity. active=only active, inactive=only inactive, None=no filter
    /// * `limit` - Maximum number of workers to return
    /// * `cursor` - Cursor from a previous response's `next_cursor`. Resend `worker_status` unchanged alongside it.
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
    ///         .workflows
    ///         .deployments
    ///         .list_deployment_workers(
    ///             &"name".to_string(),
    ///             &ListDeploymentWorkersQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list_deployment_workers(
        &self,
        name: &str,
        request: &ListDeploymentWorkersQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<DeploymentWorkerListResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v1/workflows/deployments/{}/workers", name),
                None,
                QueryBuilder::new()
                    .serialize("worker_status", request.worker_status.clone())
                    .int("limit", request.limit.clone())
                    .serialize("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }
}
