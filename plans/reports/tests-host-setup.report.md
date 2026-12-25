## What this was about

Fifteen findings in the review queue about setting up, updating and uninstalling hosts. One was a fault in the app.
Thirteen were tests that would have kept passing if the protection they are named after had broken. One was a
measurement on a real Mac that could fail although nothing was wrong. All fifteen are done.

**The fault.** You ask Farhelm to set up or update a Linux host, and it inspects the host and shows you a plan. By the
time you confirm, the host's address may lead to another machine. If Farhelm already runs there, a setup adds that host
as it is, unless another Farhelm controls it, and an Update compares its identity with the recorded one. If it doesn't,
only Macs were inspected again, so on Linux the old plan went ahead: files could land in the wrong folders, or a program
be installed that can't run there. On 2026-12-24 you decided to fix all findings about adding, updating, removing and
resuming hosts.

Now the check covers Linux too. If the host has another processor type, home folder or folder for the supervisor's
startup file, the run fails before it changes anything and says so: "This host no longer matches what setup checked. It
may be another machine, or its user, folders, system or processor changed. Choose Re-run from this host's menu to try
again." An Update says the same about what Update checked, and names Update instead of Re-run. If the host no longer
meets the requirements for setup, the run fails with that reason.

**The tests.** You decided to repair the ones with an obvious fix that guard real behavior and, for your own tools, to
fix what gives a wrong result. Nothing in the app changes for these. Except for the reboot measurement, a test now fails
if one of them stops working:

- **Setup and Update.** Confirming Take over while adding a host makes the next connection ask for control, once. An
  Update planned before a sandbox was suspended is refused. Each step reaches the screen when it changes. A command that
  runs too long or prints too much is stopped together with what it started in the background. On a real remote machine,
  an Update that skips copying the program fails the test.
- **Uninstall.** It is refused when the machine reports another Farhelm installation than the recorded one. For a
  Tailscale host whose supervisor has already stopped, it is refused when the name leads to another machine.
- **Downloads.** Leftovers of an interrupted download are removed at the next use, also when another platform's files
  are fetched. Checksum and saved control files have size limits, and a saved download that can't be read is fetched
  again. The clean-up of old temporary install files leaves links, and files that have a second name, alone.
- **Macs.** Losing any setting of the supervisor's startup configuration fails a test. The reboot measurement, a tool
  for a real Mac, no longer risks failing just because its time window reached its normal end.
- **The tests' own safety net,** which removes the background services of a failed test, is now what cleans up in its
  own test.

## Things you should know

