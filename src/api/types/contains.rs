pub use crate::prelude::*;

/// The array field contains any or all of the supplied values.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Contains {
    #[serde(default)]
    pub field: String,
    pub mode: ContainsMode,
    #[serde(default)]
    pub values: Vec<ContainsValuesItem>,
}

impl Contains {
    pub fn builder() -> ContainsBuilder {
        <ContainsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ContainsBuilder {
    field: Option<String>,
    mode: Option<ContainsMode>,
    values: Option<Vec<ContainsValuesItem>>,
}

impl ContainsBuilder {
    pub fn field(mut self, value: impl Into<String>) -> Self {
        self.field = Some(value.into());
        self
    }

    pub fn mode(mut self, value: ContainsMode) -> Self {
        self.mode = Some(value);
        self
    }

    pub fn values(mut self, value: Vec<ContainsValuesItem>) -> Self {
        self.values = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`Contains`].
    /// This method will fail if any of the following fields are not set:
    /// - [`field`](ContainsBuilder::field)
    /// - [`mode`](ContainsBuilder::mode)
    /// - [`values`](ContainsBuilder::values)
    pub fn build(self) -> Result<Contains, BuildError> {
        Ok(Contains {
            field: self
                .field
                .ok_or_else(|| BuildError::missing_field("field"))?,
            mode: self.mode.ok_or_else(|| BuildError::missing_field("mode"))?,
            values: self
                .values
                .ok_or_else(|| BuildError::missing_field("values"))?,
        })
    }
}
