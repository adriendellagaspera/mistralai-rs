pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SpendingCapResponse {
    #[serde(default)]
    pub limits: SpendingCapLimits,
}

impl SpendingCapResponse {
    pub fn builder() -> SpendingCapResponseBuilder {
        <SpendingCapResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SpendingCapResponseBuilder {
    limits: Option<SpendingCapLimits>,
}

impl SpendingCapResponseBuilder {
    pub fn limits(mut self, value: SpendingCapLimits) -> Self {
        self.limits = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SpendingCapResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`limits`](SpendingCapResponseBuilder::limits)
    pub fn build(self) -> Result<SpendingCapResponse, BuildError> {
        Ok(SpendingCapResponse {
            limits: self
                .limits
                .ok_or_else(|| BuildError::missing_field("limits"))?,
        })
    }
}