- **The new check is not an identity check.** Another machine with the same processor type and the same folders passes,
  and gets Farhelm installed. An Update then fails at the end if it knew the host's identity; a first setup can't tell.
  On 2026-12-24 you decided two related findings. For Tailscale hosts you chose a fix: since
  [#6347](https://github.com/scode/farhelm/pull/6347/changes) landed, a setup or an Update there stays on one machine.
  For an Update of any other host where Farhelm doesn't answer, you accepted that it acts on whatever machine the
  address reaches. The plan `rules-hosts-and-app`, not built yet, will write that into the rules.
- **The two messages also changed for Macs.** They used to end in "Start setup again" and "Start Update again", which no
  control is called. The host is in the list by then, so they now name the commands in its menu.
- **Each repaired test except the Mac reboot measurement was seen to fail.** I broke the behavior it guards, watched the
  test fail, and restored the code.
- **The Mac reboot measurement was only read and compiled;** see the follow-ups. When it runs, it can now take up to 30
  seconds longer than its window.
- **The test on a real remote machine is opt-in,** so ordinary test runs don't notice when it breaks. I ran it against a
  CentOS container over SSH, and it passed on the final code. On an earlier build, before I moved the work onto the
  newer `main`, it failed when I made Update skip the copy and the install. It stops at the first of the two, so the
  install half was not seen to fail by itself.
- **One of the size limits can't be tested alone.** A saved checksum file that is too large is also refused by its
  signature check, with or without the limit. The test shows only that the file is fetched again, and says so. Removing
  the limit for either of the other saved files, or either limit for a download, fails a test.
- **One test covers more than the plan asked for.** The plan assumed that an existing test already covered a folder
  sitting where a saved download belongs. It didn't, so I added that case. Without the code that clears such a folder,
  adding a host would keep failing.

## Open questions and possible follow-ups

Nothing here blocks approval, and all fifteen findings are settled.

- **A first setup over ordinary SSH can still go to another machine** that has the same processor type and folders, if
  SSH accepts it. SSH's own check of the host key normally stops that. I left it, because the fix agreed for this
  finding compares the processor and folders, and a machine where no Farhelm answers gives no identity to compare.
  Recognizing the machine itself would need a new kind of check, which is outside this plan.
- **The Mac reboot measurement has not been run since the change.** It needs a Mac that can be restarted, which this run
  did not have. The next person to use it will see whether the change works.

## The PRs

- [#6522](https://github.com/scode/farhelm/pull/6522/changes): the check of a Linux host at confirmation. The only one
  that changes the app.
- [#6523](https://github.com/scode/farhelm/pull/6523/changes): downloads, size limits and clean-up of temporary files.
- [#6524](https://github.com/scode/farhelm/pull/6524/changes): Uninstall when another installation answers.
- [#6525](https://github.com/scode/farhelm/pull/6525/changes): Uninstall of a Tailscale host that isn't connected.
- [#6526](https://github.com/scode/farhelm/pull/6526/changes): Take over, an older Update plan, and step progress.
- [#6527](https://github.com/scode/farhelm/pull/6527/changes): stopped commands, the tests' safety net, and the real
  remote machine.
- [#6528](https://github.com/scode/farhelm/pull/6528/changes): the Mac startup configuration and the reboot measurement.

## Checks run, reused and skipped

The plan was built, stopped for the wording review, and was then moved onto the newer `main`, where other plans had
changed the same setup and Update code. Run after that move and the new wording, and passed:

- All provisioning tests: 569 passed, `cargo nextest run -p farhelm-helm --lib -E 'test(provisioning)'` (recorder run
  `ca82032f-2e79-4f3e-a58f-a07de86c544e`). One of them skips itself, because it needs SSH to the same machine without a
  password. Only one comment changed afterwards.
- Setup, Update and Uninstall on a real remote machine: `scripts/test-provision-centos.sh`, against a CentOS container
  over SSH (recorder run `aba55ef6-349b-43ee-aa29-28795aad59e7`).
- `cargo clippy -p farhelm-helm --all-targets --locked -- -D warnings`, and `cargo check` of each PR by itself.
- `cargo fmt --all --check`, `scripts/check-test-sleeps.py`, `scripts/spec-for check` and the changelog check.

**The deliberate breaks.** After the move I repeated seven, where other plans had changed the setup, Update and
Uninstall code around them, and all were caught. The check at confirmation and the Uninstall of a Tailscale host that
isn't connected are in recorder run `3a6e43b8-60ab-4ba2-ad11-d22de8cfd820`. Take over being asked for, Uninstall with
another installation, an older Update plan and step progress are in `2bf3ef40-e8cf-4d06-a07d-b5355c13b356`, and Take
over being asked for only once is in `6b337522-575e-4572-bb77-c5d204f30ce9`.

The others are from before the move and were not repeated. Other plans changed neither those tests nor the code they
protect, with one exception: how files are copied to a remote machine changed a little, so there the proof that the test
notices a skipped copy is from the older code only. After the last of those earlier breaks, a few tests got clearer
comments or failure messages. The run ids are in the plan's working log (`plan/tests-host-setup`).

**Failures without a deliberate break.** Before the move, one full run failed (`c895f8e6-d47c-4325-93d3-0efc28a245a2`)
over three mistakes in new test code. After it, one run did not compile (`4cb7f9fa-9ba3-433e-aba4-28e200c07e4f`),
because another plan had renamed something that a new test uses. All are corrected. Two attempts ended before any test
ran, because the test runner was not found (`6c9c5027-3bab-438b-929c-7bf7142f777a` and
`646d88aa-4a5a-4e6d-b5a0-ae193e41a403`).

Skipped: the other test suites and the installer, because the only change to the app is the check at confirmation.

## The review gate's outcome

- **Code review** (a fresh Opus reviewer at high effort for each PR): no must-fix finding, and everything else it raised
  is fixed. The ones that mattered:
  - The first changelog entry could be read as if the new check recognized a different machine. It now says that it does
    not.
  - The folder case above.
  - The test of the safety net could not see a leftover registration of the service. It now does, and I saw it fail.
  - These reviews came before the move onto the newer `main` and the new wording, and were not repeated. Since then,
    only the two messages, the tests that quote them, comments, the changelog entry and one renamed name in a test
    changed. In one place the check and another plan's new code were both added, and I kept both.
- **Spec-compliance review,** for the two PRs that edit a rule file and for the whole stack: reviewed clean, then two
  outdated sentences in the review queue and a missing rule reference in a test comment were corrected locally. After
  the move onto the newer `main`, the whole stack was reviewed again from scratch: clean. One overstated code comment
  and the renamed name in a test were corrected locally afterwards. Two rules changed as the plan had approved: the
  check at confirmation applies to every host, not only Macs (`R-4G4QQ`), and compares the startup file's folder too,
  when no supervisor answers (`R-1NQV8`).
- **The review of on-screen wording:** the agent that lands the plans ran it, on the model the rules prescribe, because
  that model's tool was signed out where this plan ran. It made two findings, one for each message, and both are taken:
  the messages now name the real menu commands and say what may have changed. I shortened its suggested sentences, which
  the answer allowed, and checked in the app's code that the commands are in the host's menu when such a run has failed.
  The changelog entry follows the new wording.
