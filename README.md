# mistralai-rs

[![OpenAPI compatibility check](https://github.com/adriendellagaspera/mistralai-rs/actions/workflows/monitor-public-openapi.yml/badge.svg?branch=main)](https://github.com/adriendellagaspera/mistralai-rs/actions/workflows/monitor-public-openapi.yml) [![Official SDK synchronization](https://github.com/adriendellagaspera/mistralai-rs/actions/workflows/update-sdk.yml/badge.svg?branch=main)](https://github.com/adriendellagaspera/mistralai-rs/actions/workflows/update-sdk.yml)

These badges reflect the latest scheduled checks on `main`, not a claim of API compatibility. Red means that upstream drift, an unavailable source, or a failed update/validation needs attention. The automation keeps [one synchronization PR](https://github.com/adriendellagaspera/mistralai-rs/pulls?q=is%3Apr+is%3Aopen+head%3Aautomation%2Fupdate-mistral-sources) current and includes a [source-difference report](sdk-build/monitoring/README.md). A passing check means the reviewed pins match the sampled upstream sources; it does not prove runtime behavior against the hosted API.

Unofficial asynchronous Rust SDK for Mistral AI, generated reproducibly with Fern from a pinned official OpenAPI source. This project is not affiliated with Mistral AI.

Install the `mistralai-sdk` package from crates.io; the Rust library is imported as `mistralai_sdk`:

```sh
cargo add mistralai-sdk@0.5
cargo add tokio --features macros,rt-multi-thread
```

## Quickstart

Set `MISTRAL_API_KEY` in your environment. For Mistral inference endpoints, pass the key as `ClientConfig::token` so the SDK sends it in the `Authorization: Bearer` header.

```rust,no_run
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
```

From a checkout, run the [quickstart example](examples/chat.rs) with `cargo run --example chat`. The same example is compiled by CI.

Find request and response types in the resource method signature in the [Rust API reference](https://docs.rs/mistralai-sdk). For streaming chat, use `client.chat.complete_stream` with `ChatStreamCommand` and `.stream(true)`. The second argument is `None` when you do not need per-request options.

## Generation

The canonical input is `sdk-build/openapi/published.yaml` with an explicitly reviewed operation inventory. Fern CLI 5.112.0 and `fernapi/fern-rust-sdk` 0.48.0 are the sole production Rust generator. Mistral surface policy is compiled to deterministic Fern extensions by the repository-local compiler/verifier in `sdk-build/sdk_surface/`.

The 0.5 Fern cutover intentionally accepts reviewed pre-1.0 breaking changes instead of preserving the previous raw/facade architecture. See `sdk-build/fern/API_COMPATIBILITY.md` and `sdk-build/fern/inventory.json`.

## Development

Install Fern 5.112.0 and PyYAML 6.0.3. All project-specific generation and verification tooling is versioned in this repository.

```sh
just generate
just check-generated
just validate
```

`check-generated` regenerates twice, proves deterministic output, accounts for all source operations, verifies surface closure/provenance/collisions, compiles the generated crate and compares it with committed `src/`.

See `CONTRIBUTING.md` and `sdk-build/README.md` for source updates and ownership boundaries.

## License

Original contributions are MIT OR Apache-2.0. Upstream specification and generated material retain their applicable notices; see `NOTICE`.
