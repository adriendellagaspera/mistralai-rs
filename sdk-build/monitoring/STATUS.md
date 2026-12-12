# Mistral upstream synchronization

**Human review required** | **Generation: FAILED / INCOMPLETE**

> Automated candidate only. CI verifies technical consistency; a separate
> GitHub PR approval is required to accept API and compatibility changes.

## Summary

| Source | State | Previously pinned → observed |
| --- | --- | --- |
| OpenAPI catalog | **Changed** | `7652f1307b3b` → `40029ccac5cb` |
| Python SDK | **Changed** | [`e3444997d526`](https://github.com/mistralai/client-python/commit/e3444997d52684aaf612ee8fed98f9b8025b95d6) → [`5af31d9b22a1`](https://github.com/mistralai/client-python/commit/5af31d9b22a108478afafe9c9347c725fb918c07) |
| TypeScript SDK | **Changed** | [`3e87497eea3a`](https://github.com/mistralai/client-ts/commit/3e87497eea3ae73f482cd683b043469e72f12389) → [`a08b2e0853e6`](https://github.com/mistralai/client-ts/commit/a08b2e0853e67fcba845742ade5815873f71640f) |

**Endpoints:** 347 → 356 (14 added, 5 removed, 41 modified).

## Review checklist

- [ ] Verify the public OpenAPI catalog and official SDK source revisions.
- [ ] Inspect removed/modified operations and schemas for breaking changes.
- [ ] Require regenerated Rust sources and a green CI `gate` check.
- [ ] Approve this PR in GitHub after the final push (never via a lockfile flag).

**Generation attempt:** FAILURE; the source update is not validated as a Rust SDK.

## OpenAPI surface changes

| | Before | After | Added | Removed | Modified |
| --- | ---: | ---: | ---: | ---: | ---: |
| Endpoints | 347 | 356 | 14 | 5 | 41 |
| Schemas | 1106 | 1139 | 65 | 32 | 95 |

A modified schema fingerprint does not necessarily indicate a breaking change.
Removed operations and changed schemas should be reviewed first.

### Most affected API areas

| Area | Added | Removed | Modified |
| --- | ---: | ---: | ---: |
| `/v1/admin` | 9 | 0 | 18 |
| `/v1/context` | 1 | 0 | 15 |
| `/v1/rag` | 0 | 4 | 0 |
| `/v1/audio` | 1 | 0 | 2 |
| `/v1/observability` | 1 | 1 | 1 |
| `/v1/workflows` | 1 | 0 | 1 |
| `/v1/chat` | 0 | 0 | 1 |
| `/v1/connectors` | 0 | 0 | 1 |
| `/v1/files` | 0 | 0 | 1 |
| `/v1/moderations` | 0 | 0 | 1 |
| `/v1/watermarking` | 1 | 0 | 0 |

### Changes needing compatibility review

<details>
<summary>Removed endpoints (5)</summary>

- `DELETE /v1/rag/deployments/{deployment_id}`
- `GET /v1/rag/deployments`
- `POST /v1/observability/datasets/{dataset_id}/imports/from-playground`
- `PUT /v1/rag/deployments`
- `PUT /v1/rag/deployments/{deployment_id}/metrics`

</details>

<details>
<summary>Modified endpoints (41)</summary>

- `DELETE /v1/admin/users-invite/{invite_uuid}`
- `DELETE /v1/admin/workspaces/{workspace_uuid}`
- `DELETE /v1/audio/sessions/{session_id}`
- `DELETE /v1/context/search-indexes/{index_name}`
- `DELETE /v1/context/search-indexes/{index_name}/documents`
- `GET /v1/admin/api-keys`
- `GET /v1/admin/audit-logs`
- `GET /v1/admin/roles`
- `GET /v1/admin/spend-limit`
- `GET /v1/admin/user-groups`
- `GET /v1/admin/user-groups/{group_uuid}/members`
- `GET /v1/admin/users`
- `GET /v1/admin/users-invite`
- `GET /v1/admin/users/{user_id}/workspaces`
- `GET /v1/admin/workspaces`
- `GET /v1/connectors/{connector_id_or_name}/auth_url`
- `GET /v1/context/search-indexes`
- `GET /v1/context/search-indexes/{index_name}`
- `GET /v1/context/search-indexes/{index_name}/chunks/{chunk_id}`
- `GET /v1/context/search-indexes/{index_name}/summary_field/{language}`
- `GET /v1/observability/datasets/{dataset_id}/records`
- `GET /v1/workflows/runs`
- `PATCH /v1/admin/user-groups/{group_uuid}/workspaces/{workspace_uuid}`
- `PATCH /v1/admin/workspaces/{workspace_uuid}`
- `PATCH /v1/admin/workspaces/{workspace_uuid}/users`
- `POST /v1/admin/api-keys`
- `POST /v1/admin/spend-limit`
- `POST /v1/admin/workspaces`
- `POST /v1/audio/speech`
- `POST /v1/chat/completions`
- `POST /v1/context/search-indexes`
- `POST /v1/context/search-indexes/{index_name}/documents`
- `POST /v1/context/search-indexes/{index_name}/grep`
- `POST /v1/context/search-indexes/{index_name}/navigate`
- `POST /v1/context/search-indexes/{index_name}/read`
- `POST /v1/context/search-indexes/{index_name}/search`
- `POST /v1/context/search-indexes/{index_name}/summary_field/{language}`
- `POST /v1/files`
- `POST /v1/moderations`
- `PUT /v1/context/search-indexes/{index_name}`
- `PUT /v1/context/search-indexes/{index_name}/summary_field/{language}`

</details>

<details>
<summary>Removed schemas (32)</summary>

- `APIKeyActions`
- `APIKeyExtendedOUT`
- `APIKeyOUT`
- `APIKeysExtendedOUT`
- `ActionAvailable`
- `ActionUnavailable_DeleteUnavailableReason_`
- `ActionUnavailable_RotateUnavailableReason_`
- `DeleteUnavailableReason`
- `GetDeploymentSummariesResponse`
- `GetDeploymentSummariesResponseDeployment`
- `GetDeploymentSummariesResponseVespaDeployment`
- `GetDeploymentSummariesResponseVespaIndex`
- `ImportDatasetFromPlaygroundRequest`
- `IngestionPipelineTargetIndexRef`
- `LagoEventType`
- `MemberWorkspaceInfo`
- `OrganizationInviteOUT`
- `RegisterDeploymentRequestDeployment`
- `RegisterDeploymentRequestVespaDeployment`
- `RegisterDeploymentRequestVespaField`
- `RegisterDeploymentRequestVespaIndex`
- `RegisterSearchIndexResponseIndex`
- `RotateUnavailableReason`
- `SchemaFieldDataType`
- `SchemaFieldIndex`
- `SchemaFieldRankingType`
- `SchemaFieldStorage`
- `ToolChoice`
- `UpdateMetricsRequestDeploymentMetricsOffline`
- `UpdateMetricsRequestDeploymentMetricsOnline`
- `UpdateMetricsRequestIndexMetrics`
- `WorkspaceEnrichedOUT`

</details>

<details>
<summary>Modified schemas (95)</summary>

- `AddOrUpdateUsersToWorkspaceOUT`
- `AddUsersToWorkspaceOUT`
- `AdminAssignGroupToWorkspaceIn`
- `AdminAssignUsersToGroupIn`
- `AdminOrganizationMemberOUT`
- `AdminProvisionGroupToWorkspaceIn`
- `AdminUpdateGroupWorkspaceAssignmentIn`
- `AdminUsageQueryFilter`
- `AdminUserGroupMembersOut`
- `AdminUserGroupsOut`
- `AdminUserOUT`
- `AdminUserWorkspacesOUT`
- `AdminWorkspaceMemberSingleIN`
- `AgentsCompletionRequest`
- `And`
- `AudioChunk`
- `AudioSessionCreateRequest`
- `AudioSessionUpdateRequest`
- `AudioTranscriptionRequest`
- `AudioTranscriptionRequestStream`
- `AuditLogEventType`
- `CategoricalStatistics`
- `ChatCompletionRequest`
- `ChatModerationRequest`
- `ConnectorErrorCode`
- `CreateDatasetRequest`
- `CreateIngestionPipelineConfigurationRequest`
- `CreateServiceAccountRequest`
- `CreateWebhook`
- `Dataset`
- `DatasetPreview`
- `DeploymentK8sBackendSpec`
- `DeploymentMistralCloudBackendSpec`
- `DeploymentSecretBinding`
- `DeploymentWorkerSpecInput`
- `DeploymentWorkerSpecResponse`
- `EmbeddingRequest`
- `EvaluationRunFilterInput`
- `EvaluationRunV2Response`
- `EvaluationRunV2WithRefsResponse`
- `EvaluatorV2`
- `FIMCompletionRequest`
- `GoalResult`
- `GoalResultItem`
- `GoalSpec`
- `GroupWorkspaceAssignmentsOut`
- `KeywordRetriever`
- `ModelCapabilities`
- `NearestNeighbourRetriever`
- `NewUsageLimitIN`
- `Not`
- `NumericStatistics`
- `OAuth2AuthorizationCodeAuthMethod`
- `ObservabilityErrorCode`
- `Optimization`
- `OptimizationDetail`
- `Or`
- `OrganizationAdminUsersOUT`
- `PercentileStatisticSpec`
- `PriceData`
- `RRFRetriever`
- `RemoveWorkspaceMembersOUT`
- `RequestedServiceTier`
- `ResponseFormat`
- `ResponsesStreamFrame`
- `ScalarStatisticValue`
- `SetServiceAccountRolesRequest`
- `SignalInvocationBody`
- `SimpleNumericStatisticSpec`
- `SpeechRequest`
- `StaticWorkspaceRoles`
- `StreamEventSsePayload`
- `TargetType`
- `ToolCall`
- `TranscriptionResponse`
- `TranscriptionStreamDone`
- `TranscriptionStreamEventTypes`
- `TranscriptionStreamEvents`
- `TranscriptionStreamLanguage`
- `TriggerStatusValue`
- `UnsupportedStatistics`
- `UpdateDatasetRequest`
- `UpdateInvocationBody`
- `UsageInfo`
- `UsageQueryIN`
- `UsageQueryParamsOUT`
- `UsageQueryRowOUT`
- `UsageType`
- `UserRole`
- `Webhook`
- `WebhookProvider`
- `WorkflowExecutionRequest`
- `WorkflowsWorkerSpecUpdate`
- `WorkspaceRole`
- `WorkspacesOut`

</details>

### Additions

<details>
<summary>Added endpoints (14)</summary>

- `DELETE /v1/admin/spending-limits/{limit_id}`
- `GET /v1/admin/spending-limits`
- `GET /v1/admin/spending-limits/applied`
- `GET /v1/admin/spending-limits/{limit_id}`
- `GET /v1/admin/spending-limits/{limit_id}/api-keys`
- `GET /v1/admin/spending-limits/{limit_id}/users`
- `GET /v1/admin/workspaces/{workspace_uuid}/users`
- `PATCH /v1/admin/spending-limits/{limit_id}`
- `PATCH /v1/context/search-indexes/{index_name}/documents/{document_id}`
- `POST /v1/admin/spending-limits`
- `POST /v1/audio/sessions/{session_id}/close`
- `POST /v1/observability/datasets/{dataset_id}/records/bulk`
- `POST /v1/watermarking/detect`
- `POST /v1/workflows/deployments/archives`

</details>

<details>
<summary>Added schemas (65)</summary>

- `AdminAPIKeyOut`
- `AdminAPIKeysOut`
- `AdminApiKeyUsageOut`
- `AdminApiKeysUsageOut`
- `AdminCreatedAPIKeyOut`
- `AdminHeldByOut`
- `AdminLimitErrorOut`
- `AdminLimitIn`
- `AdminLimitOut`
- `AdminLimitUpdateIn`
- `AdminLimitsOut`
- `AdminMemberWorkspaceInfo`
- `AdminOrganizationInviteOUT`
- `AdminUserUsageOut`
- `AdminUsersUsageOut`
- `AdminWorkspaceEnrichedOUT`
- `AdminWorkspaceGroupGrantOUT`
- `AdminWorkspaceMemberOUT`
- `AdminWorkspaceMemberUpsertIN`
- `AdminWorkspaceMemberUpsertSingleIN`
- `AdminWorkspaceUsersOUT`
- `AppliedLimitsOut`
- `AudioSessionSTTUpdate`
- `BillingEventType`
- `Contains`
- `CreateDatasetRecordsItem`
- `CreateDatasetRecordsRequest`
- `CreateDatasetRecordsResponse`
- `CreateDeploymentArchiveRequest`
- `Currency`
- `DatasetQuery`
- `DatasetQuerySplit`
- `DeleteInviteOUT`
- `DeploymentArchiveUploadResponse`
- `DetectionResponse`
- `DisplayFormat`
- `DisplaySpec`
- `DocumentNotFoundResponse`
- `EmbeddingInput`
- `EvaluationRunRunScoreV2`
- `GroupLimitKind`
- `IndexNotFoundResponse`
- `LimitAnchor`
- `LimitErrorCode`
- `LimitPeriod`
- `LimitProduct`
- `LimitScope`
- `MetricDirectionSpec`
- `MissingGoalItem`
- `ModerationRequest`
- `NamedToolChoice`
- `PassStatisticSpec`
- `PromptTokensDetails`
- `ScoreMetric`
- `SpeechStreamEventTypes`
- `SummaryChunk`
- `SummaryError`
- `SummaryMetadata`
- `SummaryStatus1`
- `TurnDetectionEagerEndEvent`
- `TurnDetectionEndEvent`
- `TurnDetectionEndReason`
- `TurnDetectionResumeEvent`
- `TurnDetectionStartEvent`
- `UpdateDocumentResponse`

</details>

## Provenance

- OpenAPI source: <https://docs.mistral.ai/openapi.yaml>
- Proposed SHA-256: `40029ccac5cbdc306a367952b747a14299da144a10dffa5e3c47d370754ceaca`
- Previously pinned public SHA-256: `7652f1307b3bc6cb7a10526c28788a430246f641cb9785a9f1b7b0dd912cdfae`
- Catalog size: 1,624,813 bytes
- Python SDK: [compare commits](https://github.com/mistralai/client-python/compare/e3444997d52684aaf612ee8fed98f9b8025b95d6...5af31d9b22a108478afafe9c9347c725fb918c07)
- TypeScript SDK: [compare commits](https://github.com/mistralai/client-ts/compare/3e87497eea3ae73f482cd683b043469e72f12389...a08b2e0853e67fcba845742ade5815873f71640f)

## Acceptance

The protected main branch requires a GitHub approving review and the CI `gate` check.
If source generation fails, this PR is a **drift report, not a mergeable SDK update**.
