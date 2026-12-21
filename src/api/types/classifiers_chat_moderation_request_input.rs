pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum ChatModerationRequestInput {
    ModerationMessageList(Vec<ModerationMessage>),

    BatchModerationMessageListList(Vec<Vec<BatchModerationMessage>>),
}

impl ChatModerationRequestInput {
    pub fn is_moderation_message_list(&self) -> bool {
        matches!(self, Self::ModerationMessageList(_))
    }

    pub fn is_batch_moderation_message_list_list(&self) -> bool {
        matches!(self, Self::BatchModerationMessageListList(_))
    }

    pub fn as_moderation_message_list(&self) -> Option<&Vec<ModerationMessage>> {
        match self {
            Self::ModerationMessageList(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_moderation_message_list(self) -> Option<Vec<ModerationMessage>> {
        match self {
            Self::ModerationMessageList(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_batch_moderation_message_list_list(
        &self,
    ) -> Option<&Vec<Vec<BatchModerationMessage>>> {
        match self {
            Self::BatchModerationMessageListList(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_batch_moderation_message_list_list(
        self,
    ) -> Option<Vec<Vec<BatchModerationMessage>>> {
        match self {
            Self::BatchModerationMessageListList(value) => Some(value),
            _ => None,
        }
    }
}
