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

### Landing

I cleared the capacity wait message when cleanup starts. If Tensorlake created the sandbox but the reply never arrived,
the lookup by name can be the last answer Farhelm gets. A pending reason from that lookup now survives failed polls. If
the sandbox has already terminated, Farhelm records its ID for cleanup and reports the reason and separate details
immediately. A later missing sandbox or outage used to hide that answer. This applies to host and session startup,
builds and preparation. Farhelm still checks a running sandbox by ID.

The host connection changes in this round also affect setup errors. They leave the sandbox diagnosis intact. The
template changes and intervening changes to keyboard handling and chat don't affect the provider checks.

A setup rerun can get its only answer before it decides whether to build a snapshot. It now keeps that answer too. If it
reports suspension, setup gets out of the way so you can use Resume. If Tensorlake reported the sandbox running and then
stopped answering, the timeout now says Farhelm could not confirm it was running. I took both wording suggestions from
the text review. I also fixed the timeout test so a poll at the deadline cannot exhaust the simulated outage.

I ran independent reviews against the full specs for each plan and checked how the three plans fit together and interact
with changes on main. Fresh reviewers checked the corrections in smaller passes. I also joined the lines in six release
notes to match the new formatting rule.

I used x86_64 Linux boats because the SSH worker was unavailable. An unsupported build flag stopped one attempt before
recording. The first recorded build stopped before tests (7bed3cfe-26f8-44db-8990-47719cdfcba7, exit 143, cause
unknown). With one build job, `cargo nextest run --locked -p farhelm-gui -p farhelm-helm -p farhelm-proto --lib`
filtered to the affected areas ran 5,751 tests at c25fc7a1 (46d7c94d-94ac-4f80-bba2-89ca98eb3d77). Four failed, the host
menu, two adoption refusals and the sandbox timeout. The menu test still expected the local error on the summary line
after it moved into Details. Two tests still expected internal values in adoption refusals. The timeout test ran out of
simulated failures when a poll fell exactly on the deadline. I corrected those expectations and the fixture.

The host menu test passed alone (08707756-758d-4970-8e0a-4e5885f59a6a). At acf92db3, 1,521 selected GUI tests passed,
including fast paging and reconnects (14eda399-677c-4337-b076-3b7c8c149862). I reused those results because the later
changes only affect sandbox startup in the helm. All 892 pictures matched with `python3 scripts/check-gui-goldens.py` at
fe10959b (c616a711-ca87-4110-987b-68fa3cb0d2e6). The later changes affect live retries, provider status and tests,
leaving those scenes unchanged.

The two adoption tests and the timeout test passed together at acf92db3
(`cargo nextest run --locked -p farhelm-helm -p farhelm-proto --lib` filtered to those tests,
ef3801f6-4586-418b-9d16-fc0e85cea88f).

I ran `git diff --check`, `cargo fmt --all -- --check`, `dprint check` on changed Markdown,
`python3 -B scripts/spec-for check`, `python -B scripts/check-test-sleeps.py`, `python3 scripts/check-agents-md.py`,
`python3 -B scripts/todo-picker.py check` and `python3 releasing/check-changelog.py format`. All passed. Two unrelated
plans still cite an old heading. I skipped manual CI and the full workspace and installer runs because the risks here
were in menu behavior, error display and provider state transitions.

An unrelated planning note on transcript selection landed while the template changes were merging. It affects future
work only.

I reran `cargo nextest run --locked -p farhelm-helm -p farhelm-proto --lib` filtered to diagnostics and recovery. One
run captured the template stack alone (1dda801d-518a-491f-b561-f6756bc69339), so I excluded it. At the combined
b40683da, 2,013 tests passed with no runtime skips (83510b9b-2c71-4e8f-b95a-c2aaf96ec0b1), including setup reruns,
suspension and confirmation timeouts.
