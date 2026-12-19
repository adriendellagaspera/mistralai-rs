pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SpendingBlocksByProduct {
    /// Why API requests are refused now. `null` when they aren't.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api: Option<SpendingBlock>,
    /// Why requests from Vibe, made with a Vibe API key, are refused now: a limit on all of Vibe or on Vibe Code holds them. `null` when they aren't.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vibe: Option<SpendingBlock>,
}

impl SpendingBlocksByProduct {
    pub fn builder() -> SpendingBlocksByProductBuilder {
        <SpendingBlocksByProductBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SpendingBlocksByProductBuilder {
    api: Option<SpendingBlock>,
    vibe: Option<SpendingBlock>,
}

impl SpendingBlocksByProductBuilder {
    pub fn api(mut self, value: SpendingBlock) -> Self {
        self.api = Some(value);
        self
    }

    pub fn vibe(mut self, value: SpendingBlock) -> Self {
        self.vibe = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SpendingBlocksByProduct`].
    pub fn build(self) -> Result<SpendingBlocksByProduct, BuildError> {
        Ok(SpendingBlocksByProduct {
            api: self.api,
            vibe: self.vibe,
        })
    }
}
