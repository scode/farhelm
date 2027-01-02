# Supervisor: internals

Rules for changing the supervisor crate as a whole: the state directory it keeps on each host. Rules about one child
(the store, the service, terminal hosts, checkouts, agent kinds) live in that child.

## Summary

- R-A9FF3: The supervisor's state-directory entries are inventoried in detail (each owned by its module), with
  `<state_dir>/hosts/` and `<state_dir>/agents/` at mode 0700 and each `<state_dir>/launch/` spec and `.host` launch
  record, `agent-credentials` and `github-token` at 0600. Retain every Claude adapter version.
- R-4RH4T: Accepted gap: the state directory has no symlink TOCTOU hardening (create, chmod, lock, socket and sweep
  follow symlinks); revisit only if it moves somewhere group- or world-writable.

## Rules

### R-A9FF3: What the state directory holds

Besides `supervisor.sock` (R-55NEN) and the store, the supervisor keeps in the state directory:

- `tmux.sock` and `tmux.conf`, only where an earlier release's private tmux server left them; nothing of this release
  reads or removes them.
- `<state_dir>/hosts/` (mode 0700), the terminal hosts' sockets.
- `<state_dir>/agents/` (mode 0700), the agent hosts' sockets (the hosts module, R-9Q4QD).
- `<state_dir>/repo-cache/`, the host-local repository objects and their permanent locks (the checkouts module).
- `<state_dir>/hook-log/<session>.log`, each session's hook diagnostics.
- `<state_dir>/hook-reports/<session>/`, each session's waiting report files.
- `<state_dir>/launch/`, holding one 0600 JSON spec per launch named `<session>.<generation>.json`, plus a `.status`
  failure sentinel, an empty `.waypoint` that proves a scoped command reached its wrapper step, a `.handoff` mark, the
  session hold's `.held` and `.launched` marks for a launch in the Mac app's version layout, and a 0600 `.codex-profile`
  record naming the per-launch profile file its shim wrote outside the state directory (the launch module, R-1C96D). A
  launch in a host also leaves a 0600 `.host` launch record whose name carries the host's boot
  (`<session>.<generation>.boot-<tag>.host`). A terminal tab leaves only `<session>.tab-<tab id>.boot-<tag>.host`. Both
  names omit the boot part where the boot ID was unavailable or an older version wrote the record.
- `<state_dir>/agent-credentials` and `<state_dir>/github-token` (each mode 0600), Farhelm's managed launch credentials
  and GitHub token, present only once a helm has delivered them; they stay until a helm removes them (R-42X20, the
  agent-credentials shared contract).
- `<state_dir>/supervisor.lock`, the state directory's lock, held by the running supervisor.
- `<state_dir>/running-version`, the running record a session's version forwarder reads (R-271E8).
- `<state_dir>/desktop-supervisor.json`, the record of a supervisor the desktop app started (`managed_supervisor`).
- `<state_dir>/attachments/`, one directory per session's attachments (R-AR0S4).
- `<state_dir>/integrations/`, the agent extensions and the private Claude (Farhelm) adapter
  `<state_dir>/integrations/claude/claude-v5.mjs` beside `<state_dir>/integrations/claude/claude-v4.mjs`,
  `<state_dir>/integrations/claude/claude-v3.mjs`, `<state_dir>/integrations/claude/claude-v2.mjs` and
  `<state_dir>/integrations/claude/claude-v1.mjs` (R-TA0BV).
- `<state_dir>/spare-builds/`, the spare checkout builder's work.
- `<state_dir>/container-launch/`, the creation fences (lock, ticket, initialization marker) of retired experimental
  container sessions, which Delete takes before removing such a container.
- `<state_dir>/checkout-preparation/`, a checkout preparation's state file and the lock beside it.
- `<state_dir>/snapshots/`, only where an older build left it; it is deleted whole at startup.

A helm or desktop app using the same directory keeps its own files there (among them `<state_dir>/helm.db`,
`<state_dir>/helm-token.lock`, the desktop supervisor's `<state_dir>/supervisor.log` and its rotated `.1` (R-AC1JV), the
desktop app's `desktop-*.json` and `<state_dir>/desktop.sock`), owned by those crates.

The modes are constraints; the contents of each entry are its owning module's.

enforced_by: test:crates/farhelm-common/src/files.rs::durable_publication_syncs_file_before_link_and_dir_after, review

### R-4RH4T: No symlink TOCTOU hardening of the state directory

The directory create, chmod, lock, socket and sweep operations are plain path-based calls that follow symlinks. Making
them airtight would need `O_NOFOLLOW` opens, directory-fd-relative operations and ownership checks throughout. Revisit
only if the state directory ever moves somewhere group- or world-writable.

The one place symlink safety is load-bearing anyway, launch-spec creation, uses `O_EXCL` and is safe.

Why: exploiting the gap needs write access to a parent of the state directory (the user's own home), and an attacker
with that already runs arbitrary code as the user, so hardening buys nothing against any attacker this tool could
plausibly face.

enforced_by: review
