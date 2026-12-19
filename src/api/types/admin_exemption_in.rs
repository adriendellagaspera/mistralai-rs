pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AdminExemptionIn {
    /// Who is exempt: a user, from the default every user gets and their groups' limits for each member; an API key, from the default every API key gets; or each member of a user group, from the default every user gets.
    pub target: ExemptionTarget,
}

impl AdminExemptionIn {
    pub fn builder() -> AdminExemptionInBuilder {
        <AdminExemptionInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminExemptionInBuilder {
    target: Option<ExemptionTarget>,
}

impl AdminExemptionInBuilder {
    pub fn target(mut self, value: ExemptionTarget) -> Self {
        self.target = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AdminExemptionIn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`target`](AdminExemptionInBuilder::target)
    pub fn build(self) -> Result<AdminExemptionIn, BuildError> {
        Ok(AdminExemptionIn {
            target: self
                .target
                .ok_or_else(|| BuildError::missing_field("target"))?,
        })
    }
}
