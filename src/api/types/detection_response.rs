pub use crate::prelude::*;

/// Detect response: the watermark-detector verdict and the content-metadata verdict, separately.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DetectionResponse {
    /// The metadata verdict in plain words. With "true", whether the file declares AI generation ("Signed by Mistral AI and declared as AI-generated") or was signed by Mistral with a certificate that has since expired; with null, why there is no verdict (e.g. "No metadata attached to file" for a media upload, "Not file, text watermark detection" for a text body).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata_reason: Option<String>,
    /// Content-metadata verdict (C2PA Content Credentials): "true" when the file carries valid credentials signed by Mistral AI, "false" when its credentials are invalid or signed by someone else; null when the file carries no metadata (see `metadata_reason`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata_valid: Option<DetectionResponseMetadataValid>,
    /// Watermark-detector verdict: "true"/"false"; null when the watermark detector did not run or could not decide (see `watermarked_reason`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub watermarked: Option<DetectionResponseWatermarked>,
    /// Why the watermark detector produced no verdict (e.g. "Text too short to detect watermarking"); set when `watermarked` is null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub watermarked_reason: Option<String>,
}

impl DetectionResponse {
    pub fn builder() -> DetectionResponseBuilder {
        <DetectionResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DetectionResponseBuilder {
    metadata_reason: Option<String>,
    metadata_valid: Option<DetectionResponseMetadataValid>,
    watermarked: Option<DetectionResponseWatermarked>,
    watermarked_reason: Option<String>,
}

impl DetectionResponseBuilder {
    pub fn metadata_reason(mut self, value: impl Into<String>) -> Self {
        self.metadata_reason = Some(value.into());
        self
    }

    pub fn metadata_valid(mut self, value: DetectionResponseMetadataValid) -> Self {
        self.metadata_valid = Some(value);
        self
    }

    pub fn watermarked(mut self, value: DetectionResponseWatermarked) -> Self {
        self.watermarked = Some(value);
        self
    }

    pub fn watermarked_reason(mut self, value: impl Into<String>) -> Self {
        self.watermarked_reason = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DetectionResponse`].
    pub fn build(self) -> Result<DetectionResponse, BuildError> {
        Ok(DetectionResponse {
            metadata_reason: self.metadata_reason,
            metadata_valid: self.metadata_valid,
            watermarked: self.watermarked,
            watermarked_reason: self.watermarked_reason,
        })
    }
}
