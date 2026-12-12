# Protect host credentials and installations

## What this was about

If the app reconnected while the helm was saving SSH credentials, adopting a replacement machine could leave it with
tokens chosen for the old one. A power loss could also restore an assignment you had removed, so rotating the token
could send the new value to that host. And Host settings could say “sent” after a reconnect even when the host refused
delivery.

After Take over, a failed cleanup could leave another helm’s credentials in use without warning. Separately, a recipe
host could keep an old Claude login after an upgrade, and uninstalling from a remote Mac could delete files on a mounted
volume if the mount check failed.

Triage called for refusing stale saves and unsafe removals, waiting for disk synchronization, reporting delivery
separately and retrying cleanup. Three decisions only clarified the rules. The exception for Podman place checks doesn’t
extend to other hosts. The private launch file carries the session token. A reused SSH connection can retain forwards
only if Farhelm opened it before v0.22.0, older than the supported upgrade floor.

## Things you should know

- Save now checks the installation you saw when you opened Host settings. If adoption wins the race, the old save is
  refused. If Save wins, adoption clears the choices. Even learning a host’s identity for the first time can make the
  form stale. Reopen settings to choose again. If the helm already committed your save, you still see its result.
- Every SSH credential save waits for the same disk synchronization as host removal. Even a nonempty selection can
  withdraw a token. The Mac drive cache can still lose recent writes on power loss.
- “Saved” means the helm recorded your choices. “Sent” requires confirmation for that selection. Even an unchanged
  selection can show as unconfirmed if Farhelm skipped the write. A failed attempt shows the reason. If the 20-second
  reply deadline expires, delivery can continue and a later failure shows up in the host warning.
- After Take over, the helm retries unfinished cleanup on reconnect while it keeps running and the host stays added. SSH
  and recipe hosts remain usable with a warning until delivery succeeds. A save or token replacement can also finish
  that work. Local failures appear only in the helm log. A retry never reuses takeover approval.
- An interrupted delivery could leave a recipe host marked clear while its shared credentials file still held a Claude
  token. Potentially affected hosts get a one-time refresh on reconnect, including hosts already upgraded. A failed
  lookup preserves both agents’ shared file until a successful retry. Failed cleanup of previously marked Claude
  settings warns and retries on reconnect or a relevant credential replacement. Existing Codex logins and running
  processes are unaffected. The Tensorlake sandboxes guide explains the upgrade.
- Remote Mac uninstall stops if listing mounts fails during planning, confirmation or final removal, even with partial
  output. A successful listing can still hide a nested mount behind an ambiguous name, as agreed in triage.

## Open questions and possible follow-ups

- Review flagged two existing races worth checking separately. A concurrent read can briefly show the previous
  installation’s warning during adoption, and an earlier delivery can finish recording its result after adoption.
  Neither restores the old choices. I haven’t established whether a late result can make the new installation’s delivery
  status misleading.
- Changing just the URL in Host settings can leave the edit hidden. If a host update arrives during a save that is then
  refused, an untouched field can still show its old value. A separate review item covers refreshing the form. The
  installation check still blocks submitting the old choices to a replacement machine.
- A credential warning can still mask a connection error’s color or take the place of a required Update in the attention
  list. The order of those notices is a separate triage decision.
- The uninstall guide could also mention the new refusal when the Mac cannot list mounts.

## PRs

