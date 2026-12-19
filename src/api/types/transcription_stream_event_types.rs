pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TranscriptionStreamEventTypes {
    TranscriptionLanguage,
    TranscriptionSegment,
    TranscriptionTextDelta,
    TranscriptionDone,
    TranscriptionFlushDone,
    TurnStart,
    TurnEagerEnd,
    TurnResume,
    TurnEnd,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TranscriptionStreamEventTypes {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::TranscriptionLanguage => serializer.serialize_str("transcription.language"),
            Self::TranscriptionSegment => serializer.serialize_str("transcription.segment"),
            Self::TranscriptionTextDelta => serializer.serialize_str("transcription.text.delta"),
            Self::TranscriptionDone => serializer.serialize_str("transcription.done"),
            Self::TranscriptionFlushDone => serializer.serialize_str("transcription.flush_done"),
            Self::TurnStart => serializer.serialize_str("turn.start"),
            Self::TurnEagerEnd => serializer.serialize_str("turn.eager_end"),
            Self::TurnResume => serializer.serialize_str("turn.resume"),
            Self::TurnEnd => serializer.serialize_str("turn.end"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TranscriptionStreamEventTypes {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "transcription.language" => Ok(Self::TranscriptionLanguage),
            "transcription.segment" => Ok(Self::TranscriptionSegment),
            "transcription.text.delta" => Ok(Self::TranscriptionTextDelta),
            "transcription.done" => Ok(Self::TranscriptionDone),
            "transcription.flush_done" => Ok(Self::TranscriptionFlushDone),
            "turn.start" => Ok(Self::TurnStart),
            "turn.eager_end" => Ok(Self::TurnEagerEnd),
            "turn.resume" => Ok(Self::TurnResume),
            "turn.end" => Ok(Self::TurnEnd),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TranscriptionStreamEventTypes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TranscriptionLanguage => write!(f, "transcription.language"),
            Self::TranscriptionSegment => write!(f, "transcription.segment"),
            Self::TranscriptionTextDelta => write!(f, "transcription.text.delta"),
            Self::TranscriptionDone => write!(f, "transcription.done"),
            Self::TranscriptionFlushDone => write!(f, "transcription.flush_done"),
            Self::TurnStart => write!(f, "turn.start"),
            Self::TurnEagerEnd => write!(f, "turn.eager_end"),
            Self::TurnResume => write!(f, "turn.resume"),
            Self::TurnEnd => write!(f, "turn.end"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
