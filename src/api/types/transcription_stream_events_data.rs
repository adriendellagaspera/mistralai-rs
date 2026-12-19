pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum TranscriptionStreamEventsData {
    #[serde(rename = "transcription.done")]
    #[non_exhaustive]
    TranscriptionDone {
        #[serde(skip_serializing_if = "Option::is_none")]
        language: Option<String>,
        #[serde(default)]
        model: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        segments: Option<Vec<TranscriptionSegmentChunk>>,
        #[serde(default)]
        text: String,
        #[serde(default)]
        usage: UsageInfo,
    },

    #[serde(rename = "transcription.flush_done")]
    #[non_exhaustive]
    TranscriptionFlushDone {},

    #[serde(rename = "transcription.language")]
    #[non_exhaustive]
    TranscriptionLanguage {
        #[serde(default)]
        audio_language: String,
    },

    #[serde(rename = "transcription.segment")]
    #[non_exhaustive]
    TranscriptionSegment {
        #[serde(skip_serializing_if = "Option::is_none")]
        #[serde(default)]
        #[serde(with = "crate::core::number_serializers::option")]
        end: Option<f64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        speaker_id: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        #[serde(default)]
        #[serde(with = "crate::core::number_serializers::option")]
        start: Option<f64>,
        #[serde(default)]
        text: String,
    },

    #[serde(rename = "transcription.text.delta")]
    #[non_exhaustive]
    TranscriptionTextDelta {
        #[serde(default)]
        text: String,
    },

    #[serde(rename = "turn.eager_end")]
    #[non_exhaustive]
    TurnEagerEnd {
        #[serde(default)]
        #[serde(with = "crate::core::number_serializers")]
        time_s: f64,
    },

    #[serde(rename = "turn.end")]
    #[non_exhaustive]
    TurnEnd {
        end_reason: TurnDetectionEndReason,
        #[serde(default)]
        #[serde(with = "crate::core::number_serializers")]
        time_s: f64,
    },

    #[serde(rename = "turn.resume")]
    #[non_exhaustive]
    TurnResume {
        #[serde(default)]
        #[serde(with = "crate::core::number_serializers")]
        time_s: f64,
    },

    #[serde(rename = "turn.start")]
    #[non_exhaustive]
    TurnStart {
        #[serde(default)]
        #[serde(with = "crate::core::number_serializers")]
        time_s: f64,
    },

    /// Catch-all variant for unrecognized discriminant values.
    /// If the server sends a discriminant not recognized by the current SDK
    /// version, the raw payload is captured here so callers can still inspect it.
    #[serde(untagged)]
    __Unknown(serde_json::Value),
}

impl TranscriptionStreamEventsData {
    pub fn transcription_done(model: String, text: String, usage: UsageInfo) -> Self {
        Self::TranscriptionDone {
            language: None,
            model,
            segments: None,
            text,
            usage,
        }
    }

    pub fn transcription_flush_done() -> Self {
        Self::TranscriptionFlushDone {}
    }

    pub fn transcription_language(audio_language: String) -> Self {
        Self::TranscriptionLanguage { audio_language }
    }

    pub fn transcription_segment(text: String) -> Self {
        Self::TranscriptionSegment {
            end: None,
            speaker_id: None,
            start: None,
            text,
        }
    }

    pub fn transcription_text_delta(text: String) -> Self {
        Self::TranscriptionTextDelta { text }
    }

    pub fn turn_eager_end(time_s: f64) -> Self {
        Self::TurnEagerEnd { time_s }
    }

    pub fn turn_end(end_reason: TurnDetectionEndReason, time_s: f64) -> Self {
        Self::TurnEnd { end_reason, time_s }
    }

    pub fn turn_resume(time_s: f64) -> Self {
        Self::TurnResume { time_s }
    }

    pub fn turn_start(time_s: f64) -> Self {
        Self::TurnStart { time_s }
    }

    pub fn transcription_done_with_language(
        language: String,
        model: String,
        segments: Option<Vec<TranscriptionSegmentChunk>>,
        text: String,
        usage: UsageInfo,
    ) -> Self {
        Self::TranscriptionDone {
            language: Some(language),
            model,
            segments,
            text,
            usage,
        }
    }

    pub fn transcription_done_with_segments(
        language: Option<String>,
        model: String,
        segments: Vec<TranscriptionSegmentChunk>,
        text: String,
        usage: UsageInfo,
    ) -> Self {
        Self::TranscriptionDone {
            language,
            model,
            segments: Some(segments),
            text,
            usage,
        }
    }

    pub fn transcription_segment_with_end(
        end: f64,
        speaker_id: Option<String>,
        start: Option<f64>,
        text: String,
    ) -> Self {
        Self::TranscriptionSegment {
            end: Some(end),
            speaker_id,
            start,
            text,
        }
    }

    pub fn transcription_segment_with_speaker_id(
        end: Option<f64>,
        speaker_id: String,
        start: Option<f64>,
        text: String,
    ) -> Self {
        Self::TranscriptionSegment {
            end,
            speaker_id: Some(speaker_id),
            start,
            text,
        }
    }

    pub fn transcription_segment_with_start(
        end: Option<f64>,
        speaker_id: Option<String>,
        start: f64,
        text: String,
    ) -> Self {
        Self::TranscriptionSegment {
            end,
            speaker_id,
            start: Some(start),
            text,
        }
    }

    pub fn unknown(value: serde_json::Value) -> Self {
        Self::__Unknown(value)
    }
}
