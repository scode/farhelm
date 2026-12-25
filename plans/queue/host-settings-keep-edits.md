# Host settings keep edits and give the right advice

Host settings tell you about every change that wasn't saved, and the messages about a host that needs attention say only
things that are true and give advice you can follow.

## Goal

- With "Run farhelm commands without asking" on, the text under "Manage sessions on this host without asking" says that
  agents already manage sessions on any host without asking, and no longer that they must ask.
- When a host connects for the first time while its settings are open, Credentials and Tunnels say so. They say that a
  host was replaced only when a known host reports a different ID.
- On Credentials, a Discard button that has just appeared does nothing until it has been on screen.
- Connection has the unsaved dot in the sidebar while its open field holds unsaved typing or a save that is out.
- Advice for a changed, missing or duplicate host ID, and the help of Adopt, name only what that kind of host has.
- An address that leads back to this computer, or to a sandbox or container Farhelm manages, gets the advice to remove
  the new entry or change its destination, never to remove the other one.
- Closing Host settings right after a switch or icon choice waits for the save. The dialog then closes by itself, or
  stays open and shows why the change was refused.
- When a launch stops an uninstall you just confirmed, a dialog says so.
- The Hosts heading shows no number when the host list could not be read and none was read before.
- When a launch wakes a host that needs you, the launcher says so and points to Hosts.
- Saving a destination you didn't edit closes the field and sends nothing.
- The card over a session on an unreachable host says the session was running when last seen only if it was, and has its
  own sentence for a host that is being deleted.

## Outcomes

No entry states a size gate.

- `trailing-host-own-sessions-help-contradicts-commands.md` (`fix code`): when the broader switch is on, replace the
  text with one sentence that says so and that this switch keeps its own value. About 30 lines. PR 1.
- `trailing-host-settings-connection-sidebar-omits-unsaved-dot.md` (`fix spec+code`, R-VJ0D4): mark Connection from the
  state the close question already uses, and name it in the rule's summary. About 25 lines. PR 1.
- `untouched-destination-save-reverts-pending-change.md` (`fix spec+code`, R-G409B): treat saving an untouched
  destination as Cancel, as for the alias, and extend the rule to it. About 25 lines. PR 1.
- `unread-host-list-claims-zero-hosts.md` (`fix code`): show no count while the list is unavailable and nothing was ever
  read, and assert that in the existing test. About 10 lines. PR 1.
- `duplicate-host-advice-removes-local-host.md` (`fix spec+code`, R-JWFRY): when the other entry is this computer,
  advise removing this entry or changing its destination, and say so in the rule. About 25 lines. PR 1.
- `sandbox-identity-advice-names-ssh-settings.md` (`fix code`): word the advice and the Adopt help by kind of host,
  keeping the two in step. About 60 lines. PR 2.
- `trailing-host-credentials-first-contact-replaced-alert.md` (`fix code`): word first contact separately from
  replacement on the credentials and tunnels pages. About 60 lines. PR 3.
- `trailing-host-credentials-save-frame-omits-discard-offer.md` (`fix code`): include whether Discard is offered in the
  captured offer, as the tunnels page does, and add the matching test. About 50 lines. PR 4.
- `host-switch-refusal-after-settings-close.md` (`fix spec+code`, R-VJ0D4): either keep the dialog open until switches
  are saved, as the main Settings does, or show a notice when a change is refused after closing; the rule states the
  behavior. About 60 lines. PR 5.
- `confirmed-uninstall-dropped-by-quick-launch.md` (`fix code`): either ask with the fallible question that Remove uses,
  or open a refusal dialog when the late check fails. About 60 lines. PR 6.
- `woken-host-needing-user-told-to-wait.md` (`fix code`): show the advice the Hosts panel gives, or say that the host
  needs attention and point to Hosts. About 50 lines. PR 7.
- `unavailable-card-claims-session-running.md` (`fix code`): say the session was running when last seen only if its last
  status was live, and otherwise just that the host isn't responding; give a running deletion its own sentence; lift the
  missing-sandbox advice into the explanation if that is cheap. About 90 lines. PR 8.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

The maintainer's, all 2026-12-24:

- Every message that says something untrue, or gives advice that can't work, gets the smallest correction that makes it
  true ("Fix them all").
- An action that fails, is refused or is dropped is reported where the user acted, or in the notifications if they have
  moved on ("Fix them all"). A fix may be left out only for a rare case that would need extreme complexity.
- Stray input is ignored in the Credentials case ("Go with the council's opinion.").
- The untouched destination is fixed with the other host fixes ("Fix all, and let a container host's address change").

The planner's:

- Host settings hold the close for switches rather than post a notice. Settings already behaves that way, and the
  refusal then shows beside the switch.
- That close finishes by itself, as in Settings. Most switches save at once, but a Tailscale change can take several
  seconds, and a dialog that ignored every close for that long, without a word, would look stuck. Saves of a field,
  folder, credentials or tunnels keep today's behavior (the dialog stays and the user closes it again), because their
  result is meant to be read on the page.
- The refused uninstall opens the host refusal dialog, not a fallible question. The helm's own refusals of the same
  Uninstall press already open it.
- The launcher uses one sentence that is true of every such state and points to Hosts, which already has the advice for
  each. An older host may be updating by itself, so the sentence says only that it may need the user.
- The advice for a duplicate never asks for the removal of a sandbox or container either, because removing one deletes
  its machine. That goes beyond the outcome about this computer, but has the same cause.
- PR 2 also edits rules, although its outcome says `fix code`: the rules would otherwise still ask for the wrong advice.
- The missing-sandbox advice stays in the small diagnostics. The app gets it only as free text under the general
  "transport-failure" cause, so lifting it would need a new field from the helm or matching on words. The card's new
  sentence is no longer false for such a sandbox.
