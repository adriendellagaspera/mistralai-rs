pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SignalInvocationBody {
    /// Cleartext technical values (ids, flags) for the code this call runs, read with `get_call_context()`. Not covered by payload encryption: never put customer content here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_context: Option<HashMap<String, Option<SignalInvocationBodyCallContextValue>>>,
    /// Input data for the signal, matching its schema
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<HashMap<String, serde_json::Value>>,
    /// The name of the signal to send
    #[serde(default)]
    pub name: String,
}

impl SignalInvocationBody {
    pub fn builder() -> SignalInvocationBodyBuilder {
        <SignalInvocationBodyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SignalInvocationBodyBuilder {
    call_context: Option<HashMap<String, Option<SignalInvocationBodyCallContextValue>>>,
    input: Option<HashMap<String, serde_json::Value>>,
    name: Option<String>,
}

impl SignalInvocationBodyBuilder {
    pub fn call_context(
        mut self,
        value: HashMap<String, Option<SignalInvocationBodyCallContextValue>>,
    ) -> Self {
        self.call_context = Some(value);
        self
    }

    pub fn input(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.input = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SignalInvocationBody`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](SignalInvocationBodyBuilder::name)
    pub fn build(self) -> Result<SignalInvocationBody, BuildError> {
        Ok(SignalInvocationBody {
            call_context: self.call_context,
            input: self.input,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
