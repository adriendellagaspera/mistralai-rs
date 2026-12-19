pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EmptyFilterGroupResponse {}

impl EmptyFilterGroupResponse {
    pub fn builder() -> EmptyFilterGroupResponseBuilder {
        <EmptyFilterGroupResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EmptyFilterGroupResponseBuilder {}

impl EmptyFilterGroupResponseBuilder {
    /// Consumes the builder and constructs a [`EmptyFilterGroupResponse`].
    pub fn build(self) -> Result<EmptyFilterGroupResponse, BuildError> {
        Ok(EmptyFilterGroupResponse {})
    }
}
