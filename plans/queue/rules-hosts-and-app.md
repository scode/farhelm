# Rule texts: hosts, sandboxes and the Mac app

Nothing changes in the app. Farhelm's written rules for hosts, sandboxes, the Mac app and dictation come to say what the
app really does, so nobody "corrects" working behavior or builds on a promise that isn't kept.

## Goal

Each point is about a written rule. The app already behaves this way.

- A host whose checkouts are on a network drive that stopped responding may stay unreachable after its supervisor
  restarts, until the drive responds. On the machine the app runs on, Farhelm itself may not open until then. The rules
  accept that, and say why.
- Update of a host where nothing answers acts on whatever machine the host's address reaches. The rules say so, with the
  limits on what that machine gains.
- An agent's approved request to remove a host still goes through after the user renamed that host. Only another
  destination stops it. No rule says otherwise.
- Uninstall on a Mac recognizes an open Farhelm before it stops the supervisor only when that app uses one of the two
  data folders uninstall knows. The rules promise no more, and describe the other cases.
- With Tailscale on for a host, `Match host` blocks in the user's SSH settings that name the host don't apply. The rules
  say so and name what works instead.
- The list of helm commands that answer "accepted" includes a confirmed host uninstall and a pending SSH sign-in.
- The rules no longer promise that automatic updates never delay the check Farhelm makes when a host is added.
- The rules say that a sync of the host list also brings back a crashed host connection, and what Retry saves.
- For the Hosts panel and the attention list, the rules match the app on: the hover text of a host that is too new, how
  Always update is saved, where a setup step's explanation shows, and that a host managed by another Farhelm is a
  problem. A test covers that last one.
- The rules say that a window closed maximized reopens maximized, with a safe size behind it when its old place no
  longer fits a display, and a test would fail if that changed.
- The rules describe the title bar Farhelm draws on Linux, and no rule forbids it.
- The Mac installer's rules agree on when an interrupted run's leftovers are cleared, and allow `~/Applications` to be a
  link the user made.
- The rules say that a session shows no status, even one known to have exited, once Farhelm has given up for good on
  reading its directly integrated agent.
- The rules say that a microphone which delivers no first audio within five seconds after recording has started counts
  as failed, and that speech recorded before a switch to it is kept.
- The rules quote the words Settings really shows when a saved credential couldn't be delivered.
- No program behavior, saved data, message or text in the app changes.

## Outcomes

All 21 are `fix spec`, and each says "No code change". None states a size gate.

- `hung-checkout-mount-blocks-host-startup.md`, `fix spec`, PR 1. State in R-DCCV6 that a stalled network drive used for
  checkouts is accepted too, and why.
- `update-installs-on-unverified-silent-host.md`, `fix spec`, PR 2. Say that Update of a host where nothing answers acts
  on whatever machine the entry reaches, with the bounds R-0AYHN already lists.
- `agent-host-remove-rename-rules-disagree.md`, `fix spec`, PR 3. In R-ZC715 and in R-4H358's summary, say that the
  shown-field check is for edits and that a removal compares only the destination.
- `uninstall-stops-supervisor-before-noticing-app.md`, `fix spec`, PR 4. Narrow R-VXAVN and R-VNP95 to what is checked:
  an open app is recognized by the lock of the two data folders that uninstall knows. Say why that is accepted.
- `tailscale-mode-skips-match-host-blocks.md`, `fix spec`, PR 5. State the limit in R-4B4CD, and suggest `Host` or
  `Match originalhost`.
- `trailing-r-jc44e-omits-uninstall-and-ssh-202-handoffs.md`, `fix spec`, PR 6. Name uninstall and the pending sign-in
  in R-JC44E, with pointers to the rules that define them.
- `trailing-r-5pk8w-still-promises-probe-isolation.md`, `fix spec`, PR 14. Remove "probes" from R-5PK8W's summary.
- `retry-rules-misstate-respawn-and-writes.md`, `fix spec`, PR 13. Correct the two sentences in R-2K0SM and R-VW8VG.
- `trailing-too-new-host-hover-drops-protocol-version.md`, `fix spec`, PR 7. Change R-15A3P to name protocol versions
  only when they differ, and correct the test's comment.
- `always-update-rule-describes-missing-save.md`, `fix spec`, PR 7. Reword R-4NQ49: the preference is saved once and
  shown when stored, with a failure reported.
- `step-explanation-rules-contradict.md`, `fix spec`, PR 7. Reword R-EZSBF and R-38S1R so that they limit only the Hosts
  row's list.
- `progress-rule-cites-removed-check.md`, `fix spec`, PR 7. Delete the clause about a removed check from R-EZSBF,
  together with the finding above.
- `attention-rule-lists-unrecognized-omits-ownership.md`, `fix spec`, PR 7. Correct the list in R-JPHQX, and add one
  test case for a host owned elsewhere.
- `unfitting-frame-reopens-maximized.md`, `fix spec`, PR 8. Say in R-PQG7D that a maximized window reopens maximized
  with a safe size behind it, and make the test that covers it match (a test-only change).
- `linux-title-bar-missing-from-spec.md`, `fix spec`, PR 15. Add a rule for the drawn bar: when it shows, its three
  buttons, dragging and double-clicking, and that it leaves focus alone. Limit R-ZF97Y to the app's own rows, citing the
  existing tests.
- `changed-installation-refusal-claims-no-changes.md`, `fix spec`, PR 9. Say in R-S32AJ that clearing an interrupted
  run's leftovers comes first, together with the next finding. Rewording the log line is optional.
- `installer-recovery-order-rules-contradict.md`, `fix spec`, PR 9. Take the folders beside the app out of step 2 in
  R-7G5AM and in the module docs, and say that they are cleared before the installation is inspected.
- `installer-follows-linked-applications-folder.md`, `fix spec`, PR 9. Say in R-792JG that `~/Applications` itself may
  be a link the user made, and that everything below it is opened without following links.
- `trailing-refused-host-unknown-product-spec-conflict.md`, `fix spec`, PR 10. Add the exception to R-CZ0W6 and R-4MQ7F,
  and one line on the lasting case without a status to R-A2A3P or R-NDD3T.
- `slow-microphone-refused-after-five-seconds.md`, `fix spec`, PR 11. State the five-second limit after recording has
  started in R-2P4J5 and R-22S1P.
- `undelivered-credential-wording-drift.md`, `fix spec`, PR 12. Put the current sentence in R-GS2BM's summary and
  detail, and in the one test docstring.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

By the maintainer, on 2026-12-24:

- "Correct them all": where a written rule is wrong or contradicts another, the rule is corrected. If a rule and the app
  disagree and the app looks wrong, it comes back as a question. No finding here is of that kind.
- "Change two in the app, accept the rest": the behavior in `hung-checkout-mount-blocks-host-startup.md`,
  `update-installs-on-unverified-silent-host.md`, `unfitting-frame-reopens-maximized.md`,
  `slow-microphone-refused-after-five-seconds.md`, `tailscale-mode-skips-match-host-blocks.md` and
  `uninstall-stops-supervisor-before-noticing-app.md` is accepted and written into the rules, with the reason.

Asked with the plan and answered on 2026-12-24:

- "If a stalled network drive holds checkouts on the computer you run Farhelm on, may Farhelm refuse to open?" "Accept
  it and write it down", with this comment: "This should already be in the spec somewhere. We do not add complexity to
  deal with local file system slowness or I/O errors. Those are simply broken hosts, and we do not directly support, in
  any special way, file systems that are on network drives." PR 1, R-DCCV6, which already holds the principle. The PR
  adds no handling of its own for network drives.
- "If Update reaches a different machine, is it fine that this machine can also get the credentials, tunnels and
  permissions you chose for the host?" "Accept it and write it down". PR 2, R-0AYHN. This covers an entry with no
  identity recorded, where the run doesn't fail.

By the planner:

- **The exact rule texts are under "Must change".** Several need the maintainer's approval of the wording, which the
  plan carries. Use those texts as they stand. The executor may only merge them with words that another plan has put on
  `main` first.
- **The Linux title bar gets a rule of its own.** The outcome also allows a single exception in R-ZF97Y. That would
  leave the buttons, the double-click and the keyboard focus unwritten, which is the gap the finding reports.
- **The installer's log line stays.** `changed-installation-refusal-claims-no-changes.md` makes rewording "nothing was
  changed" optional. The line is only ever in a log, and leaving it keeps this plan free of program changes.
- **The lasting case without a status goes into R-A2A3P, not R-NDD3T.** The outcome allows either. R-NDD3T already
  points to R-A2A3P, and `bulk-actions-cover-what-you-see` writes the same sentence there.
- **Comments and test descriptions that repeat a wrong text are corrected with the rule.** Otherwise the next reader
  finds the old claim again. The one addition is in PR 4: two test descriptions there say that a stop ends sessions,
  which contradicts R-CR8RW and the corrected R-VXAVN. No other comments change.
- **The approved texts are quoted whole.** The maintainer sees them as they will read. An executor still changes only
  the words that differ between "current" and "proposed", so that another plan's edit in the same rule survives.
- **The two plans under "Dependencies" land first.** PRs 2 and 5 need the texts they leave, because the maintainer
  approves each rule as one text. The other 13 PRs wait with them. Nothing a user can see waits for them.
- **The PRs are `docs`, with no changelog fragment and no docs-site note.** Nothing a user can see changes.
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-DCCV6,
  R-0AYHN, R-ZC715, R-4H358, R-VXAVN, R-VNP95, R-4B4CD, R-5PK8W, R-JPHQX, R-4MQ7F, R-2P4J5.

## Implementation outline

Every PR replaces the texts listed for it under "Must change", settles its triage bookkeeping, and adds the history
entry if one is listed there. Before editing a rule, confirm in the code named here that the behavior is still as
described. If another change has altered it, that finding's premise is gone, which the shared part of this plan covers.

Checks for every PR: `python3 -B scripts/spec-for check`. Where a comment or test changes, also formatting and the
narrowest run of the named test. PRs 2, 7 and 15 change or add a heading and also run
`python3 scripts/check-agents-md.py`. No other test can show anything about a rule text.

**PR 1, a stalled network drive.** `serve()` in `crates/farhelm-supervisor/src/service/core.rs` waits for the checkout
cache cleanup and for unfinished folder removals before it accepts connections, with no deadline. The app waits for its
own supervisor (`await_managed_supervisor_serving` in `crates/farhelm-desktop/src/lib.rs`) before it starts its helm,
and refuses to open when the wait runs out. Not built: a deadline, or accepting connections first. Rules: R-DCCV6,
R-QQNRA, R-C77XD, R-XDD1K, R-CDH7S, R-8A7GJ.

**PR 2, Update of a host where nothing answers.** In `crates/farhelm-helm/src/provisioning/service.rs`, planning takes
the original target when the probe finds nothing (`ProbeObservation::Absent`), and confirmation compares no identity.
The text says only that the machine isn't recognized. `host-updates-land-safely` has such an Update check the installed
version, so don't write that nothing is checked. Not built: a question or an identity check. Rules: R-0AYHN, R-DMXPN,
R-V0PFN.

