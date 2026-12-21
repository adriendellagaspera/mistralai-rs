pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum McpServerCardTools {
    McpDynamicTools(McpDynamicTools),

    McpServerCardToolList(Vec<McpServerCardTool>),
}

impl McpServerCardTools {
    pub fn is_mcp_dynamic_tools(&self) -> bool {
        matches!(self, Self::McpDynamicTools(_))
    }

    pub fn is_mcp_server_card_tool_list(&self) -> bool {
        matches!(self, Self::McpServerCardToolList(_))
    }

    pub fn as_mcp_dynamic_tools(&self) -> Option<&McpDynamicTools> {
        match self {
            Self::McpDynamicTools(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_mcp_dynamic_tools(self) -> Option<McpDynamicTools> {
        match self {
            Self::McpDynamicTools(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_mcp_server_card_tool_list(&self) -> Option<&Vec<McpServerCardTool>> {
        match self {
            Self::McpServerCardToolList(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_mcp_server_card_tool_list(self) -> Option<Vec<McpServerCardTool>> {
        match self {
            Self::McpServerCardToolList(value) => Some(value),
            _ => None,
        }
    }
}
