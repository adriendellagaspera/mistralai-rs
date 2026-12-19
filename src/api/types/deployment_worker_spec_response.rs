pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DeploymentWorkerSpecResponse {
    /// Archive the worker builds from, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archive_id: Option<String>,
    /// Deprecated: read 'build_directory', 'dockerfile_path' and 'secrets' on the spec instead. Always 'mistral_cloud'.
    pub backend_spec: DeploymentWorkerSpecResponseBackendSpec,
    /// Docker build context, as a path in the repo. Defaults to the repo root.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub build_directory: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commit: Option<GitCommitMetadata>,
    /// Path to the Dockerfile, relative to 'build_directory'. Defaults to 'Dockerfile'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dockerfile_path: Option<String>,
    /// Deprecated: read 'repository_url'. The GitHub repository the worker builds from, empty for any other source.
    #[serde(default)]
    pub github_url: String,
    /// Prebuilt Docker image the worker runs, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    /// Secret the image is pulled with, as 'secret:workspace:&lt;name&gt;', if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registry_secret: Option<String>,
    /// Repository the worker builds from, on GitHub or the git server, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repository_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requested_roles: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restarted_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
    /// Secrets to bind to the worker, as 'secret:workspace:&lt;NAME&gt;' references. Each is available during build and run: as a Dockerfile build arg (declare a matching 'ARG') and as an env var. On update, the field carries the complete set: send the full list to rebind, an empty list to unbind all, omit it to leave the bindings unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secrets: Option<Vec<DeploymentSecretBinding>>,
    /// Skip initializing git submodules when the builder clones the repository. Set it when the repository has private submodules the build cannot fetch. Applies to a repository source only: an archive is the build context, with no submodules to skip.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip_submodules: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
}

impl DeploymentWorkerSpecResponse {
    pub fn builder() -> DeploymentWorkerSpecResponseBuilder {
        <DeploymentWorkerSpecResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeploymentWorkerSpecResponseBuilder {
    archive_id: Option<String>,
    backend_spec: Option<DeploymentWorkerSpecResponseBackendSpec>,
    build_directory: Option<String>,
    commit: Option<GitCommitMetadata>,
    dockerfile_path: Option<String>,
    github_url: Option<String>,
    image: Option<String>,
    registry_secret: Option<String>,
    repository_url: Option<String>,
    requested_roles: Option<Vec<String>>,
    restarted_at: Option<String>,
    revision: Option<String>,
    secrets: Option<Vec<DeploymentSecretBinding>>,
    skip_submodules: Option<bool>,
    r#type: Option<String>,
}

impl DeploymentWorkerSpecResponseBuilder {
    pub fn archive_id(mut self, value: impl Into<String>) -> Self {
        self.archive_id = Some(value.into());
        self
    }

    pub fn backend_spec(mut self, value: DeploymentWorkerSpecResponseBackendSpec) -> Self {
        self.backend_spec = Some(value);
        self
    }

    pub fn build_directory(mut self, value: impl Into<String>) -> Self {
        self.build_directory = Some(value.into());
        self
    }

    pub fn commit(mut self, value: GitCommitMetadata) -> Self {
        self.commit = Some(value);
        self
    }

    pub fn dockerfile_path(mut self, value: impl Into<String>) -> Self {
        self.dockerfile_path = Some(value.into());
        self
    }

    pub fn github_url(mut self, value: impl Into<String>) -> Self {
        self.github_url = Some(value.into());
        self
    }

    pub fn image(mut self, value: impl Into<String>) -> Self {
        self.image = Some(value.into());
        self
    }

    pub fn registry_secret(mut self, value: impl Into<String>) -> Self {
        self.registry_secret = Some(value.into());
        self
    }

    pub fn repository_url(mut self, value: impl Into<String>) -> Self {
        self.repository_url = Some(value.into());
        self
    }

    pub fn requested_roles(mut self, value: Vec<String>) -> Self {
        self.requested_roles = Some(value);
        self
    }

    pub fn restarted_at(mut self, value: impl Into<String>) -> Self {
        self.restarted_at = Some(value.into());
        self
    }

    pub fn revision(mut self, value: impl Into<String>) -> Self {
        self.revision = Some(value.into());
        self
    }

    pub fn secrets(mut self, value: Vec<DeploymentSecretBinding>) -> Self {
        self.secrets = Some(value);
        self
    }

    pub fn skip_submodules(mut self, value: bool) -> Self {
        self.skip_submodules = Some(value);
        self
    }

    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DeploymentWorkerSpecResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`backend_spec`](DeploymentWorkerSpecResponseBuilder::backend_spec)
    /// - [`github_url`](DeploymentWorkerSpecResponseBuilder::github_url)
    pub fn build(self) -> Result<DeploymentWorkerSpecResponse, BuildError> {
        Ok(DeploymentWorkerSpecResponse {
            archive_id: self.archive_id,
            backend_spec: self
                .backend_spec
                .ok_or_else(|| BuildError::missing_field("backend_spec"))?,
            build_directory: self.build_directory,
            commit: self.commit,
            dockerfile_path: self.dockerfile_path,
            github_url: self
                .github_url
                .ok_or_else(|| BuildError::missing_field("github_url"))?,
            image: self.image,
            registry_secret: self.registry_secret,
            repository_url: self.repository_url,
            requested_roles: self.requested_roles,
            restarted_at: self.restarted_at,
            revision: self.revision,
            secrets: self.secrets,
            skip_submodules: self.skip_submodules,
            r#type: self.r#type,
        })
    }
}
