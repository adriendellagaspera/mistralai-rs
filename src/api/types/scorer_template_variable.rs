pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ScorerTemplateVariable {
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub name: String,
}

impl ScorerTemplateVariable {
    pub fn builder() -> ScorerTemplateVariableBuilder {
        <ScorerTemplateVariableBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScorerTemplateVariableBuilder {
    description: Option<String>,
    name: Option<String>,
}

impl ScorerTemplateVariableBuilder {
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ScorerTemplateVariable`].
    /// This method will fail if any of the following fields are not set:
    /// - [`description`](ScorerTemplateVariableBuilder::description)
    /// - [`name`](ScorerTemplateVariableBuilder::name)
    pub fn build(self) -> Result<ScorerTemplateVariable, BuildError> {
        Ok(ScorerTemplateVariable {
            description: self
                .description
                .ok_or_else(|| BuildError::missing_field("description"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
