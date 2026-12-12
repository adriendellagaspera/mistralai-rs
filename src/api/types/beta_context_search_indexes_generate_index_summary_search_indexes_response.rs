pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum GenerateIndexSummarySearchIndexesResponse {
    SummaryMetadata(SummaryMetadata),

    SummaryChunk(SummaryChunk),

    SummaryError(SummaryError),
}

impl GenerateIndexSummarySearchIndexesResponse {
    pub fn is_summary_metadata(&self) -> bool {
        matches!(self, Self::SummaryMetadata(_))
    }

    pub fn is_summary_chunk(&self) -> bool {
        matches!(self, Self::SummaryChunk(_))
    }

    pub fn is_summary_error(&self) -> bool {
        matches!(self, Self::SummaryError(_))
    }

    pub fn as_summary_metadata(&self) -> Option<&SummaryMetadata> {
        match self {
            Self::SummaryMetadata(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_summary_metadata(self) -> Option<SummaryMetadata> {
        match self {
            Self::SummaryMetadata(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_summary_chunk(&self) -> Option<&SummaryChunk> {
        match self {
            Self::SummaryChunk(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_summary_chunk(self) -> Option<SummaryChunk> {
        match self {
            Self::SummaryChunk(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_summary_error(&self) -> Option<&SummaryError> {
        match self {
            Self::SummaryError(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_summary_error(self) -> Option<SummaryError> {
        match self {
            Self::SummaryError(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for GenerateIndexSummarySearchIndexesResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SummaryMetadata(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::SummaryChunk(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::SummaryError(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
