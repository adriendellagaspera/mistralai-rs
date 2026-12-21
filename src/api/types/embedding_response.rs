pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EmbeddingResponse {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub object: String,
    #[serde(default)]
    pub usage: UsageInfo,
    #[serde(default)]
    pub data: Vec<EmbeddingResponseData>,
}

impl EmbeddingResponse {
    pub fn builder() -> EmbeddingResponseBuilder {
        <EmbeddingResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EmbeddingResponseBuilder {
    id: Option<String>,
    model: Option<String>,
    object: Option<String>,
    usage: Option<UsageInfo>,
    data: Option<Vec<EmbeddingResponseData>>,
}

impl EmbeddingResponseBuilder {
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

    pub fn data(mut self, value: Vec<EmbeddingResponseData>) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EmbeddingResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](EmbeddingResponseBuilder::id)
    /// - [`model`](EmbeddingResponseBuilder::model)
    /// - [`object`](EmbeddingResponseBuilder::object)
    /// - [`usage`](EmbeddingResponseBuilder::usage)
    /// - [`data`](EmbeddingResponseBuilder::data)
    pub fn build(self) -> Result<EmbeddingResponse, BuildError> {
        Ok(EmbeddingResponse {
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
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
