# Security Policy

jfrog-mcp gives AI agents access to an Artifactory instance, so its read-only and allowlist guarantees matter. Please report anything that breaks them.

## Supported versions

Only the latest release gets security fixes.

| Version | Supported |
|---|---|
| latest `0.x` release | ✅ |
| older releases | ❌ |

## Report a vulnerability

Do not open a public issue. Report it privately through [GitHub private vulnerability reporting](https://github.com/phuquocchamp/jfrog-mcp/security/advisories/new).

Include:

- What is affected: the server, the skill, the launcher or the release workflow.
- Steps to reproduce, and the impact you see.
- The jfrog-mcp version and your OS.

Leave real tokens, hostnames and URLs out of the report.

You will get an answer within 7 days. Once a fix is released, the advisory is published with credit to you, unless you ask not to be named.

## In scope

- A tool that sends anything but a `GET` request.
- A way to reach a repository outside `JFROG_ALLOWED_REPOS`, or to escape it with a path.
- The access token appearing in tool output, logs or errors.
- The launcher running a binary whose sha256 does not match the release.
