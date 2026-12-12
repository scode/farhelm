# History: crates/farhelm-supervisor/src/service/sweep

Read before changing or removing a cited rule; nothing here is a current rule.

## Systemd scopes

- undated (R-8QR2Y, R-00GZB, R-Q7DTB, R-YR8KD, R-JYC0E): per-launch `systemd-run --user --scope` containment arrived in
  milestone M3; the wrapper's in-place exec (the terminal's process tree, exit codes and liveness checks see the
  unwrapped shape) was audited on systemd 255; source: I0456.39.
- 2026-09-30 (R-EJ80N, R-YR8KD): decided that teardown on a recorded scope waits out the one-minute re-probe interval
  after a timed-out probe instead of probing again for each request; source: I0456.22.

## The macOS marker residual

- undated (R-80D5P, R-W3ZFV): the alternatives for closing the macOS platform-binary residual, as they looked when the
  session-ID membership channel was chosen and deferred, are in `lore/2026-07-27-m2-process-tree-stop.md`; source:
  I0457.7.

## Undeletable sessions

- 2026-12-12 (R-1P2ZG): a recorded agent host whose socket directory is refused joined the list of host states that keep
  a session undeletable, since Delete no longer contacts such a host or takes the refusal for a gone host (R-9K9QQ); it
  lasts until the directory is private again; source: plan agent-run-cleanup, PR 01, and its review.