- A card for an unreachable host says "Farhelm keeps trying to reconnect" instead of promising that it will.
- The evidence line of a changed ID points to the host's menu instead of naming two ways out. Every way out that a kind
  of host has is there.
- The helm's own refusals still say "fix the destination" for every kind of host. The outcome is about the app's words,
  and R-NEN0F's new text stays true with them.
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-VJ0D4,
  R-FDMZZ, R-DRFP1, R-48RSY, R-NEN0F.

## Implementation outline

Everything is in the desktop app. Paths are relative to `crates/gui/farhelm-gui/src/`. No helm, supervisor, protocol or
stored state changes. New tests join the `enforced_by` of the rule they pin. The quoted words are proposals for the
user-facing text review. Goldens that draw a changed sentence are rendered again in the same PR.

### PR 1: five small corrections in Hosts and Host settings

- **Help.** In `Permission::help` (`hosts/settings.rs`), the `OwnSessions` arm returns, while `shown(Commands)` is true:
  "\"Run farhelm commands without asking\" is on, so agents on this host already manage sessions on any host without
  asking. This switch keeps its own value for when that is off. Host changes always require your approval." Otherwise it
  keeps today's text. Update `each_permissions_help_follows_its_switch`.
- **Dot.** `page_edited` answers for `Page::Connection`: the open field's save is out, or `connection_unsaved`. Correct
  its doc comment. The state is the one the close question uses. Extend
  `switching_pages_keeps_drafts_and_marks_unsaved_pages`: typing in Destination marks Connection, typing the stored
  value back takes the mark away, and a refused save seen from another page keeps it.
- **Untouched destination.** `save_field` drops its `field == Field::Alias` condition, so an untouched field of either
  kind cancels before the launch check. Correct its doc comment. Add the destination twin of
  `saving_an_untouched_alias_closes_it_without_writing`. Tests that save an untouched destination to reach a refusal
  type a value first. A retry after a refusal still sends, because a refused draft stays touched.
- **Count.** `HostsPanel::render` (`hosts.rs`) leaves `count` at `None` when the collection is unavailable and holds no
  hosts. `count_heading` already draws `None` as a plain "Hosts". Assert the heading in both halves of
  `a_failed_read_keeps_the_rows_it_had_and_says_so`.
- **Duplicate.** The `twin` closures in `hosts.rs`, `hosts/progress/card.rs` and `session_pane/unavailable.rs` return
  the other entry's `HostView` instead of its name, and `phase` takes the name from it. When that entry can't simply be
  forgotten (`HostKind::removal_only_forgets` is false: this computer, a sandbox or a container), `phase::remedy` says
  "Remove this host, or change its SSH destination and choose Retry." Another SSH entry, and an entry that isn't listed,
  keep today's words. Test the three cases in `hosts/identity/phase/tests.rs`.

Rules: R-4WE27, R-532BN, R-VJ0D4 (changed), R-FDMZZ (changed), R-48RSY, R-G409B (changed), R-MXNY1, R-7M61P, R-VQBJT,
R-JWFRY (changed), R-NJ35R, R-9XYC5.

### PR 2: advice by kind of host

`phase::remedy` takes the `HostView` instead of its state; both callers have it. It asks `HostKind`
(`edits_destination`, `offers_credentials`, `provider`) and takes "Delete sandbox" or "Delete container" from
`ProviderUi::host_delete_label`. SSH hosts keep today's words, apart from the evidence line. The others:

| State                                          | Sandbox or container                                                                                                                                                | This computer, or an unknown kind                                                                                           |
| ---------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------- |
| Changed ID                                     | "Choose Adopt from this host's menu if you expected this change, or Delete sandbox to remove the host. Adopting resets this host's permissions to ask."             | "Choose Adopt from this host's menu if you expected this change. Adopting resets this host's permissions to ask."           |
| No ID                                          | "Fix or update Farhelm on this host, or choose Delete sandbox from its menu. Farhelm keeps retrying and will reconnect automatically once it reports its ID again." | "Fix or update Farhelm on this host. Farhelm keeps retrying and will reconnect automatically once it reports its ID again." |
| Duplicate of an SSH entry                      | "Remove build-box and choose Retry, or choose Delete sandbox from this host's menu."                                                                                | "Remove build-box, then choose Retry."                                                                                      |
| Duplicate of an entry that is no longer listed | "Choose Retry from this host's menu to connect it."                                                                                                                 | "Choose Retry from this host's menu to connect it."                                                                         |
| Duplicate of any other entry                   | "Choose Delete sandbox from this host's menu."                                                                                                                      | No advice, only the evidence line                                                                                           |

The help of Adopt (`hosts/menu.rs`) and the remedy share one function that says what adopting resets: the permissions,
and on an ordinary SSH host also the saved credentials and outbound tunnels (R-NQMYN). The evidence line in
`phase::evidence` ends "Farhelm won't connect until you choose what to do from this host's menu." for every kind: the
setup progress card shows that line without the advice. The sentence for this computer without a supervisor stays as it
is (R-PJQMQ). Correct the doc comment of `fixed_in_settings`, which says that a sandbox shows the same advice.

Tests in `hosts/identity/phase/tests.rs` go through the three states for SSH, sandbox, container and local hosts: only
SSH hosts' advice names an SSH destination, credentials or tunnels. They include a sandbox that duplicates this
computer, this computer as a duplicate of a sandbox, and both as duplicates of an entry that is no longer listed.
`hosts/menu/tests.rs` checks the Adopt help for an SSH host and a sandbox. `hosts/remedies/tests.rs` and
`unavailable_tests.rs` keep their SSH words.

