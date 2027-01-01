#!/usr/bin/env python3
"""Walk packaged viewer, settings, reference editor, drag/drop and draft routes."""
from pathlib import Path
from tempfile import TemporaryDirectory

from rune_replay import ROOT, check_original, replay


def run(*actions, expect=(), absent=()):
    steps = [
        dict(t=.2 + i * .35, **(dict(type="tap", key=a) if isinstance(a, str) else a))
        for i, a in enumerate(actions)
    ]
    result = replay(profile, steps, size="1350x830")
    for marker in expect:
        assert marker in result, marker
    for marker in absent:
        assert marker not in result, marker


with TemporaryDirectory(prefix="prints-inspection-") as root:
    profile = Path(root) / "profile"
    original = ROOT / "assets/archive/higher-than-before.jpg"
    target = Path(root) / "export.jpg"
    run("print-7", "keep-with-draft", expect=["Selected Release Poster", "live-polite", "Kept with draft."])
    run("keep-with-draft", "print-6", expect=["Selected Higher Than Before"], absent=["Kept with draft."])
    run("theme", "inspector-toggle", expect=["Dark appearance", "Show details"])
    run("inspector-toggle", "featured-image", "next-print", expect=["Release Poster", "close-preview"])
    run("preview", "viewer-zoom-in", "viewer-100", {"type": "key", "name": "Right"},
        "viewer-zoom-out", "viewer-fit", "close-preview", expect=["featured-image"])
    run("creative-archive", "print-6", "preview", "export-preview", dict(type="file-dialog", path=str(target)),
        expect=["Higher Than Before"])
    check_original(target, original.read_bytes())
    run("creative-archive", "print-6", "compare-editions", "viewer-link", "viewer-active-pane",
        "viewer-background", "reference-note-1", "reference-candidate", "reference-purpose",
        dict(type="paste", text="Fixture only"), expect=["Fixture only", "cancel-reference-note"])
    run("compare-editions", "reference-note-1", "cancel-reference-note", "close-comparison",
        expect=["featured-image"], absent=["Fixture only"])
    run(dict(drop_files=dict(key="gallery", paths=[str(original)], hover=.15)),
        expect=["Linked original", "higher-than-before"])
    run("imports", expect=["Local import", "higher-than-before"])
    run("afterlight", "use-prompt", expect=["draft-input"])
    run("agent-access", expect=["agent-enable-edit", "agent-enable-read"])
print("Inspection passed. Preview export matches the cover. The linked original survived restart.")
