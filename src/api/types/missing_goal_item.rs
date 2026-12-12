pub use crate::prelude::*;

/// A goal that fails with no number to show: a run evaluator goal on a metric the scorer did not return,
/// or a goal whose statistic has no value and whose coverage is below its ``min_coverage``.
///
/// Kept out of ``results`` so ``GoalResultItem.actual`` stays a number for clients that require one.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MissingGoalItem {
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub metric: String,
    #[serde(default)]
    pub operator: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_max: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_min: Option<f64>,
}

impl MissingGoalItem {
    pub fn builder() -> MissingGoalItemBuilder {
        <MissingGoalItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MissingGoalItemBuilder {
    message: Option<String>,
    metric: Option<String>,
    operator: Option<String>,
    target: Option<f64>,
    target_max: Option<f64>,
    target_min: Option<f64>,
}

impl MissingGoalItemBuilder {
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn metric(mut self, value: impl Into<String>) -> Self {
        self.metric = Some(value.into());
        self
    }

    pub fn operator(mut self, value: impl Into<String>) -> Self {
        self.operator = Some(value.into());
        self
    }

    pub fn target(mut self, value: f64) -> Self {
        self.target = Some(value);
        self
    }

    pub fn target_max(mut self, value: f64) -> Self {
        self.target_max = Some(value);
        self
    }

    pub fn target_min(mut self, value: f64) -> Self {
        self.target_min = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MissingGoalItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`message`](MissingGoalItemBuilder::message)
    /// - [`metric`](MissingGoalItemBuilder::metric)
    /// - [`operator`](MissingGoalItemBuilder::operator)
    pub fn build(self) -> Result<MissingGoalItem, BuildError> {
        Ok(MissingGoalItem {
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
            metric: self
                .metric
                .ok_or_else(|| BuildError::missing_field("metric"))?,
            operator: self
                .operator
                .ok_or_else(|| BuildError::missing_field("operator"))?,
            target: self.target,
            target_max: self.target_max,
            target_min: self.target_min,
        })
    }
}
