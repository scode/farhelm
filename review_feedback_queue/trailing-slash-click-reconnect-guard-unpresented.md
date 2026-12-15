# Slash-menu click reconnect guard checks the drawn frame's connection rather than a presented frame

Reviewed commit: cddafab17c77a0f7961cf788dfae8adad4522ffb

## TLDR

After a reconnect brings a new direct-agent snapshot live, if any key event causes GPUI to draw the dirty window before
the next display refresh (so the new transcript has been drawn in memory but not yet presented on screen) and you click
`/clear` in the slash menu inside that sub-frame window, the reconnect guard admits the click and discards the
reconnected session's queued prompts.

## Details

Bucket: `highest`. Retained after independent drop check `DR1` returned **`DISAGREE`** on the reviewer's proposed drop
under `R-5NHH8`.

From the trailing review of `fd420b4433d26e7b688db05d842c1979532731c4..847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90` (run
`e1bf850f-3543-4a79-93dd-fee336dbfec0`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

Related item: `review_feedback_queue/trailing-slash-menu-click-on-unshown-frame.md` (`highest`) covers the same
`press_slash_menu`/`click_slash_entry` handlers and the same GPUI pre-key dirty-draw mechanism (`window.rs:6509-6512`),
but for a different trigger (`SessionMetaUpdated` shrinking the bottom-anchored menu downward so `/clear` shifts under
the pointer). This item covers `#5618`'s reconnect-attachment guard specifically and whether `R-5NHH8` should be
recorded as an accepted gap for it or `DrawnIn` should gate on `prompt::when_shown`.

### `DrawnIn::connection` is captured at `SlashMenu::render` time instead of gated by `prompt::when_shown`

Reviewer record `slash-menu-guards-and-focus/f3` (finding, log line 10); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:3528-3575`, `slash.rs:1801-1815, 1987, 2058-2065` (at tip
`847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90`).

- Reviewed commit: `cddafab17c77a0f7961cf788dfae8adad4522ffb` (still present at
  `847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90`)
- Suggested bucket: `highest` (unintended `/clear` discarding queued prompts on a reconnected attachment whose new
  transcript has been drawn in memory but not presented on screen)
- Confidence: `confirmed`
- `proposed_drop`: reviewer proposed dropping as accepted by `R-5NHH8` (`CONTRACT/helm-connection.md`), citing the code
  comment at `view.rs:3553-3554`; independent drop check `DR1` (`2dc2169b-ecfc-4e73-a48b-f664589a74c5`) returned
  `DISAGREE` because `R-51AQN` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:329-332`) names the reconnect
  guard under `R-G9KB0` without citing `R-5NHH8` or stating a drawn-only accepted gap (unlike `R-51AQN:381`, which
  explicitly cites `R-5NHH8` where a drawn-only fallback is accepted), and `R-YT23K` / `R-TS3VJ` hold named guards
  against pre-key dirty draws unless explicitly excepted.
- `possible_cover`: `CONTRACT/helm-connection.md` `R-5NHH8` (disputed by `DR1`), and partially overlapping mechanism in
  `review_feedback_queue/trailing-slash-menu-click-on-unshown-frame.md`.

In `crates/gui/farhelm-gui/src/direct_agent/slash.rs:1801-1815` (`DrawnIn`), `1987`, `2058-2065` (`SlashMenu::render`),
and `view.rs:3528-3575` (`press_slash_menu`, `click_slash_entry`), the reconnect guard captures `self.connection` at
`SlashMenu::render` time into `DrawnIn` and checks `drawn_in.is_over(draft, self.connection)` on press and
`pressed.is_over(draft, self.connection)` on release.

While GPUI's `dispatch_mouse_event` (`vendor/gpui-pre/src/window.rs:6429-6463`) does not redraw dirty views (so an
ordinary click landing right after a reconnect snapshot is refused), `dispatch_key_event` (`window.rs:6509-6512`,
handling `KeyDown`, `KeyUp`, and `ModifiersChanged`) calls `self.draw(cx)` without presenting the frame. A key event
arriving between a reconnect snapshot and display presentation therefore redraws `DrawnIn` with the new
`self.connection`, allowing a click on `/clear` before presentation to pass `DrawnIn::is_over` and discard queued
prompts on the reconnected attachment.

How to verify: with `/clear` open, deliver a reconnect `Snapshot` (bumping `self.connection`), dispatch a harmless key
event (`KeyUp` or `ModifiersChanged`) so GPUI draws the dirty window without calling `show_next_frame`, then dispatch
`MouseDown` + `MouseUp` on `/clear`: `click_slash_entry` sends `DirectAgentInput::NewConversation`.

Fix (if triage keeps the guard strict rather than recording an explicit `R-5NHH8` exception in `R-51AQN`): record the
presented `connection` via `prompt::when_shown` alongside `Slash::presented` (which can be unified with the fix for
`trailing-slash-menu-click-on-unshown-frame.md`) and require `Slash::press` to match a presented `connection`.

### Provenance

Trailing code review of `fd420b4433d26e7b688db05d842c1979532731c4..847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90` (run
`e1bf850f-3543-4a79-93dd-fee336dbfec0`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `slash-menu-guards-and-focus/f3` (finding), group `slash-menu-guards-and-focus`, findings log line 10; retained after
  independent drop check `DR1` (`DISAGREE`)