**PR 3, a rename while a removal waits.** `remove_host_for_agent` in `crates/farhelm-helm/src/agent_requests.rs`
compares only the destination, and the check in the edit path compares the fields the edit changes. Rules: R-ZC715,
R-4H358, R-N4JZD, R-PQVVZ.

**PR 4, uninstall and an app it can't see.** In `crates/farhelm/src/uninstall.rs`, `lock_and_recheck` takes the helm
locks of `runtime_state_dirs`, then stops the supervisor. `hold_versions` comes later. `host-uninstall-is-complete`
changes the wording of these refusals and where they are raised, not this order. Four comments promise more about an
open app than is checked: the one on the helm locks in `lock_and_recheck`, the one that heads the supervisor tests in
`uninstall.rs`, and in `uninstall/locks.rs` the module description and the description of `RuntimeLocks`. Limit all four
to an app open on one of the locked data folders, and cite R-VXAVN. The description of
`an_open_app_refuses_before_its_supervisor_is_stopped` says that the stop would end the user's sessions; it would leave
them without a supervisor (R-CR8RW). The description of `a_plan_that_changed_after_confirmation_stops_nothing` says the
same and gets the same correction. Not built: trying the version locks before the stop. Left out on purpose: an app
started with `FARHELM_DESKTOP_FARHELM` and another data folder may hold no lock that uninstall reads (R-NZQBG). No
decision covers that case, so it is reported as a finding of its own and no text here accepts it. Rules: R-VXAVN,
R-VNP95, R-TN1R7, R-KRH2Q, R-CR8RW.

**PR 5, `Match host` with Tailscale.** `crates/farhelm-helm/src/ssh/tailscale.rs` passes the peer's address as
`HostName`. At triage, `ssh -G` showed that a `Match host` block is then skipped, while `Host` and `Match originalhost`
still apply. Not built: another way to pass the address. Rules: R-4B4CD, R-R70J7, R-FQ3VN.

**PR 6, the list of accepted replies.** `uninstall_host` and `pending_sign_in` in
`crates/farhelm-helm/src/provisioning/http.rs` give the two replies the list lacks. R-ZAP99 points at R-JC44E's list and
stays true. Rules: R-JC44E, R-ZAP99, R-V13MW, R-MQHGT, R-MBSGY.

**PR 7, the Hosts panel and the attention list.** All under `crates/gui/farhelm-gui/src/`.

- `hosts/identity/phase/tests.rs`: the description of `a_newer_host_reads_too_new_with_both_versions_on_hover` says that
  a connected newer host's hover names the shared protocol. It names both builds only. Both protocols show when they
  differ.
- `session_list/attention/tests.rs`: add an `OwnedElsewhere` case, expecting "Managed by another Farhelm", to
  `each_problem_has_its_words_and_healthy_hosts_have_none`. It would fail if that state stopped being a problem. The
  description of `problem` in `session_list/attention.rs` quotes the old list and the old words "Too new; update the
  helm"; bring both in line.
- `hosts/tests.rs`: the description of `the_step_list_explains_snapshot_preparation_and_no_other_step` says that other
  explanations "belong only in the setup confirmation". The comment on `PREPARATION_STEP` in `hosts/progress.rs` says
  much the same. Both should say that the Hosts row leaves them out and the hover card shows them.
- Rules: R-15A3P, R-4NQ49, R-898GY, R-Q69SB, R-EZSBF, R-38S1R, R-CM77P, R-B2292, R-JPHQX, R-9ZQ3Y, R-XJVWX.

**PR 8, a window closed maximized.** In `crates/farhelm-desktop/src/window_state.rs`, in
`the_placement_restores_a_fitting_frame_and_falls_back_otherwise`, save the frame that fits no display as maximized, and
expect the safe frame, maximized. The record of the old version still opens unmaximized. Correct the description. The
test would fail if `placement` dropped the maximized state together with the frame, which today's test can't show.
Rules: R-PQG7D, R-81K6B, R-6M63Z, R-R7VWC, R-A373P.

**PR 9, the Mac installer.** `Context::run` in `crates/farhelm-supervisor/src/installation/install.rs` clears leftovers,
then inspects, then compares the updater's expectation. `lock_installation` in `installation/mod.rs` opens
`~/Applications` and follows a link there.

- In `install.rs`, take "trash and staging folders beside the app" out of item 2 of the module's description, and say
  before the list that they are cleared before the installation is inspected. The description of `STATE_CHANGED` and the
  comment at the comparison say that nothing changes before it. Add "beyond clearing an interrupted run's leftovers".
- Say the same in three more descriptions: `InstallRequest::expect` in `install.rs`, `Expectation` in
  `installation/mod.rs`, and `an_update_runs_only_if_the_installation_is_as_expected` in `install/tests.rs`. The one of
  `CheckResult::Busy` in `crates/farhelm-desktop/src/updater.rs` says "Nothing was changed"; "Nothing was installed" is
  true for a busy lock too. The comment on the `StateChanged` branch in the same file says "the installer changed
  nothing"; "the installer installed nothing" is true.
- Rules: R-S32AJ, R-7G5AM, R-792JG, R-3BARK, R-1172X.

**PR 10, a session Farhelm gave up on.** `session_status` in `crates/farhelm-supervisor/src/service/status.rs` answers
an authoritative unknown once an agent's host is refused for good, also over a recorded exit, and the helm lets it
replace a cached status. A recorded exit during an ordinary reconnect is a different case, which
`status-follows-the-agent` settles. Rules: R-CZ0W6, R-4MQ7F, R-A2A3P, R-N0Z5E, R-BDDCN, R-PR742, R-8F034, R-NDD3T.

**PR 11, a slow microphone.** The recording loop in `crates/farhelm-desktop/src/voice.rs` starts its five seconds after
`AudioQueueStart` returned. What happens to the recording then is left to the rules about a failed microphone, which
`keep-dictated-speech` changes. Not built: a longer wait. Rules: R-2P4J5, R-22S1P, R-PPJJJ.

**PR 12, a credential that wasn't delivered.** `crates/gui/farhelm-gui/src/settings/credentials.rs` shows "Saved, but
couldn't deliver to …". The description of `a_replacement_sends_only_the_secret_and_shows_the_hosts_it_did_not_reach` in
`settings/credential_tests.rs` still quotes the old words; correct it too. Rules: R-GS2BM, R-JTP60.

**PR 13, Retry and the host list.** In `crates/farhelm-helm/src/manager.rs`, `sync_registry` replaces every dead
connection it meets, and `nudge_now` clears the saved sign-in wait for every retry except provisioning's own. Rules:
R-2K0SM, R-VW8VG, R-DG7E9, R-VHDXM, R-K0SBY, R-MX1T3, R-PM4WD. The descriptions of `retry_host` and
`retrying_a_retired_host_respawns_its_actor_and_reconnects` in `crates/farhelm-helm/src/hosts.rs`, and of `retry_now` in
`manager.rs`, say that a crashed host would otherwise stay dark or unreachable permanently. It would until something
else synced the registry. Correct only that. The outcome's assessment also says that Retry clears "shutdown marks".
`nudge_now` and `revive` clear only the saved sign-in wait and save nothing else, so the text names only that.

**PR 14, checks share their places.** `plan_slots` in `crates/farhelm-helm/src/provisioning/service.rs` holds four
places for probes and planning checks, and automatic updates' planning uses them too. Not built: a separate place for
that planning. Rules: R-5PK8W, R-WWEPC, R-R4XDT.

**PR 15, the Linux title bar.** `crates/gui/farhelm-gui/src/desktop/linux_title_bar.rs` calls the bar "a deviation from
R-ZF97Y", and `title_band.rs` beside it quotes that rule's old text. Point both at the new rule. The drawing code stays.
Get the new rule's ID with `scripts/spec-for new-id`. Rules: R-ZF97Y, R-N25GD, R-RKT1Z, R-1Q5TH, the new rule.

Uncertain: whether any real microphone needs more than five seconds after macOS reports that recording started, and how
the drawn title bar behaves on every Linux desktop. Neither changes a text here.

## PR stack

| #  | Bookmark                         | Findings                                                                                                                                                                                                                         | Lines | Rule files                                                                                                                |
| -- | -------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----- | ------------------------------------------------------------------------------------------------------------------------- |
| 1  | `stalled-network-drive`          | `hung-checkout-mount-blocks-host-startup`                                                                                                                                                                                        | 20    | `CONTRACT/global.md`                                                                                                      |
| 2  | `update-of-a-silent-host`        | `update-installs-on-unverified-silent-host`                                                                                                                                                                                      | 25    | `crates/farhelm-helm/src/provisioning/CONTRACT.md`                                                                        |
| 3  | `rename-during-agent-removal`    | `agent-host-remove-rename-rules-disagree`                                                                                                                                                                                        | 20    | `crates/farhelm-helm/src/manager/CONTRACT.md`, `CONTRACT/agent-cli-launch.md`                                             |
| 4  | `uninstall-and-unseen-app`       | `uninstall-stops-supervisor-before-noticing-app`                                                                                                                                                                                 | 35    | `CONTRACT/install-local.md`, `crates/farhelm/src/uninstall/CONTRACT.md`                                                   |
| 5  | `match-host-with-tailscale`      | `tailscale-mode-skips-match-host-blocks`                                                                                                                                                                                         | 15    | `crates/farhelm-helm/src/client/CONTRACT.md`                                                                              |
| 6  | `accepted-replies-list`          | `trailing-r-jc44e-omits-uninstall-and-ssh-202-handoffs`                                                                                                                                                                          | 10    | `crates/farhelm-helm/CONTRACT.md`                                                                                         |
| 7  | `hosts-panel-rules`              | `trailing-too-new-host-hover-drops-protocol-version`, `always-update-rule-describes-missing-save`, `step-explanation-rules-contradict`, `progress-rule-cites-removed-check`, `attention-rule-lists-unrecognized-omits-ownership` | 65    | `CONTRACT/hosts-ui.md`, `crates/gui/farhelm-gui/src/hosts/INTERNALS.md`, `crates/farhelm-helm/src/tensorlake/CONTRACT.md` |
| 8  | `maximized-window-reopens`       | `unfitting-frame-reopens-maximized`                                                                                                                                                                                              | 30    | `CONTRACT/desktop-chrome-and-ui.md`, `crates/farhelm-desktop/INTERNALS.md`                                                |
| 9  | `installer-order-and-links`      | `changed-installation-refusal-claims-no-changes`, `installer-recovery-order-rules-contradict`, `installer-follows-linked-applications-folder`                                                                                    | 40    | `SHARED/updater-installer.md`, `crates/farhelm-supervisor/src/installation/INTERNALS.md`                                  |
| 10 | `session-given-up-on`            | `trailing-refused-host-unknown-product-spec-conflict`                                                                                                                                                                            | 20    | `CONTRACT/durability-and-upgrades.md`, `CONTRACT/agent-integration.md`, `CONTRACT/session-status-row.md`                  |
| 11 | `slow-microphone`                | `slow-microphone-refused-after-five-seconds`                                                                                                                                                                                     | 20    | `CONTRACT/voice-dictation.md`, `crates/gui/farhelm-gui/src/voice/CONTRACT.md`                                             |
| 12 | `credential-not-delivered-words` | `undelivered-credential-wording-drift`                                                                                                                                                                                           | 10    | `CONTRACT/environments-recipes.md`                                                                                        |
| 13 | `retry-and-host-sync`            | `retry-rules-misstate-respawn-and-writes`                                                                                                                                                                                        | 20    | `crates/farhelm-helm/src/manager/CONTRACT.md`, `crates/farhelm-helm/src/manager/INTERNALS.md`                             |
| 14 | `checks-share-their-places`      | `trailing-r-5pk8w-still-promises-probe-isolation`                                                                                                                                                                                | 10    | `crates/farhelm-helm/src/provisioning/CONTRACT.md`                                                                        |
| 15 | `linux-title-bar`                | `linux-title-bar-missing-from-spec`                                                                                                                                                                                              | 35    | `CONTRACT/desktop-chrome-and-ui.md`                                                                                       |

