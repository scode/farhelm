# The trash shows what it is doing

Trash says which hosts are freeing space, calls nothing failed that is only being read, and drops a warning once a host
shows that its checkouts are gone. Its buttons stay usable while a host removes a large folder.

## Goal

- While a host removes a large folder, the entries' Delete and Retry buttons on other hosts stay available. A recheck
  that moves nothing pauses no entry's button there. The host being rechecked, and Delete all for every host, still wait
  for its answer. A button that has keyboard focus keeps it while the button is unavailable. (PR 5)
- A delete whose answer never came is no longer called unconfirmed once the host's Trash doesn't list the checkouts any
  more. A host's refusal to delete a checkout stays. (PR 3)
- During a delete on several hosts, the Trash button's help names every host with a delete running, not one. (PR 1)
- When a checkout could not be deleted, the Trash button's help begins with that sentence, so a long list of hosts never
  cuts it off. (PR 1)
- While Farhelm waits for a host's first answer, the Trash button says that it is still checking. During a recheck its
  words don't change. It says that something couldn't be checked only after a failed read or for an unchecked entry. (PR
  2)
- Delete all, for one host or for all, leaves out checkouts that are already being removed, also in the question's count
  and size. With nothing else listed it is unavailable. (PR 4)

## Outcomes

- `trash-help-names-one-freeing-host.md`, `fix code`, PR 1. Keep on each host's own snapshot whether a delete is in
  flight, instead of one host ID, with a two-host test. Size gate: if this outcome's diff goes over about 100 lines
  (code, tests and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution
  blocks and the item goes back to the maintainer.
- `trash-help-cuts-off-failure-sentence.md`, `fix code`, PR 1. Put the failure sentence first. (The entry's alternative,
  naming two or three hosts and counting the rest, is not used.)
- `trash-reading-shown-as-failed-check.md`, `fix code`, PR 2. Say that hosts are still being checked while a first
  answer is awaited, keep the settled wording during a recheck whose last listing is held, and keep "couldn't be
  checked" for failed reads and unchecked entries.
- `trash-delete-warning-never-clears.md`, `fix spec+code` (R-77RVK, R-B2D43), PR 3. A successful listing taken after the
  delete clears an unconfirmed notice for checkouts it no longer lists, only for a host that reports accepted removals
  and never for a refusal. The rule states the behavior. (The entry's alternative, a dismiss button, is not used.)
- `delete-all-repeats-running-trash-removals.md`, `fix spec+code` (R-ADFJ2), PR 4. Leave checkouts already being removed
  out of the bulk delete and its count, and offer no Delete all when nothing else is listed. The rule states the
  behavior.
- `trash-recheck-disables-buttons-and-moves-focus.md`, `fix code`, PR 5. Stop counting a read in progress as rows
  moving, and keep the focused button focusable while it is unavailable, as already happens after a question.

Only the first entry states a size gate. It counts for that outcome alone, not for the other fix in PR 1. The other line
counts are estimates.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

### By the maintainer (2026-12-24)

- "Should what's on screen catch up once the situation it describes is over?" Answer: "Fix them all". A message is tied
  to what it is about and goes away with it. It covers PRs 3 and 4.
- "Should every message that says something untrue, or gives advice that can't work, be corrected?" Answer: "Fix them
  all", each with the smallest correction that makes it true. It covers PR 2.
- "Should everything work with only the keyboard, and be read out by a screen reader?" Answer: "Fix them all". It covers
  PR 5.
- "Should an action that fails, is refused or is dropped always say so where you are looking?" Answer: "Fix them all".
  It covers the failure sentence in PR 1.
- "When a deletion's answer never arrives, may Trash's warning go away once the host no longer lists the checkout, even
  if in rare cases the folder is still on disk?" Answer: "Accept it". R-77RVK records it as a known gap. It covers PR 3.
- The new wording of R-ADFJ2 and R-3N7MJ was approved as quoted under "Spec compliance".
- Which hosts the help names was recorded without asking, because the rules already require it.

### By the planner

- **PR 1 moves the failure sentence and keeps every host's name.** R-G5X23 and R-E07VN have the tooltip name the hosts
  freeing space, so counting some of them would need a rule change.
- **PR 2 lets a known problem win over a pending read.** When one host failed and another is still being read, the text
  says that something couldn't be checked, which is true. During a recheck of a host whose last read failed it stays, so
  the text doesn't flip.
- **PR 2 stops calling a host over the 10,000-item limit unchecked.** It was checked and its count is known. The dialog
  still says that bulk deletion isn't available there, and the button's help doesn't offer to delete anything.
- **PR 3 uses the listing and not a dismiss button.** It needs no press, and Farhelm already settles its own trash
  notices this way (R-W86AT). It has one cost: when the missing answer was a refusal that also dropped the record,
  nothing says that the folder is still on disk. The maintainer accepted that (see above).
- **PR 3 counts a listing from when it arrives.** One that arrives after the delete was sent settles the notice, also
  when its read was already out. That is safe: a record that is gone doesn't come back, so a checkout such a listing
  lacks was gone already.
- **PR 4 leaves the dialog's own counts and sizes as they are.** Checkouts being removed stay in the host's header and
  in the button's count (R-BTF02). Only what a bulk delete sends, and its question, leave them out.
- **PR 5 widens what counts as rows moving when it drops the read.** Today the end of every read restarts the pause, and
  that also covers changes the fingerprint doesn't list. An entry's Delete asks nothing, so everything drawn has to be
  in the fingerprint, or drawn so that it can't move a row. Sizes and the header's totals change with almost every
  recheck of a large removal, so hashing them would bring the pauses back. They get a fixed place instead.
- **PR 5 uses the busy look the buttons already have,** for any focused entry or host button, whatever made it
  unavailable. No new button state is added.

## Implementation outline

All six findings were compared with the code at main `159763350` by reading, and all still hold. Nothing was run. Paths
are relative to `crates/gui/farhelm-gui/src/`. New tests are added to the `enforced_by` of the rule they pin. No PR
changes code of the helm, the supervisor or the protocol.

### PR 1: who is freeing space, and the failure first

- `HostSnapshot` (`trash/listing.rs`) gets `deleting: bool`, set in `TrashButton::snapshot` (`trash.rs`) from the host's
  own trash key. `Snapshot::deleting` goes away. `HostSnapshot::freeing` and `shows_host_section` (`trash/dialog.rs`)
  read the new field and lose their extra parameter.
- `Snapshot::help` writes the sentence about checkouts that could not be deleted first, then the hosts freeing space,
  then what the trash holds.

Tests in `trash/listing/tests.rs`: with a delete in flight on two connected hosts, the help names both in registry order
and an unreachable third never; a kept refusal makes the help start with the failure sentence
(`the_summary_and_help_say_what_the_trash_holds_and_who_frees_space` expects it last today). In `trash/dialog/tests.rs`,
`a_refused_delete_stays_visible_on_the_next_opening` also expects that sentence last and changes, and
`delete_all_sends_one_frozen_delete_per_reachable_host` checks that the snapshot names both hosts while both replies are
held.

Rules: R-E07VN, R-G5X23, R-WC0GZ, R-AVV1M.

### PR 2: checking is not failing

`Snapshot` gets one private method that says how complete the count is, which `summary` and `help` both use in place of
`!all_ready() || unchecked`:

- _Couldn't be checked_: the hosts collection is unavailable with an error, a reachable host's last answer is a failed
  read, or a listing holds unchecked entries.
- _Still checking_, when none of these holds: the hosts collection hasn't arrived, or a reachable host has no answer
  yet.
- _Settled_ otherwise, also while a read is out over a held listing.

The new words are "{count} trashed checkouts found so far (still checking hosts)", with "checkout" for one. `help` says
"Trash: {summary}. Click to open." for the first two and the ordinary sentences for the third. It also says "Click to
open." while a reachable host's listing is over the 10,000-item limit, because nothing can be deleted there and the
ordinary sentence offers it. `all_ready` stays as it is, because Delete all waits for reads in progress (R-ADFJ2,
R-61PDF). Correct the docs of `all_ready`, `summary` and `Snapshot::hosts_known`, which describe the old words.

Tests: in `trash/listing/tests.rs`, a table of a first read, a recheck over a listing, a recheck after a failure, a
failed read, an unchecked entry, a failed host beside an unanswered one, a host over the limit, and an unread and an
unavailable hosts collection. Two existing tests pin the old words for an unanswered host and change:
`the_can_is_outlined_when_empty_and_open_with_a_count_when_full` (`trash/tests.rs`) and
`the_summary_and_help_say_what_the_trash_holds_and_who_frees_space`.

Rules: R-G6BXJ, R-DNR1S, R-61PDF, R-ADFJ2.

### PR 3: an unconfirmed delete settles

- Add a function beside `record_outcome` (`trash/listing.rs`) that takes a host's notices and a listing. If the listing
  has `reports_retired` and none of its issues has an empty ID (a diagnostic about the whole host, R-N9SX3), it removes
  from each unconfirmed notice the IDs that the listing names neither as a checkout nor as an issue, and drops notices
  left with none. Refusals are never touched.
- `TrashButton::listed` calls it for every successful answer it keeps.
- A lost answer can arrive after the listing that shows its checkouts gone, and then no further read follows. So
  `TrashButton::send` keeps a clone of the host's held listing (its `Rc`), and when the answer is no cleanup report,
  `TrashButton::deleted` calls the function after `record_outcome` if the host now holds a successful listing that is
  not that same one (`Rc::ptr_eq`). No listing at the send counts as different. A listing already held at the send
  settles nothing: a question's frozen IDs can include one that had left the listing before the user confirmed.
- A timed-out delete still sends no read (R-RN38S). The next listing comes when the host's Trash changes, or when Trash
  is opened.
- Update the "Uncertain-outcome bookkeeping" paragraph in the module docs of `trash/listing.rs`, the docs of `Notice`
  and `Kept::notices`, and record the superseded behavior (only a later delete report settled such a notice), for
  R-77RVK, R-Y84VP, R-Y8BEK and R-B2D43 in `spec-lore/crates/gui/farhelm-gui/src/session_list/HISTORY.md`, and for
  R-4D4AN and R-WC0GZ in `spec-lore/HISTORY.md`, "Managed checkouts". Both entries record that the maintainer accepted
  the known gap on 2026-12-24 (R-SMCM7).
- Add `crates/farhelm-supervisor/src/checkouts/trash` and `crates/farhelm-helm/src/notices` to `wire_depends` in the
  manifest of `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`: the window now relies on what that listing leaves
  out, and on the meaning of an issue with an empty ID, which R-N9SX3 then states.
- Say in R-N9SX3 what the helm's `record_trash` already does with an issue without an ID, and name the notice as an
  exception in R-B403W, with an entry in `spec-lore/crates/gui/farhelm-gui/src/store/HISTORY.md`, "Decisions": the
  notice is older than the exception, and letting a listing settle it came with this outcome.
- Rename `notices_go_only_when_a_readable_registry_drops_their_host`, whose "only" is no longer true, to
  `a_readable_registry_that_drops_a_host_drops_its_notices`, here, in the two rules that cite it and in
  `docs/gpui/parity/other-dialogs.md`, which also says that a lost bulk answer's notice lasts "until later reports
  settle them": make that "until later reports or a later listing settle them". Quotations of the changed rules in the
  trash code and its tests follow the new texts.

Tests: in `trash/listing/tests.rs`, a listing without one of a notice's IDs shrinks it, without any drops it; an ID
listed as being removed or as an issue stays; a refusal, a listing without `reports_retired` and one with an issue
without an ID change nothing. In `trash/dialog/tests.rs`, extend
`a_timed_out_delete_reads_nothing_until_the_trash_epoch_moves`: the read after the epoch moved answers without the
checkout, and the notice and the button's sentence go, also when Trash was closed before the read. A failed read there
keeps both. A lost answer that arrives after a newer listing without the checkout leaves no notice, also when the host
reconnected in between or the read was already out when the delete was sent. When a confirmed batch names an ID that the
listing held at the send already lacks, a lost answer leaves a notice that still names it until the next listing. A
delete that the helm refuses with a 503 settles like one that timed out.

Rules: R-77RVK, R-B2D43, R-4D4AN, R-Y84VP, R-WC0GZ, R-N9SX3, R-RN38S, R-S3KCS, R-Y8BEK, R-2CTJ5, R-VBMDN, R-P2QSB,
R-B403W.

### PR 4: Delete all leaves out what is already going

- `HostSnapshot::batch` (`trash/listing.rs`) selects the checkouts that are not `removing`, then the diagnostics as
  today. A host never lists one record as both. The question's totals are counted over the same selection, by letting
  `totals` work on the selected checkouts and the issues. With nothing selected there is no batch.
- The limit of 10,000 stays on the whole listing, as the dialog's paragraph and `all_ready` have it.
- `Snapshot::global_batches` waits for a host only when that selection is not empty. A host that only removes is
  skipped, like an empty one.
- Both buttons then become unavailable as they do for an empty trash. A failed removal (`stuck`) is not being removed
  and stays in. An open question keeps its frozen IDs (R-3Q9K1, R-HYK37).
- A host's question closes once that host's settled listing names none of the question's frozen IDs, as a checkout or as
  an issue, no longer only when the listing is empty (`subject_gone` in `TrashDialog::render`, `trash/dialog.rs`;
  `Asked` keeps the frozen IDs). It still closes when the host's card is gone, and still waits while the hosts
  collection is unavailable. Otherwise a row being removed, which the question leaves out, would keep it open after its
  own checkouts are gone (R-2805S). A named checkout whose removal starts meanwhile is still listed, so the question
  stays with its batch unchanged (R-3Q9K1). `shows_host_section` keeps its own test. The global question is left to
  `tests-gui-hosts-and-settings.md`, whose PR 2 adds the same test for it: when that is on main, use its method on
  `Snapshot` and the targets it keeps in `Asked`, and otherwise add them in the shape described there.
- The help of both Delete all buttons says "every trashed checkout". Add "that isn't already being removed".
- Correct the docs this makes untrue: `HostSnapshot::batch`, `Snapshot::global_batches` and `Target` in
  `trash/listing.rs`, `TrashDialog::asked` and `has_settled_empty_listing` in `trash/dialog.rs`. They cite R-ADFJ2 and
  R-2805S and don't repeat them.
- Record the superseded behavior and the maintainer's approval of R-ADFJ2's wording in `spec-lore/HISTORY.md`, "Managed
  checkouts" (R-SMCM7).
- Not built: dropping IDs from an open question, or removing refusals by listing.

Tests: in `trash/listing/tests.rs`, a host with a removing, a stuck and an ordinary checkout gives a batch of two IDs
with their count and size; a host with only removing checkouts gives none and doesn't stop the global batches of another
host, also when its key is busy; with nothing else anywhere there are no global batches. In `trash/dialog/tests.rs`,
with one of two checkouts being removed, the host's question names one checkout and the request holds one ID, while the
header still counts two; the question closes when a listing drops that one, and stays, with its batch unchanged, when a
listing shows that one as being removed.

Rules: R-ADFJ2, R-3Q9K1, R-HYK37, R-BTF02, R-548ED, R-61PDF, R-3N7MJ, R-M3446, R-2805S.

### PR 5: rechecks leave the buttons and focus alone

- `layout` (`trash/dialog.rs`) no longer hashes `host.pending`. The restart after every read also covered changes that
  only the read brings, so hash everything the dialog draws above or between the rows except sizes and totals: the words
  of `hosts_error`, and per host whether its card is shown (`shows_host_section`: an empty host's card appears while it
  is read), its name, which can wrap in the header, each checkout's name, repository, archive time, removing and failure
  details, each issue's path and message, the "On disk" lines (`listing::folders`), each kept notice's path, words and
  `unconfirmed`, and the words of a failed read and of `notice_error`.
- `entry` hides the size while a read is out, and a long name wraps differently beside it. Draw the held size during the
  read, right-aligned in a slot of fixed width that is there also when the size is unknown, so no size can move a row.
- The host's header still switches between "Measuring…" and a size. Draw its totals on a line of their own across the
  card's full width, under the host's name and its button, where the longest text fits on one line. The header's height
  then doesn't depend on them, and "partial" is never cut (R-DNR1S).
- `Drawing::offered` draws an unavailable button busy also when it has focus. It gets the window for that;
  `host_section` and `entry` already have it.
- `TrashDialog::release_return_focus` then no longer has to hold a focused button through a re-read. Reduce it to
  releasing the target once the question is closed and the pause is over, and correct its docs, those of `return_focus`,
  `layout` and `Drawing::offered`, and the module docs. They cite R-3N7MJ and R-A06TZ and don't repeat them.
- Record the superseded behavior (the start and the end of every read restarted the pause) and the maintainer's approval
  of R-3N7MJ's wording in `spec-lore/crates/gui/farhelm-gui/src/session_list/HISTORY.md` (R-SMCM7).
- An entry's button still acts only once a frame showing it available has been presented (`ActionFrame`, R-G9KB0). The
  host being read still offers nothing until it answers (R-HVZFM, R-61PDF).
- After a pressed Delete, focus now stays on that row's "Removing…" button until the row goes. Then it moves to the
  closest control, as for any control that goes (R-KR9GC).

Tests in `trash/dialog/tests.rs`: with `build-box` removing, the local host's Delete stays pressable while the recheck
is out and right after an unchanged answer. Focus on an entry of the host being rechecked stays there through the read
and its answer, and the button acts again after being presented. Pauses still start when a re-read changes a failed
read's words, an issue's message or an entry's failure text, when an empty host's card or an "On disk" line appears,
when a kept notice is replaced by a longer one, and when a host is renamed. With a host name and a checkout name long
enough to wrap, the entries below keep their position when the recheck starts and when it answers with other sizes.
`an_entrys_delete_runs_at_once_and_keeps_its_row_until_a_listing_confirms_it_gone` checks "Removing…" with `enabled`,
which means focusable. It becomes `pressable`, and so does any other assertion about a focused button.
`the_archive_list_gets_its_own_stop_back_once_focus_leaves_a_button_held_for_a_question` keeps passing.

Uncertain: which of the existing dialog tests rely on focus leaving a pressed Delete, and whether the Trash reference
pictures change with the place of the sizes and totals. Both change only as far as this outcome requires. The clock is
the test's own; `RECHECK` and `SETTLE` are advanced, never slept.

Rules: R-3N7MJ, R-HVZFM, R-1AA63, R-KR9GC, R-A06TZ, R-FSJA7, R-SD38R, R-G9KB0, R-63DS4, R-DNR1S, R-QVWQ1, R-1BFZ9,
R-8GH0R.

## PR stack

| # | Bookmark                          | Findings                                                                    | Size | Rule files                                                                                                                                                                                                                                                                                                                                             |
| - | --------------------------------- | --------------------------------------------------------------------------- | ---- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| 1 | `help-names-hosts-and-failure`    | `trash-help-names-one-freeing-host`, `trash-help-cuts-off-failure-sentence` | 57   | `enforced_by` only, in `CONTRACT/checkouts-trash.md` and `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`                                                                                                                                                                                                                                         |
| 2 | `checking-is-not-failing`         | `trash-reading-shown-as-failed-check`                                       | 60   | `enforced_by` only, in `CONTRACT/checkouts-trash.md`                                                                                                                                                                                                                                                                                                   |
| 3 | `unconfirmed-delete-settles`      | `trash-delete-warning-never-clears`                                         | 110  | `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` with its manifest, `CONTRACT/checkouts-trash.md`, `spec-lore/crates/gui/farhelm-gui/src/session_list/HISTORY.md`, `spec-lore/HISTORY.md`, `crates/gui/farhelm-gui/src/store/CONTRACT.md`, `crates/farhelm-helm/src/notices/CONTRACT.md`, `spec-lore/crates/gui/farhelm-gui/src/store/HISTORY.md` |
| 4 | `delete-all-skips-removing`       | `delete-all-repeats-running-trash-removals`                                 | 65   | `CONTRACT/checkouts-trash.md`, `spec-lore/HISTORY.md`; `enforced_by` only, in `CONTRACT/keyboard-focus.md`                                                                                                                                                                                                                                             |
| 5 | `rechecks-keep-buttons-and-focus` | `trash-recheck-disables-buttons-and-moves-focus`                            | 130  | `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, `spec-lore/crates/gui/farhelm-gui/src/session_list/HISTORY.md`; `enforced_by` only, in `CONTRACT/keyboard-focus.md`                                                                                                                                                                             |

Sizes are lines with tests, without the bookkeeping. PRs 3, 4 and 5 are larger than their entries' estimates of 90, 50
and 80: PR 3 tells listings from before and after the delete apart, PR 4 also closes the host's question in time, and in
PR 5 the pause has to keep covering what the read covered.

## Dependencies

None.

Shared text or code only, no need to wait. The executor starts from what is on main and keeps the other plan's words:

- `deletes-finish-or-say-why.md`: changes how the host marks a checkout that skips the trash. This plan reads the
  listing's `removing` either way.
- `bulk-actions-cover-what-you-see.md` and `always-ask-before-hidden-loss.md`: the exclusions of the skip-confirmations
  setting, which name the trash. This plan leaves them.
- `tests-gui-hosts-and-settings.md`: carries the findings `trailing-trash-confirmation-dangling-also` and
  `delete-all-question-outlives-trash`. It changes the question's words in `confirmation_text` and when the global
  question closes, in the same two files. PR 4 closes a host's question by the same test, and either order works.
- `questions-need-a-fresh-click.md`: holds back an answer in Trash that is scrolled out of view. This plan doesn't touch
  the answers.
- The findings `unconfirmed-trash-delete-called-failed`, `trash-total-turns-partial-while-reading` and
  `checkout-deleted-elsewhere-stays-failed` are about the same code and have no outcome yet. This plan doesn't fix them.
- `unavailable-controls-read-as-available`, also for a later plan, tells screen readers about disabled and busy buttons
  in `components/button.rs`. PR 5 changes which of the two Trash uses, not the component.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/trash-counts-and-warnings`: after claiming the plan, find its directory with
`cargo xtask records path plan/trash-counts-and-warnings`, then invoke the `agent-resumeable` skill with that file's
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/trash-counts-and-warnings/<nn>-<short-name>`. Never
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
`farhelm-plan-trash-counts-and-warnings-watchdog.json` in the parent directory of the executing checkout, never in the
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

- R-E07VN, R-G5X23: only the trash icon turns over and bobs, and its tooltip names the hosts freeing space and the
  retained issues.
- R-0GZCQ: a failed operation says so in the app. The known gap in R-77RVK is the one exception, accepted by the
  maintainer.
- R-AVV1M: short help is cut at eight lines.
- R-G6BXJ, R-DNR1S: the can and its count cover reachable hosts, and partial totals say so.
- R-61PDF, R-HVZFM, R-TJJMT: deletes need a settled listing of the host, the global one needs all of them, and the
  10,000-ID limit stays.
- R-3Q9K1, R-HYK37, R-ERKQK, R-D4W55: confirmed batches are frozen, go out one per host, and are refused when the guards
  no longer hold.
- R-548ED, R-BTF02, R-TQ0QR: accepted checkouts stay listed and counted as removing.
- R-M3446: a failed removal stays listed, and Retry is one more attempt.
- R-RN38S, R-S3KCS, R-63DS4, R-HHXP7, R-P4KQX, R-BYVTG, R-921RW, R-MF0AN, R-GV0F6: when hosts are read stays as it is.
- R-RDTK2: the dialog stays closable.
- R-2805S: a question goes away when what it is about is gone, and not before.
- R-1BFZ9: this window's trash deletes never overlap, and the listing is read again after they settle.
- R-QVWQ1: the dialog shows each checkout's bounded disk usage.
- R-W86AT, R-C5M3Z, R-N9SX3: Farhelm's own notices are settled as before. PR 3 applies the same listing test to the
  window's own.
- R-3BW9M, R-W8JGC, R-2CTJ5, R-VBMDN: what a host's listing promises about checkouts being removed. They stay listed
  until their files are gone.
- R-P2QSB: a delete can discard a stale record without touching a folder. The known gap comes from this.
- R-1AA63, R-KR9GC, R-A06TZ, R-W4PPP, R-FSJA7, R-JM7S7, R-SD38R, R-DK175, R-D9SQ8, R-8GH0R: focus moves only by the
  user, stays inside the dialog on a control that can take it, and the list keeps a tab stop.
- R-G9KB0: a press counts only on a button that was shown available.
- R-MSEN9, R-HXPNJ, R-CR7XB, R-YT23K: a trash question covers what it named, is never skipped, and its host guards hold.
- R-CYFE7, R-45WFZ, R-9K1CK, R-YNKQ8: a trash question acts on what it showed, once shown, on a fresh key, and starts on
  its confirming button.
- R-20W3N, R-8P5AM, R-N4R0V, R-J7ZH8: the bell's Retry now and Open Trash go through the same dialog, guards and
  notices.
- R-M2PHD, R-FZP2J: rechecks go on until a listing shows the removal finished.
- R-KVBZ1, R-VPEZJ: a failed removal is a row with its reason, not an issue, and a repeated request for a queued ID is
  harmless.
- R-WBM3M: a listing whose notices couldn't be saved is still a successful listing.
- R-WWGDW, R-SH3DN: the dialog keeps its pinned header and footer, and a question closes with its subject only.
- R-KG1D7, R-Z7VB7: a delete that timed out goes on at the host, behind the gate that orders the next listing after it.
- R-J76YW, R-KD04V: the window's notices end with a reset.
- R-SMCM7, R-4DGJ9: the maintainer's approvals go into the history, and the rules that depend on them agree.

### Must change

- **R-77RVK** (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`), PR 3. Follows from the outcome. The maintainer
  accepted the known gap on 2026-12-24.
  - Current summary: "A delete answer that is not a cleanup report becomes one dialog notice naming the IDs sent, shrunk
    by later reports that confirm or diagnose them; a newer unconfirmed result takes over its IDs."
  - Proposed summary: "A delete answer that is not a cleanup report becomes one dialog notice naming the IDs sent,
    shrunk by later reports that confirm or diagnose them and by a later listing without them from a host that reports
    accepted cleanup (which listings: detail); a newer unconfirmed result takes over its IDs."
  - Current detail: "An answer that is not a cleanup report becomes one dialog notice naming the IDs its delete sent. A
    later report shrinks it by the IDs it confirms removed or answers with a per-ID diagnostic; unrelated successes
    leave it intact. A newer unconfirmed result takes its IDs out of earlier unconfirmed notices and leaves refusals
    alone (`record_outcome` in `crates/gui/farhelm-gui/src/trash/listing.rs`)."
  - Proposed detail: "An answer that is not a cleanup report becomes one dialog notice naming the IDs its delete sent. A
    later report shrinks it by the IDs it confirms removed or answers with a per-ID diagnostic; unrelated successes
    leave it intact. A newer unconfirmed result takes its IDs out of earlier unconfirmed notices and leaves refusals
    alone (`record_outcome` in `crates/gui/farhelm-gui/src/trash/listing.rs`).

    A successful listing that arrives after the delete was sent, from a host that reports accepted cleanup, shrinks the
    notice by the IDs it names neither as a checkout nor in a diagnostic. A checkout still being removed is listed, so
    its notice stays until the folder is gone. A failed read, an older host's listing or one with a diagnostic about the
    whole host settles nothing, and no listing settles a host's refusal of a single checkout, because a host can drop a
    record and leave its folder in place.

    Known gap: when the answer that never arrived said that the host left a folder in place and stopped tracking it, the
    listing clears the notice, or keeps it from appearing, and nothing says that the folder is still on disk."
- **R-B2D43** (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`), PR 3. Follows from the outcome. The summary's
  "only" is about which hosts a registry read prunes and stays true.
  - Current title: "Notices go only when a readable registry drops their host"
  - Proposed title: "A readable registry drops a removed host's notices"
  - The detail does not change.
- **R-Y84VP** (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`), PR 3. Follows from the outcome. Title and detail
  do not change.
  - Current summary: "Opening the Trash dialog does not clear issues; a later success clears only its own IDs' issues,
    and new per-ID diagnostics replace older ones for the same IDs."
  - Proposed summary: "Opening the Trash dialog does not by itself clear issues; a later success clears only its own
    IDs' issues, new per-ID diagnostics replace older ones for the same IDs, and a listing, including the one opening
    reads, settles only deletes that got no cleanup report, never a host's refusal of a checkout (R-77RVK)."
- **R-Y8BEK** (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`), PR 3. Follows from the outcome. Title and detail
  do not change.
  - Current summary: "A lost trash-delete reply warns that some folders may already be deleted while other hosts
    continue; Close and Escape stay available during deletes."
  - Proposed summary: "A lost trash-delete reply warns that some folders may already be deleted, unless a newer listing
    no longer has them (R-77RVK), while other hosts continue; Close and Escape stay available during deletes."
- **R-WC0GZ** (`CONTRACT/checkouts-trash.md`), PR 3. Follows from the outcome. The rule also covers deletes that got no
  cleanup report, a refusal by the helm itself included.
  - Current summary: "Trash refusals the helm reports stay visible on the next dialog opening, and the trash button's
    tooltip says to open the trash to see why."
  - Proposed summary: "Trash refusals the helm reports stay visible on the next dialog opening, except that a notice for
    a delete that got no cleanup report goes once a later listing no longer has its checkouts (R-4D4AN); the trash
    button's tooltip says to open the trash to see why."
- **R-4D4AN** (`CONTRACT/checkouts-trash.md`), PR 3. Follows from the outcome, which adds a second way for a notice to
  go.
  - Current summary: "A host's trash notices disappear when a successful host registry refresh confirms the host was
    removed; disconnection or a failed refresh does not acknowledge them."
  - Proposed summary: "A host's trash notices disappear when a successful host registry refresh confirms the host was
    removed, and one for a delete that got no cleanup report also once a later listing no longer has its checkouts
    (which listings can, and a known gap: R-77RVK); disconnection or a failed refresh does not acknowledge them."
- **R-B403W** (`crates/gui/farhelm-gui/src/store/CONTRACT.md`), PR 3. Follows from the outcome. The notice that this
  exception names exists today (R-77RVK).
  - Current summary: "The GUI has no lost-reply reconciliation, retry keys, request fences or outcome-unknown reports
    for commands."
  - Proposed summary: "The GUI has no lost-reply reconciliation, retry keys, request fences or outcome-unknown reports
    for commands, except that Trash says when it couldn't confirm a delete and lets a later report or listing settle
    that (R-77RVK)."
  - The current detail stays, and this paragraph is added after it: "One command is an exception: a trash delete whose
    answer is not a cleanup report leaves a notice in Trash, and a later delete report or listing settles it (R-77RVK).
    It adds no retry and no read of its own, and the notice ends with a reset like the rest of the window's state
    (R-J76YW)."
- **R-N9SX3** (`crates/farhelm-helm/src/notices/CONTRACT.md`), PR 3. Wording only: it says what `record_trash` already
  does. The summary does not change.
  - Current detail: "Beyond R-C5M3Z (Retry acceptance alone never resolves a cleanup notice): a capable successful
    listing resolves only the notice IDs absent from both its checkouts and its diagnostic IDs, and a host-wide
    diagnostic prevents resolution. A queued Retry, an old host's listing, unreachability and a cleanup receipt
    establish no resolution."
  - Proposed detail: "Beyond R-C5M3Z (Retry acceptance alone never resolves a cleanup notice): a capable successful
    listing resolves only the notice IDs absent from both its checkouts and its diagnostic IDs, and a host-wide
    diagnostic (an issue with an empty ID) prevents resolution. A queued Retry, an old host's listing, unreachability
    and a cleanup receipt establish no resolution."
- **R-ADFJ2** (`CONTRACT/checkouts-trash.md`), PR 4. The outcome settles the behavior ("Leave checkouts already being
  removed out of the bulk delete and its count, and offer no Delete all when nothing else is listed"). It names this
  rule. The maintainer approved this wording on 2026-12-24.
  - Current summary: "Per-host and global trash delete ask once in place, naming hosts, count and size and warning of
    lost work; global skips unreachable hosts and waits for every reachable one."
  - Proposed summary: "Per-host and global trash delete ask once in place, naming hosts, count and size and warning of
    lost work; the question leaves out checkouts already being removed when it opens, and neither is available when
    nothing else is listed; global skips unreachable hosts and waits for every reachable one."
  - Current detail: "The question names the confirmed hosts, the checkout count and size, and warns that uncommitted or
    unpushed work is permanently lost. The global action skips unreachable hosts and waits until every reachable host
    can be read."
  - Proposed detail: "The question names the confirmed hosts, the checkout count and size, and warns that uncommitted or
    unpushed work is permanently lost. The global action skips unreachable hosts and waits until every reachable host
    can be read. Checkouts already being removed when the question opens are left out of it, of its count and size, and
    of what it deletes. One whose removal starts while the question is open stays in its frozen batch (R-3Q9K1). An
    action with nothing else to delete is unavailable."

- **R-3N7MJ** (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`), PR 5. The outcome settles it ("Stop counting a
  read in progress as rows moving"). The rest writes down what the dialog already does. The maintainer approved this
  wording on 2026-12-24.
  - Current summary: "A row's Retry uses Delete's single-ID selection and guards; queued or running rows offer no second
    action; a change in a row's failure text or time starts the settle pause on every Delete."
  - Proposed summary: "A row's Retry uses Delete's single-ID selection and guards; queued or running rows offer no
    second action; any change that can move a row, a change in its failure text or time included, starts the settle
    pause on every entry's Delete, and a read that moves none starts none."
  - Current detail: "The row's Retry uses the same single-ID selection and guards as Delete; queued or running rows
    offer no second action. A change in a row's failure text or time can move other rows' Deletes, so it starts the
    dialog's settle pause on every entry's Delete."
  - Proposed detail: "The row's Retry uses the same single-ID selection and guards as Delete; queued or running rows
    offer no second action. An entry's Delete asks nothing, so any change that can move the rows, such as a row's
    failure text or time, a kept notice or a host's card appearing, starts the dialog's settle pause on every entry's
    Delete. A read in progress is not such a change."
- The manifest of `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, PR 3: `wire_depends` gains
  `crates/farhelm-supervisor/src/checkouts/trash` and `crates/farhelm-helm/src/notices`.

### Concerns

- R-3BX7G (supervisor wire): no. No message or field changes.
- R-6D400 (terminal and agent host wire): no.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): no. Listings and notices live in the window's memory.
- R-QMPWJ (running sessions): no.
- R-C5698 (installer and updater layout): no.
- What an older or newer component sees: no. An older host, whose listing lacks `reports_retired`, settles nothing.
- What survives a restart: no. The window's notices already end with the app.
- Installer, updater, bundle or release site: no.
- The CLI agents are taught, or an agent's terminal: no.
- Outbound connection, credential, trust or destructive action: yes. PR 4 narrows what a confirmed permanent deletion
  sends (R-ADFJ2, `CONTRACT/checkouts-trash.md`, read together with R-MSEN9 and R-HXPNJ in
  `CONTRACT/destructive-consent.md`). PR 5 changes when an entry's Delete, which asks nothing, is paused. The pause
  still follows every change that can move a row (R-3N7MJ). `[[trigger]]` entries don't cover it; the manifest's
  `implements` of both parts does.
- Per-harness or per-provider branch: no.

## Release note

No release note needed.
