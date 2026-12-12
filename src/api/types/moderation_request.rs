pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ModerationRequest {
    /// Text to moderate.
    pub input: ModerationRequestInput,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, serde_json::Value>>,
    /// ID of the model to use.
    #[serde(default)]
    pub model: String,
    /// Named moderation queries to evaluate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub queries: Option<HashMap<String, Option<String>>>,
}

impl ModerationRequest {
    pub fn builder() -> ModerationRequestBuilder {
        <ModerationRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ModerationRequestBuilder {
    input: Option<ModerationRequestInput>,
    metadata: Option<HashMap<String, serde_json::Value>>,
    model: Option<String>,
    queries: Option<HashMap<String, Option<String>>>,
}

impl ModerationRequestBuilder {
    pub fn input(mut self, value: ModerationRequestInput) -> Self {
        self.input = Some(value);
        self
    }

    pub fn metadata(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.metadata = Some(value);
        self
    }

    pub fn model(mut self, value: impl Into<String>) -> Self {
        self.model = Some(value.into());
        self
    }

    pub fn queries(mut self, value: HashMap<String, Option<String>>) -> Self {
        self.queries = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ModerationRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`input`](ModerationRequestBuilder::input)
    /// - [`model`](ModerationRequestBuilder::model)
    pub fn build(self) -> Result<ModerationRequest, BuildError> {
        Ok(ModerationRequest {
            input: self
                .input
                .ok_or_else(|| BuildError::missing_field("input"))?,
            metadata: self.metadata,
            model: self
                .model
                .ok_or_else(|| BuildError::missing_field("model"))?,
            queries: self.queries,
        })
    }
}
