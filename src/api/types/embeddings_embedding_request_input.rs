pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum EmbeddingRequestInput {
    String(String),

    ImageUrlChunk(ImageUrlChunk),

    AudioChunk(AudioChunk),

    StringList(Vec<String>),

    EmbeddingInputList(Vec<EmbeddingInput>),
}

impl EmbeddingRequestInput {
    pub fn is_string(&self) -> bool {
        matches!(self, Self::String(_))
    }

    pub fn is_image_url_chunk(&self) -> bool {
        matches!(self, Self::ImageUrlChunk(_))
    }

    pub fn is_audio_chunk(&self) -> bool {
        matches!(self, Self::AudioChunk(_))
    }

    pub fn is_string_list(&self) -> bool {
        matches!(self, Self::StringList(_))
    }

    pub fn is_embedding_input_list(&self) -> bool {
        matches!(self, Self::EmbeddingInputList(_))
    }

    pub fn as_string(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_string(self) -> Option<String> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_image_url_chunk(&self) -> Option<&ImageUrlChunk> {
        match self {
            Self::ImageUrlChunk(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_image_url_chunk(self) -> Option<ImageUrlChunk> {
        match self {
            Self::ImageUrlChunk(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_audio_chunk(&self) -> Option<&AudioChunk> {
        match self {
            Self::AudioChunk(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_audio_chunk(self) -> Option<AudioChunk> {
        match self {
            Self::AudioChunk(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_string_list(&self) -> Option<&Vec<String>> {
        match self {
            Self::StringList(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_string_list(self) -> Option<Vec<String>> {
        match self {
            Self::StringList(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_embedding_input_list(&self) -> Option<&Vec<EmbeddingInput>> {
        match self {
            Self::EmbeddingInputList(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_embedding_input_list(self) -> Option<Vec<EmbeddingInput>> {
        match self {
            Self::EmbeddingInputList(value) => Some(value),
            _ => None,
        }
    }
}
