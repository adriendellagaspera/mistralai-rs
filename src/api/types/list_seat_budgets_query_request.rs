pub use crate::prelude::*;

/// Query parameters for list_seat_budgets
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListSeatBudgetsQueryRequest {
    /// Only the seats these users hold (up to 100).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<Vec<String>>,
    /// The page to return.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// The most results on a page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

impl ListSeatBudgetsQueryRequest {
    pub fn builder() -> ListSeatBudgetsQueryRequestBuilder {
        <ListSeatBudgetsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListSeatBudgetsQueryRequestBuilder {
    user_id: Option<Vec<String>>,
    page: Option<i64>,
    page_size: Option<i64>,
}

impl ListSeatBudgetsQueryRequestBuilder {
    pub fn user_id(mut self, value: Vec<String>) -> Self {
        self.user_id = Some(value);
        self
    }

    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListSeatBudgetsQueryRequest`].
    pub fn build(self) -> Result<ListSeatBudgetsQueryRequest, BuildError> {
        Ok(ListSeatBudgetsQueryRequest {
            user_id: self.user_id,
            page: self.page,
            page_size: self.page_size,
        })
    }
}
