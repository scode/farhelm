# Exporting and importing settings is safe to interrupt

You can export and import your settings without losing track of what happened. A question or a result appears where you
are looking, an interrupted export leaves no secrets behind and says so, and an import doesn't keep old permissions for
an entry that Farhelm can tell is the machine you are sitting at.

## Goal

- Choosing a file to import brings Export & import back into view, so the import question opens over that page and the
  result line is visible after the answer. No Settings page is left blank by an import.
- If a question, dialog or menu is open over Settings when the file is chosen, or a Delete in a leftover list is waiting
  for an answer or still running, no import question opens, and a notice says that nothing was imported.
- After leaving Export & import (another page, or Settings search) and coming back, Export does nothing until the page
  with its current choices is on screen again.
- If you choose a destination to export to, or a file to import, after Settings has closed for whatever reason, a notice
  says that nothing was exported or imported. Cancelling the panel says nothing.
- Import is refused, with a reason that says what to do, until this machine's own host has connected to this Farhelm
  once, and while Farhelm knows that this host now reports a different identity. When another Farhelm still manages this
  machine, that means Take over first. An imported entry that Farhelm can tell is this same machine never keeps its
  permissions, credential choices or tunnels.
- When a centered question's answer is refused, the reason is visible at once, also in the smallest window.
- A failed transfer says what went wrong ("connection refused") and never shows the app's internal web address.
- An export that could not be saved says that the file could not be saved, not that it could not be read.
- Quitting the app while it writes an export leaves no temporary copy in the folder you chose.
- While it makes an export, SQLite writes no temporary data to the shared temporary folder.
- A configuration file whose table definitions use a no-break space where SQLite would not see whitespace is refused.

## Outcomes

- `trailing-config-import-modeless-open-panel.md`, `fix code`, PR 6. Your last choice wins, and focus and typed text
  stay where they are. Either show Export & import again when the import question opens, or remake the visible page
  after an import. Also ask nothing if another question is open once the file is chosen. About 80 lines, tests included.
- `trailing-transfer-export-frame-not-cleared.md`, `fix code`, PR 4. Clear the export page's snapshot whenever that page
  is not the one drawn, as the neighboring two are cleared, with a test. About 35 lines, tests included.
- `export-panel-outlives-settings-silently.md`, `fix spec+code` (R-YBFYG), PR 8. Whatever was dropped is reported where
  you acted, or in the notifications if you have moved on. Either post a notice when the save window is answered after
  its page has gone, or keep the pending export alive so it finishes and reports. Holding Settings open fixes only one
  of the two routes. The rule states the behavior. About 80 lines, tests included.
- `import-before-takeover-keeps-remote-entry-trust.md`, `fix spec+code` (R-YQD2C), PR 7. Have import use the identity
  that this machine's supervisor currently reports, or refuse import with a clear message until Take over is settled. Do
  it in the same change as the startup fix, or right after it. The rule states the behavior. About 70 lines, tests
  included.
- `import-refusal-reason-below-fold.md`, `fix code`, PR 5. Draw the reason in the dialog's pinned notice area, or scroll
  it into view when it arrives. About 50 lines, tests included.
- `lost-transfer-error-shows-loopback-url.md`, `fix code`, PR 1. Add one helper that strips the address and joins the
  underlying causes, use it in both places, and assert in the transfer tests that no address appears and the cause does.
  About 40 lines, tests included.
- `quit-leaves-partial-credential-export.md`, `fix code`, PR 3. Remember the temporary file while it exists and remove
  it on the quit path, as downloads do. No start-up sweep (R-7NVTN). About 80 lines, tests included.
- `config-schema-check-folds-unicode-spaces.md`, `fix code`, PR 2. Split only on the ASCII whitespace SQLite recognizes,
  and test a no-break space. About 20 lines, tests included.
- `export-vacuum-spills-to-shared-temp-dir.md`, `fix code`, PR 2. Set `PRAGMA temp_store=MEMORY` on the copy's
  connection, or `VACUUM INTO` a second file in the private directory. About 10 lines, tests included.
- `trailing-config-export-wrong-read-error-msg.md`, `fix code`, PR 1. Add a separate error for a destination that could
  not be written, and give the path refusal neutral words. Pin the Settings line's text in a test. About 45 lines, tests
  included.

None of these entries states a size gate; their line counts are estimates.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

The maintainer decided, on 2026-12-24:

- Whatever was dropped or refused is reported where you acted, or in the notifications if you have moved on. "The only
  reason not to fix any such things would be a rarity/consequence versus extreme complexity tradeoff."
- Your last choice wins, and focus and typed text stay where they are.
- Adding, updating, removing and resuming a host works from the host's real state and never leaves you stuck.
- Remaining gaps where something of yours is lost or exposed are closed. For the leftover export file that means the
  quit path, and no start-up sweep.

The planner chose, where an entry leaves a choice:

- **Import question: show Export & import again** rather than remake the visible page. The entry says that this one also
  puts the result line in view. It happens when the file is chosen, not only when the question opens, so a failed check
  of the file is in view too. Choosing the file is the user's latest action, so moving the page answers it.
- **Export after its page has gone: a notice**, not an export that finishes in the background. The connection and the
  helm may have changed since the press, and a finished background export would need its own progress and result
  surface. The notice has no button: R-9BKQW lists the messages that have one, and others may name a setting in words.
- **The Open panel gets the same notice.** The entry is about the export, but the decision covers whatever was dropped,
  the finding names this case, and the mechanism is the same (R-97RYH).
- **Another question open: a notice, not a line on the page.** The page may not be shown, and answering that question
  can close Settings.
- **Import on an unidentified machine: refuse.** Both choices in the entry are allowed. Refusing needs little code and
  also covers a machine that has not connected yet, for which there is no reported identity to use. It is also stricter.
  The cost is that a machine whose own host never connects can't import.
- **A recorded identity that is out of date refuses too.** The entry asks for the identity that the supervisor reports
  now. When the helm already knows that it differs from the recorded one, comparing with the recorded one would miss an
  entry for this machine. While the helm has not noticed the change yet, for example while it reconnects, the import
  still compares with the recorded identity, as today.
- **The refusal withholds the confirming answer**, as the blockers that need a deletion do. The open question leaves no
  way to reach Hosts, so with Take over still to do the answer could only be refused. The cost is that someone who
  imports in the first seconds after a start may have to choose the file again.
- **Refusal reason: the pinned notices area** for every centered question that can fail, not for the import alone. They
  share one drawing function, and a special case would be more code.
- **Quit: remove the file, don't wait for the write.** Quit has about 200 ms in all.
- **`temp_store=MEMORY`** instead of a second `VACUUM INTO`. It is one line, and it also covers the scrub that runs on
  the same connection before the compaction. The copy is a configuration database, normally small.
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-BX66A,
  R-YQD2C, R-CC2S1, R-5YFKT.

## Implementation outline

### PR 1: say what went wrong in a transfer

`crates/farhelm-helm-client/src/transfers.rs`.

