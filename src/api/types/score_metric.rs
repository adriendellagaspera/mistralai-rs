pub use crate::prelude::*;

/// One named number of a run evaluator score. Stored and sent as an ordered list (JSONB keeps no key order).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ScoreMetric {
    #[serde(default)]
    pub name: String,
    pub value: ScoreMetricValue,
}

impl ScoreMetric {
    pub fn builder() -> ScoreMetricBuilder {
        <ScoreMetricBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScoreMetricBuilder {
    name: Option<String>,
    value: Option<ScoreMetricValue>,
}

impl ScoreMetricBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn value(mut self, value: ScoreMetricValue) -> Self {
        self.value = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScoreMetric`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](ScoreMetricBuilder::name)
    /// - [`value`](ScoreMetricBuilder::value)
    pub fn build(self) -> Result<ScoreMetric, BuildError> {
        Ok(ScoreMetric {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            value: self
                .value
                .ok_or_else(|| BuildError::missing_field("value"))?,
        })
    }
}
