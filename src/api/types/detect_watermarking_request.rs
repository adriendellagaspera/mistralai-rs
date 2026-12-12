pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DetectWatermarkingRequest {
    #[serde(default)]
    pub text: String,
}

impl DetectWatermarkingRequest {
    pub fn builder() -> DetectWatermarkingRequestBuilder {
        <DetectWatermarkingRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DetectWatermarkingRequestBuilder {
    text: Option<String>,
}

impl DetectWatermarkingRequestBuilder {
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DetectWatermarkingRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`text`](DetectWatermarkingRequestBuilder::text)
    pub fn build(self) -> Result<DetectWatermarkingRequest, BuildError> {
        Ok(DetectWatermarkingRequest {
            text: self.text.ok_or_else(|| BuildError::missing_field("text"))?,
        })
    }
}