Rules: R-NEN0F (changed), R-JWFRY (changed), R-DRFP1 (changed), R-NQMYN, R-ZXKT0, R-NJ35R, R-9BKQW, R-PJQMQ, R-48XTJ,
R-08DR0.

### PR 3: a first connection is not a replacement

Both pages keep the ID they opened with (`expected_identity`). When it is `None`, `outcome_lines` uses other words:

- `hosts/settings/credentials.rs`: "This host connected for the first time while settings were open." in place of the
  replacement sentence, and "Credentials saved and delivered." in place of "Saved and delivered before the host
  changed." The instruction to reopen stays.
- `hosts/settings/tunnels.rs`: "This host connected for the first time while settings were open. Reopen Host settings to
  configure its tunnels." The words for a replaced host stay.

The form still freezes, and the line keeps its place and role. Tests: the first-contact tests in
`hosts/settings/tests.rs` pin the new words, `a_credential_draft_cannot_follow_a_host_to_a_new_installation` keeps the
replacement words, and a new Tunnels test replaces one known ID with another.
`tunnels_follow_pushes_until_edited_and_freeze_on_identity_change` covers first contact; correct its doc comment, which
calls that adoption.

Rules: R-VJ0D4, R-KRECB, R-1Z8ZE, R-97RYH, R-R6TZG.

### PR 4: Discard on Credentials waits until it was shown

`save_frame` in `hosts/settings/credentials.rs` becomes `ActionFrame<HostCredentialsView, (bool, bool)>`, and
`footer_answers` captures `(!self.saving, busy)`, as `hosts/settings/tunnels.rs` does. Add the credentials twin of
`tunnel_discard_waits_for_presentation_after_an_identity_refusal`.

Rules: R-VJ0D4, R-G9KB0, R-2JC9M.

### PR 5: closing waits for switches and the icon

In `hosts/settings.rs`:

- `close_state` counts the saves of `tailscale`, `appearance` and `switches` as out. That covers the Discard answer and
  `retire_question_under_a_save`, which `save_now` now calls as `save_field` does. The press handlers have the window it
  needs; the test helper `enable_tailscale_for_golden` has to be given one.
- `dismissed` treats a save of a switch or the icon apart, after the step that lets Escape close an open field: it
  remembers the press (its `Mark` and the window) and stays.
- The completion of `save_now`, which is empty today, settles a remembered close. If the user moved on, it drops it. If
  the change was refused, it shows the refused choice's page. That must not cancel an open Connection field, so it can't
  go through `show` as it is. Otherwise it closes through `HostSettingsDialog::close`, which asks about unsaved changes
  as always. Defer it as `leave_editor_later` does, since the completion runs inside the dialog's update.

One host has one operation at a time, so at most one of these saves is out, and the remembered close needs no counting.
Do not reuse `PendingClose` from `settings/editing.rs`: it exists to track several forms at once. Correct the comments
that say a switch does not hold the dialog: the module docs, `dismissed`, `close`, `close_state` and
`retire_question_under_a_save`.

Tests in `hosts/settings/tests.rs`, modelled on the three tests of R-NR1D5: Escape and Close while a permission, the
Tailscale switch or an icon choice is being saved keep the dialog, which closes when the save is done; a refusal keeps
it open on the choice's page with the reason, also after switching pages, with typing in an open Destination kept; input
in between cancels the close; unsaved credentials are asked about once the switch is saved. At least the refusal test
uses the Tailscale switch, the one with an ordinary refusal.

Rules: R-VJ0D4 (changed), R-48RSY (changed), R-DBKX9, R-KB711, R-NR1D5, R-0GZCQ, R-8E0C9, R-CYFE7, R-J6JCW.

### PR 6: a confirmed uninstall that a launch stops says so

`submit` (`hosts/uninstall.rs`) opens the host refusal dialog through the answer's `mark` when a launch is in flight,
with "Uninstall " and the existing `LAUNCH_IN_FLIGHT` words, which the Hosts line uses too. `Refusal`
(`hosts/refusal.rs`) gets a constructor for a reason of the app's own, without Remove, and `Refusal::of` uses it too.
Where the dialog can't open, the line in the Hosts panel stays, as now. Correct the module docs of `hosts/refusal.rs`,
which speak only of the helm's refusals.

The refusal in `start`, before any question, is not touched: `host-setup-questions-hold` handles it.

Test in `hosts/uninstall/tests.rs`: let a launch start while the question is open, then confirm. Nothing is sent, the
dialog names the host and the reason, and closing it returns focus.

Rules: R-0762X, R-0GZCQ, R-JM7S7, R-R6TZG.

### PR 7: a woken host that needs you

Every state that `Watch::observe` (`launcher/launch/wake_state.rs`) maps to `Observation::Unavailable` ends in one
sentence in `ResumeWait::observe`. Replace it with: "This host isn't ready and may need your attention. Open Hosts to
see why, then try again." That is true of all of them: a sign-in, a version mismatch that Farhelm may be fixing by
itself, a changed, missing or duplicate ID, a host managed elsewhere, one Farhelm stopped trying, one being deleted, and
a stopped container whose machine is away. It also fits Restart with and Replace with, whose host is fixed. No state is
split.

One test goes through all these states and checks the sentence, and one covers a push that arrives before the reply to
Resume.

Add R-7H7DZ to `implements_rules` in `crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md`: the launcher now decides
what a user reads when a woken host's version doesn't fit.

Rules: R-7H7DZ, R-0GZCQ, R-ZXJSR, R-39HEM, R-R4XDT, R-6J06Y, R-2YBBH, R-Q8HQG.

