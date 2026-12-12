pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct NamedToolChoice {
    #[serde(default)]
    pub function: FunctionName,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<ToolTypes>,
}

impl NamedToolChoice {
    pub fn builder() -> NamedToolChoiceBuilder {
        <NamedToolChoiceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct NamedToolChoiceBuilder {
    function: Option<FunctionName>,
    r#type: Option<ToolTypes>,
}

impl NamedToolChoiceBuilder {
    pub fn function(mut self, value: FunctionName) -> Self {
        self.function = Some(value);
        self
    }

    pub fn r#type(mut self, value: ToolTypes) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`NamedToolChoice`].
    /// This method will fail if any of the following fields are not set:
    /// - [`function`](NamedToolChoiceBuilder::function)
    pub fn build(self) -> Result<NamedToolChoice, BuildError> {
        Ok(NamedToolChoice {
            function: self
                .function
                .ok_or_else(|| BuildError::missing_field("function"))?,
            r#type: self.r#type,
        })
    }
}
