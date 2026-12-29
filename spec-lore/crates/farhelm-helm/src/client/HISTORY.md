# History: crates/farhelm-helm/src/client

Read before changing or removing a cited rule; nothing here is a current rule.

## Rejected alternatives

- undated (R-Q6J97, R-SKG2F): russh was rejected for the transport because its partial ssh config support would quietly
  break the promise that provisioning and transport ride the user's keys, agent and config; source: I0291.1

## Protocol and queue changes

- undated (R-NY8B8): the tunnel claim and accept messages and directional EOF came with a protocol bump; source: I0315.4
- undated (R-WNJAK): the window-derived queues (the supervisor's bulk queue, each upload's receiving queue, the helm's
  download receiver) went from 17 to 129 frames, still about 4 MiB of full-sized payload; the fixed queue depths and
  scheduling did not change; source: I0324.1
- undated (R-M1NZM): the helm's four-frame allowance came to bound bulk payload ahead of a keystroke to 128 KiB, where
  it had been about 1 MiB; source: I0324.2
- undated (R-G3NY6, R-1F7R3): the shared masters gained the `ServerAliveInterval=15` and `ServerAliveCountMax=3`
  overrides; masters opened before that keep their original options until they exit; source: I0292.1, I0292.2
- 2026-12-25 (R-WNJAK): each upload's receiving queue left this rule for one of its own, R-00NAE, which counts bytes.
  129 frames ended uploads whose sender filled its window with short ones; source: the `host-commands-do-not-wait` plan

## Decisions

- 2026-12-26 (R-D97SY): The maintainer accepted requiring the stdout start marker even when a forced command happens to
  run the stdio proxy (R-XTWEW). Source is the `ignore-remote-shell-startup-banners` plan.
- 2026-12-08 (R-G3SZD): the maintainer decided that a connection whose socket cannot fit may run unshared, with no
  interactive sign-in, for the longest supported macOS usernames (18 to 20 characters for the supervisor connection, 17
  to 20 for provisioning's), choosing minimum complexity for such rare names, settling the open question between
  P0694.1, P0695.3 (such usernames must work wherever Farhelm places sockets) and I0283.4 (a connection whose socket
  cannot fit runs unshared); source: maintainer decision 2026-12-08
- 2026-12-08 (R-MX1T3): the maintainer decided that a sign-in attempt frozen after a cancelled, expired or failed
  sign-in stays frozen across a helm restart until an explicit retry, settling the open question between P0696.2 (the
  host waits for an explicit retry) and I0294.3 (the attempt freezes until Retry or startup); a restarted helm still
  tries the host again, a known gap for a later code change; source: maintainer decision 2026-12-08
- 2026-12-19 (R-9242Z): The maintainer approved keeping SSH’s error after a question for local display and Copy on
  failed host connections only. Setup still discards it. Source is the host-connection-diagnostics plan.
- 2026-12-19 (R-9242Z): The maintainer extended the preceding decision to setup preflights. SSH error text after a
  question can appear in the local GUI and Copy where offered. It stays out of logs, including automatic Update
  failures, persistent state and agent replies. Source is decision 2 of the redaction-audit plan.
- 2026-12-19 (R-6E396, R-37Z8X): The maintainer approved the watchdog for ordinary SSH supervisor connections with
  outbound tunnels in the `ssh-host-outbound-tunnels` plan. Keeping it off other ordinary SSH connections lets an older
  helper that rejects the option still reach the hello, in particular during Update discovery.
- 2026-12-23 (R-8GDN4, R-ES0QW): the maintainer found 64 connections very low and asked for the same limit, at least
  256, on localhost tunnels, which had none; source: the `localhost-tunnel-cap` plan. Counting the two kinds separately
  was the planner's choice.
- 2026-12-24 (R-6E396): the maintainer decided that every ordinary SSH supervisor connection gets the heartbeat and the
  deadline, within this rule's version limits. This supersedes the choice of 2026-12-19 to leave the limit off SSH hosts
  without tunnels. The reason given then still holds: a host that refuses the option still reaches the hello, now
  through a second dial without it, and provisioning probes keep the default. Source: the triage outcome of
  `agent-command-hangs-on-dead-link.md`, plan `hosts-reconnect-with-reasons`.
- 2026-12-24 (R-9242Z): the maintainer extended the two 2026-12-19 decisions on SSH's error after a question to the
  sign-in for a container host's new address; source: maintainer decision 2026-12-24.
- 2026-12-24 (R-4B4CD): the maintainer accepted that `Match host` blocks that name a host do not apply while Tailscale
  is on for it, since OpenSSH compares them with the address Farhelm passes. `Host` and `Match originalhost` blocks
  still apply; source: triage outcome `tailscale-mode-skips-match-host-blocks.md`, plan `rules-hosts-and-app`.
- 2026-12-29 (R-V5KSH): Update replaced the start command where available because a hand-started supervisor occupies a
  terminal and blocks Uninstall. Update starts the installed service. Source: plan `host-ssh-error-clarity`.
