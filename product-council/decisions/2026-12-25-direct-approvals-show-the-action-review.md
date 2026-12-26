# Follow-ups after making chat approvals show the full action

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of direct-approvals-show-the-action
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent changes to Farhelm's chat interface made permission requests show the full action and answer choices (or cancel
with a warning when anything cannot be shown), warned every time a damaged permission or form question was ignored and
let one press of **Interrupt** end a stuck turn in Farhelm without waiting for the agent, refused sessions when an agent
answers with an incompatible chat-protocol version or opens a different conversation than requested, kept your chosen
effort level after a model change, and marked running steps as cancelled when an agent ends or fails to start. Six
follow-up questions came out of reviewing these changes:

1. **Missing active effort or model fallback:** When an agent in the chat interface lists its available effort levels
   (or models) without telling Farhelm which one is currently active, Farhelm assumes the first listed choice is already
   active, displays it beside the prompt, and remembers it across **Restart**. Later, when Farhelm tries to apply your
   chosen effort or model automatically (on launch, **Restart**, `/clear`, or after a model change), it skips sending
   that choice if it happens to match the assumed first choice, so the session can quietly run at a different effort or
   model than shown. Should Farhelm leave this as it is unless a real agent omits its active setting, fix only effort
   after a model change, or stop assuming the first listed choice across all agent-reported settings (model, effort, and
   permission mode)?
2. **Pre-update saved conversations with stuck running steps:** Going forward, when a chat agent ends or fails to start,
   Farhelm marks any still-running steps in the conversation as cancelled. If a session's agent had already ended or
   failed to start under an older version of Farhelm before updating, however, its saved conversation can keep showing
   an old step as running until you press **Restart** (and some failed starts do not offer **Restart**). Should Farhelm
   leave pre-update saved conversations as they are, or also mark any remaining unfinished steps as cancelled whenever
   an already-ended or failed conversation is opened?
3. **Permission answer choice with a missing or blank name:** Farhelm now cancels a permission request with a warning
   when its answer options cannot be shown in full. However, if an agent sends an answer choice whose label is missing,
   empty, or made only of spaces, Farhelm still shows a button with a blank label. Should Farhelm leave this as it is,
   cancel any permission request that includes a blank-named answer choice (including saved requests restored after an
   update), or run a broader audit of all visible approval labels?
4. **Repeated running steps losing their kind or keeping older values on unreadable details:** Instead of sending an
   ordinary progress update for a step that is already running, an agent can occasionally announce that same running
   step a second time as if it were starting fresh. Permission requests about that step already keep earlier details and
   cancel if any detail is unreadable. In the chat conversation itself, two display gaps remain: (a) if the repeat omits
   what kind of step it is (such as a command rather than a file read), the entry falls back to a generic "tool" label
   instead of showing it as a command—losing its icon, its specific label, its count in the group summary (such as how
   many commands ran), and command-specific cues such as "exit unknown" on completion; and (b) if the repeat includes a
   detail sent in an unexpected format Farhelm cannot read, the entry quietly keeps showing the older value instead of
   noting that part of the update was unreadable. Should Farhelm leave both as they are, fix only the unreadable-detail
   display, or fix both (either now or alongside an already-recorded bug where a repeated running step leaves its
   earlier copy stuck showing as running)?
5. **Damaged permission or form question that opens like an ordinary update:** Behind the scenes, a chat agent sends one
   structured message per line. Ordinary status updates open with a message type and carry no identifying number (they
   do not expect a reply), while permission requests and form questions carry both a request type (identifying them as a
   permission or form prompt) and an identifying number so Farhelm can send your answer back. Normally that identifying
   number comes first, so even if the rest of the line is damaged, Farhelm recognizes it as a lost question, warns you
   every time, and lets one press of **Interrupt** end the stuck turn in Farhelm without waiting for the agent. However,
   if a damaged line opens with the request type and puts its identifying number after the damaged body (so its opening
   looks like an ordinary update)—or puts a question after an ordinary update on the same line—Farhelm currently
   mistakes it for unrecognized stray output: the stray-output warning stops appearing after three messages, and
   pressing **Interrupt** only asks the agent to cancel without ending the turn in Farhelm if the agent stays stuck
   waiting. Should Farhelm leave how it tells damaged questions apart from stray output as it is, warn on every damaged
   message that begins like an ordinary update, or recognize damaged permission and form questions specifically while
   leaving ordinary damaged updates unchanged?
6. **Anything else needed now that these changes are in place:** Considering everything in these recent changes, does
   anything else need a fix or follow-up beyond questions 1–5?

## As the user

1. I pick a model and an effort level—say, High effort for a hard task—because they affect speed, cost, and answer
   quality. Farhelm displays that setting beside the prompt, so I trust the agent is using it. If an agent lists its
   choices without saying which one is active, Farhelm guesses the first listed choice, skips automatically sending my
   selection when it matches that guess (on launch, **Restart**, `/clear`, or a model change), and carries that guess
   into **Restart**—leaving the session quietly running at the wrong effort or model with no visible sign. (Explicitly
   running `/model` or `/effort` still sends my choice, but I would have no reason to try that if the label beside the
   prompt already looks right.) Still, no supported agent is known to omit its active effort or model today.
2. I update Farhelm and open an older chat session whose agent already ended or failed to start last week. The
   conversation says the agent ended, yet a command inside it still says it is running. I might look twice and wonder
   whether something is still running on the host, and I should not have to press **Restart** (which some failed starts
   do not even offer) just to read an old failure. In practice, steps running during normal turns were already closed
   when an agent ended before this update, so this only happens if an agent reported a step while idle between turns or
   while starting up before a failure under an older version—something no supported agent is known to have left behind.
3. An agent asks to run a command or edit a file. The approval bar shows **Allow**, an empty button with no label next
   to its shortcut key, and **Reject**. I have no way to tell whether clicking that blank button or pressing its number
   grants permission once, grants it permanently, or denies the request. I would rather Farhelm cancel the request and
   tell me it was unusable so the agent has to ask again.
4. I expand the steps behind an answer to check what the agent ran. If the agent announced a running command a second
   time without restating its kind, the entry turns into a generic "tool" label, drops out of the command count, and
   loses the "exit unknown" label when it finishes without a known exit code—making an uncertain command look as if it
   succeeded. Meanwhile, if that repeat includes a detail in an unexpected format Farhelm cannot read, the entry keeps
   showing an older path or output as if it were the latest result. Permission approvals are already protected against
   unreadable details, and no supported agent is known to repeat running steps like this.
5. I leave an agent working and return to a session that looks busy but has made no progress. Because three stray-output
   messages already appeared earlier in the session, there is no new warning explaining why it stalled. I press
   **Interrupt** expecting to free the session, but Farhelm only asks the agent to cancel and stays busy—leaving me
   guessing whether I need **Stop** or **Restart**, even though Farhelm is supposed to warn me and let one press of
   **Interrupt** end the turn in Farhelm when a question is lost.
6. Three concrete gaps remain in these changes. First, behind the scenes every permission button carries an identifier
   that Farhelm sends back to the agent when I click it; if an agent leaves an identifier blank or gives two differently
   labelled choices (such as **Allow** and **Reject**) the same identifier, clicking **Reject**—even on a saved request
   restored after an update—could send **Allow**'s identifier back to the agent. Second, when I press **Restart** or
   open a specific conversation by entering its ID under **Restart with…**, an agent is allowed to omit its conversation
   identifier (Farhelm assumes it stayed on the requested conversation), while an empty identifier is refused; today,
   however, if the agent returns an explicit value in a format Farhelm cannot read (something other than text), Farhelm
   quietly treats it as omitted instead of refusing the start. Third, because this update tightened startup version and
   conversation checks without ever running against real Antigravity, I want Farhelm checked once against real
   Antigravity (start, send a turn, **Restart**, and send another turn to confirm it continued the same conversation)
   before the next release so updating does not unexpectedly refuse to restart my existing sessions.

## Decision

1. **Missing active effort or model fallback — tentative:** Recommendation (two of three members): leave this as it is
   for now unless a real agent actually omits its active setting, respecting the maintainer's 2026-12-21 decision not to
   spend work on this hypothetical missing-setting case; if a real agent ever omits its active setting, fix model and
   effort together so Farhelm treats an omitted active value as unknown instead of guessing the first listed choice
   (permission mode already treats a missing value as unknown). Fixing only effort after a model change was turned down
   by all three members because model and effort share the same fallback across launch, **Restart**, `/clear`, and model
   changes. One member recommends fixing model and effort now (and double-checking permission mode) so Farhelm sends
   your choice unless the agent explicitly confirmed it is active and omits unconfirmed values beside the prompt.
   - _Limits:_ If an agent omits which effort or model is active, Farhelm could display the assumed first choice beside
     the prompt, save that guess for **Restart**, or quietly skip automatically sending your chosen model or effort when
     it matches that guess (avoidable by supporting an "unknown" active setting beside the prompt, in saved sessions, on
     **Restart**, and after `/clear`; small according to the majority because no supported agent is known to omit its
     active setting and explicitly running `/model` or `/effort` still sends your choice, while the dissenting member
     considers the silent mismatch worth fixing now under later 2026-12-24 decisions that Farhelm should not silently
     fail or guess). Even if fixed, an agent that never states its active setting leaves Farhelm unable to show an
     active value beside the prompt until the agent reports one or you pick one (necessary: the agent never stated it).
