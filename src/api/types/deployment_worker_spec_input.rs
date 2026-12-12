pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeploymentWorkerSpecInput {
    /// Mistral Cloud archive to build the worker from instead of a repository. The archive is the whole build context: 'dockerfile_path' is relative to its root, and 'build_directory' must be unset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archive_id: Option<String>,
    /// Deprecated: set 'build_directory', 'dockerfile_path' and 'secrets' on the spec instead. Each field set here must match the field of the same name on the spec when both are set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backend_spec: Option<DeploymentMistralCloudBackendSpec>,
    /// Docker build context, as a path in the repo. Defaults to the repo root.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub build_directory: Option<String>,
    /// Path to the Dockerfile, relative to 'build_directory'. Defaults to 'Dockerfile'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dockerfile_path: Option<String>,
    /// Deprecated alias of 'repository_url' for a GitHub repository. Set only 'repository_url'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub github_url: Option<String>,
    /// Repository to build the worker from, set instead of 'archive_id': a GitHub repository (`https://github.com/&lt;owner&gt;/&lt;repo&gt;`) or a repository on the Mistral git server (`https://api.globalaegis.net/v1/git/&lt;workspace&gt;/&lt;repo&gt;.git`). On the git server you must be able to read the repository; the worker builds from an archive of 'revision' and 'build_directory'.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repository_url: Option<String>,
    /// Workspace roles, by name, that the deployment's service account holds beyond `workflow_executor`. Granted only if the deploying user holds them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requested_roles: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
    /// Secrets to bind to the worker, as 'secret:workspace:&lt;NAME&gt;' references. Each is available during build and run: as a Dockerfile build arg (declare a matching 'ARG') and as an env var. On update, the field carries the complete set: send the full list to rebind, an empty list to unbind all, omit it to leave the bindings unchanged.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secrets: Option<Vec<DeploymentSecretBinding>>,
}

impl DeploymentWorkerSpecInput {
    pub fn builder() -> DeploymentWorkerSpecInputBuilder {
        <DeploymentWorkerSpecInputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeploymentWorkerSpecInputBuilder {
    archive_id: Option<String>,
    backend_spec: Option<DeploymentMistralCloudBackendSpec>,
    build_directory: Option<String>,
    dockerfile_path: Option<String>,
    github_url: Option<String>,
    repository_url: Option<String>,
    requested_roles: Option<Vec<String>>,
    revision: Option<String>,
    secrets: Option<Vec<DeploymentSecretBinding>>,
}

impl DeploymentWorkerSpecInputBuilder {
    pub fn archive_id(mut self, value: impl Into<String>) -> Self {
        self.archive_id = Some(value.into());
        self
    }

    pub fn backend_spec(mut self, value: DeploymentMistralCloudBackendSpec) -> Self {
        self.backend_spec = Some(value);
        self
    }

    pub fn build_directory(mut self, value: impl Into<String>) -> Self {
        self.build_directory = Some(value.into());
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

    pub fn repository_url(mut self, value: impl Into<String>) -> Self {
        self.repository_url = Some(value.into());
        self
    }

    pub fn requested_roles(mut self, value: Vec<String>) -> Self {
        self.requested_roles = Some(value);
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

    /// Consumes the builder and constructs a [`DeploymentWorkerSpecInput`].
    pub fn build(self) -> Result<DeploymentWorkerSpecInput, BuildError> {
        Ok(DeploymentWorkerSpecInput {
            archive_id: self.archive_id,
            backend_spec: self.backend_spec,
            build_directory: self.build_directory,
            dockerfile_path: self.dockerfile_path,
            github_url: self.github_url,
            repository_url: self.repository_url,
            requested_roles: self.requested_roles,
            revision: self.revision,
            secrets: self.secrets,
        })
    }
}
