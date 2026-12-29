### What this was about

Details in the attention list could take you to a host without showing why it needed attention. Suspend and Delete
didn't identify affected sessions. When setup failed, the same error could appear twice, sometimes blaming the first
step for a check that ran before setup began. Uninstall could send you back to retry without saying how to reconnect.

### Things you should know

Details opens the affected row for this visit and leaves the global switch and folded progress alone. As requested,
session lists appear only in confirmations. They use a fresh, unfiltered host listing and show up to five titles with an
indication of any more. Deletion still affects every session, including ones Farhelm couldn't list.

Hosts puts a failed step's error beside that step and offers Copy. A failed preliminary check leaves all steps pending.
For a Mac with the desktop app, open Farhelm there to connect or update it, or uninstall it on that Mac. Use Retry when
Farhelm has stopped trying to connect. Use Update to start a stopped service, or Re-run after failed setup or Update.
Then choose Uninstall again. Remove leaves the SSH machine and its running work alone, but Farhelm forgets the host's
settings and recent folders and setups. Its sessions leave the list and lose their groups, pins, mutes and read marks.
Advice to stop a Linux service by hand appears only when its unit file is already gone, with a warning that sessions may
end.

### Open questions and possible follow-ups

No decision needed for these changes. Keep the broader usability effort open. I recommend one follow-up to distinguish
known activity from an inconclusive check in the Suspend question. Today the same warning says a session is active or
Farhelm couldn't check. When activity is known, name which sessions would pause mid-task. When a check fails, say that
the activity is unknown. This plan kept the existing warnings by design, so that distinction remains in the feedback
queue.

### PRs

