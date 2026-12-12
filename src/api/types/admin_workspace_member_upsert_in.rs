pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AdminWorkspaceMemberUpsertIn {
    /// Workspace members to add or update. 'roles' or 'role_names' replace the member's roles; 'add_*' and 'remove_*' change them without touching the others.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub members: Option<Vec<AdminWorkspaceMemberUpsertSingleIn>>,
}

impl AdminWorkspaceMemberUpsertIn {
    pub fn builder() -> AdminWorkspaceMemberUpsertInBuilder {
        <AdminWorkspaceMemberUpsertInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminWorkspaceMemberUpsertInBuilder {
    members: Option<Vec<AdminWorkspaceMemberUpsertSingleIn>>,
}

impl AdminWorkspaceMemberUpsertInBuilder {
    pub fn members(mut self, value: Vec<AdminWorkspaceMemberUpsertSingleIn>) -> Self {
        self.members = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AdminWorkspaceMemberUpsertIn`].
    pub fn build(self) -> Result<AdminWorkspaceMemberUpsertIn, BuildError> {
        Ok(AdminWorkspaceMemberUpsertIn {
            members: self.members,
        })
    }
}
