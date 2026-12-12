pub use crate::prelude::*;

/// An empty archive, and where to upload the tarball a managed deployment then builds from.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct DeploymentArchiveUploadResponse {
    /// Pass it as the spec's `archive_id` once the upload has finished.
    #[serde(default)]
    pub archive_id: String,
    /// Headers the PUT must send for the signed URL to accept it.
    #[serde(default)]
    pub upload_headers: HashMap<String, String>,
    /// A signed URL to PUT the tarball to. It grants write access, so keep it secret.
    #[serde(default)]
    pub upload_url: String,
}

impl DeploymentArchiveUploadResponse {
    pub fn builder() -> DeploymentArchiveUploadResponseBuilder {
        <DeploymentArchiveUploadResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeploymentArchiveUploadResponseBuilder {
    archive_id: Option<String>,
    upload_headers: Option<HashMap<String, String>>,
    upload_url: Option<String>,
}

impl DeploymentArchiveUploadResponseBuilder {
    pub fn archive_id(mut self, value: impl Into<String>) -> Self {
        self.archive_id = Some(value.into());
        self
    }

    pub fn upload_headers(mut self, value: HashMap<String, String>) -> Self {
        self.upload_headers = Some(value);
        self
    }

    pub fn upload_url(mut self, value: impl Into<String>) -> Self {
        self.upload_url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DeploymentArchiveUploadResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`archive_id`](DeploymentArchiveUploadResponseBuilder::archive_id)
    /// - [`upload_headers`](DeploymentArchiveUploadResponseBuilder::upload_headers)
    /// - [`upload_url`](DeploymentArchiveUploadResponseBuilder::upload_url)
    pub fn build(self) -> Result<DeploymentArchiveUploadResponse, BuildError> {
        Ok(DeploymentArchiveUploadResponse {
            archive_id: self
                .archive_id
                .ok_or_else(|| BuildError::missing_field("archive_id"))?,
            upload_headers: self
                .upload_headers
                .ok_or_else(|| BuildError::missing_field("upload_headers"))?,
            upload_url: self
                .upload_url
                .ok_or_else(|| BuildError::missing_field("upload_url"))?,
        })
    }
}
