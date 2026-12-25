# Host updates never downgrade, reverse or pretend

Setting up, updating or uninstalling a remote host acts on what is really there: a stopped host is not downgraded, a
failed uninstall is not undone, and an update that left the old version running says so. While files download the
progress says so, and an error names the side that caused it.

## Goal

- Setup and Update download what they need before their last checks, so a newer Farhelm or the Mac app installed on the
  host meanwhile is noticed. For a setup or update you start, the final sign-in also comes after the download, so a long
  download no longer uses it up. An automatic update can still fail if its sign-in has expired (R-XERNH accepts that).
- While Farhelm's files download, the step that needs them is shown as running, and the open host row says "Downloading
  Farhelm".
- Update of a host where nothing answers is refused if the Farhelm installed there is newer, both when the update is
  planned and again when it is confirmed. The refusal names both versions, and nothing on the host changes.
- After a failed Uninstall, automatic updates leave the host alone until the user starts something else there (or
  Farhelm restarts, which forgets the failure).
- An Update that installed a Farhelm release fails if the supervisor that answers afterwards still reports an older
  version. The message names both versions, and a failed automatic update isn't repeated on that connection.
- A failure on Farhelm's own side is never introduced as "host stderr". Real host output still is.
- Update of a host whose identity changed, or that is listed twice, is refused in one full sentence, when planning and
  when confirming, and not presented as a host error.
- When a host's answer to the setup check can't be understood, the message gives the reader's own reason instead of
  claiming that the connection closed.
- The manual removal steps for a Mac in `docs/install_uninstall.md` end Farhelm's background service before the app goes
  to the Trash.

## Outcomes

- `last-host-checks-precede-release-download.md`, `fix code`, PR 1. Download the files before the final sign-in and
  checks. The same change fixes the next finding.
