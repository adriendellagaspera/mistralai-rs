pub use crate::prelude::*;

/// Token usage details for the prompt.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PromptTokensDetails {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_tokens: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cached_tokens: Option<i64>,
}

impl PromptTokensDetails {
    pub fn builder() -> PromptTokensDetailsBuilder {
        <PromptTokensDetailsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PromptTokensDetailsBuilder {
    audio_tokens: Option<i64>,
    cached_tokens: Option<i64>,
}

impl PromptTokensDetailsBuilder {
    pub fn audio_tokens(mut self, value: i64) -> Self {
        self.audio_tokens = Some(value);
        self
    }

    pub fn cached_tokens(mut self, value: i64) -> Self {
        self.cached_tokens = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PromptTokensDetails`].
    pub fn build(self) -> Result<PromptTokensDetails, BuildError> {
        Ok(PromptTokensDetails {
            audio_tokens: self.audio_tokens,
            cached_tokens: self.cached_tokens,
        })
    }
}
