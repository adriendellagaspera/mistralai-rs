pub use crate::prelude::*;

/// The index does not exist, or the caller may not see it.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct IndexNotFoundResponse {
    pub detail: String,
}

impl IndexNotFoundResponse {
    pub fn builder() -> IndexNotFoundResponseBuilder {
        <IndexNotFoundResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct IndexNotFoundResponseBuilder {
    detail: Option<String>,
}

impl IndexNotFoundResponseBuilder {
    pub fn detail(mut self, value: impl Into<String>) -> Self {
        self.detail = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`IndexNotFoundResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](IndexNotFoundResponseBuilder::detail)
    pub fn build(self) -> Result<IndexNotFoundResponse, BuildError> {
        Ok(IndexNotFoundResponse {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
        })
    }
}
