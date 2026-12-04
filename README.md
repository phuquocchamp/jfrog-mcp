# jfrog-mcp: read-only JFrog Artifactory for AI agents

Ask Claude "latest Windows x64 build of *product*" and get the version, a verified download URL, its size and sha256, and a ready `curl` command. `jfrog-mcp` is a Rust [MCP](https://modelcontextprotocol.io) server (`jfrog-mcp`) plus a Claude skill (`jfrog-artifacts`) that give AI agents safe, read-only access to a JFrog Artifactory instance.

- **Read-only.** The server sends only `GET` requests. Every tool carries the `readOnlyHint` annotation.
- **Scoped.** Only repositories in `JFROG_ALLOWED_REPOS` are reachable. Paths with `..` are rejected before any request is sent.
- **Correct "latest".** The server reads the published release manifest (`latest.json`, `latest-rc.json`) first. Without one, it sorts version folders by semver, so `rc.23` sorts after `rc.9`.
- **Verified links.** Each link comes with size and sha256 from Artifactory. A ready `curl` command reads `$JFROG_ACCESS_TOKEN`, so the token never appears in output or logs.
- **No ports, no daemon.** Claude Code starts `jfrog-mcp` as a child process and talks to it over stdio. The server exits when the session ends.

## How it works

```mermaid
flowchart LR
    U([You]) -->|question| C[Claude Code]
    S["skill: jfrog-artifacts<br/>product → repo/path,<br/>which tools to call"] -.->|guides| C
    C <-->|"JSON-RPC over stdio"| M["jfrog-mcp<br/>rmcp 3.x, 6 tools"]
    M -->|calls| K["jfrog-core<br/>config · allowlist · semver"]
    K -->|"HTTPS GET + Bearer"| A[(Artifactory REST API)]
```

| Part | Role |
|---|---|
| `skills/jfrog-artifacts/` | Maps product names to repository and path, and says which tools to call in which order |
| `crates/jfrog-mcp/` | Thin MCP adapter: tool definitions, input and output schemas, error mapping. Logs go to stderr only, because stdout carries JSON-RPC |
| `crates/jfrog-core/` | All JFrog logic: env config, allowlist and path guard, REST client, semver ordering, services. It has no MCP dependency, so a CLI can reuse it |

A call to `get_latest_version` runs through these steps:

1. Claude sends `tools/call`.
2. `jfrog-mcp` parses and validates the parameters.
3. `jfrog-core` checks the allowlist.
4. `jfrog-core` reads `latest.json`.
5. The server returns structured JSON with URL, size and sha256 for each file.

## Quick start

You need [Claude Code](https://code.claude.com) and an Artifactory access token with read permission. You do not need to clone this repository or install Rust.

1. Set your settings, e.g. in `~/.zshrc.local`, then open a new terminal:

   ```sh
   export JFROG_URL=https://artifacts.example.com
   export JFROG_ACCESS_TOKEN=...          # your own token
   export JFROG_ALLOWED_REPOS=my-generic-local
   ```

   The `curl` commands the skill gives you read `$JFROG_ACCESS_TOKEN` too, so keep it in your shell.

2. Install the Claude Code plugin. It brings the `jfrog` server and the `jfrog-artifacts` skill:

   ```sh
   claude plugin marketplace add phuquocchamp/jfrog-mcp
   claude plugin install jfrog-mcp@jfrog-mcp --scope user    # or --scope project
   ```

   Inside a session, `/plugin install jfrog-mcp --marketplace phuquocchamp/jfrog-mcp` does both steps (Claude Code 2.1.275 or later).

3. Optional: put your product map in `~/.claude/jfrog-products.md`. The layout is in [`SKILL.md`](skills/jfrog-artifacts/SKILL.md).

4. Start `claude` from a terminal that has `JFROG_*` set. `claude mcp list` should show `plugin:jfrog-mcp:jfrog: … ✔ Connected`. Then ask normally, for example "latest Windows x64 download link for *product*".

The first start downloads the server binary that matches the plugin version from [GitHub Releases](https://github.com/phuquocchamp/jfrog-mcp/releases), checks its sha256, and caches it in `~/.cache/jfrog-mcp/<version>/`. This takes a few seconds once. To update, run `claude plugin update jfrog-mcp@jfrog-mcp`: a new plugin version fetches its matching binary.

If the server does not connect, look at its log in `/mcp`. Token or settings problems show there, for example `token rejected`.

### How the plugin starts the server

The plugin runs [`launcher/jfrog-mcp-launch`](launcher/jfrog-mcp-launch), a POSIX shell script, in this order:

1. `$JFROG_MCP_BIN`, if set. Use this to run your own build.
2. The cached release binary for this plugin version, downloading it first if it is missing. Builds exist for macOS (arm64, x64) and Linux (x64, arm64, static musl).
3. `jfrog-mcp` on `PATH`, only if the download fails or there is no build for the platform.

Settings come from your environment through `${...}` expansion in [`plugin.json`](.claude-plugin/plugin.json). A missing `${VAR}` shows as `Missing environment variables` in `claude mcp list`. No secret is stored in the plugin.

**Windows:** Claude Code cannot run the shell launcher there. Download `jfrog-mcp-x86_64-pc-windows-msvc.exe` from the release, and register it with `claude mcp add` (see "Without the plugin" below). Then install the skill: copy `skills/jfrog-artifacts/` into `~/.claude/skills/`.

### Without the plugin

Install the binary yourself, either from a release asset or from source with Rust (`rustup`):

```sh
cargo install --git https://github.com/phuquocchamp/jfrog-mcp jfrog-mcp   # → ~/.cargo/bin/jfrog-mcp
jfrog-mcp --check
# ok: https://artifacts.example.com/ (Artifactory 7.x), allowed repos: my-generic-local
claude mcp add --scope user jfrog \
  -e 'JFROG_URL=${JFROG_URL}' -e 'JFROG_ACCESS_TOKEN=${JFROG_ACCESS_TOKEN}' \
  -e 'JFROG_ALLOWED_REPOS=${JFROG_ALLOWED_REPOS}' -- jfrog-mcp
```

## Environment variables

| Variable | Required | Default | Meaning |
|---|---|---|---|
| `JFROG_URL` | yes | | Base URL, https (http only for localhost) |
| `JFROG_ACCESS_TOKEN` | yes | | Identity or reference token with read permission; never logged |
| `JFROG_ALLOWED_REPOS` | yes | | Comma-separated repository keys; empty means the server refuses to start |
| `JFROG_TIMEOUT_SECS` | no | `15` | HTTP timeout per request |
| `JFROG_MAX_RESULTS` | no | `50` | Default result limit for listings and searches |
| `RUST_LOG` | no | `jfrog_mcp=info,jfrog_core=info` | Log filter; logs go to stderr |
| `JFROG_MCP_BIN` | no | | Plugin only: run this binary instead of the release download |

## Develop

```sh
git clone https://github.com/phuquocchamp/jfrog-mcp.git && cd jfrog-mcp
cargo build --release
JFROG_MCP_BIN=$PWD/target/release/jfrog-mcp claude --plugin-dir .   # load this checkout as the plugin
```

`--plugin-dir .` loads the server and skill from this folder for one session. Put a local product map in `skills/jfrog-artifacts/products.local.md`; git ignores it.

### Release

1. Set the same version in `Cargo.toml` (`[workspace.package]`) and `.claude-plugin/plugin.json`, and commit.
2. Tag and push: `git tag v0.2.0 && git push origin v0.2.0`.
3. [`release.yml`](.github/workflows/release.yml) checks that the versions match the tag, runs the tests, builds every target, and publishes `jfrog-mcp-<target>[.exe]` with a `.sha256` for each.

Users get the new binary when they update the plugin. Push the tag before users update: until the release exists, the launcher falls back to `jfrog-mcp` on `PATH`.

## Other clients

### Claude Desktop / Cursor

Apps opened from the Dock do not read `~/.zshrc.local`, so `${...}` has nothing to expand and `PATH` has no `~/.cargo/bin`. Give them the absolute binary path and the values directly. Add it to `claude_desktop_config.json`:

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

## Tools

| Tool | What it does |
|---|---|
| `server_status` | Artifactory version and allowed repositories (connection check) |
| `list_repositories` | Allowed repositories, optional package-type filter |
| `list_folder` | Folder listing, newest version first; `deep` for recursive files with sha256 |
| `search_artifacts` | Name search with `*`/`?`, newest first |
| `get_latest_version` | Release manifest (`latest.json`/`latest-rc.json`) first, else newest semver folder with matching files |
| `get_download_link` | URL, size, sha256 and a `curl` line that reads `$JFROG_ACCESS_TOKEN` |

Every tool is read-only and returns structured JSON. Errors the caller can fix come back as tool errors the model can read: repository not allowed, bad path, not found, ambiguous name, token rejected.

## Test

```sh
cargo test --workspace                                         # unit + mock-HTTP tests

# Live, read-only. Point them at a folder with one sub-folder per version:
export JF_TEST_BASE=com/example/myapp JF_TEST_PATTERN='myapp-*-x64.zip'
cargo test -p jfrog-core --test api -- --ignored --nocapture
JF_SMOKE_BASE=$JF_TEST_BASE JF_SMOKE_PATTERN=$JF_TEST_PATTERN \
  python3 scripts/mcp_smoke.py jfrog-mcp                          # end-to-end over stdio
```
