# Contributing to Prints Desktop

Start with a real action in the app. Find a print, compare its formats, import a public image, or save an original. If a step causes friction, a short report with your platform and steps is enough. Newcomers can fix a guide, improve a keyboard path, or add a reproduction as their first contribution.

- [Report a bug or documentation problem](https://github.com/loftwah/prints-desktop/issues/new/choose)
- [See the current product benchmark](https://github.com/loftwah/prints-desktop/issues/4)
- [See the platform verification work](https://github.com/loftwah/prints-desktop/issues/7)
- [Read the product direction](PRODUCT.md)

## Platform setup

Install [rustup](https://rustup.rs/). The checkout selects the toolchain in `rust-toolchain.toml`. Rune and its platform patches are pinned to a revision in `Cargo.toml`.

| Platform | Prerequisites |
| --- | --- |
| Apple Silicon macOS | Xcode command-line tools. The packaged app targets macOS 14 or later. |
| Debian Linux | Install `libdbus-1-dev`, `libxkbcommon-dev`, and `libwayland-dev` to build. The portable binary needs `libdbus-1-3`. A minimal X11 session also needs `libx11-xcb1`, `libxcursor1`, `libxi6`, and `libxkbcommon-x11-0`. Open and Save use the XDG desktop portal. |
| Windows x64 | Visual Studio C++ Build Tools for the MSVC target, or MinGW-w64 for the GNU target. See the release for actual signing and runtime coverage. |

From the repository root, use `cargo run --locked`. On Linux, optional app-menu integration uses the archive’s desktop entry and icon. Put the binary on your PATH, the desktop entry in `~/.local/share/applications`, and its PNG in `~/.local/share/icons/hicolor/512x512/apps`.

## Prove the action you changed

Use the smallest check that exercises the affected behaviour. Rust’s unit checks and Rune’s scripted UI complement a real launch.

| Change | Run |
| --- | --- |
| Rune workspace states | `cargo test --locked ui_states` |
| Rust code | `cargo fmt --all -- --check` and `cargo test --locked` |
| Storyboard editing and portable HTML | `python3 scripts/check-storyboard.py` |
| Saved recipe from a fictional Oyster library | `python3 scripts/check-connected-workspace.py --recipe` |
| Archive selection, Find, or comparison | `python3 scripts/check-archive.py` |
| Workspace navigation and Afterlight | `scripts/check-workspace.sh` |
| Local originals and saved links | `python3 scripts/check-local-library.py` |
| Saved prompt and shortlisted originals | `python3 scripts/check-draft-project.py` |
| Portable archive comparison handoff | `python3 scripts/check-comparison-handoff.py` |
| Oyster connection and library | `python3 scripts/check-connected-workspace.py` |

When changing an interaction, update its [control lookup](docs/interaction-inventory.md#control-lookup) and run the affected fixture on the package. Record any outstanding platform checks with the existing release evidence. The full inventory is optional.

The Python checks use the debug build from `cargo build --locked` by default.
To check the app you plan to distribute, point `PRINTS_BINARY` at its executable.
For example, after unpacking the Mac ZIP in the current directory, run

```sh
PRINTS_BINARY="$PWD/Prints Desktop.app/Contents/MacOS/prints-desktop" python3 scripts/check-archive.py
```

The archive check compares the export with the published original byte for byte.
If the headers differ, check for a format change. JPEG starts with `ffd8` and PNG
starts with `89504e47`. A matching header alone doesn't prove the file is intact.

When adding a workspace command, classify its revision in `Request::expected_revision`.
Reads have no revision requirement. Every edit needs the observed revision, even
when it is zero. Test a stale edit and replay a successful command with its
original ID. Only the first application should change the draft.

To reproduce one journey, run `cargo test --locked ui_states::minimum_dark::samples`.
It selects each Afterlight tile, zooms in, checks that an arrow key keeps the same
image while zoomed, then returns to fit and steps to the next image. The cases in
[`src/ui_states.rs`](src/ui_states.rs) use the real workspace and keyboard handler
with in-memory preferences. Add an assertion after each action so a failure shows
where the journey broke. The Mac workflow runs each journey at the minimum and
default window sizes before the other Rust checks.

The scripted checks use Bash or Python 3 and isolate preferences. The connected replay uses fictional loopback data. For a view change, capture the actual result through Rune:

```sh
cargo run --locked -- --snap prints.png --size 1360x840 --settle
```

Use public or fictional inputs in reports, screenshots and recordings. Keep credentials, private artwork, and local paths out of issues and pull requests. Describe what changed, which journey you exercised, the operating system, and the checks you ran. Keep the original sources and attribution with any new archive art.

## Packaging

- **Mac** · Run `scripts/package-macos.sh`. Outputs go to `dist/` and record the Git revision in the bundle. Developer ID signing and notarisation use `PRINTS_CODESIGN_IDENTITY` and `PRINTS_NOTARY_PROFILE` with an installed certificate and configured Keychain profile.
- **Linux** · Run `cargo build --locked --release`, then `scripts/package-portable.sh linux-arm64 target/release/prints-desktop` or use `linux-x64` for that architecture.
- **Windows GNU** · Build for `x86_64-pc-windows-gnu`, then run `scripts/package-portable.sh windows-x64 target/x86_64-pc-windows-gnu/release/prints-desktop.exe`.

For a portable release, set `PRINTS_SOURCE_REVISION` to the reviewed Git commit when compiling the binary. The connection report uses that public revision. The Mac packager supplies it automatically.

A successful build proves that target compiled. Record any real or virtual desktop launches, signing, and what remains unverified in the release notes. Compare the final archive against its SHA-256 file before using it.

[Desktop workspace design](docs/native-workspace.md) · [Oyster transport and verification](docs/oyster.md) · [Artwork provenance](assets/README.md)
