pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EvaluationRunV2WithRefsResponse {
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    #[serde(default)]
    pub creator_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creator_type: Option<PrincipalType>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dataset_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dataset_query: Option<DatasetQuery>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub deleted_at: Option<DateTime<FixedOffset>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evaluation: Option<RunEvaluationSummary>,
    #[serde(default)]
    pub evaluation_id: String,
    #[serde(default)]
    pub evaluators: Vec<EvaluatorV2>,
    /// Records whose task or at least one score failed, out of `record_count`. Failed tasks and scores are left out of `statistics`, `goal_results` and `passed`. Null for runs created before this counter existed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failed_record_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goal_results: Option<HashMap<String, GoalResult>>,
    #[serde(default)]
    pub id: String,
    #[serde(rename = "metadata_")]
    #[serde(default)]
    pub metadata: HashMap<String, JsonValue>,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub num_generations: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub optimization: Option<RunOptimizationRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub passed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project: Option<RunProjectSummary>,
    /// Records whose results were uploaded so far, failed or not. Null for runs created before this counter existed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_evaluators: Option<Vec<EvaluatorV2>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_info: Option<HashMap<String, Option<JsonValue>>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_scores: Option<HashMap<String, EvaluationRunRunScoreV2>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statistics: Option<HashMap<String, EvaluatorStatistics>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system: Option<SystemV2>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub updated_at: DateTime<FixedOffset>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workspace_id: Option<String>,
}

