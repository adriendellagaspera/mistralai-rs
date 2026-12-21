pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum ResponseCommandToolChoice {
    CreateResponseToolChoiceMode(CreateResponseToolChoiceMode),

    ResponsesToolChoiceFunction(ResponsesToolChoiceFunction),
}

impl ResponseCommandToolChoice {
    pub fn is_create_response_tool_choice_mode(&self) -> bool {
        matches!(self, Self::CreateResponseToolChoiceMode(_))
    }

    pub fn is_responses_tool_choice_function(&self) -> bool {
        matches!(self, Self::ResponsesToolChoiceFunction(_))
    }

    pub fn as_create_response_tool_choice_mode(&self) -> Option<&CreateResponseToolChoiceMode> {
        match self {
            Self::CreateResponseToolChoiceMode(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_create_response_tool_choice_mode(self) -> Option<CreateResponseToolChoiceMode> {
        match self {
            Self::CreateResponseToolChoiceMode(value) => Some(value),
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

impl fmt::Display for ResponseCommandToolChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CreateResponseToolChoiceMode(value) => write!(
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
