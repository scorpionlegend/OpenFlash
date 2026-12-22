## Summary

<!-- What does this change, and why? -->

## Related issue / roadmap phase

<!-- e.g. Closes #12, or "Phase 2 - SWF engine" from the wiki roadmap. -->

## Changes

-

## Testing

<!-- Describe the tests you ran and what they cover. -->

- [ ] `cargo test --workspace`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo fmt --all -- --check`
- [ ] `cargo deny check`
- [ ] Checked with the MSRV toolchain (when dependencies or language features changed)

## Checklist

- [ ] Tests cover the change, or this PR explains why they cannot.
- [ ] No panics on untrusted input; new parsing paths have malformed-input tests.
- [ ] Platform-specific code is confined to `openflash-windows` behind `cfg(windows)`.
- [ ] Public items have rustdoc comments, and the wiki is updated when behavior changes.
- [ ] New dependencies have a documented reason and are not another Flash runtime.
- [ ] Documentation does not claim functionality that is not implemented.
