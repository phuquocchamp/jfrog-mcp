# Contributing to jfrog-mcp

Thanks for your interest in jfrog-mcp. Bug reports, feature ideas and pull requests are welcome.

By taking part you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md).

## Report a bug or ask for a feature

Open an [issue](https://github.com/phuquocchamp/jfrog-mcp/issues/new/choose) and pick the template. For a bug, include the jfrog-mcp version (`jfrog-mcp --version`), your OS, your Artifactory version and the server log from `/mcp`.

Never paste an access token, an internal hostname you cannot share, or a full download URL into an issue.

To report a security problem, do not open an issue. Follow [SECURITY.md](SECURITY.md).

## Ground rules

These keep the project safe to hand to an AI agent. A pull request that breaks one will not be merged.

- **Read-only.** Every tool sends only `GET` requests and carries `readOnlyHint`.
- **Allowlist first.** Every request goes through the repository allowlist and the path guard in `jfrog-core`.
- **No secrets in output.** The token never appears in tool results, logs or errors. Commands use `$JFROG_ACCESS_TOKEN`.
- **stdout is JSON-RPC.** The server and the launcher write logs to stderr only.

## Set up

You need Rust (`rustup`; the toolchain in `rust-toolchain.toml` is installed automatically) and [Claude Code](https://code.claude.com).

```sh
git clone https://github.com/phuquocchamp/jfrog-mcp.git && cd jfrog-mcp
cargo build --release
JFROG_MCP_BIN=$PWD/target/release/jfrog-mcp claude --plugin-dir .
```

## Where to change what

| Change | Place |
|---|---|
| Artifactory logic, allowlist, semver | `crates/jfrog-core/` |
| A tool, its parameters or schema | `crates/jfrog-mcp/src/tools/` |
| How Claude uses the tools | `skills/jfrog-artifacts/SKILL.md` |
| How the plugin finds the binary | `launcher/jfrog-mcp-launch` (POSIX `sh`, no bashisms) |
| Plugin metadata | `.claude-plugin/` |

## Before you open a pull request

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
claude plugin validate .        # if you changed .claude-plugin/, skills/ or launcher/
```

CI runs the same checks, except plugin validation.

- Keep one change per pull request, and add tests for new behavior (`wiremock` for HTTP).
- Write commit messages in the [Conventional Commits](https://www.conventionalcommits.org) style: `feat:`, `fix:`, `docs:`, `chore:`.
- Add a line under `## [Unreleased]` in [CHANGELOG.md](CHANGELOG.md) for anything a user would notice.

## Releases

The maintainer releases. The steps are in the README under [Release](README.md#release).
