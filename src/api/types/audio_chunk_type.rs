pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum AudioChunkType {
    #[serde(rename = "input_audio")]
    InputAudio,
}
impl fmt::Display for AudioChunkType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::InputAudio => "input_audio",
        };
        write!(f, "{}", s)
    }
}
