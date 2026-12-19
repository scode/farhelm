# Walking prompt history after Escape before a view redraw leaves the dismissed slash pick in `PromptDrafts`

Reviewed commit: 13ff13dec34bf8374efea034dcfdd4fa7c8554fe

## TLDR

If you highlight an agent command such as `/clear` in the slash menu, press Escape to dismiss the menu, then press Up to
look at prompt history (and Down back to your draft) before the direct-agent view redraws, and later switch to another
session and back, Farhelm treats your dismissed pick as a lost pick and refuses Enter on `/clear` until you edit the
draft again.

## Details

Bucket: `other` (safe-side refusal requiring an extra edit after a session switch; no data loss or security impact).
From the trailing review of `9236782a9d43bff28bef935e336314d2cd6887aa..0acd7fe23bd78474a03fca8b0b394ad91f22c00f` (run
`8aefe8da-7bf9-4fbe-bc32-4287fff299b8`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `DirectAgentView::browse` closes `slash.layer` before `render()` can reconcile `Closed::ByUser`

Reviewer record `direct-agent-gui-history/f1` (finding, log line 1); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:3634`.

- Reviewed commit: `13ff13dec34bf8374efea034dcfdd4fa7c8554fe` (`#5742`)
- Suggested bucket: `other`
- Confidence: `confirmed` (source and contract analysis)
- `proposed_drop`: none
- `possible_cover`: none

At `crates/gui/farhelm-gui/src/direct_agent/view.rs:3631-3655` (`DirectAgentView::browse`), when starting a history walk
(`None if older`), the code checks `if self.slash.lost.is_none() && self.slash.is_open(window, cx)` specifically because
"dismissal can precede the next draw" (line 3633), and then unconditionally calls `self.slash.close(window, cx)` at line
3654.

When the user dismisses the slash popover with Escape (or an outside press), `layers::close_taking`
(`crates/gui/farhelm-gui/src/layers.rs:1674-1682`) notifies only the layer stack entity, not `DirectAgentView`. Until
`DirectAgentView::render` runs `self.slash.follow(window, cx)` (line 6314), `self.slash.layer` remains `Some(...)` while
`self.slash.is_open(window, cx)` is `false`, and `drafts::PromptDrafts` still holds the pre-Escape `pick` saved when the
row was highlighted (`view.rs:3477`).

If the user presses Up before `DirectAgentView` redraws (which in an idle session can happen arbitrarily later, since
`close_taking` does not notify `DirectAgentView` itself):

1. `self.slash.is_open(window, cx)` is `false`, so `browse()` skips lines 3635-3639 (`self.keep_draft(cx)` is not
   called) and stores `Browse { lost: None, ... }`.
2. Line 3654 calls `self.slash.close(window, cx)` (`crates/gui/farhelm-gui/src/direct_agent/slash.rs:1419-1431`), which
   sets `self.slash.layer = None` and `self.slash.opened_on = None`.
3. On the next draw triggered by `cx.notify()` at line 3655, `self.slash.follow(window, cx)` (`slash.rs:1443-1445`) sees
   `self.layer.is_none()` and returns `None`, so the `Some(slash::Closed::ByUser) => self.keep_draft(cx)` arm at
   `view.rs:6325` never runs.
4. Neither Up nor Down back to the draft calls `keep_draft(cx)`, so the stale dismissed `pick` stays in
   `drafts::PromptDrafts` across any number of later draws and across returning to the draft with Down.
5. Switching sessions and back (remounting `DirectAgentView`) loads `draft.pick` into `self.slash.lost`
   (`view.rs:5345-5348`), turning the user's explicit Escape dismissal into a lost-pick refusal on `/clear` (violating
   `R-51AQN` / `R-F8PMQ`, the same bug class guarded by `escape_then_a_view_made_again_is_still_a_dismissal` at
   `tests.rs:21396`).

How to verify (source-based; test not run): in `crates/gui/farhelm-gui/src/direct_agent/tests.rs`, starting from
`h.idle_agent_clear_pick("/clear")` with a history entry, run `keys(h.cx, "escape")` (without
`test_support::redraw(h.cx)`), then `keys(h.cx, "up down")`, then `h.remount_advertising(meta)`. `view.lost_pick(cx)`
will be `Some(agent_clear_row())` and Enter will refuse instead of running Farhelm's `/clear`.

Fix: before branching on `self.slash.is_open(window, cx)` in `browse()`, reconcile an already-closed layer by calling
`self.slash.follow(window, cx)` (handling `Closed::ByUser` by calling `self.keep_draft(cx)` with `self.slash.layer`
cleared, and `Closed::WithAnchor` by losing `shown_pick` and calling `self.keep_draft(cx)`).

### Provenance

Trailing code review of `9236782a9d43bff28bef935e336314d2cd6887aa..0acd7fe23bd78474a03fca8b0b394ad91f22c00f` (run
`8aefe8da-7bf9-4fbe-bc32-4287fff299b8`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `direct-agent-gui-history/f1` (finding), group `direct-agent-gui-history`, findings log line 1
