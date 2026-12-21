use futures::StreamExt;
use mistralai_sdk::{
    AgentCommand, AgentStreamCommand, ChatStreamCommand, ClientConfig,
    CompleteAgentsRequestMessagesItem, CompleteAgentsStreamRequestMessagesItem,
    CompleteChatStreamRequestMessagesItem, CompleteRequest, FimStreamCommand,
    GenerateIndexSummaryQueryRequest, GenerateIndexSummarySearchIndexesRequestLanguage, HttpClient,
    Mistral, StreamRequest, TranscriptionStreamEventTypes, UploadDocumentRequest, UploadRequest,
    UserMessage, UserMessageContent,
};
use reqwest::Method;
use serde_json::json;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tokio::sync::oneshot;

struct WireRequest {
    headers: String,
    body: Vec<u8>,
}

async fn serve_once(
    response: impl AsRef<[u8]> + Send + 'static,
) -> (String, oneshot::Receiver<WireRequest>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (tx, rx) = oneshot::channel();
    tokio::spawn(async move {
        let (socket, _) = listener.accept().await.unwrap();
        let mut socket = BufReader::new(socket);
        let mut headers = String::new();
        loop {
            let len = socket.read_line(&mut headers).await.unwrap();
            if len == 0 || headers.ends_with("\r\n\r\n") {
                break;
            }
        }
        let content_length = headers
            .lines()
            .filter_map(|line| line.split_once(':'))
            .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
            .map_or(0, |(_, value)| value.trim().parse().unwrap());
        let mut body = vec![0; content_length];
        socket.read_exact(&mut body).await.unwrap();
        let _ = tx.send(WireRequest { headers, body });
        socket.get_mut().write_all(response.as_ref()).await.unwrap();
        socket.get_mut().shutdown().await.unwrap();
    });
    (format!("http://{addr}/"), rx)
}

fn client(base_url: String) -> HttpClient {
    HttpClient::new(ClientConfig {
        base_url,
        ..Default::default()
    })
    .unwrap()
}

#[tokio::test]
async fn file_and_document_uploads_send_binary_multipart_parts() {
    let file = b"\x00\xff\x80\x01";
    let file_part = [
        b"Content-Disposition: form-data; name=\"file\"; filename=\"file\"\r\nContent-Type: application/octet-stream\r\n\r\n"
            .as_slice(),
        file,
        b"\r\n--",
    ]
    .concat();
    let expiry_part = b"Content-Disposition: form-data; name=\"expiry\"\r\n\r\n60\r\n";

    for (path, response_body) in [
        (
            "/v1/files",
            r#"{"id":"uploaded","purpose":"batch","sample_type":"batch_request","source":"upload"}"#,
        ),
        (
            "/v1/libraries/library-id/documents",
            r#"{"id":"uploaded","created_at":"2026-01-01T00:00:00Z","process_status":"done"}"#,
        ),
    ] {
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{response_body}",
            response_body.len(),
        );
        let (base_url, wire_request) = serve_once(response).await;
        let sdk = Mistral::new(ClientConfig {
            base_url,
            ..Default::default()
        })
        .unwrap();
        let id = if path == "/v1/files" {
            let request = UploadRequest::builder()
                .file(file.to_vec())
                .expiry(60)
                .build()
                .unwrap();
            sdk.files.upload(&request, None).await.unwrap().id
        } else {
            let request = UploadDocumentRequest::builder()
                .file(file.to_vec())
                .build()
                .unwrap();
            sdk.beta
                .libraries
                .documents
                .upload_document("library-id", &request, None)
                .await
                .unwrap()
                .id
        };
        assert_eq!(id, "uploaded");

        let wire_request = wire_request.await.unwrap();
        assert!(wire_request
            .headers
            .starts_with(&format!("POST {path} HTTP/1.1")));
        assert!(wire_request
            .headers
            .to_ascii_lowercase()
            .contains("content-type: multipart/form-data; boundary="));
        assert!(
            wire_request
                .body
                .windows(file_part.len())
                .any(|part| part == file_part),
            "binary part for {path}"
        );
        assert_eq!(
            wire_request
                .body
                .windows(expiry_part.len())
                .any(|part| part == expiry_part),
            path == "/v1/files",
        );
    }
}

