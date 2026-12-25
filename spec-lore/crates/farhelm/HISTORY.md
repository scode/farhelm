# History: crates/farhelm

Read before changing or removing a cited rule; nothing here is a current rule.

## Removed commands

- undated (R-01SVB, R-16YFG, R-6V7AK, R-8E43S, R-9ZXFW): `farhelm helm run` and `farhelm helm setup`, which ran a
  standalone helm and wrote systemd user units for it on a Linux machine, were removed, and the release mirror setting
  (`--release-base-url`, `FARHELM_RELEASE_BASE_URL`) went with them; the dated product decision is P0015; source:
  I0704.2.

## The scope opt-out

- 2026-12-23 (R-S4XJZ): the headless GUI harness on Linux runs the app on a private session bus, where the supervisor
  reaches no user manager. The maintainer's decision of 2026-10-02 (the TODO entry "Require a systemd user manager on
  Linux, with no fallback") makes such a supervisor refuse to start sessions, so the harness got a switch. It exists
  only in builds with debug assertions, so that no shipped build has a way around that decision. Giving the harness the
  real user manager was rejected: ordinary runs keep it private on purpose, and the machines are shared. Source: the
  `require-systemd-linux` plan.

## The internal namespace

- undated (R-HC5E9): an underscore prefix for internal commands (`_stdio`) was considered and rejected: it is not a
  recognized convention, while an explicit `internal` namespace is self-describing and gives future internal commands a
  home; source: I0714.2.

## The stdio idle limit

- undated (R-6E396): `--stdin-idle-limit-secs` shipped in the same release as Tensorlake host support, and new Podman
  environments carry a prepared helper, so every supported environment helper has the option; that is why passing it
  unconditionally on environment routes is safe; source: I0677.2.

- 2026-12-24 (R-4KHFN, R-RXATZ): the maintainer decided to use the watchdog on every ordinary SSH supervisor connection,
  which supersedes the choice of 2026-12-19 to use it only with outbound tunnels. Source: the triage outcome of
  `agent-command-hangs-on-dead-link.md`, plan `hosts-reconnect-with-reasons`.
- 2026-12-19 (R-4KHFN, R-RXATZ): In the `ssh-host-outbound-tunnels` plan the maintainer approved using the same stdio
  watchdog on ordinary SSH supervisor connections with outbound tunnels. Its expiry closes the claiming connection even
  when the remote side sees no EOF.

## Drift tests and the real vendor configuration

- 2026-12-13 (R-J8PDG): the summary said drift tests never write Farhelm's hook files into the user's real vendor
  configuration, broader than its reason, which is about persistent hook files that outlive a run. Once Codex's hooks
  moved into a per-launch profile in the Codex home, the Codex cases that run against the user's real home write that
  file there for the life of their session. The rule now covers only persistent hook files, the ones its reason is
  about, and its detail says a per-launch file removed with its session is allowed; source: the `codex-profile-launches`
  plan, whose approved per-session profile (R-T7RS3) is such a file.
