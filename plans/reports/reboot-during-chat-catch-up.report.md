### What this was about

If a host rebooted while an agent chat was reconnecting, the interrupted session could offer stale messages to copy or
omit messages the desktop had already seen waiting. The maintainer chose to save the full waiting list in memory as soon
as it arrives, even if the connection drops before the host finishes reporting which messages it saved.

### Things you should know

A new waiting list replaces the old one, even when empty. Once the host finishes reporting which messages it returned,
Farhelm removes those messages by ID. Two messages with identical text can still have different outcomes. The card lets
you copy waiting text without automatically resending it.

### Open questions and possible follow-ups

No decision needed. The desktop still cannot confirm delivery after a host reboot. The list is the last observation in
this desktop session. Keeping it across desktop restarts would require separate storage outside this fix.

### PRs

- [#7272](https://github.com/scode/farhelm/pull/7272/changes) Keeps the interruption card current during reconnect.

### Checks run, reused and skipped

- All 33 GUI tests selected by `reboot_queue` and `direct_agent::tests::undelivered::` passed on Linux, first at
  `e61e4d44` and again after stronger setup checks at `0bac4a2f` (`2724b759-89c0-427b-b2a5-c12d7dc62b2b`). Reused that
  run after adding the PR link to the archive. The tests simulate a disconnect and host reboot. No changes to host
  behavior or storage called for a real reboot or the entire workspace suite.
- Rust formatting, spec, instruction, test-delay, changelog and whitespace checks passed. Checked the new archive entry
  separately with dprint to leave unrelated older formatting alone. Other changed Markdown passed.
- Strict Clippy stopped on an existing large enum in the direct-agent protocol. Ordinary all-target GUI Clippy completed
  with warnings only in unchanged files. Those unrelated warnings remain outside the recovery fix.

### Review gate

Opus reviewed the draft at high effort. I strengthened two test setups and clarified the comments and release note. The
whole-stack spec review found no required changes at `34c56b20`. No in-app wording changed, so the user-facing text
review did not apply.
