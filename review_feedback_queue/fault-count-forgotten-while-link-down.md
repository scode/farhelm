# A terminal's protocol-fault count is forgotten after 15 s even if the link dropped meanwhile

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a terminal's server keeps sending unreadable data and the connection also drops now and then, the app can start its
limited retries over from the beginning. It then takes longer to stop and show the error with Reconnect, or may not stop
while the pattern lasts.

## Details

Bucket: `other`. The effect is extra bounded restarts in a rare mix of link drops and format faults. Nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-terminal-attached-2/f1`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: The module docs (`attached.rs:135-137`) describe this behavior on purpose, but they are
not a spec rule and contradict `R-QN2WF`. The filter "Rare, self-correcting glitches and imprecise diagnostics" is
close, but a longer series of restarts is not clearly one of its listed consequences, and the rule and the code comment
still disagree.

Location: `crates/gui/farhelm-gui/src/terminal/attached.rs:1201`

replay_complete (attached.rs:1201-1213) arms forget_faults for FAULTS_FORGOTTEN_AFTER (15 s) when a restart goes live
with faults > 0. Only fail (:1332), reconnect (:956) and retire (:1997) clear it, and another replay_complete replaces
it. stream_changed (:1224-1295) sets live = false on Reconnecting but leaves the timer running. Sequence by source:
fault; restart goes live at t=0; link drops at t=1 s; the stream does not go live again before t=15 s; the timer fires
and sets faults = 0, though the restart was live for 1 s; a fault in the reattach's replay then waits rung 1 rather than
rung 2 or later. R-QN2WF (crates/gui/farhelm-gui/src/terminal/CONTRACT.md): 'A restart that stays live for 15 s
(`FAULTS_FORGOTTEN_AFTER` in `chrome.rs`) with no fault has its protocol-fault count forgotten.' The module docs
(attached.rs:135-137) describe the opposite on purpose: 'A drop the stream recovers from meanwhile does not stop that
clock, but its reattach going live starts it again.' Spec and code documentation disagree. The direct-agent surface does
the same: went_live arms the timer (direct_agent/view.rs:3457-3470) and its stream_changed (:3473-3510) does not clear
it. The enforcing test, attached/tests.rs:2311 (the_fault_count_starts_over_only_once_a_restart_has_held), only covers a
restart still live when the time is up, so it passes either way.

How to verify: read the paths above, or extend that test with drop_link after the restart goes live, 15 s of outage, a
reattach and a fault, and look at the attempt number.

Fix: clear forget_faults in both stream_changed functions when the attachment ends (going live again re-arms it because
faults is still > 0), or amend the rule to the documented behavior.

Confidence: confirmed by source reading for the count reset; not observed in execution. No shipped peer that produces
this mix was identified.

Possible cover: the module docs' sentence at attached.rs:136-137 states the behavior but is not a spec rule.
