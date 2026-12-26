# Pinned Mistral official SDK parity audit

**Evidence only: SDK-observed routes are not approved HTTP contracts.**

## Pinned sources

| Source | Revision |
| --- | --- |
| OpenAPI | `f9927e4a9ea7b6de550c6650ecd0ece20dc1fbe2553cf8e360c54cbe20ce8bc4` |
| Python | `b53a00c8156b802392f86d12474ba4d1b4a78f38` |
| TypeScript | `a650fd1da77d34997799f725f46a153603fa33cd` |

## HTTP summary

| Measure | Count |
| --- | ---: |
| Published OpenAPI operations | 376 |
| OpenAPI operations with official SDK taxonomy | 309 |
| Extracted Python SDK methods | 321 |
| Extracted TypeScript SDK methods | 323 |
| Unresolved Python methods | 6 |
| Unresolved TypeScript methods | 6 |
| New HTTP routes observed in both SDKs | 6 |
| New HTTP routes observed in only one SDK | 0 |
| Existing OpenAPI routes with unresolved SDK identity | 0 |
| Public method taxonomy divergences | 1 |

Unresolved methods are not necessarily missing HTTP operations.
Matching uses exact normalized method/path, not inferred request shapes.

## Tier 2 — candidates for contract review

| HTTP route | Official SDKs | Classification |
| --- | --- | --- |
| `DELETE /v1/observability/destinations/{destination_id}` | python, typescript | sdk_observed_both |
| `GET /v1/observability/destinations` | python, typescript | sdk_observed_both |
| `GET /v1/observability/destinations/{destination_id}` | python, typescript | sdk_observed_both |
| `POST /v1/api-keys/self-revoke` | python, typescript | sdk_observed_both |
| `POST /v1/observability/destinations` | python, typescript | sdk_observed_both |
| `PUT /v1/observability/destinations/{destination_id}` | python, typescript | sdk_observed_both |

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
