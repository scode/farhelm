# Redesign how direct agents queue, send, stop and clear messages to end edge-case whack-a-mole

Status: finished

## Direction settled on 2026-12-24

The objective is wider than slash commands and `/clear`: end the stream of bugs in how the chat view queues, sends,
stops and clears messages. Opus, Neon and Astra looked at the open findings, the landed fixes and the queued plans
again, on `main` as of that day. The sections below this one record the first assessment. Where they differ, this
section wins.

### What is fundamentally wrong

Three things are not recorded anywhere, so the code guesses them from order, text and timing:

- **What became of a message.** The host knows, but does not say so by ID. The app infers it in about ten places.
- **What a draft means.** The same text can be Farhelm's `/clear`, the agent's own, or a message sent an hour ago.
- **What a stop is aimed at.** A cancel names no turn, so it hits whichever is open when it arrives.

`/clear` made every wrong guess expensive, because it threw waiting messages away.

### What was decided

- `/clear` refuses on a busy agent instead of discarding, provided that Escape always gets the agent to idle. In the
  maintainer's words: "The user has to be able to be like, 'Stop doing shit. I want to clear right now,' but it is
  totally fine that I can't just /clear without first canceling in-flight work." This settles the split between
  discarding and clearing: there is no discard any more.
- The host keeps one record of every message's fate, and the app settles its own copy by ID.
- The slash menu is rebuilt around a recorded pick, not only frozen. One Enter still runs a command.
- With a form open, the first Escape puts it away and the next one stops the agent.
- `/clear` for Antigravity later sets up the new conversation in the background and switches when it is ready. This
  comes after Codex, which needs the same thing.

### The order of the work

`stop-first-then-clear`, then `keep-typed-messages`, then `slash-menu-keeps-the-pick`, then `direct-agent-codex` (which
belongs to `efforts/direct-agent-experience.md`), then the background `/clear`. Each of the first three removes
bookkeeping that the next one would otherwise have to carry along.

### Checked on a real agent

Antigravity 1.6.4 on 2026-12-24, each case once: one cancel ended a turn waiting on a foreground command in 26 ms, and a
turn kept open by a background command in 38 ms. Both commands were gone, and a new conversation could be opened right
after. An agent that hangs was not tested.

### Before planning the background `/clear`

- Does one `agy acp` process keep two conversations open at once, with mode, model and effort separate for each? If they
  are shared by the process, preparing a conversation could change what the live Guarded one may do.
- Is the wait for a `/clear` long enough to notice? Until then it only makes a failed `/clear` harmless.
- What did the Codex plan build that can be reused?

### Questions for reassessment

- Do new findings in this area still come from guessing, or are they ordinary bugs? Search the code for the names that
  `keep-typed-messages` said must be gone.
- Is `R-51AQN` as short as `slash-menu-keeps-the-pick` promised?

## The first assessment, 2026-12-23

