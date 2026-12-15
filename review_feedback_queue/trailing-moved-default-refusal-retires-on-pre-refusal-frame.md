# A moved-default refusal retires and lets Enter send on a pre-refusal shown frame when the seen default returns

Reviewed commit: ae80147262f403fe014b297cdd9de770e29167bc

## TLDR

When Enter refuses a slash-menu default that the agent swapped unseen ("That command is no longer shown. Choose again.")
and the agent switches the default back before the refusal frame's presentation callback finishes, the pre-refusal frame
can still be the latest admitted frame. Because the moved-default checks ignore the refusal counter added in `#5619`,
the warning disappears immediately on redraw and Enter sends the command (along with any attached files) while the
screen is still showing the swapped row and "Choose again".

## Details

Bucket: `highest` (uncertain `highest`/`high`; recorded in the higher bucket per the unattended trailing-review rule).
What the bucket rests on: sending an agent command with attached files immediately after a "Choose again" refusal while
the screen still highlights a different command (established route in shipped code). What would move it to `high`: the
command sent is the one the user originally saw before the swap rather than an unrelated destructive built-in, so triage
may lower it to `high` if that does not cross the unauthorized-send / data-loss boundary.

From the trailing review of `fd420b4433d26e7b688db05d842c1979532731c4..847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90` (run
`e1bf850f-3543-4a79-93dd-fee336dbfec0`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `Slash::moved_default_held` and `in_view` ignore `Frame::refusals`

Reviewer record `slash-menu-guards-and-focus/f2` (finding, log line 6); location:
`crates/gui/farhelm-gui/src/direct_agent/slash.rs:1583-1593` (at tip `847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90`).

- Reviewed commit: `ae80147262f403fe014b297cdd9de770e29167bc` (also `be559b23ce2db9697f3173bcf076ab71dee87814`; still
  present at `847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90`)
- Suggested bucket: `high` with `highest`/`high` uncertainty explicitly noted by the reviewer (placed in `highest` under
  the unattended rule)
- Confidence: `confirmed`
- `proposed_drop`: `none`
- `possible_cover`: `none`

In `DirectAgentView::submit` (`view.rs:2535-2548`), refusing a moved default sets
`self.slash.moved_default = Some(moved)` and calls `self.refuse_pick_gone()` (which sets
`self.clear_refusal = Some(PICK_GONE_TEXT)` and increments `self.slash.refusals`). However, neither
`Slash::moved_default_held` (`slash.rs:1583-1593`), nor `Slash::in_view` (`slash.rs:1544-1557`), nor
`DirectAgentView::refused_pick_unshown` (`view.rs:3807-3815`) checks `frame.refusals == self.refusals.get()` for a
default highlight (`self.slash.highlighted.is_none()`):

- `moved_default_held` checks only `frame.rows.draft == draft && frame.rows.highlighted.as_ref() == live`
  (`slash.rs:1588-1590`), omitting `frame.refusals == self.refusals.get()` (unlike `Slash::shown_again` at
  `slash.rs:1515-1521`).
- `refused_pick_unshown` checks `self.slash.highlighted.as_ref().is_some_and(...)`, so it is always `false` for a
  default highlight.

Concrete sequence (analogue of `a_relisted_pick_shown_only_before_its_refusal_waits_for_a_frame_after_it` at
`tests.rs:14412`):

1. Over `/a`, `alpha` is shown highlighted (`presented` has `highlighted: Some("alpha")`, `refusals: 0`).
2. Agent advertises `ant`, then `alpha`. User presses Enter before `ant`'s frame is shown: `submit()` refuses, setting
   `moved_default = Some(seen: Some("alpha"))`, `clear_refusal = Some(PICK_GONE_TEXT)`, and `refusals = 1`. The refusal
   frame draws `ant` highlighted with the note.
3. Before the refusal frame's `when_shown` callback runs (even if that refusal frame went up on screen,
   `SlashMenu::recorder` at `slash.rs:1937` drops its admission when `current != frame.rows`), the agent advertises
   `alpha` first again.
4. `presented` still holds the pre-refusal `refusals: 0` frame with `highlighted: Some("alpha")`. On the restoring
   update's draw, `DirectAgentView::render` (`view.rs:5835`) calls `moved_default_held("/a", Some(&alpha))`, which
   matches the `refusals: 0` frame and returns `false`, immediately clearing `self.slash.moved_default = None` and
   `self.clear_refusal = None` before any post-refusal frame showing `alpha` has gone up.
5. If Enter arrives before the restoring frame is shown, `in_view("/a", &alpha)` also returns `true` against the
   `refusals: 0` frame, `refused_pick_unshown` returns `false`, and `submit()` sends `/alpha` with the editor's attached
   chips while the screen still shows `ant` and "Choose again".

Violates `R-51AQN` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) and `R-TS3VJ` / `R-DT3YT`.

How to verify: in `crates/gui/farhelm-gui/src/direct_agent/tests.rs`, start from
`h.enter_on_a_default_swapped_unseen()`, do not call `show_next_frame`, send `SessionMetaUpdated` restoring
`[alpha, ant]`, and assert `last_label(CLEAR_REFUSAL_ID)` is still `Some(PICK_GONE_TEXT)` and raw
`simulate_keystrokes("enter")` sends nothing; currently the note drops immediately and Enter sends `/alpha`.

Fix: in `Slash::moved_default_held`, require `frame.refusals == self.refusals.get()` (or use
`self.shown_again(draft, live)`) so only a frame drawn after the refusal retires `moved_default`; and in `submit()` (and
`complete_slash()`), if `self.slash.moved_default.is_some()` and `live` has not been shown with
`frame.refusals == self.refusals.get()`, keep refusing until a post-refusal frame showing the live default goes up.

### Provenance

Trailing code review of `fd420b4433d26e7b688db05d842c1979532731c4..847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90` (run
`e1bf850f-3543-4a79-93dd-fee336dbfec0`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `slash-menu-guards-and-focus/f2` (finding), group `slash-menu-guards-and-focus`, findings log line 6
