pub use crate::prelude::*;

/// Query parameters for list_records
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListRecordsQueryRequest {
    /// Only the records of this split: those whose label at `split_path` equals it, as text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub split: Option<String>,
    /// Where the split label is read in each record: `payload` or `properties`, then the nested keys, separated by dots. Only used with `split`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub split_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
}

impl ListRecordsQueryRequest {
    pub fn builder() -> ListRecordsQueryRequestBuilder {
        <ListRecordsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListRecordsQueryRequestBuilder {
    split: Option<String>,
    split_path: Option<String>,
    page_size: Option<i64>,
    page: Option<i64>,
}

impl ListRecordsQueryRequestBuilder {
    pub fn split(mut self, value: impl Into<String>) -> Self {
        self.split = Some(value.into());
        self
    }

    pub fn split_path(mut self, value: impl Into<String>) -> Self {
        self.split_path = Some(value.into());
        self
    }

    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }

    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListRecordsQueryRequest`].
    pub fn build(self) -> Result<ListRecordsQueryRequest, BuildError> {
        Ok(ListRecordsQueryRequest {
            split: self.split,
            split_path: self.split_path,
            page_size: self.page_size,
            page: self.page,
        })
    }
}
