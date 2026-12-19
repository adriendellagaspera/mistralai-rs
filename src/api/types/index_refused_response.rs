pub use crate::prelude::*;

/// The index refused the request; the detail says why.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct IndexRefusedResponse {
    pub detail: String,
}

impl IndexRefusedResponse {
    pub fn builder() -> IndexRefusedResponseBuilder {
        <IndexRefusedResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct IndexRefusedResponseBuilder {
    detail: Option<String>,
}

impl IndexRefusedResponseBuilder {
    pub fn detail(mut self, value: impl Into<String>) -> Self {
        self.detail = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`IndexRefusedResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`detail`](IndexRefusedResponseBuilder::detail)
    pub fn build(self) -> Result<IndexRefusedResponse, BuildError> {
        Ok(IndexRefusedResponse {
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
        })
    }
}
