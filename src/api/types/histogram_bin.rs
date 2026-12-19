pub use crate::prelude::*;

/// One bin of a numeric evaluator's score histogram: the scores from ``start`` up to ``end``.
///
/// A bin includes ``start`` and excludes ``end``, except the last bin, which includes ``end``. The
/// first and last bins also count the scores below and above the range.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct HistogramBin {
    #[serde(default)]
    pub count: i64,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub end: f64,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub start: f64,
}

impl HistogramBin {
    pub fn builder() -> HistogramBinBuilder {
        <HistogramBinBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct HistogramBinBuilder {
    count: Option<i64>,
    end: Option<f64>,
    start: Option<f64>,
}

impl HistogramBinBuilder {
    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    pub fn end(mut self, value: f64) -> Self {
        self.end = Some(value);
        self
    }

    pub fn start(mut self, value: f64) -> Self {
        self.start = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`HistogramBin`].
    /// This method will fail if any of the following fields are not set:
    /// - [`count`](HistogramBinBuilder::count)
    /// - [`end`](HistogramBinBuilder::end)
    /// - [`start`](HistogramBinBuilder::start)
    pub fn build(self) -> Result<HistogramBin, BuildError> {
        Ok(HistogramBin {
            count: self
                .count
                .ok_or_else(|| BuildError::missing_field("count"))?,
            end: self.end.ok_or_else(|| BuildError::missing_field("end"))?,
            start: self
                .start
                .ok_or_else(|| BuildError::missing_field("start"))?,
        })
    }
}
