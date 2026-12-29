# Hidden chat returns can land in the editor after Replace unlocks instead of staying in history

Reviewed commit: 7e18d353f4dffd2ad8ef43e31f9cc1a16286d9c6

## TLDR

If Replace fails while another session is open, switching back can put a rejected message or /clear in the empty box.
The same response would have gone to history had the chat stayed visible.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review drafts/l3 at `crates/gui/farhelm-gui/src/direct_agent/view.rs:11903`.

Source inspection only. Paths under crates/gui/farhelm-gui/src. Final check of retention at session_pane.rs:929–944,
direct_agent/view.rs:3518–3545 and direct_agent/outbox.rs:415–419 confirms the rejected message stays unplaced until
draw. The difference is the placement decision, not a spontaneous send. Resolved lead by tracing a retained, hidden
chat. direct_agent/view.rs:3299–3328 and direct_agent/CONTRACT.md:168–190 keep a recent surface live without drawing. A
refusal at view.rs:4201–4204 only sets clear_back. Replace can fail while the user is away. On return
view.rs:11897–11906,7544–7565 checks the lock at draw time, so an empty box gets /clear. A closure before draw even
discards that flag at 3998. R-A70GF (direct_agent/CONTRACT.md:285–286) requires history during the lock.
direct_agent/tests.rs:37255–37278 forces a locked draw before release. Compare the same ordering with the tab hidden
through unlock. Record the history destination at refusal while locked and preserve it across view changes. Synthesis
extends this to ordinary refusals. session_pane.rs:915–929 and terminal/set.rs:1917 keep hidden views.
direct_agent/view.rs:4160–4163 does not place a refused message. Lines 3998–4004 and 4570–4572 handle closed and
possibly delivered messages, leaving a live definitive refusal unplaced. Lines 7581–7604 choose the now-editable empty
editor after unlock. direct_agent/tests.rs:37226–37249 also observes the refusal before unlocking. Decide history
placement at return for both kinds, including while hidden.

Reviewer priority — other, incorrect placement of a recoverable command. Confidence: confirmed from source for a
retained hidden chat.

Possible overlap — R-51AQN direct_agent/INTERNALS.md:898–901 also requires history when locked. The render-time delay
predates the new lock rule.
