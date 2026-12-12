pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AdminApiKeysOut {
    /// API keys for the Organization.
    #[serde(default)]
    pub keys: Vec<AdminApiKeyOut>,
}

impl AdminApiKeysOut {
    pub fn builder() -> AdminApiKeysOutBuilder {
        <AdminApiKeysOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminApiKeysOutBuilder {
    keys: Option<Vec<AdminApiKeyOut>>,
}

impl AdminApiKeysOutBuilder {
    pub fn keys(mut self, value: Vec<AdminApiKeyOut>) -> Self {
        self.keys = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AdminApiKeysOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`keys`](AdminApiKeysOutBuilder::keys)
    pub fn build(self) -> Result<AdminApiKeysOut, BuildError> {
        Ok(AdminApiKeysOut {
            keys: self.keys.ok_or_else(|| BuildError::missing_field("keys"))?,
        })
    }
}
