# Pre-veil click handlers in DirectAgentView omit inert guard

Reviewed commit: ff174b181d8687e1419254ed7cbb20aa3cbde200

## TLDR

When a direct agent's host drops away and the surface goes inert under the unavailable card, a click landing on the last
frame drawn before the veil renders (or whose mouse-down started before the veil and release landed after) can still
fold or unfold a transcript drawer, remove an attached file chip from the saved draft (including beside a closed agent's
status line), jump the transcript via the new-lines pill, or trigger a banner or card Reconnect click.

## Details

Bucket: `other`. From the trailing review of
`847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90..ff174b181d8687e1419254ed7cbb20aa3cbde200` (run
`39098e91-ece4-443f-9ed1-a97b4fecbce1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Missing `view.inert` guards on pre-veil click handlers

Reviewer records `surface-focus-paste-and-transcript/f1` (finding, log line 1) and
`prompt-notes-attachments-and-status/c1` (revised from candidate to confirmed finding at log line 9 after cross-group
reconciliation); locations: `crates/gui/farhelm-gui/src/direct_agent/view.rs:4881-4897`, `4362-4369`, `5412-5424`,
`5480-5482`, `6011-6030`, `6189-6194`.

- Reviewed commit: `ff174b181d8687e1419254ed7cbb20aa3cbde200` (introduced/left incomplete in
  `2c1bc83598217899b7662a0ff861a592cc0cfa82` `#5644`, with `closed_chips` added in
  `8545f9231432c769c76ad8d1f83848911f05173b` `#5660`)
- Suggested bucket: `other` (security-sensitive and remote-mutating handlers — `option_clicked`/`ask_ready`/`answer`,
  `click_slash_entry`/`run_slash`/`send_prompt`, `retract`, `cancel_turn`, `composer_paste`, and `paste_via_file_upload`
  — were checked and all guard `self.inert`; removing a chip keeps the uploaded file on the host per `R-1S9PD`)
- Confidence: `confirmed`
- `proposed_drop`: `none`
- `possible_cover`: `none`

Commit `2c1bc83598217899b7662a0ff861a592cc0cfa82` guarded `DirectAgentView::row_element`'s `on_mouse_down` and
`on_mouse_move` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:4845,4854`) against `view.inert` because GPUI
dispatches pointer events against the last drawn frame before the scrim paints (exercised by
`a_drag_on_the_frame_before_the_veil_selects_nothing`).

Four sibling click handlers on that same pre-veil frame omit the `view.inert` check:

- **Drawer header fold toggle** (`view.rs:4881-4897`): `activate_on_click` checks
  `!view.links.row_drawn(index) || view.selected_rows().is_some() || view.links.on_link(index, event.position())`
  without checking `view.inert`. Because `TranscriptLinks::went_inert()` leaves `row_probes` intact and
  `set_inert(true)` clears `self.selection = None`, a click dispatched after `set_inert(true)` and before the next paint
  still calls `view.transcript.toggle(&drawer.key, drawer.open)`.
- **Attachment chip removal** (`view.rs:4362-4369`, wired from `chip_list` at `view.rs:5480-5482` for both `composer`
  and `#5660`'s `closed_chips()` at `view.rs:5412-5424`): `remove_chip` omits `if self.inert { return; }`. A pre-veil
  click removes the chip from `self.chips`, writes the modified draft into `drafts::PromptDrafts` via `keep_draft(cx)`,
  and can retire `Unsent::Restored` via `retire_put_back_if_emptied(cx)`, contrary to `R-1S9PD` ("While the surface is
  inert no chip is drawn (R-WHJ9X, R-CZFGC, R-40VYY); the draft keeps them for when it is not") and `R-WHJ9X`.
- **`↓ N new lines` pill** (`view.rs:6189-6194`): `on_click` sets `view.jump = true` without checking `view.inert`.
- **Reconnect banner/card click closures** (`view.rs:6011-6013`, `6028-6030`): `view.reconnect(cx)` and
  `view.reconnect_now(cx)` are invoked from button clicks without checking `view.inert` (`TerminalSet::reconnect_now`
  calls `pub fn reconnect_now` directly, so the inert guard belongs in the UI button closures rather than blocking
  programmatic callers).

Note: `InFlowStrip` (`#5659`, `crates/gui/farhelm-gui/src/terminal/attachments.rs:365-406`) was checked and contains no
clickable buttons.

How to verify: inspect the four handlers in `crates/gui/farhelm-gui/src/direct_agent/view.rs`, or add GPUI tests that
draw a frame with a drawer, a chip (open or closed), the new-lines pill, and the reconnect banner, call
`set_inert(true)` without redrawing, and dispatch clicks at those drawn hitboxes.

Fix: return early on `if view.inert { return; }` (or `if self.inert { return; }`) in the drawer header
`activate_on_click` handler, `remove_chip`, the new-lines pill `on_click`, and the status-banner / reconnect-card button
`on_click` closures.

### Provenance

Trailing code review of `847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90..ff174b181d8687e1419254ed7cbb20aa3cbde200` (run
`39098e91-ece4-443f-9ed1-a97b4fecbce1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `surface-focus-paste-and-transcript/f1` (finding), group `surface-focus-paste-and-transcript`, findings log line 1
- `prompt-notes-attachments-and-status/c1` (finding, duplicate after Turn 2 reconciliation), group
  `prompt-notes-attachments-and-status`, findings log line 9
