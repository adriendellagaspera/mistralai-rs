pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ExecutionError {
    /// The error code, such as WF_1116
    #[serde(default)]
    pub code: String,
    /// What stopped the execution, and what to do about it
    #[serde(default)]
    pub detail: String,
}

impl ExecutionError {
    pub fn builder() -> ExecutionErrorBuilder {
        <ExecutionErrorBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ExecutionErrorBuilder {
    code: Option<String>,
    detail: Option<String>,
}

impl ExecutionErrorBuilder {
    pub fn code(mut self, value: impl Into<String>) -> Self {
        self.code = Some(value.into());
        self
    }

    pub fn detail(mut self, value: impl Into<String>) -> Self {
        self.detail = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ExecutionError`].
    /// This method will fail if any of the following fields are not set:
    /// - [`code`](ExecutionErrorBuilder::code)
    /// - [`detail`](ExecutionErrorBuilder::detail)
    pub fn build(self) -> Result<ExecutionError, BuildError> {
        Ok(ExecutionError {
            code: self.code.ok_or_else(|| BuildError::missing_field("code"))?,
            detail: self
                .detail
                .ok_or_else(|| BuildError::missing_field("detail"))?,
        })
    }
}
