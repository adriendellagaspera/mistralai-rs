pub use crate::prelude::*;

/// A run evaluator's score: a per-record score plus its metrics.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EvaluationScoreV2 {
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub deleted_at: Option<DateTime<FixedOffset>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default)]
    pub id: String,
    #[serde(rename = "metadata_")]
    #[serde(default)]
    pub metadata: HashMap<String, JsonValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metrics: Option<Vec<ScoreMetric>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rationale: Option<String>,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub updated_at: DateTime<FixedOffset>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<JsonValue>,
}

impl EvaluationScoreV2 {
    pub fn builder() -> EvaluationScoreV2Builder {
        <EvaluationScoreV2Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EvaluationScoreV2Builder {
    created_at: Option<DateTime<FixedOffset>>,
    deleted_at: Option<DateTime<FixedOffset>>,
    error: Option<String>,
    id: Option<String>,
    metadata: Option<HashMap<String, JsonValue>>,
    metrics: Option<Vec<ScoreMetric>>,
    rationale: Option<String>,
    status: Option<String>,
    updated_at: Option<DateTime<FixedOffset>>,
    value: Option<JsonValue>,
}

impl EvaluationScoreV2Builder {
    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn deleted_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.deleted_at = Some(value);
        self
    }

    pub fn error(mut self, value: impl Into<String>) -> Self {
        self.error = Some(value.into());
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

    pub fn metrics(mut self, value: Vec<ScoreMetric>) -> Self {
        self.metrics = Some(value);
        self
    }

    pub fn rationale(mut self, value: impl Into<String>) -> Self {
        self.rationale = Some(value.into());
        self
    }

    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    pub fn updated_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.updated_at = Some(value);
        self
    }

    pub fn value(mut self, value: JsonValue) -> Self {
        self.value = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EvaluationScoreV2`].
    /// This method will fail if any of the following fields are not set:
    /// - [`created_at`](EvaluationScoreV2Builder::created_at)
    /// - [`id`](EvaluationScoreV2Builder::id)
    /// - [`metadata`](EvaluationScoreV2Builder::metadata)
    /// - [`status`](EvaluationScoreV2Builder::status)
    /// - [`updated_at`](EvaluationScoreV2Builder::updated_at)
    pub fn build(self) -> Result<EvaluationScoreV2, BuildError> {
        Ok(EvaluationScoreV2 {
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            deleted_at: self.deleted_at,
            error: self.error,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            metadata: self
                .metadata
                .ok_or_else(|| BuildError::missing_field("metadata"))?,
            metrics: self.metrics,
            rationale: self.rationale,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| BuildError::missing_field("updated_at"))?,
            value: self.value,
        })
    }
}
