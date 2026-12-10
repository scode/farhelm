# Dropping an unconfirmed prompt on direct-agent reconnect immediately sends the next queued prompt out of order

Reviewed commit: 25e286d63a03e492e3a73b84ca6c84f641a47c22

## TLDR

If you have one prompt in flight and a second prompt queued behind it when a direct-agent connection drops, and the
first prompt never reached the agent, Farhelm puts the first prompt back in the editor — but immediately sends the
second queued prompt to the agent out of order before you can decide whether to resend the first.

## Details

Bucket: `high`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### When an unconfirmed prompt is dropped on reconnect, deliver() immediately flushes the next queued prompt out of order

Reviewer record `g20/f15` (finding); location: crates/gui/farhelm-gui/src/direct_agent/view.rs:856-871,942-961,1138-1167
(commit 25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: high (out-of-order prompt execution:
when Prompt #1 is lost on a reconnect, Farhelm automatically sends queued Prompt #2 to the coding agent before the user
even sees Prompt #1 was dropped; note: if Prompt #2 mutates files/branches assuming Prompt #1 ran, this can corrupt or
delete user work, though whether data loss occurs depends on the user's prompt contents so bucketed `high` per the
established-route rule) **Confidence**: confirmed **TLDR**: If you have a prompt in flight and another prompt queued
behind it when the connection drops, and the first prompt never reached the agent, Farhelm puts the first prompt back in
the editor — but immediately sends the second queued prompt to the agent out of order before you can decide whether to
resend the first. **Details**: Trace `DirectAgentView::deliver`
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:856-871`) when a reconnect catch-up lands while `self.sending` holds
Prompt #1 (`stale: true`) and `self.queued` holds Prompt #2:

1. `output(Snapshot)` applies the snapshot (agent is idle, Prompt #1 is absent from `last_prompt()` and `held()`).
2. `replay_ended` -> `went_live(cx)` -> `settle_stale()` (`view.rs:942-961`) takes `self.sending` (setting
   `self.sending = None`) and sets `self.restore = Some(sending.text)` so the next `render()` puts Prompt #1 back in the
   editor for the user to decide whether to resend (`direct_agent/CONTRACT.md` R-A70GF).
3. Immediately after the event loop in the same `deliver()` call (`view.rs:869`), `self.flush()` runs and checks
   `self.can_send()` (`view.rs:1138-1147`). Because `self.sending` is now `None`, `turn` is `None`, `turn_pending` is
   `false`, `held()` is empty, and `can_send()` does NOT check `self.restore.is_none()` or pause the queue on an
   unconfirmed prompt, `flush()` immediately pops Prompt #2 from `self.queued` and sends it to the agent via
   `handle.input` — even before the next frame renders `self.restore` or `UNSENT_TEXT` to the user (and even while the
   user is viewing a shell tab). This violates `CONTRACT/direct-agents.md` R-ATSYP ("Prompts typed while the agent works
   queue locally and are sent in order when the turn ends") and undermines `direct_agent/CONTRACT.md` R-A70GF (returning
   the dropped prompt for the user to decide). **How to verify**: Trace `deliver` (`view.rs:856-871`), `went_live`
   (`view.rs:978-981`), `settle_stale` (`view.rs:942-961`), `can_send` (`view.rs:1138-1147`), and `flush`
   (`view.rs:1150-1167`) with `self.sending = Some(stale)` and `self.queued = [prompt2]` on a snapshot lacking
   `prompt1`. **Fix**: When `settle_stale` finds an unconfirmed prompt was not delivered while `self.queued` is
   non-empty, do not auto-flush subsequent queued prompts ahead of it: either gate `can_send()` / pause queue flushing
   until the user resolves the unconfirmed prompt, or drop/return the dependent local queue alongside the unconfirmed
   prompt with a clear notice so no later prompt executes without its predecessor. **possible_cover**: none
   **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g20/f15` (finding, verified), group `g20-gui-direct-agent-view-and-links`, findings log line 28