### PR 8: the unavailable card claims only what is known

`notice` (`session_pane/unavailable.rs`) takes the row's last status from `Notice::of`, and asks
`SessionStatus::is_live`:

- Fallback, live: "build-box isn't responding. This session was running when last seen. Farhelm keeps trying to
  reconnect." Otherwise: "build-box isn't responding. Farhelm keeps trying to reconnect."
- The fallback is used only for a host that is connecting or unreachable. Any other state without advice (a duplicate
  that has none, a version mismatch without a remedy) reads "build-box isn't connected." over the evidence line.
- Suspended, on a host that isn't the session's own, and suspending, on any host: today's sentences for a live session,
  and only "build-box is suspended." or "build-box is suspending." for others. A session's own suspended environment
  keeps its words from `environment_notice`, which speak of the sandbox's processes.
- A running deletion, on any host: "build-box is being deleted, so this session is unavailable." A session's own sandbox
  or container keeps its words from `environment_notice`.

Tests in `session_pane/unavailable_tests.rs`: the helper `notice` gets a status; a running, an exited and an unknown
status for each sentence; an exited session whose own sandbox is suspending; this computer as a duplicate of a sandbox;
a standalone sandbox being deleted; and `a_session_opened_unreachable_shows_the_card_and_mounts_no_terminal` with an
exited row, where the band and the card agree. Correct the module docs under "What it says".

Rules: R-08DR0, R-0GZCQ, R-SD8RV, R-BPR6W, R-N6RSX, R-HJNNB.

Uncertain: which goldens draw a changed sentence, and how many tests save an untouched destination today (PR 1).

## PR stack

| PR | Bookmark                       | Findings                                                                                           | Size      | Rule files edited                                                                  |
| -- | ------------------------------ | -------------------------------------------------------------------------------------------------- | --------- | ---------------------------------------------------------------------------------- |
| 1  | `01-small-host-corrections`    | own-sessions help, Connection dot, untouched destination, unread count, duplicate of this computer | 120 lines | `crates/gui/farhelm-gui/src/hosts/INTERNALS.md`, `CONTRACT/hosts-connection.md`    |
| 2  | `02-advice-by-host-kind`       | sandbox identity advice                                                                            | 80 lines  | `CONTRACT/hosts-connection.md`, `crates/farhelm-helm/src/manager/CONTRACT.md`      |
| 3  | `03-first-contact-words`       | first contact                                                                                      | 60 lines  | test citation only                                                                 |
| 4  | `04-credentials-discard-frame` | Discard on Credentials                                                                             | 50 lines  | test citation only                                                                 |
| 5  | `05-close-waits-for-switches`  | switch refusal after closing                                                                       | 100 lines | `crates/gui/farhelm-gui/src/hosts/INTERNALS.md`, `CONTRACT/hosts-connection.md`    |
| 6  | `06-uninstall-refusal-dialog`  | dropped uninstall                                                                                  | 60 lines  | test citation only                                                                 |
| 7  | `07-woken-host-needs-you`      | woken host                                                                                         | 30 lines  | `crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md` (manifest), test citation |
| 8  | `08-unavailable-card-words`    | unavailable card                                                                                   | 90 lines  | test citation only                                                                 |

## Dependencies

None. Shared text and code, where either order works and the later plan keeps the other's words:

- `containers-leave-nothing-behind` adds two sentences to R-VJ0D4's detail after "hold them the same way.", which PR 5
  leaves in place. Its Destination save that waits for a sign-in counts as unsaved, so the dot from PR 1 shows for it
  too. It also adds a sentence to R-48RSY's detail, right before the one PR 5 adds. Its repeated save sends a typed
  value, so the untouched-destination fix doesn't meet it. It also removes the waiting state of a stopped container from
  the wake code, where PR 7 changes only the sentence, and edits `hosts/identity/phase.rs` and `hosts/offers.rs`.
- `host-setup-questions-hold` greys out Uninstall while a launch runs and posts a notice where a refusal dialog of
  `hosts/uninstall.rs` did not open. If it has landed, PR 6's fallback line posts that notice as well.
- `host-uninstall-is-complete` changes the helm's uninstall plan and the command line, not the question or `submit`.
- `warnings-name-the-loss` changes the text of the uninstall question, not what happens after its answer.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/host-settings-keep-edits`: after claiming the plan, find its directory with
`cargo xtask records path plan/host-settings-keep-edits`, then invoke the `agent-resumeable` skill with that file's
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/host-settings-keep-edits/<nn>-<short-name>`. Never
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
`farhelm-plan-host-settings-keep-edits-watchdog.json` in the parent directory of the executing checkout, never in the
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

