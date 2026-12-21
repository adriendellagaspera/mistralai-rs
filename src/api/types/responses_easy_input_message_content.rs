pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum ResponsesEasyInputMessageContent {
    String(String),

    ResponseContentPartList(Vec<ResponseContentPart>),
}

impl ResponsesEasyInputMessageContent {
    pub fn is_string(&self) -> bool {
        matches!(self, Self::String(_))
    }

    pub fn is_response_content_part_list(&self) -> bool {
        matches!(self, Self::ResponseContentPartList(_))
    }

    pub fn as_string(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_string(self) -> Option<String> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_response_content_part_list(&self) -> Option<&Vec<ResponseContentPart>> {
        match self {
            Self::ResponseContentPartList(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_response_content_part_list(self) -> Option<Vec<ResponseContentPart>> {
        match self {
            Self::ResponseContentPartList(value) => Some(value),
            _ => None,
        }
    }
}
