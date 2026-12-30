### What this was about

Uninstall left hidden spare repository copies without saying where to find them. The Mac installer called a same-version
reinstall an update, and a failure could leave you guessing whether Farhelm still opened. A failed desktop update check
gave the same explanation for very different problems.

### Things you should know

Local uninstall and the remote confirmation now explain that managed checkouts can leave hidden `.farhelm-spares`
folders inside checkout folders. You can delete them by hand after uninstalling. As planned, Farhelm neither searches
for nor deletes them.

The Mac installer distinguishes a reinstall from a version change when it knows the previous version. If an update
fails, it only promises that a previously working app still opens when the installer has verified that guarantee. After
installation succeeds, a failure to set up the command is reported separately. If Finder moved the app during the
update, the original destination may now contain something else, so the message identifies it as the requested
destination.

The desktop explains failed update checks in the hover and Settings. A timeout suggests checking the connection or
proxy. A malformed reply prompts a retry without displaying the reply itself.

### Open questions and possible follow-ups

The four reports and their TODO are resolved. Keep the broader usability effort open. I recommend one next step, making
manual reinstall instructions copyable before quitting the app. A clearer hover still disappears on quit. That needs an
interaction change beyond this wording work. Host uninstall refusals already have a separate plan.

Two existing specs disagree about whether the installer should accept an ownership record with an old command path after
a home folder rename. Today, a renamed home folder alone doesn't block the update. Farhelm recognizes the app at its
usual location and records the current command path. Requiring an exact match would refuse those updates until the path
mismatch was resolved. This stack leaves that policy alone because deciding which installations to trust is outside the
diagnostics plan.

### PRs

- [#7401](https://github.com/scode/farhelm/pull/7401/changes) explains what uninstall leaves behind.
- [#7404](https://github.com/scode/farhelm/pull/7404/changes) explains Mac installation outcomes and recovery.
- [#7413](https://github.com/scode/farhelm/pull/7413/changes) explains failed desktop update checks.

### Checks run, reused and skipped

All 30 installer tests and 141 desktop updater and readout tests passed after wording changes. The 622 shell checks
passed at `800fc289`, including compatibility with older installers. Only command failure wording and an assertion
changed afterward in that PR, so the shell results still apply. The 140 uninstall tests and full screenshot update at
`0d0d1a57` still apply because only the screenshot references changed afterward in that PR. I inspected and published
both changed confirmation images. Formatting, Clippy, spec, instruction, test delay, changelog and TODO checks passed
with existing warnings. I skipped the unrelated full workspace suite and used isolated fixtures for installation.

Recorded commands on an isolated Ubuntu 24.04 worker with simulated Mac app folders and local HTTP fixtures, with
recorder options omitted for brevity

- `cargo nextest run --locked -p farhelm -p farhelm-helm -p farhelm-gui --lib --bins -E 'test(uninstall)'`
  (`6b3946bf-e441-4202-88c3-9846512bedf1`)
- `python3 scripts/check-gui-goldens.py --jobs 16 --update` (`59154f36-140a-4e3b-b997-0b65e13c15ed`)
- `cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(installation::install)'`
  (`2d429ad6-2f0a-4873-ad4f-3d50cc745451`)
- `bash scripts/test-install-sh.sh --farhelm target/debug/farhelm` (`5fef2bbe-80c5-4299-956b-876e00a6e19f`)
- `cargo nextest run --locked -p farhelm-desktop -p farhelm-gui --lib -E 'test(updater) | test(update_readout)'`
  (`84347b3b-f429-4ee5-8e0a-05b596749734`)

### Review gate

Each PR had an independent review. The whole stack was reviewed against the specs and corrected locally for the Finder
case, with a regression test. The wording review led to five changes across command setup and update diagnostics. I kept
the plan's specified wording for the other five suggestions. No permissions, deletion rules or update decisions changed.

### Landing

Session error dismissal, host retry and Restart advice landed first. Their pictures and messages were separate. The
earlier host uninstall refusal work has also landed. Its refusal bypasses the new note about spare copies, which belongs
on the preview and completion screens.

Independent cross-plan review and the full three-part spec review covered the rebased changes. I clarified in the
summary that uninstall doesn't search for spare copies and that you can delete them by hand afterwards. The installer
test now verifies a complete installation at the expected version before testing an update with missing or malformed
version information. I verified both corrections locally. The executor left the ownership question after renaming a home
folder open because changing which installs Farhelm trusts was outside this diagnostics change.

The SSH worker was unreachable. On x86_64 Linux boats, these checks passed through the test recorder.

- On d2265a9d, `cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto --lib -E …` passed 326 Restart,
  Resume, tracking and installation tests (7de7daf4-ecfd-4681-8ff1-92985323ca1d). `python3 scripts/check-gui-goldens.py`
  matched 892 pictures (529ebc2a-c999-4261-a293-ddc4c34e53a6).
- On 18160080, `cargo nextest run --locked -p farhelm-gui --lib -E …` passed 2,287 session, host, dismissal and
  replacement tests (3c810411-079f-4b2f-a7e2-0ed7cd4a84e9).
- After the final wording and test edits, `cargo nextest run --locked -p farhelm-proto --lib -E 'test(restart)'` passed
  15 tests (c8ab5683-53f1-496c-8c68-89f5671221b7). `cargo build --locked -p farhelm` and
  `bash scripts/test-install-sh.sh --farhelm target/debug/farhelm` passed all 626 installer checks with a Mac fixture on
  Linux (a8184914-2b17-4e34-99f7-660eea02b808).

Reused the earlier runs for unchanged behavior and rendering. The revised Restart advice appears in no reference scene.
Skipped a wider suite and native Mac run because the landing changed no platform code or installation behavior.

Passed `git diff --check`, `cargo fmt --all -- --check`, `dprint check …`, `sh -n scripts/install.sh`,
`shellcheck scripts/install.sh scripts/test-install-sh.sh`, `python -B scripts/check-test-sleeps.py`,
`python3 -B scripts/todo-picker.py check` and `python3 releasing/check-changelog.py format`. Both
`python3 scripts/check-agents-md.py` and `python3 -B scripts/spec-for check` passed with warnings.
