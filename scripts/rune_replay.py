"""Use the same isolated Rune command with debug and packaged Prints builds."""
import json
import os
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
_DEBUG = ROOT / os.environ.get("CARGO_TARGET_DIR", "target") / "debug"
_NAME = "prints-desktop.exe" if os.name == "nt" else "prints-desktop"
BINARY = Path(os.environ.get("PRINTS_BINARY", _DEBUG / _NAME)).resolve()


def replay(profile: Path, steps: list, *, wait: float = 0.5, size: str = "940x660") -> str:
    script = profile.parent / "steps.json"
    tree = profile.parent / "tree.json"
    tree.unlink(missing_ok=True)
    script.write_text(json.dumps(steps))
    subprocess.run(
        [BINARY, "--verify-profile", profile, "--script", script, "--tree", tree,
         "--at", str(steps[-1]["t"] + wait), "--size", size, "--settle", "--realtime"],
        check=True, timeout=20,
    )
    record_inventory(tree, steps)
    return tree.read_text()


def check_original(path: Path, expected: bytes) -> None:
    actual = path.read_bytes()
    if actual != expected:
        raise AssertionError(
            f"Original changed. Expected {len(expected)} bytes starting {expected[:8].hex()}, "
            f"got {len(actual)} starting {actual[:8].hex()}."
        )


def record_inventory(tree, steps):
    """Keep only machine controls and input kinds from disposable verification runs."""
    destination = os.environ.get("PRINTS_INVENTORY_TRACE")
    if not destination:
        return
    import hashlib

    raw = tree.read_bytes()
    root = json.loads(raw)
    controls = {}

    def collect(node):
        key = node.get("key")
        if key and node.get("actions"):
            controls[key] = [node.get("role"), node["actions"]]
        for child in node.get("children", []):
            collect(child)

    collect(root["accessibility"])
    trace = {
        "viewport": root["viewport"],
        "sha256": hashlib.sha256(raw).hexdigest(),
        "controls": controls,
        "inputs": [s.get("key") or s.get("type", "drop_files") for s in steps],
    }
    with Path(destination).open("a", encoding="utf-8") as file:
        print(json.dumps(trace, sort_keys=True), file=file)
