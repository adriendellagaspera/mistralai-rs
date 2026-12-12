pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateDatasetRecordsResponse {
    /// The created records, in the request order.
    #[serde(default)]
    pub records: Vec<DatasetRecord>,
}

impl CreateDatasetRecordsResponse {
    pub fn builder() -> CreateDatasetRecordsResponseBuilder {
        <CreateDatasetRecordsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateDatasetRecordsResponseBuilder {
    records: Option<Vec<DatasetRecord>>,
}

impl CreateDatasetRecordsResponseBuilder {
    pub fn records(mut self, value: Vec<DatasetRecord>) -> Self {
        self.records = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateDatasetRecordsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`records`](CreateDatasetRecordsResponseBuilder::records)
    pub fn build(self) -> Result<CreateDatasetRecordsResponse, BuildError> {
        Ok(CreateDatasetRecordsResponse {
            records: self
                .records
                .ok_or_else(|| BuildError::missing_field("records"))?,
        })
    }
}