- [#7363](https://github.com/scode/farhelm/pull/7363/changes) opens the relevant details, names sessions in
  confirmations and makes refusal messages copyable.
- [#7374](https://github.com/scode/farhelm/pull/7374/changes) separates setup errors from retry instructions.
- [#7381](https://github.com/scode/farhelm/pull/7381/changes) explains Mac app ownership and how to recover from an
  uninstall refusal.

### Checks run, reused and skipped

- Ran focused Hosts, prompt, sidebar and provisioning tests on Linux. The broader GUI selection passed all 712 cases.
  The provisioning run passed 630 of 632. One disconnected inspection lost the actual SSH error. The other test hit a
  version refusal before sign-in. The first rerun verified the inspection fix and exposed an incorrect simulated binary
  location in the sign-in test. After corrections, 55 of 56 focused cases passed, then the last passed after correcting
  its simulated installation layout. Reused the other passing cases because the corrections were confined to the
  uninstall paths and tests covered by the reruns. After review, all 11 focused checks for disclosure, layout and
  supervisor versions and all 50 for the wording changes passed.
- Ran the full screenshot update for each PR. Inspected and published only the expected light and dark changes.
- Formatting, instruction links, TODO, changelog and test-delay checks passed. The spec checker still flags two
  references to a missing rule in the unrelated terminal input plan. Both predate this stack.
- Skipped the full runtime matrix and live Mac installs. The changes concern panel rendering, messages and confirmation
  checks, covered with simulated host states and the Mac inspection parser.

#### Recorded Linux checks

Used `python3 scripts/record-test-run.py` with `cargo nextest run --locked -p farhelm-gui --lib` for Hosts, prompts and
sidebar attention and environments, and `cargo nextest run --locked -p farhelm-helm --lib` for provisioning. Focused
reruns used the same commands with narrower test filters. Screen captures used
`python3 scripts/check-gui-goldens.py --jobs 16 --update`. Revisions are the tested trees before folding review fixes.

- Broader GUI and last sign-in test at `7f9007b5` ran as `5e4846b0-ae0a-431a-a255-39ecc7bdefc5` and
  `72991ba9-ccdf-4978-92a0-8f7fb9c59d1f`.
- Provisioning at `d606e4f9` ran as `db10115e-b2e3-4018-b77f-a464ead0683b`. The uninstall rerun at `d64428a5` was
  `12545acb-87bf-47c5-b7e6-07c2722259d6`.
- Review corrections at `d69d79fe` ran as `f0b1bacb-58df-4282-903b-414f2511c2a0` and
  `66160f67-9c8c-486b-a9f3-d3fc3ecd71ea`. Wording at `c3d7dd67` ran as `be1e4a4d-0b7f-4b82-8be2-a438f49b80d8` and
  `925b9b7c-c043-4801-94aa-90827e7b5b63`.
- Reused the latest screenshot run `4e5f5f27-a252-4fa5-8cb3-4dfaf628d01f` at `7f9007b5` because later edits didn't
  change the depicted states.

### Review gate

Opus reviewed each PR at high effort. The corrections included preserving the inspection error on a disconnected host
and testing sign-in failure after confirmation. The combined spec review found that a warning could reveal a separate
SSH error and an incompatible supervisor could prompt an unavailable Update. Both fixes passed independent delta review
along with the switch to real font measurements in a scrolling test and clarification of the session limits in the spec
summaries. The final wording review led to five copy edits, verified locally. The failure heading keeps the agreed step
title followed by “failed”.

### Landing

For a stopped remote service registered with a command like `fh`, Update would fail because the command has no absolute
path. Uninstall now suggests starting the service on the host and reconnecting. Update still cannot use that command.
After starting the service and reconnecting, try Uninstall again. Remove forgets the host in Farhelm and leaves the
remote installation and running work alone. This came up when checking the earlier SSH guidance against the uninstall
changes. The independent three-part review passed. A fresh review covered this fix and the wording review found no
problem with the new advice.

A test for automatic updates counted two attempts. Learning the installation path can cause a reconnect after the first
failure, legitimately allowing another attempt. I changed the two wake tests to stop accepting connections once the
first operation starts. That isolates what woke the first attempt. The separate check against retrying a failed run
remains. A fresh review verified the fixture change. Production retry behavior is unchanged. The sign-in changes in this
round preserve separate setup and launch warnings.

This round covers prompts and forms, terminal input and scrolling, Hosts, credentials and sign-in, and command-line
errors. I compared all five stacks with one another and intervening changes on main, independently of a second review
covering the same changes. I kept each plan's removals in the shared task list and effort index.

`python3 -B scripts/spec-for check` passed on the rebased stack. Rust formatting, instruction links, test delay
rationales, changelog format and task assignments passed on the combined tree. Two earlier plans
(save-template-recreated-original and uninstall-manual-advice) cite a missing Testability and tests heading. Neither
plan changed here. The SSH worker was unreachable, so I used x86-64 Ubuntu boats. The recorder ran
`cargo nextest run --locked -p <crate> --lib -E 'test(/<filter>/)'` with four slots and no retries.

- On d16cd5d9 all 3,055 selected GUI tests passed without runtime skips (`farhelm-gui`,
  `direct_agent::|terminal::|voice|hosts::|credential|sign_in`, 256513fa-c585-4b55-aa4d-e867134f603d). Later edits
  affected screenshot references, prose and a helm fixture. Before the fixes,
  `an_oversized_restore_keeps_the_foot_for_other_commands` (758498c0-eff7-4535-95dc-07944af91d20) and
  `a_voice_upload_leaves_enter_to_the_user_for_unknown_status` (aedece79-d5af-42d5-8e3b-c2e9e69442d3) reproduced the
  menu and dictation problems.
- For `farhelm-helm`, `provisioning::|credential_delivery`, an interrupted attempt gave no usable result or recorder ID.
  On 67fc0774, 632 of 633 passed (599973cb-b323-4780-9f95-44f6a3e52d4f). The wake test
  `automatic_updates_wake_without_a_window` passed in isolation (ac1f60a6-953b-4ce5-9944-774c36072886). After isolating
  the first connection in the fixture, all three `automatic_updates_wake|automatic_failed_run_is_not_retried` tests
  passed on a9600db7 (b571e404-16ef-4d3b-8c10-11642faa3194). No runtime skips.
- `python3 scripts/check-gui-goldens.py` caught two empty permission menu changes
  (d1699e25-e864-4123-bc06-7274023e0daf). I inspected both after a full `--update`
  (8b023c25-54c3-428e-82ee-89e23b77ab67). The full comparison passed on ade4819d (2ad95b21-2f36-4b97-93b3-f40146b2e754).
  Only comments and spec text changed afterward.

I skipped the full workspace and on-demand CI. The checks above cover the interactions and landing fixes. The delivery
checks still cover unchanged behavior.
