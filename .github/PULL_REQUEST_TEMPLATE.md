## What and why

<!-- What does this change, and which issue does it close? e.g. Closes #12 -->

## How I tested it

<!-- Commands you ran, and a live Artifactory check if relevant. -->

## Checklist

- [ ] `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass
- [ ] Still read-only: no new HTTP method besides `GET`, allowlist checked
- [ ] No token or secret in output, logs or tests
- [ ] `claude plugin validate .` passes (if `.claude-plugin/`, `skills/` or `launcher/` changed)
- [ ] `CHANGELOG.md` updated under `[Unreleased]` (if users will notice)
