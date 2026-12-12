pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ConnectorErrorCode {
    ConnectorsCountLimitReached,
    CredentialsRejected,
    OauthClientRegistrationFailed,
    ServerUnreachable,
    CustomConnectorsDisabled,
    ConnectorInAnotherWorkspace,
    ConnectionInAnotherWorkspace,
    SharedConnectorUrlsLocked,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ConnectorErrorCode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::ConnectorsCountLimitReached => {
                serializer.serialize_str("connectors_count_limit_reached")
            }
            Self::CredentialsRejected => serializer.serialize_str("credentials_rejected"),
            Self::OauthClientRegistrationFailed => {
                serializer.serialize_str("oauth_client_registration_failed")
            }
            Self::ServerUnreachable => serializer.serialize_str("server_unreachable"),
            Self::CustomConnectorsDisabled => {
                serializer.serialize_str("custom_connectors_disabled")
            }
            Self::ConnectorInAnotherWorkspace => {
                serializer.serialize_str("connector_in_another_workspace")
            }
            Self::ConnectionInAnotherWorkspace => {
                serializer.serialize_str("connection_in_another_workspace")
            }
            Self::SharedConnectorUrlsLocked => {
                serializer.serialize_str("shared_connector_urls_locked")
            }
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ConnectorErrorCode {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "connectors_count_limit_reached" => Ok(Self::ConnectorsCountLimitReached),
            "credentials_rejected" => Ok(Self::CredentialsRejected),
            "oauth_client_registration_failed" => Ok(Self::OauthClientRegistrationFailed),
            "server_unreachable" => Ok(Self::ServerUnreachable),
            "custom_connectors_disabled" => Ok(Self::CustomConnectorsDisabled),
            "connector_in_another_workspace" => Ok(Self::ConnectorInAnotherWorkspace),
            "connection_in_another_workspace" => Ok(Self::ConnectionInAnotherWorkspace),
            "shared_connector_urls_locked" => Ok(Self::SharedConnectorUrlsLocked),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ConnectorErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ConnectorsCountLimitReached => write!(f, "connectors_count_limit_reached"),
            Self::CredentialsRejected => write!(f, "credentials_rejected"),
            Self::OauthClientRegistrationFailed => write!(f, "oauth_client_registration_failed"),
            Self::ServerUnreachable => write!(f, "server_unreachable"),
            Self::CustomConnectorsDisabled => write!(f, "custom_connectors_disabled"),
            Self::ConnectorInAnotherWorkspace => write!(f, "connector_in_another_workspace"),
            Self::ConnectionInAnotherWorkspace => write!(f, "connection_in_another_workspace"),
            Self::SharedConnectorUrlsLocked => write!(f, "shared_connector_urls_locked"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
