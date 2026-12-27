# Work with a local agent in Prints

Open **Agent access** in the running app. **Enable read access** lets your chosen local agent read the brief, saved comparison notes and permitted image metadata. **Enable edit access** also lets it work on that brief, shortlist, selection and comparison, and save its own attributed suggestions. The grant covers this workspace. Use **Copy grant path** and share the resulting local path with the client you want to use. Keep the grant file private. Changing the access mode, revoking access or closing Prints ends that grant.

The archive is available to the agent. Linked artwork is visible when it is selected, shortlisted, in the active comparison or explicitly retained with a draft’s comparison notes. The agent receives stable IDs and display titles. Exporting an original stays a deliberate action in the app.

## Use the packaged command

Use the executable inside the same package as your running app. On macOS that is `Prints Desktop.app/Contents/MacOS/prints-desktop`. Linux packages contain `prints-desktop`. Windows packages contain `Prints Desktop.exe`.

The executable accepts a JSON command on standard input and returns a JSON result. Point `PRINTS` at the executable and `GRANT` at the path copied from the app.

```sh
printf '%s\n' '{"id":"discover-1","request":{"op":"discover"}}' |
  "$PRINTS" workspace --grant "$GRANT"

printf '%s\n' '{"id":"read-1","request":{"op":"read"}}' |
  "$PRINTS" workspace --grant "$GRANT"
```

An edit uses a fresh command ID, the exact revision from the last read and an asset ID from the permitted metadata when needed. Keep revisions as strings.

```json
{"id":"brief-2","request":{"op":"edit_brief","expected_revision":"42","text":"Compare the lettering at 100%. Keep the square edition for the album tile."}}
```

The supported edits are `select`, `compare`, `edit_brief`, `keep`, `remove` and `reopen_handoff`. Select, keep and remove take an `asset` ID. Compare takes `first` and `second` IDs. The reopen operation returns to the draft in the running workspace. Select a known asset ID to return to it after reopening and granting access to the same workspace.

Read again after a conflict and ask before replacing a human edit. Reuse the same command ID only when retrying the same request. If a command result is uncertain, read the workspace to see what landed. Results describe the state of the running app. An accepted edit may report a failed local save. The native draft remains available to retry.

## Use retained comparison notes

Discover `read_reference_notes` to recover the exact saved human reason, optional purpose, disposition and ordered pair IDs. Read with an optional `offset` and follow `next_offset` until it is empty. IDs remain opaque. Use the current response revision and the specific pair to save an agent suggestion.

```json
{"id":"reference-3","request":{"op":"record_reference_suggestion","asset":"bundled:archive:higher-than-before.jpg","compared_with":"bundled:archive:higher-than-before-poster.jpg","expected_revision":"42","text":"Use the square cover for the album tile."}}
```

A suggestion requires edit access and an existing comparison note. The reason and disposition are controlled in the app. If a creator edits them, the older suggestion is marked for review. A suggestion cannot select an original or export a file. Use `select` with the chosen source ID and leave export to the creator.

## Hand a bundled comparison to another workspace

Save a reference note, then choose **Save comparison handoff**. The JSON holds
this brief, the pair’s saved reasons and suggestions, the chosen print and
the crop. Share it with the editor you choose. They can use **Open comparison
handoff** in **Prompt draft**. Prints matches the exact originals in the
recipient’s bundled archive. A different brief or existing notes for the pair
stop the import.

## Inspect the packaged UI

The packaged binary supports the Rune screenshot and element-tree commands. Use a new or empty dedicated directory if the replay needs to reopen the same state.

```sh
"$PRINTS" --verify-profile "$PROOF_DIR" --tree "$TREE" --snap "$IMAGE" --size 940x660
```

A tooling invocation without a verification directory uses temporary preferences. An explicit verification directory is separate from normal app preferences. Use fictional or public inputs when sharing a capture. Tooling profiles use session-only Oyster keys. [Rune tooling reference](https://github.com/anomalyco/rune/blob/e725e066548688ad1bb1f38ce64ae73f06ec0968/crates/rune/README.md#agent-tooling-headless-no-window-same-renderer-fixed-virtual-clock)

For the packaged fixtures, desktop replay and remaining verification gaps, see the [interaction inventory](interaction-inventory.md).

## Check what Prints saved

Open the connection screen and choose **Developer diagnostics**. This works offline. Start event capture before reproducing a problem and stop it afterwards. A new capture clears the last one. The newest 16 events stay in memory with a sequence number, elapsed microseconds and a count of older events dropped. Closing the app clears them. The connection report keeps its own recent request history. Capture does not send a request to Oyster.

Compare the live workspace revision with the revision observed at the last successful save in this session. A blank value means no successful save was observed here. An unsuccessful save keeps the earlier revision. Selecting a different print can change the live revision without changing the saved draft. Read the save status before deciding to retry.

Review the fields before choosing **Copy diagnostics**. The local JSON includes release and renderer details, connection outcomes, command names and save information. It leaves out the brief, images, paths and credentials. To show someone a problem, include the package checksum, the action, what you expected, what happened and the relevant sequence numbers. Share only the reviewed copy. Nothing connects to Composer automatically.

An existing authorised local client can request the same bundle through the packaged command.

```sh
printf '%s\n' '{"id":"inspect","request":{"op":"diagnostics"}}' |
  "$PRINTS" workspace --grant "$GRANT"
```

For a local MCP client, run `python3 scripts/diagnostics-mcp.py "$PRINTS" "$GRANT"` over standard input and output from this checkout. The single tool, `prints_diagnostics`, takes no arguments and calls the packaged command. It cannot edit, export originals or run generation. Treat the grant path as private. The existing workspace grant may carry wider permissions. Revoking it stops the next read. A remote agent gets no access through this adapter.

[How Prints identifies the renderer](renderer-diagnostics.md)
