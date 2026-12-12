pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AdminLimitUpdateIn {
    /// The new limit, a whole amount in the limit's currency. Left out: unchanged. An exemption has no amount to change: delete it, then create a limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<i64>,
    /// Left out: unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_admins: Option<bool>,
    /// Left out: unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_user: Option<bool>,
}

impl AdminLimitUpdateIn {
    pub fn builder() -> AdminLimitUpdateInBuilder {
        <AdminLimitUpdateInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminLimitUpdateInBuilder {
    amount: Option<i64>,
    email_admins: Option<bool>,
    email_user: Option<bool>,
}

impl AdminLimitUpdateInBuilder {
    pub fn amount(mut self, value: i64) -> Self {
        self.amount = Some(value);
        self
    }

    pub fn email_admins(mut self, value: bool) -> Self {
        self.email_admins = Some(value);
        self
    }

    pub fn email_user(mut self, value: bool) -> Self {
        self.email_user = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AdminLimitUpdateIn`].
    pub fn build(self) -> Result<AdminLimitUpdateIn, BuildError> {
        Ok(AdminLimitUpdateIn {
            amount: self.amount,
            email_admins: self.email_admins,
            email_user: self.email_user,
        })
    }
}
