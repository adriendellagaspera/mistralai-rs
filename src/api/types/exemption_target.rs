pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ExemptionTarget {
    /// The user, API key or user group.
    #[serde(default)]
    pub id: String,
    /// Who is exempt: a `user`, an `api_key`, or each member of a `user_group`.
    pub r#type: ExemptionTargetType,
}

impl ExemptionTarget {
    pub fn builder() -> ExemptionTargetBuilder {
        <ExemptionTargetBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ExemptionTargetBuilder {
    id: Option<String>,
    r#type: Option<ExemptionTargetType>,
}

impl ExemptionTargetBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: ExemptionTargetType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ExemptionTarget`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](ExemptionTargetBuilder::id)
    /// - [`r#type`](ExemptionTargetBuilder::r#type)
    pub fn build(self) -> Result<ExemptionTarget, BuildError> {
        Ok(ExemptionTarget {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
