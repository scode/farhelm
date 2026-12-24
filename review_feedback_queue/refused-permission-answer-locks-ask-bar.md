# A permission answer the host refuses leaves the question on screen with its buttons dead

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

You answer an agent's permission question at a moment the host cannot pass input to the agent. A warning appears, but
the question stays up looking as if it were being answered, and every button and key for it is dead. You cannot answer
until the pane reattaches, for example after switching sessions and back.

## Details

Bucket: `high`. Rare trigger, severe effect: a waiting question the user can see and cannot answer until the pane
reattaches. The reviewers were split between high and other, so I took the higher one.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-direct-view-1/f3`, `gui-direct-view-2/f1`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: R-PS4ZX and R-HCKBW specify the refusal and the warning; neither accepts an ask bar that
can no longer be answered. The queued Antigravity questions plan adds a refusal that names its request for questions
only, not for permission answers.

Location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:4156`. Bare names such as `view.rs`, `slash.rs`,
`transcript.rs`, `links.rs`, `grid.rs`, `tests.rs`, `tests/work.rs` and `transcript/work.rs` are in
`crates/gui/farhelm-gui/src/direct_agent/`. Bare `acp.rs` and `runtime.rs` are in
`crates/farhelm-supervisor/src/direct_agent/`. Line numbers are at the reviewed commit. Everything here comes from
reading source and spec; nothing was run.

answer() sets self.answering (view.rs:4156). ask_ready then returns false (:4288) and the bar draws busy (:8029).
answering is cleared only by PermissionResolved for that ID (:3026-3030), a new attachment (:3492), or settle_sending
when a different request waits first (:3738-3743). A refused answer produces none of these: on the supervisor,
runtime.rs:1500-1502 returns Err for any input but a retraction while the agent's output is deferred or there is no room
for a step, and service/direct_stream.rs turns a refusal of anything but a prompt into a plain warning Notice that names
no input (Refusal::into_output). The attachment goes on by design (that file's '# Input' docs). R-PS4ZX
(crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:947) tells the user the agent is not reading its input, which
implies trying again later. The supervisor already knows this trap: the doc of permission_request in acp.rs:5589-5591
avoids offering a choice that can only fail because it 'would leave the ask bar waiting on an answer that never comes'.
The other transient refusal I checked, 'the agent's host is not connected right now', heals itself, since re-adoption
detaches viewers. How to verify: answer a request in a view test, deliver a Warning notice without PermissionResolved,
and see that a second answer sends nothing. I found no test of a refused answer by searching tests.rs. Fix: name the
request in the refusal as PromptRefused names a prompt, and clear answering on it, restarting the guard.

Confidence: confirmed from source that the state is reachable; not executed. A request is accepted while room for a step
remains; the agent's further requests then each add a reply (the flood that runtime/tests.rs:700-760 drives) until
step_room fails. Neither defer_at (runtime.rs:920-926) nor the deferral withdraws a waiting request, on_input refuses
every input but a retraction (:1500-1502), and the output later resumes with the viewers still attached (:155-160), so
nothing clears the lock.

Possible cover: none found in R-N40W8 or R-HCKBW, neither of which accepts a refused answer staying locked.

The refusal's own comment in the host's runtime (`crates/farhelm-supervisor/src/direct_agent/runtime.rs:1496-1502`) says
that the viewer 'hears why and can send it again later'. The view makes that retry impossible, also after the backlog
has drained. The refusal can also be dropped past the refusal backlog
(`crates/farhelm-supervisor/src/service/direct_stream.rs:95-105`, `279-298`), so the fix needs a fallback for a refusal
that never arrives.

Cancelling the turn is only a partial way out. It resolves the request only if the host takes the cancel, which the same
check refuses while the backpressure lasts, and it gives up the turn. With a request waiting and no turn open, which
R-S4ME6 allows, Escape and Ctrl+C send nothing (`cancel_turn`, `view.rs:4113-4139`), so only a reattach is left.

No test in `tests.rs` delivers a Warning notice after an answer with the request still pending. How often an agent backs
its input up this far with a request waiting is not established.
