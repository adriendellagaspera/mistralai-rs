# Fern Rust SDK generator v1 migration

Draft native-generation evaluation against the current production source and policy (SDK 0.5.1, 356 HTTP operations, 358 public method paths). Production remains unchanged.

Pins: Fern CLI 5.245.1 (2026-12-09), Rust generator 1.0.0 (latest documented stable Rust release, 2026-10-19). See https://buildwithfern.com/learn/cli-api-reference/cli-reference/changelog and https://buildwithfern.com/learn/sdks/generators/rust/changelog.

Run `bash sdk-build/fern-v1/build.sh` with the pinned CLI, PyYAML 6.0.3, Docker and Rust installed. Local generation uses the pinned SDK Config adapter; availability of the Docker image must be verified by CI. There is no guest-mode fallback.

Both wrapped and inline variants are generated, inventoried, checked for formatting, compiled, linted and tested without rewriting generated Rust. The wrapped candidate is additionally exercised against repository tests in a separate integration workspace. The migration PR requires generation-v1 to pass; a skipped diagnostic is not evidence.

Historical patch scripts and their tests remain solely as records of prior experiments. They are not invoked by the generation path and must not be used to qualify or publish a candidate. Historical compatibility notes describe findings from the old source, not verified current behavior. See VALIDATION.md for the current gate.
