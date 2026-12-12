pub use crate::prelude::*;

/// How the UI renders an evaluator's numeric values (scores, score-scale statistics, goal thresholds).
///
/// Display only: stored values and computed statistics never change. ``percent`` reads the value as a
/// fraction (0.63 renders as 63%), ``integer`` rounds it, ``number`` renders ``decimals`` decimals.
/// ``unit`` is a free suffix ("s", "ms", "chars"), not allowed with ``percent`` (its ``%`` is the unit).
/// All fields unset = the default rendering.
///
/// ``metric`` (run evaluators only) names the run evaluator metric this format applies to. Without it, the
/// spec formats the main value and is the default format of every metric.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DisplaySpec {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decimals: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<DisplayFormat>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metric: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}

impl DisplaySpec {
    pub fn builder() -> DisplaySpecBuilder {
        <DisplaySpecBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DisplaySpecBuilder {
    decimals: Option<i64>,
    format: Option<DisplayFormat>,
    metric: Option<String>,
    unit: Option<String>,
}

impl DisplaySpecBuilder {
    pub fn decimals(mut self, value: i64) -> Self {
        self.decimals = Some(value);
        self
    }

    pub fn format(mut self, value: DisplayFormat) -> Self {
        self.format = Some(value);
        self
    }

    pub fn metric(mut self, value: impl Into<String>) -> Self {
        self.metric = Some(value.into());
        self
    }

    pub fn unit(mut self, value: impl Into<String>) -> Self {
        self.unit = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DisplaySpec`].
    pub fn build(self) -> Result<DisplaySpec, BuildError> {
        Ok(DisplaySpec {
            decimals: self.decimals,
            format: self.format,
            metric: self.metric,
            unit: self.unit,
        })
    }
}
