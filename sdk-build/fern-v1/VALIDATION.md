# Native Fern v1 validation scope

Baseline: main 5f9b9e4bf34a32f8cbb73be6c93588ca8c7d874e, SDK 0.5.1, 356 HTTP operations, 358 public method paths, zero excluded. Actual counts must be taken from the new resolution and generated inventories, not historical notes.

The native candidate must preserve required API and runtime contracts, including conditional SSE, multipart SSE and binary uploads/downloads, OAuth token refresh, request executor and custom HTTP client injection, raw responses, pagination, query helpers and resource topology or explicitly reviewed breaking changes. Historical patch-based results are not evidence of native support.

The migration CI must generate both parameter styles with the pinned generator via the supported local SDK Config generation path, retain logs and untouched candidate archives, and pass formatting, compilation, Clippy, generated-crate tests and the repository integration tests. Differences between parameter styles are recorded for review; a passing compile does not prove complete semantic parity. The production SDK and its checks remain unchanged. No production cutover or publication is authorized by this diagnostic.

Status (2026-12-19): blocked on generator distribution. Anonymous local adapter access failed (Docker exit 125, run 49028436310). Docker Hub does not expose a public `fernapi/fern-rust-sdk:1.0.0` tag; Fern documents the current Rust SDK Config generator and self-hosted generation as Enterprise. The previous mandatory `FERN_TOKEN` was removed rather than relaxing the gate or assuming a token grants registry access. Guest mode has a one-build-per-session quota and cannot meet this two-variant gate. Native generated-crate and repository integration checks remain unverified.
