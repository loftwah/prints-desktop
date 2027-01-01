# Replaying Prints on Windows

Native performance remains **untested**. [0.6.1](https://github.com/loftwah/prints-desktop/releases/tag/v0.6.1) is the latest Windows x64 package. [0.7.4](https://github.com/loftwah/prints-desktop/releases/tag/v0.7.4) shipped on Apple Silicon only. The available Windows 11 Home build 26100 shell reported UserInteractive false in session 0 and Explorer in session 1. It listed GTX 1070 and UHD 630 adapters. That tells us neither which GPU renders Prints nor what a person sees. The Mac has no configured interactive Windows VM and the Rune CI job runs on macOS.

## What the source already includes

[Luke Parker's investigation](https://lukeparker.dev/your-app-feels-awful-on-windows/) suggests the following checks. The [Windows source](https://github.com/loftwah/prints-desktop/tree/236771918878fcaac9359fbdc8af9b9e68a92602) pins Rune e725e06. [0.7.4](https://github.com/loftwah/prints-desktop/tree/267d674cad077cd56826d43758cf044a43fe8e78) pins 45e2375. To repeat the ancestry checks, add `--rune PATH` to the Python command below with a full Rune checkout.

| Rune changes | Scope and next observation |
| --- | --- |
| [625](https://github.com/anomalyco/rune/pull/625), [689](https://github.com/anomalyco/rune/pull/689) | Both include DXGI adapter selection and CPU first paint. Measure GPU handover separately. OpenCode's shader prewarm result belongs to another app. |
| [674](https://github.com/anomalyco/rune/pull/674), [1014](https://github.com/anomalyco/rune/pull/1014) | Both include the successive DX12 descriptor reductions to 4096. Inspect private memory and GPU use during comparison. |
| [570](https://github.com/anomalyco/rune/pull/570), [806](https://github.com/anomalyco/rune/pull/806) | Both include occlusion tracking and process thread enumeration. Check covered idle and exit with a pending export. |
| [154](https://github.com/anomalyco/rune/pull/154), [1458](https://github.com/anomalyco/rune/pull/1458) | Both include AltGr handling and transparent window redirection changes. Test typing in Find. The opaque gallery cannot demonstrate transparent window behaviour. |
| [2441](https://github.com/anomalyco/rune/pull/2441), [2918](https://github.com/anomalyco/rune/pull/2918) | Only the newer pin includes the DX12 pipeline serialisation and modal drag timer fixes. Test device stability and resizing on a new candidate before attributing any change. |

[Local images](../src/local_images.rs) uses separate queues for thumbnails and originals. Both can read the same file. Moving away discards unwanted results but an in-flight decode may finish. Trace reads on rapid selection and [path resolution](../src/local.rs) on import before considering a cache. [Export](../src/disk.rs) writes on a worker, syncs before rename and joins at shutdown. Measure the wait and retain the durability guarantee. No confirmed bottleneck or optimisation claim.

## Interactive replay

On a normally scanned Windows desktop with Python 3, start PowerShell in the checkout. Use a fresh directory per trial pair. Keep trust prompts and protections intact.

```powershell
$ErrorActionPreference = 'Stop'
if (![Environment]::UserInteractive -or (Get-Process -Id $PID).SessionId -eq 0) { throw 'Use a desktop session' }
$dir = (New-Item -ItemType Directory -Path (Join-Path $env:TEMP ([guid]::NewGuid().ToString()))).FullName
$zip = "$dir\baseline.zip"
Invoke-WebRequest https://github.com/loftwah/prints-desktop/releases/download/v0.6.1/prints-desktop-0.6.1-windows-x64.zip -OutFile $zip
py -3 scripts/check-windows-replay.py $zip
if ($LASTEXITCODE -ne 0) { throw 'Check the archive' }
Expand-Archive $zip "$dir\package"
$exe = "$dir\package\prints-desktop-0.6.1-windows-x64\Prints Desktop.exe"
$dir
& $exe --verify-profile "$dir\profile"
```

1. Record OS, drivers, power, DPI, prompts and permissions. Start a Windows Performance Recorder trace with CPU, GPU and file I/O where available before launch. Time visible paint and the first successful arrow-key selection separately against a recording. Record actual backend if observable.
2. Compare formats, return to Higher Than Before, export the original cover as `cover.jpg` in the printed directory. Check with `py -3 scripts/check-windows-replay.py $zip --cover "$dir\cover.jpg"`.
3. Drop the five archive images from assets/archive, scroll, search, select rapidly, zoom to 100%, pan and compare two local images. Keep one with a draft, enter a fictional prompt and reopen via the last launch line. Confirm the same shortlist and text. Repeat native dialogs, drag across displays where available, cover and minimise for 30 seconds each, restore, close and check file locks.
4. Keep cold and warm results separate. Inspect frame intervals, interaction tails, CPU, memory, GPU, handles and I/O in the trace and Task Manager. Keep traces private. For a proposed fix alternate baseline and candidate with identical inputs and conditions, repeat paired runs and report medians, tails, export and draft checks in [#4](https://github.com/loftwah/prints-desktop/issues/4) and [#7](https://github.com/loftwah/prints-desktop/issues/7). Mark unavailable counters explicitly.