#[tokio::test]
async fn json_transport_round_trip() {
    let (base_url, request) = serve_once(
        b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 11\r\nConnection: close\r\n\r\n{\"ok\":true}",
    )
    .await;
    let value: serde_json::Value = client(base_url)
        .execute_request(
            Method::POST,
            "json",
            Some(json!({"hello": "world"})),
            None,
            None,
        )
        .await
        .unwrap();
    assert_eq!(value, json!({"ok": true}));
    assert!(request
        .await
        .unwrap()
        .headers
        .starts_with("POST /json HTTP/1.1"));
}

#[tokio::test]
async fn sse_transport_round_trip() {
    let body = "data: {\"value\":1}\n\n";
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(), body
    );
    let (base_url, request) = serve_once(response).await;
    let stream = client(base_url)
        .execute_sse_request::<serde_json::Value>(Method::GET, "events", None, None, None, None)
        .await
        .unwrap();
    let mut stream = Box::pin(stream);
    assert_eq!(stream.next().await.unwrap().unwrap(), json!({"value": 1}));
    let request = request.await.unwrap().headers.to_ascii_lowercase();
    assert!(request.starts_with("get /events http/1.1"));
    assert!(request.contains("accept: text/event-stream"));
}

#[tokio::test]
async fn completion_streams_end_cleanly_on_done() {
    let body = "data: {\"id\":\"chunk\"}\n\ndata: [DONE]\n\n";
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(), body
    );
    let message = UserMessage {
        content: Some(UserMessageContent::String("Hello".into())),
    };
    let chat_request = ChatStreamCommand::builder()
        .model("test-chat")
        .messages(vec![CompleteChatStreamRequestMessagesItem::user(message)])
        .stream(true)
        .build()
        .unwrap();
    let fim_request = FimStreamCommand::builder()
        .model("test-fim")
        .prompt("fn main() {")
        .stream(true)
        .build()
        .unwrap();
    let agents_request = AgentStreamCommand::builder()
        .agent_id("agent-id")
        .messages(vec![CompleteAgentsStreamRequestMessagesItem::user(
            UserMessage {
                content: Some(UserMessageContent::String("Hello".into())),
            },
        )])
        .stream(true)
        .build()
        .unwrap();

    for resource in ["chat", "fim", "agents"] {
        let (base_url, wire_request) = serve_once(response.clone()).await;
        let client = Mistral::new(ClientConfig {
            base_url,
            ..Default::default()
        })
        .unwrap();
        let stream = match resource {
            "chat" => client.chat.complete_stream(&chat_request, None).await,
            "agents" => client.agents.complete_stream(&agents_request, None).await,
            _ => client.fim.complete_stream(&fim_request, None).await,
        }
        .unwrap();
        let mut stream = Box::pin(stream);
        assert_eq!(stream.next().await.unwrap().unwrap().id, "chunk");
        assert!(
            stream.next().await.is_none(),
            "{resource} must stop at [DONE]"
        );
        let wire_request = wire_request.await.unwrap();
        assert!(wire_request
            .headers
            .starts_with(&format!("POST /v1/{resource}/completions HTTP/1.1")));
        let body: serde_json::Value = serde_json::from_slice(&wire_request.body).unwrap();
        assert_eq!(body["stream"], true);
    }
}

