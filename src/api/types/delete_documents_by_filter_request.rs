pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DeleteDocumentsByFilterRequest {
    /// Documents with at least one chunk matching this filter are deleted, every chunk included. Every `and` and `or` in it must hold at least one condition.
    pub filter: DeleteDocumentsByFilterRequestFilter,
}

impl DeleteDocumentsByFilterRequest {
    pub fn builder() -> DeleteDocumentsByFilterRequestBuilder {
        <DeleteDocumentsByFilterRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeleteDocumentsByFilterRequestBuilder {
    filter: Option<DeleteDocumentsByFilterRequestFilter>,
}

impl DeleteDocumentsByFilterRequestBuilder {
    pub fn filter(mut self, value: DeleteDocumentsByFilterRequestFilter) -> Self {
        self.filter = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DeleteDocumentsByFilterRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`filter`](DeleteDocumentsByFilterRequestBuilder::filter)
    pub fn build(self) -> Result<DeleteDocumentsByFilterRequest, BuildError> {
        Ok(DeleteDocumentsByFilterRequest {
            filter: self
                .filter
                .ok_or_else(|| BuildError::missing_field("filter"))?,
        })
    }
}
