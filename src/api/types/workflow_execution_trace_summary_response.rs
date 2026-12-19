pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WorkflowExecutionTraceSummaryResponse {
    /// The name of the deployment that ran this execution
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deployment_name: Option<String>,
    /// The end time of the workflow execution, if available
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub end_time: Option<DateTime<FixedOffset>>,
    /// Why the execution stopped, when the API can tell. Today only WF_1116: Billing's spend check terminated its latest run before any worker ran it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ExecutionError>,
    /// The ID of the workflow execution
    #[serde(default)]
    pub execution_id: String,
    /// The parent execution ID of the workflow execution
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_execution_id: Option<String>,
    /// The result of the workflow execution, if available
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
    /// The root execution ID of the workflow execution
    #[serde(default)]
    pub root_execution_id: String,
    /// The unique run identifier (database UUID)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_id: Option<String>,
    /// The execution's search keys (metadata), if requested via include_search_keys.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_keys: Option<HashMap<String, Option<String>>>,
    /// The root span of the trace
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span_tree: Option<WorkflowExecutionTraceSummarySpan>,
    /// The start time of the workflow execution
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub start_time: DateTime<FixedOffset>,
    /// The status of the workflow execution
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<WorkflowExecutionStatus>,
    /// The total duration of the trace in milliseconds
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_duration_ms: Option<i64>,
    /// The ID of the user who triggered the execution
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    /// The ID of the workflow
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workflow_id: Option<String>,
    /// The name of the workflow
    #[serde(default)]
    pub workflow_name: String,
}

impl WorkflowExecutionTraceSummaryResponse {
    pub fn builder() -> WorkflowExecutionTraceSummaryResponseBuilder {
        <WorkflowExecutionTraceSummaryResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WorkflowExecutionTraceSummaryResponseBuilder {
    deployment_name: Option<String>,
    end_time: Option<DateTime<FixedOffset>>,
    error: Option<ExecutionError>,
    execution_id: Option<String>,
    parent_execution_id: Option<String>,
    result: Option<serde_json::Value>,
    root_execution_id: Option<String>,
    run_id: Option<String>,
    search_keys: Option<HashMap<String, Option<String>>>,
    span_tree: Option<WorkflowExecutionTraceSummarySpan>,
    start_time: Option<DateTime<FixedOffset>>,
    status: Option<WorkflowExecutionStatus>,
    total_duration_ms: Option<i64>,
    user_id: Option<String>,
    workflow_id: Option<String>,
    workflow_name: Option<String>,
}

impl WorkflowExecutionTraceSummaryResponseBuilder {
    pub fn deployment_name(mut self, value: impl Into<String>) -> Self {
        self.deployment_name = Some(value.into());
        self
    }

    pub fn end_time(mut self, value: DateTime<FixedOffset>) -> Self {
        self.end_time = Some(value);
        self
    }

    pub fn error(mut self, value: ExecutionError) -> Self {
        self.error = Some(value);
        self
    }

    pub fn execution_id(mut self, value: impl Into<String>) -> Self {
        self.execution_id = Some(value.into());
        self
    }

    pub fn parent_execution_id(mut self, value: impl Into<String>) -> Self {
        self.parent_execution_id = Some(value.into());
        self
    }

    pub fn result(mut self, value: serde_json::Value) -> Self {
        self.result = Some(value);
        self
    }

    pub fn root_execution_id(mut self, value: impl Into<String>) -> Self {
        self.root_execution_id = Some(value.into());
        self
    }

    pub fn run_id(mut self, value: impl Into<String>) -> Self {
        self.run_id = Some(value.into());
        self
    }

    pub fn search_keys(mut self, value: HashMap<String, Option<String>>) -> Self {
        self.search_keys = Some(value);
        self
    }

    pub fn span_tree(mut self, value: WorkflowExecutionTraceSummarySpan) -> Self {
        self.span_tree = Some(value);
        self
    }

    pub fn start_time(mut self, value: DateTime<FixedOffset>) -> Self {
        self.start_time = Some(value);
        self
    }

    pub fn status(mut self, value: WorkflowExecutionStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn total_duration_ms(mut self, value: i64) -> Self {
        self.total_duration_ms = Some(value);
        self
    }

    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    pub fn workflow_id(mut self, value: impl Into<String>) -> Self {
        self.workflow_id = Some(value.into());
        self
    }

    pub fn workflow_name(mut self, value: impl Into<String>) -> Self {
        self.workflow_name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WorkflowExecutionTraceSummaryResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`execution_id`](WorkflowExecutionTraceSummaryResponseBuilder::execution_id)
    /// - [`root_execution_id`](WorkflowExecutionTraceSummaryResponseBuilder::root_execution_id)
    /// - [`start_time`](WorkflowExecutionTraceSummaryResponseBuilder::start_time)
    /// - [`workflow_name`](WorkflowExecutionTraceSummaryResponseBuilder::workflow_name)
    pub fn build(self) -> Result<WorkflowExecutionTraceSummaryResponse, BuildError> {
        Ok(WorkflowExecutionTraceSummaryResponse {
            deployment_name: self.deployment_name,
            end_time: self.end_time,
            error: self.error,
            execution_id: self
                .execution_id
                .ok_or_else(|| BuildError::missing_field("execution_id"))?,
            parent_execution_id: self.parent_execution_id,
            result: self.result,
            root_execution_id: self
                .root_execution_id
                .ok_or_else(|| BuildError::missing_field("root_execution_id"))?,
            run_id: self.run_id,
            search_keys: self.search_keys,
            span_tree: self.span_tree,
            start_time: self
                .start_time
                .ok_or_else(|| BuildError::missing_field("start_time"))?,
            status: self.status,
            total_duration_ms: self.total_duration_ms,
            user_id: self.user_id,
            workflow_id: self.workflow_id,
            workflow_name: self
                .workflow_name
                .ok_or_else(|| BuildError::missing_field("workflow_name"))?,
        })
    }
}
