pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AudioSessionSttUpdate {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn_detection: Option<AudioTurnDetectionConfig>,
}

impl AudioSessionSttUpdate {
    pub fn builder() -> AudioSessionSttUpdateBuilder {
        <AudioSessionSttUpdateBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AudioSessionSttUpdateBuilder {
    turn_detection: Option<AudioTurnDetectionConfig>,
}

impl AudioSessionSttUpdateBuilder {
    pub fn turn_detection(mut self, value: AudioTurnDetectionConfig) -> Self {
        self.turn_detection = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AudioSessionSttUpdate`].
    pub fn build(self) -> Result<AudioSessionSttUpdate, BuildError> {
        Ok(AudioSessionSttUpdate {
            turn_detection: self.turn_detection,
        })
    }
}
