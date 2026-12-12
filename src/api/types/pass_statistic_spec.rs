pub use crate::prelude::*;

/// A pass statistic over the generations of each output record (``pass_at`` = pass@k,
/// ``pass_k`` = pass^k).
///
/// A pass statistic counts GENERATIONS, not scores (the recompute path carries each score's
/// ``output_record_id`` and its generation id). A generation scored several times
/// (``num_scores > 1``) takes the mean of its successful numeric scores and passes when that mean is
/// ``>= threshold``. With ``n`` generations that have a successful score and ``c`` passing ones on
/// one record, ``pass_at`` contributes ``1 - C(n-c, k)/C(n, k)`` and ``pass_k`` contributes
/// ``C(c, k)/C(n, k)`` (the unbiased Codex / tau-bench estimators; with ``n = k`` they reduce to
/// "any passed" / "all passed"). Records with ``n &lt; k`` are excluded, so a record with an errored
/// generation (no successful score) drops out when ``k = num_generations``. The value is the mean
/// over the included records, with ``sample_count`` = their number (``None`` when none).
///
/// ``k`` must be an explicit integer >= 1: the SDKs resolve ``k=None`` (the run's
/// ``num_generations``) before the declaration reaches the backend.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PassStatisticSpec {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goal: Option<GoalSpec>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub k: Option<i64>,
    pub threshold: PassStatisticSpecThreshold,
}

impl PassStatisticSpec {
    pub fn builder() -> PassStatisticSpecBuilder {
        <PassStatisticSpecBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PassStatisticSpecBuilder {
    goal: Option<GoalSpec>,
    k: Option<i64>,
    threshold: Option<PassStatisticSpecThreshold>,
}

impl PassStatisticSpecBuilder {
    pub fn goal(mut self, value: GoalSpec) -> Self {
        self.goal = Some(value);
        self
    }

    pub fn k(mut self, value: i64) -> Self {
        self.k = Some(value);
        self
    }

    pub fn threshold(mut self, value: PassStatisticSpecThreshold) -> Self {
        self.threshold = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PassStatisticSpec`].
    /// This method will fail if any of the following fields are not set:
    /// - [`threshold`](PassStatisticSpecBuilder::threshold)
    pub fn build(self) -> Result<PassStatisticSpec, BuildError> {
        Ok(PassStatisticSpec {
            goal: self.goal,
            k: self.k,
            threshold: self
                .threshold
                .ok_or_else(|| BuildError::missing_field("threshold"))?,
        })
    }
}
