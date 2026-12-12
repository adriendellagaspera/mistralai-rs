pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeleteInviteOut {
    /// Deletion result message.
    #[serde(default)]
    pub message: String,
}

impl DeleteInviteOut {
    pub fn builder() -> DeleteInviteOutBuilder {
        <DeleteInviteOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeleteInviteOutBuilder {
    message: Option<String>,
}

impl DeleteInviteOutBuilder {
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DeleteInviteOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`message`](DeleteInviteOutBuilder::message)
    pub fn build(self) -> Result<DeleteInviteOut, BuildError> {
        Ok(DeleteInviteOut {
            message: self
                .message
                .ok_or_else(|| BuildError::missing_field("message"))?,
        })
    }
}
