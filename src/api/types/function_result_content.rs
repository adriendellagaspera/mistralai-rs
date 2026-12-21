pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum FunctionResultContent {
    String(String),

    FunctionResultPartList(Vec<FunctionResultPart>),
}

impl FunctionResultContent {
    pub fn is_string(&self) -> bool {
        matches!(self, Self::String(_))
    }

    pub fn is_function_result_part_list(&self) -> bool {
        matches!(self, Self::FunctionResultPartList(_))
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

    pub fn as_function_result_part_list(&self) -> Option<&Vec<FunctionResultPart>> {
        match self {
            Self::FunctionResultPartList(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_function_result_part_list(self) -> Option<Vec<FunctionResultPart>> {
        match self {
            Self::FunctionResultPartList(value) => Some(value),
            _ => None,
        }
    }
}
