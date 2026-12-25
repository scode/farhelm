# A chat agent that can't be started reports that the terminal host did not start

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user starts Antigravity (Farhelm) on a machine that is short of memory. After 20 seconds the launch fails with
'starting the session's agent host: the terminal host did not start: it did not report readiness within 20s'. The
session has no terminal, and a host is a machine to them, one that is plainly connected. Nothing says that the machine
was too slow, that nothing was left running, or that trying again is safe. A failed Restart reads the same with one more
prefix.

## Details

Bucket: `other`. It needs a strained or damaged machine, and the failure itself is shown and safe.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

`SpawnError` (`crates/farhelm-supervisor/src/hosts/spawn.rs:226-261`) is shared by terminals and chat agents and always
says 'terminal host'. The limit is `SPAWN_DEADLINE`, 20 seconds (`spawn.rs:72`).
`crates/farhelm-supervisor/src/service/core/direct_agents.rs:1690-1750` and `:3862` add their own prefixes. The
supervisor sends the whole chain of messages, and the launcher and the session row show it as it is.

Verify by reading those strings and following one through a failed create.

Fix: word it for the user, for example 'Farhelm could not start the agent: this machine did not respond within 20
seconds. Nothing was left running; try again', with the technical text as detail. Where something may be left running,
say that instead. Ordinary terminal sessions gain from the same change.

Confidence: confirmed from source, not observed. Possible cover: `R-0GZCQ` (`CONTRACT/global.md`) asks for a concrete,
actionable error. The filter 'Rare, self-correcting glitches and imprecise diagnostics'
(`review_feedback_queue/FILTER.md`) comes close, but a loaded machine is not a narrow timing window.
`agent-host-wording-blames-machine.md` is the same kind of wording in other messages.
