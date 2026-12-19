# Show why a host connection failed

## What this was about

Tailscale reported success but printed a complaint about another GUI instance instead of status data. Even after two
clicks Farhelm showed only a JSON error. Clicking the warning row or Details now opens Hosts at that host's last
failure. Copy takes the displayed text. With global Details off, only that host's error opens. The switch and session
filter keep their settings.

## Things you should know

- During a retry you can still read the previous error. A new failure replaces it. Success, a change of target or
  removal clears it. After the helm restarts, it can remember that sign-in needs an explicit retry without knowing why.
- As approved, SSH's own error can appear locally even after a password or code prompt. **Check the text before sharing
  it.** SSH or a wrapper can echo sensitive text. Farhelm does not save answers to search output for them. The new
  evidence stays out of logs, storage and agent replies. The unavailable session card omits the command arguments, which
  could disclose the destination behind an alias.
- A successful command can still explain a refusal. For example, Hosts says when a Tailscale node advertises no SSH keys
  or Podman lacks rootless mode. It omits structured status data and manager environment output. If the overall
  connection times out during a Podman command, the running command can be known before its output is available. A
  status answer alone doesn't establish that SSH ran.

## Open questions and possible follow-ups

No decision needed. SSH configuration filtering can suppress ambiguous text. An unfamiliar wrapper can also print
sensitive settings as ordinary prose. A concrete example of either would be worth adding to the fixtures.

## PRs

- [#5734](https://github.com/scode/farhelm/pull/5734/changes) keeps the last connection error through retries.
- [#5735](https://github.com/scode/farhelm/pull/5735/changes) opens the chosen failure in one click and copies what's
  shown.

## Checks run, reused and skipped

- At `aba2a7ab`, recorded `cargo nextest run -p farhelm-helm -p farhelm-proto --lib` filtered to connection management,
  SSH, sign-in, command diagnostics, transport, Podman, askpass and connection failure tests. All 264 passed
  (`387c8528-11e9-4bd3-9094-273a1a4d0884`). Two earlier attempts (`0dbf1cf7-5710-4e6d-8aac-bf2134a071a1`,
  `5e1b2246-1775-4e6e-b952-9fba2fceab29`) exposed a new fixture waiting for a prompt after configuration inspection
  failed. The corrected case passed alone (`5f3a3b66-b2f4-4201-aaff-58ff914a3c9a`) and in the final selection.
- Reused the 85 passing tests from recorded `cargo nextest run -p farhelm-gui --lib` covering Hosts, attention and
  unavailable sessions (`637daa37-e198-409e-9972-aacf01b2a711`). The GUI compiled with the changes at `84ed1ca4`. Later
  edits changed only GUI comments and helm diagnostic text outside the shared fixture. The helm checks that fixture
  against a fake Tailscale command and the GUI checks both clicks, scrolling and clipboard contents.
- Formatting, diff, spec, instruction, changelog and test-delay checks passed. Existing spec warnings and an archived
  heading reference remain. Skipped the full suite and CI because the selected tests cover the changed paths. Used fake
  commands to avoid real networks and credentials.

## Review outcome

Opus 5.5 high reviewed both PRs separately. Corrections included keeping command arguments off the session card. The
whole-stack spec review found that successful status checks could lose the reason for refusal. The fixes passed a fresh
delta review. Gemini 4 Neon high reviewed the combined wording. Five findings were addressed and verified locally,
including removing double quoting and using host wording for shared status checks.
