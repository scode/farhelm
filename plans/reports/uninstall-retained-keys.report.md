## What this was about

Uninstalling Farhelm from a remote host keeps its data folder. Someone handing the machine back could miss that it may
still contain a GitHub token or Claude Code and Codex API tokens. You chose to explain how to clear the copies and keep
the existing removal behavior.

## Things you should know

The confirmation and copied plan name both files, `github-token` and `agent-credentials`. To clear the copies first,
cancel and set the three choices to None in Host settings → Credentials while connected. Save and look for “Credentials
saved and sent to this host”. If the choices are already None or the service has gone away during an earlier uninstall
attempt, Save may be unavailable. The plan explains how to check the host folder and remove leftover copies by hand.

The warning appears even if the host currently has no credentials selected. Earlier changes might never have reached it.
After uninstall, hover over the one-line notice to see which files may remain and where. The same information is
available to screen readers. Farhelm does not inspect or display token values.

## Open questions and possible follow-ups

None.

## PRs

- [#6949](https://github.com/scode/farhelm/pull/6949/changes) explains retained credentials before and after Uninstall.

## Checks run, reused and skipped

On Ubuntu x86-64 I ran `cargo nextest run --locked -p farhelm-helm -p farhelm-gui --lib -E` with these filters.

- `test(uninstall) | test(rotation_reaches_a_connected_ssh_host_and_failures_warn_until_fixed)` on de43c708 stopped
  during compilation with exit 143 (run `72f3eaad-7a84-491f-a2fd-eb35b97aa013`). No tests completed.
- Adding `| test(ssh_hosts_receive_only_their_two_state_files_over_the_connection)` on c50d0dd1 passed all 76 tests (run
  `761cfdfd-72dd-456e-8d43-61b4ab5a009b`). These cover the confirmation, copied plan, notice for a configured host and
  separate delivery checks. I used simulated hosts and left live installations untouched.

The full screenshot update with `python3 scripts/check-gui-goldens.py --jobs 16 --update` passed at c50d0dd1 (run
`b7064abb-f422-4de5-be31-f884df52f879`). Only the two confirmation pictures changed. I checked both themes for clipping.
Those results still apply because only the screenshot references and archive link changed afterwards. Unrelated suites
would add little evidence for a wording change.

Spec structure, instruction links, changelog, test delay and changed source formatting checks passed. The full triage
archive fails formatting on older entries. I compared against the formatted base and confirmed the new entry adds no
differences.

## Review gate

Opus High caught the offline retry and missing Save cases. I added the fallback, quoted the delivery confirmation,
improved the test setup and updated the screenshots. Gemini 4 Neon prompted clearer connected-host instructions and a
shorter success message. Spec review deferred to landing (#6855).
