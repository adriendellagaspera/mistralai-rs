use mistralai_sdk::{
    ChatCommand, ClientConfig, CompleteChatRequestMessagesItem, Mistral, UserMessage,
    UserMessageContent,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let token = std::env::var("MISTRAL_API_KEY")
        .map_err(|_| "Set MISTRAL_API_KEY to a valid UTF-8 API key")?;
    let client = Mistral::new(ClientConfig {
        token: Some(token),
        ..Default::default()
    })?;

    let message = UserMessage::builder()
        .content(UserMessageContent::String(
            "Explain Rust ownership in one sentence.".into(),
        ))
        .build()?;
    let request = ChatCommand::builder()
        .model("mistral-small-latest")
        .messages(vec![CompleteChatRequestMessagesItem::user(message)])
        .stream(false)
        .build()?;

    let response = client.chat.complete(&request, None).await?;
    for choice in response.choices {
        if let Some(text) = choice
            .message
            .as_ref()
            .and_then(|message| message.content.as_ref())
            .and_then(|content| content.as_string())
        {
            println!("{text}");
        }
    }

    Ok(())
}