2. **Pre-update saved conversations with stuck running steps — tentative:** Recommendation (two of three members): leave
   pre-update saved conversations as they are, since sessions that end or fail after updating already close all running
   steps and no supported agent is known to have left a stuck step behind. One member recommends marking any remaining
   unfinished steps as cancelled whenever Farhelm displays a conversation whose agent has definitively ended or failed,
   reusing the same display rule that already closes unfinished steps when you press **Restart** (without changing how
   saved sessions are stored and without touching temporarily disconnected sessions).
   - _Limits:_ A pre-update session that ended or failed with a step started while idle between turns or during a failed
     startup keeps showing that step as running until you press **Restart**, or permanently if that failed start does
     not offer **Restart** (avoidable by closing unfinished steps when loading or displaying an ended or failed session;
     small according to the majority because nothing is lost, the conversation already shows the agent ended, no
     supported agent is known to have left such a step, and the number of pre-update sessions can only shrink). Even if
     fixed, marking an old step cancelled cannot tell you whether the command finished or left a background process
     running (necessary: Farhelm never received that outcome).
3. **Permission answer choice with a missing or blank name — confident:** Fix this in a small follow-up: cancel any
   permission request that includes an answer choice whose label is missing, empty, or made only of spaces, with a
   warning explaining why, matching how Farhelm already handles unreadable or over-long answer choices. Apply the same
   check to permission requests restored from saved sessions (cancelling the unusable request while leaving the rest of
   the conversation open). Making up a button label from the choice's underlying action type (such as "allow once" or
   "reject", which agents send alongside the button's visible label) was turned down because the agent may have meant
   something broader than Farhelm's guessed wording, and a broad audit of all visible approval labels was turned down
   because permission-request checks already reject missing, unreadable, over-long, or too many answer choices and
   display invisible characters explicitly.
   - _Limits:_ If an agent sends a permission request containing an unnamed or blank choice, the whole request is
     cancelled even if the other buttons are readable, and you have to ask the agent to try again (necessary: only the
     agent knows what the blank choice meant, and hiding that button could conceal the choice you wanted). Separately,
     if an agent sends a permission prompt whose heading is made only of spaces, that heading still appears blank
     instead of showing Farhelm's default "The agent asks for permission" heading (easy to avoid; small because no agent
     is known to send one and the action details remain visible).
4. **Repeated running steps losing their kind or keeping older values on unreadable details — tentative:** All three
   members agree against starting a standalone project now, with two 2–1 recommendations on the two halves:
   - _Preserving the step's kind (2–1 recommendation):_ Do not start separate work now, but when the already-recorded
     bug where a repeated running step leaves an earlier copy stuck showing as running is fixed, have the repeat update
     the existing entry and keep its original kind (preserving its icon, specific label, command/group summary count,
     and "exit unknown" cue on completed commands). One member recommends leaving kind preservation alone until a real
     agent repeats running steps without naming their kind, or until that bug is actually scheduled.
   - _Marking unreadable details in chat entries (2–1 recommendation):_ Leave unreadable-detail chat markers alone until
     a real agent triggers them, since permission approvals already cancel safely and marking unreadable details cleanly
     requires new chat-view wording and indicators across both repeated step announcements and ordinary progress updates
     on a step. One member recommends marking unreadable replacement details (in both repeats and ordinary progress
     updates) inside that same repeated-step fix so older output is never mistaken for the latest result.
   - _Limits:_ Until that repeated-step bug is fixed (or if it is dropped), a repeated running step that omits its kind
     can lose its icon, specific label, summary count, and "exit unknown" cue (avoidable by updating the existing entry,
     keeping its kind, and remembering that kind when you reopen or reconnect to the session; small today because no
     supported agent is known to send such repeats). A chat entry can also keep showing an older detail when a repeat or
     progress update includes an unreadable detail without saying part of the update was unreadable (avoidable by adding
     an unreadable-detail notice to chat entries; small according to the majority because no supported agent is known to
     send one and approvals already cancel).
5. **Damaged permission or form question that opens like an ordinary update — confident:** Fix this in a small
   follow-up: recognize damaged permission requests and form questions by their request type even when their identifying
   number comes after their body, give them the usual uncapped unreadable-message warning, and let one press of
   **Interrupt** end the affected turn in Farhelm without waiting for the agent, while leaving ordinary damaged updates
   unchanged. (One member also suggests treating trailing data after a complete ordinary update on the same line as a
   damaged message, catching two messages glued onto one line with no false positives on ordinary updates.) Treating all
   ordinary damaged updates as lost questions or scanning damaged message text for question markers was turned down
   because Farhelm's lost-question recovery clears pending approvals and marks a turn uncertain; file contents or
   command output inside a damaged update could therefore trigger false warnings, clear unrelated waiting approvals, or
   interrupt **Restart** while the agent replays past conversation history as ordinary updates.
   - _Limits:_ Farhelm cannot recover or safely answer a damaged question, so you still have to ask the agent to try
     again (necessary). A damaged request arriving while the session is idle between turns has no turn to interrupt and
     may still need **Restart** (necessary). If the request type itself is damaged, or if a second question is glued
     after corruption inside an ordinary update's body, Farhelm still cannot reliably separate it from an ordinary
     damaged update without risking false disruptions on file or command output (necessary; the narrower case of
     trailing data after a complete update is avoidable with the trailing-data check above, and both remain small
     because no supported agent is known to emit them).
