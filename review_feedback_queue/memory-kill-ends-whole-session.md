# On Linux, one command killed for lack of memory takes the whole session with it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On a Linux machine with modest memory, an agent starts a large build. Memory runs out and the system kills one compiler
process. In an ordinary SSH login the build would report a failure and the agent would carry on. In Farhelm the rest of
the session is ended as well: the agent in the middle of its turn, a development server it started, and its other jobs.
In a shell tab, the shell and everything running in it goes. The session shows as exited and nothing mentions memory, so
the user restarts the agent, it runs the same build, and it ends again.

## Details

Every session and every shell tab on Linux runs in its own systemd scope. `launch_prefix`
(`crates/farhelm-supervisor/src/scope.rs:1101-1131`) builds `systemd-run --user --scope --collect --quiet ... --unit=`
and passes no `OOMPolicy`. According to `systemd.scope(5)`, a scope then takes the manager's `DefaultOOMPolicy=`. With
`stop`, when one process of the unit is killed by the kernel's out-of-memory killer, "the unit is terminated cleanly by
the service manager". The shipped default is `stop`. A user manager on Ubuntu 24.04 (systemd 255) reported
`DefaultOOMPolicy=stop`.

systemd's release notes for version 253 say that scopes now support the setting and that login sessions default to
`continue`, "allowing login scopes to survive the OOM killer terminating some processes in the scope". Farhelm's scopes
are not login sessions, so they do not get that. Hosts with an older systemd are not affected.

The project has seen the effect in its own test runs. `crates/agent-host/TESTING.md:97-99` says that a
`systemd-run --user --scope` without the setting lost everything: "one mutant pushed a test past the cap, systemd's
default policy then stopped the whole scope". That run had a memory cap on the scope, and Farhelm's sessions have none.

The row's wording comes from `ended_words` in `crates/gui/farhelm-gui/src/session_list/status.rs`: "Exited" with a code,
or "code unknown". A search found no mention of memory for a session that ended.

To verify, start a scope with the same arguments, read its `OOMPolicy` property, and let one child in it be killed for
memory. Do this in a capped, disposable environment, never on a shared machine.

A fix passes `-p OOMPolicy=continue` where the installed systemd supports it for scopes, found out the way `scope.rs`
already does for `--expand-environment`. Telling the user that a process was killed for lack of memory would be a useful
second step.

Confidence: likely. The missing setting is confirmed from source and the policy from systemd's documentation. Not
observed: the machine-wide case (no cap on the scope) and the exact status shown. Not checked: whether a distribution
changes the default.

Suggested bucket: `highest`, because running processes the user owns are lost, which that bucket names. It could be
argued down to `high`: the machine must run out of memory first, and the conversation can usually be resumed.

Possible cover: none. R-CEY1Z and R-SCDAF require the scope and say nothing about memory.
`memory-pressure-kill-can-end-all-sessions.md` in this queue is about another service choosing the supervisor's own
group, and its planned fix (`plans/queue/agents-start-behind-wrappers.md`, PR 6) changes only the supervisor's service
file.

This came from the whole-product user-experience review. It was read from source and not reproduced.
