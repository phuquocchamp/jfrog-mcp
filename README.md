[![Release](https://img.shields.io/github/v/release/phuquocchamp/jfrog-mcp?logo=github)](https://github.com/phuquocchamp/jfrog-mcp/releases)
[![CI](https://github.com/phuquocchamp/jfrog-mcp/actions/workflows/ci.yml/badge.svg)](https://github.com/phuquocchamp/jfrog-mcp/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/Rust-1.85+_·_2024_edition-CE422B?logo=rust&logoColor=white)](https://www.rust-lang.org)
[![MCP](https://img.shields.io/badge/MCP-rmcp_3.x_·_stdio-6E56CF)](https://modelcontextprotocol.io)
[![Claude Code](https://img.shields.io/badge/Claude_Code-plugin-D97757?logo=anthropic&logoColor=white)](https://code.claude.com)
[![JFrog](https://img.shields.io/badge/JFrog-Artifactory-40BE46?logo=jfrog&logoColor=white)](https://jfrog.com/artifactory/)
[![License](https://img.shields.io/github/license/phuquocchamp/jfrog-mcp)](LICENSE)

<a id="readme-top"></a>

<div align="center">

# jfrog-mcp

**Read-only JFrog Artifactory for AI agents.**

Ask Claude *"latest Windows x64 build of myapp"* and get the version, a verified download URL, its size and sha256, and a ready `curl` command.

[**Install**](#-installation) · [**Tools**](#-tools) · [**Request Feature**](https://github.com/phuquocchamp/jfrog-mcp/issues/new?template=feature_request.yml) · [**Report Bug**](https://github.com/phuquocchamp/jfrog-mcp/issues/new?template=bug_report.yml)

</div>

---

<details>
  <summary>Table of Contents</summary>
  <ol>
    <li>
      <a href="#-about-the-project">About The Project</a>
      <ul>
        <li><a href="#-the-problem">The Problem</a></li>
        <li><a href="#-the-approach">The Approach</a></li>
        <li><a href="#%EF%B8%8F-architecture">Architecture</a></li>
        <li><a href="#-built-with">Built With</a></li>
      </ul>
    </li>
    <li><a href="#%EF%B8%8F-project-structure">Project Structure</a></li>
    <li>
      <a href="#-getting-started">Getting Started</a>
      <ul>
        <li><a href="#-prerequisites">Prerequisites</a></li>
        <li><a href="#-installation">Installation</a></li>
        <li><a href="#%EF%B8%8F-configuration">Configuration</a></li>
        <li><a href="#-other-ways-to-install">Other Ways To Install</a></li>
      </ul>
    </li>
    <li><a href="#-usage">Usage</a></li>
    <li><a href="#-tools">Tools</a></li>
    <li><a href="#-development">Development</a></li>
    <li><a href="#%EF%B8%8F-roadmap">Roadmap</a></li>
    <li><a href="#-contributing">Contributing</a></li>
    <li><a href="#-license">License</a></li>
    <li><a href="#-contact">Contact</a></li>
  </ol>
</details>

## 📖 About The Project

`jfrog-mcp` is a Rust [MCP](https://modelcontextprotocol.io) server plus a Claude skill (`jfrog-artifacts`), shipped together as a Claude Code plugin. They give AI agents safe, read-only access to a JFrog Artifactory instance.

### 🧩 The Problem

Finding the right build in Artifactory means clicking through repositories and version folders, guessing which folder is the newest (`rc.9` or `rc.23`?), and copying a URL and checksum by hand. Giving an AI agent raw API access to do it for you is risky: the token can leak into output, and nothing stops it from reaching repositories it should not touch.

### 🧭 The Approach

- **Read-only.** The server sends only `GET` requests. Every tool carries the `readOnlyHint` annotation.
- **Scoped.** Only repositories in `JFROG_ALLOWED_REPOS` are reachable. Paths with `..` are rejected before any request is sent.
- **Correct "latest".** The server reads the published release manifest (`latest.json`, `latest-rc.json`) first. Without one, it sorts version folders by semver, so `rc.23` sorts after `rc.9`.
- **Verified links.** Each link comes with size and sha256 from Artifactory. The ready `curl` command reads `$JFROG_ACCESS_TOKEN`, so the token never appears in output or logs.
- **No ports, no daemon.** Claude Code starts the server as a child process and talks to it over stdio. The server exits when the session ends.
- **One-step install.** The plugin downloads a prebuilt, checksum-verified binary on first start. No clone, no Rust toolchain.

### 🏗️ Architecture

```mermaid
flowchart LR
    U([You]) -->|question| C[Claude Code]
    S["skill: jfrog-artifacts<br/>product → repo/path,<br/>which tools to call"] -.->|guides| C
    C <-->|"JSON-RPC over stdio"| M["jfrog-mcp<br/>rmcp 3.x, 6 tools"]
    M -->|calls| K["jfrog-core<br/>config · allowlist · semver"]
    K -->|"HTTPS GET + Bearer"| A[(Artifactory REST API)]
```

A call to `get_latest_version` runs through these steps:

1. Claude sends `tools/call`.
2. `jfrog-mcp` parses and validates the parameters.
3. `jfrog-core` checks the allowlist.
4. `jfrog-core` reads `latest.json`.
5. The server returns structured JSON with URL, size and sha256 for each file.

### 🧱 Built With

| Layer | Choice |
|---|---|
| MCP server | Rust 2024 edition, [`rmcp`](https://crates.io/crates/rmcp) 3.x over stdio, `tokio` |
| Artifactory client | `reqwest` with rustls, `serde`, `semver`; no MCP dependency, so a CLI can reuse it |
| Agent guidance | Claude skill `jfrog-artifacts` (product map, tool order, answer format) |
| Distribution | Claude Code plugin + marketplace, POSIX launcher, GitHub Releases |
| Tests | Unit tests, [`wiremock`](https://crates.io/crates/wiremock) HTTP mocks, live read-only tests, stdio smoke script |
| CI | GitHub Actions: version check, tests, builds for macOS, Linux (musl) and Windows on each `v*` tag |

<p align="right">(<a href="#readme-top">back to top</a>)</p>

## 🗂️ Project Structure

```
jfrog-mcp/
├── .claude-plugin/
│   ├── plugin.json            # Plugin manifest: version, MCP server registration
│   └── marketplace.json       # Lets `claude plugin marketplace add phuquocchamp/jfrog-mcp` find the plugin
├── crates/
│   ├── jfrog-mcp/             # Thin MCP adapter: tool definitions, schemas, error mapping; logs to stderr only
│   └── jfrog-core/            # All JFrog logic: env config, allowlist and path guard, REST client, semver, services
├── launcher/
│   └── jfrog-mcp-launch       # Plugin entry point: finds or downloads the release binary, verifies sha256
├── skills/
│   └── jfrog-artifacts/       # Claude skill: product map, which tools to call in which order
├── scripts/
│   └── mcp_smoke.py           # End-to-end smoke test over stdio
├── .github/
│   ├── workflows/             # ci.yml (fmt, clippy, tests, shellcheck), release.yml (tag → binaries)
│   └── ISSUE_TEMPLATE/        # Bug report and feature request forms
├── CHANGELOG.md · CONTRIBUTING.md · CODE_OF_CONDUCT.md · SECURITY.md · LICENSE
```

<p align="right">(<a href="#readme-top">back to top</a>)</p>

## 🚀 Getting Started

### ✅ Prerequisites

* [Claude Code](https://code.claude.com)
* An Artifactory access token with read permission
* macOS or Linux for the one-step plugin install. On Windows, see [Other Ways To Install](#-other-ways-to-install).

### 📦 Installation

1. Set your settings, e.g. in `~/.zshrc.local`, then open a new terminal:
   ```sh
   export JFROG_URL=https://artifacts.example.com
   export JFROG_ACCESS_TOKEN=...          # your own token
   export JFROG_ALLOWED_REPOS=my-generic-local
   ```
   The `curl` commands the skill gives you read `$JFROG_ACCESS_TOKEN` too, so keep it in your shell.

2. Install the plugin. It brings the `jfrog` server and the `jfrog-artifacts` skill:
   ```sh
   claude plugin marketplace add phuquocchamp/jfrog-mcp
   claude plugin install jfrog-mcp@jfrog-mcp --scope user    # or --scope project
   ```
   Inside a session, `/plugin install jfrog-mcp --marketplace phuquocchamp/jfrog-mcp` does both steps (Claude Code 2.1.275 or later).

3. *Optional:* put your product map in `~/.claude/jfrog-products.md`. The layout is in [`SKILL.md`](skills/jfrog-artifacts/SKILL.md).

4. Start `claude` from a terminal that has `JFROG_*` set, and check the connection:
   ```sh
   claude mcp list
   # plugin:jfrog-mcp:jfrog: … ✔ Connected
   ```

The first start downloads the server binary that matches the plugin version from [GitHub Releases](https://github.com/phuquocchamp/jfrog-mcp/releases), checks its sha256, and caches it in `~/.cache/jfrog-mcp/<version>/`. This takes a few seconds, once.

**Update:** `claude plugin update jfrog-mcp@jfrog-mcp`. A new plugin version fetches its matching binary.

**Troubleshoot:** if the server does not connect, read its log in `/mcp`. Token and settings problems show there, for example `token rejected`.

### ⚙️ Configuration

| Variable | Required | Default | Meaning |
|---|---|---|---|
| `JFROG_URL` | yes | | Base URL, https (http only for localhost) |
| `JFROG_ACCESS_TOKEN` | yes | | Identity or reference token with read permission; never logged |
| `JFROG_ALLOWED_REPOS` | yes | | Comma-separated repository keys; empty means the server refuses to start |
| `JFROG_TIMEOUT_SECS` | no | `15` | HTTP timeout per request |
| `JFROG_MAX_RESULTS` | no | `50` | Default result limit for listings and searches |
| `RUST_LOG` | no | `jfrog_mcp=info,jfrog_core=info` | Log filter; logs go to stderr |
| `JFROG_MCP_BIN` | no | | Plugin only: run this binary instead of the release download |

Settings reach the server through `${...}` expansion in [`plugin.json`](.claude-plugin/plugin.json). A missing `${VAR}` shows as `Missing environment variables` in `claude mcp list`. No secret is stored in the plugin.

The plugin starts the server through [`launcher/jfrog-mcp-launch`](launcher/jfrog-mcp-launch), which picks the binary in this order:

1. `$JFROG_MCP_BIN`, if set.
2. The cached release binary for this plugin version, downloaded first if it is missing. Builds exist for macOS (arm64, x64) and Linux (x64, arm64, static musl).
3. `jfrog-mcp` on `PATH`, only if the download fails or there is no build for the platform.

### 🧰 Other Ways To Install

**Without the plugin.** Install the binary yourself, from a [release asset](https://github.com/phuquocchamp/jfrog-mcp/releases) or from source with Rust (`rustup`), then register it:

```sh
cargo install --git https://github.com/phuquocchamp/jfrog-mcp jfrog-mcp   # → ~/.cargo/bin/jfrog-mcp
jfrog-mcp --check
# ok: https://artifacts.example.com/ (Artifactory 7.x), allowed repos: my-generic-local
claude mcp add --scope user jfrog \
  -e 'JFROG_URL=${JFROG_URL}' -e 'JFROG_ACCESS_TOKEN=${JFROG_ACCESS_TOKEN}' \
  -e 'JFROG_ALLOWED_REPOS=${JFROG_ALLOWED_REPOS}' -- jfrog-mcp
```

To get the skill as well, copy [`skills/jfrog-artifacts/`](skills/jfrog-artifacts) into `~/.claude/skills/`.

**Windows.** Claude Code cannot run the shell launcher there. Download `jfrog-mcp-x86_64-pc-windows-msvc.exe` from the release, then register it and copy the skill as above.

**Claude Desktop / Cursor.** Apps opened from the Dock do not read your shell profile, so `${...}` has nothing to expand and `PATH` has no `~/.cargo/bin`. Give them the absolute binary path and the values directly, e.g. in `claude_desktop_config.json`:

```json
{
  "mcpServers": {
    "jfrog": {
      "command": "/Users/YOU/.cargo/bin/jfrog-mcp",
      "env": {
        "JFROG_URL": "https://artifacts.example.com",
        "JFROG_ACCESS_TOKEN": "YOUR_TOKEN",
        "JFROG_ALLOWED_REPOS": "my-generic-local"
      }
    }
  }
}
```

This file then holds your token: keep it out of git and readable only by you.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

## 🧑‍💻 Usage

Ask in plain language. The skill tells Claude which tools to call:

- *"Latest Windows x64 download link for myapp"*
- *"Newest release candidate of myapp for Linux"*
- *"sha256 of myapp 2.4.1 for macOS"*
- *"What versions of myapp exist?"*

A typical answer gives the version and whether it is stable or a pre-release, the direct URL, size and sha256, a `curl` line that reads `$JFROG_ACCESS_TOKEN`, and the command to check the file (`shasum -a 256` or `Get-FileHash`).

<p align="right">(<a href="#readme-top">back to top</a>)</p>

## 🛠️ Tools

| Tool | What it does |
|---|---|
| `server_status` | Artifactory version and allowed repositories (connection check) |
| `list_repositories` | Allowed repositories, optional package-type filter |
| `list_folder` | Folder listing, newest version first; `deep` for recursive files with sha256 |
| `search_artifacts` | Name search with `*`/`?`, newest first |
| `get_latest_version` | Release manifest (`latest.json`/`latest-rc.json`) first, else newest semver folder with matching files |
| `get_download_link` | URL, size, sha256 and a `curl` line that reads `$JFROG_ACCESS_TOKEN` |

Every tool is read-only and returns structured JSON. Errors the caller can fix come back as tool errors the model can read: repository not allowed, bad path, not found, ambiguous name, token rejected.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

## 🔧 Development

### Run from a clone

```sh
git clone https://github.com/phuquocchamp/jfrog-mcp.git && cd jfrog-mcp
cargo build --release
JFROG_MCP_BIN=$PWD/target/release/jfrog-mcp claude --plugin-dir .   # load this checkout as the plugin
```

`--plugin-dir .` loads the server and skill from this folder for one session. Put a local product map in `skills/jfrog-artifacts/products.local.md`; git ignores it.

### Test

```sh
cargo test --workspace                                         # unit + mock-HTTP tests

# Live, read-only. Point them at a folder with one sub-folder per version:
export JF_TEST_BASE=com/example/myapp JF_TEST_PATTERN='myapp-*-x64.zip'
cargo test -p jfrog-core --test api -- --ignored --nocapture
JF_SMOKE_BASE=$JF_TEST_BASE JF_SMOKE_PATTERN=$JF_TEST_PATTERN \
  python3 scripts/mcp_smoke.py jfrog-mcp                       # end-to-end over stdio
claude plugin validate .                                       # plugin and marketplace manifests
```

### Release

1. Set the same version in `Cargo.toml` (`[workspace.package]`) and `.claude-plugin/plugin.json`, and commit.
2. Tag and push: `git tag v0.2.0 && git push origin v0.2.0`.
3. [`release.yml`](.github/workflows/release.yml) checks that the versions match the tag, runs the tests, builds every target, and publishes `jfrog-mcp-<target>[.exe]` with a `.sha256` for each.

Users get the new binary when they update the plugin. Push the tag before they update: until the release exists, the launcher falls back to `jfrog-mcp` on `PATH`.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

## 🗺️ Roadmap

- [x] Six read-only tools: status, repositories, folders, search, latest version, download link
- [x] Release manifest support (`latest.json`, `latest-rc.json`) with semver fallback
- [x] Repository allowlist and path guard
- [x] Claude Code plugin with a one-step install and prebuilt binaries
- [ ] One-step plugin install on Windows
- [ ] Standalone CLI on top of `jfrog-core`

See the [open issues](https://github.com/phuquocchamp/jfrog-mcp/issues) for proposed features and known issues.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

## 🤝 Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) for the ground rules, setup and checks, and follow the [Code of Conduct](CODE_OF_CONDUCT.md).

1. Open an [issue](https://github.com/phuquocchamp/jfrog-mcp/issues/new/choose) for a bug or a feature idea.
2. Fork the repository and create a branch (`git checkout -b feat/my-change`).
3. Keep the server read-only: no tool may send anything but `GET`.
4. Run `cargo fmt`, `cargo clippy` and `cargo test`, then open a pull request.

Found a security problem? Report it privately, as described in [SECURITY.md](SECURITY.md). Changes per release are in [CHANGELOG.md](CHANGELOG.md).

<p align="right">(<a href="#readme-top">back to top</a>)</p>

## 📄 License

Distributed under the MIT License. See [`LICENSE`](LICENSE) for details.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

## 📬 Contact

Project maintainer: [@phuquocchamp](https://github.com/phuquocchamp)

Project Link: [https://github.com/phuquocchamp/jfrog-mcp](https://github.com/phuquocchamp/jfrog-mcp)

<p align="right">(<a href="#readme-top">back to top</a>)</p>
