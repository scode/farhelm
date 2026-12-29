# Antigravity drift check never reads the follow-up turn before trying to stop it

Reviewed commit: 2a9778d32b78bebcb9df27b5bd4a0fb1240381ae

## TLDR

The real-agent check can report a failure before even requesting cancellation of the carried command.

## Details

Review lifecycle-3/l5 at 2a9778d32b78bebcb9df27b5bd4a0fb1240381ae

In crates/farhelm/tests/e2e/real_agent_capture/drift/acp_mid_turn_prompt.rs:58-65,89-121,150-174,203-219 the successful
path between attach and the lookup never drains the viewer. The only read in started returns an error. handoff watches
the wire and shell separately. Adjacent acp_base.rs:403-420 only writes via
crates/farhelm/tests/e2e/direct_viewer.rs:121-135. on at 200-202 reads the stored vector populated by read_one at
139-154 through try_until at 178-190. Neither prompt's start can be in that vector when looked up. Trace the successful
path to verify. Wait through the second start on channel 1 with try_until, check it follows the superseded turn, then
recheck the shell and wire before sending the targeted stop.

Suggested bucket: other, maintainer drift coverage fails. Confidence: confirmed by source, no live run.

Possible coverage: none
