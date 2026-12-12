pub use crate::prelude::*;

/// The split a run evaluated: the records whose label at `path` equals `key`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DatasetQuerySplit {
    /// The split the selected records carry as their label, e.g. `test`.
    #[serde(default)]
    pub key: String,
    /// Where the label is read in each record: `payload` or `properties`, then the nested keys.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Records in the split when the run started. Set by the server.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub record_count: Option<i64>,
}

impl DatasetQuerySplit {
    pub fn builder() -> DatasetQuerySplitBuilder {
        <DatasetQuerySplitBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DatasetQuerySplitBuilder {
    key: Option<String>,
    path: Option<String>,
    record_count: Option<i64>,
}

impl DatasetQuerySplitBuilder {
    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    pub fn record_count(mut self, value: i64) -> Self {
        self.record_count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DatasetQuerySplit`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key`](DatasetQuerySplitBuilder::key)
    pub fn build(self) -> Result<DatasetQuerySplit, BuildError> {
        Ok(DatasetQuerySplit {
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            path: self.path,
            record_count: self.record_count,
        })
    }
}
