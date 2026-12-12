pub use crate::prelude::*;

/// Query parameters for list
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BetaAdminAuditLogsListQueryRequest {
    /// Actor types to include in the audit log results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actor_type: Option<Vec<ActorType>>,
    /// Event types to include in the audit log results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_type: Option<Vec<AuditLogEventType>>,
    /// Target resource types to include in the audit log results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_type: Option<Vec<TargetType>>,
    /// Filter logs by the UUID of the user who performed the action.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actor_user_uuid: Option<String>,
    /// Filter logs by the service account recorded in actor_metadata.service_account_id. Logs from services that do not record it are not matched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actor_service_account_id: Option<String>,
    /// Filter logs by the ID of the API key that performed the action, whether a user or a service account used it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actor_api_key_id: Option<String>,
    /// Sort order for audit log entries.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<ListAuditLogsRequestSort>,
    /// Return audit log entries after this time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<DateTime<FixedOffset>>,
    /// Return audit log entries before this time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<DateTime<FixedOffset>>,
    /// Maximum number of results to return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

impl BetaAdminAuditLogsListQueryRequest {
    pub fn builder() -> BetaAdminAuditLogsListQueryRequestBuilder {
        <BetaAdminAuditLogsListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BetaAdminAuditLogsListQueryRequestBuilder {
    actor_type: Option<Vec<ActorType>>,
    event_type: Option<Vec<AuditLogEventType>>,
    target_type: Option<Vec<TargetType>>,
    actor_user_uuid: Option<String>,
    actor_service_account_id: Option<String>,
    actor_api_key_id: Option<String>,
    sort: Option<ListAuditLogsRequestSort>,
    after: Option<DateTime<FixedOffset>>,
    before: Option<DateTime<FixedOffset>>,
    limit: Option<i64>,
}

impl BetaAdminAuditLogsListQueryRequestBuilder {
    pub fn actor_type(mut self, value: Vec<ActorType>) -> Self {
        self.actor_type = Some(value);
        self
    }

    pub fn event_type(mut self, value: Vec<AuditLogEventType>) -> Self {
        self.event_type = Some(value);
        self
    }

    pub fn target_type(mut self, value: Vec<TargetType>) -> Self {
        self.target_type = Some(value);
        self
    }

    pub fn actor_user_uuid(mut self, value: impl Into<String>) -> Self {
        self.actor_user_uuid = Some(value.into());
        self
    }

    pub fn actor_service_account_id(mut self, value: impl Into<String>) -> Self {
        self.actor_service_account_id = Some(value.into());
        self
    }

    pub fn actor_api_key_id(mut self, value: impl Into<String>) -> Self {
        self.actor_api_key_id = Some(value.into());
        self
    }

    pub fn sort(mut self, value: ListAuditLogsRequestSort) -> Self {
        self.sort = Some(value);
        self
    }

    pub fn after(mut self, value: DateTime<FixedOffset>) -> Self {
        self.after = Some(value);
        self
    }

    pub fn before(mut self, value: DateTime<FixedOffset>) -> Self {
        self.before = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BetaAdminAuditLogsListQueryRequest`].
    pub fn build(self) -> Result<BetaAdminAuditLogsListQueryRequest, BuildError> {
        Ok(BetaAdminAuditLogsListQueryRequest {
            actor_type: self.actor_type,
            event_type: self.event_type,
            target_type: self.target_type,
            actor_user_uuid: self.actor_user_uuid,
            actor_service_account_id: self.actor_service_account_id,
            actor_api_key_id: self.actor_api_key_id,
            sort: self.sort,
            after: self.after,
            before: self.before,
            limit: self.limit,
        })
    }
}
