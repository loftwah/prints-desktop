"""Local stdio adapter. The only allowed call delegates to Prints' diagnostics command."""
import json
import subprocess
import sys
from pathlib import Path

TOOL = "prints_diagnostics"
VERSIONS = ("2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05")


def read(binary, grant):
    request = {"id": "inspect", "request": {"op": "diagnostics"}}
    try:
        result = subprocess.run(
            [binary, "workspace", "--grant", grant],
            input=json.dumps(request).encode(), capture_output=True, timeout=9, check=True,
        )
        reply = json.loads(result.stdout)
        body = reply["result"]["bundle"]
        if (reply["kind"] == "ok" and reply["result"]["op"] == "diagnostics"
                and body["format"] == "prints-diagnostics/1"
                and body["workspaceRevision"] == reply["revision"]):
            return {"content": [{"type": "text", "text": json.dumps(body, sort_keys=True)}]}
    except (OSError, subprocess.SubprocessError, ValueError, KeyError, TypeError):
        pass
    return {"isError": True, "content": [{"type": "text", "text": "Prints diagnostics unavailable. Check the running app and local access."}]}


def respond(method, params, binary, grant):
    if method == "initialize":
        version = params.get("protocolVersion")
        return {"protocolVersion": version if version in VERSIONS else VERSIONS[0],
                "capabilities": {"tools": {}},
                "serverInfo": {"name": "prints-diagnostics", "version": "1.0.0"}}
    if method == "ping":
        return {}
    if method == "tools/list":
        return {"tools": [{"name": TOOL, "description": "Read local Prints diagnostics. No media or edits.",
                           "annotations": {"readOnlyHint": True, "openWorldHint": False},
                           "inputSchema": {"type": "object", "properties": {}, "additionalProperties": False}}]}
    if method == "tools/call" and params.get("name") == TOOL and params.get("arguments", {}) == {}:
        return read(binary, grant)
    return None


def main():
    if len(sys.argv) != 3:
        raise SystemExit("Usage: python3 diagnostics-mcp.py PRINTS_BINARY EXISTING_GRANT")
    binary, grant = map(Path.absolute, map(Path, sys.argv[1:]))
    while line := sys.stdin.buffer.readline(65537):
        if len(line) > 65536:
            return
        try:
            msg = json.loads(line)
            if not isinstance(msg, dict) or "id" not in msg or msg.get("jsonrpc") != "2.0":
                continue
            reply = {"jsonrpc": "2.0", "id": msg["id"]}
            params = msg.get("params", {})
            result = respond(msg.get("method"), params, binary, grant) if isinstance(params, dict) else None
            if result is None:
                reply["error"] = {"code": -32602 if msg.get("method") == "tools/call" else -32601,
                                  "message": "Use prints_diagnostics with no arguments."}
            else:
                reply["result"] = result
            print(json.dumps(reply), flush=True)
        except (ValueError, RecursionError):
            print('{"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Invalid JSON"}}', flush=True)


if __name__ == "__main__":
    main()
