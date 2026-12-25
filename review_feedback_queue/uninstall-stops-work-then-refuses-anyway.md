# Uninstall has the user stop their agents and only then says that it cannot run there

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user once added a machine on which Farhelm's supervisor had been started by hand. They choose Uninstall and are told
to stop the sessions on that host and close their tabs, then choose it again. They stop three agents in the middle of
their work and try again. Now it says that it only removes a supervisor that was set up from the Hosts panel. That was
true from the start, so the agents were stopped for nothing.

## Details

`uninstall_plan` calls `require_no_running_sessions` first (`crates/farhelm-helm/src/provisioning/service.rs:2455`). The
refusals that no stopping can change come later: a lib directory that is a symbolic link (2632), a supervisor not
running under Farhelm's service (2675), and a service loaded from another place (2687). The comment above the first one
admits it: "such a user may first be asked to stop sessions before hearing that uninstall cannot run on this layout at
all" (2626-2628).

Fix: make the inspection, which only reads, before refusing over sessions, and give a refusal about the layout first.
The session check still has to be repeated before anything is removed. Whether asking in the other order has a cost in
safety was not established.

Bucket: `high`. The layouts are uncommon, but the price is running work that the user was told to end. It could be
argued into `highest`. The user stops the sessions themselves, and their conversations can usually be resumed, so `high`
is suggested.

Confidence: confirmed from source for the order. Main has changed nearby uninstall texts since then, not this one, as of
`f3cacd97a`.

Possible cover: R-YWXCQ (`crates/farhelm-helm/src/provisioning/INTERNALS.md`) puts the link refusal before any other
check of the inspection. The session check runs earlier than that. The code comment states the behavior, and no rule was
found that accepts it.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was run.
