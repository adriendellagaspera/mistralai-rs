pub use crate::prelude::*;

/// A scalar numeric reduction (``avg``/``sum``/``min``/``max``/``std``/``count``).
///
/// ``weight_key`` (``avg`` only) turns the mean into a weighted mean, ``sum(w * x) / sum(w)``, where
/// each score's weight ``w`` is read from its ``metadata`` under that key. Scores whose weight is
/// missing, non-numeric or negative are left out of that statistic.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SimpleNumericStatisticSpec {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goal: Option<GoalSpec>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weight_key: Option<String>,
}

impl SimpleNumericStatisticSpec {
    pub fn builder() -> SimpleNumericStatisticSpecBuilder {
        <SimpleNumericStatisticSpecBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SimpleNumericStatisticSpecBuilder {
    goal: Option<GoalSpec>,
    weight_key: Option<String>,
}

impl SimpleNumericStatisticSpecBuilder {
    pub fn goal(mut self, value: GoalSpec) -> Self {
        self.goal = Some(value);
        self
    }

    pub fn weight_key(mut self, value: impl Into<String>) -> Self {
        self.weight_key = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SimpleNumericStatisticSpec`].
    pub fn build(self) -> Result<SimpleNumericStatisticSpec, BuildError> {
        Ok(SimpleNumericStatisticSpec {
            goal: self.goal,
            weight_key: self.weight_key,
        })
    }
}
