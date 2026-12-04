#!/usr/bin/env python3
"""End-to-end smoke test: drive jfrog-mcp over stdio with raw JSON-RPC.

Usage: python3 scripts/mcp_smoke.py [jfrog-mcp binary, default: jfrog-mcp on PATH]
Needs JFROG_* in the environment, plus:
  JF_SMOKE_BASE     folder with one sub-folder per version, e.g. com/example/myapp
  JF_SMOKE_PATTERN  file pattern that matches several versions, e.g. myapp-*-x64.zip
Read-only. Prints a summary; exit 1 on failure.
"""
import json, os, subprocess, sys

BIN = sys.argv[1] if len(sys.argv) > 1 else "jfrog-mcp"
REPO = os.environ.get("JFROG_ALLOWED_REPOS", "").split(",")[0].strip()
BASE = os.environ["JF_SMOKE_BASE"]
PATTERN = os.environ["JF_SMOKE_PATTERN"]

p = subprocess.Popen([BIN], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
nid = 0
fails = []

def send(msg):
    p.stdin.write(json.dumps(msg) + "\n"); p.stdin.flush()

def rpc(method, params=None):
    global nid
    nid += 1
    send({"jsonrpc": "2.0", "id": nid, "method": method, "params": params or {}})
    while True:
        line = p.stdout.readline()
        if not line:
            raise SystemExit(f"server closed stdout; stderr:\n{p.stderr.read()}")
        try:
            m = json.loads(line)
        except json.JSONDecodeError:
            fails.append(f"non-JSON line on stdout: {line[:120]!r}"); continue
        if m.get("id") == nid:
            return m

def check(name, cond, detail=""):
    print(f"{'PASS' if cond else 'FAIL'}  {name}{'  ' + detail if detail else ''}")
    if not cond: fails.append(name)

def call(name, args):
    r = rpc("tools/call", {"name": name, "arguments": args})
    return r.get("result"), r.get("error")

init = rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "smoke", "version": "0"}})
info = init["result"]["serverInfo"]
check("initialize", info["name"] == "jfrog-mcp", f"{info['name']} {info.get('version')}, protocol {init['result']['protocolVersion']}")
send({"jsonrpc": "2.0", "method": "notifications/initialized"})

tools = rpc("tools/list")["result"]["tools"]
names = sorted(t["name"] for t in tools)
check("tools/list", names == sorted(["server_status", "list_repositories", "list_folder", "search_artifacts", "get_latest_version", "get_download_link"]), ", ".join(names))
check("all tools read-only + output schema", all(t.get("annotations", {}).get("readOnlyHint") and t.get("outputSchema") for t in tools))

res, err = call("server_status", {})
check("server_status", res and not res.get("isError"), json.dumps(res and res.get("structuredContent")))

res, _ = call("list_folder", {"repo": REPO, "path": BASE, "limit": 3})
sc = res["structuredContent"]
check("list_folder newest first", sc["entries"] and sc["truncated"], f"total={sc['total']} top={[e['name'] for e in sc['entries']]}")

res, _ = call("get_latest_version", {"repo": REPO, "base_path": BASE, "file_pattern": PATTERN})
lv = res["structuredContent"]
check("get_latest_version stable", lv["files"], f"{lv['version']} via {lv['source']} -> {[f['name'] for f in lv['files']]}")

res, _ = call("get_latest_version", {"repo": REPO, "base_path": BASE, "include_prerelease": True, "file_pattern": PATTERN})
rc = res["structuredContent"]
check("get_latest_version incl. prerelease", rc["version"], f"{rc['version']} via {rc['source']}")

res, _ = call("get_download_link", {"repo": REPO, "path": lv["files"][0]["path"]})
dl = res["structuredContent"]
check("get_download_link sha256 = manifest", dl["sha256"] == lv["files"][0]["sha256"], f"{dl['url']} size={dl['size']}")
check("curl uses $JFROG_ACCESS_TOKEN only", "$JFROG_ACCESS_TOKEN" in dl["curl"] and os.environ["JFROG_ACCESS_TOKEN"] not in json.dumps(res))

res, _ = call("search_artifacts", {"pattern": lv["files"][0]["name"]})
sr = res["structuredContent"]
check("search_artifacts", sr["total"] >= 1, f"total={sr['total']} first={sr['hits'][0]['path'] if sr['hits'] else None}")

res, _ = call("get_download_link", {"repo": REPO, "name": PATTERN})
check("ambiguous name -> tool error with candidates", res.get("isError") and "call again with `path`" in res["content"][0]["text"], res["content"][0]["text"][:90] + "…")

res, _ = call("list_folder", {"repo": "repo-not-in-allowlist", "path": ""})
check("repo outside allowlist -> tool error", res.get("isError"), res["content"][0]["text"][:90])

res, _ = call("list_folder", {"repo": REPO, "path": "com/../../x"})
check("path with .. -> tool error", res.get("isError"), res["content"][0]["text"][:90])

res, _ = call("get_download_link", {"repo": REPO, "path": BASE + "/0.0.0/nope.zip"})
check("missing file -> tool error", res.get("isError"), res["content"][0]["text"][:90])

p.stdin.close(); p.wait(timeout=10)
err = p.stderr.read()
check("token never in stderr logs", os.environ["JFROG_ACCESS_TOKEN"] not in err)
print(f"\n{len(fails)} failure(s)" if fails else "\nall checks passed")
sys.exit(1 if fails else 0)
