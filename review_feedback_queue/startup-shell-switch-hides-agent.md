# On a host whose startup file opens tmux or another shell, the agent never starts and nothing says so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Many people have a line in their server's shell startup file that opens tmux, or that switches from bash to zsh where
they cannot change the login shell. On such a host, every agent session in Farhelm opens onto that tmux or shell. The
agent never starts and a typed first message goes nowhere, but the session looks live and shows no error. The user may
think that Farhelm is broken or type their request into a shell. Only when they leave that shell does Farhelm say that a
startup file probably replaced the login shell.

## Details

Confidence: confirmed from source. How many users have such a line, and how many of those lines skip a shell that was
started with a command, is a judgment. Suggested bucket: `high`, because it defeats every launch on an affected host
without a hint. An argument for `other` is that the user can recognize their own tmux.

A launch runs `<login shell> -l -i -c "exec farhelm internal launch ..."`
(`crates/farhelm-supervisor/src/launch.rs:969-1017`), so interactive startup files run first. `TMUX` is never set in a
session, so the usual guard does not stop a tmux line. `wrapper_failure_detail` returns nothing while the terminal is
alive (`crates/farhelm-supervisor/src/service/launch_artifacts.rs:196-198`); its explanation (`236-240`) appears only
after the shell has ended. The notice for an agent that stays silent is armed only once the launch step has handed over
to the agent (`handoff_seen_before_input`, `crates/farhelm-supervisor/src/service/capture.rs:188-203`), so it never
fires here. An e2e test pins that the tmux line runs (`crates/farhelm/tests/e2e/host_creates.rs:1068-1071`).

Farhelm already holds the evidence: the launch file is still unread and the handover marker is missing.

Fix: when the launch file of a live terminal is still unread after 15 to 30 seconds, show a notice above the terminal,
for example "Claude has not started yet. Your shell's startup files are still running on this host. A startup file that
opens tmux or another shell keeps the agent from starting." Startup files that ask for something, such as an SSH key
passphrase, reach the same state, so the wording must fit them. Also document a guard in the install and
add-a-remote-host pages: skip the switch when `TERM_PROGRAM` is `farhelm`, which every Farhelm terminal sets, or when
the shell was started with a command.

Rules that might seem to cover it: R-YSYHS (`CONTRACT/terminal-tabs.md`) describes the tmux case and says "Accepted gap:
keeping a login shell's startup files from exec'ing tmux is the user's to arrange; Farhelm does not prevent it." This
finding does not ask Farhelm to prevent it. It is about the user never being told that there is something to arrange,
and the rule does not name startup files that switch to another shell. R-JFMA1 accepts such shells only for its own
subject, how long an app version is kept. The same setup on the user's own Mac keeps the app from opening
(`startup-shell-switch-blocks-app.md`).

From the whole-product user-experience review at the reviewed commit. Source analysis only; nothing was run.
