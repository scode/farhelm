### What this was about

After adopting a replacement host, you could still see commands meant for the old machine in Hosts. A failed setup or
Update kept its own copy even after Adopt cleared the saved warning.

### Things you should know

Adopt now removes that advice and keeps the step history and the reason for failure. A newer run that started while
Adopt was in progress keeps its messages.

Update can install Farhelm on a replacement that was silent at first. The last connection attempt can then fail because
the replacement reports a new identity. If you adopt that identity, Hosts keeps the advice from that run. It may be the
only place to see how to keep sessions running after logout.

### Open questions and possible follow-ups

No decision needed. If the run ended before it could identify the machine, Adopt clears the advice. That can hide a
still-useful command after a timeout. Farhelm cannot tell where that command belongs, and the plan calls for removing
potentially stale commands without another connection attempt.

### The PRs

- [#7091](https://github.com/scode/farhelm/pull/7091/changes) clears obsolete setup and Update advice on adoption.

### Checks run, reused and skipped

- On Linux,
  `python3 scripts/record-test-run.py … -- cargo nextest run --locked -p farhelm-helm --lib -E 'test(/adopt_|ending_the_failed_uninstall_pause|provisioning_warnings_survive_reopen|attach_/)'`
  passed all 27 selected tests on `f1cc1c6d` (same tree as `a329e6d5`) (`852e6dd4-bf46-4057-b1f0-cb418267af62`). This
  includes a connection that missed the pinned Tailscale peer, delayed cleanup, repeated cleanup and the failed
  Uninstall pause. The same command without `|attach_` passed 11 tests before the identity fix (`41b0460b`,
  `7d705fac-5015-4383-af9a-5cb2afe1b45a`). The full selection also passed 27 tests before the extra peer case
  (`e4759890`, `f539b47d-88d0-42cb-a35c-52b39998f3a0`).
- Reused those final tests, Rust formatting, test delay, instruction, TODO and changelog checks because only the spec
  summary changed afterward. Markdown formatting and whitespace checks passed. The spec checker found no errors. Skipped
  live installations and unrelated suites because the simulated fleet exercises the connection refusal and Adopt handler
  without changing a machine.

### Review gate

Opus high identified the replacement's own warning. A separate scope review confirmed the case, and the second Opus
review found no blocking issues. I added the peer check to the test and clarified the unknown identity case. The
whole-plan spec review led to one local correction to align the summary with the detailed rule. No in-app wording
changed, so no wording review ran.
