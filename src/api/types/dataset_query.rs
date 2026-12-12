pub use crate::prelude::*;

/// The part of its dataset a run evaluated: a `split`, a range (`offset`, `limit`), both (a range
/// within the split), or a list of `record_ids`.
///
/// Null on a run that covers the whole dataset, or that has no dataset.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DatasetQuery {
    /// Range or split selection: records in the dataset when the run started. Set by the server.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dataset_record_count: Option<i64>,
    /// Range selection: most records selected from `offset`. Null means up to the end of the dataset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Range selection: index of the first record, in the order the dataset lists its records (within the split when there is one).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
    /// Record selection: the dataset records the run evaluated, in the order it evaluated them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_ids: Option<Vec<String>>,
    /// Split selection: the records whose label at `split.path` equals `split.key`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub split: Option<DatasetQuerySplit>,
}

impl DatasetQuery {
    pub fn builder() -> DatasetQueryBuilder {
        <DatasetQueryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DatasetQueryBuilder {
    dataset_record_count: Option<i64>,
    limit: Option<i64>,
    offset: Option<i64>,
    record_ids: Option<Vec<String>>,
    split: Option<DatasetQuerySplit>,
}

impl DatasetQueryBuilder {
    pub fn dataset_record_count(mut self, value: i64) -> Self {
        self.dataset_record_count = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn offset(mut self, value: i64) -> Self {
        self.offset = Some(value);
        self
    }

    pub fn record_ids(mut self, value: Vec<String>) -> Self {
        self.record_ids = Some(value);
        self
    }

    pub fn split(mut self, value: DatasetQuerySplit) -> Self {
        self.split = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DatasetQuery`].
    pub fn build(self) -> Result<DatasetQuery, BuildError> {
        Ok(DatasetQuery {
            dataset_record_count: self.dataset_record_count,
            limit: self.limit,
            offset: self.offset,
            record_ids: self.record_ids,
            split: self.split,
        })
    }
}
