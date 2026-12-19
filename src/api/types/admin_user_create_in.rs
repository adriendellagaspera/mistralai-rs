pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AdminUserCreateIn {
    /// Email address of the user to create.
    #[serde(default)]
    pub email: String,
    /// First name of the user to create.
    #[serde(default)]
    pub first_name: String,
    /// Last name of the user to create.
    #[serde(default)]
    pub last_name: String,
    /// Deprecated legacy single role value, kept for backward compatibility. Mutually exclusive with 'role_name'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<AdminUserCreateInRole>,
    /// Deprecated single role name, kept for backward compatibility. Mutually exclusive with 'role'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role_name: Option<AdminUserCreateInRoleName>,
    /// Simplified role names to assign. Mutually exclusive with 'roles'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role_names: Option<Vec<AdminUserCreateInRoleNamesItem>>,
    /// Role values to assign. Mutually exclusive with 'role_names'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub roles: Option<AdminUserCreateInRoles>,
    /// Product seats to assign to the user.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription_types: Option<Vec<AdminUserCreateInSubscriptionTypesItem>>,
}

impl AdminUserCreateIn {
    pub fn builder() -> AdminUserCreateInBuilder {
        <AdminUserCreateInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminUserCreateInBuilder {
    email: Option<String>,
    first_name: Option<String>,
    last_name: Option<String>,
    role: Option<AdminUserCreateInRole>,
    role_name: Option<AdminUserCreateInRoleName>,
    role_names: Option<Vec<AdminUserCreateInRoleNamesItem>>,
    roles: Option<AdminUserCreateInRoles>,
    subscription_types: Option<Vec<AdminUserCreateInSubscriptionTypesItem>>,
}

impl AdminUserCreateInBuilder {
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn first_name(mut self, value: impl Into<String>) -> Self {
        self.first_name = Some(value.into());
        self
    }

    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }

    pub fn role(mut self, value: AdminUserCreateInRole) -> Self {
        self.role = Some(value);
        self
    }

    pub fn role_name(mut self, value: AdminUserCreateInRoleName) -> Self {
        self.role_name = Some(value);
        self
    }

    pub fn role_names(mut self, value: Vec<AdminUserCreateInRoleNamesItem>) -> Self {
        self.role_names = Some(value);
        self
    }

    pub fn roles(mut self, value: AdminUserCreateInRoles) -> Self {
        self.roles = Some(value);
        self
    }

    pub fn subscription_types(
        mut self,
        value: Vec<AdminUserCreateInSubscriptionTypesItem>,
    ) -> Self {
        self.subscription_types = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AdminUserCreateIn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`email`](AdminUserCreateInBuilder::email)
    /// - [`first_name`](AdminUserCreateInBuilder::first_name)
    /// - [`last_name`](AdminUserCreateInBuilder::last_name)
    pub fn build(self) -> Result<AdminUserCreateIn, BuildError> {
        Ok(AdminUserCreateIn {
            email: self
                .email
                .ok_or_else(|| BuildError::missing_field("email"))?,
            first_name: self
                .first_name
                .ok_or_else(|| BuildError::missing_field("first_name"))?,
            last_name: self
                .last_name
                .ok_or_else(|| BuildError::missing_field("last_name"))?,
            role: self.role,
            role_name: self.role_name,
            role_names: self.role_names,
            roles: self.roles,
            subscription_types: self.subscription_types,
        })
    }
}
