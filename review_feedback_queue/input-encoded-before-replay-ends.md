# Right after a supervisor restart, a paste can be sent in the wrong form and run line by line

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Just after Farhelm's supervisor restarts, a terminal can be shown as live while Farhelm is still rebuilding its state. A
paste of several lines in that short window can reach the shell or agent as if typed, so each line runs or submits by
itself. Arrow keys and mouse actions can also be sent in the wrong form. Farhelm refuses its own prompts in this window
for that reason, but not the user's input.

## Details

Bucket: `other`. Pasted lines would run one by one, which could be `highest`, but nobody has shown that a viewer goes
live before a replay ends. By the established-route rule it stays in other until that is shown.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-hosts-terminal-2/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: CONTRACT/terminal-core.md R-XDFJ3 describes the same effect as a known gap, but only after
output was lost. Here nothing is lost and the right modes are known once the replay ends.

HostAttach::send_input (crates/farhelm-supervisor/src/service/grid_stream.rs:1073) encodes with the runtime status's
modes and never looks at its caught_up flag. The encoder in crates/farhelm-supervisor/src/grid_input.rs is given the
wrong modes; it is not itself wrong. In the service code that flag is read only for prompts (service/core.rs:13051), for
the restart seed (service/core/host_restart.rs:474) and by the ticker (service/ticker.rs:1528).

Route: (1) reload and re-adoption adopt a recovered host with HostTerminal::adopt_found(.., Adoption::Recovered) and use
the Ok result at once (service/core/host_handover.rs:801 and :1642). Adoption restores the snapshot but does not wait
for the rest of the journal (hosts/terminal.rs, the doc comment on adopt). (2) The attach's check, host_attach_refusal
(service/handlers.rs:1708-1725), refuses only an unavailable terminal. (3) GridStream::catch_up
(service/grid_stream.rs:426) waits only for the size, then sends the screen as it stands and ReplayComplete; it does not
wait for caught_up. (4) The app calls the terminal live on ReplayComplete
(crates/farhelm-helm-client/src/terminal.rs:871; crates/gui/farhelm-gui/src/terminal/attached.rs:795, 1420) and leaves
bracketing to the supervisor (attached.rs:1679). (5) service/connection.rs:550 hands input to send_input with no further
check. So nothing orders the end of the replay before the first input.

How long: at startup the supervisor adopts hosts before it accepts connections (Supervisor::serve, service/core.rs:8714
onward), so the replay has a head start of the rest of startup plus the viewer's reconnect. An ordinary stop leaves
under 1 MiB to replay (R-01600), which is probably over by then. The window is likelier with a large tail after a crash
(checkpoints can be 8 MiB apart, and the journal holds 32 MiB: hosts/terminal/INTERNALS.md, R-0FVFV and R-CD4XT), many
terminals replaying at once, a loaded machine, or re-adoption in a running supervisor, which has no such head start. No
measured replay time was found: R-0FVFV says catch-up was not measured.

Spec: hosts/terminal/CONTRACT.md, R-21907, refuses prompts until catch-up, 'Why: before catch-up the modes the emulator
holds are a past screen's.' R-Z2KD2 and grid/INTERNALS.md, R-GMX29, have viewer input encoded from the status without
waiting and say nothing about recovery. No rule was found that accepts it for viewer input, so the spec needs a sentence
either way.

Verify: follow the five steps. No test the reviewer read sends viewer input during a recovered replay;
a_prompt_waits_for_a_recovered_host_terminal_to_catch_up covers prompts only.

Fix: have GridStream::catch_up wait for caught_up before ReplayComplete, with a bound, or have send_input refuse input
until then, without waiting on the connection's read path. Add a test beside the prompt one.

Confidence: confirmed by source for the missing check at every layer. Likely for a user meeting it: the unverified
premise is that a viewer goes live before a replay ends. Not observed in execution.

What would move it to `highest` (or `high`): a measured or observed case where a viewer goes live, and can paste, before
a recovered terminal's replay ends.

Possible cover: CONTRACT/terminal-core.md, R-XDFJ3, describes the same effect ('A multi-line paste into a shell may then
run line by line instead of arriving as one block') as a known gap, but only after output was lost. Here nothing is lost
and the right modes are known once the replay ends.
