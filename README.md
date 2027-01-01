# Prints Desktop

**See how your images cut together before spending a credit on video.**

Drop in your artwork, set the length of each shot and press Play. Send one
HTML file to a collaborator. They can replace a frame, change the order and
send a new cut back without installing anything.

[Download the editable Afterlight board](https://github.com/loftwah/prints-desktop/releases/download/v0.7.0/afterlight.html) · [Apple Silicon preview](#get-the-preview) · [Use Fungi and Media Studio](docs/fungi-storyboard.md)

![Five Afterlight shots in the native Prints storyboard](docs/screenshots/afterlight-board.png)

## Try a 15-second cut

Open **Storyboard → Use Afterlight** with an empty draft shortlist. Press
**Play**. Give the blue beacon another second, move the garden before it and
play again. For your own cut, drop images on the board or choose **Keep with
draft** in the library. The board and draft share one shortlist of up to 12
images. Removing a shot also removes it from the shortlist.

**Save HTML** includes JPEG previews and your shot directions. Review them
before sharing. The prompt draft, original files and connection settings stay
on your device. Edits in the browser belong to the saved copy.

With an authorised Oyster connection, bring a saved Prints recipe into the
draft. Use the browser board to make a reference sheet and timed video
prompt for web Prints. Or [render a local MP4 against your WAV](https://github.com/loftwah/composer-media-studio/blob/main/docs/prints-board.md).

## Copy a print

Open a still image in full view and choose **Copy Image**. You can also right-click the image or press Command-C on Mac. Paste it into a presentation or a message. Prints copies the loaded pixels at full resolution, even when you zoom in. For the original file with its metadata, choose **Export original**.

## Quickstarts

- **Desktop.** [Download the matching archive](#get-the-preview) and [open Prints](https://prints.loftwah.com/guide#install). In **Creative Archive**, pick **Higher Than Before**, choose **Compare formats**, then return to the contact sheet and choose **Export original**.
- **Build from GitHub.** Install [Rust with rustup](https://rustup.rs/) and check the [platform prerequisites](CONTRIBUTING.md#platform-setup). Clone the release tag and run the locked build.

  ```sh
  git clone --branch v0.7.5 --depth 1 https://github.com/loftwah/prints-desktop.git
  cd prints-desktop
  cargo run --locked
  ```

- **Agent.** Open **Agent access** to share the current brief, selection and references with your chosen local agent. Enable read or edit access, then copy the grant path. [Local workspace quickstart](docs/agent-workspace.md) · [Oyster connection notes](docs/oyster.md)

![The native Prints Desktop workspace. The Loftwah Creative Archive shows the Higher Than Before album cover, its contact sheet and original-export control.](docs/screenshots/creative-archive-v0.4.0.webp)

*Prints Desktop v0.4.0 on macOS, with published artwork from the [Loftwah Creative Archive](assets/archive/README.md).*

## Pick a starting point

| If you want to… | Start here |
| --- | --- |
| **See what the UI does** | Open the [creative archive in your browser](https://prints.loftwah.com/#archive). Follow the [native walkthrough](https://prints.loftwah.com/#walkthrough) to compare **Higher Than Before** and export an original. |
| **Work offline** | Download the preview and drop up to 300 JPEG, PNG or WebP originals into the workspace. Choose **Set first image**, select another original and choose **Compare images**. The offline library needs no account, wallet, token, or model credits. |
| **Resume a draft** | Choose **Keep with draft** in each image’s details. Open **Prompt draft** and write your brief. Prints saves the brief and shortlist as you work. In a comparison, use **Reference notes** to record why you kept or rejected a print. **Prompt draft** takes you back to the same pair or the selected print. |
| **Browse an Oyster library in the app** | Open **Connect Prints** and use a scoped App key for your installation. [Desktop connection steps](docs/oyster.md) |
| **Use Shiitake** | Open Shiitake in your project folder and give it the release art brief below. For your first tool call, use your own authorised Fungi Team or Oyster connection. [Shiitake terminal guide](https://docs.fungi.computer/guides/use-the-terminal) |
| **Build with AI** | Start with one brief and one target size. Create through web Prints, then inspect the resulting file in the desktop app. [Open Prints and choose a prompt](https://prints.loftwah.com/) |
| **Run the stack yourself** | Start with the free local Oyster trial. Add an authorised Workers AI model when you need generation and use AI Gateway when you need to observe supported requests. [Oyster trial](https://docs.fungi.computer/oyster-quickstart) · [Prints on Cloudflare](https://docs.fungi.computer/apps/prints) |

### Try a real brief

Use this in your agent or image tool. In the desktop app, **Prompt draft** is a local place to work on the text.

```text
Make a 4:5 release poster for an imaginary indie game called Night Shift.
Show one orange desk lamp illuminating a tiny coastal town built from paper.
Use warm orange, deep ink and off-white, with a single point of focus.
Set only the words NIGHT SHIFT. Keep the letters readable at 300 pixels wide.
Return one version. Keep the original image and save the prompt with it.
```

If you already have a scoped Oyster connection, this is a useful first agent request.

```text
Use the approved Oyster connection to list Prints outputs. Tell me which
images are portrait and which are square, using the metadata already returned.
Keep this read-only. Ask me to select an output before exporting anything.
```

The desktop app reads compatible Oyster libraries and hands creation off to signed-in web Prints. Hosted generation requires model access and funding. [Connection and permission details](docs/oyster.md) · [Native creation status](https://github.com/loftwah/prints-desktop/issues/6)

In **Full view** or **Compare**, choose **Fit** to see the whole image or
**100%** to inspect one original pixel per device pixel. Drag or use the arrow
keys to pan a zoomed image. In comparison, choose **Link views** to move both
views together. **Checkerboard** makes transparency visible.

Prints saves a working draft after a short pause in editing and flushes pending
changes on normal close. After a crash or forced quit, the last completed save
is available. The editor shows when a save fails so you can retry. **Undo clear**
recovers the most recent cleared brief, including after reopening.

## Get the preview

Get the [v0.7.5 Apple Silicon preview](https://github.com/loftwah/prints-desktop/releases/tag/v0.7.5) for [local diagnostics](docs/agent-workspace.md), storyboards, offline remixing and saved Prints recipes. The [v0.6.1 preview](https://github.com/loftwah/prints-desktop/releases/tag/v0.6.1) contains the earlier Linux and Windows archives. Each release includes SHA-256 checksums and platform evidence.

| Platform | Run it | Verified |
| --- | --- | --- |
| **Apple Silicon Mac** · macOS 14+ | Extract the ZIP and open `Prints Desktop.app`. [Gatekeeper guidance](https://support.apple.com/en-au/102445) | Ad-hoc signed and unnotarised. See the release for the Mac checks on this build. |
| **Linux** · x64 or ARM64 | Extract the tarball and run `prints-desktop` in a graphical session. [Runtime prerequisites](CONTRIBUTING.md#platform-setup) | See the release for Debian graphical verification and x64 translation coverage. |
| **Windows** · x64 | Extract the ZIP and open `Prints Desktop.exe`. | Unsigned x64 cross-build. Archive and embedded source checks passed. A Windows desktop launch is unverified. |

If Gatekeeper blocks the Mac ZIP, build the `v0.7.5` tag with the free Xcode command-line tools and Rust, or try the contact sheet in your browser. A local build needs no Apple Developer Program membership. [Install guide and exact build commands](https://prints.loftwah.com/guide#install)

[Windows desktop verification](https://github.com/loftwah/prints-desktop/issues/7) · [Public download counts](https://prints.loftwah.com/downloads) · [v0.4.1 benchmark baseline](docs/preview-benchmark.md)

## Build or help

Install [Rust with rustup](https://rustup.rs/), check the [platform setup](CONTRIBUTING.md#platform-setup), then run:

```sh
git clone https://github.com/loftwah/prints-desktop.git
cd prints-desktop
cargo run --locked
```

The app uses Rust and [Rune](https://github.com/anomalyco/rune), pinned in `Cargo.toml`. Prints runs independently. App Composer lists the project for discovery. Composer operators can enable the optional [Prints admin plugin](https://github.com/loftwah/app-composer/blob/main/docs/prints-integration.md).

**First contribution:** Try comparison or local import with a public image and tell us the exact point where you hesitate. Include your platform, release, and the steps you took. A reproducible observation or a small docs fix is useful on its own.

[Contribution guide](CONTRIBUTING.md) · [Open an issue](https://github.com/loftwah/prints-desktop/issues/new/choose) · [Product direction](PRODUCT.md) · [App Composer project](https://composer.loftwah.com/prints-desktop) · [MIT licence](LICENSE)