- R-4WE27, R-532BN: the help says what is covered and what still asks, and each switch shows its own stored value.
- R-M5KBT: host changes always need the user's own Allow, and the help says so.
- R-G8CKR, R-MQYRV, R-G3W5K, R-Z5FGQ, R-J6JCW: the sections, and how switches and icon choices save and are refused.
- R-DBKX9, R-KB711: every close goes through the dialog's hook, which keeps it open for a save or an unsaved draft.
- R-NR1D5: the model for a close that waits; Settings itself doesn't change.
- R-CYFE7, R-MBSGY: the close question acts on what it named and promises nothing about a save already sent.
- R-G9KB0, R-2JC9M: a footer button acts only once it was shown.
- R-5NHH8: a press before the screen updates may still act; nothing here relies on it.
- R-8E0C9: a remembered close, and a dialog opened late, first check whether the user moved on.
- R-KRECB, R-1Z8ZE, R-97RYH: saves carry the ID seen at opening, and the form freezes when another one arrives.
- R-0GZCQ: failures are shown, and a question never closes as though a refused action succeeded.
- R-0762X, R-9XYC5: launches and host changes still exclude each other; Destination and Tailscale still wait.
- R-NQMYN: what adopting resets, for which kinds of host.
- R-3XSY1, R-B3258, R-Y54PP: adopting is explicit and names the ID the user saw; which states are tried again.
- R-NJ35R, R-8ZHNE, R-NA0CR: removing a sandbox or container deletes it, and that always asks.
- R-9BKQW, R-NBDPZ: only an ordinary SSH host's changed ID gets the button that opens Host settings.
- R-PJQMQ, R-8E43S: this computer without a supervisor shows only the app's own sentence.
- R-E05H7, R-45V35, R-KJ5VF: the refusal dialog's frame, and the same refusal looks the same.
- R-F64VS: the maintainer's decisions of 2026-12-18 and 2026-12-19 on R-VJ0D4 stay.
- R-ZXKT0, R-MXNY1: only an SSH entry's destination can be changed, and pending operations follow the entry.
- R-7M61P, R-VQBJT: a failed first read invents no hosts, and only an unread list has no count in the header.
- R-2805S, R-9B0KF, R-35JH4, R-DK175: a late close takes down nothing unanswered, and focus returns where it was.
- R-7H7DZ, R-39HEM, R-ZXJSR, R-R4XDT: version mismatches name a way on; some clear by an automatic update, some never.
- R-6J06Y, R-HPPWE, R-NADRT, R-0MWZD, R-4EK5D: when a wake fails, and which failure is reported.
- R-2YBBH, R-2S4A6, R-ENS24, R-Q8HQG, R-TFC91: Restart with and Replace with keep their host and their error prefix.
- R-TK8NV: Hosts never opens by itself.
- R-N6RSX, R-4S0RT, R-5Z5D9, R-HJNNB: a session's own environment keeps its words, and nothing new is offered.
- R-08DR0, R-SD8RV, R-BPR6W: the card's cause, remedy, diagnostics and names; a missing sandbox's advice comes from the
  helm.
- R-48XTJ: decisions by kind of host or provider are exhaustive methods in the places the maps list.
- R-07RYQ, R-R6TZG: host names are drawn as host text, and new sentences reach assistive technology.
- R-JM7S7: Enter on the refusal dialog closes it.

### Must change

