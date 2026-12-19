pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct BaseModelCard {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aliases: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_speech_capabilities: Option<AudioSpeechCapabilities>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_transcription_capabilities: Option<AudioTranscriptionCapabilities>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub billing_model_name: Option<String>,
    #[serde(default)]
    pub capabilities: ModelCapabilities,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_model_temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deprecation: Option<DateTime<FixedOffset>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deprecation_replacement_model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default)]
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub internal: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_context_length: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owned_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub released_at: Option<NaiveDate>,
}

impl BaseModelCard {
    pub fn builder() -> BaseModelCardBuilder {
        <BaseModelCardBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BaseModelCardBuilder {
    aliases: Option<Vec<String>>,
    audio_speech_capabilities: Option<AudioSpeechCapabilities>,
    audio_transcription_capabilities: Option<AudioTranscriptionCapabilities>,
    billing_model_name: Option<String>,
    capabilities: Option<ModelCapabilities>,
    created: Option<i64>,
    default_model_temperature: Option<f64>,
    deprecation: Option<DateTime<FixedOffset>>,
    deprecation_replacement_model: Option<String>,
    description: Option<String>,
    id: Option<String>,
    internal: Option<bool>,
    max_context_length: Option<i64>,
    name: Option<String>,
    object: Option<String>,
    owned_by: Option<String>,
    released_at: Option<NaiveDate>,
}

impl BaseModelCardBuilder {
    pub fn aliases(mut self, value: Vec<String>) -> Self {
        self.aliases = Some(value);
        self
    }

    pub fn audio_speech_capabilities(mut self, value: AudioSpeechCapabilities) -> Self {
        self.audio_speech_capabilities = Some(value);
        self
    }

    pub fn audio_transcription_capabilities(
        mut self,
        value: AudioTranscriptionCapabilities,
    ) -> Self {
        self.audio_transcription_capabilities = Some(value);
        self
    }

    pub fn billing_model_name(mut self, value: impl Into<String>) -> Self {
        self.billing_model_name = Some(value.into());
        self
    }

    pub fn capabilities(mut self, value: ModelCapabilities) -> Self {
        self.capabilities = Some(value);
        self
    }

    pub fn created(mut self, value: i64) -> Self {
        self.created = Some(value);
        self
    }

    pub fn default_model_temperature(mut self, value: f64) -> Self {
        self.default_model_temperature = Some(value);
        self
    }

    pub fn deprecation(mut self, value: DateTime<FixedOffset>) -> Self {
        self.deprecation = Some(value);
        self
    }

    pub fn deprecation_replacement_model(mut self, value: impl Into<String>) -> Self {
        self.deprecation_replacement_model = Some(value.into());
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn internal(mut self, value: bool) -> Self {
        self.internal = Some(value);
        self
    }

    pub fn max_context_length(mut self, value: i64) -> Self {
        self.max_context_length = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn object(mut self, value: impl Into<String>) -> Self {
        self.object = Some(value.into());
        self
    }

    pub fn owned_by(mut self, value: impl Into<String>) -> Self {
        self.owned_by = Some(value.into());
        self
    }

    pub fn released_at(mut self, value: NaiveDate) -> Self {
        self.released_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BaseModelCard`].
    /// This method will fail if any of the following fields are not set:
    /// - [`capabilities`](BaseModelCardBuilder::capabilities)
    /// - [`id`](BaseModelCardBuilder::id)
    pub fn build(self) -> Result<BaseModelCard, BuildError> {
        Ok(BaseModelCard {
            aliases: self.aliases,
            audio_speech_capabilities: self.audio_speech_capabilities,
            audio_transcription_capabilities: self.audio_transcription_capabilities,
            billing_model_name: self.billing_model_name,
            capabilities: self
                .capabilities
                .ok_or_else(|| BuildError::missing_field("capabilities"))?,
            created: self.created,
            default_model_temperature: self.default_model_temperature,
            deprecation: self.deprecation,
            deprecation_replacement_model: self.deprecation_replacement_model,
            description: self.description,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            internal: self.internal,
            max_context_length: self.max_context_length,
            name: self.name,
            object: self.object,
            owned_by: self.owned_by,
            released_at: self.released_at,
        })
    }
}
