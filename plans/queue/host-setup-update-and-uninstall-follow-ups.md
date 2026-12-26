# Host setup, update, uninstall and logout-warning follow-ups

This is a goal file for one unattended run. It is addressed to the executing agent, which has none of the planning
conversation. Everything it needs is here or in a file named here. The module spec tree stays authoritative over this
plan; the plan changes a rule only through the edits listed under `## Spec compliance`.

## The goal

Seven follow-ups from two landed plans (`warn-sessions-end-at-logout` and `host-updates-land-safely`), built as one
linear stack of six PRs. When it is done:

1. Setting up or updating a host that finishes with a warning leaves a plain-language warning on that host until it is
   fixed, the host's new identity is adopted, or the user dismisses it. It survives closing the host row and restarting
   Farhelm.
2. A confirmed "sessions here may end at logout" warning on a container host survives a check that can't read the
   setting, and **Keep sessions running** acts only on the machine and account whose warning was shown.
3. Setup, like Update, refuses to put an older Farhelm on a stopped host that has a newer one.
4. Every Mac refusal that tells the user to remove Farhelm by hand includes the step of restarting the Mac.
5. Adopt ends the automatic-update pause that a failed uninstall left behind.
6. A user-started Update that discovers a changed machine makes **Adopt** appear, and a user-started Update or Setup
   that discovers another owner makes **Take over** appear, without waiting for a Retry.
7. An uninstall that fails, or whose outcome is unknown, while Hosts is closed is visible outside Hosts.

### Acceptance criteria

- Each numbered result holds, with the behavior the PR sections below describe and the tests they list.
- Every edit under `### Must change` is made, in the PR it is assigned to, and nothing under `### Must honor` is broken.
- The seven covered `TODO.md` entries and the three review queue items (each with its index line) are gone.
- Automatic-update logging behaves exactly as it did before the plan (see "Maintainer decisions").

### Done criterion

Every PR of the stack exists as an open draft and has passed its review gate, and the latest `## Decisions` entry in
this file, if there is one, is satisfied. Open, not merged: the landing monitor merges. Delivering the report is your
closing step (`plans/.agents/executing.md`, "Executing one plan", step 11), not part of the goal.

## Requirement sources

Three kinds of requirement are kept apart here, so that a reviewer can challenge the planner's reading instead of only
checking compliance with it. When they disagree, a `## Decisions` entry wins, then the maintainer's decisions, then the
TODO text and the repository's rules. The planner's choices come last.

### The covered TODO entries, verbatim

From `TODO.md`, "Plan follow-ups". The number is this file's own shorthand for the item.

**Item 1**

> - **Keep host setup and automatic Update warnings visible after the host row closes.** Any host setup or automatic
>   Update that finishes with a warning — not only a refused logout-survival check — should leave a persistent,
>   plain-language warning indicator on the closed host row, flag the host for attention when Hosts is closed, survive
>   restarting Farhelm until fixed or dismissed (without nagging on every later Update once dismissed, while remaining
>   inspectable in Hosts), and show the administrator's command when the row is opened. Also stop repeating the same
>   setup-warning paragraph twice inside an opened host row. Addresses
>   `review_feedback_queue/host-setup-warning-hidden-after-success.md`. From plan `warn-sessions-end-at-logout`.

**Item 2**

> - **Preserve confirmed container-host logout warnings across unreadable checks and bind "Keep sessions running" to the
>   shown machine and account.** Once Farhelm confirms a container host will end sessions at logout, an unreadable
>   follow-up check must not silently clear the warning — especially after a timeout promising the warning disappears
>   only on success — and should tell the user Farhelm could not verify whether the change took effect (while hosts
>   whose setting has never been readable stay quiet). Also bind **Keep sessions running** to the specific machine and
>   user account whose warning was shown so an unused host entry repointed after the probe cache expires refreshes the
>   warning and asks again instead of changing the replacement account silently. From plan
>   `warn-sessions-end-at-logout`.

**Item 3**

> - **Refuse downgrading a stopped host during Setup.** Give both Add host and rerunning a failed setup the same
>   installed-version downgrade check on a stopped host that Update already performs: if a stopped host already has a
>   newer Farhelm installed, change nothing, name both versions, and tell the user to update Farhelm on this computer
>   first. Keep stopped-host owner checks out of Setup, matching Update and `R-QPEP8` (which already accepts that gap).
>   Closes `review_feedback_queue/setup-rerun-downgrades-silent-host.md`. From plan `host-updates-land-safely`.

**Item 4**

> - **Add the Mac restart step to both manual-removal error messages.** Update both Mac manual-removal refusals—when an
>   installation is too old to update and when the command-line uninstaller cannot safely lock Farhelm's files—to
>   explain that Farhelm's background service keeps running after you quit the app and tell Mac users to restart their
>   Mac (with reopening windows turned off, and without reopening Farhelm until removal is finished) before moving the
>   app to the Trash. Share just that short Mac restart sentence between both messages while keeping the rest of each
>   message tailored to its situation (keeping the restart step in the manual-removal fallback of the "too old" message
>   and keeping the wording `scripts/test-install-sh.sh` checks). From plan `host-updates-land-safely`.

**Item 5**

> - **Clear the failed-uninstall automatic-update pause on Adopt.** When you choose Adopt to accept a replacement
>   machine at a host's address, clear any automatic-update pause left behind by a failed uninstall on the previous
>   machine. Keep the pause in place if Farhelm merely discovers the old installation is still running. From plan
>   `host-updates-land-safely`.

**Item 6**

> - **Refresh host connection state immediately when Update discovers an identity change.** When a user-started Update
>   refuses because the host's machine identity changed, immediately refresh Farhelm's host connection state so Adopt
>   appears in the host's menu right away instead of waiting for the next background probe or Retry. Consider doing the
>   same immediate refresh when a user-started Update or Setup discovers another Farhelm owns the host and advises Take
>   over. Apply only to user-started runs so background automatic updates do not disturb a working connection, and keep
>   Adopt confirming the replacement identity through the host connection itself. From plan `host-updates-land-safely`.

**Item 7**

> - **Surface failed host uninstalls outside the Hosts panel.** When an uninstall that already started fails while Hosts
>   is closed, show a visible warning or notice leading back to that host's row instead of letting "Uninstalling" vanish
>   silently from the sidebar. Decide at the same time what an uninstall whose outcome is unknown should show. Closes
>   `review_feedback_queue/failed-uninstall-reported-only-in-hosts.md`. From plan `host-updates-land-safely`.

### Maintainer decisions

These are settled. Do not reverse them, silently or otherwise.

- **Item 1 stays in this plan, as its last PR.** It is larger than the other six and could have been its own plan. The
  maintainer chose to keep the host-warning work together.
- **Automatic-update logs keep ordinary error text from SSH and the host.** A related follow-up would have stripped it.
  The maintainer decided against that, in line with `R-BN9KY`, and the entry leaves `TODO.md` with the planning PR. So
  do not redact, reclassify or rename anything in what an automatic update logs, leave
  `automatic_setup_logs_escaped_stderr_before_any_question` as it is, and do not edit `R-BN9KY`, `R-ZXJSR` or `R-9AFPY`.
- **Spec updates that follow from this plan are authorized.** That covers every edit under `### Must change`. It does
  not cover a rule change this file doesn't list.
- **No-workhorse mode**, and **Opus at high effort** for the review gate (see "How to run this").
- **No release note** for this plan.

### Binding repository constraints

- The spec rules under `### Must honor`, and the module contracts `scripts/spec-for` routes for the paths you change.
- `AGENTS.md`: "Code rules", "Conventional Commits", "Changelog fragments", "TODO.md and FLAKES.md", "Tests and
  validation", "Frozen material" and "The live install is off-limits". Follow them as they read when you run; this file
  deliberately doesn't restate them.