1. R-VJ0D4, `crates/gui/farhelm-gui/src/hosts/INTERNALS.md`, PR 1. Follows from the outcome ("name it in the rule's
   summary").

   Current summary: "Checkouts, Credentials and Tunnels keep drafts for the dialog's lifetime, mark unsaved sections and
   offer pinned Discard and Save for the shown draft only. They save under the host key and hold close while saving.
   Dismissal asks once about all unsaved sections including Connection (Escape exception and Discard guards in detail).
   Credentials and Tunnels follow pushes only for untouched drafts and freeze saves on identity change. Distinguish
   saving from delivery or live status, and warn about shared-host access (R-WTKZZ, R-35CEX)."

   Proposed summary: "Checkouts, Credentials and Tunnels keep drafts for the dialog's lifetime, mark unsaved sections
   (Connection too) and offer pinned Discard and Save for the shown draft only. They save under the host key and hold
   close while saving. Dismissal asks once about all unsaved sections including Connection (Escape exception and Discard
   guards in detail). Credentials and Tunnels follow pushes only for untouched drafts and freeze saves on identity
   change. Distinguish saving from delivery or live status, and warn about shared-host access (R-WTKZZ, R-35CEX)."

   Current detail, second paragraph (the others stay): "Both sections and the checkout folder field are made once as the
   dialog opens and kept across section switches (R-48RSY), so the catalog read, the opened identity, the drafts, a save
   that is out and the outcome lines survive a switch. Their **Discard** and **Save** sit in the pinned footer, offered
   only while the shown page holds unsaved or saving changes, as Settings' pages do. Each button carries its page's own
   id and acts only on what the presented frame showed (R-G9KB0, R-2JC9M). The `ActionFrame` guards the whole credential
   selection, the raw tunnel rows or the folder's typed value and load revision, so a press held across a page switch or
   beaten by an edit does nothing. Discard puts only the shown page's in-memory draft back as stored, sends nothing, and
   is not offered while that page's save is out. The sidebar marks each page with Settings' unsaved dot while it holds
   unsaved or saving changes. **Use default** sits on the Checkouts card heading while the host has a folder of its own,
   keeping the field's read guard (R-ZHDR3)."

   Proposed detail, second paragraph (the others stay): "Both sections and the checkout folder field are made once as
   the dialog opens and kept across section switches (R-48RSY), so the catalog read, the opened identity, the drafts, a
   save that is out and the outcome lines survive a switch. Their **Discard** and **Save** sit in the pinned footer,
   offered only while the shown page holds unsaved or saving changes, as Settings' pages do. Each button carries its
   page's own id and acts only on what the presented frame showed (R-G9KB0, R-2JC9M). The `ActionFrame` guards the whole
   credential selection, the raw tunnel rows or the folder's typed value and load revision, so a press held across a
   page switch or beaten by an edit does nothing. Discard puts only the shown page's in-memory draft back as stored,
   sends nothing, and is not offered while that page's save is out. The sidebar marks each of these pages with Settings'
   unsaved dot while it holds unsaved or saving changes, and Connection while an open Destination or Alias field does; a
   switch or an icon choice being saved shows no dot. **Use default** sits on the Checkouts card heading while the host
   has a folder of its own, keeping the field's read guard (R-ZHDR3)."

   `enforced_by` gains `test:settings/tests.rs::switching_pages_keeps_drafts_and_marks_unsaved_pages`.

2. R-G409B, `crates/gui/farhelm-gui/src/hosts/INTERNALS.md`, PR 1. Follows from the outcome ("extend the rule to it").
   The heading becomes "An untouched alias or destination writes nothing".

   Current summary: "In host settings, saving an untouched alias closes its editor without writing."

   Proposed summary: "In host settings, saving an untouched alias or destination closes its editor without writing."

   Current detail: "Save on an alias the user did not change closes the alias editor as Cancel does, sending no write.
   An agent's rename may still be waiting for the host's locks at that moment; the code's doc on `save_field`
   (`crates/gui/farhelm-gui/src/hosts/settings.rs`) says sending the old value could undo it."

   Proposed detail: "Save on an alias or destination the user did not change closes its editor as Cancel does, sending
   no write. An earlier change (an agent's rename, or a destination save that timed out) may still be waiting for the
   host's locks at that moment, and sending the old value could undo it."

   `enforced_by` gains the new destination test.

3. R-JWFRY, `CONTRACT/hosts-connection.md`, PR 1. Follows from the outcome ("say so in the rule"). The summary stays.

   Current detail: "The entry says which entry holds the machine, by name, and asks the user to remove that entry or
   change this one's destination and then press Retry."

   Proposed detail: "The entry says which entry holds the machine, by name, and asks the user to remove that entry or
   change this one's destination and then press Retry. When the other entry cannot simply be forgotten (the computer
   Farhelm runs on, which has no Remove, or a sandbox or container, whose removal deletes it), it asks the user to
   remove this entry or change its destination instead."

   `enforced_by` gains the new test in `hosts/identity/phase/tests.rs`.

4. R-JWFRY, `CONTRACT/hosts-connection.md`, PR 2. Follows from `sandbox-identity-advice-names-ssh-settings.md` ("Word
   the advice and the Adopt help by kind of host").

   Current summary: "An entry reaching a machine another entry holds connects nothing, names that entry and asks the
   user to fix one; Farhelm never connects two entries to one machine or resolves this on its own."

   Proposed summary: "An entry reaching a machine another entry holds connects nothing, names that entry and asks the
   user to fix one, where there is a safe way to (detail); Farhelm never connects two entries to one machine or resolves
   this on its own."

   Current detail, as PR 1 leaves it: "The entry says which entry holds the machine, by name, and asks the user to
   remove that entry or change this one's destination and then press Retry. When the other entry cannot simply be
   forgotten (the computer Farhelm runs on, which has no Remove, or a sandbox or container, whose removal deletes it),
   it asks the user to remove this entry or change its destination instead."

   Proposed detail: "The entry says which entry holds the machine, by name, and asks the user to remove that entry or
   change this one's destination and then press Retry. When the other entry cannot simply be forgotten (the computer
   Farhelm runs on, which has no Remove, or a sandbox or container, whose removal deletes it), it asks the user to
   remove this entry or change its destination instead. An entry without a destination to change names only what it has:
   a sandbox or container offers deleting itself, and the computer Farhelm runs on offers only removing the other entry,
   where that merely forgets it. Where not even that is possible, the entry names the other one and gives no advice.
   Once the other entry is no longer listed, an entry without a destination to change asks only for Retry."

   `enforced_by` gains PR 2's test of the advice by kind.

5. R-NEN0F, `CONTRACT/hosts-connection.md`, PR 2. Follows from the same outcome. It aligns the words with hosts that
   have no destination; when Farhelm asks, and that it never merges silently, stay as they are.

   Current summary: "If a destination presents a different identity than recorded, the helm says so and asks whether to
   adopt the new host or fix the destination; it never silently merges."

   Proposed summary: "If a destination presents a different identity than recorded, the helm says so and asks whether to
   adopt the new host or fix the destination (which only an ordinary SSH host has; other kinds in detail); it never
   silently merges."

   Current detail: "Examples: a wiped and reinstalled host, a recycled address."

   Proposed detail: "Examples: a wiped and reinstalled host, a recycled address. Only an ordinary SSH host has a
   destination to fix, so Hosts and the unavailable-session card word the choice by kind of host: for a sandbox or
   container, to adopt the new host or delete it, and for the computer Farhelm runs on, only whether to adopt."

   `enforced_by` gains PR 2's test of the advice by kind.

6. R-DRFP1, `crates/farhelm-helm/src/manager/CONTRACT.md`, PR 2. Follows from the same outcome. No kind of host gets a
   new way out. The detail stays.

   Current summary: "Identity-unverified offers no adopt; its ways out are fixing the host, retargeting or removing the
   entry, and it is re-probed automatically."

   Proposed summary: "Identity-unverified offers no adopt; its ways out are fixing the host and, where its kind allows,
   retargeting, removing or deleting the entry, and it is re-probed automatically."

   `enforced_by` gains PR 2's test of the advice by kind.

7. R-FDMZZ, `CONTRACT/hosts-connection.md`, PR 1. Follows from
   `trailing-host-settings-connection-sidebar-omits-unsaved-dot.md` ("Mark Connection from the state the close question
   already uses"): this rule lists the same dots.

   Current summary: "In the host settings dialog the header, footer, section sidebar and shown section's heading stay
   put at a height capped by the window while the section's body (and an overflowing sidebar) scrolls, or the whole card
   scrolls when the window is too short. Checkouts, Credentials and Tunnels mark unsaved changes and offer Discard and
   Save in the footer (detail)."

   Proposed summary: "In the host settings dialog the header, footer, section sidebar and shown section's heading stay
   put at a height capped by the window while the section's body (and an overflowing sidebar) scrolls, or the whole card
   scrolls when the window is too short. Checkouts, Credentials and Tunnels mark unsaved changes and offer Discard and
   Save in the footer; Connection marks an unsaved field but saves it in place (detail)."

   Current detail: "Sections are chosen from a sidebar on the left, in R-G8CKR's order, and one is shown at a time. The
   header and footer include the close controls and a note saying which settings need an explicit Save (the checkout
   folder and, on an ordinary SSH host, credentials and tunnels). Other changes save as they are made. Each of those
   explicit-Save sections has a dot in the sidebar while it has unsaved changes. When shown, an edited section replaces
   the footer note with its name and its own Discard and Save. The sidebar scrolls on its own when it overflows, and a
   window too short for the frame scrolls the whole card (R-GN61V)."

   Proposed detail: "Sections are chosen from a sidebar on the left, in R-G8CKR's order, and one is shown at a time. The
   header and footer include the close controls and a note saying which settings need an explicit Save (the checkout
   folder and, on an ordinary SSH host, credentials and tunnels). Other changes save as they are made. Each of those
   explicit-Save sections has a dot in the sidebar while it has unsaved changes. Connection has the same dot while an
   open Destination or Alias field holds unsaved typing or its save is out; those fields have their own Save, not the
   footer's. When shown, an edited section replaces the footer note with its name and its own Discard and Save. The
   sidebar scrolls on its own when it overflows, and a window too short for the frame scrolls the whole card (R-GN61V)."

   `enforced_by` already names the extended test. `spec-lore/HISTORY.md` records it beside the entry of 2026-12-19, with
   the outcome as its source.

8. R-48RSY, `CONTRACT/hosts-connection.md`, PR 5. Follows from `host-switch-refusal-after-settings-close.md`: the
   refusal has to be shown, and typed text is kept.

   Current summary: "Switching sections in host settings keeps unsaved drafts, saves in flight and their outcome lines,
   except that an idle open Connection field is cancelled; the footer stays visible and section buttons follow the
   platform's normal Tab rules."

   Proposed summary: "Switching sections in host settings keeps unsaved drafts, saves in flight and their outcome lines,
   except that an idle open Connection field is cancelled when the user switches away; the footer stays visible and
   section buttons follow the platform's normal Tab rules."

   Current detail: "The checkout folder field and the Credentials and Tunnels sections live as long as the dialog, so
   returning to a section shows its drafts, a save still out and its outcome or refusal lines as they were. Switching
   away from Connection while a Destination or Alias field is open with no save out cancels that field, so Escape on
   another section never cancels a field nobody can see; a field whose save is out stays open until the save settles,
   and if the save is refused it stays open with what was typed and the refusal until the user corrects it on
   Connection. The section buttons follow the platform's normal Tab rules, and the footer stays visible on every
   section."

   Proposed detail: "The checkout folder field and the Credentials and Tunnels sections live as long as the dialog, so
   returning to a section shows its drafts, a save still out and its outcome or refusal lines as they were. Switching
   away from Connection while a Destination or Alias field is open with no save out cancels that field, so Escape on
   another section never cancels a field nobody can see; a field whose save is out stays open until the save settles,
   and if the save is refused it stays open with what was typed and the refusal until the user corrects it on
   Connection. When the dialog itself changes the section, to show why a switch or icon choice was refused after a close
   (R-VJ0D4), an open Destination or Alias field stays open with its text. The section buttons follow the platform's
   normal Tab rules, and the footer stays visible on every section."

   `enforced_by` gains PR 5's test of a refusal with typing in an open Destination. If `containers-leave-nothing-behind`
   has landed, the new sentence goes after the one it added.

9. R-VJ0D4, `crates/gui/farhelm-gui/src/hosts/INTERNALS.md`, PR 5. Follows from the outcome ("keep the dialog open until
   switches are saved, as the main Settings does").

   Current summary, as PR 1 leaves it: "Checkouts, Credentials and Tunnels keep drafts for the dialog's lifetime, mark
   unsaved sections (Connection too) and offer pinned Discard and Save for the shown draft only. They save under the
   host key and hold close while saving. Dismissal asks once about all unsaved sections including Connection (Escape
   exception and Discard guards in detail). Credentials and Tunnels follow pushes only for untouched drafts and freeze
   saves on identity change. Distinguish saving from delivery or live status, and warn about shared-host access
   (R-WTKZZ, R-35CEX)."

   Proposed summary: "Checkouts, Credentials and Tunnels keep drafts for the dialog's lifetime, mark unsaved sections
   (Connection too) and offer pinned Discard and Save for the shown draft only. They save under the host key. Every save
   in the dialog holds close while it is out; a close that waits for a switch or an icon choice goes on by itself once
   that is saved (detail). Dismissal asks once about all unsaved sections including Connection (Escape exception and
   Discard guards in detail). Credentials and Tunnels follow pushes only for untouched drafts and freeze saves on
   identity change. Distinguish saving from delivery or live status, and warn about shared-host access (R-WTKZZ,
   R-35CEX)."

   Current detail, third paragraph (the others stay): "**Save** runs as `Work::Save` under `OpKey::host` and draws busy,
   not disabled, while it is out. While it runs, both of the dialog's close controls and Escape leave Host settings
   open: they go through the same dismissal hook as Escape (R-KB711, R-DBKX9) instead of removing the layer directly;
   the folder's save out, and a Destination or Alias save out, hold them the same way. With no save out, Escape while a
   Destination or Alias field is open on the shown Connection section closes only that field. Any other dismissal while
   something is unsaved stays and asks once (R-DBKX9). Unsaved means a Destination or Alias field the user has typed
   into whose text differs from the stored value, choices changed so that they differ from the stored ones, changed
   tunnel rows (even incomplete ones), or a checkout folder typed and not saved. An open field the user has not typed
   into, or whose text matches the stored value, is not unsaved and closes with the dialog. A field that stayed open on
   Connection because its save was refused after the user switched away (R-48RSY) still holds what was typed, so Escape
   on another section asks about it like a close control does. The question names Connection, Checkouts, Credentials and
   Tunnels, whichever were unsaved when it opened, in sidebar order for all 15 nonempty combinations (R-CYFE7), and says
   that discarding closes Host settings and drops those changes but does not cancel a save already sent: a Destination
   save that timed out can still be applied by the helm afterwards (R-MBSGY), so the question never promises that the
   host keeps its current value. Keep editing keeps the dialog, the section shown and the drafts. Discard closes the
   dialog only while no Destination, Alias, folder, credentials or tunnels save is out and nothing it did not name has
   become unsaved. Otherwise the dialog stays open and the next dismissal asks again. Switches save without holding the
   dialog open. If a field, folder, credentials or tunnels save starts while the question is open (a press that reached
   Save before the question was drawn), it closes the question, leaving the dialog, the section shown and the drafts as
   Keep editing does, so its outcome, a refusal included, stays readable on its page. The question offers no Save, so
   what a save says (delivery, or why a folder or field was refused) is read on its page."

   Proposed detail, third paragraph (the others stay): "**Save** runs as `Work::Save` under `OpKey::host` and draws
   busy, not disabled, while it is out. While it runs, both of the dialog's close controls and Escape leave Host
   settings open: they go through the same dismissal hook as Escape (R-KB711, R-DBKX9) instead of removing the layer
   directly; the folder's save out, and a Destination or Alias save out, hold them the same way. With none of these
   saves out, Escape while a Destination or Alias field is open on the shown Connection section closes only that field.
   Any other dismissal while something is unsaved stays and asks once (R-DBKX9). Unsaved means a Destination or Alias
   field the user has typed into whose text differs from the stored value, choices changed so that they differ from the
   stored ones, changed tunnel rows (even incomplete ones), or a checkout folder typed and not saved. An open field the
   user has not typed into, or whose text matches the stored value, is not unsaved and closes with the dialog. A field
   that stayed open on Connection because its save was refused after the user switched away (R-48RSY) still holds what
   was typed, so Escape on another section asks about it like a close control does. The question names Connection,
   Checkouts, Credentials and Tunnels, whichever were unsaved when it opened, in sidebar order for all 15 nonempty
   combinations (R-CYFE7), and says that discarding closes Host settings and drops those changes but does not cancel a
   save already sent: a Destination save that timed out can still be applied by the helm afterwards (R-MBSGY), so the
   question never promises that the host keeps its current value. Keep editing keeps the dialog, the section shown and
   the drafts. Discard closes the dialog only while no save is out and nothing it did not name has become unsaved.
   Otherwise the dialog stays open and the next dismissal asks again. A switch (Tailscale or a permission) or an icon
   choice whose save is out holds the dialog open too, but that close is remembered. Once the change is saved, the
   dialog closes by itself, or asks first about what is unsaved. If the change is refused, the dialog stays and shows
   the refused choice's page, and an open Destination or Alias field keeps its text. Any input meanwhile cancels the
   remembered close, as in Settings (R-NR1D5). Why: a refusal that arrived after the dialog closed was shown only in
   Hosts, where the user may not be looking. If a save starts while the question is open (a press that reached Save
   before the question was drawn), it closes the question, leaving the dialog, the section shown and the drafts as Keep
   editing does, so its outcome, a refusal included, stays readable on its page. The question offers no Save, so what a
   save says (delivery, or why a folder or field was refused) is read on its page."

   `enforced_by` gains PR 5's tests. If `containers-leave-nothing-behind` has landed, keep the two sentences it added
   after "hold them the same way."; "these saves" then still means the saves named before them.

`spec-lore/crates/gui/farhelm-gui/src/hosts/HISTORY.md` records the change to when Host settings close (PR 5), with the
outcome as its source.

Test citations only, with no change of meaning: R-4WE27 and R-7M61P (PR 1), R-VJ0D4 (PRs 3 and 4), R-0762X (PR 6),
R-6J06Y (PR 7) and R-08DR0 (PR 8), where the rule does not name the test yet. PR 7 also adds R-7H7DZ to
`implements_rules` in `crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md`. No other rule changes.

### Concerns

- R-3BX7G: no. No message, protocol or stored launch changes; the saves send what they sent before.
- R-6D400: no. Running terminal and agent hosts are not touched.
- R-RDJKN: no. Nothing is fetched and no feedback changes.
- R-ZM4W8: no. Nothing is stored; a remembered close lives in the open dialog.
- R-QMPWJ: no. Older sessions reach the same card, and an unknown status claims nothing.
- R-C5698: no. The installer, updater and uninstaller are untouched; PR 6 changes only how the app reports a refusal.
- What an older or newer component sees: no. The app reads existing fields.
- What survives a restart or what a running session needs: no.
- The installer's or updater's layout, the Mac bundle or the release site: no.
- The CLI surface agents are taught, or what they see in the terminal: no.
- An outbound connection, credential flow, trust decision or destructive action: no new one. The help of an approval
  switch and the advice about a changed ID change words only: the switches, what adopting resets and every confirmation
  stay the same. The new advice names Delete sandbox, which still asks. PR 6 sends nothing where nothing was sent
  before.
- A branch per harness or provider outside the listed places: no. PRs 1 and 2 use `HostKind` methods and `ProviderUi`.

## Release note

No release note needed.
