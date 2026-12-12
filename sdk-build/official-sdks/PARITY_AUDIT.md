# Pinned Mistral official SDK parity audit

**Evidence only: SDK-observed routes are not approved HTTP contracts.**

## Pinned sources

| Source | Revision |
| --- | --- |
| OpenAPI | `40029ccac5cbdc306a367952b747a14299da144a10dffa5e3c47d370754ceaca` |
| Python | `5af31d9b22a108478afafe9c9347c725fb918c07` |
| TypeScript | `a08b2e0853e67fcba845742ade5815873f71640f` |

## HTTP summary

| Measure | Count |
| --- | ---: |
| Published OpenAPI operations | 356 |
| OpenAPI operations with official SDK taxonomy | 296 |
| Extracted Python SDK methods | 303 |
| Extracted TypeScript SDK methods | 305 |
| Unresolved Python methods | 1 |
| Unresolved TypeScript methods | 1 |
| New HTTP routes observed in both SDKs | 1 |
| New HTTP routes observed in only one SDK | 0 |
| Existing OpenAPI routes with unresolved SDK identity | 0 |
| Public method taxonomy divergences | 1 |

Unresolved methods are not necessarily missing HTTP operations.
Matching uses exact normalized method/path, not inferred request shapes.

## Tier 2 — candidates for contract review

| HTTP route | Official SDKs | Classification |
| --- | --- | --- |
| `POST /v1/observability/evaluations_v2/{evaluation_slug}/runs/compare` | python, typescript | sdk_observed_both |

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
