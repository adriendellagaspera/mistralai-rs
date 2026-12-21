# Fern production cutover: API compatibility

This pre-1.0 migration intentionally replaces the former raw-bindings plus generated-facade API with Fern's native Rust SDK surface. Breaking changes are reviewed here rather than hidden behind compatibility shims.

## Intentional public changes

- The former handwritten `Mistral` facade and `mistralai::raw` namespace are removed.
- The crate's Fern-native library import is `mistralai_sdk`; the generated root client is `Mistral`, configured with `ClientConfig`.
- The old `src/generated` / `src/sdk` split is removed. Fern modules under `src/api`, `src/client`, `src/core` and related root modules are the published SDK.
- Fern-native request types and `Option<RequestOptions>` are exposed directly instead of being wrapped by the old facade.
- Reviewed high-value operations keep product-oriented resource/method names from `policy.yaml`; other operations use deterministic operation-derived names.
- File download and voice-sample retrieval use Fern's native `ByteStream` representation rather than the old buffered facade representation.

## Transport contracts retained

The cutover keeps explicit policy for chat JSON/SSE, FIM JSON/SSE, binary file download, speech JSON `audio_data`, and binary voice samples. Multipart+SSE audio transcription uses the narrow temporary patch tracked by fern-api/fern#17928.

The machine-readable `inventory.json` is authoritative for complete operation accounting, public surface identity, closure, provenance and collision checks.

## Fern configuration changes to the Rust API

Four public methods and their request types change names. The HTTP methods,
paths and query parameters are the same.

| Resource | Previous method and request | Current method and request |
| --- | --- | --- |
| `beta.libraries.documents` | `upload`, `UploadRequest` | `upload_document`, `UploadDocumentRequest` |
| `beta.observability.evaluations.records` | `search`, `SearchRequest3` | `search_for_run`, `SearchForRunRequest` |
| `beta.observability.evaluations.runs` | `search`, `SearchRequest2` | `search_for_evaluation`, `SearchForEvaluationRequest` |
| `beta.observability.traces` | `aggregate`, `AggregateRequest2` | `aggregate_metrics`, `AggregateMetricsRequest` |

`UploadDocumentRequest` exposes the document upload endpoint's single file
field. The general file upload keeps its existing request type name and
method. The unused collision-generated `UploadRequest2` export is removed.

The `file` fields on `UploadRequest` and `UploadDocumentRequest` now take
`Vec<u8>`. Pass the contents, for example with `tokio::fs::read(path).await?`.
The overlay inlines the upstream binary schema so Fern emits a binary
multipart part. Fern 0.48 uses the fixed filename `file` and MIME type
`application/octet-stream` for these parts. Its multipart serializer also
emits the optional `purpose` and `visibility` enum values as JSON strings
with quotes.

The Responses API tool choice enum branch uses `ResponseToolChoiceMode` in
place of `CreateResponseResponseToolChoiceZero`. Update match arms and calls to
the corresponding variant accessors. The mode still serializes as
`"none"`, `"auto"`, or `"required"`.

Fern inlines inherited properties for `ChatCompletionResponse`,
`ChatCompletionResponseBase`, `EmbeddingResponse`, and `FimCompletionResponse`.
Read fields such as `usage` directly on the response and set them directly in
builders. Fields such as `usage` become non-optional Rust fields where Fern
picks up the subschema's requirements. Missing JSON fields use their generated
defaults, while explicit `null` is rejected for these fields.

## Audio, Agents streaming, and index summaries

- The transcription builders `CompleteRequest` and `StreamRequest` now take
  `Vec<u8>` for their optional file. Both endpoints send the file as a binary
  part. File IDs, URLs, and language codes are plain multipart text. The
  generated file part still uses filename `file` and MIME type
  `application/octet-stream`.
- `agents.complete` takes `AgentCommand` with `.stream(false)`.
  `agents.complete_stream` takes `AgentStreamCommand` with
  `.stream(true)`. Both use the same HTTP route. The SSE client stops at the
  Mistral `[DONE]` marker.
- `beta.context.search_indexes.generate_index_summary` returns `ByteStream`.
  Read the stream as newline-delimited JSON. Keep partial lines between byte
  chunks, since a transport chunk can end in the middle of a JSON record.
  `SummaryChunk` and `SummaryError` deserialize from objects such as
  `{"content":"text"}` and `{"error":"message"}`, matching the response records.

The overlay also renames intermediate union types. This changes their Rust
names, matching variants and accessors, while keeping their wire schemas.

| Previous type | Current type |
| --- | --- |
| `CreateResponseRequestToolChoiceZero` | `CreateResponseToolChoiceMode` |
| `CountResponseInputTokensRequestToolChoiceZero` | `CountResponseInputTokensToolChoiceMode` |
| `McpServerCardPromptsZero` | `McpDynamicPrompts` |
| `McpServerCardResourcesZero` | `McpDynamicResources` |
| `McpServerCardToolsZero` | `McpDynamicTools` |
| `ConnectorMcpPublicUpdateAuthMethodsItemZero` | `McpConnectorAuthMethod` |
| `UpdateHttpConnectorRequestAuthMethodsItemZero` | `HttpConnectorAuthMethod` |
| `AdminUpdateUserGroupOrganizationRoleInOrganizationRoleZero` | `OrganizationRoleName` |
| `SummaryStatus1` | `IndexSummaryGenerationStatus` |

## Compact Rust type names

