# Fifteen GPUI screenshot-batch scenes in screenshot-scenes.json still wait on pre-#5669 strings

Reviewed commit: 6add9ae0fa3031f713300ec3e064f2615a818e5d

## TLDR

Running the GPUI screenshot capture suite (`scripts/gui-screenshot-batch.py`) times out or turns `--gone`
synchronization waits into no-ops across 15 scenes in `docs/gpui/screenshot-scenes.json` (launcher/templates, containers
settings, session list/sort menus, Add host, host menu, host settings, and host remove/uninstall) because those scenes
still match UI copy rewritten in `#5669`.

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Four launcher/template scenes in docs/gpui/screenshot-scenes.json wait on pre-#5669 strings removed by this group

Reviewer record `copy-launcher-and-templates/l11` (finding, log line 26); location:
`docs/gpui/screenshot-scenes.json:1118`.

- Reviewed commit: `6add9ae0fa3031f713300ec3e064f2615a818e5d` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: other (maintainer screenshot verification tooling; no shipped product impact)
- Confidence: confirmed
- `proposed_drop`: none
- `possible_cover`: none

Commit 6add9ae0fa3031f713300ec3e064f2615a818e5d rewrote UI strings in templates/save_panel.rs, templates/dispatch.rs,
and launcher/draft.rs without updating the four app scenes in docs/gpui/screenshot-scenes.json that wait on them:

1. `app-save-as-template-panel` (docs/gpui/screenshot-scenes.json:1118):
   `["wait", "--text", "Choose which parts of this setup the template keeps"]` — rewritten in
   crates/gui/farhelm-gui/src/templates/save_panel.rs:430-434 to "Choose what to include in this template" (wait will
   time out).
2. `app-launcher-sequence-pill` (docs/gpui/screenshot-scenes.json:1140):
   `["wait", "--gone", "Choose which parts of this setup the template keeps"]` — same removed string, so `--gone` passes
   immediately without waiting for Save as template to dismiss.
3. `app-quick-launch-banner` (docs/gpui/screenshot-scenes.json:1194): `["wait", "--text", "needs more choices"]` —
   rewritten in crates/gui/farhelm-gui/src/templates/dispatch.rs:385 to " needs a few more settings before it can
   launch. Fill them in above." (wait will time out).
4. `app-launcher-escalation-banner` (docs/gpui/screenshot-scenes.json:1831): `["wait", "--text", "Permission changed"]`
   — rewritten in crates/gui/farhelm-gui/src/launcher/draft.rs:362 to "Permissions changed: {} → {} ({} doesn't support
   {})." (plural "Permissions"; "Permission changed" is no longer a substring, so wait will time out). Verify by
   comparing docs/gpui/screenshot-scenes.json lines 1118, 1140, 1194, and 1831 against save_panel.rs:430-434,
   dispatch.rs:385, and draft.rs:362. Fix by updating those four wait strings in docs/gpui/screenshot-scenes.json to
   match the new copy (or waiting on stable element IDs such as `id:save-template-choices-heading`,
   `id:launcher-banner`, `id:launcher-escalation-banner`).

### app-settings-containers screenshot scene waits --gone on pre-#5669 loading strings, turning both waits into no-ops

Reviewer record `copy-settings-and-chrome/f8` (finding, log line 15); location: `docs/gpui/screenshot-scenes.json:2238`.

- Reviewed commit: `6add9ae0fa3031f713300ec3e064f2615a818e5d` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: other
- Confidence: confirmed
- `proposed_drop`: none
- `possible_cover`: none

Commit `6add9ae0fa3031f713300ec3e064f2615a818e5d` renamed both loading indicators in
`crates/gui/farhelm-gui/src/settings/containers.rs`:

- Line 507: `"Reading container hosts…"` -> `"Loading container hosts…"`
- Line 531: `"Reading container leftovers…"` -> `"Checking for other containers…"`

However, `docs/gpui/screenshot-scenes.json:2238-2239` (`app-settings-containers`) was not updated and still contains:

```json
["wait", "--gone", "Reading container hosts…"],
["wait", "--gone", "Reading container leftovers…"],
```

Because `wait --gone` passes immediately whenever the named text is not present, both waits are now no-ops while
`"Loading container hosts…"` and `"Checking for other containers…"` are still displayed.

(Other Settings, help, feedback, and sidebar-header scenes in `docs/gpui/screenshot-scenes.json` were checked: all other
waits matching strings in this group still match shipped copy, except `app-settings-terminal` at line 2263 waiting on
`"Clicking a web link in a terminal"`, which was already stale since `#4437`, prior to the pinned range.)

How to verify: Compare `docs/gpui/screenshot-scenes.json:2229-2242` with
`crates/gui/farhelm-gui/src/settings/containers.rs:507,531` at `9236782a9d43bff28bef935e336314d2cd6887aa`.

Fix: Update `docs/gpui/screenshot-scenes.json:2238-2239` to wait `--gone` on `"Loading container hosts…"` and
`"Checking for other containers…"` (or on element IDs `id:containers-hosts-reading` and
`id:containers-leftovers-reading` so future copy changes cannot break the waits).

