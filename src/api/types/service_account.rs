pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ServiceAccount {
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    #[serde(default)]
    pub customer_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub deleted_at: Option<DateTime<FixedOffset>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default)]
    pub id: String,
    pub kind: ServiceAccountKind,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub organization_id: String,
    /// ID of the user or service account (see owner_type) who sponsored the service account, if any. Recorded at creation and not updated afterwards, so it may name a user who has since left the organization or a service account that has since been deleted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_id: Option<String>,
    /// Whether owner_id names a user or a service account; null when there is no owner.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_type: Option<PrincipalType>,
    /// Workspace role UUIDs the service account holds, when the caller may see them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role_ids: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub suspended_at: Option<DateTime<FixedOffset>>,
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub updated_at: DateTime<FixedOffset>,
    #[serde(default)]
    pub workspace_id: String,
}

impl ServiceAccount {
    pub fn builder() -> ServiceAccountBuilder {
        <ServiceAccountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ServiceAccountBuilder {
    created_at: Option<DateTime<FixedOffset>>,
    customer_id: Option<String>,
    deleted_at: Option<DateTime<FixedOffset>>,
    description: Option<String>,
    id: Option<String>,
    kind: Option<ServiceAccountKind>,
    name: Option<String>,
    organization_id: Option<String>,
    owner_id: Option<String>,
    owner_type: Option<PrincipalType>,
    role_ids: Option<Vec<String>>,
    suspended_at: Option<DateTime<FixedOffset>>,
    updated_at: Option<DateTime<FixedOffset>>,
    workspace_id: Option<String>,
}

impl ServiceAccountBuilder {
    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn customer_id(mut self, value: impl Into<String>) -> Self {
        self.customer_id = Some(value.into());
        self
    }

    pub fn deleted_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.deleted_at = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn kind(mut self, value: ServiceAccountKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn organization_id(mut self, value: impl Into<String>) -> Self {
        self.organization_id = Some(value.into());
        self
    }

    pub fn owner_id(mut self, value: impl Into<String>) -> Self {
        self.owner_id = Some(value.into());
        self
    }

    pub fn owner_type(mut self, value: PrincipalType) -> Self {
        self.owner_type = Some(value);
        self
    }

    pub fn role_ids(mut self, value: Vec<String>) -> Self {
        self.role_ids = Some(value);
        self
    }

    pub fn suspended_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.suspended_at = Some(value);
        self
    }

    pub fn updated_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.updated_at = Some(value);
        self
    }

    pub fn workspace_id(mut self, value: impl Into<String>) -> Self {
        self.workspace_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ServiceAccount`].
    /// This method will fail if any of the following fields are not set:
    /// - [`created_at`](ServiceAccountBuilder::created_at)
    /// - [`customer_id`](ServiceAccountBuilder::customer_id)
    /// - [`id`](ServiceAccountBuilder::id)
    /// - [`kind`](ServiceAccountBuilder::kind)
    /// - [`name`](ServiceAccountBuilder::name)
    /// - [`organization_id`](ServiceAccountBuilder::organization_id)
    /// - [`updated_at`](ServiceAccountBuilder::updated_at)
    /// - [`workspace_id`](ServiceAccountBuilder::workspace_id)
    pub fn build(self) -> Result<ServiceAccount, BuildError> {
        Ok(ServiceAccount {
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            customer_id: self
                .customer_id
                .ok_or_else(|| BuildError::missing_field("customer_id"))?,
            deleted_at: self.deleted_at,
            description: self.description,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            organization_id: self
                .organization_id
                .ok_or_else(|| BuildError::missing_field("organization_id"))?,
            owner_id: self.owner_id,
            owner_type: self.owner_type,
            role_ids: self.role_ids,
            suspended_at: self.suspended_at,
            updated_at: self
                .updated_at
                .ok_or_else(|| BuildError::missing_field("updated_at"))?,
            workspace_id: self
                .workspace_id
                .ok_or_else(|| BuildError::missing_field("workspace_id"))?,
        })
    }
}
