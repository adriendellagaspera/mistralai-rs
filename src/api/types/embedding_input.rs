pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum EmbeddingInput {
    String(String),

    ImageUrlChunk(ImageUrlChunk),

    AudioChunk(AudioChunk),
}

impl EmbeddingInput {
    pub fn is_string(&self) -> bool {
        matches!(self, Self::String(_))
    }

    pub fn is_image_url_chunk(&self) -> bool {
        matches!(self, Self::ImageUrlChunk(_))
    }

    pub fn is_audio_chunk(&self) -> bool {
        matches!(self, Self::AudioChunk(_))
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
}

impl fmt::Display for EmbeddingInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::String(value) => write!(f, "{}", value),
            Self::ImageUrlChunk(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::AudioChunk(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
