### What this was about

During Setup, Update or Uninstall, a host could print a greeting and then close the SSH connection before Farhelm saw
its command start. When SSH exited with status 255, the report could suggest a connection or login failure and omit the
greeting. That hid a clue that a shell startup file might have interrupted the check for a supervisor.

### Things you should know

On ordinary SSH and Tailscale hosts the app now shows the SSH status and diagnostic first, then a short excerpt of the
early text and advice about shell startup files. The excerpt stops at the first NUL or 128 bytes. It stays out of logs
and agent replies.

The greeting alone cannot tell you why SSH exited. The check still fails and cannot authorize installation or removal.
Timeouts, later inspection commands, container and sandbox checks keep their existing behavior.

### Open questions and possible follow-ups

None.

### PRs

- [#7094](https://github.com/scode/farhelm/pull/7094/changes) Show early host output alongside SSH failures during
  supervisor checks.

### Checks run, reused and skipped

- All 630 tests selected by
  `cargo nextest run --locked -p farhelm-helm --lib -E 'test(provisioning::) | test(ssh::startup_banner::)'` passed on
  Linux x86-64 at `dcfa9d891772` (identical tree to the final PR `cba25187b667`) with four slots and no retries
  (recorded run `920d2040-cc9e-4a5c-b188-9b6166676b6d`). This covered discovery, Update logs, offline Uninstall,
  confirmation, startup scanning and the separate handling of other commands.
- An earlier revision dropped the final period of the shared explanation. Four tests failed in run
  `6853d5cb-54e9-4061-b4ee-99fc669a0ee5`. All four passed in the focused rerun `166b9d12-007c-4079-9903-eb9f0ace5f16`
  and in the final selection.
- Formatting, whitespace, changelog, spec structure and test-delay checks passed. No earlier results reused. The tests
  used stand-ins to control output and exit timing. Skipped live host operations and the full workspace suite because
  the change is confined to interpreting and displaying probe failures.

### Review gate

Opus high review led to keeping binary replies out of shell advice, putting the evidence before the advice, and testing
both an oversized greeting and one that Farhelm successfully skipped. Scope review caught a greeting hidden behind more
whitespace than fits in the excerpt. The check now considers the entire buffered prefix while keeping the excerpt short.

The full spec review was clean at `d63b05e18d09`. The wording review led to separating the sign-in warning from the
host’s error and matching the two output labels. These wording changes and the accompanying assertion were verified
locally through the final revision.
