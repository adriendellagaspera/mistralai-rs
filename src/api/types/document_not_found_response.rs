pub use crate::prelude::*;

/// The index holds no document with this id.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DocumentNotFoundResponse {
    #[serde(default)]
    pub document_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<DocumentNotFoundResponseType>,
}

impl DocumentNotFoundResponse {
    pub fn builder() -> DocumentNotFoundResponseBuilder {
        <DocumentNotFoundResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DocumentNotFoundResponseBuilder {
    document_id: Option<String>,
    r#type: Option<DocumentNotFoundResponseType>,
}

impl DocumentNotFoundResponseBuilder {
    pub fn document_id(mut self, value: impl Into<String>) -> Self {
        self.document_id = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: DocumentNotFoundResponseType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DocumentNotFoundResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`document_id`](DocumentNotFoundResponseBuilder::document_id)
    pub fn build(self) -> Result<DocumentNotFoundResponse, BuildError> {
        Ok(DocumentNotFoundResponse {
            document_id: self
                .document_id
                .ok_or_else(|| BuildError::missing_field("document_id"))?,
            r#type: self.r#type,
        })
    }
}
