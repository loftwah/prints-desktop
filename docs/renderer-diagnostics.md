# Which renderer drew this frame?

In an isolated Prints profile, open the gallery, compare two prints and export an original. Open diagnostics and compare the renderer entry with the read-only workspace report for this session. Repeat in a fresh process with `RUNE_GPU_BACKEND=wgpu` set for that launch alone. Record the actual backend and reason for each run. Keep the two reports separate. A requested override does not demonstrate automatic recovery.

The macOS package enables Rune’s Metal backend by default. The window observes [its own device](https://github.com/anomalyco/rune/blob/e725e066548688ad1bb1f38ce64ae73f06ec0968/crates/rune/src/compose.rs#L83-L84) when the first frame draws and when the device changes. The timestamp refers to that observation. Prints keeps only the categories it recognises from [Rune’s description](https://github.com/anomalyco/rune/blob/e725e066548688ad1bb1f38ce64ae73f06ec0968/crates/rune-gpu/src/backend.rs#L167-L200). Adapter names and raw environment strings stay out of reports. Before the first frame or after device release, the source reads unavailable. An unknown reason means Rune supplied no recognised explanation.

For a useful bug report, include the release, archive checksum, Rune pin, platform, operation, expected and observed result, and the renderer categories. Check the evidence before sharing. No account or new GPU device is required for local inspection.

The copied report includes a BLAKE3 checksum of the executable when readable. Compare the ZIP separately with the SHA-256 file on the release. To tell a developer what happened, add these four lines above the reviewed report.

    Steps I took
    What I expected
    What happened
    Evidence I chose to share
