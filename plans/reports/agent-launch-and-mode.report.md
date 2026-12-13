### What this was about

Six triaged review findings, one PR each. Five are about Antigravity (ACP) sessions, and the first also covers every
other agent that can start a named conversation. Four were about the user being shown less than they were approving or
less than was true, and two about sessions that could break.

- **Launch approvals hid the conversation (PR 01).** When an agent asked to start or spawn a session into a named
  conversation, the approval card looked like a fresh start, so Allow could send the first prompt into existing history.
  This was sharpest for Antigravity, whose command looks the same either way. Every approval for a launch that names a
  conversation, for any agent, now shows the conversation ID, labelled and escaped, including the extra approvals for a
  first message or a wrapper. A desktop app too old to show it cannot approve such a card; it declines instead.
- **Restart approvals hid the command (PR 02).** The Antigravity Restart card said there was no resume command and left
  out the start command, its wrapper and any YOLO flag. It now shows the full saved start command and says the agent
  resumes the conversation over its protocol once it starts. The Launch card says the same about resuming.
- **Guarded could be lost during setup (PR 03).** A Guarded Antigravity session sends no prompt until the agent confirms
  a mode that asks for permission. Setup trusted a mode the agent replayed from earlier history and checked only the
  final mode, so a switch away from an asking mode while the model or effort were being set, or around a `/clear`, could
  release prompts unprotected. Setup now fails whenever the asking mode is lost before work can run, even if the agent
  switches back.
- **A busy session could become impossible to reopen (PR 04).** An Antigravity agent that stopped reading its input
  while still writing could make Farhelm save more unsent messages than a later reconnect or supervisor restart can read
  back, and the session could then only be deleted. Farhelm now stops reading the agent's output while the saved session
  has no room for what reading it could add. That output waits with the small process that runs the agent and journals
  its output (up to 32 MiB), and Farhelm reads on once the agent catches up. Nothing accepted is dropped. While it
  waits, new prompts are refused at once with "the agent is not reading its input", as they already were when the fixed
  room kept for automatic replies ran out.
- **The session list kept showing Guarded after the agent switched to YOLO (PR 05).** The supervisor already reported an
  Antigravity agent's switch to a mode without checks, but the desktop app ignored it. The row, summary card, hover and
  screen-reader text now show YOLO observed, say the agent reported the switch, and still say how the session was
  launched.
- **A malformed answer could stand in for the Guarded confirmation (PR 06).** A reply naming the mode switch's request
  but carrying neither a result nor an error counted as success, at startup and after `/clear`. It now counts as no
  answer, and prompts keep waiting for a real one.

The plan blocked once, on PR 04: keeping the saved session within its limits only works if the conversation ID, which is
repeated in every prompt, has a bounded size. The landing monitor decided on your behalf (2026-12-12, recorded for you
to revisit) to apply the 128-byte limit `/clear` already uses when opening or resuming a conversation, to keep older
saved sessions readable, and to have an over-limit saved session refuse further work while naming the prompts left
unsent. PR 04 does that.

### Things you should know

- **The conversation-ID limit is size only.** A new or restarted Antigravity session whose agent returns an ID over 128
  bytes fails setup and says why. `/clear` also refuses control characters and the like; opening and resuming do not,
  since the decision was about size. A saved session from an earlier build with a longer ID still opens and shows its
  transcript, but refuses prompts, cancels, and mode and setting changes, naming the limit. Answers to the agent's
  permission questions still go through, `/clear` works once the agent is idle, and Replace always works. Every warning
  about a held prompt that is dropped unsent now names that prompt. Antigravity (ACP) has not shipped in a release yet
  and nobody has seen it return such an ID, so no user's saved session should be affected.
- **Older saves of a session still being set up.** A Guarded session that an earlier build saved while setup was still
  running does not record whether its mode was confirmed by the agent or only replayed from history. When this build
  resumes such a save, it treats a missing or non-asking mode as lost protection and fails setup rather than guess. The
  user starts it again.
- **Vendor behaviour is unverified.** How quickly Antigravity switches modes during setup, and whether it ever sends a
  reply with neither a result nor an error, comes from reading the protocol and Farhelm's code, not from watching the
  agent. If Antigravity answered the mode switch without a `result` field at all, Guarded sessions would now never
  start; the TypeScript ACP SDK writes an explicit null result, which still counts.
- **PR 06 changes more than the mode switch.** Any reply with neither a result nor an error is now skipped like other
  noise (a few warnings, then silence), so such a line also no longer ends a prompt's turn or applies a setting.
