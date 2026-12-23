#!/usr/bin/env python3
"""Carry a real archive comparison into an empty Prints profile without sharing files."""
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from rune_replay import ROOT, check_original, replay

COVER = "bundled:archive:higher-than-before.jpg"
POSTER = "bundled:archive:higher-than-before-poster.jpg"
BRIEF = "Choose an image for the album tile and keep the poster context."
KEEP = "Keep the square cover. Its orange mark stays readable in a small album tile."
REJECT = "Keep the tall poster for walls. Its lower lettering is lost in the square crop."


def tap(time, key):
    return {"t": time, "type": "tap", "key": key}


def paste(time, text):
    return {"t": time, "type": "paste", "text": text}


def dialog(time, path):
    return {"t": time, "type": "file-dialog", "path": str(path)}


def open_handoff(file):
    return [tap(0.2, "draft"), tap(0.45, "open-comparison-handoff"), dialog(0.7, file)]


with TemporaryDirectory(prefix="prints-comparison-handoff-") as temporary:
    root = Path(temporary).resolve()
    author, recipient = root / "author", root / "recipient"
    draft = replay(author, [tap(0.2, "draft"), tap(0.45, "draft-input"), paste(0.65, BRIEF)])
    assert "Draft saved on this device" in draft
    file = root / "comparison.json"
    exported = replay(author, [
        tap(0.2, "compare-editions"), tap(0.4, "compare-square"),
        tap(0.6, "reference-note-0"), tap(0.8, "reference-selected"),
        tap(1.0, "reference-reason"), paste(1.1, KEEP), tap(1.3, "save-reference-note"),
        tap(1.5, "reference-note-1"), tap(1.7, "reference-rejected"),
        tap(1.9, "reference-reason"), paste(2.0, REJECT), tap(2.2, "save-reference-note"),
        tap(2.4, "save-comparison-handoff"), dialog(2.6, file),
    ])
    assert "Handoff saved" in exported
    data = json.loads(file.read_text())
    assert sorted(data) == ["brief", "format", "notes", "selected_original", "sources", "square_crop"]
    assert [source["id"] for source in data["sources"]] == [COVER, POSTER]
    assert all(set(source) == {"id", "blake3"} and len(source["blake3"]) == 64 for source in data["sources"])
    assert data["selected_original"] == COVER and data["square_crop"]
    assert data["brief"] == BRIEF, "The handoff did not carry the saved brief"
    assert str(root) not in file.read_text(), "The handoff contains a local verification path"
    assert [(note["disposition"], note["reason"]) for note in data["notes"]] == [
        ("selected", KEEP), ("rejected", REJECT),
    ]

    opened = replay(recipient, open_handoff(file))
    for marker in ["Opened the exact originals", "180 × 180 point centre crop", "Selected", "Rejected"]:
        assert marker in opened, marker
    working = recipient / "prefs.draft-workspace.json"
    saved = json.loads(working.read_text())["workspace"]
    assert saved["text"] == BRIEF
    assert [note["reason"] for note in saved["references"]] == [KEEP, REJECT]
    assert (json.loads((author / working.name).read_text())["workspace"]["workspace_id"]
            != saved["workspace_id"])

    recovered = replay(recipient, [tap(0.2, "draft")])
    for marker in [BRIEF, KEEP, REJECT, "Open selected print"]:
        assert marker in recovered, marker
    original = root / "chosen-original.jpg"
    exact = replay(recipient, [
        tap(0.2, "draft"), tap(0.45, f"use-reference-{COVER}--{POSTER}"),
        tap(0.7, "export"), dialog(0.95, original),
    ])
    assert "Original exported" in exact
    check_original(original, (ROOT / "assets/archive/higher-than-before.jpg").read_bytes())

    # A different authored reason or an inexact original must never replace the recipient's work.
    checkpoint = working.read_bytes()
    conflicting = root / "conflicting.json"
    data["notes"][0]["reason"] = "Unrelated replacement"
    conflicting.write_text(json.dumps(data))
    assert "different notes for the pair" in replay(recipient, open_handoff(conflicting))
    assert working.read_bytes() == checkpoint
    tampered = root / "tampered.json"
    data["sources"][0]["blake3"] = "0" * 64
    tampered.write_text(json.dumps(data))
    assert "does not have both exact originals" in replay(recipient, open_handoff(tampered))
    assert working.read_bytes() == checkpoint

print("Independent comparison handoff, exact original, note conflict and wrong-source refusal passed.")
