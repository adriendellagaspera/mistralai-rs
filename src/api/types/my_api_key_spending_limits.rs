pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MyApiKeySpendingLimits {
    /// The API key.
    #[serde(default)]
    pub api_key_id: String,
    /// The limits that hold the key.
    #[serde(default)]
    pub limits: Vec<MySpendingLimit>,
}

impl MyApiKeySpendingLimits {
    pub fn builder() -> MyApiKeySpendingLimitsBuilder {
        <MyApiKeySpendingLimitsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MyApiKeySpendingLimitsBuilder {
    api_key_id: Option<String>,
    limits: Option<Vec<MySpendingLimit>>,
}

impl MyApiKeySpendingLimitsBuilder {
    pub fn api_key_id(mut self, value: impl Into<String>) -> Self {
        self.api_key_id = Some(value.into());
        self
    }

    pub fn limits(mut self, value: Vec<MySpendingLimit>) -> Self {
        self.limits = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MyApiKeySpendingLimits`].
    /// This method will fail if any of the following fields are not set:
    /// - [`api_key_id`](MyApiKeySpendingLimitsBuilder::api_key_id)
    /// - [`limits`](MyApiKeySpendingLimitsBuilder::limits)
    pub fn build(self) -> Result<MyApiKeySpendingLimits, BuildError> {
        Ok(MyApiKeySpendingLimits {
            api_key_id: self
                .api_key_id
                .ok_or_else(|| BuildError::missing_field("api_key_id"))?,
            limits: self
                .limits
                .ok_or_else(|| BuildError::missing_field("limits"))?,
        })
    }
}
