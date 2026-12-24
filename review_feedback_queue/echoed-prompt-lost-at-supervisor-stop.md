# A prompt shown as sent just before the supervisor stops can vanish without a word

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If you send a prompt to a directly integrated agent in the moment before Farhelm's supervisor stops or crashes, the app
can show it as sent, or as waiting at the agent. After reconnecting, the prompt is simply gone: the agent never got it
and nothing says so.

## Details

Bucket: `high`. A prompt the user saw as sent or queued disappears and nothing says so. The window is one checkpoint
round trip and the text can be typed again, so the reviewer suggested `other`; the higher bucket is used, as for
trailing-reopened-runtime-lost-prompt-unwarned.md.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-direct-runtime-4/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Possible cover: R-4TAK1 says an input change missing from the checkpoint can be lost at an
orderly stop. The reason it gives covers removals, which viewers were not shown; a prompt was shown. R-ATSYP promises
that the queue outlives supervisor restarts, without this exception.
(crates/farhelm-supervisor/src/direct_agent/INTERNALS.md, R-4TAK1)

Location: `crates/farhelm-supervisor/src/direct_agent/runtime.rs:3218`. From reading the source; nothing was executed.

`DirectAgentHandle::input` hands the prompt to the core and calls refresh(), which publishes its UserPrompt, or the
queue update listing it, to viewers at once (`runtime.rs:3218` onward). The checkpoint and the send come later, in the
runtime task's flush(). serve() tests `is_closed()` at the top of its loop, before flush(), and returns `Ended::Closed`,
so a close that lands first drops the accepted prompt; `INTERNALS.md` R-4TAK1 says an orderly stop takes no final
checkpoint. `Supervisor::stop_in_order` (`service/core.rs`) ends the viewers, checkpoints terminal hosts, waits for
pending version holds and then closes the direct runtimes; none of those waits for a direct runtime's accepted input to
be checkpointed. `Core::on_input` sets `urgent` for every accepted input, so the window is one checkpoint (encode, send,
acceptance), not the 2 s interval, for sent and queued prompts alike. A new supervisor process has no old core, so
`warn_about_lost_input`, which names such losses after a reconnect within one process, never runs.

App side, read: `DirectAgentView::output` calls `settle_in_flight` on the UserPrompt's ID, which removes the prompt from
`in_flight` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:2978-2981` and 3098-3107). A reattach settles only what is
still in `in_flight` (`settle_cut_off`, same file), so a prompt already echoed is neither handed back nor named when the
new snapshot, which replaces the transcript, lacks it. A queue update listing the prompt settles it the same way
(`queue_updated`, `view.rs:3169`).

Removals from the queue are already held back from viewers until a checkpoint holds them (`sync_viewers`); additions and
sends are not. The end-to-end test `queued_prompts_outlive_their_viewer_and_a_supervisor_restart`
(`crates/farhelm/tests/e2e/direct_agents.rs:1644`) says so in its comment ('a prompt joining the queue reaches viewers
without waiting for a checkpoint') and takes a prompt back before the restart to be sure the queue is saved, so it does
not cover this window.

How to verify: trace input(), refresh(), serve(), `stop_in_order()` and the two view functions. Fix: let an orderly
close finish one flush of accepted input, or hold a prompt's echo and queue update back until its checkpoint is
accepted, as removals are; the second also covers a crash.

Suggested bucket: other. The window is one checkpoint round trip to a local host, and the text can be typed again.
Confidence: likely. Confirmed from source: the order of echo and checkpoint, the close before flush, and the app
forgetting an echoed prompt. Not established: how often a stop lands in the window; in an orderly stop the runtime keeps
running, and can still save the prompt, while viewers are ended and holds are waited for, so a crash or kill is the
easier route. Nothing was run.

Possible cover: R-4TAK1 and R-650Q4, quoted next. `CONTRACT/durability-and-upgrades.md` R-XJFA6 accepts some outcomes of
'a supervisor crash that lands at one exact moment of an operation', but speaks of cleanup and resume rules and does not
list a lost prompt.

The reviewer thought it possibly accepted. `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` R-4TAK1: 'An input
change missing from that checkpoint, including a queue discard or a retraction, can be lost; viewers were never shown
such a removal'. `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` R-650Q4: 'After process restart only the
accepted checkpoint and journal remain.' Against dropping: the reason R-4TAK1 gives covers removals only, which viewers
were not shown, while a prompt was shown; and the product rule R-ATSYP (`CONTRACT/direct-agents.md`) says of the queue,
with no exception for this window: 'Since the queue lives on the host, it outlives the desktop app, disconnects and
supervisor restarts'.