- [#5313](https://github.com/scode/farhelm/pull/5313/changes) refreshes recipe hosts after a possibly unrecorded Claude
  login delivery.
- [#5315](https://github.com/scode/farhelm/pull/5315/changes) limits the identity-check exception to Podman places and
  keeps concurrent SSH configuration edits separate.
- [#5318](https://github.com/scode/farhelm/pull/5318/changes) warns that the private launch file contains the session
  token even though it excludes managed provider credentials.
- [#5322](https://github.com/scode/farhelm/pull/5322/changes) refuses remote Mac uninstall when the mount listing fails.
- [#5326](https://github.com/scode/farhelm/pull/5326/changes) explains why only SSH connections Farhelm opened before
  v0.22.0 could retain forwards until close. Changing the socket name would permanently cost a path character.
- [#5329](https://github.com/scode/farhelm/pull/5329/changes) binds SSH credential choices to the installation shown
  when editing began.
- [#5332](https://github.com/scode/farhelm/pull/5332/changes) gives SSH credential withdrawals the same power-loss
  protection as removing a host.
- [#5336](https://github.com/scode/farhelm/pull/5336/changes) reports saving and confirmed delivery separately.
- [#5339](https://github.com/scode/farhelm/pull/5339/changes) retries unfinished cleanup after Take over.

## Checks run, reused and skipped

I reproduced each failure below before applying the fix. The focused `cargo nextest run` selections then passed without
runtime skips. I reused these results after edits confined to comments, specs and review records.

| Check                                                                                                             | Retained failure                       | Passing run and tested revision                      |
| ----------------------------------------------------------------------------------------------------------------- | -------------------------------------- | ---------------------------------------------------- |
| Upgrade left the old “cleared” record intact. 63 helm upgrade and delivery tests                                  | `04ff968f-1e0a-48e9-bfff-aa6e5d2a4554` | `93365f6a-ec5e-4ecf-9741-0f61f84bfc67` at `e8186bb6` |
| Mac mount check accepted a failed listing. Six helm uninstall tests                                               | `a5e6aa3c-bbe1-47a7-8557-c90f7a29622e` | `d567714a-4e97-4af7-9979-4290d0dd92cf` at `a7953c97` |
| Missing identity accepted and adoption could overlap Save. 195 helm, GUI and protocol tests                       | `8670ad01-79fb-4f9d-b434-3247f274e846` | `6af3a8e2-3def-4457-9770-69bb996c2d43` at `52d55c84` |
| SQLite used weaker synchronization. 140 credential and synchronization tests                                      | `11b17826-b444-46ad-bbc9-41ac240ae6e6` | `09ad5c5c-c367-43ca-a75a-99f3f2223544` at `5707dfd3` |
| Save lacked a delivery result after rejection on reconnect. 202 credential, adoption, delivery and settings tests | `12a4c7ab-26bf-4ac8-b946-b74bb7c19ee7` | `d90992db-225b-4420-a0c2-16f885ab7199` at `342e65f4` |
| Missing warning and missed local retry after Take over. 207 tests including cleanup, save and reconnect           | `605f70e1-8076-47d0-bc20-3188f013f4b0` | `ab711d4f-b694-461d-8ca3-6b53c699112e` at `939ec5bc` |

The 207 tests also passed at `641db21e` (`230f597b-53c8-4bd9-ac7b-bd5e4230a36c`). I reran them after fixing the missing
log entry when a save or token replacement retried cleanup and failed. The revised tests also check that a failed GitHub
delivery leaves a successful update to the agent credentials intact.

The 195-test run repeated the coverage after review fixes. Earlier passes covered credentials and adoption
(`6bc75096-62a0-4eeb-b264-e408bc8f884b` at `4f9512dd`) and Host settings (`57ff1a18-25d8-4f32-8d25-02e2e717bd61` at
`d769ed02`).

Host settings screenshot comparisons passed at `f99c0f58` (`3a0e1a18-4a72-4c76-bdc9-63443e949670`) and again after the
delivery wording changed at `342e65f4` (`ec8ffe4b-f003-4cba-8abf-7c6b585ae18b`). Later edits to each PR left the
rendered scenes unchanged.

The website build and link check passed for the guide. The relevant formatting, diff, test-delay, changelog and
instruction checks passed, as did `python3 -B scripts/spec-for check`. Spec warnings and an existing archive heading
warning remain. In the archive, formatting covered only the new entries.

I compared each PR before and after rebasing onto `6599b9ee`. Main gained review and plan records, release tooling, and
changes to which actions you can take on visible controls in Settings, the launcher and the template editor. Those
changes leave Host settings and credential delivery alone. I kept main’s 18 new archive entries and reconciled the
descriptions of the remaining review items. All the product files this plan changes still match the tested versions. I
reused the runtime results and reran the static checks at `8e30afe8`, including the updated changelog checker. The spec
check reported 283 warnings and no errors.

During review, four more changes landed to protect resumable sessions, newly opened tabs, failed runs and sessions
excluded from bulk actions. I rebased again onto `be2137f9`. Those checks govern which session can be replaced or ended.
They leave the installation check, credential transport and remote uninstall commands alone. I kept both sets of spec
references and reconciled the remaining review items. The only upstream edits in the same Rust files added failed-run
information to two unrelated test fixtures. I compared all nine patches and verified that this plan’s Rust changes were
identical after the rebase. I reused the runtime results and reran the static checks at `41c96cd8`. The spec check
reported 271 warnings and no errors.

`python3 scripts/summarize-test-runs.py` found all 17 cited records. Six runs against the unfixed code failed as
expected. All 11 runs after the fixes passed.

I skipped runtime tests for the three spec clarifications. Linux fixtures exercised the remote Mac shell commands
without uninstalling on a real Mac. The durability tests checked SQLite’s settings during writes without cutting power.
The desktop smoke test omits the credential editor. I used the focused tests to exercise the races directly and skipped
the broader desktop, installer and agent suites.

## Review outcome

PRs 01–09 passed independent Opus 5.5 high-effort review and spec compliance review. Review caught a case where first
contact could hide a completed save’s result. The fix keeps the result visible alongside the advice to reopen settings.
Review also corrected which specs readers are directed to for the affected operations.

All three parts of the whole-stack spec review passed again after the final rebase. Besides the display issues above,
reviewers flagged older descriptions of host connection states and retries, startup registration, background checks that
can reply before completion, the evidence needed to forget a deleted environment and the temporary arguments in the
private launch file. Those behaviors are unchanged.

### Landing

#### What landed with it

Since the stack was based, main gained only queue bookkeeping, so the rebase left the nine PRs byte for byte as the
executor delivered them. The link and tunnel consent plan landed right after it in the same round. The two plans touch
different parts of the product (host credentials and remote uninstall here, link clicks and tunnel offers there), and
the only file both edited is the archive of triage outcomes, where each only appends its own entries; both sets were
kept. This plan moves the helm's database from version 108 to 109, and main was still at 108, so nothing needed
renumbering. It does not change the protocol version.

#### Fixes made at landing

Three spec text fixes in the desktop app's own rules, no code change:

- The rule for Host settings' Credentials section (R-VJ0D4) did not state what this plan built: a save is tied to the
  installation the section opened with, and once a host update shows another installation, Save sends nothing and the
  section tells you to reopen Host settings, even if the first installation comes back. It also claimed that untouched
  choices follow host updates while a save is out, which they do not: the save's own answer reloads them. Both are now
  in the rule, with the three tests that check them. In #5336.
- The desktop app's rule for edit drafts (R-67WK1), which this plan reworded, had the same overstatement: untouched
  fields do not follow host updates while their own save is out. Corrected in #5329.
- A note in Host settings' spec, saying its rule summaries exceed the size limit, gave a stale size (3.7 KB, now 4.2
  KB). In #5336.

The fixes changed only those spec lines, and none of them needed your approval.

#### Review

The cross-plan review found no interaction with the link plan or with anything on main.

The three spec-compliance reviewers split the rules between them:

- The two product rule changes are the wording you approved for this plan, word for word: a recipe host gets one refresh
  of its shared credentials file after the upgrade (R-VRQS8), and cleanup after Take over is retried on later
  connections while the helm keeps running, with local failures only logged (R-QXX9C).
- The module rules the plan rewrote match the code: the installation check that refuses a credential save when the
  host's installation changed or the host is unknown, delivery reported separately and counted as sent only once
  confirmed (R-M6FBY, R-KRECB), the take-over cleanup kept pending and retried (R-VFXDK), every credential save written
  with full disk synchronization (R-7D4YH), and the Mac mount listing refused when it fails (R-KKKEH). The plan also
  added the permission for managing sessions on the agent's own host to R-7D4YH's list of writes that wait for full
  synchronization (#5332). Main already saved it that way and its test already required it; the list had just left it
  out. This settles the first item of the pending triage outcome on helm spec text, so executing that outcome can skip
  it.
- The plan reworded the security rule about reused shared SSH connections (R-X13TX), as triage decided (#5326): only
  connections Farhelm opened before v0.22.0 can keep port forwards. The reviewers confirmed the accepted gap itself is
  unchanged, so this did not need your approval.
- Everything else complies. The reviewers found the gaps fixed above.

#### Possible follow-ups

- A host that is offline when you save its credentials no longer says that the credentials will be delivered when it
  connects. It now shows the delivery as unconfirmed. That is accurate, but it says less than before about what happens
  next.
- Neither approved rule change (R-VRQS8, R-QXX9C) has a dated entry in the spec's change history, which is where your
  approval of a rule is recorded. R-QXX9C's latest entry still describes the cleanup this plan replaced. A follow-up
  could add both entries.
- The report's open questions stand: the two races review flagged around adoption, the Host settings form not refreshing
  after a refused save, the order of credential warnings against connection errors and required updates, and the
  uninstall guide not mentioning the new refusal when a Mac cannot list its mounts.

#### Checks

Both plans of this round were checked together, at the link and tunnel consent plan's rebased tip (`b142602b`), which
sits on the host credentials plan's tip. That was before the landing's spec text fixes. The merged heads differ from it
only in both plans' landing spec fixes, two code comments in the link plan that cite rule IDs, and queue bookkeeping
under `plans/`, none of which any test reads.

Run on the test worker, an arm64 (aarch64) Ubuntu machine:

- `cargo clippy --all-targets` and `cargo clippy -p farhelm --bins`: no warnings but the unused notification-settings
  method main already has, which is why they ran without `-D warnings`;
- `cargo build -p farhelm --locked`: built;
- the whole Rust workspace's tests except the desktop app crate, through the recorder
  (`cargo nextest run --workspace --exclude farhelm-desktop`): run 19ff2c90-2cb1-482b-a103-83ef11b59ecd, all 10,020
  passed. One test printed a runtime `SKIPPED`, which is missing coverage, not a pass: a login-shell check that needs
  zsh, which the worker lacks. It covers nothing either plan changed. The run included the real Podman environment
  lifecycle test, which passed;
- the doctests of the protocol and helm crates, through the recorder: run b1ac5ebd-3bfc-41f5-bed6-22136172617d. Those
  crates have no doctests, so it only confirmed they build;
- the desktop app's end-to-end smoke (`python3 -B scripts/gui-e2e-smoke.py`), which drives the real app with its session
  list, host menus and terminals: run 0366e675-2007-4b75-a738-c44f28141ac4, 48 of its 49 steps passed. The paste step
  was skipped, as on every Linux run, because headless Mutter never gives the app the clipboard. It started while the
  spec text fixes were being made, so the checkout it built may include some of those spec lines; nothing it runs reads
  them. It does not open Host settings' Credentials section or click a transcript link, so the focused tests in the
  workspace run are this round's coverage for those.

Run locally at the same tip: the screenshot goldens (`python3 scripts/check-gui-goldens.py`), run
6aea9f25-6594-4887-9cd3-5d69d28764f0, matched; `python3 -B scripts/spec-for check`: 0 errors, at both plans' tips and
again after the fixes; `cargo fmt --all -- --check`, `python3 releasing/check-changelog.py format`, the test-sleep check
(`python -B scripts/check-test-sleeps.py`) and the docs website build (`bun run build`): passed;
`python3 scripts/check-agents-md.py`: 0 errors and the one warning main already has. `dprint check` passed on every
changed Markdown, JSON and TOML file except `TRIAGE_OUTCOMES_ARCHIVE.md`, which is already unformatted on main. Both
plans only append to it, and their appended entries are formatted.

Reused: nothing from the executors' runs. They were taken at earlier revisions, and the workspace run above covers more
at the tip.

Skipped:

- the Mac-only test of host-supplied text shaping (`host_text::`), which the link plan's change to how host text is
  emphasized calls for (nothing in the host credentials plan touches it): no test Mac was reachable, and the executor
  found it offline too. Its Linux tests ran in the workspace run, but the Mac line-breaking they cannot see stays
  unchecked until a Mac runs it or the release gate's macOS leg does;
- the GUI crates' doctests: their code examples are all marked not to compile;
- the desktop app crate's own tests (its startup, updater and supervisor discovery), since neither plan changed that
  crate, and the end-to-end smoke covers the app;
- the Linux app lifecycle run, since startup and quit did not change;
- real uninstalls on a Mac, since the remote Mac uninstall's shell commands are covered by the helm's tests against
  Linux stand-ins;
- the real-agent tests, which spend vendor turns and are opt-in, since neither plan changes how agents are launched or
  detected;
- hosted CI, which runs only on demand and would repeat the worker's suites.
