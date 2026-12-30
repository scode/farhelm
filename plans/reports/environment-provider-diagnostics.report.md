# Container checks and Tensorlake startup

## What this was about

A container build could fail before Farhelm ran its checks, leaving the user to work out from Podman's error that the
image needed systemd. Farhelm now names that requirement when Podman reports a missing init executable. The checks call
the container a container, and common host setup failures suggest what to fix.

A Tensorlake launch could sit at “Creating” for minutes, then fail with a code or lose the reason for the wait. Farhelm
explains capacity waits and keeps separate details from Tensorlake when startup fails. If a leftover sandbox blocks
preparation, the error names it.

## Things you should know

Podman's status and masked error output remain available. A lost SSH connection doesn't trigger installation advice. A
failed Tensorlake status check preserves the last reason for waiting, but a successful check without a reason clears it.
The time limits and cleanup behavior stay the same.

## Open questions and possible follow-ups

No decision is pending. These changes resolve four findings. The shared wait wording covers launches, builds and
preparation. It does not resolve the separate report about a container host waiting for SSH sign-in, which needs to
distinguish a pending prompt from a failed check. I recommend checking that one case next before planning more host
advice. This plan covered completed checks. The sign-in report still needs verification.

## PRs

- [#7430](https://github.com/scode/farhelm/pull/7430/changes) explains container image and host check failures.
- [#7437](https://github.com/scode/farhelm/pull/7437/changes) explains Tensorlake waits, startup failures and sandbox
  name clashes.

## Checks run, reused and skipped

All 505 initially selected tests passed. The 143 container and readiness tests checked the failure conditions and
cleanup. The 290 backend and protocol tests covered startup, timeouts and recorded reasons. The 72 GUI tests covered
Settings and the launcher. Formatting, instruction links, changelog, TODO, test delays and spec checks passed with
existing warnings. After wording review I reran all 402 affected backend tests. All passed. I reused the GUI and
protocol results from 4861f326 because the progress labels and their inputs were unchanged. The summary corrections only
changed documentation.

I ran these selections on a Linux worker through `python3 scripts/record-test-run.py --runner nextest` with four slots
and no retries.

- `cargo nextest run --locked -p farhelm-helm --lib -E 'test(/^environment::podman/) | test(/^tensorlake::build_script::/)'`
  (e395ec58-1216-4f23-8330-ee8ca6153094).
- `cargo nextest run --locked -p farhelm-helm -p farhelm-proto --lib -E 'test(/^tensorlake::/) | test(/^recipes::tests::/) | test(/^provisioning::tensorlake/)'`
  (01cdba8b-3d2d-4abc-8b87-d3b1d5470f7e).
- `cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^settings::recipe(_place)?_tests::/) | test(/^launcher::recipe_build_tests::/)'`
  (4c679c32-a8e5-45f9-981b-fd3b0e27d039).
- `cargo nextest run --locked -p farhelm-helm --lib -E 'test(/^environment::podman/) | test(/^tensorlake::/) | test(/^provisioning::tensorlake/)'`
  (eda4ba16-2cb5-4b75-9477-b1e3e5229004).

For the source checks I used `cargo fmt --all -- --check`, `dprint check` on changed Markdown,
`python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
`python3 -B scripts/todo-picker.py check`, `python -B scripts/check-test-sleeps.py` and
`python3 -B scripts/spec-for check --warnings`.

The tests simulated Podman failures and Tensorlake responses to exercise exact exit codes and timing. No live provider
run or full suite was needed. The screenshot fixtures show later steps where the wait note is absent.

## Review gate

Independent review of the first PR found no issues. On the second, we fixed a stale progress message during recovery and
kept long provider details from cutting off the diagnosis. Whole-stack spec review found five incomplete summaries. I
corrected and verified them locally against the reviewed details and code. The wording review led to four edits to
separate Podman's status from its advice, simplify setup instructions and make Tensorlake failures easier to read. I
kept “waiting for Tensorlake capacity” as a short reason because it also appears inside timeout messages.
