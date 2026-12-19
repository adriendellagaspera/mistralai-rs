# Fern Rust SDK generator v1 migration

Draft native-generation evaluation against the current production source and policy (SDK 0.5.1, 356 HTTP operations, 358 public method paths). Production remains unchanged.

Pins: Fern CLI 5.245.1 (2026-12-09), Rust generator 1.0.0 (latest documented stable Rust release, 2026-10-19). See https://buildwithfern.com/learn/cli-api-reference/cli-reference/changelog and https://buildwithfern.com/learn/sdks/generators/rust/changelog.

Run `bash sdk-build/fern-v1/build.sh` with the pinned CLI, PyYAML 6.0.3, Docker and Rust installed. Local file output does not require a Fern API token. The SDK Config CLI uses the on-prem generator image `fernenterprise/fern-rust-sdk:1.0.0`, which requires authorized registry access; the anonymous pull failed in run 49028436310. On 2026-12-19 the Docker Hub tag API returned HTTP 200 for `fernapi/fern-rust-sdk:0.48.0` and `0.53.3`, but HTTP 404 for `fernapi/fern-rust-sdk:1.0.0` and `fernenterprise/fern-rust-sdk:1.0.0`. Fern documents [Rust SDK Config generation](https://buildwithfern.com/learn/sdks/current/generators/rust/quickstart) as Enterprise and [local SDK Config generation](https://buildwithfern.com/learn/sdks/current/deep-dives/self-hosted) without a custom registry setting.

This is an external migration blocker, not a missing repository secret. Guest generation is a trial with [one SDK build per session](https://buildwithfern.com/learn/docs/getting-started/try-without-account#usage-limits), not a reliable two-variant CI path. No automatic fallback, Fern Replay, or generated-source patching. Keep the migration gate required until a supported and reproducible generation path is available.

Both wrapped and inline variants are generated, inventoried, checked for formatting, compiled, linted and tested without rewriting generated Rust. The wrapped candidate is additionally exercised against repository tests in a separate integration workspace. The migration PR requires generation-v1 to pass; a skipped diagnostic is not evidence.

Historical patch scripts and their tests remain solely as records of prior experiments. They are not invoked by the generation path and must not be used to qualify or publish a candidate. Historical compatibility notes describe findings from the old source, not verified current behavior. See VALIDATION.md for the current gate.
