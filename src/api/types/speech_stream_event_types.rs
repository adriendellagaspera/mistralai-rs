pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SpeechStreamEventTypes {
    SpeechAudioDelta,
    SpeechAudioDone,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SpeechStreamEventTypes {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::SpeechAudioDelta => serializer.serialize_str("speech.audio.delta"),
            Self::SpeechAudioDone => serializer.serialize_str("speech.audio.done"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SpeechStreamEventTypes {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "speech.audio.delta" => Ok(Self::SpeechAudioDelta),
            "speech.audio.done" => Ok(Self::SpeechAudioDone),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SpeechStreamEventTypes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SpeechAudioDelta => write!(f, "speech.audio.delta"),
            Self::SpeechAudioDone => write!(f, "speech.audio.done"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
