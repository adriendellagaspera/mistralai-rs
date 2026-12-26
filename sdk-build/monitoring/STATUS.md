# Mistral upstream synchronization

**Human review required** | **Generation: PASSED**

> Automated candidate only. CI verifies technical consistency; a separate
> GitHub PR approval is required to accept API and compatibility changes.

## Summary

| Source | State | Previously pinned → observed |
| --- | --- | --- |
| OpenAPI catalog | **Unchanged** | `f9927e4a9ea7` → `f9927e4a9ea7` |
| Python SDK | **Changed** | [`9c155667740d`](https://github.com/mistralai/client-python/commit/9c155667740d4a629f21ed0f3dcca6c45ba303a0) → [`b53a00c8156b`](https://github.com/mistralai/client-python/commit/b53a00c8156b802392f86d12474ba4d1b4a78f38) |
| TypeScript SDK | **Changed** | [`21c1ef759743`](https://github.com/mistralai/client-ts/commit/21c1ef759743ac8678a57535d248578e5c518d74) → [`a650fd1da77d`](https://github.com/mistralai/client-ts/commit/a650fd1da77d34997799f725f46a153603fa33cd) |

**Endpoints:** 376 → 376 (0 added, 0 removed, 0 modified).

## Review checklist

- [ ] Verify the public OpenAPI catalog and official SDK source revisions.
- [ ] Inspect removed/modified operations and schemas for breaking changes.
- [ ] Require regenerated Rust sources and a green CI `gate` check.
- [ ] Approve this PR in GitHub after the final push (never via a lockfile flag).

**Generation attempt:** successful.

## OpenAPI surface changes

| | Before | After | Added | Removed | Modified |
| --- | ---: | ---: | ---: | ---: | ---: |
| Endpoints | 376 | 376 | 0 | 0 | 0 |
| Schemas | 1182 | 1182 | 0 | 0 | 0 |

A modified schema fingerprint does not necessarily indicate a breaking change.
Removed operations and changed schemas should be reviewed first.

### Most affected API areas

| Area | Added | Removed | Modified |
| --- | ---: | ---: | ---: |

### Changes needing compatibility review

### Additions

## Provenance

- OpenAPI source: <https://docs.mistral.ai/openapi.yaml>
- Proposed SHA-256: `f9927e4a9ea7b6de550c6650ecd0ece20dc1fbe2553cf8e360c54cbe20ce8bc4`
- Previously pinned public SHA-256: `f9927e4a9ea7b6de550c6650ecd0ece20dc1fbe2553cf8e360c54cbe20ce8bc4`
- Catalog size: 1,749,788 bytes
- Python SDK: [compare commits](https://github.com/mistralai/client-python/compare/9c155667740d4a629f21ed0f3dcca6c45ba303a0...b53a00c8156b802392f86d12474ba4d1b4a78f38)
- TypeScript SDK: [compare commits](https://github.com/mistralai/client-ts/compare/21c1ef759743ac8678a57535d248578e5c518d74...a650fd1da77d34997799f725f46a153603fa33cd)

## Acceptance

The protected main branch requires a GitHub approving review and the CI `gate` check.
If source generation fails, this PR is a **drift report, not a mergeable SDK update**.