The PRs don't build on each other.

## Dependencies

- `hosts-reconnect-with-reasons.md`: its PR 9 adds a limit to R-0AYHN, the rule PR 2 changes. This is a rule about
  trust, and the maintainer approves the two texts as one.
- `ssh-sign-in-completes.md`: its PR 5 rewrites R-4B4CD, the rule PR 5 changes, summary and detail.

`hosts-reconnect-with-reasons` itself waits for `host-updates-land-safely`, so this plan does too.

Shared text, in either order. Keep the other plan's words and make only this plan's change:

- R-JC44E: `containers-leave-nothing-behind` adds a container host's address change to both lists.
- R-A2A3P: `bulk-actions-cover-what-you-see` adds the same sentence as PR 10, with what Delete then asks. Whichever
  comes second keeps one sentence that says both.
- R-4MQ7F: `bulk-actions-cover-what-you-see`, `files-arrive-whole` and `voice-stops-and-sends` change other sentences.
  `direct-agent-codex` PR 5 also edits this rule and gives no text; it may touch the sentence about the last known
  status. Keep its words and add only the exception for a host refused for good.
- R-2P4J5 and R-22S1P: `keep-dictated-speech` rewrites much of both, and `voice-stops-and-sends` adds to R-22S1P. PR
  11's words say when a microphone has failed, not what becomes of the recording, so they fit before and after.
- R-38S1R: `host-updates-land-safely` lists it under "Must honor" as "plan explanations stay out of the progress". That
  is the reading PR 7 corrects, and its work doesn't depend on it. In either order R-38S1R as written here applies.
