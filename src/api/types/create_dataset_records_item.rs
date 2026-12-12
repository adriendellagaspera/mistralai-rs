pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateDatasetRecordsItem {
    /// Optional client-generated record ID, to retry safely: a record with this ID that already exists in the dataset is returned as is instead of being created again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default)]
    pub payload: DatasetRecordPayload,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub properties: Option<HashMap<String, serde_json::Value>>,
    /// Caller-declared channel that initiated record creation. This value does not certify that the payload is an unmodified copy of its source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<CreateDatasetRecordsItemSource>,
}

impl CreateDatasetRecordsItem {
    pub fn builder() -> CreateDatasetRecordsItemBuilder {
        <CreateDatasetRecordsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateDatasetRecordsItemBuilder {
    id: Option<String>,
    payload: Option<DatasetRecordPayload>,
    properties: Option<HashMap<String, serde_json::Value>>,
    source: Option<CreateDatasetRecordsItemSource>,
}

impl CreateDatasetRecordsItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn payload(mut self, value: DatasetRecordPayload) -> Self {
        self.payload = Some(value);
        self
    }

    pub fn properties(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.properties = Some(value);
        self
    }

    pub fn source(mut self, value: CreateDatasetRecordsItemSource) -> Self {
        self.source = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateDatasetRecordsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`payload`](CreateDatasetRecordsItemBuilder::payload)
    pub fn build(self) -> Result<CreateDatasetRecordsItem, BuildError> {
        Ok(CreateDatasetRecordsItem {
            id: self.id,
            payload: self
                .payload
                .ok_or_else(|| BuildError::missing_field("payload"))?,
            properties: self.properties,
            source: self.source,
        })
    }
}