6. **Anything else needed now that these changes are in place — confident:** Take three follow-up actions beyond
   questions 1–5:
   1. Cancel any permission request whose answer choices have missing, empty, or duplicate agent answer identifiers,
      including on saved requests restored after an update (do this alongside question 3's blank-name check).
   2. Refuse a **Restart** or opening a specific conversation by ID when the agent returns an explicit unreadable
      (non-text) conversation identifier instead of treating it as omitted.
   3. Run a two-turn check against real Antigravity (start a session, send a first turn, press **Restart**, and send a
      second turn to confirm it continued the same conversation) once before the next release, with the maintainer's
      opt-in since it uses paid model quota. All three members agree the other remaining leftovers need no separate
      work: unanswered form questions saved before the update still being shown without being cancelled after upgrading
      (unlike saved permission requests, because these changes fixed permission approvals rather than forms), older
      short lowercase warning messages next to newer full-sentence warnings, Farhelm tracking at most 256 simultaneously
      running steps (dropping tracking of the oldest ones beyond that), refusing chat-protocol version numbers written
      with decimals like `1.0` instead of whole numbers like `1`, and minor wording tweaks in the draft release notes
      (which get rewritten before release).
   - _Limits:_ A permission request with missing or duplicate answer identifiers is cancelled and must be asked again,
     and an unreadable conversation identifier refuses the start until the agent returns a usable answer (necessary:
     Farhelm cannot proceed safely without unambiguous identifiers). A pre-release live Antigravity check cannot
     guarantee compatibility with future Antigravity updates (necessary). Older short lowercase warning messages, the
     256 simultaneous running-step limit, and draft release-note phrasing remain until handled separately or before
     release (avoidable, small).

## Why

1. In `crates/farhelm-supervisor/src/direct_agent/acp.rs`, `config_options()` falls back to `choices.first()` whenever
   `currentValue` is missing or null for every non-mode setting—affecting both model and effort across launch, Restart,
   `/clear`, model changes, `SessionMeta`, saved checkpoints, Restart's `active_choices`, and the prompt strip
   (`current_setting`), and already requiring the `fill_unstated_current` workaround. Permission mode
   (`mode_from_config_options`) already uses `Option<String>` and requires an explicit active value. On 2026-12-21
   (`efforts/direct-agent-experience.md`), the maintainer explicitly ruled not to spend work on four hypothetical
   defensive checks, including the missing-`currentValue` fallback (confirming an earlier 2026-12-12 triage decision).
   Two of those four checks were reopened on 2026-12-24 alongside general rulings against silent failures and guessing,
   but `missing-currentValue` was not reopened and no shipped agent is known to omit it. Supporting an unstated
   `current` cleanly touches `SessionMeta`, checkpoints, Restart carry-over, `/clear`, and the prompt strip; the
   majority judged that work should wait unless a real agent triggers it or the maintainer overrides the 2026-12-21
   ruling, whereas Member C judged the 2026-12-24 silent-failure rulings strong enough to outweigh that cross-layer
   cost.
2. Before this update, steps running during normal turns were already closed when a turn ended or an agent exited. Only
   an agent that started a step outside a turn (between turns or during a startup that then failed) under an older
   version could leave a stuck running step in saved history, and no shipped agent is known to do either. Member B
   avoided a checkpoint migration in round 2 by proposing a desktop display rule shared with the existing Restart
   separator cleanup—which would also cover visible steps that fell past the supervisor's 256-step tracking limit and
   failed starts that offer Replace instead of Restart. Members A and C still judged that adding lifecycle-closing
   special cases to either `Core::restore` (where an agent whose ending has not yet been read must not be mistaken for
   ended) or the desktop renderer adds risk to delicate restore/display code for an unseen, shrinking one-time upgrade
   edge case with no data loss or security impact.
3. Permission approvals are a security boundary: an unlabelled button can grant permanent permission without showing
   what the user agreed to, violating the maintainer's 2026-12-24 rulings regardless of rarity. In `acp.rs`,
   `AcpPermissionOption` uses `#[serde(default)]` and `null_as_default`, so missing, null, empty, or whitespace-only
   `name` values pass parsing; `on_request` checks `MAX_KEPT_LABEL` but not blankness, and `view.rs` draws
   `option.label` verbatim. Rejecting blank names via the existing `blank_placeholder(&option.name).is_some()` check in
   `on_request`—and applying the same rejection to restored requests without refusing to load the session—is a tiny fix
   beside the existing cancellation reasons.
4. Members B and C verified in code (`start_tool`, `work.rs`, `transcript.rs`) that losing `ToolKind` changes more than
   an icon: it alters the row's verb prefix (`run`/`read` to `tool`), work-group counts, and a completed command's
   `"exit unknown"` cue and open-on-cancel behavior. Member B also noted that a repeated start can arise when an
   approval introduces a step before the agent announces it, connecting directly to the open review finding
   `repeated-call-start-stays-running.md` (where a repeated `tool_call` adds a new row and leaves the earlier row
   running forever). Members A and B agreed that preserving `ToolKind` when fixing that repeated-row bug is cheap
   (updating the existing row where the earlier kind already lives, or preserving it on `CallRef` across reconnects),
   while Member C preferred waiting until a real agent sends sparse repeated starts or that finding is actually taken
   up. On unreadable fields, `tool_call_update` already leaves earlier chat values intact on wrong-type JSON fields
   (valid arrays with unshowable content blocks already replace the old body), and approvals already cancel safely;
   Members A and C judged new supervisor-to-app signals and UI markers across `start_tool` and `update_tool` premature
   for unseen malformed JSON, whereas Member B would include them in the same repeated-row follow-up.
5. **Brief correction verified in code:** The brief understated the impact by stating that **Interrupt** still recovers
   under Option A. In `crates/farhelm-supervisor/src/direct_agent/acp.rs` (`on_line`, lines 5303–5355), when
   `Envelope::is_notification()` returns true, `on_line` calls `noise()` and skips `on_gap`, so `turn.uncertain` stays
   false—meaning `CancelTurn` only sends `session/cancel` and will not end the turn locally if the agent stays stuck
   waiting, breaking #6272's recovery promise and leaving only Stop or Restart. Field order alone (`id` after `params`)
   is valid JSON rather than a second protocol error, and `Envelope::visit_map` already parses `"method"` ahead of
   `"params"` before discarding it. Recognizing `session/request_permission` and `elicitation/create` there takes a few
   lines, requires no scanning of damaged payload or diff text, protects both damaged and over-4 MiB lines, and leaves
   ordinary `session/update` notifications (including `session/load` replay) untouched. Member C noted that checking for
   trailing non-whitespace bytes after a complete JSON notification in `on_line` also catches glued multi-message lines
   in a few lines with zero false positives.
6. All three follow-up items checked out in the code and report:
   - **Missing, empty, or duplicate `optionId`:** Verified in `acp.rs` (lines 1425–1432, 4107–4115, 4287–4299).
     `AcpPermissionOption` defaults missing or null `optionId` to `""`, `fits_agent_id("")` returns true, and
     `on_request` assigns distinct local IDs (`o0`, `o1`), bypassing the desktop's duplicate-ID check while still
     sending back the agent's original `acp_id`. Two differently labelled choices sharing an `acp_id` let clicking
     Reject—including on a restored refusal-only request from an older saved format—send Allow's ID. That is a real
     security-boundary gap trivially fixed beside Q3.
   - **Non-text `sessionId`:** Verified in `acp.rs` (lines 2258–2280, 6035–6049). `session_result` collapses a
     non-string JSON `sessionId` to `None`, which `opened` accepts as continuing the conversation on resume or load even
     though `""` is rejected. Failing on any explicit non-null, non-string `sessionId` is a few lines and matches
     #6249's contract.
   - **Pre-release live Antigravity check:** This plan tightened `initialize` `protocolVersion` and conversation-ID
     checks without running a live agent. Running the existing two-turn `acp_base` check (which verified Antigravity
     1.6.1 before these changes) once before release cheaply guards against locking users out of real Antigravity
     sessions, requiring maintainer opt-in because it spends vendor usage.

## Where the members differed

- **Q1:** In round 1, A chose Option A (confident) while B and C chose Option C (confident), pointing out that model and
  effort share the same fallback. After the chair verified the maintainer's 2026-12-21 ruling on `missing-currentValue`
  in `efforts/direct-agent-experience.md` for round 2, B moved confidently to Option A (also noting the earlier
  2026-12-12 triage decision), A held Option A but lowered confidence to `unsure` because the silent failure reaches
  model selection and Restart and the 2026-12-21 and 2026-12-24 rulings pull in opposite directions, and C held Option C
  while lowering confidence to `unsure` for the same reason. Result: 2–1 tentative for Option A (A unsure, B confident,
  C unsure).
- **Q2:** In round 1, A and C chose Option A (confident) while B chose Option B (confident), noting that some failed
  starts do not offer Restart and that closing unfinished steps on load also handles steps beyond the 256-step tracking
  limit. In round 2, B held confidently to Option B while shifting the mechanism to a desktop display rule shared with
  Restart (avoiding a checkpoint migration). A and C acknowledged both points, but held confidently to Option A because
  normal mid-turn steps were already closed before the update, no shipped agent is known to have left a stuck step, and
  neither restore nor rendering should take on extra lifecycle rules for a shrinking unseen edge case. Result: 2–1
  tentative for Option A.
- **Q3:** Settled in round 1: all three members agreed unanimously and confidently on Option B with no avoidable limit
  that matters, so Q3 did not enter round 2. (C noted as a small avoidable limit that a whitespace-only request title
  still renders blank.)
- **Q4 (chair correction on script comparison):** In round 1, A and C chose Option A (confident) while B chose Option C
  (confident), showing that losing `ToolKind` also hides `"exit unknown"` on completed commands and ties into the open
  finding about repeated rows staying stuck running. In round 2, all three opposed starting a standalone project now,
  but picked three different option labels: A moved to `other` (confident: preserve `ToolKind` when fixing the existing
  repeated-row finding, leave unreadable-field chat markers alone), B held Option C (confident, while agreeing against a
  standalone project and folding both halves into the repeated-row follow-up), and C held Option A (confident: leave
  both until a real agent triggers them or that finding is taken up). Because the script compares option letters only
  (`other` vs `C` vs `A`), it reported `no majority` (`deadlocked`). The chair corrected Q4 to `tentative`: all three
  oppose standalone work now, 2–1 (A and B) recommend preserving step kind inside the existing repeated-row follow-up,
  and 2–1 (A and C) recommend leaving unreadable-field chat markers alone unless a real agent sends one.
- **Q5 (chair correction on script comparison):** In round 1, A and C chose Option A (confident) out of concern that
  changing classification would scan damaged payloads or disrupt ordinary damaged updates (though C caught the
  `turn.uncertain` / Interrupt gap in code), while B chose `other` (confident), proposing the narrow request-method
  check (`session/request_permission` / `elicitation/create`) and also catching the Interrupt gap. After the chair
  verified the Interrupt gap for round 2, A and C both moved to `other` (confident) and converged on B's exact
  request-method fix, with C also suggesting treating trailing non-whitespace bytes after a complete notification on the
  same line as a damaged message. Because the script treats every `other` vote as distinct and reported `no majority`
  (`deadlocked`), the chair corrected Q5 to `confident`: all three converged confidently on the same fix with no
  avoidable limit that matters.
- **Q6:** In round 1, the three members split: A chose Option B for the pre-release live Antigravity check, B chose
  Option B for the duplicate/missing `optionId` and non-text `sessionId` checks, and C chose Option A (nothing else
  needed). After the chair verified B's `optionId` gap in code for round 2, all three converged unanimously and
  confidently on Option B with the exact same three actions. Result: unanimous confident decision for Option B.

## Members' answers

### Q1: A, first answer

#### As the user

I pick High effort for Antigravity because the task is hard. If Farhelm ran it at Low without a word, I'd be annoyed,
and I probably couldn't tell why the work was poor. But this only happens if the agent lists its efforts without saying
which is active. I can't describe a session today where that happens.

#### Decision

Leave it. If a real agent ever omits its active effort, treat that as a bug and fix it then, for model and effort
together.

#### Why

On 2026-12-21 the maintainer ruled on exactly this. `efforts/direct-agent-experience.md` says to spend no work on four
hypothetical checks, including the "missing-`currentValue` fallback". Two of the four were reopened on 2026-12-24; this
one wasn't. The plan's report says no decision covers it, and the brief repeats no such ruling, so both missed this.

The fix that landed covered agents that answer a model change without listing settings. This case needs a list that
leaves out which value is active.

It is also more than a one-line fix. Farhelm always records some active value, shows it beside the prompt, saves it and
reuses it at Restart. "Unknown" would have to work in all of those places. Permission mode, where a wrong guess is
dangerous, already treats a missing value as unknown.

#### What the user would still run into

- With such an agent, the session could run at another effort or model, and Farhelm would show the wrong one. Avoidable
  by supporting "unknown". Small, because no known agent does this, and choosing the value with `/effort` or `/model`
  still sends it.

#### Doubts

The failure would be silent, which weighs against leaving it. While checking history I also opened a few council records
that had been removed from this copy as unreviewed, including one on unseen agent behavior. I rely only on the effort
file.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I choose High effort for a hard task. If the agent actually ran at Low while Farhelm showed the wrong level, I'd be
annoyed and probably never find out why. But this needs an agent that lists its efforts or models without saying which
is active, and I can't name one.

#### Decision

Leave it until a real agent omits its active setting. Then fix model and effort together, so Farhelm shows "unknown"
instead of guessing.

#### Why

The maintainer ruled on this exact case on 2026-12-21: spend no work on it. The later rulings against silent failures
are general, and no new fact about a real agent has appeared since.

If it is fixed, B and C have the right scope. The cause is shared by model and effort, so fixing effort alone would be
wrong. Permission mode needs no work, because it already treats a missing value as unknown.

The cost is moderate. "Unknown" would have to work on screen, in saved sessions, at Restart and after `/clear`.

#### What the user would still run into

- With such an agent, a session could run at another model or effort than Farhelm shows. Avoidable by supporting
  "unknown". Small, because no known agent does this, and choosing the value with `/model` or `/effort` still sends it.

#### Doubts

The maintainer's specific ruling and their later general ones point in different directions. Two of the four checks
named in that ruling were later reopened. Only the maintainer can say whether this one should be too.

#### What changed

My option didn't, but my confidence did. B and C are right that the failure is silent, reaches the model and can be
saved for Restart. That makes it a closer call than I first said. It doesn't entitle us to override a ruling on this
exact case.

Option: A Confidence: unsure Limits: small

### Q1: B, first answer

#### As the user

I choose a model and low effort for a quick task. Farhelm shows low effort, so I assume that's what I'm getting. If the
agent is actually using high effort, I might notice the delay or the cost, but I'd have little reason to suspect my
choice never reached it. I'd expect the same settings to survive Restart and `/clear`.

#### Decision

Make a small follow-up covering model, effort and permission mode. Send a choice unless the agent has established that
it's already active, and never display or remember a menu default as though the agent reported it.

#### Why

The same mistake affects the model. Both settings use the first choice when the active value is missing, and both can
skip sending a choice on that basis. The guessed value can also become part of the pair saved for Restart.

Permission mode already has a separate reader that requires an explicit active value for Guarded. Keep that distinction
and verify it alongside the other two.

There's no reason to wait for a wider redesign. The important distinction is between an agent listing a choice and
accepting a request to use it. A successful answer to a change Farhelm actually sent is stronger evidence than the
choice's position in a menu.

#### What the user would still run into

An agent that never reports its active setting can leave Farhelm unable to verify it. Farhelm should say so. Older saved
choices may already contain guesses that can't be distinguished from genuine selections.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q1: B, final answer

#### As the user

I choose High effort for a difficult task. Farhelm shows High beside the prompt, so I trust that the agent is using it.
If the answer disappoints me, I'd have no reason to suspect my choice never reached the agent. I'd care even more if the
same thing happened with an expensive model.

#### Decision

Leave this alone for now. If a supported agent starts leaving out its active settings, fix model and effort together,
including what Farhelm displays and remembers.

#### Why

The maintainer specifically declined this work twice. The December 12 triage considered both the misleading display and
the possibility of carrying an invented choice into a new conversation. The December 21 decision retained that position.
The December 24 reversal explicitly covered two other items.

The later ruling against silent failures makes a strong case for fixing this if it occurs. But the agent is supposed to
supply the active value, and there's still no evidence of a shipped agent omitting it.

Supporting an unknown value properly affects the menus, saved state, Restart and `/clear`. Dropping the setting entirely
would be cheaper but would also prevent users from choosing it. Permission mode already has the stricter handling it
needs.

#### What the user would still run into

An agent that omits its active setting could leave Farhelm showing, saving or silently skipping the wrong choice.
Supporting an unknown active value would prevent this. Small given the required agent behavior and lack of observed
cases.

#### Doubts

None.

#### What changed

A identified the specific December 21 ruling I missed. I also found the earlier triage decision covering the same
consequences. The general December 24 ruling doesn't establish that the maintainer reconsidered this particular
tradeoff.

Option: A Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I start a chat session, restart one, or change models with a specific model or effort level selected. The effort or
model I chose directly affects speed, cost, and answer quality. If Farhelm guesses that the agent is already on its
first listed choice and skips sending my selection—while showing that guessed choice as active in the status strip—the
session can quietly run with the wrong model or effort and I have no way to tell. I want Farhelm to apply what I chose
unless the agent actually confirmed it is active, and never display an unconfirmed setting as active.

#### Decision

Plan a follow-up to audit all agent-reported settings (model, effort, and permission mode) and stop assuming the first
listed choice is active when an agent omits the active value. Farhelm should send the user's chosen model or effort
unless the agent explicitly confirmed that value is active, and omit unconfirmed values from the status strip.

#### Why

Checking the code confirms the root cause is `config_options()` in `acp.rs`, which falls back to `choices.first()` when
`currentValue` is missing or null for every non-mode setting—affecting both model and effort across launch, Restart,
`/clear`, and post-model-change updates, as well as the prompt strip (`current_setting`). Permission mode
(`mode_from_config_options`) already uses `Option<String>` and has no fallback, though the audit should verify no edge
case remains. Fixing only effort after a model change (Option B) leaves the same bug for model and initial launches, and
keeps the `fill_unstated_current` workaround alive. Fixing the shared pattern aligns with the maintainer's 2026-12-24
rulings against silent failures and guessing, at modest complexity (handling an unstated `current` cleanly across
`SessionMeta`, checkpoints, and the strip).

#### What the user would still run into

If an agent omits which model or effort is active and you haven't chosen one, Farhelm cannot show an active value in the
strip until the agent reports one or you pick one. This is necessary because the agent never stated it.

#### Doubts

No shipped agent is known to omit `currentValue` today, and a 2026-12-21 effort note once deferred this fallback as
hypothetical before the 2026-12-24 rulings tightened the standard.

Option: C Confidence: confident Limits: necessary

### Q1: C, final answer

#### As the user

I start, restart, or clear a session with a specific model or effort level selected because it affects cost, speed, and
answer quality. If an agent lists its choices without stating which one is active, and Farhelm guesses the first listed
choice is already active, Farhelm can skip sending my selection while showing that guessed choice in the status strip. I
would have no clue the session is running on a different model or effort.

#### Decision

Plan a follow-up covering model, effort, and permission mode so Farhelm never assumes the first listed choice is active
when an agent omits the active value. Send the user's chosen model or effort unless the agent explicitly confirmed it is
active, and omit unconfirmed values from the status strip.

#### Why

The single root cause is `config_options()` in `acp.rs`, which invents `choices.first()` when `currentValue` is missing
or null for both model and effort (permission mode already uses `Option<String>`). That fallback already forced a
special-case workaround (`fill_unstated_current`), can poison Restart's saved pair (`active_choices`), and makes the
prompt strip display an unconfirmed value—so manual `/effort` or `/model` only helps if the user somehow suspects a
silent skip. Member A rightly highlights the counterargument: the maintainer explicitly deferred `missing-currentValue`
on 2026-12-21, no shipped agent omits it today, and supporting an unstated `current` touches `SessionMeta`, checkpoints,
Restart carry-over, and the prompt strip. Weighing the 2026-12-24 silent-failure and don't-guess rulings against that
cost still favors C, though the earlier ruling makes this a close call for the maintainer.

#### What the user would still run into

If an agent omits its active model or effort and you have not chosen one, Farhelm cannot show an active value until the
agent reports it or you select one (necessary: the agent never stated it).

#### Doubts

Because the maintainer explicitly deferred this check on 2026-12-21 and no shipped agent triggers it today, a sensible
person could choose A over a cross-layer follow-up.

#### What changed

Held Option C, but changed Confidence from `confident` to `unsure`. Member A's point about the unreversed 2026-12-21
ruling and the cross-layer cost of an optional `current` is strong enough that the maintainer should make the call, even
though I still favor C under the 2026-12-24 silent-failure rulings.

Option: C Confidence: unsure Limits: necessary

### Q2: A, first answer

#### As the user

I update Farhelm and open an old Antigravity session whose agent ended last week. One command still says it is running,
although the conversation shows that the agent ended. I might look twice, then move on. If I want to continue, I press
Restart, and the step is corrected.

#### Decision

Leave conversations saved before the update as they are. Restart clears an old running step, and new endings are already
handled.

#### Why

This is a slightly rough upgrade with no lasting effect. It needs an agent that started a step between turns, then
ended, under the older version, in a session I never restarted. Steps running during a turn were already closed when the
turn ended. For a failed start, a step must have been reported before the failure.

The fix would be modest, since Farhelm already has code that closes leftover steps at Restart. But it would add a
special case to loading saved sessions, which must stay dependable, and it would serve only conversations from before
one update.

The earlier decision that the screen should catch up is met for everything that happens from now on.

#### What the user would still run into

- An old, ended conversation can show a step as running until Restart. Nothing fundamental requires it. Removing it
  means closing leftover steps when a saved, ended session is loaded. Small, because nothing is lost, no such case is
  known, and the number of affected conversations can only shrink.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I open an old session that ended before the update, and one step still says it is running. The conversation also says
the agent ended. I might look twice, then move on.

#### Decision

Leave conversations saved before the update as they are. New endings are already handled.

#### Why

Steps running during a turn were already closed when the turn ended. What remains needs an agent that started a step
outside a turn, then ended or failed, before the update, in a session I haven't restarted since. No agent is known to
have left such a step.

The fix would be small, since the code to close leftover steps exists. But it would run whenever a saved session is
loaded, where an agent whose ending hasn't been read yet must not be mistaken for one that has ended. That needs care
and tests, for conversations that can only become fewer.

#### What the user would still run into

- An old, ended conversation can show a step as running until Restart, or for good if Restart isn't offered. Avoidable
  by closing leftover steps when an ended session is loaded. Small, because nothing is lost, the session clearly reads
  as over, and no such case is known.

#### Doubts

B's rule, "an ended session never shows a running step", is simpler to state than mine. If that loading code is changed
for another reason, adding it then would be sensible.

#### What changed

B is right that Restart isn't always offered after a failed start, so I overstated the remedy. I still choose A, because
that narrows an already unseen case further and doesn't make it likelier. B's other point, steps beyond the limit of
256, also concerns something no agent approaches.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I return to a failed session after updating Farhelm to find out where it went wrong. The session says it ended, but a
command in the conversation still says it's running. I'd wonder whether something on the host needs stopping. I wouldn't
want to restart the agent just to make its history understandable.

#### Decision

When opening an ended or failed session, mark any remaining unfinished steps as cancelled. Apply the same rule
regardless of which version saved the conversation.

#### Why

An upgrade shouldn't be necessary to understand an old conversation, and restarting it is a particularly poor remedy.
Some failed starts don't even offer Restart.

The older-version case probably affects very few people. What makes it worth fixing is that Farhelm already knows how to
close unfinished steps in a retained conversation. It does so when carrying history across Restart and when restoring
history after a failed load. The desktop also does it at a Restart separator.

Use the same rule whenever the run is known to be over, including when the history is first displayed. That would also
cover retained steps beyond the supervisor's tracking limit without increasing that limit.

#### What the user would still run into

Cancelled tells me Farhelm stopped tracking the step. It cannot establish whether the command finished, made partial
changes or left another process running. Don't invent an exit result or completion time.

A temporarily disconnected session must keep its running steps. Losing contact doesn't establish that the agent ended.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q2: B, final answer

#### As the user

I return to a failed session after updating Farhelm to see where it went wrong. The session says it ended, but a command
still says it's running. I'd wonder whether something needs stopping on the host. I shouldn't have to start another
agent to understand the previous one's history.

#### Decision

Mark unfinished steps as cancelled whenever Farhelm displays a conversation whose agent has definitively ended or whose
session has failed.

#### Why

The other members make a good case that the affected population is tiny. I wouldn't introduce a migration or another
saved-state format for it.

But the desktop already knows how to close every unfinished step in the current run when it reaches a Restart separator.
It also knows when the displayed run is definitively over. Applying that same rule after rebuilding a finished
conversation is a small, general correction.

It would also cover steps that remain visible after falling outside the supervisor's tracking limit. There's no need to
increase that limit.

Restart isn't always available after a failed start. Even when it is, somebody looking back at the failure may have no
intention of continuing.

#### What the user would still run into

Cancelled cannot establish what the command accomplished or whether a background process survived. Farhelm never
received that information. Keep any actual result the agent reported, and don't invent a completion time.

A temporarily disconnected session must retain its running steps because the agent may still be working.

#### Doubts

None.

#### What changed

I'd implement this as a display rule shared with Restart. That removes the strongest objection to my earlier
recommendation, which was adding special handling to the loading of older saved sessions.

Option: B Confidence: confident Limits: necessary

### Q2: C, first answer

#### As the user

I update Farhelm and look back at an old chat session whose agent had already exited or failed to start before the
update. If a step in that finished session is still marked as running, it looks slightly stale, though the session
itself is already clearly over and pressing Restart clears it. Because no current agent is known to leave such a step
behind in practice, I would almost never encounter this after updating.

#### Decision

Leave conversations saved before this update as they are, accepting that any rare pre-update stuck running step in an
already-ended or failed session clears on Restart.

#### Why

Steps running during a normal turn were already closed when an agent ended before this update. A pre-update saved
conversation can only keep a stuck running step if an agent started a step outside a turn (between turns or during
startup/resume) and that session had already ended or failed before upgrading. No shipped agent is known to do that,
every session that ends or fails after updating is already fixed, and the consequence is purely visual with no data loss
or approval risk. Under Principle 8, an unlikely one-time upgrade edge case with minor impact is not worth a separate
follow-up PR, tests, and checkpoint-adoption spec changes—even though `Core::restore` already has `open_call_endings`
available.

#### What the user would still run into

A session that ended or failed before this update with an out-of-turn running step keeps showing that step as running
until you press Restart. Nothing fundamental requires this—`Core::restore` could close open steps on restore for
already-ended or failed runs—but a typical user will not encounter it.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I update Farhelm and open an older chat session whose agent had already ended or failed to start before the update.
Seeing a step still marked as running in a finished conversation is mildly confusing, though the session itself is
clearly ended. Because no current agent is known to have left such a step behind before this update, I would almost
never encounter it.

#### Decision

Leave conversations saved before this update as they are. Sessions that end or fail after updating already close all
running steps, and Restart clears any old one where available.

#### Why

Steps running during normal turns were already closed when an agent ended before this update. A pre-update conversation
can keep a stuck running step only if an agent started a step outside a turn—or during a startup that then failed—under
an older version of Farhelm. No shipped agent is known to do either, so the affected population is likely zero and can
only shrink. Member B notes that some failed starts offer Replace instead of Restart, and that closing unfinished steps
on load or display would also catch sessions with more than 256 simultaneous running steps. Those points are factually
right, but adding lifecycle-closing behavior to checkpoint restoration (`Core::restore`) or duplicating it in the
desktop renderer introduces risk to delicate adoption and display paths solely for unseen edge cases with no data loss
or security impact (Principle 8).

#### What the user would still run into

A pre-update already-ended or failed session with an out-of-turn step keeps showing that step as running until Restart
(or Replace/Delete on failed starts without Restart). Avoidable by closing open calls in `Core::restore`, and small
because no shipped agent is known to produce it.

#### Doubts

None.

#### What changed

Held Option A. Member B's points about failed starts lacking Restart and covering the 256-step cap are accurate, but did
not outweigh Principle 8: both still depend on unseen agent behavior, normal mid-turn steps were already closed before
the update, and adding special cases to checkpoint adoption or desktop rendering isn't warranted.

Option: A Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

An agent asks to run a command. Under it I see a button with only a number on it, or nothing at all. I can't tell
whether it means "allow once", "always allow" or "reject". I might press it to find out, or press its number. I'd rather
Farhelm told me the request was unusable. No agent I know of does this.

#### Decision

Cancel a permission request if any answer has an empty name or one made only of spaces, and say why, as Farhelm already
does for answers too long to show. Do it as one small follow-up.

#### Why

What I approve must be what I saw. A blank answer could grant permanent permission, and rarity alone doesn't excuse
that.

The fix is very simple. The code already has a list of reasons to cancel a request, including "with a choice too long
for Farhelm to show". This adds one condition and one sentence beside it, with no new states. An answer whose name is
missing altogether is read as empty, so the same check catches it.

Making up a name from the answer's type would be worse, because the agent may have meant something broader than
Farhelm's words say.

An audit isn't needed. Missing, unreadable, overlong and excess answers are already refused, and invisible characters
are already shown as codes.

#### What the user would still run into

- If an agent did this, its request would be cancelled and I'd have to ask it to try again. Necessary: nobody but the
  agent knows what the blank answer meant.

#### Doubts

An agent that always left one answer unnamed could never get permission. A visible warning is still better than a blind
choice.

Option: B Confidence: confident Limits: necessary

### Q3: B, first answer

#### As the user

The agent asks to edit a file. I see Allow, an empty button and Reject. I can't tell whether the empty button grants
permission once, grants it permanently or does something else. I could still select it with a number key or Enter. I'd
rather have the agent ask again.

#### Decision

Cancel the whole request and explain that an answer had no readable name. Treat missing, empty and whitespace-only names
alike, including on requests restored after an update.

#### Why

The answer's wording can be the only place that describes how much permission I'm granting. A keyboard shortcut or the
button's position doesn't tell me that.

Farhelm already cancels requests when an answer is too long or the list is incomplete. The same admission check can
reject a blank name. Missing and null names currently become empty strings, so this covers those too.

A restored request needs the same protection. Cancelling an unusable question should leave the conversation available.
Refusing to load the session because of one bad answer would be a much worse outcome.

I wouldn't commission a general audit of visible labels for this. The specific failure is understood and the remedy is
straightforward.

#### What the user would still run into

Even if the other buttons were perfectly understandable, the agent would have to ask again. Farhelm cannot recover the
missing wording, and offering only the other answers could conceal the choice the user wanted.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: C, first answer

#### As the user

An agent asks for permission to run a command or edit a file, and the approval bar shows answer buttons. If one of those
buttons has no label at all—just empty space next to a shortcut key—I have no idea whether clicking it or pressing its
key approves once, approves always, or denies. I would expect Farhelm to refuse to show a blank approval button and
cancel the request with a warning instead.

#### Decision

Cancel any permission request that includes an answer choice with an empty or blank name, with a warning, matching how
Farhelm handles unreadable, over-long, or excessive answer lists.

#### Why

Approvals are a security boundary, and the maintainer's 2026-12-24 rulings state that agreeing to something not clearly
shown is a false agreement, regardless of rarity. In `acp.rs`, `AcpPermissionOption` uses `#[serde(default)]` and
`null_as_default`, so a missing, `null`, empty, or whitespace-only `name` passes parsing; `on_request` checks length
(`MAX_KEPT_LABEL`) but not blankness; `permission_request` maps unknown or empty `kind` to `AllowOnce`; and `view.rs`
draws `option.label` verbatim with no placeholder. Checking `blank_placeholder(&option.name).is_some()` in `on_request`
is a tiny fix using Farhelm's existing helper (so invisible or control characters still render escaped rather than
blank). Option C's broad audit is unnecessary because `on_request` was just audited across multiple reviews.