- Add one helper that turns a `reqwest::Error` into text: `anyhow::Error::new(error.without_url())` formatted with
  `{:#}`, as `crates/farhelm-helm/src/ntfy.rs` and `tensorlake/http.rs` do. `anyhow` is already a dependency. Use it in
  `send_failed` and `read_capped`, the two places that call `to_string()` on such an error. `send_failed` reads
  `is_connect` and `is_builder` before the error is consumed.
- Add one variant to `TransferError` for a destination that could not be saved ("the file could not be saved: …").
  `export_config` uses it for both its `map_err` calls after `write_private_atomically`. `File` keeps its words: uploads
  use them and the attachment tests pin them.
- `utf8_path` returns `NotSent` instead of `File`. That variant already means that the request could not be built, its
  words name neither reading nor saving, and every caller already treats it as nothing sent.
- Update the exhaustive matches for the new variant: `upload_outcome`, and `may_have_replaced` in
  `crates/gui/farhelm-gui/src/settings/transfer.rs`, where it means that nothing was replaced. No upload ends with it;
  `upload_outcome` reads it as unknown, for the reason its comment gives for `TooLarge`. Update the docs on `File`.
- Tests: extend the cut-short and refused-connection tests in `transfers/tests.rs` to assert that the text holds the
  cause and neither the address, the port nor `http://`. Export to a directory that can't be written and assert the new
  variant. Change `paths_that_are_not_utf8_are_refused_before_any_request` to `NotSent`; its message assertions now tell
  this refusal from a failed connection, so correct its doc. In `settings/transfer_tests.rs`, answer an export with the
  new error and pin the whole outcome line.
- Rules: R-0GZCQ, R-039HR, R-07RYQ (the text still reaches the screen as host text), R-632BV (an upload's outcome does
  not change), R-EKDXV.
- Not built: a new error hierarchy, or a change to what counts as sent or lost.
- Uncertain: the exact cause text is the libraries' and the operating system's. Assert on a stable part of it.

### PR 2: keep the export's working data private and check the schema as SQLite reads it

`crates/farhelm-helm/src/store/config_bundle.rs`.

- `build_bundle`: set `temp_store` to `MEMORY` on the copy's connection before `scrub` runs, with a comment that says
  why: the compaction, and statement journals during the scrub, otherwise go to the shared temporary folder and may hold
  what the scrub is removing. Move opening and preparing that connection into a small function, so that a test can ask
  the connection for the setting. A test must not point `TMPDIR` elsewhere to observe it.
- `schema_objects`' `normalize`: split with `split_ascii_whitespace`. Its set (space, tab, line feed, form feed,
  carriage return) is what SQLite's tokenizer treats as whitespace. Change the copy of this normalization in the test
  `a_migrated_database_matches_a_freshly_created_one` (`crates/farhelm-helm/src/store.rs`) the same way, since the
  comment says that the two agree. Correct the comment, which claims that whatever the normalization hides is hidden
  from SQLite too: that holds for comments and for whitespace outside string literals. Say so, and that no literal in
  this schema depends on repeated whitespace, after checking it.
- Tests: the connection reports `temp_store` 2. A bundle whose table text holds a no-break space (U+00A0) beside a
  keyword, where the expected text has a space, is refused; it is accepted today. Build it with the helpers the existing
  schema tests use.
- Rules: R-JVDBW (bundle copies stay on the private filesystem; the code now does what it says), R-GTD84, R-XQSR9.
- Not built: a second copy, or a change to the import's scratch database.
- Uncertain: SQLite stores a table's text as given, so the crafted file may need `writable_schema`, as a crafted file
  would. Follow what the neighboring tests do.

### PR 3: quitting leaves no partial export

`crates/farhelm-helm-client/src/transfers.rs`, `crates/farhelm-desktop/src/lib.rs`.

- Mirror `NativeStaging` in `crates/farhelm-helm/src/downloads.rs`: a process-wide `Mutex<Option<Vec<PathBuf>>>` of the
  temporary files that exist now. `write_private_atomically` takes it as a parameter, so tests use their own. It creates
  the file and records its path under the lock, refuses when the registry is closed, and drops the entry once the file
  is renamed or removed. Writing, syncing and renaming run without the lock.
- A public cleanup function takes the list, which closes it for good, and removes each file. Removing a file that was
  renamed meanwhile finds nothing. A write still running then fails at its rename, and the destination stays as it was.
- `on_quit` in `crates/farhelm-desktop/src/lib.rs` calls it beside `cleanup_native_downloads()`. Update the comment
  there and the one in `export_config` that says the temporary file is always renamed or removed.
- The two registries stay apart: downloads hold weak handles to directories that a helm task owns, this one holds the
  names of files in another crate, and sharing would need a new common type for a few lines.
- Tests, modeled on `quit_cleans_only_owned_staging_and_refuses_new_saves`: with a partial file on disk, cleanup removes
  it, leaves another registry's file and a finished export alone, the interrupted write reports an error with the old
  destination intact, and a later export is refused without creating anything.