- `plans/AGENTS.md` and `plans/.agents/executing.md` for how a plan is set up, blocked, delivered and closed.
- `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Planner-proposed choices

The planner chose these within the TODO text, and they were reviewed with the plan. They are the plan's intended
behavior, so build them. They are listed apart because they are the planner's reading rather than the maintainer's
words.

1. **Finished with a warning (item 1).** The host stays flagged on its rail avatar, in the attention list and on its
   closed row until a clean setup or Update, Adopt, or **Dismiss**. Opening Hosts does not clear it, because the TODO
   says "until fixed or dismissed". The attention row's **Details** and the closed row's indicator show the warning, the
   administrator's command and **Dismiss** even with the details switch off. After **Dismiss** it can still be read
   under details. One consequence is intended: the attention list already puts problems ahead of optional updates, so a
   host with a standing warning has no Update button there, and isn't in that list's **Update all** or **Always
   update**, until the warning is dismissed or fixed. Update in Hosts still works.
2. **Failed uninstall (item 7).** It reuses the avatar mark and the attention list's problem row, worded **Uninstall
   failed**, and clears when Hosts opens. One whose outcome is unknown does the same, worded **Uninstall status
   unknown**. An uninstall refused before it starts raises no mark and keeps its present dialog or notice.
3. **Take over (item 6).** A user-started Update or Setup that finds another Farhelm managing a listed host refreshes
   the connection too, so **Take over** appears without a Retry, as **Adopt** does. If Hosts already offers either one,
   nothing is refreshed. A host waiting for sign-in keeps waiting, so there the button appears only after **Sign in**.
4. **Warning words.** A host that finished with a warning reads **Set up with a warning** or **Updated with a warning**,
   not **Setup or update needs attention**, which stays for failures and unknown outcomes.
5. **When a dismissed warning returns.** Only when a later run's warnings differ from the dismissed ones. A Farhelm
   release that rewords a warning therefore shows it once more. Matching by step alone would avoid that, but could hide
   a changed administrator's command.
6. **Adopt and the failed-uninstall mark.** Adopt also clears an **Uninstall failed** mark while that uninstall is still
   the host's latest run. An **Uninstall status unknown** mark, or one whose run another run has replaced, stays until
   Hosts opens.
7. **The kept logout warning (item 2).** It lasts while Farhelm runs. If Farhelm restarts and the first check can't read
   the setting, no warning shows. That weakens nothing: today no unreadable check keeps the warning at all, and the TODO
   asks for restart survival only for item 1.
8. **Keep sessions running (item 2)** acts only on the machine and account whose warning was shown. This tightens a
   trust check.
9. **Mac restart step (item 4).** It goes in all four refusals that tell Mac users to remove Farhelm by hand. The TODO
   counts two, but the uninstaller has a second message for files it can't lock, and the installer has one more. The
   report of an uninstall that failed partway isn't a refusal and doesn't get the step.
10. **The downgrade check (item 3)** covers setup of SSH hosts, container hosts included, and not of sandboxes, which
    are created for Farhelm.

No mockup was made. There is no new dialog or panel: one indicator, one block with a button on an existing row, one line
in an existing warning, and new words on an existing mark and list row.

## Implementation outline

Six PRs, smallest first. Items 2 to 7 are small extensions of code that is already there. Item 1 is medium: a database
column, a Dismiss action, and changes to the host row, attention list and avatar. The size estimates came from reading
the code. They are not measurements and not targets.

| PR | Items | Non-test lines (estimate) | Complexity    |
| -- | ----- | ------------------------- | ------------- |
| 1  | 4     | ~30-60                    | Low           |
| 2  | 3     | ~40-70                    | Low           |
| 3  | 5, 6  | ~80-140                   | Low to medium |
| 4  | 2     | ~170-280                  | Medium        |
| 5  | 7     | ~130-210                  | Medium        |
| 6  | 1     | ~430-640                  | Medium        |

What the work reuses, so that you build on it and not beside it:

- `silent_downgrade_refusal` and `downgrade_refusal` in the helm's provisioning service, for item 3.
- `ConnectionManager::retry_for_provisioning(host, false)`, which already keeps sign-in questions and waits, for item 6.
- The existing per-host `CachedProbe`, for item 2. It gets a field, not a second map to keep in step.
- `HostWarning`, the rail mark, the attention list's problem row and `host_status`, for item 7.
- The way `HostView.credential_warning` is read directly by the rail, the attention list and Hosts, and the existing
  single-row reveal (`Runs::failure_target`), for item 1.

The only new persistent state is one nullable column. Two alternatives were ruled out for good reasons and shouldn't
come back: a stored fingerprint of the warnings (comparing the list does the same job), and a hook from
`ConnectionManager` back to `ProvisioningService` for clearing the pause (`adopt_host` is Adopt's only production
caller, and after Adopt the host is `Connecting`, so automatic updates can't start in between).

Function, type and test names here were checked against the tree at planning. If one has moved, find its successor.

### PR 1: `01-mac-manual-removal-restart` (item 4)

- Export one constant, `MAC_MANUAL_REMOVAL_RESTART_STEP`, from `crates/farhelm-supervisor/src/installation`. It says
  that Farhelm's background service keeps running after the app quits, so restart the Mac with "Reopen windows when
  logging back in" turned off, and don't open Farhelm again until removal is finished. `docs/install_uninstall.md`
  already says this and needs no change.
- Use it in every Mac refusal that tells the user to remove Farhelm by hand, before the instruction to remove the app.
  These are the four below. The rest of each message stays specific to its case. The "Uninstall is incomplete" report in
  `crates/farhelm/src/uninstall.rs` also mentions the Trash but stays as it is: by then uninstall has stopped the app's
  supervisor.

  | Message                                                                                            | Case                                        |
  | -------------------------------------------------------------------------------------------------- | ------------------------------------------- |
  | `check_upgrade_floor` in `crates/farhelm-supervisor/src/installation/install.rs` (manual fallback) | too old to update                           |
  | `InstallLockError::Unsupported` in `crates/farhelm/src/uninstall/locks.rs`                         | the installation can't be locked            |
  | `cannot_lock` in `crates/farhelm/src/uninstall.rs`                                                 | one version's program can't be locked       |
  | `unsupported_refusal` in `crates/farhelm-supervisor/src/installation/install.rs`                   | installing on a volume that can't be locked |

- `cannot_lock` can be followed by the note "Open Farhelm to start it again" (`after_stop`), which would contradict
  "don't open Farhelm again". Change the note to: "Uninstall had already stopped the desktop app's supervisor. If you
  keep Farhelm, open it to start the supervisor again." `R-TN1R7` stays true. Update
  `a_refusal_keeps_its_causes_and_one_period_before_the_note`, which pins both texts.
- Keep exit status 76, `farhelm uninstall` as the first remedy, and the words "uninstall is unavailable", which
  `scripts/test-install-sh.sh` checks. No layout or lock change.
- **Specs:** the new rule in `CONTRACT/install-local.md`.
- **Tests:** one per message, requiring the step before the removal instruction.

### PR 2: `02-setup-downgrade-refusal` (item 3)

- Call the existing `silent_downgrade_refusal` where nothing answers: in `probe_owned` once the plan gives the
  destination path, and in `revalidate`'s Add branch after the unchanged-reach check.
- Have `downgrade_refusal` name the action, so Setup's refusal doesn't say "Update". It names both versions and says to
  update Farhelm on this computer first. Existing Update tests keep their meaning. Update the docs of both functions,
  which describe Update only.
- Add no owner check for stopped hosts (`R-QPEP8`). Development helms refuse no Setup (`R-HQCDG`), as `build_is_newer`
  already ensures. Tensorlake setup is unchanged.
- Delete `review_feedback_queue/setup-rerun-downgrades-silent-host.md` and its line in `review_feedback_queue/INDEX.md`.
- **Specs:** `R-V0PFN`, `R-QPEP8` (cross-reference), `R-HQCDG`, `R-HZP4G`, `R-1ABB0`.
- **Tests:**
  - Add host and a setup rerun each refuse a stopped host with a newer build, naming both versions and changing nothing,
    both at planning and at confirmation.
  - A running newer supervisor is still used as it is. A missing or unreadable installed version doesn't block Setup. A
    development helm sets up a stopped host that has a release installed.

### PR 3: `03-adopt-pause-and-update-refresh` (items 5 and 6)

**Clear the pause on Adopt**

- Add `ProvisioningService::clear_failed_uninstall_on_adopt(host)`. It removes the retained run only when that run is a
  failed Uninstall, then bumps the event feed.
- Call it from `adopt_host` in `crates/farhelm-helm/src/hosts.rs`, right after `manager.adopt` succeeds. The router
  already owns that work, so a dropped request can't stop between the two.
- Discovery of a running installation, a connection retry and a host edit keep the pause.

**Refresh the connection**

- Pass an explicit `automatic` flag through `plan_update_guarded` and `plan_update_owned`. Don't infer it from
  `interactive.is_none()`: automatic planning after a sign-in also passes `None`. `revalidate` already has the flag.
- When a user-started action's own check of the host finds the change, call
  `manager.retry_for_provisioning(host, false)`:
  - changed identity: Update planning and Update confirmation;
  - another owner: Update planning, Update confirmation, Setup confirmation, and `probe_owned` for a listed host.
- A refusal read from the connection's present state (`untrusted_update_refusal`, `known_owner_refusal`,
  `require_update_trusted`) refreshes nothing. Hosts already offers **Adopt** or **Take over** then, and a new
  connection attempt would withdraw the offer while it dials. The state can also change while the check runs, so read it
  again right before refreshing, and skip the refresh if it already shows that changed identity or other owner.
- An add has no listed host to refresh before its setup is confirmed. After that it counts as user-started, an agent's
  add included, because the user confirmed it (`R-K4QZE`). So `from_agent` needs no handling here.
- A failed refresh never replaces the refusal, and planning doesn't wait for the new connection attempt, so replies stay
  within their bound (`R-MBSGY`). Never write `HostState` from a probe. Adopt and Take over still confirm through the
  host connection.
- Planning carries on after its timeout reply, so a late refusal can still refresh the connection. In Update's timeout
  reply (`crates/farhelm-helm/src/provisioning/http.rs`), change "nothing was changed" to "nothing was changed on the
  host".
- Before wiring this in, check that `retry_for_provisioning` takes no lock its new callers already hold.
- **Specs:** `R-39HEM`, `R-NQMYN` (the pause), `R-NEN0F`, `R-QPEP8` (Take over), `R-FPR86`, `R-MBSGY`, and the new
  refresh rule in `crates/farhelm-helm/src/provisioning/CONTRACT.md`.
- **Tests:**
  - Adopt ends the pause and the host becomes eligible again; discovery, retry and edit don't. Adopt leaves a failed
    setup or Update run alone.
  - Each user-started discovery above refreshes once. Automatic planning, both first and after sign-in, never does.
  - A refusal for an identity change or owner that Hosts already shows refreshes nothing, and Adopt still works right
    after it.
  - An identity change or owner that the connection learns while the user's own check is still running refreshes
    nothing, and the offer stays.
  - An open sign-in question and a saved sign-in wait both survive a refresh. A retired host is revived.

### PR 4: `04-container-lingering-recheck-and-binding` (item 2)

**Keep a confirmed warning**

- Add `confirmed_lingering_off: Option<(PodmanPlaceIdentity, String)>` to the existing `CachedProbe` in
  `crates/farhelm-helm/src/environment/podman_probe.rs`; no second map.
- On refresh, carry it forward when the route matches and the new result is a failed check, a check that could not read
  the machine and account (`ReadyPlace.identity` is an `Err`), or the same machine and account with an unreadable
  setting. A new "off" replaces it. "On", or another machine or account, clears it. `invalidate_check` already drops the
  whole entry, which covers retarget and Adopt.
- When it is carried forward onto a usable host with an unreadable setting, keep the warning, button and administrator's
  command, and set `lingering_unverified` on `ContainerCheckView`. The UI then says Farhelm couldn't check whether the
  setting changed. An unusable host still shows only its reason. A host not confirmed off since Farhelm started stays
  quiet.
- The timeout reply of `enable_lingering` in `crates/farhelm-helm/src/hosts.rs` promises "If it does, this warning will
  disappear." Change it to "If the next check confirms it, this warning will disappear."

**Bind the button to what was shown**

- `PodmanPlaces` holds one random 32-byte key. `lingering_target` is a keyed SHA-256 of host id, machine id and uid,
  sent with the warning. Raw machine ids and uids never leave the helm.
- `POST /api/hosts/{id}/enable-lingering` takes a strict body, `EnableLingeringRequest { target }`. After the fresh
  check, compare the target. On a mismatch run nothing, and say that the host now reaches a different machine or account
  and to review the refreshed status, which that check has already published.
- The existing identity guard on the remote command stays. It is what refuses when the host was repointed while its
  cached check was still fresh (up to `FRESH_FOR`), because the target then still matches. In that case finish a new
  check before replying, instead of starting one after the reply. If it finds another machine or account, give the same
  mismatch answer as above. Otherwise keep the guard's own refusal. So the check that the press itself causes never
  counts as the later check that removes the answer.
- Draw the mismatch answer even when the fresh check gives no warning. If the replacement account already lingers, the
  warning, the button and the refusal would otherwise all disappear together, as if the press had worked: today
  `warning()` draws nothing without a command, and `settle_refusals` forgets the refusal. Have `settle_refusals` keep it
  until a later check of that host finishes. Settings → Containers and the launcher both show it, without the button
  when there is no warning.
- `crates/gui/farhelm-gui/src/settings/containers/lingering.rs` sends the target it drew (`R-G9KB0`). Settings →
  Containers and the launcher share this control, so both change together.
- **Specs:** `R-8A4M7`, `R-MXNY1`, `R-PD32Z`, `R-A7P8K`, and the new binding rule in
  `crates/farhelm-helm/src/environment/CONTRACT.md`.
- **Tests:**
  - A timed-out change followed by an unreadable check keeps the warning as unverified; a later "on" clears it. The same
    holds with a failed check, or an unreadable machine and account, in between.
  - A new `PodmanPlaces` with an unreadable setting shows no warning (the accepted gap).
  - A repointed, unused host whose cache expired refuses, runs no `enable-linger`, and publishes the new check. When the
    new account already lingers, both surfaces still show the mismatch message.
  - The same repoint while the cached check is still fresh: nothing runs, the reply is the mismatch answer, and both
    surfaces still show it when the new account already lingers. Update `a_press_changes_nothing_on_another_machine`,
    which pins the guard's text for this case.
  - An unknown body field is refused. The view never contains the machine id or uid.
  - `the_measured_configuration_size_covers_the_real_snapshot` still passes with the new fields.

### PR 5: `05-surface-failed-uninstalls-outside-hosts` (item 7)

- Extend `HostWarning` in `crates/gui/farhelm-gui/src/hosts/status.rs` to uninstalls, keeping failed and unknown apart
  so each has its own words. The rail, avatar hover and attention list read them through `host_status`, as they do setup
  and Update warnings.
- When several apply to one host, the words come in this order: uninstall failed, uninstall status unknown, setup or
  Update failed.
- Give a failed or uncertain uninstall its own `CueReason`, apart from a setup or Update failure, so that one of them
  already showing doesn't silence the other's arrival cue (`R-GE1TY`).
- Clear both uninstall marks when Hosts opens or the host leaves the list. Also clear a failed mark when the retained
  failed run goes away with no other run in its place while the host is still listed, which is what Adopt causes. A
  retry, or a setup or Update that replaces the run, doesn't clear it (`R-6V03Q`). The helm keeps one run per host, so a
  mark that simply followed the retained run would be cleared by any new run.
- A required Update for a protocol mismatch still outranks these rows, which keep their amber edge and accessible
  status.
- A failed run raises the mark and posts no notice. An uninstall refused before it starts, or whose reply can't be used,
  raises no mark and keeps today's dialog or notice. If its run started after all, that run's result marks the avatar.
- `hosts/status.rs` says twice, in its module docs and in a later comment, that uninstall never warns. Correct both.

**Teardown order in `forget_deleted_host_locked`**

- Today the run is dropped before the host is. A successful uninstall can then look like a running one that vanished
  while the host is still listed, which this PR would report as **Uninstall status unknown**.
- New order: for `RunTask::Abort`, abort and await the task; stop the actor; drop the run and other memory; bump the
  feed if a run was removed, because `forget_host_memory` doesn't. Everything after that stays as it is.
- This leaves one narrow case: a push that reads the host list before the actor stops and the progress after the run is
  dropped. The mark then shows until the next push, which removes the host and its mark. Closing that gap would need a
  larger change to how collections are pushed, so accept it and say so in a comment.
- Delete `review_feedback_queue/failed-uninstall-reported-only-in-hosts.md` and its line in
  `review_feedback_queue/INDEX.md`.
- **Specs:** the uninstall parts of `R-6V03Q`, `R-13RXQ`, `R-JPHQX`, `R-2CZJV`, `R-X9NQB`, `R-XJVWX`, `R-1AZV3` and
  `R-1WSEW`; and `R-FVDZW`.
- **Tests:**
  - Failed, vanished and replaced uninstalls each raise the right words while Hosts is closed and nothing while it is
    open. This replaces the half of `a_run_that_ends_unseen_is_uncertain_and_uninstall_never_warns` that pins silence.
    Rename the test and update `R-6V03Q`'s citation of it.
  - Adopt from the avatar menu clears a failed mark. A retry doesn't, and neither does a setup or Update started after
    the failed uninstall.
  - An uninstall failure on a host already marked for a failed Update cues once.
  - The helm stops the actor before it drops the run, on both the detach and abort paths, and the progress removal is
    pushed.

### PR 6: `06-persist-host-setup-and-update-warnings` (item 1)

**Storage**

- Append a nullable column, `hosts.provisioning_warning_json`, in the next helm schema version (118 if the stack's base
  is at 117, as `main` was at planning) without rebuilding `hosts`, with
  `CHECK (provisioning_warning_json IS NULL OR json_valid(provisioning_warning_json))`.
- It holds `{ operation, warnings: Vec<String>, dismissed: bool }`. There is no signature and no step id: comparing the
  warning list does the same job. That works because these texts are fixed wording plus an account name or exit status,
  and never quote SSH output.
- A stored value that can't be read lists as no warning, so one bad row can't break the host list.
- Export resets the column to NULL and import writes NULL. Adopt clears it inside its existing FULL-sync transaction.
  Editing the host's connection settings keeps it. Other writes use NORMAL sync.

**When it changes**

- Only the end of a setup or Update that ran its steps writes it: `execute_actions`, and the Tensorlake prepared-install
  path in `crates/farhelm-helm/src/provisioning/tensorlake_add.rs`, which completes its run itself and can only clear
  it. The write comes just before the run is published as finished, so the host list already carries the warning when
  the run completes.
- `execute_actions` also runs Uninstall plans; those write nothing. A host whose row is already gone is nothing to do.
- With warnings: store them. Keep `dismissed` only if the list equals the stored one.
- Without warnings: clear it. A setup that found a running supervisor and used it as it is ran no steps, so it changes
  nothing. A failed run changes nothing.
- If the write fails, log it and let the run complete. The step's own text still shows the warning until Farhelm
  restarts.

**Dismiss**

- `POST /api/hosts/{id}/dismiss-warning` carries the warning list that was on screen, unescaped, since the helm compares
  it with the stored one. The store marks it dismissed only if the list still matches, then bumps the event feed
  (`R-3FF5Q`). So a click can't dismiss a warning nobody has seen; a mismatch is refused and the row shows the new one.
- `Work::DismissHostWarning` gets its own `OpKey`, uses the unordered lane, and returns false from `creates_a_session`
  and `changes_host_registry`. It doesn't block launches, imports, host edits or the host menu.
- If it fails, the warning stays undismissed and the host row shows the error (`R-0GZCQ`). If Hosts closed first, the
  `R-1AZV3` notice covers it. For that, the host row and `About::has_message` in `hosts/status.rs` must also read the
  failure recorded under Dismiss's own key; otherwise the notice is withdrawn as soon as it is posted.

**Display**

- Read `HostView.provisioning_warning` directly, as `credential_warning` is read. Don't copy it into `hosts/status.rs`,
  where opening Hosts clears things.
- Closed row: an amber indicator with the plain words. Pressing it uses the existing single-row reveal
  (`Runs::failure_target`), as does the attention row's **Details**. Extend the reveal to accept a host with an
  undismissed warning. For that host it ends when the warning is fixed, adopted or dismissed, when the host leaves, or
  when Hosts closes, not on `Connected` or a new incarnation. As it stands the reveal drops its target as soon as a host
  is `Connected`, which a host that finished with a warning normally is. Its rule for connection failures stays as it
  is.
- Open row: the warning, the administrator's command and **Dismiss**, shown once. `run_section` leaves out a completed
  run's message, and leaves out a step's text when the stored warning already shows it. Failed and running runs are
  unchanged.
- A dismissed warning is shown quietly, under details only.
- The avatar shows an undismissed warning whether or not Hosts is open. The attention list, which is absent while Hosts
  is open (`R-6SPBZ`), shows it again once Hosts closes. In both it ranks below any failure from PR 5.
- It has its own `CueReason`, so a later failure on that host still cues (`R-GE1TY`). Warnings already present in the
  first snapshot don't replay the arrival cue (`R-H9CKS`).
- Escape all of it as host text, accessible names and hover help included (`R-07RYQ`).
- **Specs:** `R-QS055`, the new persisted-warning rule, `R-NQMYN` (the warning), `R-7RRYK`, `R-NBDPZ`, `R-QSNZS`,
  `R-Y6P3D`, `R-M8TK3`, `R-RY5HT`, the persisted parts of the `CONTRACT/hosts-ui.md` rules listed under PR 5 and of
  `R-1WSEW`, `R-WK3VG`, `R-YDKKK`, `R-YQD2C`, and the new column rule.
- **Tests:**
  - Store: the migration keeps existing rows and their dependents; an unreadable value lists as absent; Adopt clears it;
    a crafted bundle can't bring one in. `every_table_and_column_is_classified` and
    `every_carried_column_is_written_by_an_import` account for the column.
  - Runs: a warning survives a restart; the same warning stays dismissed after a later Update; a changed one returns; a
    clean run clears it, the Tensorlake prepared install included; use-as-is, failed and Uninstall runs leave it alone.
  - Dismiss: a stale list is refused; a failure keeps the warning and shows the error; a failure after Hosts closed
    keeps its notice until the message goes; other host actions stay available.
  - GUI: the warning appears once, both before and after a restart; indicator and **Details** reveal it on a connected
    host with details off, and keep it across a reconnect; opening Hosts doesn't clear it, and the attention list stays
    absent while Hosts is open; a required Update still outranks it; a later Update failure still cues;
    direction-changing characters are escaped.
  - Check `adopts_help_says_what_adopting_resets_on_this_kind_of_host` and
    `the_measured_configuration_size_covers_the_real_snapshot`.
- Delete `review_feedback_queue/host-setup-warning-hidden-after-success.md` and its line in
  `review_feedback_queue/INDEX.md`.
- **This is the stack's last code PR, so it removes all seven covered entries from `TODO.md`** (items 1 to 7 above). If
  the stack ends up shaped differently, whichever PR is last does it.

## How to run this

### The checkout

The goal runs in the checkout the executing session runs in, which has to be a checkout of the GitHub repository
`scode/farhelm`: any of its remotes pointing at that repository counts, over SSH or HTTPS. The checkout is the nearest
Git worktree or jj workspace containing your working directory (a `.git` file counts as well as a `.git` directory).
Never try an enclosing one after the nearest one fails.

Confirm this first, before anything else. If the nearest checkout is not that repository, stop before the resume
protocol, write nothing (the log included, since a log made from the wrong place would make the next run resume from
it), and report that the goal has to be started from a checkout of the project.

Every project path in this file is relative to that checkout's root. Read the state of `main` and of the stack when you
start; nothing here about the tree at planning time is a fact you can rely on.

### Resume protocol and working log

The working log is the plan's record, `plan/host-setup-update-and-uninstall-follow-ups`. Once you hold the claim, run
`cargo xtask records path plan/host-setup-update-and-uninstall-follow-ups` from the checkout root. It prints the
record's directory, and `log.md` in it is the log. `plans/.agents/outside-files.md` says how records are written and
when they are pushed. Never keep a log beside the checkout.

Invoke the `agent-resumeable` skill with that `log.md` path. If the log exists, read all of it and resume where the last
session stopped, checking it against what is real (the version-control state and the plan's open PRs) instead of
starting over. If it doesn't exist, this is a fresh start. `plans/.agents/executing.md`, "Executing one plan", steps 5
to 7, says what else a resume does.

Log major design decisions as they happen, each with a scannable `DECISION` label and the alternatives you considered,
above all the ones that could reasonably have gone another way. The maintainer will ask for them later. A decision that
isn't logged is a hidden one.

### Execution mode: no-workhorse

- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Do not invoke, load or follow `scode-galaxy-brain` or `scode-model-routing` at any point. The maintainer chose this
  mode explicitly, so if galaxy-brain is already active, this is the instruction to stop it.
- Sub-agents at your own model and effort are fine, and worth considering when they would finish the work sooner without
  costing quality. That is your call. Concurrent agents that might conflict can run in separate worktrees or jj
  workspaces whose results you merge back. You own the stack and every PR.
- The scope reassessment review runs at your own model and effort. The review gate runs at the model and effort demanded
  below. When a sub-agent's model isn't available natively, launch it through `scode-harness-shellout`.

These sub-agents are required by `plans/AGENTS.md`, "Sub-agents this file requires". They are exempt from the delegation
limits above and are never routed through galaxy-brain:

- the resume check (step 7 of `plans/.agents/executing.md`, "Executing one plan");
- the cold read of a Blocked question (step 10) and of the report (step 11);
- the spec-compliance review, one reviewer per shard (steps 8 and 11);
- the final user-facing text review, once, at step 11. This stack changes in-app wording, so it will apply. Its model is
  the one `.agents/user-facing-text-review.md` fixes, never a substitute.

### Resource watchdog

Mandatory. An unattended run that fills the disk or gets OOM-killed ends mid-implementation with no signal. Start the
watchdog right after the resume protocol and before the first delegation, and keep it running until the plan closes. Do
not write one of your own: use the `scripts/watchdog` script bundled with the `scode-build-goal` skill. Resolve its real
path at run time from where your harness has that skill installed, with symlinks resolved. Its module docs describe each
subcommand.

**What it watches.**

- The status file is `farhelm-plan-host-setup-update-and-uninstall-follow-ups-watchdog.json` in the parent directory of
  the executing checkout, derived as `plans/.agents/outside-files.md`, "Files outside the repository", says. Never put
  it in the record's directory.
- Pass each of these to `sample` as `--path`: the checkout root, the home directory, the system temp directory, the
  directory holding the status file, your own scratch directory, and any worktree or build directory you later create on
  another filesystem (restart the sampler with it added).
- The interval is 60 seconds, with the script's default alert levels.

**Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool, and
`watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
Every line either prints is a notification, and a quiet sample prints nothing. The observer reports `STALE` once the
status file is two sample intervals old, which catches a sampler that hangs without exiting. Keep the two in step:
whenever either is re-armed or restarted, stop the other and arm both again, observer first, then run `check`. An expiry
notice is routine. A monitor exit is a monitoring failure.