#### What the user would still run into

- After Farhelm cancels a blank-option request, you must ask the agent to try again (necessary: Farhelm cannot invent
  what an unnamed choice means).
- A whitespace-only request title still renders blank rather than falling back to `"The agent asks for permission"`,
  because `on_request` checks `!title.is_empty()` rather than `blank_placeholder`. That is avoidable in one line, and
  small because no agent is known to send one and the action details remain visible.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I'm skimming what the agent did. A command's row has a generic icon, or the group's summary says "1 tool call" where I'd
expect "1 command". I doubt I'd notice. An outdated path or title on a row would matter more if I were checking the
work, but I can't name an agent that causes it.

#### Decision

Leave both as they are until a real agent does this. What I'm asked to approve is already protected.

#### Why

Both need unusual agent behavior: reporting a running step again without its type, or sending a detail in a form Farhelm
can't read. I found no record of an agent doing either, and the consequence is cosmetic or limited to history.

The brief overstates one cost. Keeping the icon needn't require another saved field, because the app still has the
earlier row when the repeat arrives and could reuse its type. That makes it a cheap fix if it is ever needed. It is
still a guess today, since "other" can also be what the agent really meant.

Marking unreadable details would need a new kind of message to the app and new wording on the row, for something nobody
has seen.

#### What the user would still run into

