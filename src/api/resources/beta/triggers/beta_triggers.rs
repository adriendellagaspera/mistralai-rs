use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct TriggersClient {
    pub http_client: HttpClient,
}

impl TriggersClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// List Triggers
    ///
    /// # Arguments
    ///
    /// * `handler` - Filter by handler type
    /// * `primitive_id` - Filter by primitive ID (workflow, agent, or app)
    /// * `event_source_id` - Filter by event source ID (webhook id)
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
    ///         .triggers
    ///         .list(
    ///             &BetaTriggersListQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list(
        &self,
        request: &BetaTriggersListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<Vec<Trigger>, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v1/triggers",
                None,
                QueryBuilder::new()
                    .serialize("handler", request.handler.clone())
                    .serialize("primitive_id", request.primitive_id.clone())
                    .serialize("event_source_id", request.event_source_id.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Create Trigger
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
    ///         .triggers
    ///         .create(
    ///             &CreateTrigger {
    ///                 action: CreateTriggerAction {
    ///                     primitive_id: "primitive_id".to_string(),
    ///                     r#type: TriggerActionType::StartWorkflow,
    ///                 },
    ///                 event_source_id: "event_source_id".to_string(),
    ///                 handler: TriggerHandler::Workflows,
    ///                 owner_type: TriggersOwnerType::Workspace,
    ///                 title: "title".to_string(),
    ///                 description: None,
    ///                 filters: None,
    ///                 metadata: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create(
        &self,
        request: &CreateTrigger,
        options: Option<RequestOptions>,
    ) -> Result<Trigger, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v1/triggers",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Get Trigger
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
    ///         .triggers
    ///         .get(&"trigger_id".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get(
        &self,
        trigger_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Trigger, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v1/triggers/{}", trigger_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Delete Trigger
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
    ///         .triggers
    ///         .delete(&"trigger_id".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete(
        &self,
        trigger_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<(), ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("v1/triggers/{}", trigger_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Activate a trigger, whether a user deactivated it or it was deactivated after repeated failures. Creator only.
    ///
    /// Its runs act as its creator, so only the creator restarts them.
    /// A deactivated scheduled trigger is scheduled again from now: runs missed while it was deactivated don't run. An
    /// active trigger is returned unchanged.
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
    ///         .triggers
    ///         .activate(&"trigger_id".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn activate(
        &self,
        trigger_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Trigger, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v1/triggers/{}/activate", trigger_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Deactivate a trigger: its events don't run its action, and its schedule doesn't run, until it is activated again.
    ///
    /// Any workspace member who sees the trigger may deactivate it. A trigger already deactivated is returned unchanged,
    /// including one deactivated after repeated failures.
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
    ///         .triggers
    ///         .deactivate(&"trigger_id".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn deactivate(
        &self,
        trigger_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Trigger, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v1/triggers/{}/deactivate", trigger_id),
                None,
                None,
                options,
            )
            .await
    }

    /// List Trigger Events
    ///
    /// # Arguments
    ///
    /// * `limit` - Maximum number of events to return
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
    ///         .triggers
    ///         .list_events(
    ///             &"trigger_id".to_string(),
    ///             &ListEventsQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list_events(
        &self,
        trigger_id: &str,
        request: &ListEventsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TriggerEventList, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v1/triggers/{}/events", trigger_id),
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }
}
