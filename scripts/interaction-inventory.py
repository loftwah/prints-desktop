#!/usr/bin/env python3
"""Run the packaged interaction fixtures. Write a fresh private results directory."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import subprocess
import sys
import time

from rune_replay import BINARY, ROOT

FIXTURES = ["archive", "draft-project", "comparison-handoff", "local-library", "storyboard"]
CONNECTED = [
    "", "--recipe", "--revoked", "--legacy", "--transient", "--folder-error",
    "--keep-local", "--library-unavailable", "--catalogue-pending-live",
    "--catalogue-pending-export", "--catalogue-fail temporary",
    "--catalogue-fail malformed", "--catalogue-fail permission", "--catalogue-fail revoked",
    "--catalogue-retry", "--late-catalogue", "--transfer-progress",
    "--transfer-unknown-total", "--transfer-browse", "--transfer-cancel",
    "--transfer-retry", "--transfer-revoked",
]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path)
    options = parser.parse_args()
    if not __debug__ or not os.environ.get("PRINTS_BINARY") or not BINARY.is_file():
        parser.error("Use normal Python with PRINTS_BINARY pointing at the extracted executable.")
    directory = options.destination.resolve()
    directory.mkdir(mode=0o700)
    commands = [[f"scripts/check-{name}.py"] for name in FIXTURES]
    commands.extend(["scripts/check-connected-workspace.py", *args.split()] for args in CONNECTED)
    commands.append(["scripts/check-inspection.py"])
    identity = {
        "binarySha256": hashlib.sha256(BINARY.read_bytes()).hexdigest(),
        "platform": platform.platform(),
        "python": platform.python_version(),
    }
    (directory / "build.json").write_text(json.dumps(identity, indent=2))
    failed = []
    for index, command in enumerate(commands, 1):
        case = f"C{index:02}"
        trace = directory / f"{case}.jsonl"
        start = time.monotonic()
        result = subprocess.run(
            [sys.executable, *command], cwd=ROOT,
            env=dict(os.environ, PRINTS_INVENTORY_TRACE=str(trace)),
        )
        elapsed = round(time.monotonic() - start, 3)
        captured = trace.exists() and trace.stat().st_size > 0
        if result.returncode or not captured:
            failed.append(case)
        record = dict(case=case, command=command, exit=result.returncode, seconds=elapsed,
                      traceSha256=hashlib.sha256(trace.read_bytes()).hexdigest() if captured else None)
        with (directory / "results.jsonl").open("a", encoding="utf-8") as stream:
            print(json.dumps(record), file=stream)
        print(case, elapsed, "failed" if case in failed else "passed", flush=True)
    if failed:
        raise SystemExit("Review failed or missing traces for " + ", ".join(failed))


if __name__ == "__main__":
    main()