- `host-uninstall-is-complete`, `status-follows-the-agent` and `tests-helm-connections` rely on rules changed here or
  change rules beside them. No text collides.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/rules-hosts-and-app`: after claiming the plan, find its directory with
`cargo xtask records path plan/rules-hosts-and-app`, then invoke the `agent-resumeable` skill with that file's absolute
path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the version-control
state first. If it does not exist, this is a fresh start.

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
when it resumes, never on another plan's PRs. Bookmarks are `plan/rules-hosts-and-app/<nn>-<short-name>`. Never mark a
PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking a
correction on top.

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
`farhelm-plan-rules-hosts-and-app-watchdog.json` in the parent directory of the executing checkout, never in the record.
Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch directory, and any
build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run its `check` before
every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-SMCM7, R-F64VS, R-4DGJ9: a changed decision of the maintainer is recorded in the history, and the rules that depend
  on it are brought in line.
- R-QQNRA, R-C77XD, R-S4PS3, R-2N1JJ, R-CZJE4: checkouts on NFS stay supported, waits caused by a hung filesystem fall
  under R-DCCV6, and a broken host never stops the helm.
- R-XDD1K, R-CDH7S, R-8A7GJ: what a supervisor does between binding its socket and accepting survives a kill, the app
  waits for a silent one of its own, and a refused launch says why.
- R-W3F3H, R-NEN0F, R-PHV9M: an identity is recorded only where none is, and Update starts from the entry's recorded
  paths.
- R-M6FBY, R-HK5RP, R-4QT1V, R-GRY51, R-G8CKR, R-NQMYN, R-BN9KY: when the credentials, tunnels and permissions chosen
  for a host apply to it, and that only adopting another identity resets them.
- R-DMXPN, R-36WYV, R-V0PFN, R-QPEP8: a supervisor with another protocol version can still be updated, and what Update
  does check on a silent host stays as written.
- R-N4JZD, R-PQVVZ: an agent's host change is tied to the destination the card showed.
- R-TN1R7, R-KRH2Q, R-NZQBG, R-YHVRD, R-CR8RW: a refusal after the supervisor stop says so, the app holds the lock of
  its version, uninstall reads those locks, and it ends no session.
- R-697Z8, R-4MCFN, R-NNPAG, R-NJQCK, R-BEPD8, R-0SAFR, R-ZV7F9, R-EJ6ZB: how uninstall locks, refuses and reports, and
  that links never redirect a removal.
- R-GD5AH, R-7NVTN: `docs/install_uninstall.md` changes only with behavior, and no start-up sweep or lock is added.
- R-R70J7, R-FQ3VN, R-8NGCK: SSH settings govern reaching a host, and Tailscale's keys are checked.
- R-ZAP99, R-V13MW, R-MQHGT, R-BN33Z, R-6EA17, R-MBSGY: which replies are accepted ones, and when a sign-in question
  opens.
- R-WWEPC, R-R4XDT: the limits across all hosts, and the separate place for automatic updates.
- R-K0SBY, R-MX1T3, R-PM4WD, R-VHDXM: a saved wait for a sign-in ends on Retry, a replaced connection keeps its hold,
  and what a retired connection is.
- R-CM77P, R-B2292, R-898GY, R-Q69SB, R-3Z04J, R-J2DFA, R-9ZQ3Y, R-XJVWX, R-X9NQB, R-EQYJ5, R-2CZJV, R-9Z36J, R-S21X7,
  R-GR876: what the Hosts panel, its hover card and the attention list show.
- R-N25GD, R-A373P, R-R7VWC, R-CXWY8, R-3P5K0, R-M9CM3, R-4DY53, R-DQP79, R-63YFC, R-TFCB6, R-TWR1P, R-656ZK, R-RKT1Z,
  R-NHE74, R-1Q5TH: the Mac title band, the notices window, the page behind a dialog, the smallest window size, and how
  a saved frame is restored.
- R-3BARK, R-1172X, R-MGK8H, R-VVXST, R-EZ49S, R-ZM85R, R-B7QRR, R-3WG6J: recovery comes before inspection, under the
  installation lock.
- R-N0Z5E, R-BDDCN, R-PR742, R-8F034, R-NDD3T, R-ZXCRA, R-D30DP, R-RATX7, R-2FVZK: when an unknown status is lasting,
  and what a row then shows.
- R-PPJJJ, R-AM9XZ, R-MC1DX, R-EF4P7, R-06NS4: choosing and retrying a microphone, with earlier speech kept after a
  failed switch, the hold on a sandbox, and the limit on audio.
- R-JTP60, R-4G1V6, R-JP9V3, R-XT92Q: a save whose delivery failed shows the failures and never the secret.

### Must change

"Current" is the text on main, except where an entry names a plan that lands first. An `enforced_by` line stays unless
an entry says otherwise. New `enforced_by` entries take the `test:` prefix that the file uses.

**R-DCCV6**, `CONTRACT/global.md`, PR 1. Settled by the outcome; the maintainer approves the exact text with the plan
(`CONTRACT/global.md`, category 2). The outcome names the rule and says what to add. The sentence about the app refusing
to open follows from the maintainer's answer of 2026-12-24.

- Current summary: "Each host's local filesystem is assumed healthy: I/O errors, hangs or a full disk may fail or halt
  that host, even losing durable state, with no recovery machinery added (one exception in detail: a directly integrated
  agent's failed Restart whose undo cannot be saved); a remote host's broken filesystem still never freezes or breaks
  the helm or stops it serving other hosts, except that for a malicious or arbitrarily broken host R-S4PS3 supersedes
  this."
- Proposed summary: "Each host's local filesystem is assumed healthy: I/O errors, hangs or a full disk may fail or halt
  that host, even losing durable state, with no recovery machinery added (one exception in detail: a directly integrated
  agent's failed Restart whose undo cannot be saved); a network drive that holds checkouts and has stopped responding
  may likewise keep that host unreachable (in detail); a remote host's broken filesystem still never freezes or breaks
  the helm or stops it serving other hosts, except that for a malicious or arbitrarily broken host R-S4PS3 supersedes
  this."
- Current detail: "It applies to every supervisor host and to the machine running the helm. Do not add complexity to
  recover from or bound those problems solely to keep the affected host making progress; the outcomes are accepted, not
  defects. A full disk is included, and accepted outcomes include losing durable state, such as a Resume offer whose
  restoration after a failed Restart with also fails.

  One case is not accepted: when a directly integrated agent's Restart fails and undoing it cannot be saved, the session
  keeps its old conversation, can still be opened while that supervisor runs, and can be stopped and restarted once the
  database accepts writes again. If the supervisor restarts first, the session can no longer be opened or stopped, only
  restarted, replaced or deleted, and that Restart still brings the conversation back
  (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-BQ832).

  The boundary is host isolation: requests involving the affected host may fail or remain pending, but the helm must
  otherwise continue to function. The allowance concerns filesystem errors and hangs, not ordinary cancellation or
  disconnection while the filesystem is healthy, which keep their own requirements. For a malicious or arbitrarily
  broken host, R-S4PS3 supersedes this availability guarantee; the protections against corrupting the helm's state or
  affecting other hosts' security or data still apply."
- Proposed detail: "It applies to every supervisor host and to the machine running the helm. Do not add complexity to
  recover from or bound those problems solely to keep the affected host making progress; the outcomes are accepted, not
  defects. A full disk is included, and accepted outcomes include losing durable state, such as a Resume offer whose
  restoration after a failed Restart with also fails.

  A network drive that holds checkouts and has stopped responding is covered too, although another machine serves it.
  Checkouts on such a drive are supported (R-QQNRA), but not while it doesn't respond. A supervisor that starts then may
  have to wait for the drive before it accepts connections, for example when the drive holds a prepared checkout or a
  folder whose removal was not finished. The whole host then stays unreachable, including sessions that don't use the
  drive, until the drive responds. On the machine the app runs on, Farhelm itself may then refuse to open, because it
  waits for its own supervisor first, so no host can be reached through it until the drive responds.

  Why that is accepted: it takes a drive that stops responding and a supervisor restart at the same time, and the host
  recovers once the drive responds.

  One case is not accepted: when a directly integrated agent's Restart fails and undoing it cannot be saved, the session
  keeps its old conversation, can still be opened while that supervisor runs, and can be stopped and restarted once the
  database accepts writes again. If the supervisor restarts first, the session can no longer be opened or stopped, only
  restarted, replaced or deleted, and that Restart still brings the conversation back
  (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, R-BQ832).

  The boundary is host isolation: requests involving the affected host may fail or remain pending, but, apart from the
  app not opening as described above, the helm must otherwise continue to function. The allowance concerns filesystem
  errors and hangs, not ordinary cancellation or disconnection while the filesystem is healthy, which keep their own
  requirements. For a malicious or arbitrarily broken host, R-S4PS3 supersedes this availability guarantee; the
  protections against corrupting the helm's state or affecting other hosts' security or data still apply."

**R-0AYHN**, `crates/farhelm-helm/src/provisioning/CONTRACT.md`, PR 2. Settled by the outcome; the maintainer approves
the exact text with the plan (a trust decision, category 1). The outcome names the rule and says what to add. The
sentence about an entry without a recorded identity follows from the maintainer's answer of 2026-12-24. The current text
is the one `hosts-reconnect-with-reasons` PR 9 leaves. New title, for "What a forged skewed hello gains": "What a
machine Update can't identify gains".

- Current summary: "Any peer can send a wrong-protocol hello and so skip Update's identity checks; that cost is accepted
  within the bounds in detail."
- Proposed summary: "Update can't check which machine it reaches when nothing answers there, or when the answer is a
  wrong-protocol hello, which any peer can send. It then acts on whatever machine the entry reaches. That is accepted:
  the update itself gives away no more than the bounds in detail allow, but an entry with no recorded identity then
  takes that machine's identity and gives it what the user set up for the host, credentials included."
- Current detail: "Nothing in a skewed hello proves the peer is old: any process at the ssh destination can send a
  wrong-protocol hello, and doing so exempts it from the identity checks a healthy peer faces at update planning and
  confirmation. What such a peer gains is bounded, and these bounds must hold:

  - the update pushes payloads to it (it learns nothing from the helm beyond the binaries) at paths it named;
  - ssh host-key verification is not weakened anywhere in this flow;
  - an owner it reports is kept as a checked four-character tag on that host's own entry, where it only holds back
    automatic updates and is named in Hosts; an identity it reports is only compared with the recorded one, and a
    difference holds back automatic updates too;
  - adoption after the update still runs the full hello, so a wrong identity freezes the host as identity-mismatch and
    fails the run at attach rather than being taken over.

  Why: the alternative, demanding identity proof an old peer cannot give, is not a mitigation; it is the bug the skew
  outcome exists to fix."
- Proposed detail: "Nothing in a skewed hello proves the peer is old: any process at the ssh destination can send a
  wrong-protocol hello, and doing so exempts it from the identity checks a healthy peer faces at update planning and
  confirmation.

  A host where nothing answers skips the same checks: a supervisor that isn't running can't say which installation it
  is. If the entry's address now leads to another machine, Update installs and starts Farhelm there without saying that
  it couldn't recognize the machine.

  In both cases, once the user starts an Update, only the end of the run can find a wrong identity, and only if the
  entry has one recorded. If it has none, this is an ordinary first contact: the entry takes the new machine's identity
  (R-W3F3H), and that machine then gets what the entry's host would get. That includes the credentials (R-HK5RP) and
  outbound tunnels (R-4QT1V) the user chose for it, and the entry's permissions (R-G8CKR).

  What a machine gains from the update itself is bounded, and these bounds must hold in both cases:

  - the update pushes payloads to it (it learns nothing from the helm beyond the binaries), at paths it named or, where
    nothing answers, at the paths the entry records or the standard ones;
  - ssh host-key verification is not weakened anywhere in this flow;
  - an owner it reports is kept as a checked four-character tag on that host's own entry, where it only holds back
    automatic updates and is named in Hosts; an identity it reports is only compared with the recorded one, and a
    difference holds back automatic updates too;
  - adoption after the update still runs the full hello, so an identity other than the recorded one freezes the host as
    identity-mismatch and fails the run at attach rather than being taken over.

  Why: the alternative, demanding identity proof an old peer cannot give, is not a mitigation; it is the bug the skew
  outcome exists to fix. Refusing a host where nothing answers would likewise take Update away from the hosts it should
  repair. SSH's own host-key check normally stops an unknown machine, and Update writes only Farhelm's own files."

**R-ZC715**, `crates/farhelm-helm/src/manager/CONTRACT.md`, PR 3. Settled by the outcome; the maintainer approves the
exact text with the plan (approvals, category 1). The outcome gives the correction, and R-4H358's detail and R-N4JZD
already say it.

- Current summary: "After an agent's host edit or remove is allowed, the helm re-reads the row under the GUI writers'
  locks, refuses if the destination or a shown field changed, and writes while still holding them."
- Proposed summary: "After an agent's host edit or remove is allowed, the helm re-reads the row under the GUI writers'
  locks, refuses if the destination changed or, for an edit, a field the card shows changing did, and writes while still
  holding them."
- Current detail: "Beyond R-4H358 (an agent's approved host change is refused if the host was retargeted or a shown
  field changed while it waited): `hosts::edit_identity_checked` and `hosts::remove_host_checked` read the row again
  under the locks the GUI's writers of the same fields take, refuse if the destination, or a field the card showed,
  changed during the wait, and otherwise write while still holding them, through the cores the settings dialog's and the
  hosts panel's routes share (`write_alias_locked`, `write_appearance_locked`, `forget_host_locked`)."
- Proposed detail: "Beyond R-4H358 (what makes the helm refuse an agent's approved host change):
  `hosts::edit_identity_checked` and `hosts::remove_host_checked` read the row again under the locks the GUI's writers
  of the same fields take, refuse if the destination changed during the wait, and otherwise write while still holding
  them, through the cores the settings dialog's and the hosts panel's routes share (`write_alias_locked`,
  `write_appearance_locked`, `forget_host_locked`). An edit is also refused if a field its card shows changing was
  changed during the wait. A removal compares only the destination, so a rename doesn't stop it."

**R-4H358**, `CONTRACT/agent-cli-launch.md`, PR 3. Settled by the outcome; the maintainer approves the exact text with
the plan (approvals, category 1), for the same reason. The detail stays.

- Current summary: "A host edit or remove is refused if the host was retargeted, or a shown field changed in the GUI,
  while its card waited (even just after Allow)."
- Proposed summary: "A host edit or remove is refused if the host was retargeted while its card waited (even just after
  Allow). An edit is also refused if a field its card shows changing was changed in the GUI meanwhile; a removal
  compares only the destination."

**R-VXAVN**, `CONTRACT/install-local.md`, PR 4. Settled by the outcome; the maintainer approves the exact text with the
plan (a guard on a destructive action, category 1). The outcome gives the narrower promise. `enforced_by` gains
`crates/farhelm/src/uninstall.rs::a_refusal_after_the_stop_says_the_supervisor_was_stopped`.

- Current summary: "The supervisor stop happens only after confirmation and after an open app is ruled out; `--dry-run`
  lists it without doing it."
- Proposed summary: "The supervisor stop happens only after confirmation, and after ruling out an open app that uses one
  of the two data folders uninstall knows (another app is noticed after the stop at the earliest, in detail);
  `--dry-run` lists it without doing it."
- Current detail: "An uninstall that refuses because the app is open stops nothing."
- Proposed detail: "The two folders are the default one and the one the shell selects. An uninstall that finds an app
  open on either stops nothing.

  Accepted gap: an app opened with another data folder, or one that is only just starting, is not noticed before the
  supervisor stop. If it holds the version of Farhelm it runs (R-NZQBG says when it does), uninstall notices it then,
  refuses and removes nothing. If it had stopped a supervisor, it says so and says that opening Farhelm starts it again
  (R-TN1R7). This does not cover an app that holds no such lock.

  Why that is accepted: the message says what happened, no session ends, and opening Farhelm recovers."

**R-VNP95**, `crates/farhelm/src/uninstall/CONTRACT.md`, PR 4. Settled by the outcome; the maintainer approves the exact
text with the plan (the same guard), for the same reason.

- Current summary: "macOS uninstall first takes the helm locks of both state directories, before the re-check, so an
  open app refuses it with nothing stopped."
- Proposed summary: "macOS uninstall first takes the helm locks of the two state directories it knows, before the
  re-check, so an app open on either refuses it with nothing stopped."
- Current detail: "Beyond R-KRH2Q (macOS uninstall reads the state-directory locks): the runtime locks are taken in two
  steps because a supervisor the desktop app started can outlive the app, and uninstall stops it. The two state
  directories are the one the shell selects and the default one, which the app uses whatever the shell says; an open app
  holds its helm's lock."
- Proposed detail: "Beyond R-KRH2Q (macOS uninstall reads the state-directory locks): the runtime locks are taken in two
  steps because a supervisor the desktop app started can outlive the app, and uninstall stops it. The two state
  directories are the one the shell selects and the default one, which an app opened from Finder or the Dock uses
  whatever the shell says; an open app holds its helm's lock.

  An app that holds neither lock is R-VXAVN's accepted gap: at most its version lock shows it, and uninstall tests that
  after the supervisor stop (R-TN1R7)."

**R-4B4CD**, `crates/farhelm-helm/src/client/CONTRACT.md`, PR 5. Settled by the outcome; the maintainer approves the
exact text with the plan, as a new accepted limit on how Farhelm signs in to a host. The outcome gives it. The current
text is the one `ssh-sign-in-completes` PR 5 leaves.

- Current summary: "With Tailscale on, each SSH boundary resolves the peer with a bounded local
  `tailscale status --json` (planning a setup, Update or Uninstall prepares it once for its commands, and confirmation
  once for the run's, R-HG9BC) and reaches userspace peers via `tailscale nc` (falling back to
  `~/Applications/Tailscale.app/Contents/MacOS/Tailscale` then `/Applications/Tailscale.app/Contents/MacOS/Tailscale` on
  macOS and unconditionally setting `TAILSCALE_BE_CLI=1` on every Tailscale child), and OpenSSH verifies the host key
  against a private known-hosts snapshot under the helm's state directory."
- Proposed summary: "With Tailscale on, each SSH boundary resolves the peer with a bounded local
  `tailscale status --json` (planning a setup, Update or Uninstall prepares it once for its commands, and confirmation
  once for the run's, R-HG9BC) and reaches userspace peers via `tailscale nc` (falling back to
  `~/Applications/Tailscale.app/Contents/MacOS/Tailscale` then `/Applications/Tailscale.app/Contents/MacOS/Tailscale` on
  macOS and unconditionally setting `TAILSCALE_BE_CLI=1` on every Tailscale child), and OpenSSH verifies the host key
  against a private known-hosts snapshot under the helm's state directory. A `Match host` block that names the host
  doesn't apply then (accepted, in detail)."
- Current detail: "Beyond R-8NGCK and R-FQ3VN (the helm resolves a Tailscale host through Tailscale on its own machine
  and checks its key against Tailscale's advertised keys): enabling the bit makes each SSH boundary prepare its access
  from a bounded local `tailscale status --json` request. Setup, Update and Uninstall are the exception. Planning
  prepares the access once for its own commands, and confirmation prepares it once more for all of the run's (R-HG9BC).
  A sign-in that planning starts, and the sessions connection that ends a setup or Update, still prepare their own.
  Discovery checks `PATH` for `tailscale` and, on macOS, falls back to
  `~/Applications/Tailscale.app/Contents/MacOS/Tailscale` (when `HOME` is set to a non-empty absolute path) and then
  `/Applications/Tailscale.app/Contents/MacOS/Tailscale`, matching Apple's standard user-before-local Applications
  domain precedence. OpenSSH receives the resolved address and verifies the host key against an immutable, private
  known-hosts snapshot under the helm's state directory. OpenSSH still reads its config for credentials and ports. In
  Tailscale's userspace networking mode, OpenSSH reaches the peer through `tailscale nc`. Every Tailscale child
  invocation (`status --json` and `nc`) unconditionally sets `TAILSCALE_BE_CLI=1`, regardless of whether the executable
  came from `PATH` or the macOS app-bundle fallback and independent of login-shell `PATH` discovery, so a unified macOS
  `Tailscale.app` binary runs in CLI mode without a wrapper or terminal variables."
- Proposed detail: "Beyond R-8NGCK and R-FQ3VN (the helm resolves a Tailscale host through Tailscale on its own machine
  and checks its key against Tailscale's advertised keys): enabling the bit makes each SSH boundary prepare its access
  from a bounded local `tailscale status --json` request. Setup, Update and Uninstall are the exception. Planning
  prepares the access once for its own commands, and confirmation prepares it once more for all of the run's (R-HG9BC).
  A sign-in that planning starts, and the sessions connection that ends a setup or Update, still prepare their own.
  Discovery checks `PATH` for `tailscale` and, on macOS, falls back to
  `~/Applications/Tailscale.app/Contents/MacOS/Tailscale` (when `HOME` is set to a non-empty absolute path) and then
  `/Applications/Tailscale.app/Contents/MacOS/Tailscale`, matching Apple's standard user-before-local Applications
  domain precedence. OpenSSH receives the resolved address and verifies the host key against an immutable, private
  known-hosts snapshot under the helm's state directory. OpenSSH still reads its config for credentials and ports, with
  one accepted limit: Farhelm passes the peer's address as `HostName`, and OpenSSH compares `Match host` with that
  address. A `Match host` block written for the host's name then doesn't apply, so sign-in can fail or use the wrong
  user name, port or key. `Host` and `Match originalhost` blocks compare the name as entered and still apply. In
  Tailscale's userspace networking mode, OpenSSH reaches the peer through `tailscale nc`. Every Tailscale child
  invocation (`status --json` and `nc`) unconditionally sets `TAILSCALE_BE_CLI=1`, regardless of whether the executable
  came from `PATH` or the macOS app-bundle fallback and independent of login-shell `PATH` discovery, so a unified macOS
  `Tailscale.app` binary runs in CLI mode without a wrapper or terminal variables.

  Why that limit is accepted: such blocks are uncommon, and writing the block as `Host` or `Match originalhost` avoids
  it."

**R-JC44E**, `crates/farhelm-helm/CONTRACT.md`, PR 6. Follows from the outcome. `containers-leave-nothing-behind` PR 9
adds a container host's address change to both lists. If it landed first, keep its words: that change is one more
command that can hand over a pending sign-in.

- Current summary: "Only provisioning, host update, recipe builds, environment session creates and Podman probe
  refreshes use the accepted form; every other command bounds its host wait, including environment lifecycle and Delete
  (R-BN33Z, R-6EA17), which carry on after a bounded reply."
- Proposed summary: "Only provisioning, host update, host uninstall, recipe builds, environment session creates, Podman
  probe refreshes and a reply that hands over a pending SSH sign-in (R-V13MW, R-MQHGT) use the accepted form; every
  other command bounds its host wait, including environment lifecycle and Delete (R-BN33Z, R-6EA17), which carry on
  after a bounded reply."
- Current detail: "The accepted form is for commands that admit background work or whose normal duration can exceed the
  host-wait bound: provisioning, host update, recipe builds, sandbox and container (environment) session creates, and
  Podman probe refreshes (`POST /api/hosts/{id}/podman-probe`, R-EKE6Y), a request that only schedules a background
  check. Environment Suspend, Resume and Stop and suspend (R-BN33Z), environment Delete and its retry (R-6EA17),
  leftover cleanup and Delete (R-7XK88, R-A7P8K) and recipe Delete (R-4PAYJ) also carry on in the background, but answer
  with a bounded reply, which the maintainer prefers (R-6EA17)."
- Proposed detail: "The accepted form is for commands that admit background work or whose normal duration can exceed the
  host-wait bound: provisioning, host update, a confirmed host uninstall, recipe builds, sandbox and container
  (environment) session creates, and Podman probe refreshes (`POST /api/hosts/{id}/podman-probe`, R-EKE6Y), a request
  that only schedules a background check. A command that needs an SSH sign-in before it can plan also answers this way,
  naming the pending sign-in (R-V13MW lists them, and R-MQHGT says when the question may open). Environment Suspend,
  Resume and Stop and suspend (R-BN33Z), environment Delete and its retry (R-6EA17), leftover cleanup and Delete
  (R-7XK88, R-A7P8K) and recipe Delete (R-4PAYJ) also carry on in the background, but answer with a bounded reply, which
  the maintainer prefers (R-6EA17)."

**R-5PK8W**, `crates/farhelm-helm/src/provisioning/CONTRACT.md`, PR 14. Settled by the outcome; the maintainer approves
the exact text with the plan: the maintainer approved this rule's separate budget on 2026-12-13. That approval never
covered probes, so the summary comes in line with it, with the detail and with R-WWEPC. The outcome gives the
correction.

- Current summary: "Provisioning bounds concurrent runs and planning probes across the fleet with background automatic
  updates kept in a separate 1-host-at-a-time budget (R-R4XDT) so automatic updates cannot starve interactive setups,
  manual updates, uninstalls, probes or environment session launches; a scan's admission takes the automatic slot or
  declines like a busy host, consuming no attempt, while an update whose sign-in check has just succeeded (normally on
  the user's answer) starts beside a taken slot (in detail)."
- Proposed summary: "Provisioning bounds concurrent runs and planning probes across the fleet with background automatic
  updates kept in a separate 1-host-at-a-time budget (R-R4XDT) so automatic updates cannot starve interactive setups,
  manual updates, uninstalls or environment session launches; a scan's admission takes the automatic slot or declines
  like a busy host, consuming no attempt, while an update whose sign-in check has just succeeded (normally on the user's
  answer) starts beside a taken slot (in detail)."

**R-2K0SM**, `crates/farhelm-helm/src/manager/CONTRACT.md`, PR 13. Follows from the outcome. `enforced_by` gains
`crates/farhelm-helm/src/manager.rs::a_retry_reaches_an_actor_a_registry_sync_respawned_frozen`.

- Current summary: "Retry reports whether it found the host, and retrying a retired host respawns its actor from the
  current row; nothing else restarts a retired actor."
- Proposed summary: "Retry reports whether it found the host, and retrying a retired host respawns its actor from the
  current row. Any registry sync respawns it too. No timer looks for retired actors."
- Current detail: "Why: without it an actor that panicked would leave its host permanently dark."
- Proposed detail: "Why: without it an actor that panicked would leave its host dark until something else happened to
  sync the registry."

**R-VW8VG**, `crates/farhelm-helm/src/manager/CONTRACT.md`, PR 13. Follows from the outcome. The summary stays.

- Current detail: "Add, retarget, remove, adopt, configuration import and outbound tunnel changes (R-4QT1V) commit
  before the manager updates the actors. Retry writes nothing and only converges the actor (R-2K0SM)."
- Proposed detail: "Add, retarget, remove, adopt, configuration import and outbound tunnel changes (R-4QT1V) commit
  before the manager updates the actors. Retry changes no host configuration. The user's Retry clears the host's saved
  wait for a sign-in (R-K0SBY, R-MX1T3) and then converges the actor (R-2K0SM)."

**R-DG7E9**, `crates/farhelm-helm/src/manager/INTERNALS.md`, PR 13. Follows from the outcome: it cites R-2K0SM for a
retry only, but a registry sync gives a retired actor's replacement a fresh active window too.

- Current summary: "A re-probe is a single attempt that keeps the host's current state; a fresh active window comes only
  where something changed: startup, losing a live connection, resolving a freeze, host edits (R-H7FQC), provisioning
  attach, retrying a retired actor (R-2K0SM), an environment Resume, or a hold released with a fresh retry (R-TYBE0)."
- Proposed summary: "A re-probe is a single attempt that keeps the host's current state; a fresh active window comes
  only where something changed: startup, losing a live connection, resolving a freeze, host edits (R-H7FQC),
  provisioning attach, replacing a retired actor (R-2K0SM), an environment Resume, or a hold released with a fresh retry
  (R-TYBE0)."
- Current detail: "The two regimes are distinct rather than one repeating ladder. A fresh active window is granted only
  where something changed: startup, losing a live connection, resolving a freeze, editing a host's connection fields
  (R-H7FQC), provisioning's attach after starting or restarting a supervisor, retrying a retired actor (R-2K0SM), a
  successful environment Resume, and releasing a hold that asks for a fresh retry: a failed removal or environment
  delete (R-TYBE0), a failed suspend or resume, a Tailscale SSH mode change, a retarget whose reconcile failed, and
  Tensorlake provisioning steps.

  Why: an entry unreachable overnight reads as unreachable instead of flickering into "connecting" every 45 seconds."
- Proposed detail: "The two regimes are distinct rather than one repeating ladder. A fresh active window is granted only
  where something changed: startup, losing a live connection, resolving a freeze, editing a host's connection fields
  (R-H7FQC), provisioning's attach after starting or restarting a supervisor, replacing a retired actor (R-2K0SM), a
  successful environment Resume, and releasing a hold that asks for a fresh retry: a failed removal or environment
  delete (R-TYBE0), a failed suspend or resume, a Tailscale SSH mode change, a retarget whose reconcile failed, and
  Tensorlake provisioning steps.

  Why: an entry unreachable overnight reads as unreachable instead of flickering into "connecting" every 45 seconds."

**R-15A3P**, `CONTRACT/hosts-ui.md`, PR 7. Follows from the outcome.

- Current summary: "A supervisor newer than the helm (a newer build on the same protocol, or a higher protocol) reads
  `Too new`, gets no Update, and its hover names both versions and protocols."
- Proposed summary: "A supervisor newer than the helm (a newer build on the same protocol, or a higher protocol) reads
  `Too new`, gets no Update, and its hover names both versions, and both protocols when they differ."
- Current detail: "A host whose supervisor is newer than the helm, by a newer build on the same protocol or a higher
  protocol version, says `Too new` instead, is not offered Update, and its hover names the host's version, the helm's,
  and their protocol versions."
- Proposed detail: "A host whose supervisor is newer than the helm, by a newer build on the same protocol or a higher
  protocol version, says `Too new` instead, is not offered Update, and its hover names the host's version and the
  helm's. It adds their protocol versions only when they differ."

**R-4NQ49**, `CONTRACT/hosts-ui.md`, PR 7. Follows from the outcome. The summary stays.

- Current detail: "While **Update remote hosts automatically** is off and at least one displayed row offers Update, the
  attention header also offers **Always update**. It requests the same displayed hosts as Update all, then turns that
  preference on using Settings' optimistic save, newest-choice rollback and corrective read. Its tooltip explains that
  later updates install without asking and that Settings → Hosts changes the choice."
- Proposed detail: "While **Update remote hosts automatically** is off and at least one displayed row offers Update, the
  attention header also offers **Always update**. It requests the same displayed hosts as Update all, then saves that
  preference once. The preference shows as on once it is stored, not before (R-898GY), and a failed save is reported
  (R-Q69SB). Its tooltip explains that later updates install without asking and that Settings → Hosts changes the
  choice."

**R-EZSBF**, `crates/gui/farhelm-gui/src/hosts/INTERNALS.md`, PR 7. Follows from the outcome. Settles both
`step-explanation-rules-contradict.md` and `progress-rule-cites-removed-check.md`.

- Current summary: "Only the Prepare snapshot step's waiting explanation is copied from `PlanStep` into live progress
  (R-38S1R); it also shows in the plain confirmation, both expanded and folded views draw it as peer text, and its
  displayed geometry counts in movement equality."
- Proposed summary: "The Hosts row's step list, expanded or folded, shows only the Prepare snapshot step's explanation,
  as peer text. The progress hover card shows every step's (R-CM77P), and so does the plain confirmation."
- Current detail: "Beyond R-B2292 (the Prepare snapshot explanation stays visible while waiting, including in folded
  progress), the explanation is part of `PlanStep`, copied into the plain confirmation and the live progress. Only this
  step's explanation enters live progress; ordinary setup, Update and Uninstall explanations stay confirmation detail
  (R-38S1R)."
- Proposed detail: "Beyond R-B2292 (the Prepare snapshot explanation stays visible while waiting, including in folded
  progress), every step's explanation is part of `PlanStep`, and the helm sends it with the plan and with the live
  progress (R-38S1R). Only the Hosts row's list leaves the others out.

  Why: the other explanations describe no wait, and would clutter every SSH setup there."

**R-38S1R**, `crates/farhelm-helm/src/tensorlake/CONTRACT.md`, PR 7. Follows from the outcome. The section has no text
besides `enforced_by`, which gains
`crates/gui/farhelm-gui/src/hosts/progress/card/tests.rs::the_card_shows_the_host_its_count_time_and_every_step` and
`crates/gui/farhelm-gui/src/hosts/tests.rs::the_step_list_explains_snapshot_preparation_and_no_other_step`. New title,
for "Which explanations enter progress": "Where step explanations show".

- Current summary: "Only the `prepare-snapshot` waiting explanation enters live progress; setup, Update and Uninstall
  explanations stay confirmation detail."
- Proposed summary: "The helm sends every step's explanation with the live progress. The app's Hosts row shows only the
  `prepare-snapshot` one (R-B2292); its progress hover card shows them all (R-CM77P)."

**R-JPHQX**, `CONTRACT/hosts-ui.md`, PR 7. Settled by the outcome; the maintainer approves the exact text with the plan:
the maintainer decided parts of this list on 2026-12-08, 2026-12-13 and 2026-12-19. None of those parts changes, and the
outcome gives the correction. The summary stays.

- Current detail: "Problem rows offer **Details**. The problem conditions are: Unreachable (worded **Unreachable,
  retrying**), Identity mismatch, Identity unverified, Duplicate, Retired, Unrecognized, a protocol skew without an
  available Update or with the host's higher protocol, **Credentials not delivered** on any host Farhelm delivers
  credentials to (an ordinary SSH host or an environment host), **Tunnels failed** on a connected ordinary SSH or
  environment host, an environment host's own trouble (**Resume failed**, **Stopped**, **Delete failed**), and an
  unacknowledged setup or Update warning, which reads **Setup or update needs attention**. A protocol skew whose
  required Update is on offer is an Update row (R-X9NQB), not a problem, even if **Credentials not delivered** or an
  unacknowledged setup or Update warning is also present; those warnings stay visible in Hosts details (and an
  unacknowledged setup or Update warning still keeps the row's amber edge and accessible status). An environment being
  destroyed is a working **Deleting** row, with no button (R-EQYJ5).

  Why: a sandbox or container a session owns has no avatar in the host rail, so the attention list is the main place its
  own trouble shows. An ordinary SSH host can also stay connected while its sessions lack the credentials or tunnels
  they need."
- Proposed detail: "Problem rows offer **Details**. Besides the SSH sign-in rows (R-9ZQ3Y), the problem conditions are:
  Unreachable (worded **Unreachable, retrying**), Identity mismatch, a host that another Farhelm owns (worded **Managed
  by another Farhelm**), Identity unverified, Duplicate, Retired (worded **Disconnected**), a protocol skew without an
  available Update or with the host's higher protocol, **Credentials not delivered** on any host Farhelm delivers
  credentials to (an ordinary SSH host or an environment host), **Tunnels failed** on a connected ordinary SSH or
  environment host, an environment host's own trouble (**Resume failed**, **Stopped**, **Delete failed**), and an
  unacknowledged setup or Update warning, which reads **Setup or update needs attention**. A protocol skew whose
  required Update is on offer is an Update row (R-X9NQB), not a problem, even if **Credentials not delivered** or an
  unacknowledged setup or Update warning is also present; those warnings stay visible in Hosts details (and an
  unacknowledged setup or Update warning still keeps the row's amber edge and accessible status). An environment being
  destroyed is a working **Deleting** row, with no button (R-EQYJ5).

  Why: a sandbox or container a session owns has no avatar in the host rail, so the attention list is the main place its
  own trouble shows. An ordinary SSH host can also stay connected while its sessions lack the credentials or tunnels
  they need."

**R-PQG7D**, `CONTRACT/desktop-chrome-and-ui.md`, PR 8. Follows from the outcome.

- Current summary: "The desktop app restores its last ordinary window rectangle and maximized state only when it fits a
  connected display; otherwise it opens at a safe centered size."
- Proposed summary: "The desktop app restores its last ordinary window rectangle only when it fits a connected display,
  and otherwise uses a safe centered size. A window closed maximized reopens maximized either way, unless the saved
  record is unusable."
- Current detail: "The app remembers its last ordinary window rectangle and whether it was maximized when it closed. On
  the next launch it restores that rectangle only when it fits on a currently connected display; otherwise it opens at a
  safe size centered on a current display."
- Proposed detail: "The app remembers its last ordinary window rectangle and whether it was maximized when it closed. On
  the next launch it restores that rectangle only when it fits on a currently connected display; otherwise it uses a
  safe size centered on a current display.

  A window that was maximized when it closed reopens maximized in both cases, with that rectangle or the safe size
  behind it for when the user restores the window. If the app can't use the saved record at all, the window opens at the
  safe size and not maximized.

  Why that is accepted on a smaller display: it does no harm, and one click changes it."

**R-81K6B**, `CONTRACT/desktop-chrome-and-ui.md`, PR 8. Follows from the outcome: the ordinary frame behind a maximized
window can now be the safe one. The section has no text besides `enforced_by`.

- Current summary: "On macOS a maximized window first appears zoomed, and Zoom returns it to its remembered ordinary
  frame."
- Proposed summary: "On macOS a maximized window first appears zoomed, and Zoom returns it to the ordinary frame behind
  it: the remembered one, or the safe size when that no longer fits (R-PQG7D)."

**R-6M63Z**, `crates/farhelm-desktop/INTERNALS.md`, PR 8. Follows from R-81K6B, which it repeats in brackets. The
summary stays.

- Current detail: "Beyond R-81K6B (a maximized window first appears zoomed, and Zoom returns it to its remembered
  ordinary frame): until a window restored maximized reports itself maximized, its reports are not saved."
- Proposed detail: "Beyond R-81K6B (a maximized window first appears zoomed, and Zoom returns it to the ordinary frame
  behind it): until a window restored maximized reports itself maximized, its reports are not saved."

**R-ZF97Y**, `CONTRACT/desktop-chrome-and-ui.md`, PR 15. Follows from the outcome. The section keeps having no text
besides `enforced_by`. `R-NEW` stands for the new rule's ID.

- Current summary: "The Linux window layout keeps its existing appearance and gains no title-band drag or zoom
  behavior."
- Proposed summary: "On Linux the app's own rows keep their existing appearance and gain no title-band drag or zoom
  behavior; the title bar the window may draw above them is R-NEW's."

**New rule**, `CONTRACT/desktop-chrome-and-ui.md`, PR 15. Follows from the outcome. No current rule. Title: "The title
bar Farhelm draws on Linux".

- Proposed summary: "On Linux, where the compositor draws no title bar, the main window and the notices window draw one
  of their own: the title, Minimize, Maximize or Restore, and Close, with dragging and double-clicking on its
  background, and without taking keyboard focus (in detail)."
- Proposed detail: "The bar shows on Linux while the compositor leaves the window decorations to the app (GNOME does;
  KDE draws its own) and the window isn't fullscreen. It sits above the app's own rows, which R-ZF97Y covers.

  It holds the window's title and three buttons: Minimize, Maximize (Restore while the window is maximized) and Close.
  Close closes the bar's own window. Dragging the bar's background or title moves the window, and double-clicking there
  maximizes or restores it.

  A click on a button and a drag leave keyboard focus where it was, though Tab still reaches the buttons. The main
  window's bar does nothing while a dialog is open in it.

  Why: without it, the window could not be moved, maximized or closed with the pointer there."
- `enforced_by`: these tests in `crates/gui/farhelm-gui/src/desktop/linux_title_bar/tests.rs`, and review:
  `the_bar_shows_only_on_linux_without_the_compositors_decorations`, `the_bar_holds_the_title_and_three_named_buttons`,
  `a_maximized_windows_bar_offers_restore`, `the_bars_buttons_minimize_maximize_and_close_their_window`,
  `the_bars_background_drags_and_zooms_and_leaves_focus_alone`, `a_click_on_the_bars_buttons_leaves_focus_where_it_was`.

**R-S32AJ**, `SHARED/updater-installer.md`, PR 9. Follows from the outcome.

- Current summary: "The updater runs the installer with
  `FARHELM_INSTALL_EXPECT=<id or ->:<generation>:<installed or ->`; if the installation changed, the installer changes
  nothing and exits 75, treated like busy."
- Proposed summary: "The updater runs the installer with
  `FARHELM_INSTALL_EXPECT=<id or ->:<generation>:<installed or ->`; if the installation changed, the installer changes
  nothing beyond clearing an interrupted run's leftovers and exits 75, treated like busy."
- Current detail: "Beyond R-MGK8H: the record's id (none for a two-field record), its generation and the Installed
  version become the expectation the installer is run with, as
  `FARHELM_INSTALL_EXPECT=<id or ->:<generation>:<installed or ->`. The installer's locked work compares it through the
  same `Contents/` folder it then updates, before changing anything. If the installation changed, it changes nothing and
  exits 75 (`STATE_CHANGED`), which the updater treats like a busy lock."
- Proposed detail: "Beyond R-MGK8H: the record's id (none for a two-field record), its generation and the Installed
  version become the expectation the installer is run with, as
  `FARHELM_INSTALL_EXPECT=<id or ->:<generation>:<installed or ->`. The installer's locked work first clears the staging
  and trash folders, and any marked lock folder, that an interrupted run left beside the app (R-3BARK, R-1172X), which
  can put an app that run had set aside back in its place. It then compares the expectation through the same `Contents/`
  folder it then updates, before changing anything else. If the installation changed, it changes nothing further and
  exits 75 (`STATE_CHANGED`), which the updater treats like a busy lock."

**R-7G5AM**, `crates/farhelm-supervisor/src/installation/INTERNALS.md`, PR 9. Follows from the outcome. The summary
stays.

- Current detail: "An update, each step durable before the next depends on it:

  1. writes the ownership record's next "installing" generation, durably, before anything else;
  2. repairs what a killed earlier run left (a missing `MacOS/` or `Resources/`, regular `.farhelm-new.*` files, and its
     own staging and trash folders beside the app);
  3. stages the new version's folder beside the app and renames it into `Versions/`;
  4. renames a complete copy of `farhelm-desktop`, the icon and the forwarder (the forwarder only when its text changed)
     over the old ones;
  5. flushes `MacOS/` (R-SMXDR);
  6. writes the Installed record;
  7. writes Info.plist;
  8. flushes the folders whose names changed;
  9. writes the record's "complete" generation."
- Proposed detail: "Before the installer inspects the installation, it clears the staging and trash folders a killed
  earlier run left beside the app (R-1172X, R-3BARK). An update then follows these steps, each durable before the next
  depends on it:

  1. writes the ownership record's next "installing" generation, durably, before any other step;
  2. repairs what a killed earlier run left inside the app (a missing `MacOS/` or `Resources/`, and regular
     `.farhelm-new.*` files);
  3. stages the new version's folder beside the app and renames it into `Versions/`;
  4. renames a complete copy of `farhelm-desktop`, the icon and the forwarder (the forwarder only when its text changed)
     over the old ones;
  5. flushes `MacOS/` (R-SMXDR);
  6. writes the Installed record;
  7. writes Info.plist;
  8. flushes the folders whose names changed;
  9. writes the record's "complete" generation."

**R-792JG**, `crates/farhelm-supervisor/src/installation/INTERNALS.md`, PR 9. Follows from the outcome. `enforced_by`
gains `review`, because no listed test has a linked `~/Applications`.

- Current summary: "Under the lock the installer opens `~/Applications`, the app and its folders without following links
  and works only through them, following an app Finder moves."
- Proposed summary: "Under the lock the installer opens `~/Applications`, which may itself be a link the user made, and
  below it the app and its folders without following links, and works only through them, following an app Finder moves."
- Current detail: "Under the lock the installer opens `~/Applications`, the app and its folders without following links
  and reaches everything inside the app through those open folders, so if Finder moves the app on the same disk
  meanwhile, the work follows the app it checked."
- Proposed detail: "Under the lock the installer opens `~/Applications`, following a link if the user made that folder
  one. It opens the app and its folders below it without following links and reaches everything inside the app through
  those open folders, so if Finder moves the app on the same disk meanwhile, the work follows the app it checked.
  Everything that takes the installation lock opens `~/Applications` the same way, so all of it locks the folder the
  link leads to.

  Why: refusing the link would lock out people who keep that folder on another disk."

**R-CZ0W6**, `CONTRACT/durability-and-upgrades.md`, PR 10. Follows from the outcome. It aligns with R-N0Z5E, R-BDDCN and
R-PR742. `enforced_by` gains
`crates/farhelm-supervisor/src/service/status.rs::a_host_refused_for_good_lists_as_an_authoritative_unknown`.

- Current summary: "Known-exited sessions keep their status; an exit during downtime without a reboot shows exited with
  the retained exit code, or an unknown code, never an invented one."
- Proposed summary: "Known-exited sessions keep their status, except where R-6BT3F says otherwise after an older
  supervisor database is restored, and when the supervisor gives up for good on reading a directly integrated agent (in
  detail); an exit during downtime without a reboot shows exited with the retained exit code, or an unknown code, never
  an invented one."
- Current detail: "Sessions already known exited (including user-stopped ones) keep their status. An exit during
  supervisor downtime with no reboot involved shows as exited, with the true exit code when the surviving terminal still
  holds it, and an unknown code otherwise. Reporting a code the terminal genuinely retains is not guessing; inventing
  one where nothing retains it would be."
- Proposed detail: "Sessions already known exited (including user-stopped ones) keep their status, with two exceptions.
  After an older supervisor database is restored, R-6BT3F says what a session shows. And when the supervisor refuses a
  directly integrated agent's host for good, the session shows no status even if it was known to have exited (R-N0Z5E,
  R-A2A3P), because its agent may still be running. An exit during supervisor downtime with no reboot involved shows as
  exited, with the true exit code when the surviving terminal still holds it, and an unknown code otherwise. Reporting a
  code the terminal genuinely retains is not guessing; inventing one where nothing retains it would be."

**R-4MQ7F**, `CONTRACT/agent-integration.md`, PR 10. Settled by the outcome; the maintainer approves the exact text with
the plan: the maintainer confirmed parts of this rule on 2026-12-20. It aligns with R-PR742, and the outcome names the
exception. The summary stays. `bulk-actions-cover-what-you-see`, `files-arrive-whole` and `voice-stops-and-sends` change
other sentences of this rule. `direct-agent-codex` PR 5 also edits it and quotes no text, so it may touch this sentence:
keep its words, and add only the exception for a host refused for good.

- Current detail: "The user's own terminal input resets the idle clock independently of the detected status. A wrong
  status can affect whether Restart or Suspend asks, whether the supervisor delivers an agent-requested prompt, and
  whether an environment freezes after the idle timeout. When a voice upload finishes, a terminal agent reading waiting
  gets neither paste nor Enter, and one reading unknown gets no automatic Enter (R-D30DP). None of those decisions is on
  the path of the user's own typing.

  For dictation the desktop app uses the status the session row carries, ignoring the blocked mark (R-3N5WK). After a
  supervisor restart the helm keeps the last known status, if it has one, while the supervisor reports unknown
  (R-PR742). A cached idle status therefore allows automatic Enter."
- Proposed detail: "The user's own terminal input resets the idle clock independently of the detected status. A wrong
  status can affect whether Restart or Suspend asks, whether the supervisor delivers an agent-requested prompt, and
  whether an environment freezes after the idle timeout. When a voice upload finishes, a terminal agent reading waiting
  gets neither paste nor Enter, and one reading unknown gets no automatic Enter (R-D30DP). None of those decisions is on
  the path of the user's own typing.

  For dictation the desktop app uses the status the session row carries, ignoring the blocked mark (R-3N5WK). After a
  supervisor restart the helm keeps the last known status, if it has one, while the supervisor doesn't know the status
  yet (R-PR742). A cached idle status therefore allows automatic Enter. If the supervisor refuses an agent's host for
  good, the helm drops the last known status instead."

**R-A2A3P**, `CONTRACT/session-status-row.md`, PR 10. Follows from the outcome. `bulk-actions-cover-what-you-see` PR 10
adds the same sentences together with what Delete asks. If it landed first, this edit is already done: change nothing
here. If it lands second, it adds its words about Delete to these. Either way, one line says both.

- Current summary: "A session with no cached status stays unclassified during the post-restart gap (known gap)."
- Proposed summary: "A session with no cached status stays unclassified during the post-restart gap (known gap). One
  whose status is unknown because the supervisor refused its agent's host for good also shows none (blocked and Error
  cases in detail)."
- Current detail: "Known gap: a session with no cached status shows no status after a supervisor restart until new
  evidence classifies it."
- Proposed detail: "Known gap: a session with no cached status shows no status after a supervisor restart until new
  evidence classifies it.

  A session whose status is unknown because the supervisor refused its agent's host for good (R-N0Z5E) also shows no
  status, unless it is blocked and reads as waiting (R-ZXCRA). A refused session that has failed keeps showing Error."

**R-2P4J5**, `CONTRACT/voice-dictation.md`, PR 11. Settled by the outcome; the maintainer approves the exact text with
the plan: the maintainer decided the ten minutes on 2026-12-21, and this limits what they cover. The outcome gives the
limit. `keep-dictated-speech` rewrites this rule. If it landed first, start from its text, which no longer says "either
wait", and add the same words: in the summary after the sentence about ten minutes opening a microphone, in the detail,
after "Time spent waiting for macOS permission counts.", only the sentences about the five seconds, the earlier segments
and why that is accepted.

- Current summary: "An open recording prevents idle auto-suspend. If the host suspends, discard the recording and say
  why. Cancel discards it too, as does plain Escape after keyboard capture, focus-taking layers and the half-second
  guard (also cancel any sidebar drag or Shift sweep). Losing the target, UI reset, displacement and quit discard it, as
  does window deactivation during a hold or while waiting to retry an input. After ten minutes opening any microphone
  (including a live switch) or paused waiting for a replacement, discard all segments, release the hold (R-AM9XZ) and
  show a persistent, actionable error even in an inactive window. Warn if macOS cannot confirm the mic stopped."
- Proposed summary: "An open recording prevents idle auto-suspend. If the host suspends, discard the recording and say
  why. Cancel discards it too, as does plain Escape after keyboard capture, focus-taking layers and the half-second
  guard (also cancel any sidebar drag or Shift sweep). Losing the target, UI reset, displacement and quit discard it, as
  does window deactivation during a hold or while waiting to retry an input. After ten minutes opening any microphone
  (including a live switch) or paused waiting for a replacement, discard all segments, release the hold (R-AM9XZ) and
  show a persistent, actionable error even in an inactive window. Once macOS has started the recording, a microphone
  whose first audio doesn't arrive within five seconds has failed. Warn if macOS cannot confirm the mic stopped."
- Current detail: "Cancel or plain Escape discards the recording without uploading. This includes waiting for a
  replacement input after a failed switch (R-PPJJJ). Close the microphone if open. Armed keyboard capture, open
  focus-taking layers and the half-second Escape guard take precedence (R-ZTWH0, R-Y35VV, R-REG31). When Escape discards
  a recording, it also cancels any sidebar drag or Shift sweep. Switching sessions or tabs, closing the target tab,
  UI-session reset, displacement and Quit all cancel immediately. Losing window activation during a hold cancels too,
  since the release might go to another window. Late permission or audio callbacks cannot revive a cancelled capture or
  affect a later one. If macOS cannot confirm that the microphone stopped, warn the user even after cancellation.

  Each attempt to open a microphone, including a live switch, has ten minutes to get the first nonempty buffer. Time
  spent waiting for macOS permission counts. Each pause waiting for a replacement input after a microphone error gets
  its own ten minutes. If either wait times out, cancel immediately, discard all earlier segments and release the hold
  (R-AM9XZ). Leave a window notice explaining what timed out and how to try again, even if the window was inactive.
  Neither wait uses up any of the ten minutes of audio (R-MC1DX).

  The desktop app tells the helm to keep the target's sandbox awake while opening the microphone, listening or waiting
  for a replacement input. Ending or cancelling the recording, disconnecting from the helm or quitting releases the hold
  and restarts the full idle interval (R-AM9XZ). This only prevents idle auto-suspend. If the target host suspends
  during recording, including by the user's own Suspend or outside Farhelm, stop immediately and show a notice saying
  the recording was discarded because the host was suspended."
- Proposed detail: "Cancel or plain Escape discards the recording without uploading. This includes waiting for a
  replacement input after a failed switch (R-PPJJJ). Close the microphone if open. Armed keyboard capture, open
  focus-taking layers and the half-second Escape guard take precedence (R-ZTWH0, R-Y35VV, R-REG31). When Escape discards
  a recording, it also cancels any sidebar drag or Shift sweep. Switching sessions or tabs, closing the target tab,
  UI-session reset, displacement and Quit all cancel immediately. Losing window activation during a hold cancels too,
  since the release might go to another window. Late permission or audio callbacks cannot revive a cancelled capture or
  affect a later one. If macOS cannot confirm that the microphone stopped, warn the user even after cancellation.

  Each attempt to open a microphone, including a live switch, has ten minutes to get the first nonempty buffer. Time
  spent waiting for macOS permission counts. Within those ten minutes, a microphone that delivers no first buffer within
  five seconds after macOS starts the recording counts as failed, and the user is told to reconnect it or choose another
  input. Earlier segments are then treated as after any failed switch (R-PPJJJ). That is accepted, also for a microphone
  that is slow to wake: no speech is lost, and trying again is easy. Each pause waiting for a replacement input after a
  microphone error gets its own ten minutes. If either ten-minute limit expires, cancel immediately, discard all earlier
  segments and release the hold (R-AM9XZ). Leave a window notice explaining what timed out and how to try again, even if
  the window was inactive. Neither wait uses up any of the ten minutes of audio (R-MC1DX).

  The desktop app tells the helm to keep the target's sandbox awake while opening the microphone, listening or waiting
  for a replacement input. Ending or cancelling the recording, disconnecting from the helm or quitting releases the hold
  and restarts the full idle interval (R-AM9XZ). This only prevents idle auto-suspend. If the target host suspends
  during recording, including by the user's own Suspend or outside Farhelm, stop immediately and show a notice saying
  the recording was discarded because the host was suspended."

**R-22S1P**, `crates/gui/farhelm-gui/src/voice/CONTRACT.md`, PR 11. Follows from the outcome. `keep-dictated-speech` and
`voice-stops-and-sends` change other sentences of this rule, so these edits apply in any order.

- Current summary: "Only the first nonempty PCM buffer signals readiness, even if silent. Publish RMS atomically without
  per-buffer redraws. Report input loss. Bound each opening (including live switches) and paused retry with a ten-minute
  `ticker::Deadline` that survives Send during opening. On expiry cancel, release `RecordingActivity` immediately and
  post a persistent, actionable `Notice::VoiceInputFailed` even in an inactive window. Cancellation discards all audio
  and prevents a late grant or callback from starting, reviving or affecting capture. Preserve shutdown warnings
  (R-2P4J5)."
- Proposed summary: "Only the first nonempty PCM buffer signals readiness, even if silent. Publish RMS atomically
  without per-buffer redraws. Report input loss, also when no buffer arrives within five seconds after macOS starts the
  recording (R-2P4J5). Bound each opening (including live switches) and paused retry with a ten-minute
  `ticker::Deadline` that survives Send during opening. On expiry cancel, release `RecordingActivity` immediately and
  post a persistent, actionable `Notice::VoiceInputFailed` even in an inactive window. Cancellation discards all audio
  and prevents a late grant or callback from starting, reviving or affecting capture. Preserve shutdown warnings
  (R-2P4J5)."
- Current detail: "A successful permission request or queue start says nothing about whether samples are arriving. A
  buffer of silence counts. Publish the latest RMS level through an atomic slot so the GUI can sample it without a
  redraw per buffer. Report failure if the input goes away.

  Each entry into Opening (including a live switch) or a pause waiting for another input gets a fresh ten-minute
  `ticker::Deadline` on the capture. Clear it when the current stream enters Listening. Send during opening keeps the
  original deadline until completion or cancellation. The deadline must run even in an inactive window. On expiry cancel
  the whole recording, including earlier segments, release `RecordingActivity` immediately and post a persistent
  `Notice::VoiceInputFailed` with a next step (R-2P4J5). After any cancellation, a late grant or stream callback must
  never start capture, revive it or affect a later recording. Still report a warning if macOS cannot confirm shutdown."
- Proposed detail: "A successful permission request or queue start says nothing about whether samples are arriving. A
  buffer of silence counts. Publish the latest RMS level through an atomic slot so the GUI can sample it without a
  redraw per buffer. Report failure if the input goes away, or if it delivers no first buffer within five seconds after
  macOS starts the recording. That limit runs inside the ten minutes below.

  Each entry into Opening (including a live switch) or a pause waiting for another input gets a fresh ten-minute
  `ticker::Deadline` on the capture. Clear it when the current stream enters Listening. Send during opening keeps the
  original deadline until completion or cancellation. The deadline must run even in an inactive window. On expiry cancel
  the whole recording, including earlier segments, release `RecordingActivity` immediately and post a persistent
  `Notice::VoiceInputFailed` with a next step (R-2P4J5). After any cancellation, a late grant or stream callback must
  never start capture, revive it or affect a later recording. Still report a warning if macOS cannot confirm shutdown."

**R-GS2BM**, `CONTRACT/environments-recipes.md`, PR 12. Follows from the outcome. Only the quoted sentence changes, not
how credentials are kept or delivered. `enforced_by` gains
`crates/gui/farhelm-gui/src/settings/credential_tests.rs::a_replacement_sends_only_the_secret_and_shows_the_hosts_it_did_not_reach`,
which checks it.

- Current summary: "Saving a replacement commits first, waits at most 20 seconds for delivery, and reports
  `Saved; not delivered to <host>: <reason>` for failed or late hosts."
- Proposed summary: "Saving a replacement commits first, waits at most 20 seconds for delivery, and reports
  `Saved, but couldn't deliver to <host>: <reason>` for failed or late hosts."