- `release-download-outlasts-ssh-sign-in.md`, `fix code`, PR 1. Download the files before the sign-in and the final
  checks. (The entry's alternative, signing in again after the download, is not used.)
- `release-download-shows-no-progress.md`, `fix code`, PR 2. Smallest: mark the step that needs the files as running
  with a message such as "Downloading Farhelm". (The entry's alternative, a separate download step, is not used.)
- `helm-errors-quoted-as-host-stderr.md`, `fix code`, PR 4. Give Farhelm's own failures a separate form without the
  quoted host part, and move the call sites the entry names to it. The identity refusals among them move in PR 3.
- `identity-refusal-shown-as-host-error.md`, `fix code`, PR 3. Return it as an ordinary refusal with one full sentence,
  both when planning and when confirming.
- `host-setup-probe-hides-hello-error.md`, `fix code`, PR 5. Treat only real end-of-stream errors as a closed
  connection, keep the existing check for a missing program, and show the reader's own message for the rest.
- `update-succeeds-with-old-build-answering.md`, `fix code`, PR 6. After an update from a release, fail the run if the
  supervisor that answers still reports an older version than the one installed, and name both. The check is limited to
  downloaded releases. A failed run already stops automatic repeats.
- `update-downgrades-stopped-host.md`, `fix spec+code` (R-V0PFN), PR 7. When nothing answers but Farhelm is installed,
  ask the installed program for its version during the inspection and refuse if it is newer, at planning and at
  confirmation. The owner check can stay out. The rule states the behavior. (The entry's alternative, remembering the
  last version seen with the host entry, is not used.)
- `automatic-update-reverses-failed-uninstall.md`, `fix spec+code` (R-39HEM), PR 8. Skip a host whose latest run is a
  failed Uninstall, in the scan and again at admission, until the user starts something else there. After a restart this
  memory is gone; accept that or store a mark on the host. The rule states the behavior.
- `manual-reinstall-reuses-old-supervisor.md`, `fix code`, PR 9. Add ending the background service to the manual
  uninstall steps, with a note for the website page in `website/docs-notes.d/`. Optionally, once the Mac behavior is
  confirmed, have the app recognize its own moved program.

None of these entries states a size gate, so the line counts are estimates.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

### By the maintainer (2026-12-24)

- "Should adding, updating, removing and resuming a host work from the host's real state, and never leave you stuck?"
  Answer: "Fix all, and let a container host's address change". It covers the findings of PRs 1, 6, 7, 8 and 9. The
  "Forget this host" and address parts of that answer belong to other findings and are not in this plan.
- "Should an action that fails, is refused or is dropped always say so where you are looking?" Answer: "Fix them all".
  It covers `release-download-shows-no-progress.md` and `host-setup-probe-hides-hello-error.md`. The maintainer added:
  "The only reason not to fix any such things would be a rarity/consequence versus extreme complexity tradeoff."
- "Should every message that says something untrue, or gives advice that can't work, be corrected?" Answer: "Fix them
  all": "Each gets the smallest correction that makes it true." It covers PRs 3 and 4.

### By the planner

- **Download first, instead of a second sign-in after it.** One reordering settles both findings of PR 1; a second
  sign-in would leave the last checks stale.
- **The existing step carries the download message, with no change to the interface.** That is the entry's smallest
  version. Tensorlake setup already puts progress text on a running step the same way. Known limit: the open host row
  shows the text, while the folded row and the hover card show only that the step is running, because the card shows a
  step's message only for warnings and failures (R-CM77P).
- **"Downloading Farhelm" appears only for the release source.** Files from a staged directory are not downloaded, so
  there the step is marked running without words. With the release already cached the text can flash by; telling the two
  apart isn't worth more code.
- **Ask the installed program, instead of storing the last version seen.** The host may have been updated from another
  computer, which a stored version would miss, and asking needs no saved state.
- **An unreadable version doesn't block Update.** Update is how a broken or stopped installation is repaired (R-N565P),
  and versions that can't be ordered already don't block it. A failed connection is still an error.
- **The failed-Uninstall memory is lost when Farhelm restarts, and the rule says so.** The entry allows this, and a
  stored mark would need a database change. The outstanding steps are recomputed from the host on the next Uninstall
  anyway (R-HGJ51).
- **Any failed Uninstall counts, including one that failed before it removed anything.** The entry says "latest run is a
  failed Uninstall", and the user's wish is the same.
- **PR 6 compares with "older", not "different".** The entry says older, and a newer supervisor answering is not the
  false success it describes. An earlier attempt was dropped because a staged directory carries no version to compare
  with, which is why the entry limits the check to releases.
- **PR 6 states its check as a rule, though the entry asks only for code.** Update failing after it has installed
  something is a promise to users, like the refusals next to it, and the exception for staged directories should be
  written down.
- **The payload source gets a method of its own.** `allows_automatic_updates` separates the same production sources
  today, but it says who may start an update, not which version is installed. Sources that only allow automatic updates,
  as the test sources do, would wrongly promise a version.
- **An attach timeout keeps its plain reason.** Adding the last connection error isn't asked for, and
  `attach_supervisor` also serves environment launches, whose error goes back to the agent that asked (R-H3RQE).
- **When cleaning up a temporary file fails too, the message says so without the cleanup's own reason.** The first
  failure is the one to act on, and a second quoted text is what made the message wrong. A later upload sweeps abandoned
  files.
- **The app part of `manual-reinstall-reuses-old-supervisor.md` is left out.** It is optional and depends on what macOS
  reports for a running program whose folder moved to the Trash. Only a test on a Mac can settle that.
- **The manual steps end the background service by restarting the Mac.** Nothing starts it again before the app is
  opened (R-QG9WJ), and the user has nothing to identify. The process number in `desktop-supervisor.json` can be stale,
  so telling people to end that process risks hitting an unrelated one.
- **Setting up an existing entry again is unchanged.** On a silent host it has the same downgrade gap as Update, but the
  outcome and R-V0PFN are about Update. The same goes for the owner of a silent host (R-QPEP8). Mention both in the
  report.
- **The installer's own refusal text keeps its manual steps.** When an installation is too old to update,
  `crates/farhelm-supervisor/src/installation/install.rs` prints similar removal advice that also doesn't name the
  background service. So does `farhelm uninstall` when it can't lock the installation's files. The finding and its
  criteria name the document and the website page only. Mention both in the report.

## Implementation outline

All ten findings were compared with the code at main `5fb7c4acd`. No commit has touched the named code since triage, so
they stand. Nothing was run. Unless another path is given, files are under `crates/farhelm-helm/src/provisioning/`. The
shared fakes and most tests are in `crates/farhelm-helm/src/provisioning.rs`.

### PR 1: download before the last sign-in and checks

`revalidate_and_execute` (`service.rs`) calls `revalidate`, then `execute`, which reaches `execute_actions`. That one
starts with `prepare_payloads`, which may download for minutes. `revalidate` holds the sign-in and every last check.

- Call `prepare_payloads` in `revalidate_and_execute`, before `revalidate`, and pass the `Option<PreparedPayload>`
  through `execute` into `execute_actions`. Uninstall still prepares nothing.
- On failure, end the run as now: `fail_action` on the step the payload belongs to.
- `execute_actions` has a second caller, the end of a Tensorlake add (`tensorlake_add.rs`). It passes a step offset and
  sometimes no lock guard. It prepares its payload just before the call, as happens today. Put "prepare or fail the
  step" in one small helper that both callers use. `snapshot_preparer.rs` calls `installation::prepare_payloads`
  directly and has no host or run, so that function stays free of progress reporting (R-G5B1P, R-QCMT2).

Consequences to keep in mind: a failed download is now reported before any refusal the checks would give. If a
supervisor appeared between planning and confirming an Add, the download was unneeded, and if it fails, the Add fails
too instead of using that supervisor. Adding the host again finds it. A host with a password may ask a second time after
a long download, which R-XERNH and R-17698 allow. An automatic update can still fail on an expired sign-in without
asking again (R-XERNH accepts that), but now before anything on the host changed.

Not built: a repeated check after the download, a longer-lived SSH connection, downloads during planning.

Tests, with a payload source that a test holds open:

- While the download is held, the host starts to report a newer build. After release the Update is refused with both
  versions, and the fake backend recorded no operation.
- The same for the desktop app appearing on a Mac during Add. Extend
  `confirmed_mac_provisioning_refuses_a_new_app_or_changed_target`.
- The confirmed run's sign-in starts only after the payload was released. Use the fixture in
  `tests/automatic_sign_in.rs`.
- `no_payloads_fails_before_the_first_mutation_and_releases_the_host` and the Tensorlake add tests keep passing.

The order becomes part of R-FPR86, so that a later change can't undo it unnoticed.

Rules: R-FPR86, R-4G4QQ, R-CAMDZ, R-XERNH, R-17698, R-1664T, R-K0SBY, R-AZHTV, R-R4XDT.

### PR 2: show the download

- Add one method to `PayloadSource` (`payloads.rs`) that says whether the source installs this helm's own published
  release. The default is false and `ReleasePayloadSource` (`release_payloads.rs`) returns true. PR 6 uses the new
  method too.
- In PR 1's helper, `set_step` the payload's step to `Running` before the download, with "Downloading Farhelm" for that
  source and no message otherwise. After success set it back to `Pending` without a message, because the checks and the
  earlier steps come first. A failure goes through `fail_action`, which replaces both.
- The step index is the one a failed `prepare_payloads` already reports. Factor out that lookup in `installation.rs`
  instead of writing a second one.

Not built: a separate step, percentages, a renamed step, interface changes. The confirmation and the progress come from
one frozen list (R-GR876), so the step's name stays.

Tests: with the release-style source held open, the run's view shows the payload's step running with the text and every
other step pending. After release the first step runs first and the text is gone. A staged source shows no text. A
failed download leaves the step failed with its reason.

Rules: R-GR876, R-2S9FC, R-38S1R, R-CTVMY, R-0JGEP, R-CM77P, R-ZCG2R.

### PR 3: identity refusals

`require_update_trusted` (`service.rs`) puts Farhelm's explanation into the stderr part of a `BackendFailure`. Have it
return the reason as one sentence, with identities quoted by `peer_text` as `attach_refusal` does. Planning wraps it in
`ProvisioningRequestError::Refused`, like the other refusals there; confirmation in a `BackendFailure` with an empty
second part. The arm for a host owned by another Farhelm goes the same way, so its planning answer becomes 409 as well.
Check `an_owned_elsewhere_host_refuses_setup_update_and_uninstall`. For a host listed twice, name the other entry by its
display name, looked up as `uninstall_plan` does, and fall back to "another entry" if it is gone. Today the text gives
an internal number. Keep the remedies: adopt the identity or fix the destination, and remove or change one entry, then
press Retry.

Tests: extend `update_refuses_identity_freeze_states` to require the `Refused` type and no "host stderr", check that a
host listed twice names the other entry, and add the case where the identity changes between plan and confirmation.

Rules: R-0GZCQ, R-JWFRY, R-NEN0F, R-QPEP8, R-0AYHN, R-BN9KY.

### PR 4: Farhelm's own failures

`BackendFailure` (`backend.rs`) has a context and a stderr part, and `rendered()` prints the second as
`host stderr "…"`.

- Add a constructor for a failure on Farhelm's side. It keeps the detail in the existing stderr field and sets one flag
  that makes `rendered()` leave out the words "host stderr". The detail stays bounded and escaped. `map_stderr` and
  `into_capture_output`, through which `crates/farhelm-helm/src/environment/podman.rs` masks proxy secrets, work on that
  field already and need no edit for this (R-Q0BDK).
- Don't move details into the context instead: Podman setup passes the context on as a public reason without masking it.
- Move these call sites:
  - `service.rs`: the attach step's "timed out" and "the registered host actor disappeared" and its `attach_error`;
    `require_registration_unchanged`; the registration errors in `revalidate`; the Tailscale access failure while
    planning an uninstall.
  - `backend.rs`: local file and process errors in `remote_put`, `stage_payload` and where commands are built or
    started.
- A reason that is a complete sentence by itself uses the form the code already has, the whole text as context and an
  empty second part.
- `cleanup_temporary_failure` nests a finished message inside a new stderr part. Return the first failure as it is, with
  only the existing `CLEANUP_FAILED` suffix added to its context. `install_refused` then works unchanged.

Not built: other HTTP status codes (the entry notes the 502, but the criteria don't ask for a change), a new error type,
the last connection error in the attach timeout.

Tests: both rendered forms; an attach timeout and a local upload error without "host stderr"; a real host error that
keeps it; a failed cleanup whose first reason is quoted once. `a_refused_supervisor_fails_the_update_with_the_refusal`
shows the pattern for the text checks.

Uncertain: the full list of local call sites. Go through every `BackendFailure::new` with a non-empty second argument
and move those whose text can't have come from the host.

Rules: R-0GZCQ, R-H3RQE, R-9AFPY, R-Q0BDK, R-2TYD7, R-TXR86.

### PR 5: an answer that can't be understood

`handshake_io_failure` (`backend.rs`) counts every I/O error except `InvalidData` as a closed connection, but the reader
in `crates/farhelm-proto/src/io.rs` reports bad data with `Error::other`. Return true only for `ClosedBeforeHello`,
`UnexpectedEof`, `BrokenPipe` and `ConnectionReset`. The existing last arm, "the supervisor probe hello failed: …", then
shows the rest. Pass the reader's message through `peer_text` there: it can repeat what the host sent, and `rendered()`
bounds and escapes only the stderr part. Do the same for the neighboring "malformed hello" text. The check for a missing
program (its own exit code with empty stdout) stays as it is.

Not built: changes to `farhelm-proto`, or advice about login scripts, which would be a guess.

Tests: beside `production_probe_classifier_distinguishes_positive_absence`, add a script that prints a banner longer
than a frame header before the hello, and expect the reader's message. A frame whose JSON names an unknown, very long
type containing an escape character gives an escaped message that is cut and marked as truncated.

Uncertain: a very short banner followed by the end of the stream still reads as a closed connection, because the reader
sees an unfinished frame.

Rules: R-0GZCQ, R-36WYV, R-18MN3, R-AY3TB, R-XWR3K, R-H2BKR, R-BN9KY, R-GZX6D, R-H3RQE, R-07RYQ.

### PR 6: the old version still answers

`attach_supervisor` (`service.rs`) accepts any new connection. Tensorlake's prepared clones use it too, so it stays
unchanged.

- In `execute_action`'s `AttachSupervisor` arm, after a successful attach, only when the operation is Update and PR 2's
  method says that the source installs this helm's own release: read the connected state's `build_version`. If
  `crate::hosts::build_is_older` puts it before `helm_build()`, return a failure in the form PR 4 adds, or as one full
  sentence.
- The text names the version that answers and the one installed, says that another Farhelm supervisor on the host
  (started by hand or by the app there) is still running, and says to stop it and choose Update again.
- `fail_action` already records the failed connection for automatic runs, which stops repeats (R-ZXJSR).

Not built: finding, stopping or adapting to a supervisor Farhelm didn't install (R-HNJRC, R-5JEKM), or a check for
staged directories.

Tests: a manual Update from a release-style source whose host keeps reporting the old build fails and names both
versions. The same as an automatic update starts no second run in the next scan. A host that reports the new build
completes. A source without the new method's promise still completes with an old build. The test source in
`automatic_updates_run_one_at_a_time_without_taking_an_interactive_slot` already depends on that. `helm_build_override`
sets the helm's version in tests.

Rules: R-T4J80, R-TNAMC, R-ZXJSR, R-6WP69, R-HNJRC, R-HQCDG, R-K4WGF, R-BN9KY.

### PR 7: a stopped host with a newer Farhelm

- Add a `ProvisioningBackend` method (`backend.rs`) that returns the installed program's version, or nothing when there
  is none. The default returns nothing, so other backends and fakes are unaffected.
- `SystemBackend` finds the program the way `probe_script` does and runs it with `--version` through the existing
  `run_shell`. Move the lookup into one shared shell fragment. The command prints `farhelm <version>`.
- A missing program, one that reports a failing status, or other output gives nothing. A failed connection is an error.
  `run_shell` reports some of those as a result instead: exit status 255 on a route that uses SSH, and no exit status at
  all (R-2TYD7, R-6GT58). Turn both into a `BackendFailure`.
- Call it for Update only, where the probe found nothing answering: in planning, and in `revalidate`. Refuse if
  `crate::hosts::build_is_newer` says so.
- Older helms will read this output from newer hosts, so its format becomes a promise. Add the rule for it (see "Must
  change") and a test beside `crates/farhelm/tests/build_info_cli.rs` that runs the built program and compares the line
  with `farhelm_proto::BUILD_VERSION`.
- Reuse the shape of `downgrade_refusal`, but say that the host has that version installed, not that it runs it, and
  still tell the user to update Farhelm on this computer. Quote the version with `peer_text`. Widen that function's
  comment, which speaks only of a running supervisor. Planning answers with `ProvisioningRequestError::Refused`,
  confirmation with a `BackendFailure` whose second part is empty.

Not built: a stored version, or checks of the owner, database version or upgrade floor on a silent host.

Tests: a silent host with a newer installed version is refused at planning. When the version turns newer after planning,
or the host falls silent with a newer version installed, confirmation refuses and no operation was recorded. An older or
unknown version proceeds. The real script, run by a shell, handles a good version, a missing program, a failing one and
garbage. SSH exit status 255 and a transport ended by a signal stop the Update instead of letting it go ahead.

The printed version and the one a supervisor reports are both the workspace's package version. A development helm
compares as unknown and goes ahead, as with a running host.

Rules: R-V0PFN, R-PHV9M, R-N565P, R-M57EV, R-2TYD7, R-6GT58, R-0AYHN, R-WXT75, R-HZP4G, R-QPEP8, R-HQCDG, R-K4WGF,
R-BN9KY, R-07RYQ, R-GZX6D, R-AT403, R-Q0D7T.

### PR 8: a failed Uninstall is not undone

- Add one helper on `ProvisioningMemory` that is true while `manual_ssh_handoff_active(host)` is, or while the host's
  entry in `runs` is an Uninstall that failed. Use it at the four places that ask for the handoff today: three in
  `automatic.rs` (the `retain` in `scan`, the loop's busy check, `eligible_memory`) and the check in
  `start_automatic_update` (`service.rs`).
- Any setup, Update or Uninstall the user starts replaces the entry in `runs`, which ends the skip. Retrying the
  connection or editing the host doesn't. When that run ends, the scan is woken as it is now.
- Cite R-39HEM for the skip in the comment that opens `automatic.rs`.

Not built: a stored mark, a separate list of skipped hosts, any wording in Hosts.

Tests:

- After a failed Uninstall like the one in `a_failed_uninstall_keeps_the_host_and_a_retry_finishes_it`, the host
  reconnects with an older build. A scan starts no update, and the failed run is still shown.
- A plan made before the Uninstall failed is declined at admission.
- With a shared sign-in question, the Uninstall is confirmed and fails, and the scan stays away after the 30 seconds
  too. Extend the fixture of `a_shared_uninstall_answer_defers_automatic_update_until_expiry`.
- A manual Update afterwards makes the host eligible again.

Uncertain: if a claimed run is withdrawn because the host's address changed meanwhile, its entry is removed and the skip
ends with it. That is acceptable, since the user did start something.

Rules: R-39HEM, R-RTNHX, R-NNKM3, R-MXNY1, R-HGJ51, R-C8FF5, R-7NVTN.

### PR 9: manual removal on a Mac

- In `docs/install_uninstall.md`, "Uninstalling", the manual fallback has the user quit Farhelm and move the app to the
  Trash. Add, between the two, that Farhelm's background service keeps running after quitting, and that restarting the
  Mac ends it. This comes after stopping sessions and terminals, which a restart would end. Tell the user to turn off
  reopening windows for this restart, so that Farhelm isn't opened again before it is in the Trash.
- Add a note in `website/docs-notes.d/` that points at `website/src/content/docs/docs/get-started/uninstall.md`, the
  paragraph "If `farhelm uninstall` cannot run at all", and at R-QG9WJ. In the same note, point out that
  `website/src/content/docs/docs/using/manage-hosts.mdx` describes the downgrade refusal only for a host that answers
  (R-V0PFN). Don't edit the pages.

Not built: app changes, and changes to the installer's refusal text. No test applies; run the formatter and the link
checks.

Rules: R-QG9WJ, R-8TBZK, R-93MYF, R-GD5AH, R-C7RX7, R-8VVRD, R-3A4GF, R-WEQJZ, R-JY5EJ.

## PR stack

| # | Bookmark                  | Findings                                                                             | Rough size | Rule files edited                                                                                                                                             |
| - | ------------------------- | ------------------------------------------------------------------------------------ | ---------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1 | `01-download-first`       | `last-host-checks-precede-release-download`, `release-download-outlasts-ssh-sign-in` | 60 lines   | `crates/farhelm-helm/src/provisioning/CONTRACT.md`                                                                                                            |
| 2 | `02-show-download`        | `release-download-shows-no-progress`                                                 | 50 lines   | `CONTRACT/hosts-provisioning.md`                                                                                                                              |
| 3 | `03-identity-refusals`    | `identity-refusal-shown-as-host-error`                                               | 35 lines   | none                                                                                                                                                          |
| 4 | `04-own-failures`         | `helm-errors-quoted-as-host-stderr`                                                  | 80 lines   | none                                                                                                                                                          |
| 5 | `05-unreadable-answer`    | `host-setup-probe-hides-hello-error`                                                 | 30 lines   | none                                                                                                                                                          |
| 6 | `06-old-build-answers`    | `update-succeeds-with-old-build-answering`                                           | 70 lines   | `CONTRACT/hosts-provisioning.md`                                                                                                                              |
| 7 | `07-stopped-host-version` | `update-downgrades-stopped-host`                                                     | 130 lines  | `CONTRACT/hosts-provisioning.md`, `CONTRACT/hosts-connection.md`, `CONTRACT/durability-and-upgrades.md`, `crates/farhelm/CONTRACT.md`, `spec-lore/HISTORY.md` |
| 8 | `08-failed-uninstall`     | `automatic-update-reverses-failed-uninstall`                                         | 80 lines   | `CONTRACT/hosts-provisioning.md`, `crates/farhelm-helm/src/provisioning/INTERNALS.md`, `spec-lore/HISTORY.md`                                                 |
| 9 | `09-manual-removal`       | `manual-reinstall-reuses-old-supervisor`                                             | 10 lines   | none                                                                                                                                                          |

PR 2 builds on PR 1's helper, and PR 6 on PR 2's method and PR 4's failure form. PR 4 comes after PR 3, so that its
finding is complete when its entry is closed. The others are independent. The small fixes in PRs 3 and 5 change
different code, so they don't share a PR. Each finding in the table is a file name without `.md`.

## Dependencies

None.

`warnings-name-the-loss.md` and `warn-sessions-end-at-logout.md` also edit provisioning code, but other steps and texts.
Whichever lands second resolves text conflicts.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/host-updates-land-safely`: after claiming the plan, find its directory with
`cargo xtask records path plan/host-updates-land-safely`, then invoke the `agent-resumeable` skill with that file's
absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
version-control state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/host-updates-land-safely/<nn>-<short-name>`. Never
mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking
a correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

NOTE: This plan has the maintainer's exception (2026-12-24) to that file's one PR per outcome. Up to about five small
fixes, each about 40 lines or fewer with its tests, share one PR when they change the same code, and the PR's
description lists the findings it settles. A larger fix keeps its own PR, and so does every fix that changes a rule
about security or approvals. A fix and its rule text are never split across PRs. The PR stack above already applies
this; regroup only when the code turns out to call for it, within the same limits, and log why.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-host-updates-land-safely-watchdog.json` in the parent directory of the executing checkout, never in the
record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch directory,
and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run its `check`
before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-4G4QQ, R-CAMDZ: a Mac where nothing answers is checked again for the desktop app before anything is written.
- R-1NQV8: a changed platform, home or launchd user needs a new plan.
- R-XERNH, R-17698: a confirmed manual run signs in again before the last checks and may need another answer; an
  automatic one doesn't ask twice.
- R-SWJ9D: a sign-in question open during the attach step keeps its own deadline.
- R-9AFPY, R-H3RQE, R-FNM4N: SSH error text and the details of a failed connection stay in the local interface, never in
  logs, saved state or agent replies. Environment launches share the attach step.
- R-BN9KY, R-07RYQ, R-GZX6D: what a host prints is untrusted, and is bounded and escaped when shown.
- R-Q0BDK: proxy secrets stay masked in failed Podman commands.
- R-AZHTV, R-77V0C, R-Q86B5: payload transfers have no overall time limit, only a stall limit.
- R-361EN, R-40358, R-X654M, R-16YFG, R-6JSN8: the same files come from the same place with the same checks.
- R-G5B1P, R-QCMT2: payload preparation stays usable by the snapshot preparer, which has no host or run.
- R-BKJ85, R-A55N7, R-12MHR: Tensorlake's inner plan and reruns stay as they are.
- R-5PK8W, R-R4XDT, R-WWEPC: automatic updates run one at a time in their own slot.
- R-ZXJSR, R-6WP69: a failed automatic update isn't retried on its own and uses the ordinary progress and failure
  display.
- R-1JVBZ, R-8R68W, R-VCJH0, R-6F85B, R-ZEAR5, R-P94FS: when automatic updates start, yield, stop and fail.
- R-67TBP, R-4NQ49, R-WXT75: one-use plans, and Update all and Always update as the user's own requests.
- R-E14TW, R-V7QP7, R-TNAMC: staged directories are for user-started updates and aren't verified.
- R-T4J80: the default download is the helm's own version.
- R-GR876, R-2S9FC, R-38S1R: confirmation and progress come from one frozen list, the upload stays its own step, and
  plan explanations stay out of the progress.
- R-0JGEP, R-CM77P, R-ZCG2R, R-7PNC1, R-R0M7T, R-1JGF5, R-7RRYK: what the folded row, the hover card and the open row
  show.
- R-6V03Q, R-13RXQ, R-TH874: which failures warn, and how the attention list's Update shows a refusal.
- R-C8FF5, R-HGJ51, R-8TA7N: a partly failed uninstall keeps the host listed, and a retry recomputes what is left.
- R-C4QBW, R-WP8W5, R-320WH, R-HDW0V, R-S6Q48: the admission checks stay in the code's order. Those inside `revalidate`
  now come after the download, still before the host is used.
- R-PHV9M: Update starts from the recorded program path.
- R-M57EV, R-2TYD7, R-6GT58, R-WSWT6, R-TXR86: the new version command uses the standard script setup and reports its
  own exit.
- R-XFK4F, R-7CJSB, R-DKVDX, R-KFY6N, R-G8EEG: the database and upgrade-floor refusals for a host that answers.
- R-K4WGF, R-HQCDG, R-A3JGM, R-CCWQD, R-W45YC: one shared version comparison, in which unknown and development builds
  refuse nothing.
- R-AT403, R-Q0D7T: release validation compares the same version output.
- R-N565P, R-6CS4N: Update stays the way to start a stopped remote Mac.
- R-DMXPN, R-36WYV, R-0AYHN: a supervisor with another protocol version can still be updated.
- R-JWFRY, R-NEN0F: identity conflicts name the other entry and keep their remedies.
- R-1664T, R-K0SBY: the later sign-in question takes focus only while the user waits, and still expires.
- R-MXNY1: the skip after a failed Uninstall stays with the entry when its destination changes.
- R-H2BKR, R-XWR3K: the marker and exit codes behind the check for a missing program.
- R-GJFFP, R-0RBHE, R-XK3WH: builds without a release to download, and where release files come from.
- R-5SQ6A, R-H1T6N: a Mac with the desktop app is refused, without advice to start a supervisor by hand.
- R-PQN2N, R-JHYJ3, R-JWNW2, R-TVFTQ: supported setups, discovery first, and no other changes on the host.
- R-5JEKM, R-HNJRC: supervisors started by hand are left alone and are best effort.
- R-0GZCQ: every failure shows a concrete error the user can act on.
- R-7NVTN: no new sweeps or ownership markers.
- R-48XTJ: no branch on a single provider in shared code.
- R-GD5AH, R-C7RX7, R-8VVRD, R-3A4GF, R-WEQJZ, R-JY5EJ, R-DPG2Z: the install document stays accurate, stops sessions
  first and keeps the manual fallback, and the installer's refusal is unchanged.
- R-VERDV, R-ZN3W4, R-NJQCK, R-5CNBG: who may stop the app's supervisor.
- R-KT45S: a host's answer can only refuse an Update of that same host.
- R-QG9WJ, R-8TBZK: the app's supervisor outlives the app, and the app stops only what it started.

### Must change

None of these needs the maintainer.

R-FPR86, `crates/farhelm-helm/src/provisioning/CONTRACT.md`, PR 1. Follows from the outcome ("Download the files before
the final sign-in and checks").

- Current summary: "Add and Update keep their concrete plan behind an opaque one-use confirmation id; planning only
  inspects, and consuming the id revalidates the facts the plan relied on before any planned action."
- Proposed summary: "Add and Update keep their concrete plan behind an opaque one-use confirmation id; planning only
  inspects, and consuming the id first gets the files to install, then revalidates the facts the plan relied on before
  any planned action."
- Proposed addition at the end of the detail: "The files come before the final sign-in (R-XERNH) and the last checks
  because a download can take minutes: a sign-in can expire meanwhile, and the host can change." Add the new tests to
  `enforced_by`.

R-CTVMY, `CONTRACT/hosts-provisioning.md`, PR 2. Follows from the outcome.

- Current summary: "Remote binary upload appears as its own step before installation."
- Proposed summary: "Remote binary upload appears as its own step before installation; while the helm first downloads
  the files, the step that needs them shows as running."
- Proposed addition after the detail's "Why": "During a download from get.farhelm.io that step says **Downloading
  Farhelm** in the open host row. Files from a staged directory aren't downloaded, so there it runs without that text.
  The step waits its turn again once the files are ready." Add the new tests to `enforced_by`.

R-V0PFN, `CONTRACT/hosts-provisioning.md`, PR 7. Follows from the outcome ("Rules to change: R-V0PFN", "The rule states
the behavior").

- Current summary: "Update never downgrades: it installs the helm's own build, and a host reporting a newer build is
  refused with both versions named."
- Proposed summary: "Update never downgrades: it installs the helm's own build, and a host that reports a newer build,
  or has a newer one installed while nothing answers, is refused with both versions named (an installed version that
  can't be read doesn't block it)."
- Current detail: "The user updates the helm instead."
- Proposed detail: "The user updates the helm instead. When nothing answers, planning and confirmation each ask the
  installed program for its version. If it gives none that can be compared, Update goes ahead, since Update is also how
  a stopped or broken installation is repaired (R-N565P)." Then, as its own paragraph: "Accepted gap: while nothing
  answers, Update checks neither the host's database version (R-XFK4F) nor the upgrade floor (R-KFY6N), and it can't see
  an owner this helm doesn't already know about (R-QPEP8)." Add the new tests to `enforced_by`.

R-QPEP8, `CONTRACT/hosts-connection.md`, PR 7. Follows from the outcome ("The owner check can stay out"). It records
what happens today.

- Current summary: "A listed host owned by another helm shows Take over in Hosts and refuses Setup, Update and uninstall
  until it is taken over."
- Proposed summary: "A listed host owned by another helm shows Take over in Hosts and refuses Setup, Update and
  uninstall until it is taken over (Setup and Update can't tell on a silent host whose other owner this helm doesn't
  know: see detail)."
- Current detail: none.
- Proposed detail: "When nothing answers on the host and this helm doesn't already know about the other owner, for
  example after a restart, Setup and Update can't tell and go ahead. For Update this is an accepted gap (R-V0PFN)."

R-HZP4G, `CONTRACT/durability-and-upgrades.md`, PR 7. Follows from the outcome, which asks only to "refuse if it is
newer". Hosts below the floor are treated as before.

- Current detail, in part: "An unobserved supervisor version, including when the supervisor is stopped, gives the helm
  no evidence that the host is below the floor."
- Proposed addition after it: "Update asks a stopped host's installed program for its version, but only to avoid a
  downgrade (R-V0PFN); that version isn't checked against the floor."

New rule "The version output" beside R-AT403, `crates/farhelm/CONTRACT.md`, PR 7. Follows from the outcome's choice to
ask the installed program.

- Current text: none. R-AT403 mentions `farhelm --version` only in passing.
- Proposed summary: "`farhelm --version` exits 0 and prints exactly `farhelm <version>`, with the version the supervisor
  reports in its hello; released helms read it from newer hosts, so the format stays."
- Proposed detail: "Update asks a host's installed program for its version when nothing answers there (R-V0PFN). A helm
  that can't read the output goes ahead, so a changed format would silently turn that refusal off in every helm already
  released. Release validation checks the same format (R-Q0D7T)." `enforced_by`: the new test beside
  `crates/farhelm/tests/build_info_cli.rs`, and review.

New rule "The old version still answers" after R-V0PFN, `CONTRACT/hosts-provisioning.md`, PR 6. It states the behavior
the outcome asks for; writing it down is the planner's choice.

- Current text: none.
- Proposed summary: "An Update that installed a release the helm downloaded fails, naming both versions, if the
  supervisor that answers afterwards reports an older build."
- Proposed detail: "Another supervisor on the host, started by hand or by a desktop app there, can keep the state
  directory in use so that the updated service can't start. Update doesn't look for that supervisor or stop it
  (R-HNJRC). After an Update from a staged directory nothing is compared, because its files carry no version."
  `enforced_by`: the new tests for a manual Update, an automatic one that isn't repeated, and a source without a known
  version.

R-39HEM, `CONTRACT/hosts-provisioning.md`, PR 8. Follows from the outcome ("Rules to change: R-39HEM", "The rule states
the behavior").

- Current summary: "Automatic updates exclude the local host, busy hosts, hosts with newer builds and hosts running a
  development build; busy hosts are reconsidered when their work finishes."
- Proposed summary: "Automatic updates exclude the local host, busy hosts, hosts with newer builds, hosts running a
  development build and, until Farhelm restarts, hosts whose latest run is a failed Uninstall; busy hosts are
  reconsidered when their work finishes."
- Current detail: "A busy host is reconsidered even if it became busy during planning."
- Proposed addition after it: "A host whose Uninstall failed is skipped until the user starts another setup, Update or
  Uninstall there, so that an automatic update doesn't undo the removal. Retrying the connection or editing the host
  doesn't end the skip." Then, as its own paragraph: "Accepted gap: Farhelm forgets the failed Uninstall when it
  restarts." Add the new tests to `enforced_by`.

R-RTNHX, `crates/farhelm-helm/src/provisioning/INTERNALS.md`, PR 8. Follows from the outcome; the finding asks for it.

- Current detail: "A fresh automatic attempt waits for the explicit run to settle or for 30 seconds without a
  confirmation; that expiry wakes the ordinary fleet scan."
- Proposed addition after it: "If the explicit run was an Uninstall and failed, the host stays skipped (R-39HEM)."

R-NNKM3, `CONTRACT/hosts-provisioning.md`, PR 8. Follows from the outcome.

- Current summary: "When a user-started Update or Uninstall shares that sign-in question, the user's action gets the
  answer first, and the automatic update waits for that run or 30 seconds."
- Proposed summary: "When a user-started Update or Uninstall shares that sign-in question, the user's action gets the
  answer first, and the automatic update waits for that run or 30 seconds (after a failed Uninstall it stays away:
  R-39HEM)."

History, `spec-lore/HISTORY.md`, "Maintainer-confirmed decisions", in the PR that changes the rule:

- PR 7: "2026-12-24 (R-V0PFN, R-QPEP8): the maintainer decided that Update works from the host's real state, so a host
  where nothing answers is asked for its installed version, and a newer one is refused. Remembering the last version
  seen was the alternative the outcome allowed; the plan chose asking, because a stored version would miss an update
  made from another computer. The outcome lets the owner check stay out for an Update of a host where nothing answers.
  Source: triage outcome `update-downgrades-stopped-host.md`, plan `host-updates-land-safely`."
- PR 8: "2026-12-24 (R-39HEM): the maintainer decided that automatic updates leave a host alone after a failed Uninstall
  until the user starts something there. Keeping that only in memory, so that a restart forgets it, was the plan's
  choice between the two the outcome allows. Source: triage outcome `automatic-update-reverses-failed-uninstall.md`,
  plan `host-updates-land-safely`."

The executor gets the IDs of the two new rules from `scripts/spec-for new-id`.

### Concerns

- R-3BX7G, supervisor wire: no. No message, field or hello changes. The plan reads the build version the hello already
  carries.
- R-6D400, terminal and agent host wire: no. Neither is touched.
- R-RDJKN, release site and web: no. The same files are fetched from the same place, only earlier in the run.
- R-ZM4W8, persisted state: no. Nothing new is stored and no default changes.
- R-QMPWJ, running sessions: no. The service steps stay the same. Refusals and failures only stop a run earlier or
  report it differently.
- R-C5698, installer and updater layout: no. PR 9 changes only instructions. A path trigger may still fire on
  `docs/install_uninstall.md`.
- Does an older or newer component see something else? Yes, in one respect. Helms start to read what other releases
  print for `farhelm --version`. The output doesn't change, but its format becomes a promise, stated in
  `crates/farhelm/CONTRACT.md`. No path trigger could catch this.
- Does something else survive a restart? No. The skip after a failed Uninstall is deliberately in memory only, and
  R-39HEM will say so.
- Does the layout of the installer, updater, Mac bundle or release site change? No.
- Does the CLI surface for agents, or what an agent sees in its terminal, change? No. The attach step's error also
  reaches agents that launch environments, and it gains no connection details.
- Is there a new outbound connection, credential flow, trust decision or destructive action? No. One read-only command
  runs over the existing setup connection. The sign-in keeps its flow and moves after the download. PR 4 keeps the
  masking of proxy secrets.
- Is there a new branch per harness or provider outside the named places? No. The payload source answers for itself, and
  the Tensorlake path uses the same helper.

## Release note

No release note needed.