- A repeated step can show a generic icon and be counted as a tool call. Avoidable by reusing the earlier type. Small.
- A row can show an older detail without saying so. Avoidable by adding a "part of this update was unreadable" mark.
  Small, because no known agent causes it and approvals are cancelled in that case.

#### Doubts

The older detail does conflict with the principle that messages tell the truth. If an agent is seen doing it, that half
should be fixed first.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I check what the agent ran. A command that finished without a known result should say "exit unknown". If it has turned
into a generic tool, those words are missing and it looks as if it succeeded. I'd also be puzzled by an earlier copy of
the same step that says it is running for good.

#### Decision

Don't start separate work for these two gaps. When the already recorded problem of a repeated step leaving a permanently
running row is fixed, make the repeat update that row and keep its original type. Leave the marking of unreadable
details until a real agent sends one.

#### Why

The stuck row and the lost type share a cause: a repeated report is drawn as a new row. If the repeat updates the first
row, keeping the type is nearly free. The app already has it there, so this shouldn't need another saved field.

Marking unreadable details is different. It needs a new signal to the app and new wording for both repeats and ordinary
updates, and no agent is known to cause it. Approvals are already cancelled in that case.

#### What the user would still run into

- Until that finding is fixed, a repeated step can lose its type and "exit unknown". Avoidable by the fix above. Small,
  because no agent is known to repeat a step without its type.
