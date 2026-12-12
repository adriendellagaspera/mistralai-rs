# Fern Rust SDK generator v1 migration

Draft native-generation evaluation against the current production source and policy (SDK 0.5.1, 356 HTTP operations, 358 public method paths). Production remains unchanged.

Pins: Fern CLI 5.245.1 (2026-12-09), Rust generator 1.0.0 (latest documented stable Rust release, 2026-10-19). See https://buildwithfern.com/learn/cli-api-reference/cli-reference/changelog and https://buildwithfern.com/learn/sdks/generators/rust/changelog.

Run `bash sdk-build/fern-v1/build.sh` with the pinned CLI, PyYAML 6.0.3, Rust and an organization-scoped `FERN_TOKEN` (GitHub Actions secret in CI). Authenticated cloud generation is the default; guest mode is not used. For authorized access to the on-prem image, use `FERN_V1_MODE=local` with Docker. The anonymous pull of `fernenterprise/fern-rust-sdk:1.0.0` failed with access denied in run 49028436310. Both paths disable Fern Replay. No automatic fallback or generated-source patching.

Both wrapped and inline variants are generated, inventoried, checked for formatting, compiled, linted and tested without rewriting generated Rust. The wrapped candidate is additionally exercised against repository tests in a separate integration workspace. The migration PR requires generation-v1 to pass; a skipped diagnostic is not evidence.

Historical patch scripts and their tests remain solely as records of prior experiments. They are not invoked by the generation path and must not be used to qualify or publish a candidate. Historical compatibility notes describe findings from the old source, not verified current behavior. See VALIDATION.md for the current gate.
