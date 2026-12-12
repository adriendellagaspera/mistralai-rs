pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AudioChunk {
    #[serde(default)]
    pub input_audio: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<AudioChunkType>,
}

impl AudioChunk {
    pub fn builder() -> AudioChunkBuilder {
        <AudioChunkBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AudioChunkBuilder {
    input_audio: Option<String>,
    r#type: Option<AudioChunkType>,
}

impl AudioChunkBuilder {
    pub fn input_audio(mut self, value: impl Into<String>) -> Self {
        self.input_audio = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: AudioChunkType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AudioChunk`].
    /// This method will fail if any of the following fields are not set:
    /// - [`input_audio`](AudioChunkBuilder::input_audio)
    pub fn build(self) -> Result<AudioChunk, BuildError> {
        Ok(AudioChunk {
            input_audio: self
                .input_audio
                .ok_or_else(|| BuildError::missing_field("input_audio"))?,
            r#type: self.r#type,
        })
    }
}
