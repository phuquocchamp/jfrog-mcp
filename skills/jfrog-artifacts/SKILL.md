---
name: jfrog-artifacts
description: Find builds, versions, checksums and download links on a JFrog Artifactory instance through the jfrog MCP server. Use when the user asks for the latest or a specific version of a product build, a download link or curl command, a sha256 to verify a download, or what versions or files exist. Also use for "link tải", "bản mới nhất", "checksum" about these products.
---

# JFrog artifacts

The `jfrog` MCP server is read-only and can reach only the repositories in its allowlist.
Its tools: `server_status`, `list_repositories`, `list_folder`, `search_artifacts`,
`get_latest_version`, `get_download_link`.

## Product map

Read the product map first, if one exists: `~/.claude/jfrog-products.md`, else `products.local.md` in this folder. It maps each product to its repository, base path, release manifests and file names. It is not committed, so each team keeps its own. When this skill comes from the plugin, use the file in `~/.claude/`: the plugin folder is replaced on every update. Use this layout:

```markdown
| Product | Repository | Base path (one folder per version) | Release manifests |
|---|---|---|---|
| myapp | `my-generic-local` | `com/example/myapp` | `latest.json`, `latest-rc.json` |

| Ask for | File pattern | Manifest platform |
|---|---|---|
| Windows x64 | `myapp-<v>-x64.zip` | `win32-x64` |
| Linux x64 | `myapp-<v>-x64.tar.gz` | `linux-x64` |
```

For a product not in the map, run `search_artifacts` with a name pattern. Report what you found and ask before you guess a base path.

## Latest download link

1. Call `get_latest_version` with `repo`, `base_path` and a precise `file_pattern` (for Windows x64: `myapp-*-x64.zip`). Keep `include_prerelease` false unless the user asks for an rc, beta or "newest build".
2. The result already holds URL, size and sha256 for each file. If `source` is `manifest`, that version is the published release.
3. Call `get_download_link` with the file's `path` only when you need `curl` or `last_modified`.

## A specific version

Call `get_download_link` with the full path `<base_path>/<version>/<file>`. If you do not know the file name, call `list_folder` on `<base_path>/<version>` first.

## Answer format

- Version, and whether it is a stable release or a pre-release.
- Direct URL, size in MB, and sha256.
- The `curl` line from the tool. It reads `$JFROG_ACCESS_TOKEN`. The URL needs authentication: without a token it returns 401.
- One line on how to check the file: `shasum -a 256 <file>` (macOS/Linux) or `Get-FileHash <file>` (Windows).

## Rules

- Never print, ask for, or put the token in a command. Use `$JFROG_ACCESS_TOKEN`.
- If a tool says a repository is not allowed, tell the user that the server allowlist (`JFROG_ALLOWED_REPOS`) blocks it, and that they can add the repository there. Do not suggest curl commands or other ways around the allowlist.
- If a tool says the token was rejected, tell the user to renew `JFROG_ACCESS_TOKEN`, start a new terminal, and restart Claude Code. `/mcp` shows the server log.
- If `get_download_link` returns several candidates, choose by the user's platform and version, then call it again with `path`.
