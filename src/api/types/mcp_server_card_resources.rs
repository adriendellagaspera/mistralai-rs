pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum McpServerCardResources {
    McpDynamicResources(McpDynamicResources),

    McpResourceList(Vec<McpResource>),
}

impl McpServerCardResources {
    pub fn is_mcp_dynamic_resources(&self) -> bool {
        matches!(self, Self::McpDynamicResources(_))
    }

    pub fn is_mcp_resource_list(&self) -> bool {
        matches!(self, Self::McpResourceList(_))
    }

    pub fn as_mcp_dynamic_resources(&self) -> Option<&McpDynamicResources> {
        match self {
            Self::McpDynamicResources(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_mcp_dynamic_resources(self) -> Option<McpDynamicResources> {
        match self {
            Self::McpDynamicResources(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_mcp_resource_list(&self) -> Option<&Vec<McpResource>> {
        match self {
            Self::McpResourceList(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_mcp_resource_list(self) -> Option<Vec<McpResource>> {
        match self {
            Self::McpResourceList(value) => Some(value),
            _ => None,
        }
    }
}
