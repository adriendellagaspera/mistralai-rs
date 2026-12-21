pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum UpdateHttpConnectorRequestAuthMethodsItem {
    HttpConnectorAuthMethod(HttpConnectorAuthMethod),

    AuthenticationMethodCreateOrUpdateRequest(AuthenticationMethodCreateOrUpdateRequest),
}

impl UpdateHttpConnectorRequestAuthMethodsItem {
    pub fn is_http_connector_auth_method(&self) -> bool {
        matches!(self, Self::HttpConnectorAuthMethod(_))
    }

    pub fn is_authentication_method_create_or_update_request(&self) -> bool {
        matches!(self, Self::AuthenticationMethodCreateOrUpdateRequest(_))
    }

    pub fn as_http_connector_auth_method(&self) -> Option<&HttpConnectorAuthMethod> {
        match self {
            Self::HttpConnectorAuthMethod(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_http_connector_auth_method(self) -> Option<HttpConnectorAuthMethod> {
        match self {
            Self::HttpConnectorAuthMethod(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_authentication_method_create_or_update_request(
        &self,
    ) -> Option<&AuthenticationMethodCreateOrUpdateRequest> {
        match self {
            Self::AuthenticationMethodCreateOrUpdateRequest(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_authentication_method_create_or_update_request(
        self,
    ) -> Option<AuthenticationMethodCreateOrUpdateRequest> {
        match self {
            Self::AuthenticationMethodCreateOrUpdateRequest(value) => Some(value),
            _ => None,
        }
    }
}

impl fmt::Display for UpdateHttpConnectorRequestAuthMethodsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HttpConnectorAuthMethod(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
            Self::AuthenticationMethodCreateOrUpdateRequest(value) => write!(
                f,
                "{}",
                serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))
            ),
        }
    }
}
