use mistralai_sdk::{
    BatchModerationMessage, CountResponseInputTokensToolChoiceMode, CreateResponseToolChoiceMode,
    EmbeddedContent, FunctionResultContent, HttpConnectorAuthMethod, IndexSummaryGenerationStatus,
    McpConnectorAuthMethod, McpDynamicPrompts, McpDynamicResources, McpDynamicTools,
    MetadataFilterItem, ModerationMessage, OrganizationRoleName, SummaryChunk, SummaryError,
    ToolCallDecision,
};
use serde::{de::DeserializeOwned, Serialize};
use serde_json::{json, Value};

fn assert_round_trip<T: DeserializeOwned + Serialize>(wire: Value) {
    let value: T = serde_json::from_value(wire.clone()).unwrap();
    assert_eq!(serde_json::to_value(value).unwrap(), wire);
}

#[test]
fn compact_names_preserve_json_values() {
    let message = json!({"role": "user", "content": "hello"});
    assert_round_trip::<ModerationMessage>(message.clone());
    assert_round_trip::<BatchModerationMessage>(message);
    assert_round_trip::<EmbeddedContent>(json!({"uri": "file:///test.txt", "text": "hello"}));
    assert_round_trip::<FunctionResultContent>(json!("done"));
    assert_round_trip::<MetadataFilterItem>(json!(true));
    assert_round_trip::<ToolCallDecision>(json!("allow"));
}

#[test]
fn renamed_schema_branches_preserve_their_json_representation() {
    for mode in ["none", "auto", "required"] {
        assert_round_trip::<CreateResponseToolChoiceMode>(json!(mode));
        assert_round_trip::<CountResponseInputTokensToolChoiceMode>(json!(mode));
    }
    assert_round_trip::<McpDynamicPrompts>(json!("dynamic"));
    assert_round_trip::<McpDynamicResources>(json!("dynamic"));
    assert_round_trip::<McpDynamicTools>(json!("dynamic"));
    assert_round_trip::<McpConnectorAuthMethod>(json!({"method_type": "bearer"}));
    assert_round_trip::<HttpConnectorAuthMethod>(json!({"method_type": "bearer"}));
    assert_round_trip::<OrganizationRoleName>(json!("billing_manager"));
    assert_round_trip::<IndexSummaryGenerationStatus>(json!("generated_confirmed"));
    assert_round_trip::<SummaryChunk>(json!({"content": "hello"}));
    assert_round_trip::<SummaryError>(json!({"error": "failed"}));
}
