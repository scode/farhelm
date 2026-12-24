# A prompt lost across a failed Delete or Restart gets no warning when the host is adopted again

Reviewed commit: e734645f07093eba5de0e895f525f62ace42e65b

## TLDR

The user sends a prompt while the agent's host is slow or stuck. A Delete or Restart then fails and the session comes
back. If the host had not saved that prompt, it disappears and nothing says so.

## Details

Bucket: `high`. A submitted prompt disappears and nothing says so. The reviewer suggested `other`. The independent check
agreed it is outside `highest`, because the defect is the missing warning, which would not carry the text anyway, and
left `high` or `other` open; the higher one is recorded. That a prompt can be typed again and the window is narrow could
make it `other`.

From the trailing review of `02a74e952997cc98d1e886eb6f45f1ea7fd79321..e734645f07093eba5de0e895f525f62ace42e65b` (run
`49f55b64-44ef-47fe-afb9-c8dfd78b50e8`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Source and contract analysis only. Line numbers are at the reviewed commit.

### Reviewer record `direct-restart/f1`

After a failed Delete or Restart, a prompt the host had not yet checkpointed vanishes without a warning when the
reopened runtime adopts the host, although the closed runtime's queue was handed to it

Location: `crates/farhelm-supervisor/src/direct_agent/runtime.rs:4110` (findings log line 11).

Commit: b58fa9fd1e9399591bcc8da18af4aec4aaab4334 (it introduced KnownRun.queued and leaves it unused at adoption; the
missing warning itself predates it).

Details: serve() warns about input the stored checkpoint does not hold only by comparing with state.core (runtime.rs
~4110-4117). A runtime reopened by reopen_previous_runtime (service/core/direct_agents.rs ~3975) starts with core None.
What it knows of held prompts is SharedState::dropped_queue, seeded from KnownRun::queued. At adoption the core restored
from the checkpoint is installed and every reader uses it; dropped_queue is never compared with it. Closing takes no
final checkpoint. Messages accepted but not yet recorded (intents) are not in KnownRun at all.

Window: every accepted input sets urgent (Core::on_input, runtime.rs ~1518), flush() then checkpoints before anything
else, so on a healthy host it is about one round trip. It lasts as long as a host that does not answer while its link
still reads Connected. Such a host can fail the Delete and be adopted later.

Rule: direct_agent/CONTRACT.md R-650Q4: 'each lost message or queued prompt gets a warning, one each'.

Tests: a_reopened_runtime_offers_the_closed_ones_choice_until_it_adopts_the_host covers adoption for the model choice
only; a_restart_after_a_failed_delete_ended_the_host_keeps_what_the_user_last_did covers held prompts only when the host
never comes back.

Fix: hand on the unrecorded message kinds too, and at first adoption warn for each known queued prompt and unrecorded
message the restored core lacks, as warn_about_lost_input does.

Suggested bucket: other. A typed prompt is lost silently, but it can be typed again and the window is narrow.
Confidence: confirmed by source for the mechanism; not observed in execution, and how often it is met is unknown.

possible_cover: R-650Q4 speaks of a replacement after a lost connection and says that after a process restart only the
checkpoint remains; it names no runtime reopened within one supervisor.

proposed_drop: none

Extended from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-direct-runtime-2/l6`, `sup-core-direct-2/f4`.

Two reviewers of `4e37eb7dfda23b360aa77897bab84c00336c7631` reported this again (from reading the source;
`direct_agent/runtime.rs:4073-4082` and `service/core/direct_agents.rs:3972-4003`). They add:

- A /clear's discard and a retraction that no checkpoint holds yet are lost in the same way, so removed prompts can come
  back into the queue and be sent, also without a warning.
- The Restart refusals after the close that reopen the run are an unreadable child root (the process table cannot be
  read), an unconfirmed sweep, an earlier host not ended, a changed offer and a failed claim.
- Possible cover for the Delete half: R-1N89H (`CONTRACT/sessions-delete.md`) says a failed Delete may leave partial
  progress with no rollback, and R-QV14R that "reviewers must not flag partial deletion alone as a defect". R-QV14R
  limits the allowance to Delete, so the Restart half stands either way. R-4TAK1 accepts lost input changes only for an
  orderly supervisor stop.
- The fix should also hand on unsaved removals in KnownRun, not only queued prompts and unrecorded messages.
