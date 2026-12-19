pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AdminExemptionOut {
    /// The exemption's ID.
    #[serde(default)]
    pub id: String,
    /// Whether Mistral set the exemption: it can't be deleted through this API.
    #[serde(default)]
    pub locked: bool,
    /// Who saved the exemption: their IDs.
    #[serde(default)]
    pub set_by_actor_metadata: HashMap<String, String>,
    /// Who saved the exemption.
    pub set_by_actor_type: ActorType,
    /// When the exemption was saved.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub starts_at: DateTime<FixedOffset>,
    /// Who is exempt.
    pub target: ExemptionTarget,
    /// When the exemption was last saved.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub updated_at: DateTime<FixedOffset>,
}

impl AdminExemptionOut {
    pub fn builder() -> AdminExemptionOutBuilder {
        <AdminExemptionOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AdminExemptionOutBuilder {
    id: Option<String>,
    locked: Option<bool>,
    set_by_actor_metadata: Option<HashMap<String, String>>,
    set_by_actor_type: Option<ActorType>,
    starts_at: Option<DateTime<FixedOffset>>,
    target: Option<ExemptionTarget>,
    updated_at: Option<DateTime<FixedOffset>>,
}

impl AdminExemptionOutBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn locked(mut self, value: bool) -> Self {
        self.locked = Some(value);
        self
    }

    pub fn set_by_actor_metadata(mut self, value: HashMap<String, String>) -> Self {
        self.set_by_actor_metadata = Some(value);
        self
    }

    pub fn set_by_actor_type(mut self, value: ActorType) -> Self {
        self.set_by_actor_type = Some(value);
        self
    }

    pub fn starts_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.starts_at = Some(value);
        self
    }

    pub fn target(mut self, value: ExemptionTarget) -> Self {
        self.target = Some(value);
        self
    }

    pub fn updated_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.updated_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AdminExemptionOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](AdminExemptionOutBuilder::id)
    /// - [`locked`](AdminExemptionOutBuilder::locked)
    /// - [`set_by_actor_metadata`](AdminExemptionOutBuilder::set_by_actor_metadata)
    /// - [`set_by_actor_type`](AdminExemptionOutBuilder::set_by_actor_type)
    /// - [`starts_at`](AdminExemptionOutBuilder::starts_at)
    /// - [`target`](AdminExemptionOutBuilder::target)
    /// - [`updated_at`](AdminExemptionOutBuilder::updated_at)
    pub fn build(self) -> Result<AdminExemptionOut, BuildError> {
        Ok(AdminExemptionOut {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            locked: self
                .locked
                .ok_or_else(|| BuildError::missing_field("locked"))?,
            set_by_actor_metadata: self
                .set_by_actor_metadata
                .ok_or_else(|| BuildError::missing_field("set_by_actor_metadata"))?,
            set_by_actor_type: self
                .set_by_actor_type
                .ok_or_else(|| BuildError::missing_field("set_by_actor_type"))?,
            starts_at: self
                .starts_at
                .ok_or_else(|| BuildError::missing_field("starts_at"))?,
            target: self
                .target
                .ok_or_else(|| BuildError::missing_field("target"))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| BuildError::missing_field("updated_at"))?,
        })
    }
}
