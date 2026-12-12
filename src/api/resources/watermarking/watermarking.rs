use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct WatermarkingClient {
    pub http_client: HttpClient,
}

impl WatermarkingClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Detect whether content was produced with a Mistral watermark.
    ///
    /// Accepts exactly one input: a JSON body (``{"text": ...}``) for text, or a multipart ``file`` upload.
    /// Returns the watermark-detector verdict (``watermarked`` + ``watermarked_reason``) and the
    /// content-metadata verdict (``metadata_valid`` + ``metadata_reason``) separately; each flag is ``"true"`` /
    /// ``"false"`` / ``null`` (null = not tested, see the matching ``*_reason``).
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use mistralai_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = Mistral::new(config).expect("Failed to build client");
    ///     client
    ///         .watermarking
    ///         .detect(
    ///             &DetectWatermarkingRequest {
    ///                 text: "text".to_string(),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn detect(
        &self,
        request: &DetectWatermarkingRequest,
        options: Option<RequestOptions>,
    ) -> Result<DetectionResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "v1/watermarking/detect",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
