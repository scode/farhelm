# Restart does not name a prompt that left the queue but never reached the agent

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user sends a prompt and then restarts the session before the prompt has reached the agent, for example because the
agent stopped reading its input. The restarted session shows the prompt as sent, no agent received it, and nothing says
so. Prompts that were still waiting in the queue do get a warning.

## Details

Bucket: `highest`. Uncertain between `highest` and `high`. On the ordinary route the prompt's text stays in the
transcript, which points to `high`. When the session host is gone, or a reload replaces the transcript, the submitted
text goes too and nothing names it. Whether that counts as losing user-owned work is the maintainer's call, so the
higher bucket is taken.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-direct-runtime-2/f5`, `sup-direct-runtime-1/l2`, `sup-direct-runtime-2/l1`,
`sup-core-direct-3/l6`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: No queue file covers it. R-ACCKR and R-ATSYP require Restart to name each prompt the run
still held, but sit in rules about the queue. R-650Q4 says a host's shutdown at Restart drops unwritten input, without a
reason and without saying the user goes untold. R-KTME5 accepts losing the transcript when the host is gone, not the
missing warning.

Location: `crates/farhelm-supervisor/src/direct_agent/runtime.rs:2321`. From reading the source; nothing was executed.

A prompt that leaves the queue, or goes straight out, enters the transcript as UserPrompt in the step that sends it, and
its message becomes an Intent in `Core::intents`. It is delivered only after a checkpoint holding it is accepted, the
connection's one Input slot is free and the host has written it (flush, `runtime.rs`; R-650Q4). Restart takes CarriedRun
from `carried_run()` (`runtime.rs:3453`, `Core::carried_run` at 2321), whose three fields are the transcript, the
conversation and `queued`, filled from `driver.queued_prompts()`. `restart_carry`
(`crates/farhelm-supervisor/src/service/core/direct_agents.rs:869-915`) warns only for `queued`. Nothing reads the user
intents still pending. The two other ways a run ends do warn for them: `end_driver` on the agent's exit ('was not
delivered: the agent ended', `runtime.rs:1417`) and `warn_about_lost_input` on a reconnect (1591). A closed runtime
processes no exit, so `end_driver` does not run for the old run on Restart.

Route, and how wide it is:

- Any prompt followed at once by a Restart the user consents to, inside about one checkpoint round trip. That is short.
- An agent that has stopped reading its input, which is a likely reason to restart. The host counts bytes as written
  once they are in the pipe, so this needs more unread input than the pipe holds: several large prompts, or a prompt
  behind other large messages. Prompts sent after that point stay pending until the Restart, however long it takes.
- The host dies, or is refused for good, before the prompt is written. retire() (`runtime.rs`) keeps only
  `driver.queued_prompts()` in `dropped_queue` and drops the core with its intents. No exit record is read, so
  `end_driver` never runs, and `warn_about_lost_input` runs only when a rebuilt core replaces the old one. `carried_run`
  then returns an empty transcript plus that queue. The prompt is gone from the transcript too, and neither the Restart
  nor anything else names it.
- A special case: the release itself happens after the close. `on_event` (`runtime.rs:4334`) and `Feed::take` apply
  events without looking at state.closed, and serve() checks `is_closed` only at the top of its loop. A turn's end read
  in that round releases a waiting prompt (`acp.rs` `end_turn`, then `send_queued`, 3403-3425, 3461) into the closed
  run.

Rules: R-ACCKR says 'Restart drops what the run still holds too ... and names each in a warning', and R-ATSYP
(`CONTRACT/direct-agents.md`) 'names each prompt the old run still held in a warning'. Both sit in rules about the
queue, so they may not have meant a released prompt. No rule I read accepts losing one silently.

Fix: have `carried_run`, and retire for a dropped core, add the user prompts whose intents are not known to be written,
with wording that says 'may not have been delivered' for those already handed to the host. KnownRun needs the same for a
runtime reopened after a failed Restart or Delete.

Suggested bucket: other. The window is usually short, and the prompt's text stays readable in the carried transcript
except when the host is gone. Raise it to high if silent loss of a typed prompt is judged severe. Confidence: confirmed
from source; not observed in execution.

Possible cover: none known.

Three more records describe the same defect. They add:

- The shipped direct agent takes prompts during a turn (R-7SXR6; `takes_prompt_mid_turn` in `antigravity.rs` is true),
  so a prompt sent then skips the queue. It becomes a write-ahead message at once and stays one while its checkpoint is
  awaited, while earlier input is unacknowledged, or while the agent is not reading its input. The user's consent to
  stop a working agent does not mention a lost prompt.
- With that agent, the special case above needs a permission request or a cancel already sent. The likely sequence is a
  cancel, a new prompt, then Restart as the cancelled turn ends.
- For that special case, `close_if`'s doc knows that a prompt can be "released into a closed runtime whose task sends
  nothing more", but argues only that it cannot start work, not that its warning is lost. R-BQ832 says "A closed runtime
  refuses input, so nothing sent after the close is taken and then lost", and "the transcript carried is the run's as
  the close left it".
- `known_run` (`runtime.rs:3125`) has the same omission. It matters only if the reopened runtime never adopts the host;
  one that does restores the messages from the host's checkpoint. retire is at `runtime.rs:3720`, and flush at 4387.
- A small message to a stuck agent usually fits the pipe and counts as written, so that route needs a full pipe.
- If a session/load replay replaces the carried transcript, the prompt's text goes too.
- Tests: the tests of `carried_run` (`runtime/tests.rs:3572`, 3579, 9099) cover queued prompts only.
- Fix: have all three readers also return the unwritten user prompts and warn about each. Ignoring events after the
  close fixes only the special case.
- The reviewers' buckets were other (three) and highest, unsettled (one).
