#!/usr/bin/env python3
"""Replay archive search, menu, comparison, saved favourite and byte-exact export."""
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from rune_replay import ROOT, check_original, replay as play


def replay(run, actions, present, absent=()):
    steps = [{"t": 0.2 + i * 0.25, **action} for i, action in enumerate(actions)]
    tree = play(run / "profile", steps, wait=0.45)
    result = json.dumps(json.loads(tree), ensure_ascii=False)
    for text in present:
        assert text in result, f"Missing in workspace: {text}"
    for text in absent:
        assert text not in result, f"Unexpected in workspace: {text}"


def key(name, **modifiers):
    return {"type": "key", "name": name, **modifiers}


def tap(name):
    return {"type": "tap", "key": name}


with TemporaryDirectory(prefix="prints-archive-") as temporary:
    run = Path(temporary)
    replay(run, [tap("compare-editions")],
           ("campaign-comparison", "Album cover", "Release poster"))
    replay(run, [key("f", cmd=True), key("b"), key("e"), key("l"), key("l")],
           ("1 print found", "Before the Bell", "FLUX.2 Klein"), ("Select Release Poster",))
    replay(run, [tap("search-input"), key("z"), key("z")], ("No prints",))
    replay(run, [tap("search-input"), key("z"), key("Escape")],
           ("Select Higher Than Before", "Select One Shot"), ("No prints",))
    replay(run, [tap("favourite")], ("Remove favourite",))
    exported = run / "higher-than-before.jpg"
    replay(run, [tap("favourites"), tap("export"), {"type": "file-dialog", "path": str(exported)}],
           ("Select Higher Than Before", "Remove favourite"))
    check_original(exported, (ROOT / "assets/archive/higher-than-before.jpg").read_bytes())

print("Archive replay passed. Find, comparison and saved favourite exercised, export matches the published original.")
