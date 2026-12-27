#!/usr/bin/env python3
"""Read-only comparison of a Prints checkout with local upstream evidence. Python 3.11+."""
import argparse
import json
from pathlib import Path
import re
import subprocess
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[1]
URL = "https://github.com/anomalyco/rune"


def pins(manifest, lock):
    rune = manifest["dependencies"]["rune"]
    revision = rune["rev"]
    if not re.fullmatch("[0-9a-f]{40}", revision) or rune["git"] != URL:
        raise ValueError("Expected an exact Rune revision")
    patches = manifest["patch"]["crates-io"]
    for name, source in patches.items():
        if source.get("rev") != revision or source.get("git") != URL:
            raise ValueError(f"Patch does not follow Rune: {name}")
    source = f"git+{URL}?rev={revision}#{revision}"
    locked = {p["name"]: p.get("source") for p in lock["package"]
              if p["name"] == "rune" or p["name"] in patches}
    if (set(locked) != set(patches) | {"rune"} or set(locked.values()) != {source}
            or any(p.get("source", "").startswith(f"git+{URL}") and p["source"] != source
                   for p in lock["package"])):
        raise ValueError("Cargo.lock disagrees with the Rune pins")
    return {"revision": revision, "patches": sorted(patches)}


def compare(record, current, candidate, watch, schema):
    changed = []
    if current != record["qualified"]:
        changed.append("Consumer pins")
    if candidate != current:
        changed.append("Rune revision or patches")
    if schema != record["contract"]:
        changed.append("Oyster read contract")
    if watch:
        if watch["schema"] != "composer.fungi-upkeep-watch/1":
            raise ValueError("Unsupported watch format")
        for name, revision in record["watch"].items():
            key = "observedSha" if name == "rune" else "sourceSha"
            if watch["sources"][name][key] != revision:
                changed.append(name + " upstream")
    return {"status": "review" if changed else "unchanged", "changed": changed,
            "current": current, "candidate": candidate,
            "diff": f'{URL}/compare/{record["release"]["rune"]}...{candidate["revision"]}',
            "baseline": record["release"], "checks": record["checks"],
            "decisions": record["decisions"]}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rune", type=Path, help="Local Rune Git repository")
    parser.add_argument("--revision", help="Exact commit to read from --rune")
    parser.add_argument("--watch", type=Path, help="Saved Composer #1386 watch JSON")
    parser.add_argument("--contract", type=Path, help="Reviewed JSON projection of the read API")
    args = parser.parse_args()
    if bool(args.rune) != bool(args.revision):
        parser.error("Use --rune and --revision together")
    record = json.loads((ROOT / "docs/compatibility.json").read_text())
    current = pins(*(tomllib.loads((ROOT / f).read_text()) for f in ("Cargo.toml", "Cargo.lock")))
    candidate = record["qualified"]
    if args.rune:
        if not re.fullmatch("[0-9a-f]{40}", args.revision):
            parser.error("Supply a full lowercase commit hash")
        manifest = subprocess.check_output(
            ["git", "--no-lazy-fetch", "-C", args.rune, "show", args.revision + ":Cargo.toml"],
            text=True, stderr=subprocess.DEVNULL, timeout=10)
        patches = tomllib.loads(manifest).get("patch", {}).get("crates-io", {})
        candidate = {"revision": args.revision, "patches": sorted(patches)}
    watch = json.loads(args.watch.read_text()) if args.watch else None
    schema = json.loads(args.contract.read_text()) if args.contract else record["contract"]
    result = compare(record, current, candidate, watch, schema)
    result["inputs"] = {"watch": bool(args.watch), "rune": bool(args.rune),
                        "contract": bool(args.contract)}
    print(json.dumps(result, indent=2))
    return int(result["status"] != "unchanged")


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, KeyError, TypeError, AttributeError, subprocess.SubprocessError):
        print(json.dumps({"status": "degraded", "reason": "Check input files, pins and lock. "
                          "The saved compatibility record has not been changed."}))
        sys.exit(2)
