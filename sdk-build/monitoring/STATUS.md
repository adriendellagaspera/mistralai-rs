# Mistral upstream synchronization

**Human review required** | **Generation: FAILED / INCOMPLETE**

> Automated candidate only. CI verifies technical consistency; a separate
> GitHub PR approval is required to accept API and compatibility changes.

## Summary

| Source | State | Previously pinned → observed |
| --- | --- | --- |
| OpenAPI catalog | **Changed** | `f9927e4a9ea7` → `a26f1b889078` |
| Python SDK | **Changed** | [`9c155667740d`](https://github.com/mistralai/client-python/commit/9c155667740d4a629f21ed0f3dcca6c45ba303a0) → [`b53a00c8156b`](https://github.com/mistralai/client-python/commit/b53a00c8156b802392f86d12474ba4d1b4a78f38) |
| TypeScript SDK | **Changed** | [`21c1ef759743`](https://github.com/mistralai/client-ts/commit/21c1ef759743ac8678a57535d248578e5c518d74) → [`c593b1241370`](https://github.com/mistralai/client-ts/commit/c593b1241370400e1006333fbba317d7dee0523f) |

**Endpoints:** 376 → 381 (5 added, 0 removed, 25 modified).

## Review checklist

- [ ] Verify the public OpenAPI catalog and official SDK source revisions.
- [ ] Inspect removed/modified operations and schemas for breaking changes.
- [ ] Require regenerated Rust sources and a green CI `gate` check.
- [ ] Approve this PR in GitHub after the final push (never via a lockfile flag).

**Generation attempt:** FAILURE; the source update is not validated as a Rust SDK.

## OpenAPI surface changes

| | Before | After | Added | Removed | Modified |
| --- | ---: | ---: | ---: | ---: | ---: |
| Endpoints | 376 | 381 | 5 | 0 | 25 |
| Schemas | 1182 | 1198 | 16 | 0 | 50 |

A modified schema fingerprint does not necessarily indicate a breaking change.
Removed operations and changed schemas should be reviewed first.

### Most affected API areas

| Area | Added | Removed | Modified |
| --- | ---: | ---: | ---: |
| `/v1/admin` | 0 | 0 | 7 |
| `/v1/observability` | 5 | 0 | 0 |
| `/v1/audio` | 0 | 0 | 3 |
| `/v1/chat` | 0 | 0 | 3 |
| `/v1/workflows` | 0 | 0 | 2 |
| `/v1/agents` | 0 | 0 | 1 |
| `/v1/billing` | 0 | 0 | 1 |
| `/v1/classifications` | 0 | 0 | 1 |
| `/v1/client` | 0 | 0 | 1 |
| `/v1/embeddings` | 0 | 0 | 1 |
| `/v1/fim` | 0 | 0 | 1 |
| `/v1/moderations` | 0 | 0 | 1 |
| `/v1/ocr` | 0 | 0 | 1 |
| `/v1/service-accounts` | 0 | 0 | 1 |
| `/v1/triggers` | 0 | 0 | 1 |

### Changes needing compatibility review

<details>
<summary>Modified endpoints (25)</summary>

- `GET /v1/admin/budget/seats`
- `GET /v1/admin/user-groups`
- `GET /v1/admin/user-groups/{group_uuid}/members`
- `GET /v1/admin/users`
- `GET /v1/admin/users/{user_id}/workspaces`
- `GET /v1/admin/workspaces`
- `GET /v1/admin/workspaces/{workspace_uuid}/users`
- `GET /v1/billing/budget`
- `GET /v1/service-accounts/{service_account_id}`
- `GET /v1/workflows`
- `GET /v1/workflows/deployments`
- `PATCH /v1/audio/voices/{voice_id}`
- `POST /v1/agents/completions`
- `POST /v1/audio/transcriptions`
- `POST /v1/audio/transcriptions#stream`
- `POST /v1/chat/classifications`
- `POST /v1/chat/completions`
- `POST /v1/chat/moderations`
- `POST /v1/classifications`
- `POST /v1/client/sessions`
- `POST /v1/embeddings`
- `POST /v1/fim/completions`
- `POST /v1/moderations`
- `POST /v1/ocr`
- `POST /v1/triggers/{trigger_id}/deactivate`

</details>

<details>
<summary>Modified schemas (50)</summary>

- `ActorType`
- `AdminSeatBudgetsOut`
- `AdminUserGroupOut`
- `AmazonConnectContact`
- `ApiZone`
- `AudioTranscriptionRequest`
- `AudioTranscriptionRequestStream`
- `AuditLogEventType`
- `AuthenticationConfiguration`
- `AuthenticationType`
- `BaseModelCard`
- `BudgetDetail`
- `BudgetWindow`
- `ConnectorErrorCode`
- `CreateServiceAccountRequest`
- `Document`
- `EvaluationRunRecordFilterInput`
- `EvaluationRunV2Response`
- `EvaluationRunV2WithRefsResponse`
- `FTModelCard`
- `GetBudgetResponse`
- `LimitErrorCode`
- `LimitTarget`
- `ModerationRequest`
- `OrganizationAdminUsersOUT`
- `ProcessingStatus`
- `PromptTokensDetails`
- `SeatBudgetJSON`
- `SeatsUseJSON`
- `ServiceAccountKind`
- `SpeechRequest`
- `SpeechStreamAudioDelta`
- `SpeechStreamDone`
- `TargetType`
- `ThinkChunk`
- `TranscriptionResponse`
- `TranscriptionSegmentChunk`
- `TranscriptionStreamDone`
- `TranscriptionStreamEvents`
- `TranscriptionStreamLanguage`
- `TranscriptionStreamSegmentDelta`
- `TranscriptionStreamTextDelta`
- `Trigger`
- `TriggerState`
- `UsageInfo`
- `VoiceAgentCustomConnector`
- `VoiceCreateRequest`
- `VoiceResponse`
- `VoiceUpdateRequest`
- `Webhook`

</details>

### Additions

<details>
<summary>Added endpoints (5)</summary>

- `DELETE /v1/observability/destinations/{destination_id}`
- `GET /v1/observability/destinations`
- `GET /v1/observability/destinations/{destination_id}`
- `POST /v1/observability/destinations`
- `PUT /v1/observability/destinations/{destination_id}`

</details>

<details>
<summary>Added schemas (16)</summary>

- `ActiveRecordProgress`
- `BudgetWindowJSON`
- `CreateDestinationRequest`
- `CreatorType`
- `Destination`
- `DestinationsResponse`
- `DocumentProcessErrorCode`
- `LimitTargetType`
- `ModerationContentChunk`
- `ModerationContentChunks`
- `PaginatedResultDestination`
- `RecordExecutionStatus`
- `RequestValidationErrorResponse`
- `RunProgressSnapshot`
- `UpdateDestinationRequest`
- `ValidationErrorDetail`

</details>

## Provenance

- OpenAPI source: <https://docs.mistral.ai/openapi.yaml>
- Proposed SHA-256: `a26f1b889078a2a8d8c769ad34ea5fe4822476bb93b136fb80e5f34bee00fc14`
- Previously pinned public SHA-256: `f9927e4a9ea7b6de550c6650ecd0ece20dc1fbe2553cf8e360c54cbe20ce8bc4`
- Catalog size: 1,798,148 bytes
- Python SDK: [compare commits](https://github.com/mistralai/client-python/compare/9c155667740d4a629f21ed0f3dcca6c45ba303a0...b53a00c8156b802392f86d12474ba4d1b4a78f38)
- TypeScript SDK: [compare commits](https://github.com/mistralai/client-ts/compare/21c1ef759743ac8678a57535d248578e5c518d74...c593b1241370400e1006333fbba317d7dee0523f)

## Acceptance

The protected main branch requires a GitHub approving review and the CI `gate` check.
If source generation fails, this PR is a **drift report, not a mergeable SDK update**.
