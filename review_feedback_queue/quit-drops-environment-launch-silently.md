# Quitting during a new sandbox or container launch loses the launch without a word

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user launches an agent in a new sandbox or container and quits the app, or the computer restarts, during the minutes
this takes. After reopening there is no session, no draft and no message about the launch. Hosts lists an unreachable
extra host. For a sandbox it says "Setup for this Tensorlake sandbox hasn't finished. Run setup again to continue." and
offers that rerun, which starts no session. For a container it says only "Setup for this container hasn't finished."
What helps is to delete that host and launch again, which nothing says. The leftover sandbox may be costing money.

## Details

The launch is a task inside the helm (`crates/farhelm-helm/src/provisioning/tensorlake_add.rs:577`), and the helm stops
with the app. Runs live only in memory, so the launch's outcome is lost too. A search of the quit path found no question
or warning about a running launch.

After the restart the host has no recorded install location, so every connection attempt fails with
`initial_setup_refusal` (`crates/farhelm-helm/src/manager.rs:5914`, texts at
`crates/farhelm-helm/src/environment/mod.rs:365-372`), which Hosts prints as it is. Since the plan
`sandbox-setup-recovers`, Hosts offers the setup rerun for a sandbox after a restart too, never for a container.

Fix: when a session's own host is found unfinished after a restart, say "Farhelm closed before this launch finished.
Delete it and launch again." next to Delete sandbox or Delete container. Consider a notice at startup that names the
lost launch, and a question at quit while one is running.

Confidence: confirmed from source for the texts and the lost run; the missing quit warning rests on a search. The window
ends when the install location is recorded, late in the setup. Suggested bucket: `high`, because an ordinary quit during
a long wait loses the launch silently and can leave a billed sandbox.

Partly settled: the plan `sandbox-setup-recovers` restored the setup rerun for a sandbox after a restart. That does not
tell the user about the lost launch, does nothing for containers, and does not start the session (see
`session-sandbox-rerun-starts-no-session.md`). R-5TXJT, R-7EY82 and R-S1AE1 say that nothing resumes an interrupted
launch and that leftovers stay listed; their details give no reason and do not address the silence.

This came from the whole-product user-experience review. It was read in source and not run. The behavior is unchanged on
main at `f3cacd97a`.

The same state follows when Farhelm loses the container host during the creation, without quitting. A container has no
way to run its setup again, so the text from `crates/farhelm-helm/src/environment/mod.rs:370`, published at
`crates/farhelm-helm/src/manager.rs:5914-5927`, never changes. It could say "Setting up this container was interrupted,
and it cannot be finished. Delete it and start a new session."