- Current detail: "Saving a replacement commits its value first, then waits at most the helm's 20-second host reply
  bound, counted from the start of the save and including lock waits, rather than the SSH timeout. It reports
  `Saved; not delivered to <host>: <reason>` when delivery to a selected slot failed or could not start. A host still
  being delivered to when the bound passes is reported as not delivered because it did not answer in time, while its
  delivery carries on until it finishes or meets the SSH timeout and shows its outcome only in the host's warning."
- Proposed detail: "Saving a replacement commits its value first, then waits at most the helm's 20-second host reply
  bound, counted from the start of the save and including lock waits, rather than the SSH timeout. It reports
  `Saved, but couldn't deliver to <host>: <reason>` when delivery to a selected slot failed or could not start. A host
  still being delivered to when the bound passes is reported as not delivered because it did not answer in time, while
  its delivery carries on until it finishes or meets the SSH timeout and shows its outcome only in the host's warning."

**History**, dated entries with the rule IDs, the maintainer's decision of 2026-12-24 and the triage outcome as the
source. In `spec-lore/HISTORY.md`, unless named otherwise:

- PR 1, "Maintainer-confirmed decisions": a network drive used for checkouts that stops responding is accepted like a
  local filesystem that hangs, and what the maintainer answered about the app itself not opening. This extends the
  entries of 2026-09-19 and 2026-11-04.
