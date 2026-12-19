# Pinned Mistral official SDK parity audit

**Evidence only: SDK-observed routes are not approved HTTP contracts.**

## Pinned sources

| Source | Revision |
| --- | --- |
| OpenAPI | `f9927e4a9ea7b6de550c6650ecd0ece20dc1fbe2553cf8e360c54cbe20ce8bc4` |
| Python | `9c155667740d4a629f21ed0f3dcca6c45ba303a0` |
| TypeScript | `21c1ef759743ac8678a57535d248578e5c518d74` |

## HTTP summary

| Measure | Count |
| --- | ---: |
| Published OpenAPI operations | 356 |
| OpenAPI operations with official SDK taxonomy | 298 |
| Extracted Python SDK methods | 316 |
| Extracted TypeScript SDK methods | 318 |
| Unresolved Python methods | 12 |
| Unresolved TypeScript methods | 12 |
| New HTTP routes observed in both SDKs | 12 |
| New HTTP routes observed in only one SDK | 0 |
| Existing OpenAPI routes with unresolved SDK identity | 0 |
| Public method taxonomy divergences | 1 |

Unresolved methods are not necessarily missing HTTP operations.
Matching uses exact normalized method/path, not inferred request shapes.

## Tier 2 — candidates for contract review

| HTTP route | Official SDKs | Classification |
| --- | --- | --- |
| `DELETE /v1/observability/scorers/{scorer_slug}` | python, typescript | sdk_observed_both |
| `GET /v1/billing/spending-limits/me` | python, typescript | sdk_observed_both |
| `GET /v1/observability/scorer-templates` | python, typescript | sdk_observed_both |
| `GET /v1/observability/scorer-templates/{slug}` | python, typescript | sdk_observed_both |
| `GET /v1/observability/scorers/{scorer_slug}/versions/{version}` | python, typescript | sdk_observed_both |
| `GET /v1/workflows/runs/{run_id}/history/stream` | python, typescript | sdk_observed_both |
| `POST /v1/api-keys/self-revoke` | python, typescript | sdk_observed_both |
| `POST /v1/context/search-indexes/{index_name}/documents/delete` | python, typescript | sdk_observed_both |
| `POST /v1/service-accounts/{service_account_id}/resume` | python, typescript | sdk_observed_both |
| `POST /v1/service-accounts/{service_account_id}/suspend` | python, typescript | sdk_observed_both |
| `POST /v1/triggers/{trigger_id}/activate` | python, typescript | sdk_observed_both |
| `POST /v1/triggers/{trigger_id}/deactivate` | python, typescript | sdk_observed_both |

Machine-readable evidence contains original operation IDs, public
paths, transport variants, and matching failures.

## Tier 3 — non-HTTP resources (Python parser evidence)

- `audio.realtime` (`RealtimeTranscription`; `src/mistralai/extra/realtime/transcription.py`)
- `audio.realtime_speech` (`RealtimeSpeech`; `src/mistralai/extra/realtime/speech.py`)

**Limitations:** a resource class is not proof of WebSocket or
realtime behavior. The TypeScript parser currently extracts HTTP only;
it cannot prove the absence of non-HTTP TypeScript capabilities.

## Next actions

1. Validate HTTP request/response/authentication/error semantics for each
   SDK-observed route before accepting a separate Tier-2 contract.
2. Review parameter rename and stream alias false positives.
3. Inventory Python and TypeScript non-HTTP protocol methods and classify
   realtime/WebSocket vs local convenience helpers.
