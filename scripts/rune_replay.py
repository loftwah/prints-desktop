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
    return tree.read_text()


def check_original(path: Path, expected: bytes) -> None:
    actual = path.read_bytes()
    if actual != expected:
        raise AssertionError(
            f"Original changed. Expected {len(expected)} bytes starting {expected[:8].hex()}, "
            f"got {len(actual)} starting {actual[:8].hex()}."
        )
