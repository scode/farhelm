# Typing exit in a terminal tab silently ends jobs the user left running on purpose

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In an ordinary terminal, a job started with nohup, or a detached tmux session, goes on running after the user types
exit. That is what those tools are for. In a Farhelm terminal tab the job is ended a moment after the shell exits.
Farhelm asks nothing and says nothing. The user comes back hours later and finds a training run or a download stopped
where they left it. Closing the tab with its button does warn that every process the shell started will be killed;
typing exit does not.

## Details

Bucket: `highest`, uncertain. The user's running work is ended without a word, by an established route: start a
background job in a tab and type exit. Ending what a tab started is specified behavior, so triage may lower it to `high`
and settle for telling the user.

Location: when a tab's shell exits, the supervisor closes the tab itself. `try_close_tab`
(`crates/farhelm-supervisor/src/service/core.rs:15821`) runs the ordinary close with `only_if_dead`, and
`close_host_tab` (`service/core/host_tabs.rs:1033`) sweeps the tab's processes before and after it ends the terminal.
The sweep (`reap_tab_processes`, `core.rs:16001`) ends the tab's systemd scope on Linux, and elsewhere finds processes
by the tab's environment marker. Neither nohup nor disown leaves the scope or removes the marker. The only trace is a
line in the supervisor's log.

The button's question says "Closing kills this terminal's shell and every process it started"
(`crates/gui/farhelm-gui/src/terminal/set.rs:682`). The docs say that closing a tab terminates background processes, and
in the next sentence that typing exit "closes it cleanly right away"
(`website/src/content/docs/docs/using/work-in-a-session.mdx`, "Open a shell beside the agent"), without saying that exit
ends them too. The session's main terminal behaves the other way: an agent or shell that exits by itself triggers no
search for what it left running (R-KSHJ6).

For a detached tmux session the server ends in the same way. A job inside it may survive where tmux moves its panes into
systemd scopes of their own (R-WYGMZ), but the server the user would attach to is gone. What this does to work started
outside Farhelm is a separate finding.

A Podman container started detached in the tab (`podman run -d`) is stopped the same way, although an ordinary terminal
would leave it running. The close asks Podman to stop the containers that belong to the tab's scope before it ends the
rest (`close_host_tab`, `crates/farhelm-supervisor/src/service/core/host_tabs.rs:1033`). The container is not deleted
unless it was started with `--rm`, and `podman start` brings it back. R-WTDKM (`CONTRACT/process-cleanup.md`) says which
scopes a close covers and accepts no silent stop on exit.

How to verify: follow the calls above. A test would start a job under nohup in a tab on a host with a systemd user
manager, send exit, and see the job gone and nothing reported.

Fix, from small to large: say in the docs that exit ends everything the tab started; when the automatic close ends live
processes, raise a notice that names them, containers included; or keep the tab listed while programs it started still
run, so that the user decides.

Possible cover: R-91B8Y and R-1TMAS specify that ending a tab ends its processes and give no reason. R-1S92G gives one
for services that startup files began: "the tab shell is itself what closing the tab promises to kill". R-X6VMT gives
one for the silent disappearance: "a tab's shell exiting is the user being done with the tab". That does not hold for a
job left running on purpose, and no rule says that ending such a job without a word is accepted.

Confidence: confirmed from source for the kill and the silence, not executed; how many users do this is not known. From
the whole-product user-experience review; two reviewers reported it.
