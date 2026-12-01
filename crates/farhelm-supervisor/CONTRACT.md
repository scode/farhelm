+++
summary = "Per-host session authority: owns sessions' terminals (in terminal hosts), their metadata (SQLite) and their agents' integration; no UI, no knowledge of other hosts."
depends = ["crates/farhelm-proto","crates/farhelm-terminal-emulator","crates/terminal-host"]
exports = ["crates/farhelm-supervisor/src/agent_kind","crates/farhelm-supervisor/src/installation","crates/farhelm-supervisor/src/service","crates/farhelm-supervisor/src/store"]
implements = ["durability-and-upgrades","security"]
mixed = ["crates/farhelm-supervisor/asset-js-tests","crates/farhelm-supervisor/assets","crates/farhelm-supervisor/src","crates/farhelm-supervisor/src/grid_input","crates/farhelm-supervisor/src/grid_output","crates/farhelm-supervisor/tests/fixtures/host-tag/v1","crates/farhelm-supervisor/tests/fixtures/screens/antigravity/1.5.13","crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.285","crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.296","crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.319","crates/farhelm-supervisor/tests/fixtures/screens/codex/0.159.0","crates/farhelm-supervisor/tests/fixtures/screens/codex/0.166.0","crates/farhelm-supervisor/tests/fixtures/screens/muse/1.4.10-R6427.1","crates/farhelm-supervisor/tests/fixtures/screens/muse/1.4.14","crates/farhelm-supervisor/tests/fixtures/status-lines/claude/2.1.300-2026-10-15","crates/farhelm-supervisor/tests/fixtures/status-lines/cursor/2026.10.14-0f9edde-2026-10-15","crates/farhelm-supervisor/tests/fixtures/status-lines/grok/1.0.52-2026-10-15","crates/farhelm-supervisor/tests/fixtures/status-lines/muse/1.4.7-2026-10-15"]

[[owns]]
path = "crates/farhelm-supervisor/src/bounded_command.rs"
tag = "permanent"
reason = "stays in crates/farhelm-supervisor/src"

[[owns]]
path = "crates/farhelm-supervisor/src/files.rs"
tag = "permanent"
reason = "stays in crates/farhelm-supervisor/src"

[[owns]]
path = "crates/farhelm-supervisor/src/lib.rs"
tag = "permanent"
reason = "stays in crates/farhelm-supervisor/src"
+++

# Supervisor

The supervisor is the per-host session authority: it owns the sessions' terminals (in terminal hosts), their metadata
and their agents' integration. Its consumers are the helm, which reaches it over its socket, and the `farhelm` commands
that run inside sessions. This file holds what the whole crate promises them; each child module's CONTRACT holds the
rest.

## Summary

- R-55NEN: `supervisor.sock` is the supervisor's only doorway: mode 0600 inside a 0700 directory, because reaching it
  means running commands as the user.
- R-XDD1K: Supervisor startup work after the socket is bound must survive being killed, since the desktop app may
  interrupt a starting supervisor that looks wedged after its serving wait.

## Rules

### R-55NEN: The socket is the only doorway

`supervisor.sock` is the unix socket in the supervisor's state directory. There is no other way into the supervisor. The
socket has mode 0600 and the directory it lives in has mode 0700.

Why: reaching the socket means running commands as the user.

enforced_by: test:crates/farhelm-supervisor/src/lib.rs::private_dir_is_created_0700_and_repaired_to_it, review

### R-XDD1K: Post-bind startup work survives a kill

After binding its socket a supervisor runs startup sweeps (the launch directory, the repository cache, attachment
reconciliation) before it accepts. The desktop app interrupts a starting supervisor of the current program that has not
answered within its serving wait (R-CDH7S), which is acceptable only because those sweeps survive interruption: the
repository-cache sweep renames before it removes. Post-bind startup work that could not survive a kill would change
that, so it must not be added without revisiting that decision.

enforced_by: review
