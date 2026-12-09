# Supervisor: internals

Rules for changing the supervisor crate as a whole: the state directory it keeps on each host. Rules about one child
(the store, the service, terminal hosts, checkouts, agent kinds) live in that child.

## Summary

- R-A9FF3: The state directory's entries are listed in detail, with `<state_dir>/hosts/` and `<state_dir>/agents/` at
  mode 0700 and each `<state_dir>/launch/` spec, `agent-credentials` and `github-token` at 0600; each entry's owner
  documents its contents.
- R-4RH4T: Accepted gap: the state directory has no symlink TOCTOU hardening (create, chmod, lock, socket and sweep
  follow symlinks); revisit only if it moves somewhere group- or world-writable.

## Rules

### R-A9FF3: What the state directory holds

Besides `supervisor.sock` (R-55NEN) and the store, the state directory holds:

- `tmux.sock` and `tmux.conf`, only where an earlier release's private tmux server left them; they are removed at
  startup once that server is gone.
- `<state_dir>/hosts/` (mode 0700), the terminal hosts' sockets.
- `<state_dir>/agents/` (mode 0700), the agent hosts' sockets (the hosts module, R-9Q4QD).
- `<state_dir>/repo-cache/`, the host-local repository objects and their permanent locks (the checkouts module).
- `<state_dir>/hook-log/<session>.log`, each session's hook diagnostics.
- `<state_dir>/hook-reports/<session>/`, each session's waiting report files.
- `<state_dir>/launch/`, holding one 0600 JSON spec per launch named `<session>.<generation>.json`, plus a `.status`
  failure sentinel and an empty `.waypoint` that proves a scoped command reached its wrapper step.
- `<state_dir>/agent-credentials` and `<state_dir>/github-token` (each mode 0600), Farhelm's managed launch credentials
  and GitHub token, present only once a helm has delivered them; they stay until a helm removes them (R-42X20, the
  agent-credentials shared contract).

The modes are constraints; the contents of each entry are its owning module's.

enforced_by: review

### R-4RH4T: No symlink TOCTOU hardening of the state directory

The directory create, chmod, lock, socket and sweep operations are plain path-based calls that follow symlinks. Making
them airtight would need `O_NOFOLLOW` opens, directory-fd-relative operations and ownership checks throughout. Revisit
only if the state directory ever moves somewhere group- or world-writable.

The one place symlink safety is load-bearing anyway, launch-spec creation, uses `O_EXCL` and is safe.

Why: exploiting the gap needs write access to a parent of the state directory (the user's own home), and an attacker
with that already runs arbitrary code as the user, so hardening buys nothing against any attacker this tool could
plausibly face.

enforced_by: review
