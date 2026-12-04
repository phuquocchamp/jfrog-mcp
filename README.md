# jfrog-mcp: read-only JFrog Artifactory for AI agents

Ask Claude "latest Windows x64 build of *product*" and get the version, a verified download URL, its size and sha256, and a ready `curl` command. `jfrog-mcp` is a Rust [MCP](https://modelcontextprotocol.io) server (`jf-mcp`) plus a Claude skill (`jfrog-artifacts`) that give AI agents safe, read-only access to a JFrog Artifactory instance.

- **Read-only.** The server sends only `GET` requests. Every tool carries the `readOnlyHint` annotation.
- **Scoped.** Only repositories in `JFROG_ALLOWED_REPOS` are reachable. Paths with `..` are rejected before any request is sent.
- **Correct "latest".** The server reads the published release manifest (`latest.json`, `latest-rc.json`) first. Without one, it sorts version folders by semver, so `rc.23` sorts after `rc.9`.
- **Verified links.** Each link comes with size and sha256 from Artifactory. A ready `curl` command reads `$JFROG_ACCESS_TOKEN`, so the token never appears in output or logs.
- **No ports, no daemon.** Claude Code starts `jf-mcp` as a child process and talks to it over stdio. The server exits when the session ends.

## How it works

```mermaid
flowchart LR
    U([You]) -->|question| C[Claude Code]
    S["skill: jfrog-artifacts<br/>product → repo/path,<br/>which tools to call"] -.->|guides| C
    C <-->|"JSON-RPC over stdio"| M["jf-mcp<br/>rmcp 3.x, 6 tools"]
    M -->|calls| K["jf-core<br/>config · allowlist · semver"]
    K -->|"HTTPS GET + Bearer"| A[(Artifactory REST API)]
```

| Part | Role |
|---|---|
| `skills/jfrog-artifacts/` | Maps product names to repository and path, and says which tools to call in which order |
| `crates/jf-mcp/` | Thin MCP adapter: tool definitions, input and output schemas, error mapping. Logs go to stderr only, because stdout carries JSON-RPC |
| `crates/jf-core/` | All JFrog logic: env config, allowlist and path guard, REST client, semver ordering, services. It has no MCP dependency, so a CLI can reuse it |

A call to `get_latest_version` runs through these steps:

1. Claude sends `tools/call`.
2. `jf-mcp` parses and validates the parameters.
3. `jf-core` checks the allowlist.
4. `jf-core` reads `latest.json`.
5. The server returns structured JSON with URL, size and sha256 for each file.

## Quick start

You need a Rust toolchain (`rustup`), [Claude Code](https://docs.claude.com/en/docs/claude-code), and an Artifactory access token with read permission.

1. Clone the repository:

   ```sh
   git clone https://github.com/phuquocchamp/jfrog-mcp.git && cd jfrog-mcp
   ```

2. Install the server binary:

   ```sh
   cargo install --path crates/jf-mcp     # → ~/.cargo/bin/jf-mcp
   ```

3. Set your settings, e.g. in `~/.zshrc.local`, then open a new terminal:

   ```sh
   export JFROG_URL=https://artifacts.example.com
   export JFROG_ACCESS_TOKEN=...          # your own token
   export JFROG_ALLOWED_REPOS=my-generic-local
   ```

4. Check the settings and the token:

   ```sh
   jf-mcp --check
   # ok: https://artifacts.example.com/ (Artifactory 7.x), allowed repos: my-generic-local
   ```

5. Open Claude Code in this folder and approve the `jfrog` server when it asks:

   ```sh
   claude
   ```

   `claude mcp list` should now show `jfrog: jf-mcp - ✔ Connected`. Until you approve it, it shows `⏸ Pending approval`.

6. Ask normally, for example "latest Windows x64 download link for *product*". The skill tells Claude which tools to call.

The rest of this file explains each step in detail.

## Environment variables

| Variable | Required | Default | Meaning |
|---|---|---|---|
| `JFROG_URL` | yes | | Base URL, https (http only for localhost) |
| `JFROG_ACCESS_TOKEN` | yes | | Identity or reference token with read permission; never logged |
| `JFROG_ALLOWED_REPOS` | yes | | Comma-separated repository keys; empty means the server refuses to start |
| `JFROG_TIMEOUT_SECS` | no | `15` | HTTP timeout per request |
| `JFROG_MAX_RESULTS` | no | `50` | Default result limit for listings and searches |
| `RUST_LOG` | no | `jf_mcp=info,jf_core=info` | Log filter; logs go to stderr |

After changing code, run `cargo install --path crates/jf-mcp` again to update the binary.

## Register the server

### Claude Code

`.mcp.json` in this folder registers the `jfrog` server. The binary is called by name, and the settings come from your environment through `${...}` expansion:

```json
{
  "mcpServers": {
    "jfrog": {
      "type": "stdio",
      "command": "jf-mcp",
      "env": {
        "JFROG_URL": "${JFROG_URL}",
        "JFROG_ACCESS_TOKEN": "${JFROG_ACCESS_TOKEN}",
        "JFROG_ALLOWED_REPOS": "${JFROG_ALLOWED_REPOS}"
      }
    }
  }
}
```

- Claude Code replaces `${VAR}` with the value from its own environment, so start `claude` from a terminal that has `JFROG_*` set.
- A missing `${VAR}` shows as `Missing environment variables` in `claude mcp list`. `${VAR:-default}` falls back to the default.
- No secret is stored in the file, so it is safe to commit.
- Approve `jfrog` once when `claude` asks. Then check it with `claude mcp list`.
- The skill is linked at `.claude/skills/jfrog-artifacts`. Put your own product map (product → repository, base path, file names) in `skills/jfrog-artifacts/products.local.md`. The skill reads it, and git ignores it. `SKILL.md` shows the layout.
- To use the server in every project, run `claude mcp add --scope user jfrog -- jf-mcp` and link the skill into `~/.claude/skills/`.

### Claude Desktop / Cursor

Apps opened from the Dock do not read `~/.zshrc.local`, so `${...}` has nothing to expand and `PATH` has no `~/.cargo/bin`. Give them the absolute binary path and the values directly. Add it to `claude_desktop_config.json`:

```json
{
  "mcpServers": {
    "jfrog": {
      "command": "/Users/YOU/.cargo/bin/jf-mcp",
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
cargo test -p jf-core --test api -- --ignored --nocapture
JF_SMOKE_BASE=$JF_TEST_BASE JF_SMOKE_PATTERN=$JF_TEST_PATTERN \
  python3 scripts/mcp_smoke.py jf-mcp                          # end-to-end over stdio
```
