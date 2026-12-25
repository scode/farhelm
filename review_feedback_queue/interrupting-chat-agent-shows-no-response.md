# Interrupting a chat agent gives no sign that the key was received

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user presses Escape to stop the agent. The line still says 'Working', with its clock running and the same command
named. They press again and nothing changes. If the agent takes a while to stop, or never does, they cannot tell whether
Farhelm heard them. A correction they send now shows as queued, although this agent normally takes prompts while it
works. Pressing Escape once more then takes that correction back out of the queue.

If the connection to the host has dropped, the press is thrown away without a word and the agent works on. Enter in the
same state does say that nothing was sent.

## Details

Bucket: `high`. Stopping a turn is an everyday and often urgent action, and every slow stop looks like a broken key.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

`cancel_turn` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:4327-4351`) sends the request and records nothing. When
the view is not live, or covered, it returns false, which `interrupt` ignores (`view.rs:4309-4314`). `activity_state`
(`view.rs:8196`) has no state for a requested stop.

The supervisor sends `session/cancel` once per turn and answers further requests with success and no event
(`crates/farhelm-supervisor/src/direct_agent/acp.rs:5180-5213`). Viewers see something only if a request or form was
waiting, or if output had been lost. After a cancel no prompt goes out until the agent ends the turn (`mid_turn_open`,
`acp.rs:3455-3464`), and nothing limits that wait. Taking back a queued prompt is silent in the same way while the
host's confirmation is outstanding (`retract`, `view.rs:4267-4290`).

Verify with an agent stub that ignores `session/cancel`: press Escape and watch the activity line.

Fix: carry the pending cancel to viewers and show 'Stopping…' in place of 'Working'. After some seconds say that the
agent has not stopped yet and that the session's Stop ends it. While disconnected, refuse the press with the same kind
of note as Enter.

Confidence: confirmed from source for the missing sign. How long a real agent takes to stop was not measured. Possible
cover: `R-HCKBW` (one cancel per turn), `R-DBDAA` (what the keys do) and `R-7SXR6` (a prompt waits after a cancel)
describe the behavior; none accepts showing nothing.
