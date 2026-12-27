"""Exercise the comparison without a host, network, Cargo or user profile."""
from pathlib import Path
import json
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "scripts/compare-upstream.py"
RECORD = ROOT / "docs/compatibility.json"
before = RECORD.read_bytes()


def run(code, *args):
    result = subprocess.run([sys.executable, SCRIPT, *args], capture_output=True, text=True)
    assert result.returncode == code, result
    return json.loads(result.stdout)


baseline = run(0)
with tempfile.TemporaryDirectory() as directory:
    path = Path(directory)
    assert run(2, "--watch", path / "missing")["status"] == "degraded"
    source = path / "schema.json"
    source.write_text('{"required":["unsupported"]}')
    assert run(1, "--contract", source)["changed"] == ["Oyster read contract"]

    def git(*args):
        return subprocess.check_output(["git", "-C", path, *args], text=True).strip()

    git("init", "-q")
    (path / "Cargo.toml").write_text('[patch.crates-io]\nother = { path = "vendor" }\n')
    git("add", "Cargo.toml")
    git("-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid",
        "-c", "core.hooksPath=/dev/null", "commit", "--no-gpg-sign", "-qm", "Fixture")
    result = run(1, "--rune", path, "--revision", git("rev-parse", "HEAD"))
    assert result["candidate"]["patches"] == ["other"]
    assert result["changed"] == ["Rune revision or patches"]
assert baseline == run(0) and before == RECORD.read_bytes()
print("Repeat, missing upstream, changed read contract and changed patch set passed.")
