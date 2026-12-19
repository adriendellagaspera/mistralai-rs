pub use crate::prelude::*;

/// A Mistral judge template, read from a reviewed YAML file shipped with Dora.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ScorerTemplate {
    /// A workspace judge's config. `model` is only a suggestion; `output_spec` is categorical or numeric.
    pub config: LlmJudgeConfig,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selector_hint: Option<String>,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub variables: Vec<ScorerTemplateVariable>,
}

impl ScorerTemplate {
    pub fn builder() -> ScorerTemplateBuilder {
        <ScorerTemplateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ScorerTemplateBuilder {
    config: Option<LlmJudgeConfig>,
    description: Option<String>,
    name: Option<String>,
    selector_hint: Option<String>,
    slug: Option<String>,
    variables: Option<Vec<ScorerTemplateVariable>>,
}

impl ScorerTemplateBuilder {
    pub fn config(mut self, value: LlmJudgeConfig) -> Self {
        self.config = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn selector_hint(mut self, value: impl Into<String>) -> Self {
        self.selector_hint = Some(value.into());
        self
    }

    pub fn slug(mut self, value: impl Into<String>) -> Self {
        self.slug = Some(value.into());
        self
    }

    pub fn variables(mut self, value: Vec<ScorerTemplateVariable>) -> Self {
        self.variables = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ScorerTemplate`].
    /// This method will fail if any of the following fields are not set:
    /// - [`config`](ScorerTemplateBuilder::config)
    /// - [`description`](ScorerTemplateBuilder::description)
    /// - [`name`](ScorerTemplateBuilder::name)
    /// - [`slug`](ScorerTemplateBuilder::slug)
    /// - [`variables`](ScorerTemplateBuilder::variables)
    pub fn build(self) -> Result<ScorerTemplate, BuildError> {
        Ok(ScorerTemplate {
            config: self
                .config
                .ok_or_else(|| BuildError::missing_field("config"))?,
            description: self
                .description
                .ok_or_else(|| BuildError::missing_field("description"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            selector_hint: self.selector_hint,
            slug: self.slug.ok_or_else(|| BuildError::missing_field("slug"))?,
            variables: self
                .variables
                .ok_or_else(|| BuildError::missing_field("variables"))?,
        })
    }
}