#[tokio::test]
async fn agents_completion_keeps_the_json_route() {
    let response = b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 17\r\nConnection: close\r\n\r\n{\"id\":\"complete\"}";
    let (base_url, wire_request) = serve_once(response).await;
    let sdk = Mistral::new(ClientConfig {
        base_url,
        ..Default::default()
    })
    .unwrap();
    let request = AgentCommand::builder()
        .agent_id("agent-id")
        .messages(vec![CompleteAgentsRequestMessagesItem::user(UserMessage {
            content: Some(UserMessageContent::String("Hello".into())),
        })])
        .stream(false)
        .build()
        .unwrap();
    let completion = sdk.agents.complete(&request, None).await.unwrap();
    assert_eq!(completion.id, "complete");
    let wire_request = wire_request.await.unwrap();
    assert!(wire_request
        .headers
        .starts_with("POST /v1/agents/completions HTTP/1.1"));
    let body: serde_json::Value = serde_json::from_slice(&wire_request.body).unwrap();
    assert_eq!(body["stream"], false);
}

#[tokio::test]
async fn transcription_requests_send_binary_files_and_plain_text() {
    let file = b"\x00\xff\x80\x01";
    let file_part = [
        b"Content-Disposition: form-data; name=\"file\"; filename=\"file\"\r\nContent-Type: application/octet-stream\r\n\r\n"
            .as_slice(),
        file,
        b"\r\n--",
    ]
    .concat();
    let language_part = b"Content-Disposition: form-data; name=\"language\"\r\n\r\nen\r\n";

    for streaming in [false, true] {
        let (content_type, response_body) = if streaming {
            (
                "text/event-stream",
                "data: {\"event\":\"transcription.text.delta\",\"data\":{\"type\":\"transcription.text.delta\",\"text\":\"hello\"}}\n\n",
            )
        } else {
            ("application/json", r#"{"text":"hello"}"#)
        };
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{response_body}",
            response_body.len(),
        );
        let (base_url, wire_request) = serve_once(response).await;
        let sdk = Mistral::new(ClientConfig {
            base_url,
            ..Default::default()
        })
        .unwrap();
        if streaming {
            let request = StreamRequest::builder()
                .model("voxtral-mini-latest")
                .file(file.to_vec())
                .language("en")
                .stream(true)
                .build()
                .unwrap();
            let stream = sdk
                .audio
                .transcriptions
                .stream(&request, None)
                .await
                .unwrap();
            let event = Box::pin(stream).next().await.unwrap().unwrap();
            assert_eq!(
                event.event,
                TranscriptionStreamEventTypes::TranscriptionTextDelta
            );
        } else {
            let request = CompleteRequest::builder()
                .model("voxtral-mini-latest")
                .file(file.to_vec())
                .language("en")
                .build()
                .unwrap();
            let response = sdk
                .audio
                .transcriptions
                .complete(&request, None)
                .await
                .unwrap();
            assert_eq!(response.text, "hello");
        }

        let request = wire_request.await.unwrap();
        assert!(request
            .headers
            .starts_with("POST /v1/audio/transcriptions HTTP/1.1"));
        assert!(request
            .body
            .windows(file_part.len())
            .any(|part| part == file_part));
        assert!(request
            .body
            .windows(language_part.len())
            .any(|part| part == language_part));
    }

    for (field, value) in [
        ("file_id", "file-id"),
        ("file_url", "https://example.test/audio.wav"),
    ] {
        let response = b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}";
        let (base_url, wire_request) = serve_once(response).await;
        let sdk = Mistral::new(ClientConfig {
            base_url,
            ..Default::default()
        })
        .unwrap();
        let builder = CompleteRequest::builder().model("voxtral-mini-latest");
        let request = if field == "file_id" {
            builder.file_id(value)
        } else {
            builder.file_url(value)
        }
        .build()
        .unwrap();
        sdk.audio
            .transcriptions
            .complete(&request, None)
            .await
            .unwrap();
        let body = wire_request.await.unwrap().body;
        let body = std::str::from_utf8(&body).unwrap();
        assert!(!body.contains("filename="));
        assert!(body.contains(&format!("name=\"{field}\"\r\n\r\n{value}\r\n")));
    }
}

