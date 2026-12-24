# Changelog

All notable changes to jfrog-mcp (server, skill and plugin) are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.1] - 2026-12-24

### Added
- Community files: license, contributing guide, code of conduct, security policy, issue and pull request templates.
- CI workflow: format, lint and tests on every push and pull request.

### Fixed
- TLS trusts the system CA store (or the file in `SSL_CERT_FILE`) instead of a list built into the binary, so the server works behind a proxy with its own CA and with an internal CA.

## [0.1.0] - 2026-12-04

### Added
- MCP server `jfrog-mcp` with six read-only tools: `server_status`, `list_repositories`, `list_folder`, `search_artifacts`, `get_latest_version`, `get_download_link`.
- Release manifest support (`latest.json`, `latest-rc.json`), with semver ordering of version folders as a fallback.
- Repository allowlist (`JFROG_ALLOWED_REPOS`) and a path guard that rejects `..`.
- Claude skill `jfrog-artifacts`, with a per-user product map in `~/.claude/jfrog-products.md`.
- Claude Code plugin and marketplace: install with `claude plugin install jfrog-mcp@jfrog-mcp`, no clone or Rust toolchain needed.
- Launcher that downloads the release binary for the plugin version, checks its sha256 and caches it.
- Release workflow: binaries for macOS (arm64, x64), Linux (x64, arm64, musl) and Windows (x64) on each `v*` tag.

[Unreleased]: https://github.com/phuquocchamp/jfrog-mcp/compare/v0.1.1...HEAD
[0.1.1]: https://github.com/phuquocchamp/jfrog-mcp/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/phuquocchamp/jfrog-mcp/releases/tag/v0.1.0
