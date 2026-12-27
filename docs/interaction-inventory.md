# Which actions can I drive in Prints?

In the released Apple silicon app you can read a retained reason, turn it into a brief and check the resulting shortlist without taking control of the editor. To mark the cover Selected or write the original to disk you need someone authorised to drive the native app. The local agent grant cannot do either.

[Download v0.7.1](https://github.com/loftwah/prints-desktop/releases/tag/v0.7.1) · [Use the scoped client](agent-workspace.md) · [Open the control trace](interaction-trace.tsv)

## Reproduce the audit

The measured package was `prints-desktop-0.7.1-macos-arm64.zip`, source `a9b59d5974ebf7f2d4a8f08f8ae7559a9a404183`, macOS 26.6.2 arm64. ZIP SHA-256 was `21fe8acd86eb15622d3d41e27eab1022a4e100081f3b772eff4ffcc4cd9ca25d`. The executable matched `7932c432f28848109f970ef5e52f1e6a9a509e557ce52fb64119b9dbd1d858ff`. The package passed strict local signature verification. No notarisation claim.

Run these commands from the repository after extracting the ZIP. Choose an unused path for the results. The inventory uses the existing isolated Rune checks, public artwork and a fictional loopback Oyster. Leave the real account and normal preferences alone.

```sh
codesign --verify --deep --strict "/path/to/Prints Desktop.app"
export PRINTS_BINARY="/path/to/Prints Desktop.app/Contents/MacOS/prints-desktop"
python3.13 scripts/interaction-inventory.py ./local-interactions
```

Each C row below names the check in `results.jsonl`. Run just that command with the same Python and executable when you change a control. Record the affected result beside the usual release evidence. Each JSONL trace contains the requested inputs and the controls with actions in each **final frame**. It omits field values, dialog paths, connection details and grant files. Hashes identify this run. Temporary paths, async timing and generated IDs can change them on replay. A recorded input alone cannot prove that a control responded. The assertions in the linked checks establish the outcomes below.

## The Mac session

Use the extracted app without Rune scripting for this part. With a fresh directory, run the following in a terminal. Keep the same directory for the second launch.

```sh
proof="$(mktemp -d)"
mkdir "$proof/out"
"$PRINTS_BINARY" --verify-profile "$proof/profile"
```

| Actor and input | Visible and retained result in the test |
| --- | --- |
| Authorised desktop session, **Creative Archive → Higher Than Before → Compare formats → Reference notes** on the left. Select **Selected** and save the exact reason below. Close and choose **Keep with draft**. | The paired originals were `bundled:archive:higher-than-before.jpg` and `bundled:archive:higher-than-before-poster.jpg`, in that order. Only the first was in the draft. |
| Desktop enables **Agent access → Enable read access**. The packaged client reads the brief and notes, then attempts the text edit below. | Read returned the exact reason and disposition. Edit returned `denied`. The next read still had an empty brief and only the cover. |
| Desktop chooses **Allow edits**. Using the new grant, read again, send the edit twice with one ID, then with a new ID and the stale revision. | Both successes gave revision `8148101436503392491` and 48 characters. The stale write returned conflict at that same revision. One edit appeared in the running Prompt draft. |
| Client keeps the poster with the accepted revision. Desktop opens Prompt draft, revokes access and tries a client read. | The native buttons were `draft-open-6` then `draft-open-7`. The old grant became unavailable. Both items and the exact text remained in place. |
| Quit and relaunch the same profile. Open Prompt draft, then Reopen comparison. Link views and choose 100%. | The same ordered buttons, Selected, reason and brief returned. Both filenames were visible with the square artwork on the left, poster on the right and linked zoom on at 100%. |
| Return to the draft. Open item 6. Choose Export original. Use the system Save panel to select the empty out folder and cancel. Repeat and save. | Zero files after cancel. **Original exported** after Save. Exactly one 1600 × 1600 JPEG, **LoftwahFM · Album cover · ImageGen**, 644,789 bytes, SHA-256 `06b81e45c8af9ccc7d60e17cd80614c4ff65f58ed5c76e5602b4574aa312b3ac`, byte-identical to the bundled original. No generation or provider connection. |
| Import via the macOS Open panel, selecting only that JPEG. | **Image linked** appeared with `print-11` selected in Local imports. C28 checks persistence by dropping the same source. |

The fixture reason was “Verification only. Keep the square cover for the tile. The poster is for the venue.” It is test input in the creator field. It records no real author decision. The separate client edit reads “Square cover for the tile. Poster for the venue.”

Use the workspace command in the [client guide](agent-workspace.md) with the following lines, one at a time. First use read access. Use the fresh read revision in place of R. After denial change access in the UI, pick up the new grant and repeat the read with a fresh ID. Use that revision for both copies of edit-1 and stale. Replace R2 with the accepted edit revision. Read once more after revocation. Never publish the grant path.

```jsonl
{"id":"initial","request":{"op":"read"}}
{"id":"notes","request":{"op":"read_reference_notes"}}
{"id":"denied","request":{"op":"edit_brief","expected_revision":"R","text":"Square cover for the tile. Poster for the venue."}}
{"id":"fresh","request":{"op":"read"}}
{"id":"edit-1","request":{"op":"edit_brief","expected_revision":"R","text":"Square cover for the tile. Poster for the venue."}}
{"id":"edit-1","request":{"op":"edit_brief","expected_revision":"R","text":"Square cover for the tile. Poster for the venue."}}
{"id":"stale","request":{"op":"edit_brief","expected_revision":"R","text":"Square cover for the tile. Poster for the venue."}}
{"id":"poster","request":{"op":"keep","asset":"bundled:archive:higher-than-before-poster.jpg","expected_revision":"R2"}}
{"id":"check","request":{"op":"read"}}
```

## Packaged checks

The actor for every C row is Rune driving the shipped binary. A scripted file dialog supplies a path inside the temporary directory. Only the Mac session above verifies the operating system panels. The table lists the expected results observed in this run. Changes are confined to that fixture. A session result makes no persistence claim unless it names the retained state.

| Case | Input and route | Observed result |
| --- | --- | --- |
| [C01](../scripts/check-archive.py) | Compare the editions, Cmd-F for bell, no matches, Escape, favourite and export | Before the Bell filtered correctly. The favourite reopened and exported exact bytes. |
| [C02](../scripts/check-draft-project.py) | Recover older settings, edit, interrupt, provoke a save failure, locate the moved source, remove, clear and restore | The checkpoint survived failed writes. Original and workspace IDs stayed stable. Undo clear recovered the brief. |
| [C03](../scripts/check-comparison-handoff.py) | Crop square, select and reject opposite references, save and import the handoff, restart, export, try conflicting and tampered copies | Both notes survived. Export matched the selected source. Neither bad handoff replaced the work. |
| [C04](../scripts/check-local-library.py) | Import, find, favourite, relocate, remove, page and reopen a large gallery | Missing originals lost Export. Locate recovered the source. Removal preserved the file. A distant page showed 12 tiles. |
| [C05](../scripts/check-storyboard.py) | Save the example, add a sixth shot, change direction, extend, move earlier and save after restart | Five original shots retained. The added JPEG had the correct direction and four seconds at position five. Private fields stayed out of the board. |
| [C06–27](../scripts/check-connected-workspace.py) | See the individual loopback cases below | Temporary client credentials only. Each transferred original is checked against the fixture where an export succeeds. |
| C06, C09, C10 | Connect, browse folders, preview and save with current, root-only and transient replies | Exact bytes, root-only fallback hid folder browsing, transient recovery restored it. |
| C07 | Load recipe and use it in the draft | Model, prompt and style arrived without a library path. |
| C08, C11, C12, C13 | Refuse access, fail a folder, connect in background, omit required gallery | Revocation removed the library. Folder error kept the prior view. Local work kept focus. Missing setup showed recovery. |
| C14, C15 | Hold discovery open while reading and saving | The library and exact export worked before discovery completed. |
| C16–19 | Temporary, malformed, permission and revoked catalogue replies | Scroll the right inspector at 1100 × 740 to open the report. The first three retained export and retry. Revocation stopped access. All reports excluded fixture secrets. |
| C20, C21 | Retry discovery or disconnect and reconnect before a late answer | The selected page survived retry. Only the new model list arrived. |
| C22–24 | Save with known size, unknown size or changed selection | The two progress views showed bytes received without premature completion. Changing selection exported the intended original. |
| C25–27 | Cancel during transfer, retry a failed chunk or revoke the key | Cancellation and revocation left no output. Retry recovered exact bytes. |
| [C28](../scripts/check-inspection.py) | Toggle theme and inspector, open the featured image, step forward, zoom, send Right, fit, export, edit a candidate, cancel, drop a file and use an Afterlight prompt | UI labels changed, preview advanced to Release Poster, exact cover exported, candidate editor opened, linked file survived relaunch, draft and grant controls opened. |


## Open verification defects

This is an audit, with incomplete parity. A visible button or an accepted input is insufficient evidence of the effect. These are the owners for the remaining branches, including aliases that invoke the same action. Try them on the relevant fixture and check the named effect before claiming support. None of the gaps below is a confirmed product failure.

| Owner | Unproved input and result to check |
| --- | --- |
| [Native viewer #27](https://github.com/loftwah/prints-desktop/issues/27) | On C28, step backwards and across the contact strip by keyboard. Check the same selected ID on Enter, Escape and previous page. Measure actual pan, magnification, linked and independent camera movement and focus after Fit. Check background, pane, solid/material transitions and square crop on both panes. Check cleared local comparisons and whether unavailable originals disable all corresponding actions. |
| [Reference decisions #25](https://github.com/loftwah/prints-desktop/issues/25) | On C02–04 and C28, refresh a missing file in place, find a missing reference, verify the exact intended candidate after cancel, change purpose and author notes, save explicitly, copy the draft and compare pasteboard contents. Use an actual creator reason before claiming a preference. |
| [Storyboard #31](https://github.com/loftwah/prints-desktop/issues/31) | On C05, choose prints from the library, drop on the board, pick individual shots by pointer and arrows, shorten, move later, remove, play and stop. Check timing, copied shot, local Open and web handoff against the reopened board. |
| [Connected images #29](https://github.com/loftwah/prints-desktop/issues/29) | On the authorised installation, check installation edits, key retention and forgetting, reconnect, folder typing, Apply, root, more folders and previous/next page. Verify actual saved copy and reveal, full view, clipboard prompt and download identity. The loopback results cannot establish these provider or system effects. |
| [Diagnostics #41](https://github.com/loftwah/prints-desktop/issues/41) | Compare the system clipboard with the rendered report, check the report scroll area and close it. Confirm command-side diagnostics separately. No real credentials in a shared trace. |
| [Native benchmark #4](https://github.com/loftwah/prints-desktop/issues/4) | Use a disposable profile to test direct edit grant, downgrade, copy path, expiry on quit and CLI-only edit variants beyond the scoped test above. Use File, Edit, Library, View and Help menus as alternate entry points. Check import cancellation, overwrite refusals, system drag, the actual handoff and storyboard dialogs, details scrolling, keyboard equivalents, external published work, setup guide and web destinations. Retest the inspector at the smallest window and with accessibility navigation. |
| [Windows #7](https://github.com/loftwah/prints-desktop/issues/7) and [Linux #4](https://github.com/loftwah/prints-desktop/issues/4) | Repeat on the supported packages with native focus, keyboard mappings, permissions, file panels and path handling on each host. No Windows or Linux session was available in this Mac run. |

Native provider creation and job recovery belong to [#6](https://github.com/loftwah/prints-desktop/issues/6). They are outside the shipped inspection workflow.

## Control lookup

These are the Rune keys behind the rows above, checked against the packaged trees and [menu actions](../src/navigation.rs). A star groups the same action across different assets, folders, shots or pairs. M means the live Mac session. A number sign points to an open verification defect above, including cases where only part of an action was exercised. Keyboard and menu equivalents inherit the corresponding gap until separately checked.

| Controls | Result or owner |
| --- | --- |
| creative-archive, afterlight, favourites, favourite, imports, import, gallery drop, print-*, search-input, next-page, contact-sheet | C01, C04, C28, M. Previous-page and keyboard traversal #27. OS drag and import cancel #4. |
| inspector-toggle, theme, details-scroll, published-work | C28. Scroll and external destination #4. |
| locate-original, refresh-original, remove-local, choose-comparison, compare-local, clear-comparison | C02, C04. Refresh #25, clear #27. |
| copy-image | Full view. Copy the loaded still with the button, Command-C or the image menu. [Clipboard and refusal tests](../src/ui_states.rs). |
| featured-image, preview, next-print, previous-print, close-preview, export, export-preview | C01, C28, M. Previous #27. Additional OS dialog paths #4. |
| solid-controls | Navigation. Shares the comparison toolbar preference. Reduced transparency or higher contrast uses solid controls without changing the saved choice. |
| compare-editions, compare-square, close-comparison, comparison-solid, comparison-material, viewer-100, viewer-active-pane, viewer-background, viewer-fit, viewer-link, viewer-zoom-in, viewer-zoom-out, viewer-pane-* | C01, C03, C28, M. Camera and appearance effects #27. |
| reference-note-*, reference-purpose, reference-reason, reference-candidate, reference-selected, reference-rejected, save-reference-note, cancel-reference-note, resume-reference-*, use-reference-*, find-reference-* | C03, C28, M. Unproved note and recovery changes #25. |
| draft, draft-input, draft-shortlist, draft-open-*, draft-remove-*, clear-draft, restore-cleared-draft, keep-with-draft, use-prompt, save-comparison-handoff, open-comparison-handoff | C02, C03, C28, M. Scroll to overflow and actual handoff dialog #4. |
| save-draft, copy-draft | #25 |
| storyboard, board-example, board-import, board-save, earlier, longer, shot-direction | C05. Other board and dialog routes #31 and #4. |
| board-library, board-open, board-play, board-remove, board-strip, board-web, copy-shot, later, shorter, shot-* | #31 |
| connection, oyster-origin, prints-key, connect-hosted, disconnect-hosted, browse-folders, folder-*, hosted-item-*, hosted-preview, hosted-save, hosted-load-recipe, hosted-add-recipe, catalogue-retry, hosted-transfer-cancel, hosted-transfer-retry | C06–27. Provider qualification #29. |
| hosted-library, hosted-full-view, hosted-copy-prompt, hosted-keep-copy, hosted-reveal, hosted-next, hosted-prev, library-apply, library-folder, library-root, more-folders, open-hosted, open-web-prints, prints-installation, remember-key, forget-hosted, reconnect-hosted, setup-guide | #29 and #4 for external destinations |
| connection-report, connection-report-scroll, connection-report-text, report-details, copy-report | C16–27. System clipboard and report navigation #41. |
| agent-access, agent-enable-read, agent-allow-edits, agent-revoke, agent-copy-grant, agent-enable-edit, agent-read-only | M, C28. Copy, direct edit and downgrade #4. |

The keyboard routes in [the app](../src/main.rs) and [board](../src/board.rs) include Escape, Return, arrows, Find, Open, Save, zoom in and out and Fit. C01 proves Find and clearing search. C28 sends Right while zoomed. Independent movement and focus remain with #27, board navigation with #31, other menu and system shortcuts with #4.
