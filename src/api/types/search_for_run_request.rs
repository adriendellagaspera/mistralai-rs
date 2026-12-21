pub use crate::prelude::*;

/// Request for search_for_run (body + query parameters)
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SearchForRunRequest {
    #[serde(skip)]
    pub page_size: Option<i64>,
    #[serde(skip)]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<EvaluationRunRecordFilterInput>,
}

impl SearchForRunRequest {
    pub fn builder() -> SearchForRunRequestBuilder {
        <SearchForRunRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SearchForRunRequestBuilder {
    page_size: Option<i64>,
    page: Option<i64>,
    body: Option<EvaluationRunRecordFilterInput>,
}

impl SearchForRunRequestBuilder {
    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }

    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn body(mut self, value: EvaluationRunRecordFilterInput) -> Self {
        self.body = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SearchForRunRequest`].
    pub fn build(self) -> Result<SearchForRunRequest, BuildError> {
        Ok(SearchForRunRequest {
            page_size: self.page_size,
            page: self.page,
            body: self.body,
        })
    }
}
