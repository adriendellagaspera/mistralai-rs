pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ImageUrlChunkType {
    #[serde(rename = "image_url")]
    ImageUrl,
}
impl fmt::Display for ImageUrlChunkType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::ImageUrl => "image_url",
        };
        write!(f, "{}", s)
    }
}
