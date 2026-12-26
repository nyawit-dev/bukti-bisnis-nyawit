#!/usr/bin/env python3
"""Bukti: AI mengemudikan collection bisnis lewat MCP Nyawit API (headless).

Menyiapkan state dir sementara seolah manusia sudah menyalakan MCP dan
mencentang collection ini di Settings > AI/MCP, lalu berbicara JSON-RPC
stdio ke `nyawit-cli mcp --headless`: initialize, tools/list, prompts,
collection.tree/schema/codegen_typescript/validate, dan request.send
login -> dashboard -> employees memakai token dari response login.
"""
import json, os, subprocess, sys, pathlib

ROOT = pathlib.Path(__file__).resolve().parent
CLI = os.environ.get("NYAWIT_CLI", str(pathlib.Path.home() / "workspace/nyawit-review-all/target/debug/nyawit-cli"))
STATE = ROOT / ".mcp-state"
HANDLE = "nyawit-collection-bukti"

STATE.mkdir(exist_ok=True)
(STATE / "mcp.json").write_text(json.dumps({
    "token": "bukti-token-lokal",
    "enabled": True,
    "enabled_chosen": True,
    "collections": [{
        "handle": HANDLE,
        "name": "Bukti Bisnis Nyawit",
        "path": str(ROOT / "nyawit-collection"),
        "permissions": {"read": True, "write": True, "delete": True,
                        "send": True, "ui": False, "read_only": False,
                        "allowed_hosts": ["http://127.0.0.1:8790"],
                        "send_get_only": False, "allow_localhost": True},
    }],
    "generation": 0,
    "control_port": 47821,
    "when_closed": "headless",
}, indent=2))

env = dict(os.environ, NYAWIT_MCP_STATE_DIR=str(STATE))
proc = subprocess.Popen([CLI, "mcp", "--headless"], stdin=subprocess.PIPE,
                        stdout=subprocess.PIPE, text=True, env=env)
_id = 0
transcript = []

def call(method, params=None):
    global _id
    _id += 1
    req = {"jsonrpc": "2.0", "id": _id, "method": method, "params": params or {}}
    proc.stdin.write(json.dumps(req) + "\n"); proc.stdin.flush()
    line = proc.stdout.readline()
    if not line:
        raise SystemExit(f"MCP mati saat {method}")
    resp = json.loads(line)
    transcript.append({"request": method, "response": resp})
    return resp.get("result", resp)

def tool(name, args=None):
    r = call("tools/call", {"name": name, "arguments": args or {}})
    text = "".join(c.get("text", "") for c in r.get("content", []))
    try:
        return json.loads(text), r.get("isError", False)
    except json.JSONDecodeError:
        return text, r.get("isError", False)

init = call("initialize", {"protocolVersion": "2025-03-26", "capabilities": {},
                           "clientInfo": {"name": "bukti-bisnis", "version": "1.0"}})
print("initialize:", init.get("serverInfo"), init.get("protocolVersion"))
proc.stdin.write(json.dumps({"jsonrpc": "2.0", "method": "notifications/initialized"}) + "\n")
proc.stdin.flush()

tools = call("tools/list").get("tools", [])
print(f"tools/list: {len(tools)} tool")
prompts = call("prompts/list").get("prompts", [])
print("prompts:", [p["name"] for p in prompts])
prompt = call("prompts/get", {"name": "build-frontend-from-collection",
                              "arguments": {"collection": HANDLE, "framework": "GPUI (Rust)",
                                            "output_dir": "frontend/"}})
print("prompt build-frontend: OK,", len(json.dumps(prompt)), "byte")

allowed, err = tool("collection.list_allowed")
print("list_allowed:", json.dumps(allowed)[:300])
tree, err = tool("collection.tree", {"collection": HANDLE})
print("tree isError:", err, json.dumps(tree)[:400])
schema, err = tool("collection.schema", {"collection": HANDLE})
print("schema isError:", err, json.dumps(schema)[:600])
codegen, err = tool("collection.codegen_typescript", {"collection": HANDLE})
code = codegen.get("code", "") if isinstance(codegen, dict) else str(codegen)
(ROOT / "generated-client.ts").write_text(code)
print(f"codegen_typescript isError: {err}, {len(code)} byte -> generated-client.ts")
validate, err = tool("collection.validate", {"collection": HANDLE})
print("validate:", json.dumps(validate)[:300])

login, err = tool("request.send", {"collection": HANDLE, "path": "auth/Login",
                                   "environment": "Local"})
print("send auth/Login isError:", err, json.dumps(login)[:400])
body = login.get("body") if isinstance(login, dict) else None
if isinstance(body, str):
    body = json.loads(body)
token = (body or {}).get("token", "")
print("token dari login:", "diterima" if token else "TIDAK ADA")

for path in ["dashboard/Get Dashboard", "employees/List Employees",
             "departments/List Departments", "attendance/List Attendance"]:
    res, err = tool("request.send", {"collection": HANDLE, "path": path,
                                     "environment": "Local",
                                     "variables": {"token": token}})
    print(f"send {path} isError:", err, json.dumps(res)[:350])

proc.stdin.close(); proc.wait(timeout=10)
(ROOT / "bukti-mcp-transcript.json").write_text(json.dumps(transcript, indent=2)[:200000])
print("SELESAI, transcript: bukti-mcp-transcript.json")
