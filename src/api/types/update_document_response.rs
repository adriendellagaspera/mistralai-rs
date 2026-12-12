pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateDocumentResponse {
    #[serde(default)]
    pub chunk_count: i64,
    #[serde(default)]
    pub document_id: String,
}

impl UpdateDocumentResponse {
    pub fn builder() -> UpdateDocumentResponseBuilder {
        <UpdateDocumentResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateDocumentResponseBuilder {
    chunk_count: Option<i64>,
    document_id: Option<String>,
}

impl UpdateDocumentResponseBuilder {
    pub fn chunk_count(mut self, value: i64) -> Self {
        self.chunk_count = Some(value);
        self
    }

    pub fn document_id(mut self, value: impl Into<String>) -> Self {
        self.document_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateDocumentResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`chunk_count`](UpdateDocumentResponseBuilder::chunk_count)
    /// - [`document_id`](UpdateDocumentResponseBuilder::document_id)
    pub fn build(self) -> Result<UpdateDocumentResponse, BuildError> {
        Ok(UpdateDocumentResponse {
            chunk_count: self
                .chunk_count
                .ok_or_else(|| BuildError::missing_field("chunk_count"))?,
            document_id: self
                .document_id
                .ok_or_else(|| BuildError::missing_field("document_id"))?,
        })
    }
}
