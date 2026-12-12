pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateDatasetRecordsRequest {
    /// Records to add. They are created together: if one is invalid, none is created.
    #[serde(default)]
    pub records: Vec<CreateDatasetRecordsItem>,
}

impl CreateDatasetRecordsRequest {
    pub fn builder() -> CreateDatasetRecordsRequestBuilder {
        <CreateDatasetRecordsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateDatasetRecordsRequestBuilder {
    records: Option<Vec<CreateDatasetRecordsItem>>,
}

impl CreateDatasetRecordsRequestBuilder {
    pub fn records(mut self, value: Vec<CreateDatasetRecordsItem>) -> Self {
        self.records = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateDatasetRecordsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`records`](CreateDatasetRecordsRequestBuilder::records)
    pub fn build(self) -> Result<CreateDatasetRecordsRequest, BuildError> {
        Ok(CreateDatasetRecordsRequest {
            records: self
                .records
                .ok_or_else(|| BuildError::missing_field("records"))?,
        })
    }
}