- A row can show an older detail without saying so. Avoidable by adding a mark. Small, for the same reason.

#### Doubts

The recorded finding hasn't been triaged. If it is dropped, the lost type stays too.

#### What changed

B and C showed that losing the type can hide "exit unknown", so it is more than an icon. B also pointed to the existing
finding, which makes that half cheap to fix. I don't follow B on unreadable details, which cost more and have no known
cause.

Option: other Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I open the work behind an answer to see which tests ran and what they reported. A command has become a generic tool, and
its old output still appears even though the agent sent something newer that Farhelm couldn't read. I'd take that output
as the latest result. I might decide the change was ready on that basis.

#### Decision

Keep the step's original kind when a repeat leaves it out, and clearly mark details that couldn't be read. Show one
continuing step with its latest known outcome, including after reopening the conversation.

#### Why

The difference goes beyond the icon. Farhelm uses the step's kind to decide whether a completed command says “exit
unknown,” whether a cancelled command opens to show its details, and how work is counted. Losing the kind can make a
command with an unknown exit result look successful.

There's also an existing review finding about repeated starts leaving the earlier row permanently running. The fixes
belong together. A repeat should update the same displayed step, preserving omitted fields and distinguishing them from
unreadable replacements. Apply that distinction to ordinary updates too.

Keeping the kind across reconnects costs some saved state. It's justified by the meaning the desktop already attaches to
it. Approval details must retain their stricter checks.

#### What the user would still run into

Farhelm can't display information it never received, couldn't read or has already discarded. It should identify those
gaps and keep any earlier readable value only if clearly labelled as earlier.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q4: B, final answer

#### As the user

I open the work behind an answer to check whether a command ran successfully. Its row now looks like a generic tool, and
the usual indication that its exit result is unknown has disappeared. Another row shows an earlier path without saying
the agent tried to report a change. I'd take both rows at face value.

#### Decision

Preserve a running step's kind when the agent leaves it out, and indicate when a replacement detail couldn't be read.
Include both in the existing follow-up about repeated steps leaving an earlier row running forever.

#### Why

The missing command result matters more than the icon. Farhelm deliberately says “exit unknown” because completion
doesn't establish success. Losing that distinction makes the history less trustworthy precisely when someone is checking
the work.

The earlier row can also arise when an approval introduces a step before the agent announces it. Repeated starts aren't
exclusively a matter of an agent sending the same announcement twice.

The existing follow-up needs to decide how repeated reports update one displayed step. That's the right time to
distinguish an omitted field, an explicit replacement and an unreadable replacement. Preserve the kind across reconnects
when known. Apply the same handling of unreadable details to ordinary updates.

#### What the user would still run into

A missing original report or an unreadable replacement can leave Farhelm unable to identify the step or show its latest
details. It should say what's unknown. It cannot recover information it never received or no longer has.

#### Doubts

The frequency of these reports in real Antigravity sessions remains unverified.

#### What changed

A and C persuaded me against a standalone project for this. I still favor including it when fixing repeated rows because
that work already needs to establish which earlier information survives an update.

Option: C Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

I am watching an agent work in the chat view while a step is running. If the agent repeats that running step without
naming what kind of step it is, the row loses its specific label and grouping (for example, a command looking like a
generic tool). If the repeat contains a field Farhelm cannot read, the chat row still shows the earlier value instead of
noting that something could not be read. Permission requests about that step are already cancelled safely when anything
is unreadable, and no current agent is known to send repeated starts like this.

#### Decision

Leave the chat display as it is for repeated running steps, accepting generic step categorization on sparse repeats and
the older value in the chat row when approvals remain protected.

#### Why

Checking the code shows the brief understates the first gap: losing `ToolKind` in `start_tool` changes not just an icon,
but the row's verb prefix (`run`/`read` to `tool`), work-group counts (`work.rs`), and a completed command's
`"exit unknown"` indicator and open-on-cancel default (`transcript.rs`). Even so, normal incremental updates
(`tool_call_update`) already keep the original kind; only a sparse repeated `tool_call` hits this, and no shipped agent
is known to send sparse or malformed repeated `tool_call`s. Fixing kind across restarts adds saved state to `CallRef`,
and fixing unreadable fields cleanly in the chat view requires deciding how to mark them across both `start_tool` and
`update_tool` (which already leaves old chat values unchanged when a field is malformed). Because approvals are
unaffected, Principle 8 favors leaving both alone.

#### What the user would still run into

If an agent repeats a running step without its kind, the new chat row shows as a generic tool, counts under "other" in
work groups, and loses command-specific status hints; if a repeat has a malformed field, the chat row repeats the
earlier value. Both are avoidable by saving `kind` per running call and adding unreadable-field display/notices across
starts and updates, and both are small because no shipped agent is known to emit them.

#### Doubts

If a future ACP agent routinely repeats `tool_call` without `kind`, losing `"exit unknown"` on completed commands would
make saving `kind` worth revisiting.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I check the conversation history to see what the agent ran. If an agent repeats a running step without naming its kind,
the row shows as a generic tool instead of a command or read and loses command-specific cues like "exit unknown." If the
repeat contains a field Farhelm cannot read, the chat row keeps showing the earlier value. Approvals for that step are
already cancelled safely when anything is unreadable, and no current agent is known to emit these messages.

#### Decision

Leave the chat display as it is for repeated running steps until a real agent triggers either behavior, while keeping
permission approvals protected.

#### Why

Both B and I verified that losing `ToolKind` affects more than an icon—it changes the verb prefix, work-group counts,
and `"exit unknown"` / open-on-cancel behavior for commands. However, normal incremental updates (`tool_call_update`)
already preserve `ToolKind`. Only a sparse repeated `tool_call` loses it, and the unreadable-field fallback in
`start_tool` only triggers on wrong-type JSON fields (valid arrays with unshowable content blocks already replace the
old body). Member B suggests pairing this with the open `repeated-call-start-stays-running.md` finding, which is still
an untriaged `other`-bucket item with no observed agent sending repeated starts. Adding checkpointed `kind` state on
`CallRef` plus new protocol and UI markings for malformed fields across both `start_tool` and `update_tool` is premature
when no agent sends either and approvals are already safe (Principle 8).

#### What the user would still run into

A sparse repeated start still shows as a generic tool and drops command hints, and a wrong-type JSON field in a repeat
keeps the earlier chat value. Both are avoidable (saving `kind` per running call and adding unreadable-field UI markers)
and small because no shipped agent is known to emit them.

#### Doubts

If a real agent is observed sending sparse repeated starts—or when `repeated-call-start-stays-running.md` is taken
up—preserving `ToolKind` will be worth revisiting.

#### What changed

Held Option A. Member B's strongest argument—that losing `"exit unknown"` makes a command look successful and connects
to `repeated-call-start-stays-running.md`—still rests on unseen agent behavior and an untriaged finding, while marking
malformed fields properly requires new protocol/UI work for wrong-type JSON no agent sends.

Option: A Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

The agent seems stuck. I wait, look for a reason, and press Interrupt. A clear warning would help me decide sooner. But
this needs a message that is damaged and also written in an unusual order, after three other stray lines have used up
the older warning. I can't picture that happening to me.

#### Decision

Leave it. The older warning still appears for the first three such lines, and Interrupt still ends the wait.

#### Why

Farhelm can only read a damaged message up to a point. It decides from the beginning, where agents normally put the mark
that says "this needs an answer".

Searching the rest of the line for that mark would cause worse problems. Ordinary updates carry file contents and
command output, which can easily contain the same text. A damaged update would then be mistaken for a lost question.
Farhelm would withdraw waiting questions and mark the turn as uncertain, disturbing a session that was fine.

Removing the limit on the older warning would let a chatty wrapper flood the conversation, which the limit exists to
prevent.

The danger that matters is already covered: after such a line, Farhelm cancels later requests about steps whose details
it can no longer trust.

#### What the user would still run into

- After three stray lines, a question damaged in this way gives no new warning, and the agent waits until I press
  Interrupt. Partly avoidable by an uncapped warning for damaged lines that look like notifications. Small, because no
  agent is known to write messages this way and Interrupt recovers.

