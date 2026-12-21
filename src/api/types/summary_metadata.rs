pub use crate::prelude::*;

/// Summary content. Expected to be the first value returned.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SummaryMetadata {
    pub status: IndexSummaryGenerationStatus,
    #[serde(default)]
    pub translated: bool,
}

impl SummaryMetadata {
    pub fn builder() -> SummaryMetadataBuilder {
        <SummaryMetadataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SummaryMetadataBuilder {
    status: Option<IndexSummaryGenerationStatus>,
    translated: Option<bool>,
}

impl SummaryMetadataBuilder {
    pub fn status(mut self, value: IndexSummaryGenerationStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn translated(mut self, value: bool) -> Self {
        self.translated = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SummaryMetadata`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](SummaryMetadataBuilder::status)
    /// - [`translated`](SummaryMetadataBuilder::translated)
    pub fn build(self) -> Result<SummaryMetadata, BuildError> {
        Ok(SummaryMetadata {
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            translated: self
                .translated
                .ok_or_else(|| BuildError::missing_field("translated"))?,
        })
    }
}