Direct-agent slash commands and `/clear` landed on 2026-12-11
([#5279](https://github.com/scode/farhelm/pull/5279/changes)–[#5281](https://github.com/scode/farhelm/pull/5281/changes),
[#5298](https://github.com/scode/farhelm/pull/5298/changes)) and have generated a steady stream of follow-up fixes ever
since. In 12 days, `crates/gui/farhelm-gui/src/direct_agent/slash.rs` grew from 828 lines to 2,502 lines across 38
commits, its main internal rule (`R-51AQN`) grew to roughly 3,390 words across 17 commits, and the supervisor's `/clear`
rule (`R-BWGME`) reached roughly 1,045 words. Almost every fix closes one gesture or timing boundary only to expose the
adjacent one.

This effort captures the independent architectural assessments done on 2026-12-23 by Opus 5.6 (high) and Astra 6.3
(high) against `main` (`35e9a3aa7`, with Astra also checking through `8676522e7` including
[#6035](https://github.com/scode/farhelm/pull/6035/changes)) so a later session can dig deeper into the tradeoffs, run
live agent probes, and settle a coherent redesign before more single-gesture patches land or the Codex `/clear` design
builds on the same foundation.

NOTE: Both assessments were static and read-only (code, specs, plans, tests, and git history; no tests run and no live
agent probed). Where a claim depends on how a real agent behaves, it is flagged below as needing a live probe.

## Objective

Eliminate whole classes of recurring slash-menu and `/clear` edge cases by addressing the underlying desktop input model
and supervisor `/clear` lifecycle—without sacrificing responsive, low-friction UX.

## Constraints and rejected ideas

- **No two-Enter slash menu (rejected by the maintainer on 2026-12-23).** Requiring the user to hit Enter twice when
  picking `/clear` (or another command) from the slash menu is off the table as unacceptable UX. Any desktop redesign
  must preserve single-step execution from the menu (or find another mechanism that does not add an extra Enter).
- **`/clear` never discards messages (settled on 2026-12-24).** On a busy agent it refuses and leaves the queue alone,
  and Escape gets the agent to idle.
- **Keep the existing supervisor runtime architecture unless a live probe forces otherwise.** Both assessments advise
  keeping the single host queue, serialized driver, write-ahead delivery, checkpoint-before-publication, and the same
  running agent process. Spawning a new process per `/clear` is a fallback only if a provider cannot isolate
  conversations (it increases startup latency and kills background work).
- **Keep intentional fast interactions working.** Rapid typing of ordinary prompts, Ctrl+C early interrupt, and explicit
  arrow navigation should not regress into sluggish or repetitive confirmation prompts.
- **Do not revert already-landed fixes before replacements exist.** The landed fixes close real bugs alongside
  theoretical races.

## Why whack-a-mole keeps happening

Both assessments independently converged on three interacting causes across the desktop app, the supervisor, and the
review loop.

### 1. Desktop input model: destructive default, ambiguous text, and per-gesture latches

- **The most destructive action is the automatic default.** In `crates/gui/farhelm-gui/src/direct_agent/slash.rs`
  (`Builtin::ALL`, `entries`, `default_highlight`, `typed`), `/clear` is listed first—ahead of `/model`, `/effort`, and
  agent commands. Typing a bare `/` or `/cl` highlights Farhelm's `/clear`, which discards every waiting prompt (from
  any window or sender) with no confirmation and no way to recover them (unlike Escape or refused prompts, discarded
  prompts do not go into prompt history). Every tiny mismatch between what was on screen and what the app holds
  therefore becomes a potential permanent data-loss bug.
- **Unsettled product classification of `/clear`.** `R-5NHH8` accepts that sub-second early input can act as delivered,
  except for destructive confirmations and named actions (`R-XRNS6`). Earlier triage (`trailing-clear-early-ready.md`,
  archived in `TRIAGE_OUTCOMES_ARCHIVE.md`) treated `/clear` as outside those exceptions;
  [#5999](https://github.com/scode/farhelm/pull/5999/changes) later took the strict view because discarding prompts
  cannot be undone. Without one settled rule, every gesture gets argued from scratch.
- **The draft does not uniquely name the action.** Farhelm's `/clear` and an agent's `/clear` have identical characters
  in the editor, and an unknown slash draft submits as literal text (with attached files). That forces `Completed`,
  `Sent`, `put_back`, and their helpers to reconstruct command provenance across completion, Undo, prompt history,
  refusals, dictation, hidden popovers, and session switches.
- **Cross-product of gestures vs. state changes with inconsistent guards.** `Slash` carries roughly 16 state fields
  (`unseen_pick`, `moved_default`, `lost`, `pressed`, `refusals`, `placement`, drawn/presented frames, etc.) checked by
  ~15 predicates spread across `DirectAgentView::submit`, arrow handling, click handling, execution, refusal, Tab, and
  render in `direct_agent/view.rs` and `direct_agent/slash.rs`. Each gesture checks a different subset:
  - Click checks draft, placement, attachment, and presented connection (`shown_over`,
    [#5971](https://github.com/scode/farhelm/pull/5971/changes),
    [#5999](https://github.com/scode/farhelm/pull/5999/changes)), though a draw behind a reconnect card can still count.
  - Enter and Tab on an automatic default check draft, row, visibility, and refusal (`in_view`), with **no connection
    check** (leaving the keyboard Enter-on-`/clear` gap right after reconnect from
    [#5999](https://github.com/scode/farhelm/pull/5999/changes)), and closed-menu typed `/clear` skips row checks
    altogether.
  - When an agent withdraws the last matching command right before the user's first Enter, `hold_unseen_default` sees no
    selected row and no prior refusal, so Enter immediately sends the unfinished `/...` fragment and any attached files
    as a normal prompt (the open gap from [#5998](https://github.com/scode/farhelm/pull/5998/changes)).
  - Escape (`ActionFrame<Option<EscTarget>>`) disarms on hiding or parking
    ([#5992](https://github.com/scode/farhelm/pull/5992/changes)), but equal empty states or a reused numeric queue ID
    can still survive a reconnect or unavailable-host overlay
    (`review_feedback_queue/trailing-escape-frame-reuse-across-reconnect-and-overlays.md`).
  - `RenderedAsk` (permission prompts) has its own 400 ms and visibility checks, separate from `Slash` and
    `ActionFrame`, and an approval card can still cover it without moving focus (tracked in `TODO.md`).
- **"Shown" is an approximation.** GPUI can redraw a dirty window right before delivering a key, so handlers can run
  against an unpresented frame. `when_shown` (`prompt.rs`) uses `on_next_frame`, which runs _before_ a dirty window is
  redrawn and cannot prove the compositor displayed the pixels. The slash menu compensates by comparing rows, geometry,
  and two counters (`placement` and `refusals`) so A->B->A histories are not confused—while its own comments note this
  still errs at the edges.

### 2. Supervisor `/clear` lifecycle: two jobs, early commit, and muddled phase

In `crates/farhelm-supervisor/src/direct_agent/` (`acp.rs`, `runtime.rs`, and `service/core/direct_agents.rs`):

- **Two jobs in one command that almost never coincide.** `/clear` (`DirectAgentInput::NewConversation`, which is
  fieldless) always discards the entire waiting prompt queue, and opens a new conversation only if the agent is idle. In
  a live session, prompts only queue while a turn is running or a permission request is open—both of which refuse
  opening a new conversation. So in practice `/clear` either starts a new conversation with nothing to discard, or
  deletes waiting prompts (including prompts from other windows/senders) while leaving the old conversation open.
- **Three separate points of commitment.**
  1. _Discard:_ wipes the waiting FIFO immediately on a ready run, even if opening a new conversation is refused.
  2. _Identity switch:_ as soon as `session/new` returns a valid conversation ID, `new_conversation_opened` replaces the
     conversation ID, transcript, tool calls, loss state, and command list and requests a checkpoint—_before_ setting
     Guarded mode, model, or effort. There is no rollback to the old conversation after this point.
  3. _Work admission:_ Guarded mode, model, and effort are applied afterwards; held prompts wait in the same bounded
     FIFO until setup finishes.
- **One `Phase::Clearing` hides both sides of the identity switch.** `AcpState` uses a single `Phase::Clearing` before
  and after `new_conversation_opened`, maps both `Clearing` and `Ready` to viewer `Ready` (`Idle` status), and relies on
  searching pending outbound calls (`Call::NewConversation` in `clear_cut_short` and `clear_request_unsent`) to tell
  which half it is in. Meanwhile, runtime publication is held back through several separate flags (`unsaved_opening`,
  `unsaved_queue_change`, `before_clear`, `repeat_recovery_warnings`, `opening_discards`).
- **Repeated `Phase::Ready`-only exclusions and undated Guarded evidence.** Because `Clearing` is not `Ready`, guards
  built for ready sessions keep skipping `/clear`—including over-long >4 MiB notifications
  ([#6022](https://github.com/scode/farhelm/pull/6022/changes)), 256-tool running eviction
  ([#6030](https://github.com/scode/farhelm/pull/6030/changes)), and damaged tool messages
  ([#6035](https://github.com/scode/farhelm/pull/6035/changes), which centralized the `Ready`-only gate in
  `lose_kept_actions`). Likewise, [#5964](https://github.com/scode/farhelm/pull/5964/changes) failed a Guarded `/clear`
  on a mid-setup output gap, but `on_gap` skipped cutting it short when the next setup request was still unwritten
  (leaving pre-gap Guarded evidence trusted across lost output, tracked in `TODO.md` via
  [#6032](https://github.com/scode/farhelm/pull/6032/changes)).

### 3. Review-loop and spec amplification

- `review_feedback_queue/FILTER.md` drops sub-second timing races _unless_ user-owned work is lost. Because `/clear`
  permanently destroys queued prompts, every one-frame race near `/clear` escapes the filter as `highest`.
- Most recent findings were discovered by reading code and specs rather than observed user incidents ("nobody is known
  to have hit it", "cannot be timed by hand"). Adding precise prose to `R-51AQN` and `R-BWGME` for each single-cell fix
  creates new sharp boundaries for the next review pass.
- Note on what _was_ genuinely real in ordinary use (Opus's triage): `/clear` wheel-scrolled out of view still run by
  Enter; press-Undo-release; picks lost by clicking away; pasted/typed text not sent as written; `/clear` stuck refused
  after a lost setting reply; Restart racing prompts held for a clear; and `/clear` permanently discarding queued
  prompts even when used as designed.

## Design space and alternatives to investigate

Because the two-Enter completion-first menu is ruled out, the next investigation should focus on the remaining desktop
and supervisor levers—especially making mistakes recoverable, eliminating accidental default targeting of `/clear`,
centralizing shown-action authorization, and fixing the supervisor's `/clear` commitment model.

### Desktop options (given single-Enter UX stays)

1. **Make discarded prompts recoverable (cheap, high leverage).** Put prompts discarded by `/clear` into Up prompt
   history (and mention them / attachment re-attach in the notice, matching Escape and refused prompts; optionally add a
   Restore action later). This directly breaks the "permanent data loss" amplifier that turns every 1-frame menu race
   into a `highest` bug. Open questions: how to handle attachments (extend history or note re-attach) and prompts queued
   from another window or by an agent.
2. **Stop putting `/clear` as the automatic default on bare `/` (or give `/clear` its own non-default trigger /
   reordered list).** Worth evaluating alongside #1: if bare `/` does not auto-highlight a destructive command (for
   example putting non-destructive commands first, or requiring at least a prefix match rather than highlighting
   `/clear` on bare `/`, or keeping a dedicated New conversation control alongside `/clear`), single-Enter remains fast
   while eliminating accidental bare-`/` clears. Also evaluate whether an agent command named `clear` should get a
   distinct in-editor spelling (e.g., `/agent:clear` translated on send) so text alone identifies built-in vs. agent
   commands and most of `Completed` / `put_back` can be deleted.
3. **Freeze the menu's rows while it is open (or per editing step).** Snapshot the command list when the menu opens
   (only appending below if it opened before initial commands arrived, never reordering or deleting rows underneath the
   user). Verify at send time that the chosen command still exists; if withdrawn, keep the draft and attachments and
   tell the user instead of silently falling through to literal send. Eliminates moved defaults, relisted picks,
   withdrawn rows, and the entire "Choose again" refusal lifecycle—cutting a large chunk of `slash.rs` and `R-51AQN`
   while keeping single-Enter execution.
4. **Centralize authorization around one surface incarnation and one action gate (Astra's Option A / Opus's M4).**
   - Give the direct-agent surface a monotonic _incarnation_ bumped synchronously on run/attachment replacement,
     reconnect, parking, hiding, and blocking overlays (reconnect card, approval card). Late `when_shown` callbacks from
     an older incarnation cannot re-arm it.
   - Funnel Tab, Enter, click, closed-menu submit, and final command dispatch through one reducer/gate that compares the
     intended effect (including option+value IDs for settings, literal-send with attachments, or Farhelm clear) rather
     than scattering 15 ad-hoc checks across gestures.
   - Reuse the surface incarnation for Escape (closing all three open Escape reconnect/overlay cases together) and
     permission prompts.
   - Separately weigh whether vendoring real post-present frame numbering in `vendor/gpui-pre` (numbering in `draw()`,
     recording in `present()`) is worth the vendor patch maintenance vs. surface incarnation + frozen rows.
5. **Settle one explicit product rule for sub-second early input on `/clear`.** Decide once whether a fast human
   keypress on a literal `/clear` right as a reconnect lands falls under `R-5NHH8` (accepted early input) or requires a
   shown-frame gate, so future reviews stop re-litigating the boundary per gesture.

### Supervisor options

1. **Immediate correctness fixes (independent of any UX redesign).**
   - Close the Guarded `/clear` output-gap hole (`TODO.md`,
     [#6032](https://github.com/scode/farhelm/pull/6032/changes)): once a new Guarded conversation opens, any lost
     output invalidates Guarded mode evidence even if the next setup request has not been written yet (updating
     `R-BWGME`, `R-3CZP5`, and the `runtime/tests.rs` test encoding the old exception). Also decide whether a dropped
     notification that could hide a mode change should fail closed.
   - Replace `Phase::Ready`-only checks in `lose_kept_actions`
     ([#6022](https://github.com/scode/farhelm/pull/6022/changes),
     [#6030](https://github.com/scode/farhelm/pull/6030/changes),
     [#6035](https://github.com/scode/farhelm/pull/6035/changes)) and running-tool eviction with a single
     surviving-conversation predicate ("any conversation whose tool calls can still survive to ask for permission"),
     covering both stages of `/clear`.
   - Split `Phase::Clearing` internally (or via a checked projection) into _awaiting new conversation ID_ (old
     conversation can survive) vs. _configuring new conversation_ (new conversation is being set up), replacing
     scattered pending-call searches with one transition table.
2. **Candidate conversation committed last (Opus's C2; aligns with planned Codex `/clear` in
   `efforts/direct-agent-experience.md`).**
   - Keep the live conversation untouched while creating the candidate via `session/new` and running Guarded mode,
     model, and effort setup on the candidate ID (buffering updates for the candidate ID).
   - Commit in one checkpoint and publish only once setup is verified. Any failure or output loss before commit drops
     the candidate and leaves the live conversation working—eliminating `clear_cut_short`, `clear_undelivered`,
     `clear_request_unsent`, and the separate runtime withhold flags.
   - Prompts typed during a clear were intended for the new conversation; on abort, hand them back rather than sending
     them to the old conversation.
   - **Mandatory prerequisite probe:** test live Antigravity first to confirm whether it supports two open conversations
     at once and whether mode, model, and effort are strictly per-conversation rather than process-wide (if
     process-wide, configuring a candidate could mutate or weaken Guarded mode on the live conversation, making C2
     unsafe).
3. **Optional product split: separate "Discard waiting prompts" from "New conversation" (Opus's C1 / Astra's B).**
   - Undecided by the maintainer as of 2026-12-23. If adopted later: New conversation becomes idle-only with an empty
     queue, rejects new sends while switching (leaving drafts editable instead of holding them in the same FIFO), and
     Discard waiting prompts becomes its own action (optionally bound to a host-checked conversation incarnation / queue
     revision so a concurrent sender's prompt is never wiped unseen).

### Process and testing improvements noted in both assessments

- Replace case-by-case gesture prose with a small deterministic state-machine / property test table covering
  `(gesture x state change)` sequences (including `A -> B -> A`, `A -> empty`, equal labels with different origins, held
  keys, reconnects, and covers), and a driver state-machine matrix crossing pre/post ID switch x written/unwritten x
  gap/dropped/eviction/malformed x Guarded/ordinary x queued/idle.
- Consider a review-process rule: a second trailing finding of the same structural class triggers a design check rather
  than another single-cell plan.

## Open questions and things to check next

1. **Live Antigravity probe (cheap, unlocks supervisor architecture):** Does `agy acp` support two concurrent open
   conversations (`session/new` while an old conversation stays live), keep mode/model/effort strictly per-conversation,
   and let Farhelm return to the previous conversation ID? Also measure how often real agents change their slash command
   list mid-session and whether any supported agent actually advertises a `clear` command.
2. **Desktop UX choices (given single-Enter stays):**
   - Should prompts discarded by `/clear` be returned to prompt history?
   - Should bare `/` stop defaulting to `/clear`, and should an agent command named `clear` get a distinct spelling in
     the editor?
   - Should the slash menu freeze its rows while open so live metadata updates cannot shift or empty rows under a
     keypress?
   - What is the single product rule for sub-second early input on `/clear` across reconnects?
3. **Supervisor UX choice:** Keep combined `/clear` (with recoverable discarded prompts) or split queue discard from new
   conversation? And should the candidate-conversation redesign happen before implementing `/clear` for Codex?
4. **Triage of related open items to hold or bundle** (avoiding piecemeal patches before direction is settled):
   - Desktop open items: Enter running `/clear` right after an unseen reconnect (from
     [#5999](https://github.com/scode/farhelm/pull/5999/changes)), click on `/clear` under a reconnect card, first Enter
     on a just-emptied menu sending a fragment with attachments (from
     [#5998](https://github.com/scode/farhelm/pull/5998/changes)), Escape acting on a stale frame across reconnect and
     overlays (`trailing-escape-frame-reuse-across-reconnect-and-overlays.md`), dismissed pick kept after browsing
     history, and pending voice upload surviving an editor reset.
   - Supervisor open items: Guarded `/clear` output gap before an unwritten setup step (`TODO.md` from
     [#6032](https://github.com/scode/farhelm/pull/6032/changes)), lost-tool-detail checks excluding `Phase::Clearing`
     ([#6022](https://github.com/scode/farhelm/pull/6022/changes),
     [#6030](https://github.com/scode/farhelm/pull/6030/changes),
     [#6035](https://github.com/scode/farhelm/pull/6035/changes)), lost/miscounted prompts sent just before `/clear`
     (`retracting` / multiple in flight), repeated false lost-input warnings after clear, and `/clear` skipping effort
     after a bare model reply.

**Decided (2026-12-23):** don't wait for the redesign with the lost-tool-detail checks. The maintainer asked for one
small fix that covers all three causes during `/clear`, and also while a session starts or resumes (an Immediate entry
in `TODO.md`, from the review of `lost-tool-details`). The Guarded `/clear` output gap is still undecided here.

## Historical audit trail (14-day window through 2026-12-23)

- **Original model:** `acp-slash-commands`
  ([#5279](https://github.com/scode/farhelm/pull/5279/changes)–[#5281](https://github.com/scode/farhelm/pull/5281/changes)),
  `acp-clear-queue` ([#5298](https://github.com/scode/farhelm/pull/5298/changes)), `queued-prompt-delivery`
  ([#5341](https://github.com/scode/farhelm/pull/5341/changes),
  [#5348](https://github.com/scode/farhelm/pull/5348/changes),
  [#5353](https://github.com/scode/farhelm/pull/5353/changes),
  [#5360](https://github.com/scode/farhelm/pull/5360/changes),
  [#5364](https://github.com/scode/farhelm/pull/5364/changes)).
- **Persistence, selection, and recovery waves:** `clear-and-restart`
  ([#5450](https://github.com/scode/farhelm/pull/5450/changes),
  [#5451](https://github.com/scode/farhelm/pull/5451/changes),
  [#5456](https://github.com/scode/farhelm/pull/5456/changes),
  [#5464](https://github.com/scode/farhelm/pull/5464/changes)), `slash-command-selection`
  ([#5459](https://github.com/scode/farhelm/pull/5459/changes),
  [#5469](https://github.com/scode/farhelm/pull/5469/changes),
  [#5477](https://github.com/scode/farhelm/pull/5477/changes),
  [#5508](https://github.com/scode/farhelm/pull/5508/changes),
  [#5560](https://github.com/scode/farhelm/pull/5560/changes),
  [#5581](https://github.com/scode/farhelm/pull/5581/changes),
  [#5584](https://github.com/scode/farhelm/pull/5584/changes)), `direct-agent-clear-recovery`
  ([#5612](https://github.com/scode/farhelm/pull/5612/changes),
  [#5618](https://github.com/scode/farhelm/pull/5618/changes),
  [#5626](https://github.com/scode/farhelm/pull/5626/changes),
  [#5627](https://github.com/scode/farhelm/pull/5627/changes),
  [#5645](https://github.com/scode/farhelm/pull/5645/changes)), `direct-agent-slash-menu-origin`
  ([#5614](https://github.com/scode/farhelm/pull/5614/changes),
  [#5619](https://github.com/scode/farhelm/pull/5619/changes),
  [#5631](https://github.com/scode/farhelm/pull/5631/changes),
  [#5646](https://github.com/scode/farhelm/pull/5646/changes),
  [#5649](https://github.com/scode/farhelm/pull/5649/changes)), `hidden-clear-history`
  ([#5742](https://github.com/scode/farhelm/pull/5742/changes)).
- **Recent slash/presentation/clear wave:** [#5955](https://github.com/scode/farhelm/pull/5955/changes),
  [#5956](https://github.com/scode/farhelm/pull/5956/changes),
  [#5957](https://github.com/scode/farhelm/pull/5957/changes),
  [#5960](https://github.com/scode/farhelm/pull/5960/changes),
  [#5964](https://github.com/scode/farhelm/pull/5964/changes),
  [#5971](https://github.com/scode/farhelm/pull/5971/changes),
  [#5988](https://github.com/scode/farhelm/pull/5988/changes),
  [#5991](https://github.com/scode/farhelm/pull/5991/changes),
  [#5992](https://github.com/scode/farhelm/pull/5992/changes),
  [#5994](https://github.com/scode/farhelm/pull/5994/changes),
  [#5998](https://github.com/scode/farhelm/pull/5998/changes),
  [#5999](https://github.com/scode/farhelm/pull/5999/changes),
  [#6002](https://github.com/scode/farhelm/pull/6002/changes),
  [#6022](https://github.com/scode/farhelm/pull/6022/changes),
  [#6026](https://github.com/scode/farhelm/pull/6026/changes),
  [#6028](https://github.com/scode/farhelm/pull/6028/changes),
  [#6030](https://github.com/scode/farhelm/pull/6030/changes),
  [#6032](https://github.com/scode/farhelm/pull/6032/changes),
  [#6035](https://github.com/scode/farhelm/pull/6035/changes).
- **Prior architectural context:** `lore/2026-12-22-structural-improvement-assessment.md` (earlier decision against a
  global shown-state owner and a large driver rewrite; revisit in light of the continued churn above) and
  `efforts/direct-agent-experience.md` (planned Codex `/clear` design using separate candidate IDs).

## Reassessment guidance

NOTE: This was written on 2026-12-23, before the direction was settled. The questions to ask now are in "Direction
settled on 2026-12-24".

Uncertainty is high right now: the two-Enter desktop option is ruled out, the queue-discard split is undecided, and live
Antigravity multi-conversation semantics are unverified. Do not queue a broad stack of implementation plans yet. In the
next sitting with the maintainer, start by (a) settling the desktop UX questions above (recoverable discards, bare-`/`
default, frozen menu rows, surface-incarnation gate), (b) running the small live Antigravity probe on two open
conversations and per-conversation mode/model/effort, and (c) deciding whether to land the two narrow supervisor
correctness fixes (Guarded `/clear` output gap and surviving-conversation tool-loss predicate) right away while the
larger redesign is settled.

## Review of stop-first-then-clear

Reviewed 2026-12-27 ([#6721](https://github.com/scode/farhelm/pull/6721/changes),
[#6722](https://github.com/scode/farhelm/pull/6722/changes),
[#6723](https://github.com/scode/farhelm/pull/6723/changes)). Targeted stops by on-screen identity, Escape-to-idle
behavior, and non-discarding `/clear` all landed as planned. Approved, adopting confident non-screen-reader council
follow-ups (disconnected-stop warning, visible Stop turn control, and auto-clearing `/clear` refusals once the blocking
obstacle ends). Effort decision: **Continue** by letting the already-queued, now-unblocked `direct-agent-codex` plan run
next, with no new effort TODOs captured here and background Antigravity `/clear` kept unplanned in Near term until Codex
lands and live Antigravity multi-conversation isolation is checked.

## Review of keep-typed-messages

Reviewed 2026-12-27 ([#6763](https://github.com/scode/farhelm/pull/6763/changes),
[#6766](https://github.com/scode/farhelm/pull/6766/changes),
[#6769](https://github.com/scode/farhelm/pull/6769/changes),
[#6770](https://github.com/scode/farhelm/pull/6770/changes),
[#6771](https://github.com/scode/farhelm/pull/6771/changes),
[#6773](https://github.com/scode/farhelm/pull/6773/changes)). Host-side per-ID message tracking and the single desktop
outbox removed all old message-fate guesswork, meeting the effort's reassessment check. Approved, adopting the confident
council follow-up to prevent a message held during `/clear` from landing in a later conversation after a disconnect and
a second `/clear` from another window. Shared effort decision: **Continue** as recorded under `stop-first-then-clear`.

## Review of slash-menu-keeps-the-pick

Reviewed 2026-12-27 ([#6812](https://github.com/scode/farhelm/pull/6812/changes),
[#6821](https://github.com/scode/farhelm/pull/6821/changes)). Draft-recorded picks and frozen open menu rows removed the
old slash-menu guessing machinery and cut `R-51AQN` from roughly 4,000 words to under 1,000, meeting the effort's second
reassessment check. Approved, adopting the confident council follow-up so pressing Enter on bare `/model` or `/effort`
reopens the choice list after an earlier Escape and explains why when no choices can open. Shared effort decision:
**Continue** as recorded under `stop-first-then-clear`.

## Review of antigravity-background-clear

[#7631](https://github.com/scode/farhelm/pull/7631/changes), [#7634](https://github.com/scode/farhelm/pull/7634/changes)

`/clear` in Antigravity (Farhelm) sets up the new conversation beside the old one and switches once it is ready. If that
fails, or the user presses Escape, the old conversation stays. Before, a Guarded session could fail for good when the
agent didn't confirm that it would ask for permission.

Approved 2027-01-02, leaving both leftovers as landed on the council's confident advice. Restart looks at only the first
64 models that an agent offers. A chat whose saved copy stays over the size limit stops, and Restart then refuses too.
No agent is known to come near either limit.

The maintainer finished the effort the same day. All five steps have landed. This is how the two questions for
reassessment came out:

- The failures found while building the last step were ordinary setup bugs, not wrong guesses about messages, commands
  or stops.
- `R-51AQN` is at about 1,800 words again, counting its test references, mostly because of features added since. It was
  under 1,000 after `slash-menu-keeps-the-pick`. I don't know whether that count included the references.

Open reports on `/clear`, the slash menu and Escape stay in `review_feedback_queue/` and are triaged one by one. The
council found no single cause behind the ones it read. Reopen the effort if the chat view starts misjudging messages,
commands or stops as a pattern again.