- Rules: R-BX66A, R-BC6W2 (changed here), R-NVVVC, R-7NVTN, R-CH45P, R-2CQ24, R-WP6AH, R-W5BYY (Quit stays prompt),
  R-PYF94 (no `unwrap` or `expect`, on the registry's lock either).
- Not built: a start-up sweep, a lock file, or waiting for the write at quit.

### PR 4: Export waits for the page you came back to

`crates/gui/farhelm-gui/src/settings/transfer.rs`, `crates/gui/farhelm-gui/src/settings.rs`.

- Give `Transfer` a method that clears `export_frame`, and call it in `SettingsDialog::render` where `custom_frame` and
  `page_frame` are cleared, whenever the search results are drawn or another section is shown.
- Test in `settings/transfer_tests.rs`: check an opt-in, show it, go to another page and back with Export focused, draw
  without presenting, and press Export: no Save panel opens. After the next presented frame it does. The same by way of
  Settings search.
- Rules: R-DT3YT, R-TS3VJ, R-5YFKT.

### PR 5: a refused answer shows its reason

`crates/gui/farhelm-gui/src/prompt.rs`.

- In the centered presentation, pass `Prompt::reason` to `DialogFrame::notices` with a `notices_stop` label, instead of
  drawing it as the last child of the scrolling body. That area is pinned above the answers and scrolls on its own when
  the reason is long. Anchored and inline questions stay as they are.
- This covers the import question, removing a host and the tunnel warning, the three users of `ask_fallible`.
- Test in `prompt_tests.rs`: at the smallest window size, a centered question whose body is taller than the window is
  refused, and the reason's bounds lie inside the notices area and the window. The existing helper `painted_in_question`
  also reports clipped text, so it can't show this. Refusing with a long reason leaves the answers in view. Update any
  golden that pictures a refused centered question.
- Rules: R-45WFZ and R-GYPW2 (the reason must be on screen before an answer works again; no text changes), R-HJR7J,
  R-VMEW7, R-R6TZG, R-GN61V, R-73S9R, R-4QMTF, R-W4PPP, R-A06TZ.
- Not built: anything for approval cards. `approval-cards-tell-everything` has its own fix for that surface.

### PR 6: importing brings its page back

`crates/gui/farhelm-gui/src/settings/transfer.rs`, `crates/gui/farhelm-gui/src/settings.rs`,
`crates/gui/farhelm-gui/src/notices.rs`, `crates/gui/farhelm-gui/src/main_view.rs`.

- In `Transfer::import`, once the Open panel returned a file, go back to idle, ask nothing, leave the page as it is and
  post a notice if either of these holds. The words can be, for example, "Nothing was imported, because something else
  was open or still running. Finish or close it, then import again."
  - The topmost layer (`layers::top_layer`) is not the Settings dialog's. `layers::has_interactive_child` is not enough:
    it misses a dialog opened from an approval card, which has no parent.
  - `SettingsDialog::leftover_delete_active`: those inline questions are not layers (R-4F46F).
- Otherwise clear the search and show `Section::Transfer`, as `show_delivery_reports` (`settings/editing.rs`) does for
  Credentials, and go on as today.
- Add one `Notice` variant for a transfer that Settings dropped, holding which case it was; this PR has one case and PR
  8 adds two. `main_view.rs` draws it as a banner with Dismiss, its words in a `gpui::Text` with an id, as
  `VoiceInputFailed` does, so that a screen reader gets them (R-R6TZG). Add it to the notice golden.
- Take the focus mark after that, where it is taken today. A key or click during the inspection still cancels the
  question (`moving_on_while_the_file_is_checked_opens_no_question`).
- `configuration_replaced` stays as it is: with Export & import shown, no visible page is dropped. `replace` already
  checks again for a save, a launch or a host change before it sends anything, so choosing the file checks only for what
  is open.
- Tests in `settings/transfer_tests.rs`, with the test platform holding the panel: switch to Recipes, then answer the
  panel: the question opens over Export & import, and after the import the page shows its result. The same from Settings
  search. With the unsaved-changes question open, answer the panel, then answer Discard: nothing is sent, no import
  question opens, and one notice with its accessible text is still posted. The same notice, and no import question, with
  a leftover list's inline Delete question open, which is still there afterwards, and with a dialog opened from an
  approval card over Settings.
- Rules: R-818J3 (changed here), R-97RYH, R-V4P1S, R-51X61, R-P7CB7, R-5YFKT, R-D49ES, R-4PAGG, R-EV4ZQ, R-8GH0R,
  R-895Y0, R-48FS7, R-M97AP, R-R6TZG, R-4F46F, R-2805S, R-T2QB1.
- Uncertain: showing a section must not leave focus in a field that is no longer drawn. Reuse what a click in the
  sidebar does.

### PR 7: import waits until this machine is known

`crates/farhelm-helm/src/store/config_bundle.rs`, `crates/farhelm-helm/src/config_routes.rs`,
`crates/farhelm-proto/src/gui_api/config_bundle.rs`, `crates/gui/farhelm-gui/src/settings/transfer.rs`.

- `destination_blockers` adds a new `ConfigImportBlocker` variant when `local_host` has no identity. Inspection, the
  early refusal and the import's own transaction all call it, so the check is made again at the moment of the import.
- In `config_routes.rs`, one small function adds the same blocker when this machine's row has a recorded identity and
  `HostManager::state_for_registry_row` says that it is in the identity-mismatch or duplicate state. Call it in
  `live_blockers` and for `extra_blockers` in `import_bundle`, the early refusals included: they name every blocker that
  an inspection would (R-DRTZS). The two checks never both fire.
- In the GUI, `blocks_answer` withholds the confirming answer for it. `blocker_line` says, for example, "This machine's
  own host isn't connected to this Farhelm. Cancel, open Hosts and do what this machine's entry says there, such as Take
  over. Then import again." Naming only Take over would not help when the entry is a duplicate or unreachable. The line
  under the blockers says "delete these first" today; reword it so that it fits every blocker. `describe` in
  `config_routes.rs` gets matching words.
- Correct the comments this makes untrue: on `collides_with`, `imported_template`, `destination_blockers`,
  `live_blockers`, `ConfigImportBlocker`, `blocks_answer` and above `confirm_enabled` in `ask`.
- `apply_contents` now always has an identity. Remove `UNIDENTIFIED_LOCAL_HOST` and the optional identity in
  `imported_template`, and treat a missing identity there as an error. A template that an earlier import stored with
  that placeholder stays inapplicable until it is edited, as today.
- Tests: in the store, inspection names the blocker and the import refuses and changes nothing, with a bundle whose SSH
  host has grants; once the identity is recorded, the same bundle imports and that host arrives without its trust. This
  replaces `local_templates_bind_to_an_unmatchable_host_before_this_machine_has_an_identity`. Give the destination in
  `an_unset_remote_update_choice_keeps_the_destinations_saved_one` an identity. In the routes, with this machine's host
  in identity-mismatch and a bundle entry with the reported identity, inspection names the blocker once and the import
  answers 409 and changes nothing. With an identity recorded and this machine's host merely unreachable, no such blocker
  appears and the import runs. In the GUI, the answer is withheld and the line is shown.
- The scripted hosts in `config_routes_tests.rs` report no identity by default, so the tests that import need a local
  host with one, and have to wait until it is recorded. Change the shared fixture, not the harness default. The tests
  that inspect on a helm without an identity can stay: inspection still answers.
- Rules: R-YQD2C, R-CC2S1, R-818J3, R-N5PTQ (changed here), R-JWFRY, R-K156Q, R-T95MM, R-TV26A, R-X423Y, R-DRTZS,
  R-NEN0F, R-SKZ9H, R-RH35H, R-0GZCQ.
- The docs page for Settings lists what refuses an import. Leave a note for its next refresh in `website/docs-notes.d/`;
  this plan doesn't edit the page.
- Not built: reading the identity from a refused connection, or a Take over button in the import question.

### PR 8: a file panel that outlives its page says so

`crates/gui/farhelm-gui/src/settings/transfer.rs`, `crates/gui/farhelm-gui/src/notices.rs`,
`crates/gui/farhelm-gui/src/main_view.rs`.

- `Transfer::export` and `Transfer::import` hand the wait for their panel to an app-wide owner, a GPUI global in
  `transfer.rs` that keeps the pending waits and drops finished ones when it adds another. There can be several, since
  Settings can be reopened while an old panel is still up. The operation store can't own it, because a reset retires
  that store, and detaching a task is banned (R-4K6V3).
- When the panel answers and the page exists, everything goes on as today, and the export or inspection itself runs in
  the page's own task. When the page has gone, a chosen path or a panel error posts the notice, and a cancel does
  nothing.
- Add two cases to PR 6's `Notice` variant, with words that are true for a panel error too, for example "Nothing was
  exported, because Settings closed before the save window was answered. To try again, go to Settings → Export &
  import." and the same for an import and the file window.
- Correct the module docs of `transfer.rs`, which say that closing drops the panel's answer and that a late outcome is
  reported nowhere.
- This is no notice that lets someone leave before a helm round trip ends (R-V4FJX): nothing was sent, and it reports
  the answer to a system panel.
- Tests in `settings/transfer_tests.rs`, with the panel held, for the export and the import: close Settings, answer with
  a path: nothing is sent and one notice is posted, with its words in the accessibility tree. Answer with a cancel: no
  notice. Reset the connection instead of closing: the same notice. Reopen Settings first: the old panel's answer still
  posts the notice and leaves the new page idle.
- Manifests: add `R-5YFKT` to `implements_rules` in `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (it claims
  `notices.rs`) and `crates/gui/farhelm-gui/CONTRACT.md` (it claims `main_view.rs`), and R-818J3 likewise in PR 6.
- Rules: R-YBFYG, R-5YFKT, R-6HJWY, R-PFA82 (changed here), R-97RYH, R-48FS7, R-M97AP, R-4K6V3, R-F8C4B, R-EYM56,
  R-2N7QS, R-KD04V, R-9BKQW, R-R6TZG, R-V4FJX.
- Uncertain: that macOS leaves a panel usable after Settings closes was inferred from the code, not seen. The change is
  right either way.

## PR stack

| # | Bookmark            | Findings                                                                                | Rough size | Rule files                                                                                                                                                                          |
| - | ------------------- | --------------------------------------------------------------------------------------- | ---------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1 | `transfer-errors`   | `lost-transfer-error-shows-loopback-url`, `trailing-config-export-wrong-read-error-msg` | 85         | none                                                                                                                                                                                |
| 2 | `export-copy`       | `export-vacuum-spills-to-shared-temp-dir`, `config-schema-check-folds-unicode-spaces`   | 30         | none                                                                                                                                                                                |
| 3 | `quit-export`       | `quit-leaves-partial-credential-export`                                                 | 80         | `crates/farhelm-helm-client/CONTRACT.md`, `crates/farhelm-desktop/INTERNALS.md`                                                                                                     |
| 4 | `export-frame`      | `trailing-transfer-export-frame-not-cleared`                                            | 35         | none                                                                                                                                                                                |
| 5 | `refusal-in-view`   | `import-refusal-reason-below-fold`                                                      | 50         | none                                                                                                                                                                                |
| 6 | `import-page`       | `trailing-config-import-modeless-open-panel`                                            | 120        | `CONTRACT/settings-and-preferences.md`; manifests of `layers` and `farhelm-gui`                                                                                                     |
| 7 | `import-identity`   | `import-before-takeover-keeps-remote-entry-trust`                                       | 120        | `CONTRACT/durability-and-upgrades.md`, `CONTRACT/settings-and-preferences.md`, `CONTRACT/templates.md`, `crates/farhelm-helm/src/store/CONTRACT.md`                                 |
| 8 | `late-panel-notice` | `export-panel-outlives-settings-silently`                                               | 110        | `CONTRACT/settings-and-preferences.md`, `crates/gui/farhelm-gui/src/settings/INTERNALS.md`, `crates/gui/farhelm-gui/src/store/CONTRACT.md`; manifests of `layers` and `farhelm-gui` |

## Dependencies

None.

`owned-elsewhere-blocks-desktop-startup.md` belongs to another plan. Its fix lets the app open while another Farhelm
manages this computer, which is what makes the state behind PR 7 reachable. PR 7 is safe and useful before that fix, so
this plan does not wait for it. The other plan has to land after this one.

Shared text, where whichever lands second keeps the other's words and adds its own:

- `replaced-key-keeps-sandboxes` adds an unanswered Tensorlake key question to R-818J3.
- `folders-stay-with-their-machine` changes other sentences of R-N5PTQ.
- `files-arrive-whole` changes `TransferError` and `upload_outcome`.
- `files-arrive-whole`, `tab-closes-ask-and-report`, `bulk-actions-cover-what-you-see`, `keep-dictated-speech` and
  `launch-answers-tell-the-truth` each add a `Notice` variant.
- `warnings-name-the-loss` changes the import question's banner, and `always-ask-before-hidden-loss` adds to
  `settings/transfer_tests.rs`.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/config-transfer-is-safe`: after claiming the plan, find its directory with
`cargo xtask records path plan/config-transfer-is-safe`, then invoke the `agent-resumeable` skill with that file's
absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
version-control state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/config-transfer-is-safe/<nn>-<short-name>`. Never mark
a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking a
correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

NOTE: This plan has the maintainer's exception (2026-12-24) to that file's one PR per outcome. Up to about five small
fixes, each about 40 lines or fewer with its tests, share one PR when they change the same code, and the PR's
description lists the findings it settles. A larger fix keeps its own PR, and so does every fix that changes a rule
about security or approvals. A fix and its rule text are never split across PRs. The PR stack above already applies
this; regroup only when the code turns out to call for it, within the same limits, and log why.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-config-transfer-is-safe-watchdog.json` in the parent directory of the executing checkout, never in the
record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch directory,
and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run its `check`
before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-0GZCQ, R-EKDXV: every failure surfaces a concrete, actionable error, and nothing retries a failed transfer.
- R-97RYH: an action the user started is never lost silently, a file chosen for an import included.
- R-R6TZG: the new notices and the moved refusal reason reach assistive technology.
- R-07RYQ: reasons, paths and names reach the screen only as host text.
- R-039HR: a path that is not valid UTF-8 is refused before anything is sent.
- R-632BV: an upload's failure says "not published" or "unknown" as before.
- R-GTD84, R-2CQ24, R-XQSR9: exports stay private, bundles are untrusted, and refusals don't repeat stored values.
- R-JVDBW: bundle copies stay in private directories beside the database, with no start-up sweep.
- R-YDKKK, R-3F6RH, R-7J8AC, R-W79B6: what an export holds doesn't change, and no stored data is lost.
- R-94924: a template with an inapplicable host is refused and applies nothing.
- R-NVVVC, R-7NVTN, R-CH45P: leftovers are cleaned up on quit; no sweep and no lock between processes.
- R-WP6AH, R-W5BYY: Quit stays prompt and waits for no transfer.
- R-PYF94: the helm client and the desktop binary deny `unwrap` and `expect`.
- R-DT3YT, R-TS3VJ: an action uses the choices of a frame that was shown.
- R-45WFZ, R-GYPW2, R-HJR7J, R-VMEW7, R-PT006: a refused question stays open, shows its reason, and re-arms its answers
  only once the reason is on screen.
- R-GN61V, R-73S9R, R-4QMTF, R-W4PPP, R-A06TZ: the question's text and its refusal can be scrolled from the keyboard,
  and the answers stay in view.
- R-D49ES, R-4PAGG: an import always asks, for exactly the inspected file, and starts on Cancel.
- R-V4P1S, R-51X61, R-P7CB7, R-8E0C9: no question opens once the user has moved on.
- R-2805S, R-56SP9, R-T2QB1, R-4F46F: the import closes or covers no question that it did not open, inline ones
  included.
- R-EV4ZQ, R-8GH0R, R-895Y0: going back to Export & import keeps other pages' drafts and leaves focus on a drawn
  control.
- R-NR1D5, R-4EZSC, R-FCTN5, R-NS0X3: closing Settings waits for an export or inspection, not for a panel, and reveals a
  refusal.
- R-0762X: import and launch refuse each other.
- R-TV26A, R-X423Y: the configuration routes keep their statuses and shared shapes; the bundle's layout doesn't change.
- R-DRTZS, R-7D4YH: the import's lock order and full sync stay, and an early refusal names every blocker.
- R-1Z8ZE, R-SFYZQ: counts cover what an import installs, and this machine keeps its own grants.
- R-JWFRY, R-K156Q, R-T95MM, R-NEN0F, R-SKZ9H, R-QPEP8: two entries never share a machine, a changed identity is never
  adopted silently, and Take over stays an explicit action.
- R-RH35H: helm and window are the same build, so the new blocker needs no compatibility handling.
- R-48FS7, R-M97AP, R-PNXHJ: the notice center posts the notice, in an existing style, without moving focus.
- R-4K6V3, R-F8C4B: no task is detached, and R-YBFYG names its exception to the owner map.
- R-V4FJX, R-32JTB: no notice lets someone leave Settings before a helm round trip settles.
- R-EYM56, R-2N7QS, R-KD04V, R-SWM7Z, R-J76YW: an export already in flight at a reset stays covered by the generic
  notice.
- R-9BKQW: the messages with a button that opens a setting stay the listed ones.

### Must change

- **R-BX66A**, `crates/farhelm-helm-client/CONTRACT.md`, PR 3. Concerns a file that may hold credentials. Follows from
  the outcome ("remove it on the quit path, as downloads do. No start-up sweep"). `enforced_by` gains the new test.
  - Current summary:

    > Configuration export, inspection and import are plain-HTTP transfers that refuse a path that is not valid UTF-8;
    > an export is written privately and atomically (mode 0600, removed on error) and a cut-short body is never
    > published.

  - Proposed summary:

    > Configuration export, inspection and import are plain-HTTP transfers that refuse a path that is not valid UTF-8;
    > an export is written privately and atomically (mode 0600; its temporary file is removed on error and when the app
    > quits) and a cut-short body is never published.

  - Current detail, the words that change: "on any failure removes it and leaves the destination as it was."
  - Proposed detail, in full:

    > A configuration bundle is bulk data (up to 64 MiB), so its three transfers (`Transfers::export_config`,
    > `Transfers::inspect_config_import`, `Transfers::import_config`) are plain HTTP to the helm's `/api/config/*`
    > routes like the other transfers, never the UI channel (R-NBRS5). A local path that is not valid UTF-8 is refused
    > before anything is read, written or sent (R-039HR).
    >
    > An export's bytes come through this process and are written to the path the user picked, because the bundle may
    > hold credentials unencrypted (R-GTD84): the client writes them to a new mode-0600 file beside the destination,
    > syncs it and renames it over the destination, and on any failure removes it and leaves the destination as it was.
    > Quitting the desktop app runs no destructors, so its quit path removes the temporary file of an export still being
    > written and lets no new one start (R-NVVVC). A crash or a force-quit can still leave one behind; no start-up sweep
    > looks for it (R-7NVTN). A body that ends early, an answer over 64 MiB or a refusal writes nothing.
    >
    > Inspection and import stream the chosen file with its size declared, refusing a file over 64 MiB before sending,
    > so an import abandoned before its body went out whole is never applied. The import sends back the digest its
    > inspection reported, with the user's version consent (R-D49ES).
- **R-BC6W2**, `crates/farhelm-desktop/INTERNALS.md`, PR 3. Follows from the same outcome; its meaning for downloads
  stays.
  - The summary stays.
  - Current detail, the words that change: "The quit handler removes only this process's own staging directories
    (`crates/farhelm-helm/src/downloads.rs`)."
  - Proposed detail, in full:

    > An instance of R-7NVTN (crash and force-quit leftovers stay uncovered by default). For downloads, the quit handler
    > removes only this process's own staging directories (`crates/farhelm-helm/src/downloads.rs`); it also removes the
    > temporary file of a configuration export still being written (R-BX66A).
    >
    > Accepted: the process that is quitting knows exactly which directories are its own, while a sweep at a later start
    > would have to tell a live owner's directories from abandoned ones, including those older builds wrote. Leaving
    > these leftovers is the default the maintainer confirmed on 2026-10-20.
- **R-818J3**, `CONTRACT/settings-and-preferences.md`, PRs 6 and 7. Follows from the outcomes. PR 6 carries the words
  about something open over Settings and about showing the page, and keeps today's words about a blocker only a deletion
  clears. PR 7 replaces those with the words about two kinds of blocker. `enforced_by` gains the new tests of each. The
  text below is the one after PR 7.
  - Current summary:

    > An import is refused while a Settings save, Test, Clear or Delete a close waits for, a leftover list's Delete
    > question or Delete, a launch or a host-registry change is in flight, a launch is refused while an import is out, a
    > path that is not valid UTF-8 is refused before sending, and a blocker only a deletion clears withholds the
    > confirming answer.

  - Proposed summary:

    > An import is refused while a Settings save, Test, Clear or Delete a close waits for, a leftover list's Delete
    > question or Delete, a launch or a host-registry change is in flight, or, once its file is chosen, while a
    > question, dialog or menu is open over Settings; a launch is refused while an import is out. Choosing the file
    > otherwise shows Export & import again. A path that is not valid UTF-8 is refused before sending, and a blocker
    > that needs a deletion, or this machine's own host never having connected to this Farhelm or being known to report
    > a different identity (R-CC2S1), withholds the confirming answer.

  - Current detail, the words that change: "(R-2805S, R-56SP9)."; "A blocker only a deletion clears (a sandbox, a
    container, a recipe's built images or unfinished work) withholds the confirming answer, since the open question
    leaves no way to delete it (R-D49ES)."
  - Proposed detail, in full:

    > **Import configuration…** and the question's confirming answer refuse, with the reason, while a Settings save,
    > Test, Clear or Delete that a close of Settings waits for (R-NR1D5), a launch or a host-registry change is in
    > flight (R-0762X); while an import is out, the launcher refuses a launch in turn. An inline Delete question open in
    > the Containers or Tensorlake leftover list, or a Delete it started that is still out, refuses them too, since the
    > import drops those pages and would dismiss the question unanswered (R-2805S, R-56SP9). Settings can stay usable
    > behind the Open panel. If a question, dialog or menu is open over Settings when the file is chosen, such as the
    > question about unsaved changes, or a leftover list has an inline Delete question open or a Delete still out,
    > nothing is imported and a notice says so, since a line on the page could be out of view or go with Settings.
    > Otherwise choosing the file shows Export & import again, so the question opens over that page and its outcome is
    > in view. A file or destination path that is not valid UTF-8 is refused before sending. If the user moves on during
    > the inspection, no question opens and the page says so (R-51X61). A recipe build or Delete does not refuse the
    > press; the helm's inspection names it as work to wait for (R-TV26A). Two kinds of blocker withhold the confirming
    > answer (R-D49ES). A sandbox, a container, or a recipe's built images or unfinished work has to be deleted, which
    > the open question leaves no way to do. This machine's own host never having connected to this Farhelm, or being
    > known to report a different identity (R-CC2S1), may need Take over or another step in Hosts. Just after the app
    > starts it can also clear by itself, but the open question does not see that, so the user chooses the file again.
- **R-YQD2C**, `crates/farhelm-helm/src/store/CONTRACT.md`, PR 7. Governs trust. Follows from the outcome, which names
  this rule ("refuse import with a clear message until Take over is settled"). In `enforced_by`, the new test replaces
  `local_templates_bind_to_an_unmatchable_host_before_this_machine_has_an_identity`.
  - Current summary:

    > An import replaces portable configuration, including validated ordinary SSH host outbound tunnels, in one
    > transaction, keeping this installation's identity, own host and its grants, and per-install state except tunnel
    > consent, which it resets; an imported SSH host matching this machine's identity arrives unpinned with its
    > permission grants, credential choices and outbound tunnels cleared; environment hosts, recipe artifacts or live
    > work block it (detail).

  - Proposed summary:

    > An import replaces portable configuration, including validated ordinary SSH host outbound tunnels, in one
    > transaction, keeping this installation's identity, own host and its grants, and per-install state except tunnel
    > consent, which it resets; an imported SSH host matching this machine's identity arrives unpinned with its
    > permission grants, credential choices and outbound tunnels cleared; environment hosts, recipe artifacts, live
    > work, or this machine's own identity not being recorded or being known to differ from what its supervisor reports
    > block it (detail).

  - Current detail, the words that change: "are bound to this machine's identity (or the fixed `unidentified-local-host`
    before it has one), and"; "when the caller reports live work, and as busy unless the SSH hosts it would delete are
    exactly those the caller locked; unused Podman probe claims do not block."
  - Proposed detail, in full:

    > One immediate transaction at FULL sync (R-7D4YH) replaces preferences other than the per-install ones R-YDKKK
    > lists (those keep this installation's values, except that tunnel consent is reset), every ordinary SSH host,
    > checkout settings and overrides, launch templates, custom agents, credentials, recipes, ntfy and Tensorlake
    > settings and recent GitHub repositories. This machine's own row keeps its ID, entry UUID, identity and permission
    > grants (they judged another install, R-SFYZQ) and takes the bundle's alias and appearance. An automatic remote
    > update choice the bundle leaves unset keeps the destination's (R-6V7AK). Replaced SSH hosts take their dependent
    > rows with them, and groups they empty are retired (R-C17C9). Imported SSH hosts get new entry UUIDs and keep their
    > identities, except one whose identity equals this machine's, which arrives without its identity and with all five
    > permission grants, its saved credential choices (NULL, R-KYHFQ), and its outbound tunnels (NULL, R-GRY51) cleared.
    > Host references move to the destination's IDs: checkout overrides follow their host, templates bound to the
    > exporting machine's own host are bound to this machine's identity, and a container place whose host did not travel
    > points at host 0, which no registry row ever has, so it stays inapplicable (R-RHA5A). Credentials get new
    > incarnations at revision 1; a bundle without credentials clears the destination's. Recipe state starts empty, the
    > checkout revision moves past the destination's, tunnel consent is reset, and the waiting-alert cache is updated in
    > the same database call.
    >
    > Imported ordinary SSH hosts that do not collide with this machine's identity take the bundle's validated tunnel
    > lists (R-GTD84); a colliding row installs none. A bundle with no installable SSH host tunnels clears the
    > destination's ordinary SSH host tunnels. The counts for inspection and import come from the lists that will
    > actually be installed, excluding any cleared on a colliding row (R-1Z8ZE).
    >
    > Import refuses while the destination has an environment host or a recipe whose state needs cleanup, when the
    > caller reports live work, and as busy unless the SSH hosts it would delete are exactly those the caller locked;
    > unused Podman probe claims do not block. It also refuses while this machine's own row has no recorded identity, or
    > while the helm knows that its supervisor reports a different one (R-NEN0F, R-K156Q), because an SSH host in the
    > bundle that is this same machine could then not be recognized and would keep its trust (R-CC2S1). Another Farhelm
    > version's bundle needs the user's explicit acceptance. The result names what the running helm must reconcile
    > (module docs).
- **R-CC2S1**, `CONTRACT/durability-and-upgrades.md`, PR 7. Governs trust. The product promise behind R-YQD2C; follows
  from the same outcome. `enforced_by` gains the new store and route tests.
  - Current summary:

    > Configuration export includes ordinary SSH host outbound tunnels only on separate opt-in (validation and
    > replacement in detail). Installation identity, app-local files and per-install preferences such as the pinned
    > microphone stay on this machine. Only same-version imports of the self-contained bundle are guaranteed. Other
    > versions warn bluntly of possible undefined behavior and allow forward migration on a temporary copy. Newer
    > schemas are refused untouched. Confirmed import replaces the portable configuration, keeping this machine's own
    > host identity, sessions, permission grants and any saved automatic remote-host update choice the file leaves unset
    > (detail).

  - Proposed summary:

    > Configuration export includes ordinary SSH host outbound tunnels only on separate opt-in (validation and
    > replacement in detail). Installation identity, app-local files and per-install preferences such as the pinned
    > microphone stay on this machine. Only same-version imports of the self-contained bundle are guaranteed. Other
    > versions warn bluntly of possible undefined behavior and allow forward migration on a temporary copy. Newer
    > schemas are refused untouched. Confirmed import replaces the portable configuration, keeping this machine's own
    > host identity, sessions, permission grants and any saved automatic remote-host update choice the file leaves unset
    > (detail). Import is refused until this machine's own host has connected to this Farhelm once, which takes Take
    > over first when another Farhelm manages it, and while Farhelm knows that this host's identity no longer matches
    > the recorded one.

  - Current detail, the words that change: "the import is refused and names what must go first."
  - Proposed detail, in full:

    > A configuration export is one file holding this helm's configuration: hosts, launch templates, custom agents,
    > checkout settings, recipes, shared preferences, alert settings, recent GitHub repositories and, when the user opts
    > in, saved credentials (without them the ntfy topic stays behind too, so alerts arrive turned off, and recipes and
    > SSH hosts keep their API endpoint base URLs but name no token). It leaves out what identifies this installation
    > (its registry namespace, its own host's identity), this installation's sessions, its launch, folder and
    > environment history, notices and announcements, its per-install preferences and everything the desktop app keeps
    > on its own machine (its window state, its device credential, its local settings files). The voice shortcut and
    > preamble travel with the shared preferences. The pinned microphone stays on this machine, and import keeps the
    > receiving machine's own choice.
    >
    > Ordinary SSH host outbound tunnels travel only if the user opts in separately in **Settings → Export & import**,
    > which explains what those hosts can reach once connected (R-GTD84). A confirmed import takes the file's validated
    > mappings with non-colliding SSH hosts (an imported SSH host whose identity matches this machine's loses its
    > outbound tunnels along with its identity, grants and saved credential choices, R-YQD2C). Importing a file that
    > installs no SSH host outbound tunnels, including an older file without the setting or one whose only tunnels
    > belonged to a colliding host, clears any ordinary SSH host outbound tunnels on this helm.
    >
    > Only an import into the same Farhelm version that exported the file is guaranteed to work. A file from another
    > version is refused unless the user accepts a blunt warning that importing it may result in undefined behavior; an
    > accepted older file is migrated forward with the ordinary schema migrations, on a temporary copy, never in place.
    > A file whose database schema is newer than this Farhelm's is refused without being changed or migrated, whatever
    > the user accepts.
    >
    > A confirmed import replaces the active helm configuration completely rather than merging: this machine's own host
    > keeps its identity, its sessions and its permission grants (a grant judged the installation that made it,
    > R-SFYZQ), an automatic remote-host update choice the file leaves unset keeps this machine's saved one (R-4VKET),
    > and every other ordinary SSH host is replaced by the file's (an imported SSH host whose identity matches this
    > machine's arrives without its identity, permission grants, saved credential choices or outbound tunnels, R-YQD2C).
    > While this machine holds an environment host or a recipe with built images or unfinished work, the import is
    > refused and names what must go first. It is also refused, and says so, until this machine's own host has connected
    > to this Farhelm once, and while Farhelm knows that this host's supervisor reports a different identity than the
    > recorded one. This machine's entry in Hosts says what it needs; when another Farhelm still manages this machine,
    > that is Take over (R-T95MM). Until then this Farhelm can't tell whether an SSH host in the file is this same
    > machine, and that host would keep its permission grants, saved credential choices and outbound tunnels. An
    > imported SSH host's supervisor still belongs to the machine that exported the file, so its row offers Take over
    > (R-QPEP8) before its sessions can be used here.
- **R-N5PTQ**, `CONTRACT/templates.md`, PR 7. Follows from the refusal: the case it describes can't occur anymore.
  - The summary stays.
  - Current detail, the words that change: "to this machine's (before it has an identity, an unmatchable one, R-YQD2C);"
  - Proposed detail, in full:

    > Exactly like the launcher's host default, so a retargeted registry row makes the host field inapplicable rather
    > than silently aiming at the successor. An environment target does not use the host field (R-82KPV). A confirmed
    > configuration import binds templates that named the exporting machine's own host to this machine's (R-YQD2C);
    > templates naming an imported SSH host keep its identity.
- **R-YBFYG**, `crates/gui/farhelm-gui/src/settings/INTERNALS.md`, PR 8. Follows from the outcome, which names this
  rule. `enforced_by` gains the new tests.
  - Current summary:

    > The Export & import page owns its panel, export and inspection tasks; the operation store runs the import on the
    > import key and owns its wait, so the key is freed when the request ends even if the page goes, and an import that
    > may have committed resets every other lazily made section.

  - Proposed summary:

    > The Export & import page owns its export and inspection tasks, but the waits for the Save and Open panels outlive
    > the page, so that a choice made after the page has gone does nothing and posts a notice; the operation store runs
    > the import on the import key and owns its wait, so the key is freed when the request ends even if the page goes,
    > and an import that may have committed resets every other lazily made section.

  - Current detail, the words that change: "owns the task of a pending panel, an export or an inspection, so closing
    Settings drops it; Settings cannot close"
  - Proposed detail, in full:

    > The page (`transfer.rs`) owns the task of an export or an inspection, so closing Settings drops it. It does not
    > own the wait for a Save or Open panel: the system can leave that panel on screen and usable after Settings closed
    > or the window reset, so an app-wide owner in `transfer.rs` holds that wait. This is an exception to R-6HJWY,
    > R-PFA82 and R-F8C4B: the wait is outside the UI session's operation store, which a reset retires, and it holds no
    > helm state. When the panel is answered and its page has gone, a chosen path or a panel error sends nothing and
    > posts a notice (R-5YFKT), and a cancel says nothing. Settings cannot close during the import itself, whose
    > question stays up until the helm answers. The import goes through the helm client's file transfers, not a helm
    > command, yet the operation store runs it (`Operations::run`) on `OpKey::config_import()` as `Work::ImportConfig`
    > for as long as it is out, which is what makes the launcher refuse a launch meanwhile (R-0762X). The store, not the
    > page, owns its waiting task, so the key is freed when the request ends even if the page goes first. An import that
    > succeeded, or whose answer leaves it unknown whether the helm committed it (a lost connection, a server error),
    > drops the dialog's lazily made sections with their drafts, failure lines and refused presses
    > (`SettingsDialog::configuration_replaced`) and closes the question; a refusal the helm gives before changing
    > anything keeps them and the question. What the bundle reports and every local path reach the screen only as host
    > text (R-07RYQ).
- **R-5YFKT**, `CONTRACT/settings-and-preferences.md`, PR 8. Follows from the same outcome: the notice is something a
  user sees, so the product part states it. `enforced_by` gains the new tests.
  - Current summary:

    > Settings → Export & import saves this helm's configuration to a file and replaces it from one, to move to another
    > machine. Credentials require an unencrypted opt-in and ordinary SSH host outbound tunnels a separate opt-in
    > (defaults, locking and warnings in detail). Only same-version imports are guaranteed, and an import whose outcome
    > is unknown is reported as one that may have replaced the configuration.

  - Proposed summary:

    > Settings → Export & import saves this helm's configuration to a file and replaces it from one, to move to another
    > machine. Credentials require an unencrypted opt-in and ordinary SSH host outbound tunnels a separate opt-in
    > (defaults, locking and warnings in detail). Only same-version imports are guaranteed, and an import whose outcome
    > is unknown is reported as one that may have replaced the configuration. A destination or file chosen after
    > Settings has gone exports or imports nothing, and a notice says so.

  - Current detail, the words that change: "to delete it after the move. The page warns"
  - Proposed detail, in full:

    > **Export configuration…** saves the file R-CC2S1 describes through the Save panel. Saved credentials go in only
    > when **Include credentials (unencrypted)** is checked; it starts unchecked each time Settings opens, and while
    > checked a danger banner says the file is not encrypted, what it holds, and to delete it after the move. If
    > Settings closes or the window resets while the Save or Open panel is open, choosing a destination or a file there
    > exports or imports nothing and a notice says so; cancelling the panel says nothing. The page warns that only
    > same-version imports are guaranteed.
    >
    > Beside the credentials choice, **Include SSH host outbound tunnels** starts unchecked each time Settings opens.
    > Explain that once the imported SSH hosts connect, they can reach those local services on the new machine. The
    > explanation is accessible (R-R6TZG) and Settings search finds the option (R-JTDBW). Export uses both choices as
    > shown when clicked (R-DT3YT), and both opt-in checkboxes are disabled while a Save or Open panel, an export, an
    > inspection, or an import is active on the page.
    >
    > **Import configuration…** has the helm inspect a file from the Open panel and asks first (R-D49ES), starting on
    > Cancel (R-4PAGG). Its confirming answer is **Replace configuration**, or, when another version wrote the file,
    > **Import anyway** under a blunt warning. A confirmed import replaces the configuration as R-CC2S1 says (blockers
    > and Take over included) and resets desktop localhost tunnel consent, closing those tunnels (R-Z0J91). Once an
    > import may have replaced it, the question closes and other pages read it again, dropping the drafts it named; when
    > the helm's answer leaves it unknown whether the import committed (a lost connection, a server error), the page
    > says the configuration may have been replaced, never that nothing was imported.
    >
    > Why: moving to a new laptop otherwise means redoing every host, template, recipe and agent by hand.
- **R-6HJWY**, `crates/gui/farhelm-gui/src/store/CONTRACT.md`, PR 8. Follows from the same outcome, which asks for the
  notice after a connection reset too.
  - Current summary:

    > Task handles are stored under the operation that owns them, not held by views or detached.

  - Proposed summary:

    > Task handles are stored under the operation that owns them, not held by views or detached, except that an app-wide
    > owner holds the wait for Settings → Export & import's Save or Open panel (R-YBFYG).

  - Current detail, the words that change: "under the key of what the work acts on."
  - Proposed detail, in full:

    > The handle sits in the operation store, under the key of what the work acts on. The wait for the Save or Open
    > panel of Settings → Export & import sits with an app-wide owner instead (R-YBFYG).
- **R-PFA82**, `crates/gui/farhelm-gui/src/store/CONTRACT.md`, PR 8. Follows in the same way.
  - Current summary:

    > A reset drops the UI's async owners, not just data: transient stores and their tasks, subscriptions and callbacks
    > live under one UI-session owner, which is dropped, its queued callbacks rejected, before the new snapshot.

  - Proposed summary:

    > A reset drops the UI's async owners, not just data: transient stores and their tasks, subscriptions and callbacks
    > live under one UI-session owner, which is dropped, its queued callbacks rejected, before the new snapshot, except
    > the wait for Settings → Export & import's Save or Open panel (R-YBFYG).

  - Current detail, the words that change: "detects the break."
  - Proposed detail, in full:

    > The UI-session owner is `crates/gui/farhelm-gui/src/session.rs`; the UI channel's watchdog in
    > `crates/farhelm-helm-client` detects the break. The wait for the Save or Open panel of Settings → Export & import
    > survives a reset, because the system can leave that panel usable. After a reset it can only post a notice
    > (R-YBFYG).

History, each in the PR that changes the rule, with the outcome as its source:

- `spec-lore/crates/farhelm-helm-client/HISTORY.md` (R-BX66A): quitting removes the temporary file of an export being
  written, since it may hold credentials in the clear. The maintainer chose the quit path and no start-up sweep.
- `spec-lore/HISTORY.md` (R-818J3): an import whose file is chosen while something else is open over Settings asks
  nothing and says so in a notice; choosing the file otherwise brings Export & import back, because remaking the visible
  page would leave the result out of view.
- `spec-lore/crates/farhelm-helm/src/store/HISTORY.md` (R-YQD2C) and `spec-lore/HISTORY.md` (R-CC2S1, R-N5PTQ, R-818J3):
  an import is refused while this machine's identity is unknown or out of date, which also withholds the confirming
  answer, so templates are no longer bound to a placeholder; ones that an earlier build stored with
  `unidentified-local-host` stay inapplicable until edited.
- `spec-lore/crates/gui/farhelm-gui/src/settings/HISTORY.md` (R-YBFYG, with R-6HJWY and R-PFA82) and
  `spec-lore/HISTORY.md` (R-5YFKT): the maintainer decided that whatever was dropped is reported, so the panel waits
  outlive the page and the UI session.

### Concerns

- R-3BX7G (supervisor wire): no. No supervisor message changes.
- R-6D400 (terminal and agent host wire): no.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): no format or meaning changes. An older or newer build reads the same database and the same
  bundle. A template that an earlier import stored with the placeholder identity stays as it is.
- R-QMPWJ (running sessions): no.
- R-C5698 (installer and updater layout): no.
- Older or newer component: `ConfigImportBlocker` gains a variant in the reply of the embedded helm to its own app's
  window. Both are always the same build (R-RH35H), so no other version reads it. The exported file does not change.
- Surviving a restart: no. The waits for panels and the list of temporary files live in memory only.
- Installer, updater, Mac bundle: no.
- CLI surface or agent terminal: no.
- Outbound connection, credential flow, trust decision or destructive action: yes. PR 7 changes when an import, which
  replaces the configuration and clears trust for this machine's own entry, may run. Contracts: R-YQD2C, R-CC2S1,
  R-GTD84, R-D49ES. It only refuses more. PRs 2 and 3 shorten how long secrets lie in temporary files (R-BX66A,
  R-JVDBW). Nothing connects anywhere new.
- Per-harness or per-provider branch: no.

### Approved sentences in full

The entries above give these as edits. Once the named PR is in, the sentence reads as here, which is what the maintainer
approved. Where another plan has changed the same sentence on `main` first, keep its change and make only this plan's.

- **R-BX66A**, PR 3: "Configuration export, inspection and import are plain-HTTP transfers that refuse a path that is
  not valid UTF-8; an export is written privately and atomically (mode 0600; its temporary file is removed on error and
  when the app quits) and a cut-short body is never published."
- **R-BX66A**, PR 3: "Quitting the desktop app runs no destructors, so its quit path removes the temporary file of an
  export still being written and lets no new one start (R-NVVVC)."
- **R-BX66A**, PR 3: "A crash or a force-quit can still leave one behind; no start-up sweep looks for it (R-7NVTN)."
- **R-YQD2C**, PR 7: "An import replaces portable configuration, including validated ordinary SSH host outbound tunnels,
  in one transaction, keeping this installation's identity, own host and its grants, and per-install state except tunnel
  consent, which it resets; an imported SSH host matching this machine's identity arrives unpinned with its permission
  grants, credential choices and outbound tunnels cleared; environment hosts, recipe artifacts, live work, or this
  machine's own identity not being recorded or being known to differ from what its supervisor reports block it
  (detail)."
- **R-YQD2C**, PR 7: "Host references move to the destination's IDs: checkout overrides follow their host, templates
  bound to the exporting machine's own host are bound to this machine's identity, and a container place whose host did
  not travel points at host 0, which no registry row ever has, so it stays inapplicable (R-RHA5A)."
- **R-YQD2C**, PR 7: "It also refuses while this machine's own row has no recorded identity, or while the helm knows
  that its supervisor reports a different one (R-NEN0F, R-K156Q), because an SSH host in the bundle that is this same
  machine could then not be recognized and would keep its trust (R-CC2S1)."
- **R-CC2S1**, PR 7: "Import is refused until this machine's own host has connected to this Farhelm once, which takes
  Take over first when another Farhelm manages it, and while Farhelm knows that this host's identity no longer matches
  the recorded one."
- **R-CC2S1**, PR 7: "It is also refused, and says so, until this machine's own host has connected to this Farhelm once,
  and while Farhelm knows that this host's supervisor reports a different identity than the recorded one."
- **R-CC2S1**, PR 7: "This machine's entry in Hosts says what it needs; when another Farhelm still manages this machine,
  that is Take over (R-T95MM)."
- **R-CC2S1**, PR 7: "Until then this Farhelm can't tell whether an SSH host in the file is this same machine, and that
  host would keep its permission grants, saved credential choices and outbound tunnels."
- **R-5YFKT**, PR 8: "A destination or file chosen after Settings has gone exports or imports nothing, and a notice says
  so."
- **R-5YFKT**, PR 8: "If Settings closes or the window resets while the Save or Open panel is open, choosing a
  destination or a file there exports or imports nothing and a notice says so; cancelling the panel says nothing."

## Release note

No release note needed.
