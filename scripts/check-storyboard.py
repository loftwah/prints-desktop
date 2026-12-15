#!/usr/bin/env python3
"""Check a portable board after a restart using an isolated Rune profile."""
import argparse
import base64
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
BINARY = Path(os.environ.get("PRINTS_BINARY", ROOT / Path(os.environ.get("CARGO_TARGET_DIR", "target"))
                           / "debug" / ("prints-desktop.exe" if os.name == "nt" else "prints-desktop"))).resolve()


def tap(t, key):
    return dict(t=t, type="tap", key=key)


def run(folder, events, seconds, snapshot=None):
    steps = folder / "steps.json"
    steps.write_text(json.dumps(events))
    command = [BINARY, "--verify-profile", folder / "prefs", "--script", steps,
               "--at", str(seconds), "--settle", "--realtime", "--size", "1060x710",
               "--scale", "1", "--tree", folder / "tree.json"]
    if snapshot:
        command += ["--snap", snapshot]
    subprocess.run(command, cwd=ROOT, check=True, timeout=60)


def shots(path):
    page = path.read_text(encoding="utf-8")
    block = page.split('<script type="application/json" id="prints-board">', 1)[1].split("</script>", 1)[0]
    data = json.loads(block)
    assert data["format"] == "prints-board/1"
    assert "private-photo" not in page and "private brief" not in page
    assert "</script><script>test" not in page
    for item in data["shots"]:
        assert set(item) == {"image", "seconds", "direction"}
        assert item["image"].startswith("data:image/jpeg;base64,")
        assert base64.b64decode(item["image"].split(",", 1)[1], validate=True).startswith(b"\xff\xd8")
    return data["shots"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--example", type=Path, help="Save the Afterlight HTML and screenshot in a new folder")
    options = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        demo = folder / "afterlight.html"
        original = folder / "private-photo.jpg"
        source = (ROOT / "assets/echo.jpg").read_bytes()
        original.write_bytes(source)
        run(folder, [
            tap(.1, "draft"), tap(.35, "draft-input"), dict(t=.5, type="paste", text="private brief"),
            tap(.9, "storyboard"), tap(1.2, "board-example"),
            tap(1.6, "board-save"), dict(t=1.9, type="file-dialog", path=str(demo))
        ], 2.3, folder / "board.png")
        sample = shots(demo)
        assert [s["seconds"] for s in sample] == [3, 2, 4, 3, 3]
        direction = "Hold </script><script>test & cut"
        run(folder, [
            tap(.1, "storyboard"), tap(.4, "board-import"),
            dict(t=.6, type="file-dialog", path=str(original)),
            tap(1.2, "shot-direction"), dict(t=1.4, type="paste", text=direction),
            tap(1.8, "longer"), tap(2.1, "earlier"),
        ], 2.6)
        revised = folder / "review.html"
        run(folder, [
            tap(.1, "storyboard"), tap(.5, "board-save"),
            dict(t=.8, type="file-dialog", path=str(revised))
        ], 1.3)
        result = shots(revised)
        assert len(result) == 6 and result[4]["direction"] == direction and result[4]["seconds"] == 4
        assert result[:4] + result[5:] == sample
        assert original.read_bytes() == source
        if options.example:
            options.example.mkdir(parents=True, exist_ok=False)
            for path in [demo, folder / "board.png"]:
                shutil.copyfile(path, options.example / path.name)
        print("Afterlight, import, editing, reordering, restart and private draft exclusion passed.")


if __name__ == "__main__":
    main()
