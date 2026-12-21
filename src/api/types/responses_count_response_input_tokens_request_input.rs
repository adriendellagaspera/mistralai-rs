pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum CountResponseInputTokensRequestInput {
    String(String),

    TokenCountInputItemList(Vec<TokenCountInputItem>),
}

impl CountResponseInputTokensRequestInput {
    pub fn is_string(&self) -> bool {
        matches!(self, Self::String(_))
    }

    pub fn is_token_count_input_item_list(&self) -> bool {
        matches!(self, Self::TokenCountInputItemList(_))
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

    pub fn as_token_count_input_item_list(&self) -> Option<&Vec<TokenCountInputItem>> {
        match self {
            Self::TokenCountInputItemList(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_token_count_input_item_list(self) -> Option<Vec<TokenCountInputItem>> {
        match self {
            Self::TokenCountInputItemList(value) => Some(value),
            _ => None,
        }
    }
}