#[tokio::test]
async fn index_summary_preserves_ndjson_lines() {
    let body = b"{\"status\":\"generated\",\"translated\":false}\n{\"content\":\"hello\"}\n";
    let response = [
        format!("HTTP/1.1 200 OK\r\nContent-Type: application/x-ndjson\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).into_bytes(),
        body.to_vec(),
    ].concat();
    let (base_url, wire_request) = serve_once(response).await;
    let sdk = Mistral::new(ClientConfig {
        base_url,
        ..Default::default()
    })
    .unwrap();
    let query = GenerateIndexSummaryQueryRequest::builder()
        .force(true)
        .build()
        .unwrap();
    let summary = sdk
        .beta
        .context
        .search_indexes
        .generate_index_summary(
            "index-id",
            &GenerateIndexSummarySearchIndexesRequestLanguage::En,
            &query,
            None,
        )
        .await
        .unwrap()
        .collect()
        .await
        .unwrap();
    assert_eq!(summary, body);
    assert!(wire_request.await.unwrap().headers.starts_with(
        "POST /v1/context/search-indexes/index-id/summary_field/en?force=true HTTP/1.1",
    ));
}

#[tokio::test]
async fn multipart_sse_workaround_round_trip() {
    let body = "data: {\"value\":2}\n\n";
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(), body
    );
    let (base_url, request) = serve_once(response).await;
    let form = reqwest::multipart::Form::new().text("model", "voxtral-mini-latest");
    let stream = client(base_url)
        .execute_multipart_sse_request::<serde_json::Value>(
            Method::POST,
            "multipart-events",
            form,
            None,
            None,
            None,
        )
        .await
        .unwrap();
    let mut stream = Box::pin(stream);
    assert_eq!(stream.next().await.unwrap().unwrap(), json!({"value": 2}));
    let request = request.await.unwrap().headers.to_ascii_lowercase();
    assert!(request.starts_with("post /multipart-events http/1.1"));
    assert!(request.contains("content-type: multipart/form-data; boundary="));
    assert!(request.contains("accept: text/event-stream"));
}

#[tokio::test]
async fn binary_stream_round_trip() {
    let (base_url, request) = serve_once(
        b"HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: 4\r\nConnection: close\r\n\r\n\x00\x01\x02\x03",
    )
    .await;
    let bytes = client(base_url)
        .execute_stream_request(Method::GET, "binary", None, None, None)
        .await
        .unwrap()
        .collect()
        .await
        .unwrap();
    assert_eq!(bytes, vec![0, 1, 2, 3]);
    assert!(request
        .await
        .unwrap()
        .headers
        .starts_with("GET /binary HTTP/1.1"));
}

#[tokio::test]
async fn workflow_history_exposes_data_and_metadata() {
    use mistralai_sdk::{Mistral, RequestOptions, StreamRunHistoryQueryRequest};

    let body = concat!(
        "event: history_event\nid: 42\ndata: {\"eventId\":42,\"eventType\":\"WORKFLOW_EXECUTION_STARTED\"}\n\n",
        "event: error\ndata: {\"error\":\"stream_error\",\"reason\":\"test\"}\n\n"
    );
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(), body
    );
    let (base_url, wire_request) = serve_once(response).await;
    let sdk = Mistral::new(ClientConfig {
        base_url,
        ..Default::default()
    })
    .unwrap();
    let request = StreamRunHistoryQueryRequest::builder()
        .last_event_id("40")
        .build()
        .unwrap();
    let stream = sdk
        .workflows
        .runs
        .stream_run_history(
            "run-id",
            &request,
            Some(RequestOptions::new().additional_header("Last-Event-ID", "41")),
        )
        .await
        .unwrap();
    let mut stream = Box::pin(stream.with_metadata());
    let event = stream.next().await.unwrap().unwrap();
    assert_eq!(event.metadata.event, "history_event");
    assert_eq!(event.metadata.id.as_deref(), Some("42"));
    assert_eq!(serde_json::to_value(event.data).unwrap()["eventId"], 42);
    let error = stream.next().await.unwrap().unwrap();
    assert_eq!(error.metadata.event, "error");
    assert_eq!(serde_json::to_value(error.data).unwrap()["reason"], "test");
    assert!(stream.next().await.is_none());
    let wire_request = wire_request.await.unwrap().headers.to_ascii_lowercase();
    assert!(
        wire_request.starts_with("get /v1/workflows/runs/run-id/history/stream?last_event_id=40 ")
    );
    assert!(wire_request.contains("last-event-id: 41"));
}
