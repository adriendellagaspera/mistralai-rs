pub use crate::prelude::*;

/// Which way a run evaluator metric improves. The main value's direction stays the evaluator's ``direction``.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct MetricDirectionSpec {
    pub direction: MetricDirectionSpecDirection,
    #[serde(default)]
    pub metric: String,
}

impl MetricDirectionSpec {
    pub fn builder() -> MetricDirectionSpecBuilder {
        <MetricDirectionSpecBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MetricDirectionSpecBuilder {
    direction: Option<MetricDirectionSpecDirection>,
    metric: Option<String>,
}

impl MetricDirectionSpecBuilder {
    pub fn direction(mut self, value: MetricDirectionSpecDirection) -> Self {
        self.direction = Some(value);
        self
    }

    pub fn metric(mut self, value: impl Into<String>) -> Self {
        self.metric = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`MetricDirectionSpec`].
    /// This method will fail if any of the following fields are not set:
    /// - [`direction`](MetricDirectionSpecBuilder::direction)
    /// - [`metric`](MetricDirectionSpecBuilder::metric)
    pub fn build(self) -> Result<MetricDirectionSpec, BuildError> {
        Ok(MetricDirectionSpec {
            direction: self
                .direction
                .ok_or_else(|| BuildError::missing_field("direction"))?,
            metric: self
                .metric
                .ok_or_else(|| BuildError::missing_field("metric"))?,
        })
    }
}
