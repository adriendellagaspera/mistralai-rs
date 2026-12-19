pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ListScorerTemplatesResponse {
    #[serde(default)]
    pub data: Vec<ScorerTemplate>,
}

impl ListScorerTemplatesResponse {
    pub fn builder() -> ListScorerTemplatesResponseBuilder {
        <ListScorerTemplatesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListScorerTemplatesResponseBuilder {
    data: Option<Vec<ScorerTemplate>>,
}

impl ListScorerTemplatesResponseBuilder {
    pub fn data(mut self, value: Vec<ScorerTemplate>) -> Self {
        self.data = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListScorerTemplatesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`data`](ListScorerTemplatesResponseBuilder::data)
    pub fn build(self) -> Result<ListScorerTemplatesResponse, BuildError> {
        Ok(ListScorerTemplatesResponse {
            data: self.data.ok_or_else(|| BuildError::missing_field("data"))?,
        })
    }
}
