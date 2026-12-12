pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateDeploymentArchiveRequest {
    /// Size of the gzipped tar in bytes, at most 256 MiB. The upload URL accepts exactly this size.
    #[serde(default)]
    pub size: i64,
}

impl CreateDeploymentArchiveRequest {
    pub fn builder() -> CreateDeploymentArchiveRequestBuilder {
        <CreateDeploymentArchiveRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateDeploymentArchiveRequestBuilder {
    size: Option<i64>,
}

impl CreateDeploymentArchiveRequestBuilder {
    pub fn size(mut self, value: i64) -> Self {
        self.size = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateDeploymentArchiveRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`size`](CreateDeploymentArchiveRequestBuilder::size)
    pub fn build(self) -> Result<CreateDeploymentArchiveRequest, BuildError> {
        Ok(CreateDeploymentArchiveRequest {
            size: self.size.ok_or_else(|| BuildError::missing_field("size"))?,
        })
    }
}
