pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct FimCompletionResponse {
    #[serde(default)]
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default)]
    pub object: String,
    #[serde(default)]
    pub usage: UsageInfo,
    #[serde(default)]
    pub created: i64,
    #[serde(default)]
    pub choices: Vec<ChatCompletionChoice>,
}

impl FimCompletionResponse {
    pub fn builder() -> FimCompletionResponseBuilder {
        <FimCompletionResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FimCompletionResponseBuilder {
    id: Option<String>,
    model: Option<String>,
    object: Option<String>,
    usage: Option<UsageInfo>,
    created: Option<i64>,
    choices: Option<Vec<ChatCompletionChoice>>,
}

impl FimCompletionResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn model(mut self, value: impl Into<String>) -> Self {
        self.model = Some(value.into());
        self
    }

    pub fn object(mut self, value: impl Into<String>) -> Self {
        self.object = Some(value.into());
        self
    }

    pub fn usage(mut self, value: UsageInfo) -> Self {
        self.usage = Some(value);
        self
    }

    pub fn created(mut self, value: i64) -> Self {
        self.created = Some(value);
        self
    }

    pub fn choices(mut self, value: Vec<ChatCompletionChoice>) -> Self {
        self.choices = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`FimCompletionResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](FimCompletionResponseBuilder::id)
    /// - [`object`](FimCompletionResponseBuilder::object)
    /// - [`usage`](FimCompletionResponseBuilder::usage)
    /// - [`created`](FimCompletionResponseBuilder::created)
    /// - [`choices`](FimCompletionResponseBuilder::choices)
    pub fn build(self) -> Result<FimCompletionResponse, BuildError> {
        Ok(FimCompletionResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            model: self.model,
            object: self
                .object
                .ok_or_else(|| BuildError::missing_field("object"))?,
            usage: self
                .usage
                .ok_or_else(|| BuildError::missing_field("usage"))?,
            created: self
                .created
                .ok_or_else(|| BuildError::missing_field("created"))?,
            choices: self
                .choices
                .ok_or_else(|| BuildError::missing_field("choices"))?,
        })
    }
}