### Four session-list scenes in docs/gpui/screenshot-scenes.json still wait on pre-#5669 menu/sort strings and will time out

Reviewer record `copy-sessions-terminal-and-smoke/f7` (finding, log line 11); location:
`docs/gpui/screenshot-scenes.json:132`.

- Reviewed commit: `6add9ae0fa3031f713300ec3e064f2615a818e5d` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: other (broken maintainer screenshot-batch tooling; no shipped product impact).
- Confidence: confirmed.
- `proposed_drop`: none
- `possible_cover`: none (complements sibling groups' `docs/gpui/screenshot-scenes.json` findings on other scenes)

Commit `6add9ae0fa3031f713300ec3e064f2615a818e5d` rewrote two strings that `docs/gpui/screenshot-scenes.json` uses as
`wait --text` / `wait --gone` oracles, and commit `c976a7f447aee34177e7123e175afbf5e33d479a` (#5674) updated
`scripts/gui-e2e-smoke.py` for both strings but left `docs/gpui/screenshot-scenes.json` untouched:

1. `crates/gui/farhelm-gui/src/session_list/menu.rs:1196-1197` changed the row menu Delete description from
   `"Removes the session and its state"` to `"Remove this session"`, breaking:
   - `app-session-row-menu` (`docs/gpui/screenshot-scenes.json:130-133`:
     `["wait", "--text", "Removes the session and its state"]`)
   - `app-row-delete-confirmation` (`docs/gpui/screenshot-scenes.json:147-160`:
     `["wait", "--gone", "Removes the session and its state"]` and
     `["wait", "--text", "Removes the session and its state"]`)
2. `crates/gui/farhelm-gui/src/session_list/order.rs:91` (`MENU_SUMMARY`) changed the sort menu header summary from
   `"Order and density, shared by every client"` to `"Order and density (synced across windows)"`, breaking:
   - `app-sort-menu` (`docs/gpui/screenshot-scenes.json:359-362`:
     `["wait", "--text", "Order and density, shared by every client"]`)
   - `app-session-list-compact` (`docs/gpui/screenshot-scenes.json:380-392`:
     `["wait", "--text", "Order and density, shared by every client"]` and
     `["wait", "--gone", "Order and density, shared by every client"]`) Note: sibling groups logged separate broken
     scenes in the same file (`copy-launcher-and-templates/l11`, `copy-hosts-approvals-and-goldens/f6`,
     `host-settings-sidebar/f2`); these four scenes are specifically broken by the session-list rewrites in this group.

- Verification: Read `docs/gpui/screenshot-scenes.json:115-175,345-405`,
  `crates/gui/farhelm-gui/src/session_list/menu.rs:1193-1198`, `crates/gui/farhelm-gui/src/session_list/order.rs:84-92`,
  and confirmed via `git grep` that neither old string appears in GUI production code.
- Fix: Update lines 132, 149, 158 to `"Remove this session"` and lines 361, 382, 391 to
  `"Order and density (synced across windows)"` in `docs/gpui/screenshot-scenes.json`.

### Screenshot batch scenes for Add host and Host menu still wait on pre-#5669 strings rewritten in hosts/add.rs and hosts/menu.rs

Reviewer record `copy-hosts-approvals-and-goldens/f6` (finding, log line 13); location:
`docs/gpui/screenshot-scenes.json:1473`.

- Reviewed commit: `9236782a9d43bff28bef935e336314d2cd6887aa`
- Suggested bucket: other (maintainer screenshot-batch tooling breakage; no end-user product impact).
- Confidence: confirmed
- `proposed_drop`: none
- `possible_cover`: Related to host-settings-sidebar f2 (same file docs/gpui/screenshot-scenes.json, different scenes
  broken by hosts/add.rs and hosts/menu.rs in #5669); commissioner may consolidate into one queue item for stale
  pre-#5669 screenshot-scenes.json waits.

Commit `6add9ae0fa3031f713300ec3e064f2615a818e5d` (`#5669`) changed two UI strings in this group that
`docs/gpui/screenshot-scenes.json` (executed by `scripts/gui-screenshot-batch.py`) still waits for verbatim:

1. `crates/gui/farhelm-gui/src/hosts/add.rs:1586` changed the SSH Add host subtitle from
   `"An SSH destination this helm can reach"` to `"Connect to a machine reachable over SSH"`, leaving stale waits in:
   - `docs/gpui/screenshot-scenes.json:1473` (`app-host-add-tensorlake-no-key`:
     `["wait", "--text", "An SSH destination this helm can reach"]`)
   - `docs/gpui/screenshot-scenes.json:2342` (`app-host-add-setup-plan`:
     `["wait", "--text", "An SSH destination this helm can reach"]`)
2. `crates/gui/farhelm-gui/src/hosts/menu.rs:500` changed the Host menu Settings item description from
   `"Edit this host's connection"` to `"Connection, appearance, and permissions"`, leaving a stale wait in:
   - `docs/gpui/screenshot-scenes.json:2373` (`app-host-menu`: `["wait", "--text", "Edit this host's connection"]`; note
     this same stale wait also appears in the adjacent host-settings/remove/uninstall scenes covered by
     `host-settings-sidebar`'s `f2`).

Note: This complements (and is distinct from) sibling group `host-settings-sidebar`'s `f2` (which covers
`app-host-settings-dialog`, `app-host-remove-confirmation`, and `app-host-uninstall-refusal`).

How to verify: Inspect `docs/gpui/screenshot-scenes.json:1473,2342,2373` against
`crates/gui/farhelm-gui/src/hosts/add.rs:1586` and `crates/gui/farhelm-gui/src/hosts/menu.rs:500` at
`9236782a9d43bff28bef935e336314d2cd6887aa`. Conclusion is supported directly by source analysis.

Fix: Update the `--text` waits in `docs/gpui/screenshot-scenes.json` (lines 1473, 2342, 2373 — alongside the remaining
host scenes in `host-settings-sidebar`'s `f2`) to match the current UI strings
(`"Connect to a machine reachable over SSH"` and `"Connection, appearance, and permissions"`).

### screenshot-scenes.json host-settings and host-remove scenes wait on removed pre-#5669 tooltip and explanation text

Reviewer record `host-settings-sidebar/f2` (finding, log line 14); location: `docs/gpui/screenshot-scenes.json:2391`.

- Reviewed commit:
  `4d898e8d29e7af7c5f2527a7eb2f7ff506ac83ef (still present at 9236782a9d43bff28bef935e336314d2cd6887aa)`
- Suggested bucket: other (maintainer screenshot-capture tooling only; no shipped user-facing impact).
- Confidence: confirmed (established directly from source in `docs/gpui/screenshot-scenes.json:2391,2425-2426,2437`,
  `hosts/settings.rs:1763`, `hosts/remove.rs:114,119`, and `git show 6add9ae0f`).
- `proposed_drop`: none
- `possible_cover`: none (cross-group overlap: #5669 in `copy-hosts-approvals-and-goldens` changed the copy and #5693 in
  this group partially updated these scenes).

- In commit #5693 (`4d898e8d29e7af7c5f2527a7eb2f7ff506ac83ef`), `docs/gpui/screenshot-scenes.json` was updated around
  lines 2393-2419 for the redesigned host settings sidebar and #5669's new permission help wording
  (`"Allow agents on this host to open localhost and private-network links"`), but the adjacent waits in the same
  host-settings/host-remove sequence still match pre-#5669 strings:
  1. `docs/gpui/screenshot-scenes.json:2391` (`app-host-settings-dialog`):
     `["wait", "--text", "Edit: change the SSH destination Farhelm"]`. Commit `6add9ae0f` (#5669) changed `edit_help`
     for `Field::Destination` in `crates/gui/farhelm-gui/src/hosts/settings.rs:1763` from
     `"Edit: change the SSH destination Farhelm uses for this host"` to `"Change this host's SSH destination"`.
  2. `docs/gpui/screenshot-scenes.json:2425-2426` (`app-host-remove-confirmation`, whose line 2417 #5693 edited): waits
     for `"Farhelm will forget this host."` and `"Remove: forget this host"`. At tip
     `9236782a9d43bff28bef935e336314d2cd6887aa`, `crates/gui/farhelm-gui/src/hosts/remove.rs:114` (`EXPLANATION`) reads
     `"Farhelm will remove this host from your list. Its supervisor and sessions keep running, and you can add the host again anytime to reconnect."`
     and `remove.rs:119` (`REMOVE_HELP`) reads
     `"Remove this host from your list. Its supervisor and sessions keep running."`.
  3. `docs/gpui/screenshot-scenes.json:2437` (`app-host-uninstall-refusal`):
     `["wait", "--gone", "Farhelm will forget this host."]` checks for a string that is never present, so it does not
     actually wait for the removal confirmation to close before clicking the host actions menu.
- How to verify: Grep for `"Edit: change the SSH destination Farhelm"` and `"Remove: forget this host"` under
  `crates/gui/farhelm-gui/src/` (zero matches) and compare with `hosts/settings.rs:1763` and `hosts/remove.rs:114,119`.
- Fix: Update `docs/gpui/screenshot-scenes.json:2391` to `"Change this host's SSH destination"`, line 2425 and line 2437
  to `"Farhelm will remove this host from your list."`, and line 2426 to `"Remove this host from your list."`.

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `copy-launcher-and-templates/l11` (finding), group `copy-launcher-and-templates`, findings log line 26
- `copy-settings-and-chrome/f8` (finding), group `copy-settings-and-chrome`, findings log line 15
- `copy-sessions-terminal-and-smoke/f7` (finding), group `copy-sessions-terminal-and-smoke`, findings log line 11
- `copy-hosts-approvals-and-goldens/f6` (finding), group `copy-hosts-approvals-and-goldens`, findings log line 13
- `host-settings-sidebar/f2` (finding), group `host-settings-sidebar`, findings log line 14
