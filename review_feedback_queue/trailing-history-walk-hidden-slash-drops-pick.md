# Starting a history walk while the slash menu is hidden drops the menu's pick and lets Enter run Farhelm's `/clear`

Reviewed commit: 27185613b46b5f8f103e7b3a0de324135954d70e

## TLDR

If you pick an agent's `/clear` command in the slash menu, the menu then hides because there is no longer enough
vertical space (for example, an approval request arrives or the window shrinks), and you press Up into prompt history
and Down back to your draft — or switch sessions after a mid-walk upload, chip removal, or recalled setting fill saves
the draft — Farhelm forgets that you had picked the agent's `/clear`. Pressing Enter on `/clear` then runs Farhelm's
built-in `/clear` instead of refusing, silently discarding all host-queued prompts.

## Details

Bucket: `highest`. From the trailing review of
`fd420b4433d26e7b688db05d842c1979532731c4..847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90` (run
`e1bf850f-3543-4a79-93dd-fee336dbfec0`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `DirectAgentView::browse` closes an open-but-hidden slash menu without converting its live pick to `LostPick`

Reviewer record `prompt-history-and-editor/f3` (finding, log line 3); location:
`crates/gui/farhelm-gui/src/direct_agent/view.rs:3271-3314` (at tip `847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90`).

- Reviewed commit: `27185613b46b5f8f103e7b3a0de324135954d70e` (still present at
  `847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90`)
- Suggested bucket: `highest` (unintended execution of Farhelm's `/clear` atomically discards all host-queued prompts
  with no confirmation when the user explicitly picked the agent's `/clear` and never dismissed the menu, via a fully
  established route in shipped code)
- Confidence: `confirmed`
- `proposed_drop`: `none`
- `possible_cover`: `none` (distinct from `trailing-slash-pick-wiped-on-mouse-down-switch.md`, which concerns outside
  pointer presses switching tabs/sessions)

When the slash menu is open over `/clear` with the agent's `/clear` highlighted, `self.slash.opened()` is `true`,
`self.slash.highlighted` is `Some(agent_row_id("clear"))`, `self.slash.lost` is `None`, and `drafts::prompt` preserves
`pick: Some(agent_row_id("clear"))` via `kept_pick` (`view.rs:3400-3406`). When the pane shrinks below `MENU_MIN_ROOM`
(`self.slash.lacks_room(window) == true`), the menu stays open-but-hidden: per `R-51AQN`, Enter must still refuse the
hidden agent `/clear` pick rather than running Farhelm's `/clear`, while Up/Down treat the hidden menu as closed
(`slash_shown_open` returns `None`, `view.rs:3469-3474`).

Pressing Up enters `DirectAgentView::browse` (`view.rs:3255-3317`). At `view.rs:3271-3276`, starting the walk captures
`self.slash.lost.take()` — which is `None` because the live pick sits in `self.slash.highlighted`, not
`self.slash.lost`. Then `view.rs:3314` calls `self.slash.close(window, cx)`, closing the hidden layer and clearing
`self.slash.highlighted = None` without recording a `LostPick`.

Two consequences follow:

1. Pressing Down returns to `/clear` with `self.slash.lost = None` and the menu closed (`view.rs:3307-3309`). Pressing
   Enter runs `slash::typed("/clear")` -> `Run::NewConversation`, discarding all host-queued prompts without warning or
   refusal (violating `R-51AQN` and `R-P8XKC`, and contradicting the invariant tested by
   `a_history_walk_brings_a_lost_pick_back_with_the_draft`).
2. Compounded by `#5620`'s `Browse::kept` (`view.rs:895-907`, which assumes no menu is open over a set-aside draft so a
   lost pick is the only pick it can carry), any mid-walk `keep_draft` (a late upload finishing, chip removal, or
   recalled setting fill) overwrites `PromptDraft` with `pick: None`, so switching sessions or remounting and pressing
   Enter also runs Farhelm's `/clear`.

How to verify: with a queued prompt (`keep`), type `/clear`, press Down to highlight the agent's `/clear`, shrink the
pane below `MENU_MIN_ROOM` (`lacks_room == true`), press Up (recalls `keep`), press Down (returns to `/clear`), and
press Enter: `DirectAgentInput::NewConversation` is sent, discarding `keep`. Likewise, after pressing Up, finish an
upload to trigger `keep_draft`, remount the view, and observe `drafts::prompt`'s `pick` is `None` and Enter sends
`NewConversation`.

Fix: in `DirectAgentView::browse` (`view.rs:3271-3276`), before `self.slash.close(window, cx)` clears the
open-but-hidden menu's highlight, capture any live pick into `lost` when `self.slash.lost` is `None` and
`self.slash.opened()` is true (matching `Closed::WithAnchor` at `view.rs:5778-5786`):
`let lost = self.slash.lost.take().or_else(|| self.slash.opened().then(|| self.shown_pick(cx)).flatten().map(|row| slash::LostPick { row, draft: draft.clone() }));`.

### Provenance

Trailing code review of `fd420b4433d26e7b688db05d842c1979532731c4..847c8a9bd7b5b2deb3766e8dfa6d66dd9a8b5f90` (run
`e1bf850f-3543-4a79-93dd-fee336dbfec0`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `prompt-history-and-editor/f3` (finding), group `prompt-history-and-editor`, findings log line 3