#### Doubts

If an agent that puts the mark last is ever supported, every damaged question from it would land here. That should be
checked when adding an agent.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

The agent seems stuck, and I press Interrupt. I expect that to free the session. Here it might not: Farhelm asks the
agent to cancel, but keeps waiting if the agent doesn't respond. I may also have seen no warning.

#### Decision

Recognize a damaged permission request or form by its name, even when its identifying number comes last. Give it the
usual warning, and let one Interrupt end the turn. Ordinary damaged updates stay as they are.

#### Why

The name of the message comes before the damaged contents, and Farhelm already reads that far. It only has to check
whether the name is one of the two that ask me something. An ordinary update never has those names, so none would be
mistaken for a question. The change is a few lines, with no new states.

No agent is known to send this, which normally argues for leaving it. But the fix is extremely simple, and without it
Interrupt may not work, leaving only Stop or Restart. The landed plan promised that Interrupt ends such a turn.

#### What the user would still run into

- Farhelm can't recover the damaged question, so I have to ask the agent again. Necessary.
- If the name itself is damaged, or a question is stuck onto the end of another message, it can still pass as stray
  output. The second could be partly avoided by checking for extra text after a complete message. Small, because no
  agent is known to do either.

#### Doubts

None.

#### What changed

Two of my arguments were wrong. I said Interrupt still recovers, and the code shows that it may not. I also said a fix
would mean searching the damaged contents, which would confuse ordinary updates with questions. B's check reads only the
name, so that objection fails.

Option: other Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I leave an agent working and come back to a session that appears busy but has made no progress. There may have been a
few warnings at startup, but nothing explains the current wait. I press Interrupt. If that doesn't free the session, I'm
left guessing whether I need to restart it.

#### Decision

Recognize damaged permission and form requests even when the agent puts their identifying number after the question.
Give them the usual uncapped warning and let one Interrupt end the affected turn locally. Preserve the existing
treatment of recognizable ordinary updates.

#### Why

The brief understates the difference. Interrupt ends a turn locally only when Farhelm has marked its outcome uncertain.
A damaged request mistaken for a notification doesn't set that mark. Interrupt sends a cancellation and can still leave
Farhelm waiting for the agent.

The reader already encounters the method before the damaged contents in this case. It can distinguish a permission
request or form request from a session update without recovering the contents or guessing whom to answer.

Treating every damaged notification as lost output would have a real downside. An ordinary damaged update could withdraw
an unrelated approval or repeatedly fail a Restart while loading history. The narrower fix avoids that.

#### What the user would still run into

Farhelm can't safely answer a damaged question. Interrupt can end its own wait but cannot guarantee the agent stopped. A
damaged request between turns has no turn to interrupt, so the warning should explain when Restart may be needed.

#### Doubts

None.

Option: other Confidence: confident Limits: necessary

### Q5: B, final answer

#### As the user

The agent stops making progress. There's no question to answer and no recent warning. I press Interrupt, but the session
stays busy. Eventually I have to decide whether to stop or restart it, without knowing what went wrong.

#### Decision

When Farhelm can already tell that a damaged message was a permission request or form question, warn every time and let
one Interrupt end the affected turn locally. Keep the existing treatment of recognizable ordinary updates.

#### Why

The reader already encounters the method name before the damaged contents in the case where the request ID follows the
contents. It currently remembers only that a method was present. Recognizing the two request methods at that point is
enough.

This requires no search through file contents, command output or damaged text. An ordinary `session/update` retains its
existing treatment, including during history replay.

The order of fields alone isn't another protocol failure. An agent could consistently put its ID last. The damaged
character would then be the only exceptional event needed to lose a question.

The warning matters, but the stronger reason to fix this is that Interrupt otherwise depends on the very agent that may
be waiting for an answer.

#### What the user would still run into

Farhelm cannot safely answer the damaged request. If the recognizable beginning really is an ordinary update and another
request is buried in damaged contents, it may still miss that request. Reliably distinguishing it from file contents is
impossible in general. Detecting two complete messages joined together would cover a narrower, presently unseen case.

#### Doubts

None.

#### What changed

A and C are right about the danger of scanning damaged contents. Their objection reinforces the case for using only the
method already readable at the beginning.

Option: other Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

An agent stalls mid-turn because it sent a corrupted line containing a permission question. Normally Farhelm warns me
that it ignored an unreadable message, and pressing Interrupt ends the turn. In this specific edge case—where a
malformed line opens like an ordinary agent update and puts a permission question later on the same line—Farhelm treats
it as stray output instead. If three stray lines already appeared earlier in the session, I get no warning at all, and
because Farhelm doesn't realize a question may have been lost, pressing Interrupt only asks the agent to cancel and
won't end the turn if the agent stays stuck waiting.

#### Decision

Leave damaged-line classification as it is, accepting that this unseen line shape is treated like stray output rather
than a damaged request.

#### Why

The brief slightly overstates recovery under Option A: when `Envelope::is_notification()` returns true, `on_line` skips
`on_gap`, so `turn.uncertain` stays false and `CancelTurn` only sends `session/cancel` without ending the turn locally
if the agent ignores it (leaving Stop or Restart as the way out). Even with that correction, Option A is right under
Principles 7 and 8. The failure requires two unseen protocol breaks at once (a malformed line specifically opening as a
notification envelope while embedding a request later on the same line), with no security-boundary or data-loss risk.
Option B as stated would either run `on_gap` on ordinary damaged `session/update` notifications (breaking `session/load`
replay and failing starts on a bad diff character) or emit uncapped warnings without setting `turn.uncertain`. Option C
adds parsing complexity for a hypothetical shape and still cannot safely parse past mid-payload corruption without
risking false positives on diff text.

#### What the user would still run into

If an agent ever glues a permission request onto the end of a notification line or puts a request's ID after a damaged
payload, you could miss the warning after three stray lines and need Stop or Restart if the agent ignores Interrupt.
Recognizing request methods even when `id` follows `params`, and treating trailing bytes after a complete JSON
notification as damaged, are avoidable improvements; damage mid-payload before a glued request is fundamentally hard to
distinguish from an ordinary damaged notification. Because no agent is known to emit these shapes, the avoidable part is
small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

An agent stalls mid-turn because it emitted a malformed line containing a permission or form question. If that line
happens to open like an ordinary update—either because the agent put the question's ID after its body or glued a
question onto the end of a notification line—Farhelm currently treats it as stray output. After three earlier stray
lines I get no warning at all, and pressing Interrupt only asks the agent to cancel without ending the turn if the agent
stays stuck waiting. I want Farhelm to warn me clearly and let one press of Interrupt free the turn, without disturbing
ordinary damaged updates.

#### Decision

Recognize damaged permission and form requests by their request type even when their ID follows their body, and treat a
complete notification followed by trailing data on the same line as a damaged message rather than a single notification.
Give both the uncapped unreadable-message warning and let one Interrupt end the turn locally, while leaving ordinary
damaged updates unchanged.

#### Why

The verified code fact changes the stakes: when `Envelope::is_notification()` returns true, `on_line` skips `on_gap`,
leaving `turn.uncertain` false so `CancelTurn` cannot end a stuck turn locally. Member B's insight shows we do not need
risky diff-text scanning or to treat ordinary damaged `session/update` notifications as lost output (which would break
`session/load` replays and fail starts on a bad diff character). `Envelope::visit_map` already parses the `"method"`
field ahead of `"params"` and discards it; checking for `session/request_permission` and `elicitation/create` takes a
few lines and protects both damaged and over-4 MiB lines. Similarly, in `on_line`, checking whether a line held a
complete JSON notification followed by trailing non-whitespace bytes catches glued multi-message lines with zero false
positives on ordinary damaged notifications. Under Principle 8, an extremely simple fix (~10 lines) that closes a real
gap in #6272's recovery promise is worth taking.

#### What the user would still run into

A line corrupted inside a notification's payload with a second request glued afterward still reads as a damaged
notification (necessary: reliably distinguishing it without scanning arbitrary diff text risks false disruptions). A
damaged request between turns has no turn to interrupt and still needs Restart (necessary).

#### Doubts

None.

#### What changed

Changed from Option A to `other` (with `Limits: necessary`). Member B showed that checking the already-parsed `"method"`
name eliminates the false-positive and replay-breakage downsides I relied on in round 1, and combining it with a
trailing-bytes check after complete notifications covers both shapes in ~10 lines to fix the real `turn.uncertain`
recovery gap.

Option: other Confidence: confident Limits: necessary

### Q6: A, first answer

#### As the user

I update Farhelm and restart yesterday's Antigravity conversation. I expect it to continue. If the new checks were wrong
about how the real agent answers, Farhelm would refuse to start it, and I'd be stuck because of an update meant to
protect me.

#### Decision

No further code is needed beyond Q3. Before the next release, run the existing basic check against the real Antigravity
once: start, one turn, Restart, and confirm that it continues the same conversation.

#### Why

This plan made starts stricter. Farhelm now refuses a different protocol version or a different conversation. The report
says no real agent was run, and the later work on the real-agent checks says the same about its own changes.

A ready-made check covers exactly this path and costs two agent turns. The maintainer already expects to ask for a live
run later, so this mainly fixes its timing: before users get the stricter behavior. It needs the maintainer's request,
because it spends vendor usage.

I expect it to pass. Notes from this month record Antigravity using the version Farhelm requires.

The other leftovers don't need work. More than 256 steps at once, a version written as "1.0" and a few terse warnings
are unlikely or harmless. The systemd problem found at landing is already in `TODO.md`. The effort notes still list two
of the now-added checks as not worth doing; correct that at their next review.

#### What the user would still run into

