pub use crate::prelude::*;

/// Query parameters for stream_run_history
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct StreamRunHistoryQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decode_payloads: Option<bool>,
    /// Resume after this Temporal event ID (exclusive) for the same run.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_event_id: Option<String>,
}

impl StreamRunHistoryQueryRequest {
    pub fn builder() -> StreamRunHistoryQueryRequestBuilder {
        <StreamRunHistoryQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct StreamRunHistoryQueryRequestBuilder {
    decode_payloads: Option<bool>,
    last_event_id: Option<String>,
}

impl StreamRunHistoryQueryRequestBuilder {
    pub fn decode_payloads(mut self, value: bool) -> Self {
        self.decode_payloads = Some(value);
        self
    }

    pub fn last_event_id(mut self, value: impl Into<String>) -> Self {
        self.last_event_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`StreamRunHistoryQueryRequest`].
    pub fn build(self) -> Result<StreamRunHistoryQueryRequest, BuildError> {
        Ok(StreamRunHistoryQueryRequest {
            decode_payloads: self.decode_payloads,
            last_event_id: self.last_event_id,
        })
    }
}
