pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ChatCompletionResponseBase {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage: Option<UsageInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created: Option<i64>,
}

impl ChatCompletionResponseBase {
    pub fn builder() -> ChatCompletionResponseBaseBuilder {
        <ChatCompletionResponseBaseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ChatCompletionResponseBaseBuilder {
    id: Option<String>,
    model: Option<String>,
    object: Option<String>,
    usage: Option<UsageInfo>,
    created: Option<i64>,
}

impl ChatCompletionResponseBaseBuilder {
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

    /// Consumes the builder and constructs a [`ChatCompletionResponseBase`].
    pub fn build(self) -> Result<ChatCompletionResponseBase, BuildError> {
        Ok(ChatCompletionResponseBase {
            id: self.id,
            model: self.model,
            object: self.object,
            usage: self.usage,
            created: self.created,
        })
    }
}