- A future Antigravity update could change its answers and be refused until Farhelm catches up. Necessary: nobody can
  test a version that doesn't exist yet, and the refusal explains itself.
- Some older warnings still read like fragments. Avoidable with a small wording change. Small.

#### Doubts

The live run may already be planned for this release, in which case nothing is left to do.

Option: B Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I press Reject and expect the agent to understand Reject. If it gave Reject and Allow the same identifier, my answer
could be taken as Allow. Separately, after updating I expect Restart to continue my Antigravity conversation, not to be
refused by a check nobody tried on the real agent.

#### Decision

Do three things:

- Cancel a permission request, including one saved earlier, when two answers share an identifier or one has none. Do
  this together with Q3.
- Refuse a Restart or named start when the agent names its conversation in a form Farhelm can't read.
- Run the existing basic check against the real Antigravity once before the next release.

#### Why

I confirmed B's first gap. Farhelm sends back the agent's own identifier for the chosen answer, and nothing checks that
the identifiers differ. That is a security boundary, and the check belongs beside the one for blank names.

The second is a few lines. The plan's goal says a start fails when the agent names an unusable conversation, but an
identifier that isn't text is treated as if none was given.

The live check covers start, one turn and Restart, the path these stricter rules affect. The report says no real agent
was run. It needs the maintainer's request, because it spends vendor usage.

#### What the user would still run into

- A request with ambiguous answers must be asked again. Necessary: only the agent knows what it meant.
- A future Antigravity version could be refused until Farhelm supports it. Necessary: it can't be tested before it
  exists.

#### Doubts

No agent is known to send either malformed answer. The maintainer may already plan the live run.

#### What changed

B found two gaps I missed, and both hold up in the code. C's view that nothing else is needed doesn't account for the
shared identifiers. I keep the live check, because reading code can't show how the real agent answers.

Option: B Confidence: confident Limits: necessary

### Q6: B, first answer

#### As the user

I press Reject on a permission request and expect that answer to be unambiguous. I'd be alarmed if the agent couldn't
tell it apart from Allow. Similarly, when I restart a conversation, I expect Farhelm to stop if the agent gives it an
answer it can't understand about which conversation opened.

#### Decision

Cancel permission requests whose answers can't be distinguished by the agent, including saved requests. Also refuse a
Restart or named start when the agent supplies an unreadable conversation identifier.

#### Why

I found two additional gaps in the protections that landed.

Farhelm assigns each answer its own local number, but sends back the agent's original answer ID. Two differently
labelled answers can have the same original ID. The desktop's ambiguity check sees distinct local numbers and lets
either through. Even a refusal offered after an upgrade could send an ID shared with Allow. Reject duplicate or missing
answer IDs before offering the question, and check restored requests too.

The opening check also treats a supplied non-text conversation ID as though the agent supplied none. There's a good
reason to accept an omitted ID on resume or load. An explicit value Farhelm can't interpret warrants a clear failure,
just as an empty ID does.

I'd keep the existing review findings about repeated running rows and failed-Restart advice open. Correct the
overstatement about Restart availability during release-note editing.

#### What the user would still run into

A malformed request needs to be asked again. An unreadable conversation identity can prevent a start until the agent
supplies a usable answer. Farhelm lacks the information to proceed safely in either case.

#### Doubts

I found no evidence that a shipped agent sends either malformed response. Both checks are narrow enough to justify
anyway.

Option: B Confidence: confident Limits: necessary

### Q6: B, final answer

#### As the user

I press Reject and expect the agent to receive a refusal it can distinguish from Allow. When I restart a conversation, I
also expect Farhelm to stop if the agent gives an unreadable answer about which conversation opened. And I'd want the
update checked against the agent I actually use.

#### Decision

Cancel permission requests with ambiguous or missing answer identifiers, including saved requests. Refuse an explicitly
unreadable conversation identifier on Restart or a named start. Include the existing real Antigravity start-and-Restart
check in the next authorized pre-release verification.

#### Why

Farhelm gives each answer a distinct local number but sends the agent's original identifier back. Two answers can share
that identifier, defeating the desktop's ambiguity check. Even a refusal offered after upgrading could share its
identifier with Allow. This is worth fixing alongside Q3.

A non-text conversation identifier currently disappears during reading. Farhelm then proceeds as though the agent
supplied none. Accepting an omitted identifier is appropriate. An explicit value Farhelm cannot interpret deserves the
same refusal as an empty one.

The existing `acp_base` check uses two turns and verifies that the agent remembers a random label after Restart. It
passed against Antigravity 1.6.1 before these changes. Repeating it would check the stricter opening behavior against a
real agent.

#### What the user would still run into

Malformed questions may need to be asked again, and an unreadable conversation identity can prevent a start. Farhelm
lacks the information needed to proceed safely. A live check cannot guarantee compatibility with future agent versions.

#### Doubts

None.

#### What changed

A's proposed live check adds useful evidence at modest cost. C's assessment of the report's remaining polish items seems
sound, but it doesn't resolve the two additional gaps in how Farhelm identifies answers and conversations.

Option: B Confidence: confident Limits: necessary

### Q6: C, first answer

#### As the user

After this plan landed, permission requests in the chat view show the whole action and every answer or cancel clearly,
damaged requests and replies recover instead of hanging silently, wrong conversations and protocol versions are refused,
settings apply reliably, and running steps end when the agent ends. Beyond fixing the missing active-setting assumption
(Q1) and blank permission option names (Q3), nothing else from this landed work gets in my way.

#### Decision

Nothing else needs to happen beyond the follow-ups decided in Q1–Q5.

#### Why

Reviewing all seven landed commits (`#6247`, `#6249`, `#6250`, `#6251`, `#6270`, `#6272`, `#6276`), the plan, and the
report turns up no unaddressed correctness or security bugs beyond Q1–Q5. The remaining leftovers in the report do not
warrant separate work:

- Waiting non-approval form questions staying trusted across the format 8 to 9 update is sound because this plan's
  misreading and truncation fixes applied to permission approvals, not forms.
- The `efforts/direct-agent-experience.md` line citing the old 2026-12-21 decision sits inside a dated historical review
  section, while spec history records the 2026-12-24 reversal.
- The slightly imprecise draft changelog wording for named starts in `acp-refuses-another-conversation.md` is rewritten
  during release curation.
- Older lowercase fragment warnings beside the new full-sentence warning, the 256 simultaneous running-step cap,
  uncapped damaged-message warnings, and refusing non-integer `"1.0"` protocol versions are either deliberate or minor
  polish not worth standalone plans.

#### What the user would still run into

- Older warning notices in chat transcripts still read as lowercase fragments next to newer full-sentence warnings
  (avoidable by a wording sweep; small).
- More than 256 steps running simultaneously drops tracking of the oldest ones (avoidable by raising or removing the
  cap; small, since no agent approaches it).
- Steps an older version missed without noticing before the update cannot be detected after updating (necessary: the
  older saved state has no record of them).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

When I click Reject on a permission request, I need certainty that the agent receives Reject and cannot confuse it with
Allow. When I restart a session, I expect Farhelm to fail clearly if the agent replies with a conversation identifier
Farhelm cannot read, rather than guessing it opened the right one. And before an update with stricter startup checks
ships, I expect Farhelm to have been checked once against real Antigravity so my existing sessions don't unexpectedly
refuse to restart.

#### Decision

Take three follow-up actions beyond Q1–Q5:

1. Cancel permission requests with missing, empty, or duplicate agent option IDs (and block any restored refusal whose
   agent ID is shared with an approving choice).
2. Fail a Restart or named start when the agent returns an explicit non-text conversation ID instead of treating it as
   omitted.
3. Run the existing two-turn live Antigravity check once before the next release to verify startup and Restart against
   the stricter checks.

#### Why

All three items surfaced by Members A and B checked out in the repository:

- **Duplicate or missing `option_id` (Member B):** Verified in `acp.rs:1425-1432, 4107-4115, 4287-4299`.
  `AcpPermissionOption` defaults missing/null `optionId` to `""`, `fits_agent_id("")` returns true, and `on_request`
  assigns distinct local IDs (`o0`, `o1`), bypassing the desktop's duplicate-ID guard. Two options sharing an `acp_id`
  mean clicking Reject—even on a format < 9 refusal-only restored request—can send Allow's ID. That is a real
  security-boundary bug, trivially fixed alongside Q3.
- **Non-text `sessionId` (Member B):** Verified in `acp.rs:6035-6049, 2258-2280`. `session_result` turns a non-string
  `sessionId` into `None`, which `opened` accepts as continuing `plan.conversation` on resume/load while rejecting `""`.
  Failing on any non-null, non-string `sessionId` is a few lines and matches #6249's contract.
- **Live `acp_base` check (Member A):** This plan tightened protocol version and conversation checks without running a
  real agent. Running the existing two-turn `acp_base` check once before release (with maintainer opt-in) cheaply guards
  against locking users out of real Antigravity sessions.

#### What the user would still run into

- Malformed requests or unreadable conversation IDs will fail or cancel and require retrying (necessary: Farhelm cannot
  proceed safely).
- A future Antigravity update could still change its protocol responses (necessary).
- Older lowercase warning fragments, the 256 simultaneous-step limit, and the slightly overstated draft changelog
  wording (rewritten at release curation) remain (avoidable, small).

#### Doubts

The pre-release live `acp_base` run requires maintainer opt-in for vendor usage and may already be part of the release
checklist.

#### What changed

Changed from Option A to Option B. Member B uncovered a genuine security-boundary bug in permission `option_id` handling
plus a small `sessionId` type-check inconsistency in #6249, and Member A made a practical case for running the existing
two-turn live Antigravity check before shipping stricter startup refusals.

Option: B Confidence: confident Limits: small
