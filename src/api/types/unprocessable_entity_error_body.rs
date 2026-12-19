pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum UnprocessableEntityErrorBody {
    HttpValidationError(HttpValidationError),

    IndexRefusedResponse(IndexRefusedResponse),
}

impl UnprocessableEntityErrorBody {
    pub fn is_http_validation_error(&self) -> bool {
        matches!(self, Self::HttpValidationError(_))
    }

    pub fn is_index_refused_response(&self) -> bool {
        matches!(self, Self::IndexRefusedResponse(_))
    }

    pub fn as_http_validation_error(&self) -> Option<&HttpValidationError> {
        match self {
            Self::HttpValidationError(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_http_validation_error(self) -> Option<HttpValidationError> {
        match self {
            Self::HttpValidationError(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_index_refused_response(&self) -> Option<&IndexRefusedResponse> {
        match self {
            Self::IndexRefusedResponse(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_index_refused_response(self) -> Option<IndexRefusedResponse> {
        match self {
            Self::IndexRefusedResponse(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for UnprocessableEntityErrorBody {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HttpValidationError(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::IndexRefusedResponse(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
