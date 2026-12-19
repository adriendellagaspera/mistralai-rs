pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SeatsUseJson {
    /// On the API budget, in the budget currency. Null when the plan gives no month per seat on it.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub api: Option<f64>,
    /// On the Vibe budget, as `api`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub vibe: Option<f64>,
}

impl SeatsUseJson {
    pub fn builder() -> SeatsUseJsonBuilder {
        <SeatsUseJsonBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SeatsUseJsonBuilder {
    api: Option<f64>,
    vibe: Option<f64>,
}

impl SeatsUseJsonBuilder {
    pub fn api(mut self, value: f64) -> Self {
        self.api = Some(value);
        self
    }

    pub fn vibe(mut self, value: f64) -> Self {
        self.vibe = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SeatsUseJson`].
    pub fn build(self) -> Result<SeatsUseJson, BuildError> {
        Ok(SeatsUseJson {
            api: self.api,
            vibe: self.vibe,
        })
    }
}