- **PR 04 changes when Farhelm sends to an idle agent.** The next message now goes as soon as the agent has room, rather
  than at the next event or timer tick. Without that, holding output back could slow a session to one message each time
  Farhelm saves it.
- **Two wording edits in product rules, both treated as keeping their meaning.**
  - PR 05: the session-status-row rules (R-XJB4D, R-X3YRS) described "YOLO observed" as coming from a terminal agent's
    status line. They now include an Antigravity agent's reported switch, and say the hover and screen-reader text name
    that report and keep the launch description. The plan already read R-X3YRS as covering this switch, and the triage
    decision asked for exactly that hover and screen-reader text.
  - PR 01: R-H87KX, which makes a wrapper prefix the agent chose need its own Allow or Deny card, now spells out that
    this covers a prefix inherited from a source session through clone or `--inherit-agent`, and that the card shows the
    complete command. The spec review judged this as writing down what the rule already required. PR 01 also extends
    R-PQBQ7, the launch-card rule, as the plan approved: every such approval shows the labelled, escaped conversation
    ID.
- **Release notes.** The plan said no release note was needed, but each fix still leaves a changelog fragment for the
  release curation, as every fix does: a new entry for PR 01's conversation row on launch approvals, and added caveats
  in the unreleased Antigravity (ACP) entry for the rest.
- **A test from another plan changed.** Main gained a test, from the safe-session-replacement plan, that restarts a
  session with a 200-byte conversation ID. PR 04's limit now refuses that ID at opening, so the test uses a short ID
  with a non-ASCII character instead. It still checks what it was written for: an ID the restart cannot carry over never
  reaches another conversation.
- **Overlap expected at landing.** The permission-request-integrity plan was claimed while this one ran and works in the
  same supervisor code that talks to Antigravity and saves its sessions. The two do not change the same behaviour, so I
  did not treat them as conflicting, but expect textual overlap when the second of them lands.

### Open questions and possible follow-ups

- **Check Antigravity's replies against a real agent.** One real-agent run would settle the unverified points above:
  whether the mode switch's answer carries a `result` (if not, Guarded sessions never start), and how Antigravity times
  its mode changes during setup. Two older quirks in reading replies would show up the same way: a reply carrying
  `"error": null` beside its result counts as a failure, and a reply that echoes the request id as a string instead of a
  number is ignored, so that request waits forever. Neither has been seen.
- **The two product-rule wordings above (R-XJB4D/R-X3YRS, R-H87KX)** are yours to overrule; reading either as a change
  of meaning would make it a follow-up, not a reason to hold the stack.
- **Sending in smaller batches** stays possible, per the decision, if long conversation IDs ever turn up.
- **A queued review finding now needs re-triage.** `trailing-checkpoint-reserve-test.md` asks for a test pinning the
  room Farhelm kept free in a saved session for its automatic replies to the agent: a fixed 64 messages, checked only
  when the user sends input. PR 04 replaced that with a check before every step that the step's worst case still fits,
  and its tests pin that check. I recommend closing the finding as superseded; it is still in the queue for your call.
- **Another queued finding was narrowed, not closed.** `trailing-direct-agent-acp-protocol-parsing-and-limits.md` asked
  for a bound on the opening conversation ID and for refusing over-long IDs in saved sessions. PR 04 does the first;
  your decision rules out the second. What is left there is a missing, empty or control-character opening ID.
- **Warning floods.** When an agent's input closes with many messages still waiting, each one is reported lost
  separately. After a flood of prompts that can be many warnings, which can push older history out of the transcript.
- **PR 04's remaining gaps.**
  - If the agent never reads its input again while a process it started keeps that input open, its output stays held
    back for good: the session keeps showing the agent as running, and its exit is not shown until the input closes.
  - If the agent writes more than 32 MiB while its output is held back, the oldest part is lost as an ordinary output
    gap. A permission question in the lost part is never shown, so the agent waits on a question nobody sees.
  - A restored over-limit session whose turn was still open cannot `/clear` until that turn ends; Replace still works.
  - The warning shown when such a session is restored could appear twice to a viewer if a reconnect comes before the
    next save. Not seen in tests.
- **PR 02 leaves out one optional test reference.** A test that already covers the Restart card was not added to its
  rule's list of enforcing tests; coverage is unchanged.

### The PRs

- PR 01, #5316: identify the conversation in launch approvals.
- PR 02, #5319: show the command in ACP restart approvals.
- PR 03, #5321: stop ACP setup when Guarded mode is lost.
- PR 04, #5350: keep busy ACP sessions recoverable, with the 128-byte conversation-ID limit.
- PR 05, #5351: show YOLO when an ACP agent switches out of Guarded.
- PR 06, #5352: wait for a real ACP mode reply before Guarded work.

