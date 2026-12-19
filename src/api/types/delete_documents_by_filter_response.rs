pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeleteDocumentsByFilterResponse {
    /// Ids of the documents deleted by this request, at most 1000, sorted.
    #[serde(default)]
    pub deleted_document_ids: Vec<String>,
    /// Whether documents matching the filter remain past those this request deleted.
    #[serde(default)]
    pub has_more: bool,
    /// Number of documents matching the filter when the request ran, including those past the limit of documents deleted per request.
    #[serde(default)]
    pub matched: i64,
}

impl DeleteDocumentsByFilterResponse {
    pub fn builder() -> DeleteDocumentsByFilterResponseBuilder {
        <DeleteDocumentsByFilterResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeleteDocumentsByFilterResponseBuilder {
    deleted_document_ids: Option<Vec<String>>,
    has_more: Option<bool>,
    matched: Option<i64>,
}

impl DeleteDocumentsByFilterResponseBuilder {
    pub fn deleted_document_ids(mut self, value: Vec<String>) -> Self {
        self.deleted_document_ids = Some(value);
        self
    }

    pub fn has_more(mut self, value: bool) -> Self {
        self.has_more = Some(value);
        self
    }

    pub fn matched(mut self, value: i64) -> Self {
        self.matched = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DeleteDocumentsByFilterResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`deleted_document_ids`](DeleteDocumentsByFilterResponseBuilder::deleted_document_ids)
    /// - [`has_more`](DeleteDocumentsByFilterResponseBuilder::has_more)
    /// - [`matched`](DeleteDocumentsByFilterResponseBuilder::matched)
    pub fn build(self) -> Result<DeleteDocumentsByFilterResponse, BuildError> {
        Ok(DeleteDocumentsByFilterResponse {
            deleted_document_ids: self
                .deleted_document_ids
                .ok_or_else(|| BuildError::missing_field("deleted_document_ids"))?,
            has_more: self
                .has_more
                .ok_or_else(|| BuildError::missing_field("has_more"))?,
            matched: self
                .matched
                .ok_or_else(|| BuildError::missing_field("matched"))?,
        })
    }
}
