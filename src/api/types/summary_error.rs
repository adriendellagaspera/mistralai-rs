pub use crate::prelude::*;

/// If an error is encountered while streaming responses this is returned.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct SummaryError {
    pub error: String,
}

impl SummaryError {
    pub fn builder() -> SummaryErrorBuilder {
        <SummaryErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SummaryErrorBuilder {
    error: Option<String>,
}

impl SummaryErrorBuilder {
    pub fn error(mut self, value: impl Into<String>) -> Self {
        self.error = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SummaryError`].
    /// This method will fail if any of the following fields are not set:
    /// - [`error`](SummaryErrorBuilder::error)
    pub fn build(self) -> Result<SummaryError, BuildError> {
        Ok(SummaryError {
            error: self
                .error
                .ok_or_else(|| BuildError::missing_field("error"))?,
        })
    }
}
