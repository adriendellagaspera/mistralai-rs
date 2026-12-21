pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum ResponseOutputToolChoice {
    ResponseToolChoiceMode(ResponseToolChoiceMode),

    ResponsesToolChoiceFunction(ResponsesToolChoiceFunction),
}

impl ResponseOutputToolChoice {
    pub fn is_response_tool_choice_mode(&self) -> bool {
        matches!(self, Self::ResponseToolChoiceMode(_))
    }

    pub fn is_responses_tool_choice_function(&self) -> bool {
        matches!(self, Self::ResponsesToolChoiceFunction(_))
    }

    pub fn as_response_tool_choice_mode(&self) -> Option<&ResponseToolChoiceMode> {
        match self {
            Self::ResponseToolChoiceMode(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_response_tool_choice_mode(self) -> Option<ResponseToolChoiceMode> {
        match self {
            Self::ResponseToolChoiceMode(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_responses_tool_choice_function(&self) -> Option<&ResponsesToolChoiceFunction> {
        match self {
            Self::ResponsesToolChoiceFunction(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_responses_tool_choice_function(self) -> Option<ResponsesToolChoiceFunction> {
        match self {
            Self::ResponsesToolChoiceFunction(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for ResponseOutputToolChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ResponseToolChoiceMode(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::ResponsesToolChoiceFunction(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
