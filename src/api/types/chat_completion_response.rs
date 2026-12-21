pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ChatCompletionResponse {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub object: String,
    #[serde(default)]
    pub usage: UsageInfo,
    #[serde(default)]
    pub created: i64,
    #[serde(default)]
    pub choices: Vec<ChatCompletionChoice>,
}

impl ChatCompletionResponse {
    pub fn builder() -> ChatCompletionResponseBuilder {
        <ChatCompletionResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChatCompletionResponseBuilder {
    id: Option<String>,
    model: Option<String>,
    object: Option<String>,
    usage: Option<UsageInfo>,
    created: Option<i64>,
    choices: Option<Vec<ChatCompletionChoice>>,
}

impl ChatCompletionResponseBuilder {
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

    /// Consumes the builder and constructs a [`ChatCompletionResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](ChatCompletionResponseBuilder::id)
    /// - [`model`](ChatCompletionResponseBuilder::model)
    /// - [`object`](ChatCompletionResponseBuilder::object)
    /// - [`usage`](ChatCompletionResponseBuilder::usage)
    /// - [`created`](ChatCompletionResponseBuilder::created)
    /// - [`choices`](ChatCompletionResponseBuilder::choices)
    pub fn build(self) -> Result<ChatCompletionResponse, BuildError> {
        Ok(ChatCompletionResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            model: self
                .model
                .ok_or_else(|| BuildError::missing_field("model"))?,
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
