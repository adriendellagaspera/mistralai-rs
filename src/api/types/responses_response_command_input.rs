pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum ResponseCommandInput {
    String(String),

    ResponseInputItemList(Vec<ResponseInputItem>),
}

impl ResponseCommandInput {
    pub fn is_string(&self) -> bool {
        matches!(self, Self::String(_))
    }

    pub fn is_response_input_item_list(&self) -> bool {
        matches!(self, Self::ResponseInputItemList(_))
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

    pub fn as_response_input_item_list(&self) -> Option<&Vec<ResponseInputItem>> {
        match self {
            Self::ResponseInputItemList(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_response_input_item_list(self) -> Option<Vec<ResponseInputItem>> {
        match self {
            Self::ResponseInputItemList(value) => Some(value),
            _ => None,
        }
    }
}
