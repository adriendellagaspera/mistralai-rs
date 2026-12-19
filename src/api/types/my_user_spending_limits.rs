pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MyUserSpendingLimits {
    /// Whether an exemption, the user's own or a group's, frees them from the default every user gets, with no limit of their own instead.
    #[serde(default)]
    pub exempt: bool,
    /// The limits that hold the user.
    #[serde(default)]
    pub limits: Vec<MySpendingLimit>,
}

impl MyUserSpendingLimits {
    pub fn builder() -> MyUserSpendingLimitsBuilder {
        <MyUserSpendingLimitsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MyUserSpendingLimitsBuilder {
    exempt: Option<bool>,
    limits: Option<Vec<MySpendingLimit>>,
}

impl MyUserSpendingLimitsBuilder {
    pub fn exempt(mut self, value: bool) -> Self {
        self.exempt = Some(value);
        self
    }

    pub fn limits(mut self, value: Vec<MySpendingLimit>) -> Self {
        self.limits = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MyUserSpendingLimits`].
    /// This method will fail if any of the following fields are not set:
    /// - [`exempt`](MyUserSpendingLimitsBuilder::exempt)
    /// - [`limits`](MyUserSpendingLimitsBuilder::limits)
    pub fn build(self) -> Result<MyUserSpendingLimits, BuildError> {
        Ok(MyUserSpendingLimits {
            exempt: self
                .exempt
                .ok_or_else(|| BuildError::missing_field("exempt"))?,
            limits: self
                .limits
                .ok_or_else(|| BuildError::missing_field("limits"))?,
        })
    }
}