impl EvaluationRunV2WithRefsResponse {
    pub fn builder() -> EvaluationRunV2WithRefsResponseBuilder {
        <EvaluationRunV2WithRefsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EvaluationRunV2WithRefsResponseBuilder {
    created_at: Option<DateTime<FixedOffset>>,
    creator_id: Option<String>,
    creator_type: Option<PrincipalType>,
    dataset_id: Option<String>,
    dataset_query: Option<DatasetQuery>,
    deleted_at: Option<DateTime<FixedOffset>>,
    description: Option<String>,
    evaluation: Option<RunEvaluationSummary>,
    evaluation_id: Option<String>,
    evaluators: Option<Vec<EvaluatorV2>>,
    failed_record_count: Option<i64>,
    goal_results: Option<HashMap<String, GoalResult>>,
    id: Option<String>,
    metadata: Option<HashMap<String, JsonValue>>,
    name: Option<String>,
    num_generations: Option<i64>,
    optimization: Option<RunOptimizationRef>,
    organization_id: Option<String>,
    passed: Option<bool>,
    project: Option<RunProjectSummary>,
    record_count: Option<i64>,
    run_evaluators: Option<Vec<EvaluatorV2>>,
    run_info: Option<HashMap<String, Option<JsonValue>>>,
    run_scores: Option<HashMap<String, EvaluationRunRunScoreV2>>,
    statistics: Option<HashMap<String, EvaluatorStatistics>>,
    status: Option<String>,
    system: Option<SystemV2>,
    tags: Option<Vec<String>>,
    updated_at: Option<DateTime<FixedOffset>>,
    workspace_id: Option<String>,
}

impl EvaluationRunV2WithRefsResponseBuilder {
    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn creator_id(mut self, value: impl Into<String>) -> Self {
        self.creator_id = Some(value.into());
        self
    }

    pub fn creator_type(mut self, value: PrincipalType) -> Self {
        self.creator_type = Some(value);
        self
    }

    pub fn dataset_id(mut self, value: impl Into<String>) -> Self {
        self.dataset_id = Some(value.into());
        self
    }

    pub fn dataset_query(mut self, value: DatasetQuery) -> Self {
        self.dataset_query = Some(value);
        self
    }

    pub fn deleted_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.deleted_at = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn evaluation(mut self, value: RunEvaluationSummary) -> Self {
        self.evaluation = Some(value);
        self
    }

    pub fn evaluation_id(mut self, value: impl Into<String>) -> Self {
        self.evaluation_id = Some(value.into());
        self
    }

    pub fn evaluators(mut self, value: Vec<EvaluatorV2>) -> Self {
        self.evaluators = Some(value);
        self
    }

    pub fn failed_record_count(mut self, value: i64) -> Self {
        self.failed_record_count = Some(value);
        self
    }

    pub fn goal_results(mut self, value: HashMap<String, GoalResult>) -> Self {
        self.goal_results = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn metadata(mut self, value: HashMap<String, JsonValue>) -> Self {
        self.metadata = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn num_generations(mut self, value: i64) -> Self {
        self.num_generations = Some(value);
        self
    }

    pub fn optimization(mut self, value: RunOptimizationRef) -> Self {
        self.optimization = Some(value);
        self
    }

    pub fn organization_id(mut self, value: impl Into<String>) -> Self {
        self.organization_id = Some(value.into());
        self
    }

    pub fn passed(mut self, value: bool) -> Self {
        self.passed = Some(value);
        self
    }

    pub fn project(mut self, value: RunProjectSummary) -> Self {
        self.project = Some(value);
        self
    }

    pub fn record_count(mut self, value: i64) -> Self {
        self.record_count = Some(value);
        self
    }

    pub fn run_evaluators(mut self, value: Vec<EvaluatorV2>) -> Self {
        self.run_evaluators = Some(value);
        self
    }

    pub fn run_info(mut self, value: HashMap<String, Option<JsonValue>>) -> Self {
        self.run_info = Some(value);
        self
    }

    pub fn run_scores(mut self, value: HashMap<String, EvaluationRunRunScoreV2>) -> Self {
        self.run_scores = Some(value);
        self
    }

    pub fn statistics(mut self, value: HashMap<String, EvaluatorStatistics>) -> Self {
        self.statistics = Some(value);
        self
    }

    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    pub fn system(mut self, value: SystemV2) -> Self {
        self.system = Some(value);
        self
    }

    pub fn tags(mut self, value: Vec<String>) -> Self {
        self.tags = Some(value);
        self
    }

    pub fn updated_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.updated_at = Some(value);
        self
    }

    pub fn workspace_id(mut self, value: impl Into<String>) -> Self {
        self.workspace_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`EvaluationRunV2WithRefsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`created_at`](EvaluationRunV2WithRefsResponseBuilder::created_at)
    /// - [`creator_id`](EvaluationRunV2WithRefsResponseBuilder::creator_id)
    /// - [`evaluation_id`](EvaluationRunV2WithRefsResponseBuilder::evaluation_id)
    /// - [`evaluators`](EvaluationRunV2WithRefsResponseBuilder::evaluators)
    /// - [`id`](EvaluationRunV2WithRefsResponseBuilder::id)
    /// - [`metadata`](EvaluationRunV2WithRefsResponseBuilder::metadata)
    /// - [`name`](EvaluationRunV2WithRefsResponseBuilder::name)
    /// - [`num_generations`](EvaluationRunV2WithRefsResponseBuilder::num_generations)
    /// - [`tags`](EvaluationRunV2WithRefsResponseBuilder::tags)
    /// - [`updated_at`](EvaluationRunV2WithRefsResponseBuilder::updated_at)
    pub fn build(self) -> Result<EvaluationRunV2WithRefsResponse, BuildError> {
        Ok(EvaluationRunV2WithRefsResponse {
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            creator_id: self
                .creator_id
                .ok_or_else(|| BuildError::missing_field("creator_id"))?,
            creator_type: self.creator_type,
            dataset_id: self.dataset_id,
            dataset_query: self.dataset_query,
            deleted_at: self.deleted_at,
            description: self.description,
            evaluation: self.evaluation,
            evaluation_id: self
                .evaluation_id
                .ok_or_else(|| BuildError::missing_field("evaluation_id"))?,
            evaluators: self
                .evaluators
                .ok_or_else(|| BuildError::missing_field("evaluators"))?,
            failed_record_count: self.failed_record_count,
            goal_results: self.goal_results,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            metadata: self
                .metadata
                .ok_or_else(|| BuildError::missing_field("metadata"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            num_generations: self
                .num_generations
                .ok_or_else(|| BuildError::missing_field("num_generations"))?,
            optimization: self.optimization,
            organization_id: self.organization_id,
            passed: self.passed,
            project: self.project,
            record_count: self.record_count,
            run_evaluators: self.run_evaluators,
            run_info: self.run_info,
            run_scores: self.run_scores,
            statistics: self.statistics,
            status: self.status,
            system: self.system,
            tags: self.tags.ok_or_else(|| BuildError::missing_field("tags"))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| BuildError::missing_field("updated_at"))?,
            workspace_id: self.workspace_id,
        })
    }
}
