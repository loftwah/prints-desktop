"""Check the Windows baseline without installing or launching it."""
import argparse
import hashlib
import struct
import subprocess
import zipfile
from pathlib import Path

SOURCE = "236771918878fcaac9359fbdc8af9b9e68a92602"
ZIP = "6fd4655cfa5d05adf633596b48eb8018e97373c904349f11a881a51e8c356713"
COVER = "06b81e45c8af9ccc7d60e17cd80614c4ff65f58ed5c76e5602b4574aa312b3ac"
OLD = "e725e066548688ad1bb1f38ce64ae73f06ec0968"
NEW = "45e2375524e64ba4b45ea3f1800056c8a6774f91"
BOTH = "1d57a1a7a 0add0d576 cb0c11812 9ce8c2b05 223a965f5 74ccce934 2c4cf4d91 0e82b82bb".split()
LATER = ["4918969f0", "1bffd17f6"]


def ancestry(repo):
    for pin in (OLD, NEW):
        for change in BOTH + LATER:
            result = subprocess.run(["git", "-C", repo, "merge-base",
                                     "--is-ancestor", change, pin])
            expected = int(pin == OLD and change in LATER)
            if result.returncode != expected:
                raise SystemExit(f"Check Rune history for {change} at {pin}")
    print("Rune history agrees for both pins and all ten changes.")


def check(args):
    prefix = "prints-desktop-0.6.1-windows-x64/"
    with args.archive.open("rb") as stream:
        if hashlib.sha256(stream.read()).hexdigest() != ZIP:
            raise SystemExit("Expected the original Windows 0.6.1 ZIP.")
        stream.seek(0)
        with zipfile.ZipFile(stream) as package:
            manifest = package.read(prefix + "build.txt").decode().splitlines()
            if manifest != ["version=0.6.1", f"source={SOURCE}", "platform=windows-x64"]:
                raise SystemExit("Unexpected build identity.")
            exe = package.read(prefix + "Prints Desktop.exe")
    offset = struct.unpack_from("<I", exe, 60)[0]
    if exe[:2] != b"MZ" or exe[offset:offset + 6] != b"PE\0\0\x64\x86":
        raise SystemExit("Expected an x64 executable.")
    print(f"{SOURCE} Windows x64. Executable SHA-256 {hashlib.sha256(exe).hexdigest()}")
    if args.rune:
        ancestry(args.rune)
    if args.cover:
        if hashlib.sha256(args.cover.read_bytes()).hexdigest() != COVER:
            raise SystemExit("Export differs from the Higher Than Before cover.")
        print("Original cover bytes match.")
    print("Offline check only. Native performance untested.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("--rune", type=Path, help="full local Rune Git checkout")
    parser.add_argument("--cover", type=Path, help="original cover exported during replay")
    check(parser.parse_args())