### Checks run, reused and skipped

All runtime tests ran through `scripts/record-test-run.py` with the pinned nextest. Run on the whole stack after its
careful rebase onto main (since then only spec text and the triage-outcome archive's PR links changed, and main gained
only plan approvals, so these still cover the tip):

- `cargo nextest run -p farhelm-helm --lib -E 'test(/agent_requests/)'`: 162 passed (recorder run
  0d394e30-3938-46c1-8bc5-9c6747c3b0fb).
- `cargo nextest run -p farhelm-gui --lib -E 'test(/^approvals::/) | test(/^session_list::/) | test(/^permission/) | test(/^harness/)'`:
  721 passed (recorder run 6f4d346c-08e9-4d73-aff4-fe67b3e831d0).
- `cargo nextest run -p farhelm-supervisor --lib -E 'test(/direct_agent/)'`: 162 passed (recorder run
  5fb3493b-3ae2-43c1-bdce-1295ec9b9e98). Before PR 04 changed the safe-session-replacement test described above, the
  same selection had that one test failing (recorder run 43544705-f479-4d0f-a3ad-5c02ea257a33, kept); after the change
  it passed alone (`-E 'test(a_restart_never_carries_one_conversation_into_another)'`, recorder run
  858d4d05-3c96-435f-9cec-59405df074c6).
- `python3 scripts/check-gui-goldens.py`, the desktop app's screenshot goldens, on the tip: every picture matched
  (recorder run 5fbbbf6d-94ed-4118-b898-02e36625ffd9). PR 01 changed how approval cards draw their values; the existing
  pictures of approval cards still match.
- `cargo clippy` with `--all-targets -D warnings` on the supervisor, helm, proto and desktop crates: clean apart from an
  unused function in the helm's ntfy code that is already on main and that this stack does not touch.
- `cargo fmt --check`, the test-sleep checker, `check-changelog format`, `dprint check` on the edited Markdown and
  `spec-for check` (0 errors) after the last edit.

Run per PR while building, superseded by the runs above:

- PR 04: `cargo nextest run -p farhelm-supervisor --lib -E 'test(/direct_agent::/)'`, recorder runs
  8c4cd9dd-1197-4c6d-bb1f-45c2f0d7abe0 (126 passed), 0accdddd-f094-40c8-8ca4-f7843f456b02 and
  7251b15c-df53-4710-baad-d9b577beaba2 (127 passed each). One earlier run, 2fe9d0e1-570c-4f7f-97e8-78a24dfc4bf4, failed
  on a real pacing bug, since fixed.
- PR 05:
  `cargo nextest run -p farhelm-gui --lib -E 'test(/^session_list::row_marks_tests::/) | test(/^session_list::summary_tests::/) | test(/^harness::tests::/) | test(/^approvals::model_tests::/)'`,
  69 passed (recorder run bb15c4dd-7523-4603-83f8-8e8856776925).
- PR 06: the PR 04 selection, 129 passed (recorder runs 3edce35d-231b-4384-8081-80d48b7e02ae and
  57e642cd-84d0-46fa-bd7a-59cacdd4d8fd).

Skipped: the full workspace battery and the end-to-end suites. Every change sits in the supervisor's Antigravity code,
the helm's approval requests, the approval cards and the session row, and the targeted runs above cover each.

### The review gate's outcome

Each PR had an independent review at high effort. None found anything blocking, and their findings were fixed or are
listed above. The spec-compliance review ran on the whole stack in three shards. Its first round found wording to fix,
all applied in the stack: missing rule text for setup losing its asking mode, the conversation-ID bound's interaction
with the output journal, the sideways-scrolling approval text, the desktop's dependency on the protocol crate, and the
session-status-row wording above. Nothing needed you. The second round, on the fixed and rebased stack, was clean apart
from one routing gap: the part of the supervisor that runs Antigravity agents did not declare that it can affect the
product promise that terminals, status and the session list never wait on slow work, so that promise was never checked.
PR 04 now declares it, and a third round scoped to that promise found the stack complies (holding back one agent's
output never makes another session, the list or the user's typing wait). Final outcome: clean.

Two reviewers had their context summarized during the long reading; one re-read its rules before judging further, and
the other had already finished judging. Record-only notes from the review: a few rule texts could be tightened (one
rule's exception reads broader than the rules it summarizes), and a test that one held-back session leaves others
responsive would add coverage.
