pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum McpServerCardPrompts {
    McpDynamicPrompts(McpDynamicPrompts),

    McpPromptList(Vec<McpPrompt>),
}

impl McpServerCardPrompts {
    pub fn is_mcp_dynamic_prompts(&self) -> bool {
        matches!(self, Self::McpDynamicPrompts(_))
    }

    pub fn is_mcp_prompt_list(&self) -> bool {
        matches!(self, Self::McpPromptList(_))
    }

    pub fn as_mcp_dynamic_prompts(&self) -> Option<&McpDynamicPrompts> {
        match self {
            Self::McpDynamicPrompts(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_mcp_dynamic_prompts(self) -> Option<McpDynamicPrompts> {
        match self {
            Self::McpDynamicPrompts(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_mcp_prompt_list(&self) -> Option<&Vec<McpPrompt>> {
        match self {
            Self::McpPromptList(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_mcp_prompt_list(self) -> Option<Vec<McpPrompt>> {
        match self {
            Self::McpPromptList(value) => Some(value),
            _ => None,
        }
    }
}