- PR 2, `spec-lore/crates/farhelm-helm/src/provisioning/HISTORY.md`: Update of a host where nothing answers may act on
  another machine, and what the maintainer answered about credentials, tunnels and permissions when the entry has no
  identity recorded.
- PR 4, "Local install and uninstall": an app that uses neither known data folder is noticed after the stop at the
  earliest, and only if it holds its version's lock.
- PR 5, `spec-lore/crates/farhelm-helm/src/client/HISTORY.md`: `Match host` blocks don't apply with Tailscale on.
- PR 14, "Host setup and provisioning" (R-5PK8W): the summary no longer lists probes among the things automatic updates
  can't starve. The approval of 2026-12-13 gave automatic updates a separate place for their runs only; their planning
  has always shared the four places for checks (R-WWEPC, whose summary was corrected the same way on 2026-12-14).
- PR 8, "Desktop app chrome" (R-PQG7D, R-81K6B): the maintainer accepted that a maximized window reopens maximized also
  on a display its old frame doesn't fit.
- PR 15, "Desktop app chrome" (R-ZF97Y and the new rule): the maintainer decided that the title bar Farhelm draws on
  Linux is written into the rules. The coordinator of the move to the current GUI settled the bar itself on 2026-11-13
  and 2026-11-14; no approval by the maintainer from that time is known.
