pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum NotFoundErrorBody {
    DocumentNotFoundResponse(DocumentNotFoundResponse),

    IndexNotFoundResponse(IndexNotFoundResponse),
}

impl NotFoundErrorBody {
    pub fn is_document_not_found_response(&self) -> bool {
        matches!(self, Self::DocumentNotFoundResponse(_))
    }

    pub fn is_index_not_found_response(&self) -> bool {
        matches!(self, Self::IndexNotFoundResponse(_))
    }

    pub fn as_document_not_found_response(&self) -> Option<&DocumentNotFoundResponse> {
        match self {
            Self::DocumentNotFoundResponse(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_document_not_found_response(self) -> Option<DocumentNotFoundResponse> {
        match self {
            Self::DocumentNotFoundResponse(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_index_not_found_response(&self) -> Option<&IndexNotFoundResponse> {
        match self {
            Self::IndexNotFoundResponse(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_index_not_found_response(self) -> Option<IndexNotFoundResponse> {
        match self {
            Self::IndexNotFoundResponse(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for NotFoundErrorBody {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DocumentNotFoundResponse(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::IndexNotFoundResponse(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