**Codex.** Arm the observer, `watchdog observe --status <file> --exit-on-event`, and then the sampler, with the same
arguments as in Claude Code, as two separate runs through the `skillette-codex-wake-on-exit` mechanism (load the
`skillette` skill and follow that entry). Then run `check` and keep working. The observer goes first because it relays
only events recorded after it started. The sampler never exits on purpose, so its run wakes you only if it dies. The
observer exits with status 10, printing the event, on the first event recorded after it started or on a heartbeat going
stale (one already stale when it starts doesn't count). On that callback, acknowledge it and arm a fresh observer. After
a `STALE`, also stop the hung sampler with `wake-on-exit stop`, act on any alert in that run's `stdout.log`, and arm a
new one. Then run `check` and act on it. Stop your own runs only through their handles. The wake-up arrives when the
current turn ends, and only in an interactive session with a connected client; a `codex exec` session uses the fallback.

**Fallback.** When the harness has neither mechanism, or the mechanism fails verification, say so in the log, run the
sampler as a plain background process, and rely on `check` before launches and at boundaries. Do not poll the status
file on a timer, do not lengthen the interval to save turns, and do not count a process-exit notification as delivering
alerts from a sampler that is still running. Without `deno` there is no watchdog at all, which counts as a dead monitor:
launches pause until it is installed.

**Verification.** In each session, before starting the real monitors, prove the mechanism on new throwaway status files
in your scratch directory with `--interval 5`, run the same way as the real ones:

- a sampler run with `--synthetic-alert` delivers an `ALERT`;
- a sampler killed through the `pid` in its status file is reported as an exit;
- a sampler run with `--stall-after 2`, watched by its own observer armed first, produces `STALE` within two sample
  intervals of the sample it missed.

In Codex these callbacks also arrive at turn ends. Stop the throwaway runs afterwards.

**Acting on it.**

- A shortage (an `ALERT` or `WORSE` line, or `check` reporting a resource short) is an instruction to act. Stop
  launching new delegates, remove gated worktrees and build caches this run owns, wait for or kill the delegate most
  likely responsible, and resume launches only once `check` passes again. When nothing this run owns can free enough,
  log the shortage as a blocker and keep launches paused. `plans/.agents/executing.md` says what to do about a disk
  alert that can't be cleared.
- A monitoring failure (a `STALE` or `ERROR` line, a monitor exit, or `check` failing on heartbeat age or an unreadable
  source) pauses new launches until monitoring is restored and `check` passes. Restart a dead or hung sampler, after
  stopping a hung one (its Monitor, its wake-on-exit run, or the `pid` in the status file), so that two never write the
  same status file. A sampler that dies again before writing a sample, or a source still unreadable after a restart, is
  logged as a blocker and not retried before the next natural boundary; launches stay paused.
- A `RECOVERED` or `FRESH` line needs nothing beyond a `check`.
- Run `watchdog check --status <file>` before every new workload launch and at natural boundaries: a delegate returning,
  a PR finished, a handoff.

**Lifecycle.** Record the monitor handles, the status and watched paths, and the delivery mechanism in the log, and
carry the watchdog's state in every handoff note. When the status file's heartbeat is still fresh at the start of a
session, an earlier session's monitors are still running: stop them through the handles the log records where that
works, and otherwise kill the `pid` the status file names, before starting your own. Ignore callbacks from runs this
session didn't arm. A resumed session runs `check` before its first launch, because the sampler doesn't repeat an alert
it already delivered. Stop the monitors you own (`TaskStop`, or `wake-on-exit stop`) when the plan closes.

### PR discipline

- Build one linear stack of reviewable PRs with the `jjstack` skill, on the base `plans/.agents/executing.md`,
  "Executing one plan", step 6, sets up. That is `main@origin`, or this plan's own open PRs on a resume, never another
  plan's PRs. This plan depends on no other plan.
- Bookmarks are `plan/host-setup-update-and-uninstall-follow-ups/<nn>-<short-name>`, with the names in the PR headings
  above.
- PRs stay drafts. Never mark one ready and never merge one.
- Stay on the step-6 base. Do not rebase onto `main@origin` between PRs or before delivery, even when `main` moves. The
  landing monitor does that one rebase.
- When a PR of this plan needs correcting, restructure that PR instead of stacking a correction on top. That includes
  ones an earlier run built. Code added in one PR and deleted in a later one means the stack is shaped wrong.
- Never edit `plans/`. The plan's state moves only through the queue script.
- Never edit pages under `website/src/content/docs/` or anything under `scripts/docs-shots/`. This plan doesn't change
  the public custom-agent contract, so the one exception, `custom-agent-contract.md`, doesn't arise. The Hosts, session
  list, container, settings and uninstall pages may go slightly stale. Where a docs writer could miss something from the
  diff and `CONTRACT/`, leave a short factual note in `website/docs-notes.d/`.
- Commit messages and PR titles, changelog fragments, and the choice and reporting of validation follow `AGENTS.md`,
  "Conventional Commits", "Changelog fragments" and "Tests and validation", and the files those sections name. Use them
  as they stand when you run, and add no checks of your own invention.
- The PR that fixes a review queue item deletes its file and its line in `review_feedback_queue/INDEX.md`: PR 2, PR 5
  and PR 6, as listed above. If a fix turns out to cover only part of an item, narrow the item instead of deleting it.
  The last code PR removes the covered `TODO.md` entries.

### Review gate

Before finishing any PR, have its changes reviewed by a **single fresh-context agent on `opus` at `high` effort**. This
is an explicit demand for that model and effort, not a unit to choose a model for. It is one agent, not a swarm. Launch
it natively, or through `scode-harness-shellout` when your harness can't reach that model. "Fresh context" means it
starts with none of your conversation, which is what makes it independent of the author.

It runs no skill and has no other context, so the prompt carries this charter in full:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

The prompt also gives the repository root (the root of the checkout you run in, filled in at run time), the commit range
or bookmark to review, the file the findings go to, this goal's acceptance criteria and the PR's section, and whatever
`AGENTS.md`, "Tests and validation", says an independent reviewer of test changes must be given. Address what it finds
before moving on.

On a PR that also gets a spec-compliance review, finish this gate first (`plans/.agents/executing.md`, "Executing one
plan", step 8).

### Scope reassessment

Before implementing a substantial departure from the implementation outline, get a fresh-context review of the
departure, at your own model and effort. Give it the TODO text, the decisions, the outline, the current diff and the
proposed departure: what changed, why it is necessary, and which simpler alternative was ruled out. A new parser,
registry, recovery protocol or compatibility layer can signal such a departure. So can a new mechanism that does the job
of an existing one, or a generalization the outline didn't plan. These are examples, not a blacklist.

Give the reviewer this charter in full:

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

Name that private findings file in the prompt.

- A close reuse-versus-duplication call that planning didn't foresee is a routine fork when every option stays within
  the agreed scope: decide it after the reassessment and log it as a `DECISION`.
- Repeated corrective reviews of the same component also call for reassessing whether it is needed, before another
  repair round.
- Use an existing review or checkpoint when it can answer this question. Don't schedule periodic reviews and don't
  review every helper.
- Give any sub-agent a bounded unit within the outline. An unapproved new mechanism is outside its task: if it discovers
  the need partway, it leaves that part unimplemented and reports the dependency, with checks and incomplete work stated
  honestly.

### When a decision comes up

Nobody is watching this run, so never ask the maintainer anything in conversation. That includes optional questions,
offers of more work, a menu of next steps, a harness question tool, an approval or plan-mode prompt, and a turn that
ends waiting for a confirmation. It holds whatever a loaded skill or the harness suggests. Every fork goes one of two
ways:

- **You decide it.** Routine implementation forks within the agreed scope are yours. Take the option that best fits this
  plan, its `## Decisions` and the specs, log it as a `DECISION` when it is consequential, and carry on. Remove
  machinery the planner invented if it turns out to be unnecessary and the requested behavior and repository rules still
  hold.
- **It is a block.** A material scope expansion, a weakened guarantee, an omitted required behavior, or a rule change
  that needs the maintainer and isn't covered by this file needs the maintainer's answer. A review finding or a log
  entry is not authorization. Record the concrete tradeoff, finish and push the independent work that is consistent, and
  block per `plans/.agents/executing.md`, "Executing one plan", step 10.

Things the maintainer should know, optional extras and possible follow-ups go into the report as statements. Small,
obvious, unambiguous fixes go into the PRs (`plans/AGENTS.md`, "Trivial fixes go in the work, not the report"). If a
later decision reduces the scope, rewrite the active obligations and remove the excluded code and checks.

## Spec compliance

The drafted plan had two rounds of spec-compliance review, and this goal file had one more, whose repairs are included
here. The execution-time review follows `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and
`.agents/spec-compliance-review.md`, "Repeating a review", which alone decides whether a review runs again. A rule
change not listed here that needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer")
is a block. Verified local text and spec corrections do not restart ordinary code review, scope reassessment or
unaffected runtime checks.

### Concern answers

- **Supervisor wire, terminal and agent host wire, release site, running sessions:** no.
- **Persisted state:** yes. `helm.db` gains one nullable column in one schema version (PR 6). No data is lost, and older
  helms already refuse newer schemas. `crates/farhelm-helm/src/store/CONTRACT.md`.
- **Installer and updater layout:** wording only, in four Mac messages. `CONTRACT/install-local.md`.
- **Older or newer components:** only the database. The app and its embedded helm are always the same build.
- **Survives restarts:** yes, setup and Update warnings and their dismissal. The failed-uninstall pause and the kept
  logout warning don't. `CONTRACT/hosts-provisioning.md`, `CONTRACT/environments-containers.md`.
- **CLI taught to agents, and what agents see in a terminal:** no. `farhelm uninstall` and installer refusals gain a
  sentence.
- **Outbound connections:** none new. The refresh dials the same host again over SSH.
- **Trust, credentials, destructive actions:** yes. **Keep sessions running** is bound to the shown machine and account;
  Setup gains a downgrade refusal; Adopt clears more old state and is still confirmed by the host connection.
  `CONTRACT/hosts-connection.md`, `CONTRACT/environments-containers.md`, `CONTRACT/hosts-provisioning.md`.
- **Per-harness or per-provider branches in shared code:** no.
- **Changes that meet the bar for needing the maintainer:** the ones marked **maintainer-confirmed** below, and no
  others. The security-critical ones are `R-MXNY1`, `R-8A4M7` and the new binding rule, which only tighten a check.
  `R-NQMYN` names two more things Adopt clears; its permission and credential resets don't change.

### Must change

Each rule is listed once. "Current" quotes the text being replaced; anything not quoted stays. "New" is the planned
text. New rules get their IDs during execution. No ID is retired. Rules touched by both PR 5 and PR 6 are shown in their
final form; PR 5 leaves out the parts about persisted warnings, and PR 6 adds them.

The marks:

- **Maintainer-confirmed**: the change is one that needs the maintainer, and the maintainer's authorization of this
  plan's spec updates covers it. The authorization was for the updates as a set, not a sign-off on each sentence.
- **Routine**: it follows directly from the TODO text and the settled behavior.

Some of these rules are already recorded as maintainer-confirmed decisions. When a PR changes one, it adds a dated entry
to the matching `spec-lore` history file saying the maintainer authorized the change with this plan (`R-SMCM7`). They
are `R-V0PFN` and `R-HZP4G` (PR 2), `R-QPEP8` (PRs 2, 3), `R-39HEM` and `R-NEN0F` (PR 3), `R-NQMYN` (PRs 3, 6),
`R-MXNY1` and `R-8A4M7` (PR 4), `R-1AZV3` (PR 5), `R-JPHQX`, `R-2CZJV`, `R-X9NQB` and `R-XJVWX` (PRs 5, 6), and
`R-QS055`, `R-M8TK3`, `R-YDKKK`, `R-YQD2C` and `R-WK3VG` (PR 6). Read a rule's history before editing it.

#### `CONTRACT/install-local.md`

- **New rule: the Mac restart step** (PR 1; routine), after `R-6W247`. Current: no current rule. `enforced_by`: one test
  per message.
  - Summary: Every Mac refusal that tells the user to remove Farhelm by hand first says that Farhelm's background
    service keeps running after the app quits, and to restart the Mac with reopening windows turned off and not open
    Farhelm again until removal is finished.
  - Detail: This covers the below-floor manual fallback (R-DPG2Z, R-WEQJZ, R-JY5EJ), uninstall where the installation or
    one of its versions cannot be locked (R-6W247, R-PPCBS), and the installer on a volume that cannot be locked. The
    step comes before the instruction to remove the app, because the local supervisor outlives the app (R-QG9WJ), and
    matches `docs/install_uninstall.md` (R-GD5AH). The report of an uninstall that failed partway doesn't carry the
    step: that uninstall had already stopped the app's supervisor and locked every version (R-ZN3W4, R-NJQCK, R-697Z8).
    Someone whose ordinary `farhelm uninstall` works does not need it.

#### `CONTRACT/durability-and-upgrades.md`

- **`R-HZP4G`** (PR 2; routine). Detail only; the summary and what counts as below the floor stay. Current: "Update asks
  a stopped host's installed program for its version, but only to avoid a downgrade (R-V0PFN); that version isn't
  checked against the floor." New: Setup of an SSH host and Update ask a stopped host's installed program for its
  version, but only to avoid a downgrade (R-V0PFN); that version isn't checked against the floor.

#### `CONTRACT/hosts-provisioning.md`

- **`R-V0PFN`** (PR 2; routine). Add the new Setup tests to `enforced_by`.
  - Heading. Current: "Update never downgrades". New: "Setup and Update never downgrade".
  - Summary. Current: "Update never downgrades: it installs the helm's own build, and a host that reports a newer build,
    or has a newer one installed while nothing answers, is refused with both versions named (…)". New: Update, and Setup
    of an SSH host, never downgrade: they install the helm's own build, refusing with both versions named whenever
    Update sees a host reporting a newer build, or either finds a newer build installed while nothing answers (a program
    that is missing, or that finishes without giving a readable version, doesn't block them).
  - Detail, new: The user updates Farhelm on this computer instead. A running supervisor found by Setup is used as it
    is, without installing (R-5JEKM, R-DMXPN), whereas Update refuses a running host reporting a newer build. When
    nothing answers, planning and confirmation for both Setup of an SSH host (Add host and rerunning a failed setup) and
    Update each ask the installed program for its version. If it gives none that can be compared, they go ahead, since
    Setup installs on a fresh machine and Update is also how a stopped host is started again (R-N565P) and a missing
    program is put back. A connection that fails, or a program that doesn't answer in time, stops the Setup or Update
    instead, because it says nothing about the installed version. Setting up a sandbox doesn't ask, because it installs
    on a machine made for Farhelm; a base that already holds supervisor state is refused instead (R-1435D).
  - Accepted gap, new: while nothing answers, neither checks the host's database version (R-XFK4F) nor the upgrade floor
    (R-KFY6N), and they refuse because of another owner only while Hosts still shows Take over (R-QPEP8).
- **`R-39HEM`** (PR 3; routine)
  - Summary. Current: "and, until Farhelm restarts, hosts whose latest run is a failed Uninstall". New: and, until
    Farhelm restarts or a new identity is adopted, hosts whose latest run is a failed Uninstall.
  - Detail. Replace only the two sentences about a failed Uninstall ("A host whose Uninstall failed is skipped until …
    doesn't end the skip.") with: A host whose Uninstall failed is skipped until the user starts another setup, Update
    or Uninstall there, or adopts a new identity for the host (R-NQMYN), so that an automatic update doesn't undo the
    removal. Retrying the connection, editing the host, or discovering that the old installation is still running
    doesn't end the skip.
- **`R-QS055`** (PR 6; routine)
  - Summary, end. Current: "repeats that and gives the administrator's command (details per OS)". New: repeats that with
    the administrator's command as a persisted host warning (details per OS).
  - Detail, added: That warning, with its command, stays on the host like any other setup or Update warning (see the
    persisted-warning rule in this part).
- **New rule: persisted warnings** (PR 6; maintainer-confirmed), beside `R-ZCG2R`. Current: no current rule.
  - Summary: A Setup or Update, manual or automatic, that finishes with a warning keeps that warning on the host across
    restarts until a clean Setup or Update, Adopt, or the user's Dismiss; a dismissed warning stays readable in Hosts
    and does not return on later runs that finish with the same warnings.
  - Detail: The row still folds (R-ZCG2R) and shows a plain-language indicator. Opening Hosts does not clear the
    warning. The open row shows each warning once, with any administrator's command (R-QS055). Different warnings from a
    later run are shown again even if the earlier ones were dismissed. A failed run, or a Setup that used a running
    supervisor as it was, leaves the stored warning alone, and so does editing the host's connection settings (R-MXNY1).
    Adopting a new identity clears it (R-NQMYN). It is never exported or imported (R-YDKKK, R-YQD2C). Saving the warning
    is best effort: if it fails, Farhelm logs it, the finished run still counts as done, and the warning shows only in
    that run's steps in Hosts until Farhelm restarts.
  - Accepted gap, at the end of the detail: Farhelm doesn't notice when the cause is fixed some other way, for example
    by running the administrator's command or with **Keep sessions running** on a container host (R-8A4M7). The warning
    then stays until the next clean Setup or Update, or Adopt, or the user dismisses it.

#### `CONTRACT/hosts-connection.md`

- **`R-MXNY1`** (PR 4; maintainer-confirmed). Current: the exceptions end with "Forgetting a container host checks the
  recorded machine and account again at confirmation (R-S6JK2)." New, added after it: Turning lingering on for a
  container host (**Keep sessions running**) checks that the host still reaches the machine and account whose warning
  was shown (R-8A4M7).
- **`R-NQMYN`** (PR 3 for the pause, PR 6 for the warning; maintainer-confirmed)
  - Summary. Current: "resets all five host permissions to asking and, on an ordinary SSH host, its credential choices
    to None. It also clears that SSH host's credential delivery state and warnings and removes its outbound tunnels."
    New: Adopting a new identity for a host resets all five host permissions to asking, clears any persisted setup or
    Update warning, and, on an ordinary SSH host, resets its credential choices to None, clears its credential delivery
    state, delivery warnings and any failed-uninstall automatic-update pause, and removes its outbound tunnels.
  - Detail, added: Adoption also clears any persisted setup or Update warning, in the same transaction, and any
    automatic-update pause left by a failed uninstall of the replaced installation (R-39HEM).
- **`R-QPEP8`**
  - PR 2 (routine). Current: "(accepted gap; for Update see also R-V0PFN)". New: (accepted gap; see also R-V0PFN).
  - PR 3 (maintainer-confirmed; the TODO left Take over to "consider"). Current: nothing about a refresh.
    - Summary, added: When a user-started Setup's or Update's own check finds the other owner, Take over appears without
      a Retry, unless the host is waiting for sign-in (conditions in detail).
    - Detail, added: When a user-started Update's or Setup's own check of a listed host finds that another Farhelm owns
      it, Farhelm refreshes the host connection at once, so **Take over** appears without waiting for a Retry, unless
      the host is waiting for sign-in, which the refresh leaves alone (R-MX1T3). If Hosts already shows **Take over**,
      nothing is refreshed. Automatic updates don't refresh it.
- **`R-NEN0F`** (PR 3; routine). Current: nothing about a refresh.
  - Summary, added: When a user-started Update's own check finds the change, the question appears without a Retry,
    unless the host is waiting for sign-in (conditions in detail).
  - Detail, added: When a user-started Update's own check finds that the host's identity changed, Farhelm refreshes the
    host connection at once, so **Adopt** appears without waiting for a Retry, unless the host is waiting for sign-in,
    which the refresh leaves alone (R-MX1T3). If Hosts already shows **Adopt**, nothing is refreshed. Automatic updates
    don't refresh it, and Adopt still confirms the new identity through the host connection (R-B3258, R-3XSY1).

#### `CONTRACT/hosts-ui.md`

- **`R-6V03Q`** (PRs 5, 6; maintainer-confirmed). Update the citation of the renamed test.
  - Summary. Current: "A setup or Update that fails or is uncertain while Hosts is closed puts a warning mark on the
    rail avatar until Hosts opens, a later run of that same action succeeds, or setup recovery by discovery resolves
    that failed setup (a retry or another action does not clear it)." New: A setup, Update or uninstall that fails or is
    uncertain while Hosts is closed puts a warning mark on the rail avatar until Hosts opens, a later run of that same
    action succeeds, setup recovery by discovery resolves that failed setup, or Adopt clears that failed uninstall (a
    retry or another action does not clear it). A setup or Update that finishes with a warning the user hasn't already
    dismissed marks the avatar until a clean setup or Update, Adopt or Dismiss; opening Hosts does not clear that mark.
    An uninstall refused before it starts, or whose reply can't be used, raises no mark by itself (see detail).
  - Detail, new, three paragraphs:
    - When a setup, Update or uninstall fails or has an uncertain outcome while Hosts is closed, the host's rail avatar
      shows a warning mark until Hosts is opened or a later run of that same action succeeds. Starting a retry does not
      acknowledge the warning, and an unrelated action does not clear it. Setup recovery by discovery can resolve the
      same failed setup run, and so clear the warning. Adopt clears a failed uninstall's mark while that uninstall is
      still the host's latest run; it does not clear the mark of an uncertain uninstall, or of one that another run has
      replaced.
    - An outcome is uncertain when a running run disappears or is replaced during the same UI session while the host
      stays listed, or when the reply to a setup or Update request can't be used. An uninstall request that is refused,
      or whose reply can't be used, raises no mark: a dialog shows the message, or it waits in Hosts with a notice
      (R-1AZV3). If its run started after all, that run's own result still marks the avatar. Runs are not kept across a
      restart of Farhelm, so none is reported as uncertain after one.
    - The mark of a setup or Update that finished with a warning not already dismissed stays until a clean setup or
      Update, Adopt, or the user's Dismiss. A host without a rail avatar (R-45WQF) shows all of these warnings in the
      attention list and Hosts only.
- **`R-13RXQ`** (PRs 5, 6; routine)
  - Summary. Current: "A setup or Update warning has its own avatar mark and hover; acknowledging it changes neither
    diagnostic nor connection state." New: A setup, Update or uninstall warning has its own avatar mark and hover;
    acknowledging or dismissing it changes neither diagnostic nor connection state.
  - Detail, added: The hover's words match the kind of warning. A dismissed warning stays readable under Hosts details.
- **`R-JPHQX`** (PRs 5, 6; maintainer-confirmed)
  - Summary. Current: "A protocol skew with a required Update stays an Update row even alongside a credential or
    setup/Update warning". New: Problem rows offer Details for a fixed set of conditions, including failed outbound
    tunnels on connected SSH and environment hosts, setup and Update warnings, and failed or unknown-outcome uninstalls
    (list in detail). A protocol skew with a required Update stays an Update row even alongside a credential, setup,
    Update or uninstall warning, and an environment being destroyed is a working Deleting row.
  - Detail, last condition. Current: "an unacknowledged setup or Update warning, which reads **Setup or update needs
    attention**". New: an unacknowledged setup or Update failure or uncertain outcome (**Setup or update needs
    attention**), an undismissed setup or Update warning (**Set up with a warning** or **Updated with a warning**), and
    an unacknowledged failed or unknown-outcome uninstall (**Uninstall failed** or **Uninstall status unknown**).
  - Detail, required-Update exception, new: … not a problem, even if **Credentials not delivered** or any of these
    setup, Update or uninstall conditions is also present; those stay visible in Hosts details, and each setup, Update
    or uninstall condition still keeps the row's amber edge and accessible status.
- **`R-2CZJV`** (PRs 5, 6; routine)
  - Summary, end. Current: "over a credential or setup/Update warning". New: (a required protocol-skew update takes
    precedence over a credential, setup, Update or uninstall warning).
  - Detail. Current: "in preference to an undelivered-credentials or setup/Update warning". New: in preference to an
    undelivered-credentials, setup, Update or uninstall warning.
- **`R-X9NQB`** (PRs 5, 6; routine)
  - Summary, end. Current: "even if undelivered credentials or a setup/Update warning is also present". New: stays an
    Update row even if undelivered credentials or a setup, Update or uninstall warning is also present.
  - Detail, new: when **Credentials not delivered** or a setup, Update or uninstall warning (R-JPHQX) is also present on
    that host, the row remains a required Update row (showing **Update required** and the unreachable-sessions line,
    with the warning kept in Hosts and, for a setup, Update or uninstall warning, the row's amber edge and accessible
    status) rather than turning into a Problem row.
- **`R-XJVWX`** (PRs 5, 6; routine)
  - Summary. Current: "setup or update failed". New: An attention row has an amber left edge while SSH needs an answer
    or retry, a setup, Update or uninstall failed or is uncertain, a finished setup or Update has an undismissed
    warning, or the host has an identity or ownership problem (another owner on a different protocol version gives none:
    see detail).
  - Detail, first paragraph, new: An attention row keeps an amber left edge while SSH needs an answer or retry, an
    unacknowledged setup, Update or uninstall failure or uncertain outcome needs attention, a finished setup or Update
    has an undismissed warning (R-6V03Q), or a host has an identity or ownership problem.
- **`R-1AZV3`** (PR 5; routine)
  - Summary, last sentence. Current: "A refusal that raises the setup or Update warning mark posts none." New: A refusal
    that raises the host warning mark (R-6V03Q) posts none.
  - Detail. Current: "A warning mark left by an earlier result doesn't hold a notice back". New: A warning mark left by
    an earlier setup, Update or uninstall doesn't hold a notice back (R-6V03Q).
- **`R-QSNZS`** (PR 6; routine)
  - Summary. Current: "The target's last connection failure, if any, comes into view even with the details switch off
    and stays exposed through retries." New: The target's last connection failure and any undismissed setup or Update
    warning come into view even with the details switch off; the failure stays exposed through retries.
  - Detail. The same change, and in place of "Opening Hosts this way acknowledges warnings as any opening of Hosts
    does": Opening Hosts this way acknowledges failures as any opening of Hosts does (R-6V03Q), and leaves a persisted
    warning until it is fixed, adopted or dismissed.
- **`R-NBDPZ`** (PR 6; routine). Current: nothing about a warning indicator.
  - Summary, added: a closed row with an undismissed setup or Update warning shows an indicator that opens that warning.
  - Detail, added: Pressing the indicator, or opening the host from the attention list (R-QSNZS), shows that row's
    warning with any administrator's command and **Dismiss**, even when the details switch is off. Once dismissed, the
    indicator goes and the warning stays under details until a clean setup or Update, or Adopt, clears it.
- **`R-7RRYK`** (PR 6; routine)
  - Summary. Current: "Success returns the status spot to its normal label and leaves the row folded (unless global
    details are on); failure or an uncertain outcome expands it." New: Success returns the status spot to its normal
    label and leaves the row folded (unless global details are on), keeping a warning indicator on the closed row when
    the run finished with an undismissed warning; failure or an uncertain outcome expands it.
  - Detail, new: say the same, and that the indicator stays until a clean run, Adopt or Dismiss.
- **`R-Y6P3D`** (PR 6; routine)
  - Summary. Current: "dismisses only optional Update rows; required updates, problems and working hosts cannot be
    dismissed." New: The attention list's close control dismisses only optional Update rows, never required updates,
    problems or working hosts (a setup or Update warning has its own Dismiss in Hosts, R-NBDPZ).
- **`R-M8TK3`** (PR 6; routine). It only narrows the wording to Update reminders.
  - Summary. Current: "Dismissal keeps rail badges, ends when a host outside the dismissed set gains an update, …". New:
    Dismissing Update reminders with the list's close control keeps rail badges, ends when a host outside the dismissed
    set gains an update, and is in-memory only, so restarts and resets bring reminders back; it does not track the
    helm's build.
  - Detail, opening words. Current: "The dismissal leaves". New: Dismissing Update reminders leaves.

#### `CONTRACT/environments-containers.md`

- **`R-8A4M7`** (PR 4; maintainer-confirmed)
  - Summary, last part. Current: "Lingering is not required, but Farhelm warns when it is off. The container check never
    turns it on; the user's button does, as may host setup and Update (R-JHYJ3)." New: Lingering is not required, but
    Farhelm warns when a check finds it off, and keeps that warning while later checks can't read the setting (limits in
    detail). The container check never turns it on. The user's button does, only for the machine and account whose
    warning was shown; host setup and Update may too (R-JHYJ3).
  - Detail. Current: "The button changes it, after verifying the machine and account; … A setting that cannot be read
    shows no warning." New, replacing the second paragraph:
    - When the check finds a usable host whose account does not linger, the launcher and **Settings → Containers** say
      that sessions there may end when the account's last login ends (R-X1JQC), and offer a button that turns lingering
      on for the account. The check only reads the setting. If the host refuses the button's request, the warning stays
      with the command an administrator can run (its account as in R-QS055). Lingering never decides whether a host is
      usable.
    - A setting that can't be read shows no warning unless an earlier check since Farhelm started found it off for the
      same route, machine and account, and no check since then found it on or reached another machine or account. In
      that case the warning, button and command stay, and say that Farhelm couldn't check whether the setting changed.
      While the host is unusable only its reason shows (R-CWJ7Q); the warning returns with the host. Accepted gap:
      Farhelm forgets this when it restarts, and when the host's check is reset, for example by a changed address or an
      adopted identity.
    - The button is bound to the machine and account whose warning was shown. If the host now reaches another, it
      changes nothing, says so, and shows what the fresh check found, including that account's own warning if it has
      one. That answer stays visible until a later check of the host, even when there is no warning left to show.

#### `CONTRACT/notifications-notices.md`

- **`R-FVDZW`** (PR 5; routine). Current: "Host setup/update attention and session bells". New: Host setup, update and
  uninstall attention and session bells have presentations separate from rail notices.

#### `crates/farhelm-proto/CONTRACT.md`

- **`R-HQCDG`** (PR 2; routine). Summary and detail. Current: "never refuses Update as a downgrade". New: never refuses
  Setup or Update as a downgrade.

#### `crates/farhelm/CONTRACT.md`

- **`R-1ABB0`** (PR 2; routine). Detail, first sentence only. Current: "Update asks a host's installed program for its
  version when nothing answers there (R-V0PFN)." New: Setup of an SSH host and Update ask a host's installed program for
  its version when nothing answers there (R-V0PFN). The version format itself doesn't change.

#### `crates/farhelm-helm/src/manager/CONTRACT.md`

- **`R-MBSGY`** (PR 3; routine). Detail, two bullets. The summary and the reply bound stay, and planning still answers
  within it with the refresh added.
  - Host probe. Current: "a supervisor that answers late is still registered, so it appears in the pushed hosts list;
    otherwise the user probes again". New: a supervisor that answers late is still registered, so it appears in the
    pushed hosts list. If a listed host turns out to have another owner, its connection is refreshed and Hosts can show
    **Take over** (R-QPEP8). Otherwise the user probes again.
  - Update's plan. Current: "nothing changed, so the user asks again". New: nothing changed on the host, so the user
    asks again. A late refusal for a changed identity or another owner still refreshes the connection (the refresh rule
    in the provisioning CONTRACT), so Hosts can show **Adopt** or **Take over** (R-NEN0F, R-QPEP8).

#### `crates/farhelm-helm/src/provisioning/CONTRACT.md`

- **`R-FPR86`** (PR 3; routine)
  - Summary. Current: "planning only inspects, and consuming the id". New: Add and Update keep their concrete plan
    behind an opaque one-use confirmation id; planning only inspects the host (on the helm's side it can also register a
    supervisor that answers and refresh the host's connection, see detail), and consuming the id first gets the files to
    install, then revalidates the facts the plan relied on before any planned action.
  - Detail. Current: "Planning is inspection-only; consuming the id revalidates". New: Planning changes nothing on the
    host. On the helm's side it can start or take over a sign-in check (R-V13MW, R-RTNHX), register a supervisor that
    already answers (R-5JEKM, R-DMXPN), and refresh the host's connection after a user-started refusal (the refresh rule
    in this file). Consuming the id revalidates …
- **New rule: connection refresh** (PR 3; routine, implementing `R-NEN0F` and `R-QPEP8`). Current: no current rule.
  - Summary: When a user-started Update's own check of a host finds a changed identity, or a user-started Update's or
    Setup's own check of a listed host finds that another Farhelm owns it, the refusal refreshes that host's connection
    once. Refusals for a state the connection already shows, and automatic updates, never do.
  - Detail: Where the connection already shows the identity change or the other owner, a refresh would withdraw Adopt or
    Take over while it dials. The refresh makes a single attempt with no fresh retry window (R-DG7E9; a retired host is
    revived with one, R-2K0SM), keeps an open sign-in question and a saved sign-in wait (R-MX1T3), and never writes host
    state itself, so Adopt and Take over are still confirmed by the host connection (R-B3258, R-3XSY1). A failed refresh
    does not replace the refusal. An add has no listed host to refresh before its setup is confirmed. After that it
    counts as user-started, an agent's add included, because the user confirmed it (R-K4QZE). Whether a run is automatic
    is passed explicitly: planning resumed after a sign-in looks like a manual run otherwise.

#### `crates/farhelm-helm/src/environment/CONTRACT.md`

- **`R-PD32Z`** (PR 4; routine). Detail, that clause only. Current: "when a usable host's account does not linger, the
  command an administrator can run to turn that on (R-8A4M7)". New: when a usable host's account is confirmed not to
  linger, the command an administrator can run to turn that on and an opaque `lingering_target` for that machine and
  account, with `lingering_unverified` set when the latest check could not read the setting. It never carries the
  machine id or uid (R-8A4M7, R-Q0BDK).
- **`R-A7P8K`** (PR 4; routine). Bullet 4. Current: "A late success shows when the check it starts clears the warning. A
  late refusal is only in the helm's log, and the warning stays." New: Turning lingering on for a container host replies
  the same way. A late success shows when the follow-up check confirms lingering is on and clears the warning; if that
  check cannot read the setting, the warning stays and is marked unverified (R-8A4M7). A late refusal is only in the
  helm's log; the warning stays unless a fresh check found a different machine or account, in which case the new check
  replaces it.
- **New rule: lingering is bound to what was shown** (PR 4; maintainer-confirmed). Current: no current rule.
  - Summary: Turning lingering on requires the opaque target sent with the warning and changes nothing if a fresh check
    finds another machine or account; within one run of the helm, a confirmed warning survives checks that cannot read
    the setting until one confirms it is on or finds another route, machine or account, or the cached check is
    invalidated.
  - Detail: The request body is strict. The target is derived from the host entry, machine and account with a random key
    held for the helm's lifetime, so a target from before a restart is refused. A confirmed warning also survives a
    failed check and one that could not read the machine and account, though an unusable host shows only its reason
    (R-CWJ7Q). The confirmed state lives in memory with the cached check. Accepted gap: a restart, a retarget or an
    Adopt forgets it (R-25TBR), and an unreadable check after that shows no warning.

#### `crates/farhelm-helm/src/store/CONTRACT.md`

- **`R-WK3VG`** (PR 6; routine). Current: the list has no such entry. New: add "persisted host setup and Update
  warnings" to what the database holds.
- **`R-YDKKK`** (PR 6; routine). Current: the "Never exported" list has no such entry. New: add the same.
- **`R-YQD2C`** (PR 6; routine). Current: says nothing about these warnings. New, added: Imported SSH hosts arrive with
  no persisted setup or Update warning, even if a bundle carried one.
- **New rule: the warning column** (PR 6; routine), after `R-F3K7T`. Current: no current rule.
  - Summary: `hosts.provisioning_warning_json`, appended without rebuilding `hosts`, holds a host's setup or Update
    warnings and whether they were dismissed, as valid JSON or NULL; an unreadable value lists as absent, adoption
    clears it, and exports and imports never carry it.
  - Detail: Upgrade leaves every row NULL. Saving the same warnings keeps `dismissed`; different ones reset it; a clean
    run clears the column. Editing the host's connection settings keeps it. A dismissal applies only while the stored
    warnings are the ones the user saw. Ordinary writes use NORMAL sync (R-ZVRRD); adoption clears it in its FULL-sync
    transaction (R-7D4YH, R-NQMYN). It holds only Farhelm's own warning text, never SSH error output (R-9AFPY).

#### `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`

- **`R-1WSEW`** (PRs 5, 6; routine). Summary. Current: "independent provisioning progress and unseen setup warnings keep
  their precedence". New: The attention classifier treats a routine lifecycle transition as neither a Problem nor an
  Update; independent provisioning progress, undismissed setup or Update warnings, and unacknowledged setup, Update or
  uninstall failures and uncertain outcomes keep their precedence.

#### `crates/gui/farhelm-gui/src/store/CONTRACT.md`

- **`R-RY5HT`** (PR 6; routine). Detail only. After "turning on lingering for a container host (R-8A4M7)," add
  "dismissing a host's setup or Update warning (R-NBDPZ),". Current: "(tunnels, tabs, trash, lingering)". New: (tunnels,
  tabs, trash, lingering, warning dismissal).

### Must honor

Joined from every reviewer of all three rounds. A rule under `### Must change` is listed only there, except in the pairs
named under `R-4DGJ9`.

**Repository-wide**

- `R-BN9KY`: remote text stays untrusted, ordinary error text stays in logs, and full errors stay in the app.
- `R-F64VS`, `R-SMCM7`, `R-4DGJ9`: confirmed decisions change only with the maintainer's word and a dated entry; rules
  that depend on each other change together (`R-JPHQX`, `R-2CZJV` and `R-X9NQB`; `R-V0PFN`, `R-QPEP8`, `R-HQCDG`,
  `R-HZP4G` and `R-1ABB0`; `R-MXNY1` and `R-8A4M7`; `R-NEN0F`, `R-QPEP8`, `R-MBSGY` and the refresh rule; `R-NQMYN` and
  `R-39HEM`).
- `R-S6GA7`, `R-CWTPV`, `R-97TAW`, `R-448M9`, `R-JC44E`, `R-TPNGF`, `R-FECK4`: Adopt, Dismiss and enable-lingering run
  on server-owned tasks through the router, with bounded replies and no extra whole-handler task.
- `R-97RYH`, `R-2N7QS`: a user's action reports its outcome, and a reset gives no per-action report.
- `R-X654M`, `R-9TEP1`: no new outbound connection; the refresh dials the same host over SSH.
- `R-7NVTN`: no new start-up sweep, inter-process lock or ownership marker.
- `R-SDPP7`: cached state stays bounded per listed host; no growing token table.
- `R-48XTJ`, `R-0GR9Q`, `R-H9ZJQ`, `R-C2J4H`: container logic stays in its provider and UI modules.
- `R-RVEBF`: Adopt clears stored state in one transaction.
- `R-0GZCQ`, `R-898GY`, `R-EF0DR`, `R-S4PS3`, `R-CZJE4`, `R-DCCV6`: every failure shows a concrete, actionable error;
  nothing is hidden before the reply.
- `R-KJ5VF`: Settings → Containers and the launcher share one lingering control.
- `R-X0VQ2`, `R-YNDD0`, `R-AC1JV`, `R-H3RQE`, `R-18MN3`: failures leave a structured log line; no exit code is invented.
- `R-KT45S`: what a probe reports affects only its own host.
- `R-WKWRY`, `R-4K6V3`, `R-8MRC4`, `R-G645K`, `R-WRGZB`, `R-SAMRN`: lint, GUI bans and element ids.
- `R-48FS7`, `R-M97AP`, `R-V5WP6`, `R-HNHN8`, `R-GSDNM`, `R-MQG5A`, `R-ZHGRB`, `R-JHPB3`: no new notice kind; existing
  notices, the rail bell and its counts are unchanged.

**Security**

- `R-0RTR8`, `R-HPHZ9`, `R-PDQWA`, `R-A4NRA`: both routes stay on the authenticated loopback router.
- `R-TD045`: no secret or database diagnostic reaches a reply.
- `R-07RYQ`, `R-ZTSHZ`, `R-7KPFS`, `R-BHA03`, `R-3K9DF`, `R-95RYK`, `R-N9C6S`: host text is escaped everywhere outside
  terminals.
- `R-4MRGE`: never trust an account name from the host in a command people paste.
- `R-GTD84`, `R-XQSR9`, `R-X423Y`, `R-5YFKT`, `R-3F6RH`, `R-R87KW`: bundles are untrusted, and the pushed-size
  measurement stays accurate.
- `R-2CQ24`, `R-Y02XN`: no new unprotected files.
- `R-9AFPY`: what SSH prints after a sign-in question never reaches logs, persistent state or agent replies.

**Hosts and provisioning**

- `R-5JEKM`, `R-DMXPN`, `R-4V8Y6`, `R-R7GRE`, `R-TVFTQ`, `R-4G4QQ`, `R-1NQV8`, `R-36WYV`, `R-0AYHN`, `R-7CJSB`,
  `R-0WK6P`, `R-HDW0V`, `R-4VKET`, `R-5PK8W`, `R-C4QBW`, `R-WP8W5`, `R-SX9JE`, `R-HGJ51`, `R-WV2G8`: Setup uses a
  running supervisor as it is and still recovers a host; planning and confirmation checks keep their order and scope.
- `R-XFK4F`, `R-KFY6N`, `R-N565P`, `R-T6BVF`: Update's other refusals and their recovery advice stay.
- `R-WXT75`, `R-JHYJ3`: an Update still needs no confirmation prompt, and Setup and Update still re-apply lingering.
- `R-1435D`: a sandbox base with copied supervisor state is refused.
- `R-PHV9M`, `R-NDRWS`, `R-9BSK9`, `R-K4QZE`, `R-T95MM`, `R-D625E`, `R-X43PM`: discovery and agent adds are unchanged,
  and Take over stays the user's action.
- `R-ZCG2R`, `R-6WP69`, `R-23V6X`, `R-KTTYS`, `R-GR876`, `R-XERNH`, `R-320WH`: a finished run folds, automatic and
  manual runs share one surface, the plan is shown first, and a refused optional step only warns.
- `R-ZXJSR`: an automatic update refused at planning still logs its reason and is remembered as a failed attempt.
- `R-1JVBZ`, `R-67TBP`, `R-NNKM3`, `R-6F85B`, `R-VCJH0`, `R-R4XDT`, `R-V7QP7`, `R-RTNHX`, `R-ZEAR5`, `R-V13MW`,
  `R-MQHGT`, `R-8R68W`: automatic-update memory, sign-in handoff, opt-out and concurrency; a refresh opens no setup
  sign-in question.
- `R-C8FF5`, `R-8E8F5`, `R-SJSYW`, `R-X4H7J`, `R-RZVT2`, `R-EZXJ6`, `R-KA1G1`, `R-TR2ZQ`, `R-8TA7N`, `R-XFTKT`,
  `R-7YS6V`, `R-790N1`, `R-Q9DND`, `R-JB59X`: remote uninstall keeps its refusals, retry and success notice, and stays
  separate from the local one.
- `R-B3258`, `R-3XSY1`, `R-DRFP1`, `R-AGKEP`, `R-2K0SM`, `R-SKZ9H`, `R-VW8VG`, `R-JWFRY`: only the host connection
  confirms an identity; registry writes commit before actors change.
- `R-MX1T3`, `R-K0SBY`, `R-1664T`, `R-DG7E9`, `R-Y54PP`, `R-ZE16Y`: refreshes keep sign-in questions and waits, and an
  ownership refusal outranks the wait.
- `R-PY2WX`, `R-GZX6D`, `R-SGMFC`, `R-FNM4N`: connection diagnostics are unchanged, and the last failure stays through
  retries.
- `R-74XK6`, `R-DRTZS`, `R-6MRBP`, `R-RKE1Q`: teardown by committed id, under its locks.
- `R-T9NMW`, `R-8E43S`, `R-8E8QE`, `R-72Z0W`, `R-R1GH5`, `R-HG9BC`, `R-HHDYN`: host entries, the local host, Tailscale
  pinning, and bounded host data.
- `R-N7GHQ`, `R-1QVQG`, `R-AHFM9`, `R-09A25`, `R-T7TZV`, `R-WWEPC`: nothing here blocks other hosts, launches, lists or
  terminals, and planning doesn't hold its slot for the refresh.
- `R-X1JQC`: sessions keep running through restarts, except on Linux accounts without lingering.

**Containers**

- `R-VJVZW`, `R-Q0BDK`, `R-M94MJ`, `R-5AQEC`, `R-PPSYS`: machine id and uid stay private.
- `R-CNTV1`, `R-CWJ7Q`, `R-31EF2`, `R-EC0HD`, `R-H69T6`, `R-S6JK2`, `R-DNXMR`, `R-7TNT4`, `R-EKE6Y`, `R-25TBR`,
  `R-T7Y68`, `R-TXBF3`, `R-A4AXM`, `R-8HYVR`, `R-KWVGX`, `R-TV9YX`, `R-0Z07M`: lingering never decides usability,
  unusable hosts show only their reason, and invalidation clears cached state.
- `R-45WQF`, `R-3YMM2`, `R-6KH77`: session-owned environments keep their labels and stay off the rail.

**Storage and push**

- `R-ZVRRD`, `R-7D4YH`, `R-10W5P`, `R-CC2S1`, `R-W79B6`, `R-K25S1`, `R-FZ8NX`, `R-7J8AC`, `R-F3K7T`, `R-KYHFQ`,
  `R-GRY51`: sync levels, schema rules, neighboring columns, no data loss.
- `R-3FF5Q`, `R-SHJD9`, `R-ZE775`, `R-EH422`, `R-6XCCZ`, `R-G39MG`: changes bump the feed and arrive before the reply.
- `R-5MTN3`, `R-17MA0`, `R-YYTPX`, `R-D243J`, `R-NK265`, `R-6QE7B`: shared types live once; routes use the path builder
  and the unordered lane.
- `R-B3HPR`, `R-GNCXH`: credential warnings keep their own display and precedence.

**Interface**

- `R-6SPBZ`, `R-BTJAS`, `R-Q4HRN`, `R-236HN`: the attention list is absent while Hosts is open or nothing needs
  attention.
- `R-TK8NV`, `R-X5SGW`, `R-TNNA4`, `R-CF9KE`, `R-7M61P`, `R-CM77P`, `R-R0M7T`, `R-9Z36J`, `R-EZSBF`, `R-S21X7`,
  `R-9ZQ3Y`, `R-AYWDD`, `R-8VXDR`, `R-7PNC1`: Hosts never opens by itself; hover cards, step colors, row order and
  explanations stay.
- `R-H9CKS`, `R-GE1TY`, `R-FAQTN`: one arrival cue per new condition, none replayed at startup or reconnect.
- `R-M37S7`, `R-J1X1F`, `R-936S3`, `R-DKCFE`: changed rows close menus below them, and the list's close button still
  dismisses only optional Updates.
- `R-VBSGD`, `R-EQYJ5`, `R-WG0C4`, `R-8TFXG`, `R-NCQ3X`: rail and attention list read one source, required Updates keep
  precedence, and uncertain setup and Update outcomes keep their mark.
- `R-KNYCP`, `R-X1ZRS`, `R-4NQ49`, `R-TH874`: which rows offer Update doesn't change.
- `R-PY5XD`, `R-2RRB3`, `R-D7QG0`, `R-XBDN6`: warnings use amber, not host colors.
- `R-PT9X1`, `R-J5DDH`, `R-G9KB0`, `R-NX2GG`, `R-DT3YT`, `R-PFA82`, `R-J76YW`, `R-B403W`, `R-H800G`, `R-6R5W6`: UI state
  rebuilds from the helm, and a press acts on what was drawn.
- `R-V608W`, `R-JT80P`, `R-XTSRJ`, `R-9XYC5`, `R-7P3DR`, `R-SFGWP`, `R-JXQ38`, `R-4NHYT`, `R-NFHE1`, `R-51X61`,
  `R-0762X`, `R-X9EF2`, `R-818J3`: Dismiss is busy while in flight and blocks nothing else.
- `R-R6TZG`, `R-1AA63`, `R-GF2M4`, `R-S0XCJ`, `R-4J7VJ`, `R-01W00`, `R-NJES0`, `R-ZXHK1`: labels, roles and hover help;
  background changes take no focus.
- `R-2805S`, `R-C6Q1P`, `R-8GH0R`: an open host menu closes when Adopt or Take over appears in it, and focus goes home
  when a pressed **Dismiss** disappears.
- `R-NR1D5`: turning on lingering doesn't hold Settings open.
- `R-QXVGM`: lingering text in the launcher is never red.

**Installation**

- `R-DPG2Z`, `R-WEQJZ`, `R-6W247`, `R-GD5AH`, `R-2MV73`, `R-JY5EJ`, `R-3BARK`, `R-PPCBS`, `R-697Z8`, `R-QG9WJ`,
  `R-SY6RS`, `R-E5MAA`, `R-MGK8H`, `R-AXJCJ`, `R-B7QRR`, `R-C9Q55`, `R-5GHFY`, `R-A1T96`, `R-BT3NF`, `R-9VYV9`,
  `R-79F3Y`, `R-MD97T`, `R-4MCFN`, `R-PN6JS`: exit status, lock behavior, first remedy and checked wording stay; never
  tell a user to delete the installation lock.
- `R-NJQCK`, `R-ZN3W4`: uninstall stops only the supervisor the app started.
- `R-TN1R7`: the note after a supervisor stop stays, without contradicting the restart step.

## Release note

No release note needed.
