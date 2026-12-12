pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateInvocationBody {
    /// Cleartext technical values (ids, flags) for the code this call runs, read with `get_call_context()`. Not covered by payload encryption: never put customer content here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub call_context: Option<HashMap<String, Option<UpdateInvocationBodyCallContextValue>>>,
    /// Input data for the update, matching its schema
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<UpdateInvocationBodyInput>,
    /// The name of the update to request
    #[serde(default)]
    pub name: String,
}

impl UpdateInvocationBody {
    pub fn builder() -> UpdateInvocationBodyBuilder {
        <UpdateInvocationBodyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateInvocationBodyBuilder {
    call_context: Option<HashMap<String, Option<UpdateInvocationBodyCallContextValue>>>,
    input: Option<UpdateInvocationBodyInput>,
    name: Option<String>,
}

impl UpdateInvocationBodyBuilder {
    pub fn call_context(
        mut self,
        value: HashMap<String, Option<UpdateInvocationBodyCallContextValue>>,
    ) -> Self {
        self.call_context = Some(value);
        self
    }

    pub fn input(mut self, value: UpdateInvocationBodyInput) -> Self {
        self.input = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateInvocationBody`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](UpdateInvocationBodyBuilder::name)
    pub fn build(self) -> Result<UpdateInvocationBody, BuildError> {
        Ok(UpdateInvocationBody {
            call_context: self.call_context,
            input: self.input,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
