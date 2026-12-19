pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AppliedLimitsOut {
    /// The limits that hold the user, with the user's own usage: their own limits (or exemption), else their groups' allowances for each member, else the default every user gets, window by window.
    #[serde(default)]
    pub limits: Vec<AdminAppliedLimitOut>,
}

impl AppliedLimitsOut {
    pub fn builder() -> AppliedLimitsOutBuilder {
        <AppliedLimitsOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AppliedLimitsOutBuilder {
    limits: Option<Vec<AdminAppliedLimitOut>>,
}

impl AppliedLimitsOutBuilder {
    pub fn limits(mut self, value: Vec<AdminAppliedLimitOut>) -> Self {
        self.limits = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AppliedLimitsOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`limits`](AppliedLimitsOutBuilder::limits)
    pub fn build(self) -> Result<AppliedLimitsOut, BuildError> {
        Ok(AppliedLimitsOut {
            limits: self
                .limits
                .ok_or_else(|| BuildError::missing_field("limits"))?,
        })
    }
}