- PR 11, beside the entry on `voice-recording-suspend-cap` of 2026-12-21: within the ten minutes, a microphone that
  delivers no first audio within five seconds after macOS starts the recording has failed.
- The other PRs correct texts without a lasting decision of their own and add none.

**Manifests.** PR 9 adds the missing `"crates/farhelm-proto"` to `depends` in
`crates/farhelm-supervisor/src/installation/CONTRACT.md`, unless it is there already: `install.rs` uses that crate's
upgrade floor. PR 4 adds the missing `"crates/farhelm-supervisor"` to `depends` in
`crates/farhelm/src/uninstall/CONTRACT.md`, unless it is there already: `uninstall.rs` uses that crate's
`default_state_dir_for`. Nothing else changes. The new rule is in a part that the desktop module implements as a whole.

### Concerns

Concern triggers in root `INTERNALS.md`:

- R-3BX7G (messages between helm and supervisor): no. No message changes.
- R-6D400 (running terminal and agent hosts): no.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (what survives a restart): no. PRs 1, 8 and 10 describe it and change nothing.
- R-QMPWJ (sessions started by an older version): no.
- R-C5698 (installer, updater and uninstall): no. PRs 4 and 9 change rule texts and comments, not what is written or
  read.

Path-independent checklist:

- What an older or newer component sees: no.
- What survives a restart, or what a running session needs after an update: no.
- Installer, updater, Mac bundle or release site: no.
- The command line agents are taught, or an agent's terminal: no.
- An outbound connection, credential flow, trust decision or destructive action: no change in behavior. PRs 2, 3, 4 and
  5 change what the rules promise about trust, credentials, approvals, uninstall and SSH sign-in, which is why the
  maintainer approves those texts. PR 9 writes down that the user may link `~/Applications` elsewhere (R-792JG).
  Contracts: `CONTRACT/security.md`, `CONTRACT/destructive-consent.md`, `CONTRACT/hosts-connection.md`.
- A per-harness or per-provider branch outside the allowed places: no.

## Release note

No release note needed.
