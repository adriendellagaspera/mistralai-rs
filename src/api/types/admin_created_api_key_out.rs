pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AdminCreatedApiKeyOut {
    /// Time when the API key was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub created_at: Option<DateTime<FixedOffset>>,
    /// Date when the API key expires. Null if it never expires.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiration_date: Option<NaiveDate>,
    /// Masked API key value for display.
    #[serde(default)]
    pub hidden_key: String,
    /// Plaintext API key value. It is only returned in this response: store it securely.
    #[serde(default)]
    pub key: String,
    /// API key ID.
    #[serde(default)]
    pub key_id: String,
    /// Name of the API key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl AdminCreatedApiKeyOut {
    pub fn builder() -> AdminCreatedApiKeyOutBuilder {
        <AdminCreatedApiKeyOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminCreatedApiKeyOutBuilder {
    created_at: Option<DateTime<FixedOffset>>,
    expiration_date: Option<NaiveDate>,
    hidden_key: Option<String>,
    key: Option<String>,
    key_id: Option<String>,
    name: Option<String>,
}

impl AdminCreatedApiKeyOutBuilder {
    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn expiration_date(mut self, value: NaiveDate) -> Self {
        self.expiration_date = Some(value);
        self
    }

    pub fn hidden_key(mut self, value: impl Into<String>) -> Self {
        self.hidden_key = Some(value.into());
        self
    }

    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn key_id(mut self, value: impl Into<String>) -> Self {
        self.key_id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AdminCreatedApiKeyOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`hidden_key`](AdminCreatedApiKeyOutBuilder::hidden_key)
    /// - [`key`](AdminCreatedApiKeyOutBuilder::key)
    /// - [`key_id`](AdminCreatedApiKeyOutBuilder::key_id)
    pub fn build(self) -> Result<AdminCreatedApiKeyOut, BuildError> {
        Ok(AdminCreatedApiKeyOut {
            created_at: self.created_at,
            expiration_date: self.expiration_date,
            hidden_key: self
                .hidden_key
                .ok_or_else(|| BuildError::missing_field("hidden_key"))?,
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            key_id: self
                .key_id
                .ok_or_else(|| BuildError::missing_field("key_id"))?,
            name: self.name,
        })
    }
}
