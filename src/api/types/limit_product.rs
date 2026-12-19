pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LimitProduct {
    All,
    Api,
    VibeAndStudio,
    VibeCode,
    VibeWork,
    AiStudio,
    Agents,
    Workflows,
    DocumentLibrary,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for LimitProduct {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::All => serializer.serialize_str("all"),
            Self::Api => serializer.serialize_str("api"),
            Self::VibeAndStudio => serializer.serialize_str("vibe_and_studio"),
            Self::VibeCode => serializer.serialize_str("vibe_code"),
            Self::VibeWork => serializer.serialize_str("vibe_work"),
            Self::AiStudio => serializer.serialize_str("ai_studio"),
            Self::Agents => serializer.serialize_str("agents"),
            Self::Workflows => serializer.serialize_str("workflows"),
            Self::DocumentLibrary => serializer.serialize_str("document_library"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for LimitProduct {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "all" => Ok(Self::All),
            "api" => Ok(Self::Api),
            "vibe_and_studio" => Ok(Self::VibeAndStudio),
            "vibe_code" => Ok(Self::VibeCode),
            "vibe_work" => Ok(Self::VibeWork),
            "ai_studio" => Ok(Self::AiStudio),
            "agents" => Ok(Self::Agents),
            "workflows" => Ok(Self::Workflows),
            "document_library" => Ok(Self::DocumentLibrary),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for LimitProduct {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::All => write!(f, "all"),
            Self::Api => write!(f, "api"),
            Self::VibeAndStudio => write!(f, "vibe_and_studio"),
            Self::VibeCode => write!(f, "vibe_code"),
            Self::VibeWork => write!(f, "vibe_work"),
            Self::AiStudio => write!(f, "ai_studio"),
            Self::Agents => write!(f, "agents"),
            Self::Workflows => write!(f, "workflows"),
            Self::DocumentLibrary => write!(f, "document_library"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
