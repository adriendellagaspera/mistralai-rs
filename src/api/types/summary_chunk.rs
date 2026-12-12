pub use crate::prelude::*;

/// Regular content.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct SummaryChunk {
    pub content: String,
}

impl SummaryChunk {
    pub fn builder() -> SummaryChunkBuilder {
        <SummaryChunkBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SummaryChunkBuilder {
    content: Option<String>,
}

impl SummaryChunkBuilder {
    pub fn content(mut self, value: impl Into<String>) -> Self {
        self.content = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SummaryChunk`].
    /// This method will fail if any of the following fields are not set:
    /// - [`content`](SummaryChunkBuilder::content)
    pub fn build(self) -> Result<SummaryChunk, BuildError> {
        Ok(SummaryChunk {
            content: self
                .content
                .ok_or_else(|| BuildError::missing_field("content"))?,
        })
    }
}
