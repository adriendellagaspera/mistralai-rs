pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum CompleteAgentsStreamRequestToolChoice {
    ToolChoiceEnum(ToolChoiceEnum),

    NamedToolChoice(NamedToolChoice),
}

impl CompleteAgentsStreamRequestToolChoice {
    pub fn is_tool_choice_enum(&self) -> bool {
        matches!(self, Self::ToolChoiceEnum(_))
    }

    pub fn is_named_tool_choice(&self) -> bool {
        matches!(self, Self::NamedToolChoice(_))
    }

    pub fn as_tool_choice_enum(&self) -> Option<&ToolChoiceEnum> {
        match self {
            Self::ToolChoiceEnum(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_tool_choice_enum(self) -> Option<ToolChoiceEnum> {
        match self {
            Self::ToolChoiceEnum(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_named_tool_choice(&self) -> Option<&NamedToolChoice> {
        match self {
            Self::NamedToolChoice(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_named_tool_choice(self) -> Option<NamedToolChoice> {
        match self {
            Self::NamedToolChoice(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for CompleteAgentsStreamRequestToolChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ToolChoiceEnum(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::NamedToolChoice(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
