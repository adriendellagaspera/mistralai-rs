pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum DocumentNotFoundResponseType {
    #[serde(rename = "document_not_found")]
    DocumentNotFound,
}
impl fmt::Display for DocumentNotFoundResponseType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::DocumentNotFound => "document_not_found",
        };
        write!(f, "{}", s)
    }
}