The Fern overlay shortens the following names in public method signatures.
The methods keep their existing paths, parameter order, and wire formats.

| Method | Previous input type | Current input type |
| --- | --- | --- |
| `chat.complete` | `CompleteChatRequest` | `ChatCommand` |
| `chat.complete_stream` | `CompleteChatStreamRequest` | `ChatStreamCommand` |
| `fim.complete` | `CompleteFimRequest` | `FimCommand` |
| `fim.complete_stream` | `CompleteFimStreamRequest` | `FimStreamCommand` |
| `agents.complete` | `CompleteAgentsRequest` | `AgentCommand` |
| `agents.complete_stream` | `CompleteAgentsStreamRequest` | `AgentStreamCommand` |
| `responses.create` | `CreateResponseRequest` | `ResponseCommand` |

`responses.create` now returns `ResponseOutput` in place of
`CreateResponseResponse`. Related enum names follow the `ResponseCommand`
and `ResponseOutput` prefixes. Their output and input item types now use
`ResponseItem` and `ResponseInputItem`, respectively.

| Previous type | Current type |
| --- | --- |
| `ChatModerationRequestInputZeroItem` | `ModerationMessage` |
| `ChatModerationRequestInputOneItemItem` | `BatchModerationMessage` |
| `CountResponseInputTokensRequestInputOneItem` | `TokenCountInputItem` |
| `EmbeddedResourceResource` | `EmbeddedContent` |
| `EvaluationRunRunScoreV2` | `EvaluationScoreV2` |
| `ListDeploymentsDeploymentsRequestOrder` | `DeploymentSortOrder` |
| `ListDeploymentsDeploymentsRequestOrderBy` | `DeploymentSortField` |
| `ListRunsRunsRequestOrder` | `RunSortOrder` |
| `ListRunsRunsRequestSortBy` | `RunSortField` |
| `ListRunsRunsRequestStatus` | `RunStatusFilter` |
| `MetadataFilterValueThreeItem` | `MetadataFilterItem` |
| `OAuth2AuthorizationCodeAuthMethodMethodType` | `OAuthCodeMethodTag` |
| `OAuth2ClientCredentialsAuthMethodMethodType` | `OAuthClientMethodTag` |
| `ResponsesEasyInputMessageContentOneItem` | `ResponseContentPart` |
| `ResponsesFunctionCallOutputOutput` | `FunctionResultContent` |
| `ResponsesFunctionCallOutputOutputOneItem` | `FunctionResultPart` |
| `SystemParamFilterValueThreeItem` | `SystemFilterItem` |
| `ToolCallConfirmationConfirmation` | `ToolCallDecision` |

## Previous upstream catalog update

The preceding source update grew from 347 to 356 HTTP operations (14 additions, five removals).

Upstream removed these public methods; the Rust SDK cannot keep offering an
endpoint that is no longer in the pinned source:

- `beta.observability.datasets.import_from_playground`
- `beta.rag.search_indexes.list_deployment_summaries`
- `beta.rag.search_indexes.register_deployment`
- `beta.rag.search_indexes.unregister_deployment`
- `beta.rag.search_indexes.update_index_metrics`

The deprecated DELETE audio-session close endpoint is still present. The
canonical `audio.sessions.close` now selects the upstream-recommended POST
`/v1/audio/sessions/{session_id}/close`; the original DELETE is exposed as
`close_legacy`. Both operations remain explicitly accounted for.

New admin spending-limit methods are under `beta.admin.billing`, separate
from the existing monthly `beta.admin.spend_limits` cap. New dataset record
and deployment archive methods follow the pinned official SDK names
`create_records` and `create_deployment_archive`. Watermarking detection
advertises JSON and multipart input upstream; native Fern generation and wire
coverage for both content types must be verified before accepting the candidate.

The source report also lists 41 modified operations, 32 removed schemas, 65
added schemas and 95 modified schemas. Their impact on generated request,
response and public type contracts must be reviewed using the regenerated
inventory and Rust diff. No removal or change is deemed compatible solely from
an operation count.


## Current upstream catalog update

The pinned source grows from 356 to 376 HTTP operations (20 additions, no
removals, 66 modified operations). All existing operation names are retained.
The new methods cover administration and billing, scorer versions/templates,
service account and trigger lifecycle, filtered document deletion, and workflow
run history streaming.

This pre-1.0 update includes upstream model changes:

- `AdminLimitIn` replaces `scope`, `subject_id` and `group_kind` with
  required `target` and makes `amount` non-nullable; exemptions now use
  the dedicated endpoints. `AdminLimitOut` adds required `target` and `locked`.
- `AdminHeldByOut` adds required `locked`, and organization member/user
  responses add required `role_names`.
- `ServiceAccount` adds required `kind`, `owner_id`, `owner_type` and
  `suspended_at` (some values can be null).
- `NumericScoreMetric` is removed upstream. `PriceData.price` now uses a
  string rather than the previous number/string union. Enum expansions can affect
  exhaustive matches, in particular transcription events, billing products,
  target types, observability errors and webhook providers.

The workflow history stream preserves each JSON data payload as an open object. Use
`.with_metadata()` to retrieve event type, ID and retry metadata. Resume
through the `last_event_id` query parameter or use
`RequestOptions::additional_header("Last-Event-ID", ...)` for the
header, which has precedence upstream. The Fern source annotation avoids
colliding parameter names without changing either wire name.
