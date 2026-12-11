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

The machine-readable `inventory.json` is authoritative for 288/288 operation accounting, public surface identity, closure, provenance and collision checks.

## Candidate upstream catalog update

The pinned source grows from 347 to 356 HTTP operations (14 additions, five
removals). These are proposed compatibility changes, not a claim that the
candidate has generated successfully. The exact generated inventory and CI gate
remain authoritative.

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
