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
