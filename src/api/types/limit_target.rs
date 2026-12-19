pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct LimitTarget {
    /// `user_group` only, and required for it: `pool` when the members share the limit, `per_member` when each member gets it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_kind: Option<GroupLimitKind>,
    /// The workspace, user group, user or API key. Required for those types, left out for the others.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// What the limit applies to: `organization`, a `workspace`, a `user_group`, a `user` or an `api_key`, or the default `every_user` or `every_api_key` gets (each user or key without a limit of their own; the default every API key gets is on `api` usage only).
    pub r#type: TargetType,
}

impl LimitTarget {
    pub fn builder() -> LimitTargetBuilder {
        <LimitTargetBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct LimitTargetBuilder {
    group_kind: Option<GroupLimitKind>,
    id: Option<String>,
    r#type: Option<TargetType>,
}

impl LimitTargetBuilder {
    pub fn group_kind(mut self, value: GroupLimitKind) -> Self {
        self.group_kind = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: TargetType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`LimitTarget`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](LimitTargetBuilder::r#type)
    pub fn build(self) -> Result<LimitTarget, BuildError> {
        Ok(LimitTarget {
            group_kind: self.group_kind,
            id: self.id,
            r#type: self
                .r#type
                .ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
