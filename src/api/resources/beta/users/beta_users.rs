use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct UsersClient {
    pub http_client: HttpClient,
}

impl UsersClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Get Identity
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use mistralai_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = Mistral::new(config).expect("Failed to build client");
    ///     client.beta.users.get_identity(None).await;
    /// }
    /// ```
    pub async fn get_identity(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<UserIdentity, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v1/users/me", None, None, options)
            .await
    }

    /// List every organization the authenticated user is a member of.
    ///
    /// Identity-only: the caller need not have selected an organization, so this
    /// reads only the user and never scopes by the active org.
    ///
    /// # Arguments
    ///
    /// * `offset` - Number of organizations to skip before returning results.
    /// * `limit` - Maximum number of organizations to return.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use mistralai_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = Mistral::new(config).expect("Failed to build client");
    ///     client
    ///         .beta
    ///         .users
    ///         .list_organizations(
    ///             &ListOrganizationsQueryRequest {
    ///                 offset: Some(0),
    ///                 limit: Some(100),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list_organizations(
        &self,
        request: &ListOrganizationsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ListOrganizationsResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v1/users/me/organizations",
                None,
                QueryBuilder::new()
                    .int("offset", request.offset.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    /// List every workspace the authenticated user can act in, across all their
    /// organizations, each tagged with the organization it belongs to.
    ///
    /// Access is the same rule the auth middleware enforces on a request that
    /// names a workspace: an organization admin reaches every workspace in that
    /// organization, anyone else reaches the ones held directly or through a
    /// group, including grants inherited from an ancestor group.
    ///
    /// # Arguments
    ///
    /// * `organization_id` - Return only workspaces belonging to this organization.
    /// * `offset` - Number of workspaces to skip before returning results.
    /// * `limit` - Maximum number of workspaces to return.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use mistralai_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = Mistral::new(config).expect("Failed to build client");
    ///     client
    ///         .beta
    ///         .users
    ///         .list_workspaces(
    ///             &BetaUsersListWorkspacesQueryRequest {
    ///                 offset: Some(0),
    ///                 limit: Some(100),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list_workspaces(
        &self,
        request: &BetaUsersListWorkspacesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ListWorkspacesResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "v1/users/me/workspaces",
                None,
                QueryBuilder::new()
                    .serialize("organization_id", request.organization_id.clone())
                    .int("offset", request.offset.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Return the authenticated caller's identity.
    ///
    /// Principal-agnostic: resolves both users and service accounts.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use mistralai_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = Mistral::new(config).expect("Failed to build client");
    ///     client.beta.users.whoami(None).await;
    /// }
    /// ```
    pub async fn whoami(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<WhoamiResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "v1/whoami", None, None, options)
            .await
    }
}
