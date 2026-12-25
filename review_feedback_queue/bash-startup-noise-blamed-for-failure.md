# Harmless bash messages are shown at every start of an agent without a terminal and quoted when it fails

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Some agents, such as Antigravity (Farhelm), are drawn by Farhelm itself and run without a terminal. On a host whose
login shell is bash, bash complains about the missing terminal each time such a session starts: "cannot set terminal
process group" and "no job control in this shell". Farhelm shows these lines while the agent starts. If the start then
fails without a message of its own, Farhelm quotes the same two lines as the last error output, and the user goes
looking for a terminal problem that does not exist.

## Details

Confidence: likely. Farhelm's side is confirmed from source. That bash prints these two lines for this command is
well-known behavior of an interactive bash without a terminal and was not run here. Suggested bucket: `other`: brief
noise on a healthy start, and misleading only when a start fails silently.

These agents are started through the same interactive login shell command as terminal agents
(`crates/farhelm-supervisor/src/launch.rs:1010-1017`), but their host gives them a session without a terminal
(`crates/agent-host/src/spawn.rs:455`). `on_stderr_line`
(`crates/farhelm-supervisor/src/direct_agent/runtime.rs:1121-1147`) turns the first 40 error output lines of a start
into visible notices and keeps every line for the error excerpt. The excerpt is added by `append_launch_excerpt`
(`crates/farhelm-supervisor/src/service/launch_artifacts.rs:77-90`), as "last agent error output", and by
`Core::excerpt` (`runtime.rs:1483-1500`), for example after "the agent ended before its session opened". A search of the
crates for either message finds no filter. The notices disappear once the agent is ready. A missing program is not
affected, since its own report outranks this text.

How to verify: start such a session on a host with bash whose `.bash_profile` exits early, and read the notices and the
row's error.

Fix: for a launch without a terminal, leave these two known lines out of the notices and the excerpt, and quote nothing
when nothing else was printed.

Rules that might seem to cover it: R-20EX4 (`CONTRACT/checkouts.md`) and R-8SQ2T (direct agent module) require startup
output to be shown as notices and quoted on failure, so that clone progress and failure reasons are seen. Neither
mentions output that the shell prints at every start for lack of a terminal.

From the whole-product user-experience review at the reviewed commit. Source analysis only; nothing was run.
