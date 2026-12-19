# Mistral upstream synchronization

**Human review required** | **Generation: MATERIALIZED / CI PENDING**

> Regenerated candidate. CI verifies technical consistency; a separate
> GitHub PR approval is required to accept API and compatibility changes.

## Summary

| Source | State | Previously pinned → observed |
| --- | --- | --- |
| OpenAPI catalog | **Changed** | `40029ccac5cb` → `f9927e4a9ea7` |
| Python SDK | **Changed** | [`5af31d9b22a1`](https://github.com/mistralai/client-python/commit/5af31d9b22a108478afafe9c9347c725fb918c07) → [`9c155667740d`](https://github.com/mistralai/client-python/commit/9c155667740d4a629f21ed0f3dcca6c45ba303a0) |
| TypeScript SDK | **Changed** | [`a08b2e0853e6`](https://github.com/mistralai/client-ts/commit/a08b2e0853e67fcba845742ade5815873f71640f) → [`21c1ef759743`](https://github.com/mistralai/client-ts/commit/21c1ef759743ac8678a57535d248578e5c518d74) |

**Endpoints:** 356 → 376 (20 added, 0 removed, 66 modified).

## Review checklist

- [ ] Verify the public OpenAPI catalog and official SDK source revisions.
- [ ] Inspect removed/modified operations and schemas for breaking changes.
- [ ] Require regenerated Rust sources and a green CI `gate` check.
- [ ] Approve this PR in GitHub after the final push (never via a lockfile flag).

**Generation attempt:** the pinned public Fern generator has materialized the Rust sources and semantic inventory (376/376 operations, 378 public method paths, no exclusions). Official SDK surface and parity evidence were regenerated and checked against the exact pinned revisions. The final candidate requires the complete CI gate and human compatibility review.

The 20 new operations have explicit names in `policy.yaml`. The workflow history SSE method preserves open JSON data and exposes protocol metadata through Fern's native stream API. See `sdk-build/fern/API_COMPATIBILITY.md` for model changes and resume behavior.

## OpenAPI surface changes

| | Before | After | Added | Removed | Modified |
| --- | ---: | ---: | ---: | ---: | ---: |
| Endpoints | 356 | 376 | 20 | 0 | 66 |
| Schemas | 1139 | 1182 | 44 | 1 | 70 |

A modified schema fingerprint does not necessarily indicate a breaking change.
Removed operations and changed schemas should be reviewed first.

### Most affected API areas

| Area | Added | Removed | Modified |
| --- | ---: | ---: | ---: |
| `/v1/admin` | 9 | 0 | 49 |
| `/v1/context` | 1 | 0 | 6 |
| `/v1/observability` | 4 | 0 | 1 |
| `/v1/service-accounts` | 2 | 0 | 3 |
| `/v1/billing` | 1 | 0 | 1 |
| `/v1/triggers` | 2 | 0 | 0 |
| `/v1/users` | 0 | 0 | 2 |
| `/v1/libraries` | 0 | 0 | 1 |
| `/v1/rag` | 0 | 0 | 1 |
| `/v1/webhooks` | 0 | 0 | 1 |
| `/v1/workflows` | 1 | 0 | 0 |
| `/v2/prompts` | 0 | 0 | 1 |

### Changes needing compatibility review

<details>
<summary>Modified endpoints (66)</summary>

- `DELETE /v1/admin/api-keys/{key_id}`
- `DELETE /v1/admin/spending-limits/{limit_id}`
- `DELETE /v1/admin/user-groups/{group_uuid}`
- `DELETE /v1/admin/user-groups/{group_uuid}/members`
- `DELETE /v1/admin/user-groups/{group_uuid}/workspaces/{workspace_uuid}`
- `DELETE /v1/admin/users-invite/{invite_uuid}`
- `DELETE /v1/admin/users/{user_id}`
- `DELETE /v1/admin/workspaces/{workspace_uuid}`
- `DELETE /v1/admin/workspaces/{workspace_uuid}/remove-users`
- `DELETE /v1/libraries/{library_id}/share`
- `DELETE /v1/webhooks/{webhook_id}`
- `GET /v1/admin/api-keys`
- `GET /v1/admin/audit-logs`
- `GET /v1/admin/rate-limit`
- `GET /v1/admin/roles`
- `GET /v1/admin/scim/sync/{run_id}`
- `GET /v1/admin/spend-limit`
- `GET /v1/admin/spending-limits`
- `GET /v1/admin/spending-limits/{limit_id}`
- `GET /v1/admin/usage`
- `GET /v1/admin/user-groups`
- `GET /v1/admin/user-groups/{group_uuid}`
- `GET /v1/admin/user-groups/{group_uuid}/members`
- `GET /v1/admin/user-groups/{group_uuid}/workspaces`
- `GET /v1/admin/users`
- `GET /v1/admin/users-invite`
- `GET /v1/admin/users/{user_id}`
- `GET /v1/admin/users/{user_id}/workspaces`
- `GET /v1/admin/workspaces`
- `GET /v1/admin/workspaces/{workspace_uuid}/users`
- `GET /v1/billing/budget`
- `GET /v1/context/search-indexes`
- `GET /v1/observability/evaluation-runs_v2/{run_id}`
- `GET /v1/service-accounts`
- `GET /v1/service-accounts/{service_account_id}`
- `GET /v1/users/me/organizations`
- `GET /v1/users/me/workspaces`
- `GET /v2/prompts`
- `PATCH /v1/admin/spending-limits/{limit_id}`
- `PATCH /v1/admin/user-groups/{group_uuid}`
- `PATCH /v1/admin/user-groups/{group_uuid}/organization-role`
- `PATCH /v1/admin/user-groups/{group_uuid}/workspaces/{workspace_uuid}`
- `PATCH /v1/admin/users/{user_id}`
- `PATCH /v1/admin/workspaces/{workspace_uuid}`
- `PATCH /v1/admin/workspaces/{workspace_uuid}/users`
- `PATCH /v1/service-accounts/{service_account_id}`
- `POST /v1/admin/api-keys`
- `POST /v1/admin/scim/sync`
- `POST /v1/admin/spend-limit`
- `POST /v1/admin/spending-limits`
- `POST /v1/admin/user-groups`
- `POST /v1/admin/user-groups/provision-workspace`
- `POST /v1/admin/user-groups/{group_uuid}/members`
- `POST /v1/admin/user-groups/{group_uuid}/workspaces`
- `POST /v1/admin/users`
- `POST /v1/admin/users-invite`
- `POST /v1/admin/users/{user_id}/deactivate`
- `POST /v1/admin/users/{user_id}/reactivate`
- `POST /v1/admin/workspaces`
- `POST /v1/admin/workspaces/{workspace_uuid}/add-users`
- `POST /v1/context/search-indexes`
- `POST /v1/context/search-indexes/{index_name}/search`
- `POST /v1/context/search-indexes/{index_name}/summary_field/{language}`
- `PUT /v1/context/search-indexes/{index_name}`
- `PUT /v1/context/search-indexes/{index_name}/summary_field/{language}`
- `PUT /v1/rag/ingestion_pipeline_configurations/{id}/run_info`

</details>

<details>
<summary>Removed schemas (1)</summary>

- `NumericScoreMetric`

</details>

<details>
<summary>Modified schemas (70)</summary>

- `AdminApiKeyUsageOut`
- `AdminCreateAPIKeyIN`
- `AdminHeldByOut`
- `AdminLimitIn`
- `AdminLimitOut`
- `AdminOrganizationMemberOUT`
- `AdminUsageQueryFilter`
- `AdminUserOUT`
- `AdminUserUsageOut`
- `And`
- `AppliedLimitsOut`
- `AudioAgentCreateRequest`
- `AudioAgentUpdateRequest`
- `AudioSpeechCapabilities`
- `AudioTTSConfig`
- `AudioTranscriptionCapabilities`
- `AuditLogEventType`
- `BaseModelCard`
- `BillingEventType`
- `BudgetDetail`
- `ChatPlan`
- `CreateServiceAccountRequest`
- `CreateSkillRequest`
- `CreateTrigger`
- `CreateWebhook`
- `DeploymentWorkerSpecInput`
- `DeploymentWorkerSpecResponse`
- `EntityType`
- `Equal`
- `GrepRequest`
- `In`
- `KeywordRetriever`
- `LimitErrorCode`
- `LimitProduct`
- `ManagedDeploymentResponse`
- `MetadataFilter`
- `NavigateRequest`
- `NearestNeighbourRetriever`
- `Not`
- `NumericStatistics`
- `ObservabilityErrorCode`
- `Or`
- `OrganizationAdminUsersOUT`
- `PriceData`
- `RRFRetriever`
- `ReadRequest`
- `ScoreFilter`
- `ScoreOperator`
- `ScoreSortInput`
- `SearchRequest`
- `ServiceAccount`
- `SetServiceAccountRolesRequest`
- `SpeechRequest`
- `SystemParamFilter`
- `SystemParamOperator`
- `TargetType`
- `TranscriptionStreamEventTypes`
- `TranscriptionStreamEvents`
- `TransferTarget`
- `Trigger`
- `UpdateServiceAccountRequest`
- `UsageQueryIN`
- `UsageQueryParamsOUT`
- `UsageType`
- `WebhookProvider`
- `WorkflowExecutionResponse`
- `WorkflowExecutionTraceEventsResponse`
- `WorkflowExecutionTraceOTelResponse`
- `WorkflowExecutionTraceSummaryResponse`
- `WorkflowsWorkerSpecUpdate`

</details>

### Additions

<details>
<summary>Added endpoints (20)</summary>

- `DELETE /v1/admin/spending-limits/exemptions/{exemption_id}`
- `DELETE /v1/observability/scorers/{scorer_slug}`
- `GET /v1/admin/budget/seats`
- `GET /v1/admin/spending-cap`
- `GET /v1/admin/spending-limits/exemptions`
- `GET /v1/admin/spending-limits/exemptions/{exemption_id}`
- `GET /v1/admin/spending-limits/{limit_id}/spend`
- `GET /v1/billing/spending-limits/me`
- `GET /v1/observability/scorer-templates`
- `GET /v1/observability/scorer-templates/{slug}`
- `GET /v1/observability/scorers/{scorer_slug}/versions/{version}`
- `GET /v1/workflows/runs/{run_id}/history/stream`
- `POST /v1/admin/spending-cap`
- `POST /v1/admin/spending-limits/exemptions`
- `POST /v1/admin/users/single`
- `POST /v1/context/search-indexes/{index_name}/documents/delete`
- `POST /v1/service-accounts/{service_account_id}/resume`
- `POST /v1/service-accounts/{service_account_id}/suspend`
- `POST /v1/triggers/{trigger_id}/activate`
- `POST /v1/triggers/{trigger_id}/deactivate`

</details>

<details>
<summary>Added schemas (44)</summary>

- `AdminAppliedLimitOut`
- `AdminBudgetErrorOut`
- `AdminErrorOUT`
- `AdminExemptionIn`
- `AdminExemptionOut`
- `AdminExemptionsOut`
- `AdminLimitSpendOut`
- `AdminSeatBudgetsOut`
- `AdminUserAlreadyMemberOUT`
- `AdminUserCreateIN`
- `AmazonConnectDestination`
- `BudgetWindow`
- `DeleteDocumentsByFilterRequest`
- `DeleteDocumentsByFilterResponse`
- `EmptyFilterGroupResponse`
- `ExecutionError`
- `ExemptionTarget`
- `ExemptionTargetType`
- `GetMySpendingLimitsResponse`
- `HistogramBin`
- `IndexRefusedResponse`
- `LimitSource`
- `LimitTarget`
- `ListScorerTemplatesResponse`
- `MyApiKeySpendingLimits`
- `MySpendingLimit`
- `MyUserSpendingLimits`
- `RateLimitExceededOUT`
- `ScorerTemplate`
- `ScorerTemplateVariable`
- `SeatBudgetJSON`
- `SeatsUseJSON`
- `ServiceAccountKind`
- `SpendingBlock`
- `SpendingBlockLimit`
- `SpendingBlocksByProduct`
- `SpendingCapLimits`
- `SpendingCapResponse`
- `SpendingCapUsage`
- `TranscriptionStreamFlushDone`
- `TriggerState`
- `UpdateSpendingCapRequest`
- `ValueOutOfRangeResponse`
- `ZeroEmbeddingResponse`

</details>

## Provenance

- OpenAPI source: <https://docs.mistral.ai/openapi.yaml>
- Proposed SHA-256: `f9927e4a9ea7b6de550c6650ecd0ece20dc1fbe2553cf8e360c54cbe20ce8bc4`
- Previously pinned public SHA-256: `40029ccac5cbdc306a367952b747a14299da144a10dffa5e3c47d370754ceaca`
- Catalog size: 1,749,788 bytes
- Python SDK: [compare commits](https://github.com/mistralai/client-python/compare/5af31d9b22a108478afafe9c9347c725fb918c07...9c155667740d4a629f21ed0f3dcca6c45ba303a0)
- TypeScript SDK: [compare commits](https://github.com/mistralai/client-ts/compare/a08b2e0853e67fcba845742ade5815873f71640f...21c1ef759743ac8678a57535d248578e5c518d74)

## Acceptance

The protected main branch requires a GitHub approving review and the CI `gate` check.
If source generation fails, this PR is a **drift report, not a mergeable SDK update**.
