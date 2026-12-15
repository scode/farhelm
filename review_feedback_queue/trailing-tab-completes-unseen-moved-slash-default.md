# Tab completes an unseen moved or out-of-view slash-menu default, letting Tab+Enter bypass the default guard

Reviewed commit: ae80147262f403fe014b297cdd9de770e29167bc

## TLDR

When the slash-command menu's automatic (default) highlight changes before the new row has been shown on screen (for
example, the agent swaps its commands or changes the active model/effort), or when you scroll the default row out of
view with the mouse wheel (including Farhelm's `/clear`), pressing Tab completes that unseen live default anyway — even
right after Enter already refused it with "That command is no longer shown. Choose again." Pressing Tab followed by
Enter then immediately runs the unseen command (sending an unintended agent command with attached files, changing
model/effort, or discarding queued prompts with `/clear`) without ever showing that row in view.

## Details

Bucket: `highest` (uncertain `highest`/`high`; recorded in the higher bucket per the unattended trailing-review rule).
What the bucket rests on: sending an unintended swapped agent command with attached files or discarding queued prompts
via Tab+Enter on a scrolled-out-of-view `/clear` via an established route in shipped code. What would move it to `high`:
if Tab+Enter on a scrolled-out-of-view default or swapped agent command is judged below the security/data-loss boundary.

From the trailing review of `fd420b4433d26e7b688db05d842c1979532731c4..847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90` (run
`e1bf850f-3543-4a79-93dd-fee336dbfec0`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `DirectAgentView::complete_slash` skips `in_view` and `moved_default` checks when `highlighted` is `None`

Reviewer record `slash-menu-guards-and-focus/l1` (finding, log line 5); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:3820-3867` (at tip `847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90`).

- Reviewed commit: `ae80147262f403fe014b297cdd9de770e29167bc` (also `be559b23ce2db9697f3173bcf076ab71dee87814`; still
  present at `847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90`)
- Suggested bucket: `highest` (borderline `highest`/`high`)
- Confidence: `confirmed`
- `proposed_drop`: `none`
- `possible_cover`: `none`

In `DirectAgentView::submit` (`view.rs:2535-2548`), Enter refuses an automatic default
(`self.slash.highlighted.is_none()`) whenever `!self.slash.in_view(&text, &slash::row_id(entry))`, setting
`self.slash.moved_default` and `self.clear_refusal = Some(PICK_GONE_TEXT)` when `moved_default_over` detects that the
presented frame highlighted another row.

In `DirectAgentView::complete_slash` (`view.rs:3820-3867`), Tab reads `shown.selected()` (the live default) and checks
only `self.refused_pick_unshown(&shown.draft, true)` (`view.rs:3839-3842`). `refused_pick_unshown` (`view.rs:3807-3815`)
checks `self.slash.highlighted.as_ref().is_some_and(|picked| !self.slash.shown_again(draft, picked))`, which
unconditionally returns `false` when the menu is on the automatic default (`self.slash.highlighted` is `None`).
`complete_slash` never checks `self.slash.in_view(&shown.draft, &slash::row_id(entry))` or `self.slash.moved_default`.

Consequently:

1. If the agent swaps the default command (for example, `/a` from `alpha` to `ant`) or changes a value command's active
   choice (`/model ` from `a` to `b`) before a shown frame draws the new default — even after Enter already refused it
   and posted "That command is no longer shown. Choose again." — Tab overwrites the draft with `/ant ` or `/model b`,
   clears `self.slash.moved_default = None` (`view.rs:3857`), sets `self.slash.highlighted = Some(row_id)`
   (`view.rs:3853`) and `self.slash.completed = slash::Completed::of(entry)` (`view.rs:3858`), and closes the menu for
   agent commands via `follow_slash` (`view.rs:3863`). Enter in the same frame then sends `/ant` (with attached chips)
   or sets model `b` directly, bypassing both `in_view` and `moved_default` — the same Tab+Enter bypass that `#5619`
   (`ae801472`) closed for relisted explicit picks (`tab_then_enter_on_a_relisted_pick_waits_for_a_frame_showing_it`).
2. If the user scrolls the default row out of view with the mouse wheel (for example, scrolling Farhelm's `/clear` out
   of view under `/` with 30 agent commands), Tab completes `/` to `/clear` (changing the draft to `/clear`, for which
   `presented` has no frame yet so `in_view` treats it as in view per `slash.rs:1544-1557`), and Enter immediately runs
   Farhelm's `/clear`, discarding queued prompts even though `/clear` was scrolled out of view.

Violates `R-51AQN` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`), `R-G9KB0` (`CONTRACT/helm-connection.md`),
`R-DT3YT` (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`), and `R-2TZ5M`.

How to verify: in `crates/gui/farhelm-gui/src/direct_agent/tests.rs`, mirror
`a_default_the_agent_swapped_before_redraw_asks_to_choose_again` and
`tab_then_enter_on_a_relisted_pick_waits_for_a_frame_showing_it`, dispatching raw `"tab enter"` after the agent swaps
`alpha` -> `ant` (both before and after an Enter refusal), and raw `"tab enter"` after scrolling `/clear` out of view in
`a_default_the_wheel_scrolled_out_of_view_is_not_run`.

Fix: in `complete_slash`, apply the same default-visibility gate as `submit`
(`if self.slash.highlighted.is_none() && !self.slash.in_view(&shown.draft, &slash::row_id(entry))`), recording
`moved_default` and calling `refuse_pick_gone()` when `moved_default_over` is `Some`, calling
`self.slash.bring_into_view(&shown)`, notifying, and returning `true` (consuming Tab without completing or moving
focus).

### Provenance

Trailing code review of `fd420b4433d26e7b688db05d842c1979532731c4..847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90` (run
`e1bf850f-3543-4a79-93dd-fee336dbfec0`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `slash-menu-guards-and-focus/l1` (finding), group `slash-menu-guards-and-focus`, findings log line 5
