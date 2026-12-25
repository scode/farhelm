# Closing terminal tabs asks once and reports failures

Closing a terminal tab asks one question, and says so when it fails, even if the tab is gone by then. When an agent's
terminal is lost, the session's other terminal tabs stay open and usable beside the recovery card.

## Goal

- A session shows its recovery card and still has shell tabs: the tab strip stays, the shell tabs work, and the card
  shows only in place of the agent's own tab. New terminal is unavailable until the agent's terminal is back. Without
  shell tabs the card shows alone, as today.
- Pressing a tab's × again while its question is open does not open a second question. One Cancel closes the question.
- While a session's YOLO question is open, New terminal and its shortcut do nothing. A confirmed Replace that finds the
  session busy says it was not started and why.
- A close question goes away when its tab does, whether it hangs under the × or the all-tabs button or stands in the
  middle of the window.
- A refused close whose tab is gone, or goes right after, shows its reason in a window notice that stays until
  dismissed, also after a switch to another session. A tab that was already gone reports nothing.
- A refused close's message wraps inside the pane at any length, and a screen reader can read it. The notice that a tab
  is not attached can be read too.
- Closing a tab whose record is damaged says so, names the record, and no longer advises a Delete that is refused as
  well. For other tabs that cannot be read, the message says that Delete may end them, not that it will.
- When Farhelm reconnects to an agent's terminal, or finds that it has ended, the session list shows it at once instead
  of after up to 30 seconds.

## Outcomes

- `second-press-on-tab-close-stacks-question.md`, `fix code`, PR 1. Either ignore a press while that tab's question is
  open, or let it close the question. Coordinate with the plan in progress. About 35 lines.
- `all-tabs-close-question-outlives-tab.md`, `fix code`, PR 2. Give the question a subject that counts as gone once the
  tab is no longer listed (`Subject::when`). Test it with the all-tabs button as anchor and centered. About 50 lines.
  Size gate: about 100 lines.
- `tab-close-error-never-wraps.md`, `fix code`, PR 3. Draw the line as one wrapping sentence, as the session's own
  failure line is, and expose it to screen readers in the same change. About 30 lines.
- `tab-close-error-hidden-from-screen-reader.md`, `fix code`, PR 3. Draw the refusal as a named, wrapping sentence and
  give the not-attached notice a label role and name, with a test on the accessible text. About 45 lines. Size gate:
  about 100 lines.
- `unconfirmed-tab-close-error-dropped.md`, `fix code`, PR 4. When a close is refused and its tab is no longer listed,
  show the reason somewhere that outlives the tab: a window notice or the session's own failure line. Leave out the
  harmless answer that the tab was already gone. About 90 lines.
- `new-terminal-during-yolo-question-drops-replace.md`, `fix code`, PR 5. Refuse the New terminal button and shortcut
  while this question is open, and show the existing busy message if a Replace still finds the session busy. About 70
  lines. Size gate: about 100 lines.
- `damaged-tab-close-advice-cannot-work.md`, `fix spec+code`, PR 6. Give tabs with an unreadable record their own
  message that says the record is damaged and names it, and correct the sentence in R-06A3M. About 40 lines.
- `readopted-host-sends-no-change-hint.md`, `fix code`, PR 7. Send the change hint after the reconnected terminal is
  installed, when its state differs from before, as shell tabs do. Add a test. About 40 lines. Size gate: about 100
  lines.
- `recovery-card-strands-live-shell-tabs.md`, `fix spec+code`, PR 8. Keep the tab strip and the shell tabs usable, and
  show the card only in place of the agent's own tab. The rule states the behavior. About 200 lines.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

By the maintainer, on 2026-12-24:

- Failed, refused or dropped actions always say so where the user is looking, or in the notifications if they have moved
  on ("Fix them all", 55 findings). This covers the three failed-close findings.
- Untrue messages get the smallest correction that makes them true ("Fix them all", 98 findings).
- Every gap where something is lost, exposed, left running or billing is closed ("Close them all, and remember which key
  each sandbox belongs to", 16 findings). This covers the shell tabs behind the recovery card.
- Stray input is ignored everywhere ("Go with the council's opinion", 40 findings). This covers the second press on ×.
- The other four were recorded without asking, because an existing rule already requires the behavior.

By the planner:

- **A second press on × is ignored; it does not close the question.** The decision is to ignore stray input, and a
  double-click would otherwise open and close the question. Another tab's × still replaces the question, as today.
- **A close failure that outlives its tab becomes a window notice, not the session's failure line.** The outcome allows
  either. The session has one line, which the next failure overwrites, so a tab's message could erase an unread one or
  be erased. Notices stack and stay until dismissed. The notice for a cut-off upload already does this job and is the
  pattern to follow.
- **Only a tab that goes within a few seconds of its refusal is reported again.** A refusal the user has read under the
  strip must not come back when the tab closes normally much later (R-X6VMT). Farhelm's own retry can succeed inside
  that time, and so can a close the helm timed out on (504); the notice is then late but true of the close it reports.
- **The damaged-record message offers no repair.** Farhelm has none, and removing the record could leave a shell running
  that nothing tracks. It says that Delete is refused as well while the record cannot be read.
- **Every other tab that cannot be read gets "deleting the session may end it".** "Ends it" promises too much, since
  Delete refuses some of them (R-EEMBV, R-1P2ZG). Dropping the advice would hide a way out that works for others
  (R-JTD92).
- **A shell tab on screen when the agent's terminal goes stays on screen.** Pulling the user to the card would interrupt
  typing.
- **New terminal and its shortcut are disabled while the card applies, with the reason in the button's help.** The host
  always refuses a new tab then, and its advice to restart the session is wrong when Restart is not offered.
- **The card's open Replace question goes when the user switches to a shell tab**, as it does today whenever the card
  stops showing. A question nobody can see would go on refusing the session's actions.
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-X3S14,
  R-M0DN7, R-3VXG8, R-KE5VJ, R-W9PAV.

## Implementation outline

All GUI paths are under `crates/gui/farhelm-gui/src/`; supervisor paths are under
`crates/farhelm-supervisor/src/service/core/`.

**PR 1, one question per tab.** `ask_to_close` in `terminal/set.rs` records the open question in `TerminalSet::asking`
but never reads it. Return early when `asking` names this tab and `layers::is_open` says its layer is open, which is the
check the strip already makes for `asked`. Keep it after the skip-confirmations branch. Test: press × twice, expect one
question; one Cancel leaves none. Existing test to keep passing:
`a_second_tabs_close_takes_over_the_question_and_enter_closes_that_tab`. Rules: R-Z8SP5, R-453WA.

**PR 2, the question ends with its tab.** In `ask_to_close`, replace `Subject::of(set)` with `Subject::when` on the set,
gone when no entry of `set.tabs` has the id. `Subject::when` in `layers.rs` does not notice its entity being released,
which `Subject::of` does, and a centered question must still go when the pane drops the set. Let `Subject::when` also
close the layer on release, by joining an `observe_release` subscription (`Subscription::join`). Check its other callers
in the same pass; a released owner means the subject is gone for them too. Tests in `terminal/set/tests.rs`: a question
from the all-tabs list and a centered one each close when a pushed row drops the tab, and nothing is sent; a centered
one closes when the set is dropped. Rules: R-2805S, R-GQ2XD.

**PR 3, readable refusals.** In `TerminalSet::render`, build each refusal as one `HostSentence`
(`.text("Close tab: ").host(&message)`), as `session_list/outcome.rs::sentence` does, in a block that may shrink to the
pane. Give the `NOT_ATTACHED_ID` notice a label role and its text as name. Neither is announced as it appears: the
outcomes ask that the text can be read. Tests: the spoken text of both (`test_support::spoken`), and a long unbroken
message whose drawn bounds stay inside the pane and take more than one line. Rules: R-R6TZG, R-0GZCQ.

**PR 4, failures that outlive the tab.** `close_tab`'s completion acts only on `Outcome::Done`, and
`TerminalSet::render` draws a failure only for a listed tab.

- Add a `Notice` variant in `notices.rs`, built like `InterruptedUploads`: an identity of its own, the session's title,
  and one `HostSentence` with the host's message. `main_view.rs` draws it as a wrapping banner with Dismiss. Two failed
  closes give two notices.
- In the completion, on a refusal other than status 404: if the store no longer lists the tab, or the set is gone or
  parked, post it. A session missing from the list is no exception: its host may have been removed, which confirms no
  cleanup. Take the title when the close starts.
- Record beside the check why 404 is silent: the supervisor no longer lists the tab or session, or the helm no longer
  knows the session or its host. Either way the close was refused before it began, so it left no unconfirmed cleanup.
  After a host is removed the tab may still run there, as everything on a forgotten host does (R-NJ35R). It says nothing
  about other requests (R-R73TB).
- If the tab is still listed, remember its id, the time and the words in the set; a reset drops the operation store.
  `follow_tabs` posts the notice when that tab leaves the list within a few seconds, and forgets it otherwise. This
  order is the usual one: the helm's `close_tab` (`crates/farhelm-helm/src/sessions.rs`) does not refresh the list
  before it answers.
- When the set goes while it remembers such a refusal, post the notice then, whatever made it go: a switch to another
  session, the recovery card or a reset. Do the same when the pane parks the set for a direct agent's unsent work
  (`SessionPane::park`), since nobody sees it then.
- Take the time from the ticker (`ticker::after`, or `ticker::wall_now` compared in `follow_tabs`).

Tests: reply before the push and push before the reply, each leaving one notice; 404 leaves nothing; a tab that goes
much later leaves nothing; refusal, switch, then the push still leaves one notice; two failed closes with the same words
leave two, and dismissing one leaves the other; a refusal while the set is parked, one after the session left the list,
and one whose set the recovery card dropped each leave one; the refusal-then-switch case also with a live tab whose
first step fails; a notice outlives a window reset. Allow a little over three seconds for the window: a normal refresh
takes well under a second, and one retried after a failure about three. Correct the comments this makes false: the
module docs of `terminal/set.rs` ("on that tab alone") and `close_tab`'s doc. Rules: R-W9PAV, R-A2RY0, R-0GZCQ, R-X6VMT,
R-M97AP, R-48FS7, R-4NHYT, R-R73TB, R-8MRC4, R-S3PJN, R-7SK9F.

**PR 5, New terminal during the YOLO question.** The strip's button and `open_from_shortcut` check
`session_list::delete::busy`. Use `session_list::menu::refused`, which also covers an open YOLO question, the recovery
card's Replace question, and a session whose environment is being suspended, resumed or deleted. The button keeps its
`focus_layer_open` check; its comment on which questions that covers changes, as does the doc of `open_from_shortcut`.
In `session_list/replace.rs::send_as`, a `NotStarted::Busy` only reaches the debug log. Record it with
`bulk::not_started`, as bulk actions do ("not started, another operation was in progress. Try again."). Tests: extend
`an_open_yolo_question_refuses_the_sessions_other_lifecycle_actions` in `session_list/lifecycle_tests.rs` with the
button and the shortcut; both are refused while the session's environment is changing; a Replace answered while the
session is busy leaves the line. Rules: R-DEXZZ, R-08Z5Q. `drag-under-question-drops-confirmed-action.md`, in another
planned plan, may add the same line for other actions. If it landed first, reuse what it added.

**PR 6, damaged tab records.** `close_host_tab_under_claim` in `host_tabs.rs` gives every unavailable tab the advice
"deleting the session ends it". `adopt_tab_hosts` makes the placeholder for an unreadable record with
`Unavailability::Unidentified`, a free-text reason. Add one variant to `Unavailability`
(`crates/farhelm-supervisor/src/hosts/terminal.rs`) for the unreadable record. It carries the read error, which already
names the record's path, and never retries. The refusal matches on that type. For it, say that the tab's record is
damaged or cannot be read, name it with the error, and say that deleting the session is refused too while that lasts.
"Or cannot be read" is needed because a permission error takes the same path. For every other reason change "deleting
the session ends it" to "deleting the session may end it". Do not match on message text. Correct the docs of
`adopt_tab_hosts`, which repeat the promise about Delete, and of `Unavailability::Unidentified`, which list the
unreadable record. Tests in `crates/farhelm/tests/e2e/host_tabs.rs`: with an undecodable tab record, Close names the
record and offers no Delete, and Delete is refused; a tab host with an unreadable tag keeps the advice, and an
unconditional Delete ends it. `an_unreadable_tab_host_at_restart_is_listed_refused_and_deleted` may assert the old
words. Rules: R-06A3M, R-M9NRD, R-EEMBV, R-1P2ZG, R-JTD92, R-NNGTQ, R-0GZCQ.

**PR 7, the reconnected terminal's hint.** `install_readopted` in `host_handover.rs` puts the outcome in place and sends
nothing; `install_readopted_tab` calls `hint_sessions_changed`. Call it here once the entry is installed and any
`ConfirmRunning` is recorded, for an adopted host, and for an absent one that left the session without a terminal. An
outcome that is still unavailable, or that keeps the old handle, sends none, so a retry that changes nothing does not
refresh every list. Test in `tests/host_terminals.rs`: one hint for each of the two changes, none for a failed retry.
Rules: R-MQYER, R-9HWHF, R-WQRM7.

**PR 8, tabs beside the recovery card.** Today `SessionPane::sync` drops the whole `TerminalSet` when the card shows.

- `MainSurface` in `terminal/set.rs` gets a third variant for "the card stands here". It holds the pane's card focus
  handle, the session's tunnels (`Tunnels::for_session`, which needs no terminal) and nothing that attaches. Its match
  arms are exhaustive, so the compiler lists every place to decide.
- `follow_main_kind` already rebuilds the main surface when another kind is wanted. Widen it to choose between card,
  terminal and direct agent, and let `sync` call it, so that one place makes the choice.
- Replacing the main surface, when the card takes its place or the real surface returns, ends a recording aimed at the
  surface that goes: `voice::controller::cancel_target` with the old surface's id, as `sync` does today when it drops
  the set (R-2P4J5).
- `sync` keeps or mounts the set with this variant when the card applies and the row lists a shell tab; with none listed
  it drops the set, as today. A set kept this way stays while the card applies, also after its last shell tab goes, and
  then draws no strip.
- That keeps two facts the set holds. A Cmd+W aimed at a shell tab that has just gone does nothing until the card is on
  screen (R-M0DN7), and the next one asks before it deletes, even with confirmations skipped (R-X3S14, from
  `always-ask-before-hidden-loss.md`). The strip records what was shown when it draws, so a frame that draws the card
  without a strip must record it too, or Cmd+W would never work again.
- When the card no longer applies and the host is reachable, the real surface is made in the same set, so the shell tabs
  keep their streams. Retired sessions get no terminals, as today.
- `card::Follow` in `session_pane/card.rs` also follows whether the row lists shell tabs.
- `render` draws the card where the main surface would be, and only while the main tab is shown. `header_lines` returns
  nothing while the card is drawn, so it must be told whether the card is drawn, not whether it applies; with a shell
  tab shown, the waits, the failure line and the YOLO question then appear under the top row. Refused closes still show
  under the strip while the card is drawn.
- Home is the card while the main tab is shown, and the shell tab otherwise.
- Notices of cut-off uploads go to the shown shell tab. While the card is shown, `report_unmounted_uploads` posts them
  as window notices, as for a session without a set. Failures already shown in a terminal wait for the next one.
- The New terminal button and `open_from_shortcut` refuse while the main surface is the card. The button's help then
  says that no tab can be opened until the session's main terminal is back.
- `prune_parked` stays: a session in another's background still loses its set when its card applies.

Not built: a tab count on the card, any saved state. Uncertain: whether shell tabs attach before one of them is drawn,
since hidden terminals take their size from the shown one. Attaching at first show is fine. Tests in
`session_pane/card_tests.rs`, in a session whose terminal is missing: with a shell tab listed, the strip shows, the tab
attaches and takes input, and no agent stream opens; a shell tab on screen stays there when the agent's terminal goes;
after a Restart the agent's terminal comes back and the shell tab kept its stream; closing the last tab leaves the card
alone, without a strip. When the last shell tab's shell exits, a Cmd+W in the same frame does nothing, the next one asks
with confirmations skipped, and after another key press it follows the setting. A refusal that arrives while a shell tab
is shown appears once, under the top row. A session without tabs keeps today's test.
`missing_terminal_opens_on_recovery_until_the_host_reports_one` lists a tab and asserts that the strip is hidden, so its
fixture or assertion changes. Also cover the host dropping away under the card, the Mac's Cmd+W on the main tab still
asking to delete the session, dictation finding no target there, a recording under way when the card takes the main
tab's place ending with nothing sent (also when the row changes before the stream ends), the tab shortcuts reaching the
card and leaving it, New terminal and its shortcut refused beside the card, and one notice, not two, for an upload cut
off when the agent's terminal goes while the card shows. Update the module docs of the three files, and correct in the
same PR the comments it makes false: `prune_parked` and `sync` in `session_pane.rs`, `header_lines` in
`session_pane/header.rs`, "The lines move in" and "Focus" in `card.rs`, `open_from_shortcut`, `TerminalSet::main`
("always attached") and `MainSurface` in `set.rs`, "nothing attaches behind the recovery card" in
`terminal/set/tests.rs` (now: the agent's own surface never attaches while the card applies, so a parked set is not kept
for it), and `Surface::Card` in `session_list/replace_yolo.rs`. Cite R-S4T8H there rather than restate it. Rules:
R-S4T8H, R-75PZX, R-KE5VJ, R-M0DN7, R-KGT1P, R-5H8MK, R-WHJ9X, R-CBH9A, R-X3S14, R-DYVZK, R-6YTCT, R-HHQBD, R-2P4J5,
R-FYHV7, R-4WWSV.

## PR stack

| # | Bookmark                  | Findings                                                                         | Lines | Rules changed   |
| - | ------------------------- | -------------------------------------------------------------------------------- | ----- | --------------- |
| 1 | `one-close-question`      | `second-press-on-tab-close-stacks-question.md`                                   | 35    | none            |
| 2 | `question-ends-with-tab`  | `all-tabs-close-question-outlives-tab.md`                                        | 60    | none            |
| 3 | `readable-errors`         | `tab-close-error-never-wraps.md`, `tab-close-error-hidden-from-screen-reader.md` | 75    | none            |
| 4 | `failure-outlives-tab`    | `unconfirmed-tab-close-error-dropped.md`                                         | 130   | four, below     |
| 5 | `no-terminal-during-yolo` | `new-terminal-during-yolo-question-drops-replace.md`                             | 70    | R-M0DN7         |
| 6 | `damaged-tab-record`      | `damaged-tab-close-advice-cannot-work.md`                                        | 70    | R-06A3M         |
| 7 | `reconnected-hint`        | `readopted-host-sends-no-change-hint.md`                                         | 40    | R-MQYER         |
| 8 | `tabs-beside-card`        | `recovery-card-strands-live-shell-tabs.md`                                       | 230   | fourteen, below |

Rule files edited:

- PR 4: `CONTRACT/terminal-tabs.md` (R-W9PAV) and `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (R-V5WP6, R-HNHN8,
  R-53H0K and the manifest).
- PR 5: `CONTRACT/terminal-tabs.md` (R-M0DN7).
- PR 6: `crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md` (R-06A3M).
- PR 7: `crates/farhelm-supervisor/src/service/CONTRACT.md` (R-MQYER).
- PR 8: `CONTRACT/session-view.md` (R-S4T8H, R-ZW3YM, R-48MNQ, R-3VXG8), `CONTRACT/keyboard-focus.md` (R-KE5VJ),
  `CONTRACT/terminal-tabs.md` (R-DKAHM, R-KGT1P, R-M0DN7), `CONTRACT/attachments.md` (R-DYVZK),
  `CONTRACT/desktop-chrome-and-ui.md` (R-X3S14), `crates/gui/farhelm-gui/src/session_pane/CONTRACT.md` (R-CA47T),
  `crates/gui/farhelm-gui/src/session_pane/INTERNALS.md` (R-75PZX), `crates/gui/farhelm-gui/src/terminal/INTERNALS.md`
  (R-6YTCT) and `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (R-CZFGC).

"None" means no rule text changes; new tests are still added to the `enforced_by` lists of the rules they prove.

## Dependencies

- `always-ask-before-hidden-loss.md`: it makes the recovery card's Replace ask when tabs are open, adds the sentence to
  R-3VXG8 that PR 8 corrects, and changes what the close shortcut and Cmd+W do after a tab goes.
- `questions-need-a-fresh-click.md`: it changes what the second click of a double-click on a tab's × does, in the
  function PRs 1 and 2 change. The first outcome says to coordinate with it.

No wait is needed for these neighbors: `trailing-hung-shell-tab-blocks-close-and-delete.md` makes the Delete advice true
for a tab that does not answer, and PR 6's "may end it" stays true either way;
`trailing-parked-direct-agent-stops-pruning.md` and `trailing-recovery-card-omits-suspend-button.md` touch the same card
code for other effects.

No wait is needed for `files-arrive-whole`, `direct-history-survives-restart`, `deletes-finish-or-say-why` and
`bulk-actions-cover-what-you-see`, but they edit the same rules or the same notice code. Extend whatever text stands;
never replace it with the text proposed here. Once both have landed, the shared rules read:

- R-V5WP6 (`files-arrive-whole`): "The banners for an interrupted upload, a download that ended out of view and a
  refused tab close carry host text as `HostText` drawn in a `HostSentence`."
- R-HNHN8 (`files-arrive-whole`), titled "One banner per event": "Each upload interruption, each download that ended out
  of view and each refused tab close has its own banner identity."
- R-53H0K (`files-arrive-whole`), titled "These banners survive resets": "The banners for interrupted uploads, downloads
  that ended out of view and refused tab closes stay posted across resets until dismissed."
- R-75PZX (`direct-history-survives-restart`), end of the summary: "it follows the store for its parked sessions too,
  and drops a parked set as soon as the store shows its session gone, retired or in its recovery card; in the open
  session that card replaces only the main surface when shell tabs are listed." The detail ends with this plan's text,
  then that plan's sentence on parked sessions.
- R-06A3M (`deletes-finish-or-say-why`): "…leaves the placeholder. The session's Delete settles it from its record
  (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`: R-JTD92 for a host that does not answer usefully, R-EEMBV
  for another terminal's host, R-M9NRD for an unreadable record, which Delete refuses). So the refused close says only
  that Delete may end the tab; for an unreadable record it names the record and says that Delete is refused as well."

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/tab-closes-ask-and-report`: after claiming the plan, find its directory with
`cargo xtask records path plan/tab-closes-ask-and-report`, then invoke the `agent-resumeable` skill with that file's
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/tab-closes-ask-and-report/<nn>-<short-name>`. Never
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
`farhelm-plan-tab-closes-ask-and-report-watchdog.json` in the parent directory of the executing checkout, never in the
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

- R-Z8SP5: a tab's × stays shown while its question is open, without moving anything.
- R-453WA, R-XEHXG, R-HGHZ2: the close shortcut and the all-tabs list act as the × does.
- R-C1C20, R-KJ5VF: New terminal's button and shortcut are refused alike.
- R-HHQBD: a tab opens only beside a running agent host.
- R-2TZ5M: a press aimed at a tab that is gone does nothing.
- R-CR7XB: skipping confirmations still closes a tab at once.
- R-2805S, R-GQ2XD, R-SH3DN: a question closes only by itself, or when its subject or anchor is gone.
- R-R6TZG: warnings and status text can be read by assistive technology.
- R-0GZCQ, R-A2RY0: every failed operation shows an actionable error, and an unconfirmed cleanup is visible.
- R-YDVED, R-P4JPM, R-BV9CM: an ended tab is hidden at once, and the automatic retries go on.
- R-X6VMT: a tab whose shell exits by itself goes silently.
- R-M97AP, R-48FS7: a new notice looks like today's and goes through the notice center.
- R-4NHYT, R-R73TB: branch on the status, not the words, and record why 404 is silent.
- R-8MRC4, R-S3PJN, R-7SK9F: time comes from the ticker.
- R-P79B4: carried upload notices wait for a tab being restored.
- R-DEXZZ, R-08Z5Q, R-NFHE1: an open lifecycle question refuses New terminal, and a refused operation shows a refusal.
- R-M9NRD, R-EEMBV, R-1P2ZG, R-NNGTQ, R-JTD92: when Delete refuses, or ends, a host it cannot read. Unchanged.
- R-KW9AD, R-HVSQB, R-NN9S9: Close still refuses such a tab, and a damaged record is not retried.
- R-ZD6E6, R-9HWHF: hints stay coalesced, and the 30-second poll is only a backstop.
- R-WQRM7, R-S1W5K, R-DK22X, R-MMB7S: retry timing, install fences and kept handles stay.
- R-5H8MK, R-CBH9A, R-W8CDF, R-RS0C3: the tab choice is remembered, and tabs outlive the agent.
- R-F9MX6, R-GWJA3, R-S0XCJ, R-1AA63: which tab follows a closed one, and no focus move the user did not start.
- R-2ASCV, R-2DFP2, R-A8JR4, R-BQP53: the card keeps its text and actions.
- R-WKF9D, R-45MFK, R-GB343: the trust band stays off the card, and shell tabs behave alike beside either kind of agent.
- R-WHJ9X, R-RVVD7: an unreachable host's card still covers everything and makes the tabs inert.
- R-6VHWT, R-K1MAG: dictation needs a live agent terminal or prompt editor, and the card is neither.
- R-2P4J5: a recording ends as that rule says when its target goes.
- R-NJ35R: removing a host leaves its tabs running, and the recorded 404 reason says so.
- R-07RYQ, R-7KPFS, R-BHA03, R-N9C6S: host text is drawn escaped, in the app's sentence type.
- R-PNXHJ: a new banner scrolls into view without moving focus.
- R-2N7QS, R-KD04V: a reset gives no report of an action whose outcome is unknown; PR 4 reports only a refusal received.
- R-FYHV7, R-RZT7J, R-4WWSV: a lifecycle result or wait shows whichever tab is shown, and outlives a session switch.
- R-EDBS2, R-FSQB0: upload failures stay visible, and uploads never block typing.
- R-VTMCW, R-YQNFR, R-T9ZRX, R-R870F: strip layout and tab chords stay.
- R-4DGJ9, R-F64VS: the rules that repeat a changed decision change with it. Read `spec-lore/` for each changed rule and
  record the decision there.

### Must change

- **R-W9PAV**, `CONTRACT/terminal-tabs.md`, PR 4. Follows from the outcome.
  - Current detail: "The close reports what it could not confirm, never that a sweep succeeded when it did not."
  - Proposed: the same, followed by "If the tab leaves the strip before the refusal arrives or shortly after, or the
    user leaves the session, or the window resets, before it arrives or shortly after, the report is a window notice
    that stays until dismissed and names the session when its title is known. A close refused because the tab was
    already gone, or because Farhelm no longer knows its session or host, is not reported."
  - Current second paragraph: "The failure shows under the tab strip and the tab stays". Proposed: "The failure shows
    under the tab strip, or in that window notice, and the tab stays".
  - Manifest: `crates/gui/farhelm-gui/src/layers/CONTRACT.md` adds "R-W9PAV" to `implements_rules`, since the notice
    center then words that report.
- **R-V5WP6**, **R-HNHN8**, **R-53H0K**, `crates/gui/farhelm-gui/src/layers/CONTRACT.md`, PR 4. They cover only
  interrupted uploads today. Follows from the outcome. The titles of R-HNHN8 and R-53H0K become "One banner per event"
  and "These banners survive resets". Dependencies gives the texts once `files-arrive-whole` has landed.
  - R-V5WP6, current summary: "An interrupted upload's banner carries host names as `HostText` drawn in a
    `HostSentence`." Proposed: "The banner of an interrupted upload or a refused tab close carries host text as
    `HostText` drawn in a `HostSentence`." The detail gains: "A refused tab close carries the session's title and the
    host's message the same way."
  - R-HNHN8, current summary: "Each upload interruption has its own banner identity." Proposed: "Each upload
    interruption and each refused tab close has its own banner identity." Its detail says that identical wording neither
    hides a new one nor lets one Dismiss withdraw both.
  - R-53H0K, current: "The interrupted-upload banner stays posted across resets until dismissed." Proposed: "The banners
    for interrupted uploads and refused tab closes stay posted across resets until dismissed."
- **R-M0DN7**, `CONTRACT/terminal-tabs.md`, PRs 5 and 8. Follows from the outcomes. The summary stays.
  - Current detail, PR 5: "The new-tab chord also does nothing while a request on the session is pending, as New
    terminal does." Proposed: "The new-tab chord also does nothing while New terminal is refused: while a request on the
    session or a change to its environment is pending, or one of its lifecycle questions is open (R-DEXZZ)."
  - PR 8 extends that sentence with ", or while the recovery card applies (R-S4T8H)".
  - Current detail, PR 8: "while a card covers the terminal, while a dialog". Proposed: "while a card covers every tab
    (the recovery card beside shell tabs covers only the main tab, R-S4T8H), while a dialog".
  - Current exception, PR 8: "while a card covers the terminal, the Mac's `Cmd+W` still deletes the session, as on the
    main terminal." Proposed: "while a card covers every tab, or the recovery card is shown in the main tab's place, the
    Mac's `Cmd+W` still deletes the session, as on the main terminal."
- **R-06A3M**, `crates/farhelm-supervisor/src/service/core/host_handover/CONTRACT.md`, PR 6. Follows from the outcome.
  The summary stays.
  - Current detail: "A host there that may run and cannot be used, a tag naming anything else, or a record that cannot
    be read leaves the placeholder; the session's Delete ends it."
  - Proposed: "A host there that may run and cannot be used, a tag naming anything else, or a record that cannot be read
    leaves the placeholder. The session's Delete may end it, within R-NNGTQ, R-JTD92, R-EEMBV and R-FECXS. While the
    record cannot be read, Delete refuses too (R-M9NRD). So the refused close says only that Delete may end the tab; for
    an unreadable record it names the record and says that Delete is refused as well."
- **R-MQYER**, `crates/farhelm-supervisor/src/service/CONTRACT.md`, PR 7. Follows from the rule's own summary, which
  already requires the hint.
  - Current detail: "A hint is owed for a terminal exiting, a status transition, …". Proposed: "A hint is owed for a
    terminal exiting, an unavailable terminal being adopted again or found ended, a status transition, …".
- **R-S4T8H**, `CONTRACT/session-view.md`, PR 8. Follows from the outcome, which names this rule.
  - Current title: "No attach behind the recovery card". Proposed: "What the recovery card replaces".
  - Current: "While the recovery card shows, the pane makes no attach attempt and hides the terminal tab strip."
  - Proposed: "While the recovery card applies, the pane never attaches the agent's terminal or direct-agent surface.
    The card takes only the main tab's place: listed shell tabs stay usable in the tab strip, where New terminal is
    unavailable. With none listed the card shows alone, without the strip."
- **R-ZW3YM**, `CONTRACT/session-view.md`, PR 8. Follows from the outcome.
  - Current: "When a reachable host reports a session has no agent terminal, the pane shows its metadata and a recovery
    card explaining the missing terminal."
  - Proposed: "When a reachable host reports a session has no agent terminal, the pane shows its metadata and, in the
    main tab's place (R-S4T8H), a recovery card explaining the missing terminal." The rest stays.
- **R-48MNQ**, `CONTRACT/session-view.md`, PR 8. Follows from the outcome.
  - Current detail: "the recovery card (R-ZW3YM) takes over when a reachable host reports no agent terminal". Proposed:
    "the recovery card (R-ZW3YM) takes over in the main tab's place when a reachable host reports no agent terminal".
- **R-3VXG8**, `CONTRACT/session-view.md`, PR 8. Follows from the outcome.
  - Current, once `always-ask-before-hidden-loss.md` has landed: "Replace, from the top row or the card, still asks
    while the session has an open terminal tab, which the card does not show."
  - Proposed: the same without ", which the card does not show". Asking is unchanged.
- **R-KE5VJ**, `CONTRACT/keyboard-focus.md`, PR 8. Follows from the outcome. The maintainer confirmed the rule on
  2026-11-10; "Keep the tab strip and the shell tabs usable" in the outcome settles the change, since a usable tab must
  hold focus.
  - Current: "When the selected session has stopped, focus rests on its card; Enter there does nothing, and Tab reaches
    Restart and Replace."
  - Proposed: "When the selected session has stopped, focus rests on its card while the main tab is shown; Enter there
    does nothing, and Tab reaches Restart and Replace. A shown shell tab is home instead and takes keys as usual."
- **R-X3S14**, `CONTRACT/desktop-chrome-and-ui.md`, PR 8. The maintainer's decision of 2026-12-24, "Cmd+W asks once
  right after a tab vanishes" (`cmd-w-after-tab-exit-deletes-session.md`), settles it; it names no exception for the
  card, and the edit weakens nothing.
  - Current detail, once that plan has landed: "In the Mac app it deletes while the session's main terminal is shown;
    with a shell tab shown, Cmd+W closes that tab instead (the terminal-tabs part)."; "When the shown shell tab goes and
    the main terminal takes its place, a Cmd+W pressed before any other key press or click asks before deleting, even
    with Skip session confirmations on."; and "A Cmd+W that did nothing because the main terminal was not on screen yet
    (R-M0DN7) does not end this."
  - Proposed: "In the Mac app it deletes while the session's main terminal is shown, or the recovery card in its place
    (R-S4T8H); with a shell tab shown, Cmd+W closes that tab instead (the terminal-tabs part). When the shown shell tab
    goes and the main terminal, or the recovery card standing in for it, takes its place, a Cmd+W pressed before any
    other key press or click asks before deleting, even with Skip session confirmations on. A Cmd+W that did nothing
    because the main terminal or the card was not on screen yet (R-M0DN7) does not end this." That plan's summary and
    "Why" stay.
- **R-CA47T**, `crates/gui/farhelm-gui/src/session_pane/CONTRACT.md`, PR 8. Follows from the outcome.
  - Current summary, end: "a refusal stays on the card". Proposed: "a refusal stays on the card, or shows under the top
    row while a shell tab is shown."
  - Current detail: "A refusal remains on the card with the endpoint's actionable wording." Proposed: the same, followed
    by "While a shell tab is shown the card is not drawn (R-S4T8H), and the refusal shows under the top row instead."
- **R-DKAHM**, `CONTRACT/terminal-tabs.md`, PR 8. Follows from the outcome.
  - Current summary: "no usable terminal, a covering card, a dialog". Proposed: "no usable terminal, a card covering
    every tab (the recovery card beside shell tabs does not, R-S4T8H), a dialog".
- **R-KGT1P**, `CONTRACT/terminal-tabs.md`, PR 8. Follows from the outcome.
  - Current summary, end: "skipping tabs whose close was confirmed and tabs without an attached terminal." Proposed:
    "skipping tabs whose close was confirmed and shell tabs without an attached terminal."
  - Current detail: "They wrap between the main terminal and the last attached shell tab." Proposed: "They wrap between
    the main tab, also while the recovery card stands there (R-S4T8H), and the last attached shell tab."
- **R-DYVZK**, `CONTRACT/attachments.md`, PR 8. Follows from the outcome and keeps the promise.
  - Current detail: "If the open session settles without a terminal, the window also shows". Proposed: "If the open
    session settles without a terminal, or on its recovery card, the window also shows".
- **R-6YTCT**, `crates/gui/farhelm-gui/src/terminal/INTERNALS.md`, PR 8. As R-DYVZK.
  - Current detail: "or when a connected pane settles without a terminal set, including". Proposed: "or when a connected
    pane settles without a terminal set or on the recovery card in the main tab's place (R-S4T8H), including".
  - Second paragraph, end: "the set hands them to the surface while no shell tab is chosen, and to the shown shell tab
    otherwise." Proposed: the same, followed by "While the recovery card stands in the main tab's place (R-S4T8H), of
    either kind of agent, interruptions become window notices and shown failures wait for the next surface."
- **R-75PZX**, `crates/gui/farhelm-gui/src/session_pane/INTERNALS.md`, PR 8. Follows from the outcome.
  - Current summary: "the store for the open session's recovery card, its host's reachability" and, at the end, "the
    recovery card drops a parked set." Proposed: "the store for the open session's recovery card, whether its row lists
    shell tabs, its host's reachability" and "the recovery card drops a parked set, and in the open session replaces
    only the main surface when shell tabs are listed."
  - Current detail: "(Interrupted or `terminal_missing`), its host's reachability". Proposed: "(Interrupted or
    `terminal_missing`), whether its row lists shell tabs, its host's reachability".
  - Current detail, end: "The recovery card drops it, parked or not, since nothing attaches behind that card (R-S4T8H)."
    Proposed: "The recovery card drops a parked set. In the open session it takes the main surface's place and leaves
    the shell tabs attached, and that set stays while the card applies. With no shell tab listed when the card takes
    over, the whole set goes (R-S4T8H)."
- **R-CZFGC**, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, PR 8. Follows from the outcome.
  - Current: "(nothing attaches behind that card, R-S4T8H)". Proposed: "(the agent's surface never attaches behind that
    card, R-S4T8H)".

History: PR 8 records in `spec-lore/HISTORY.md` that on 2026-12-24 the maintainer's decision on
`recovery-card-strands-live-shell-tabs` limited the recovery card to the main tab's place (R-S4T8H, R-ZW3YM, R-KE5VJ,
R-DKAHM, R-KGT1P, R-M0DN7, R-X3S14), and the R-75PZX change in the session pane's history file. The entry says that for
R-KE5VJ it narrows the focus rulebook confirmed on 2026-11-10: the card is home only while the main tab is shown,
because a usable shell tab must hold focus. PR 4 records the decision on `unconfirmed-tab-close-error-dropped` for
R-W9PAV, and PR 6 the one on `damaged-tab-close-advice-cannot-work` for R-06A3M.

Three of these rules concern destructive-action consent. The decision quoted at R-X3S14 covers that one, and R-3VXG8
keeps asking as before. R-M0DN7 lets the close shortcut act on shell tabs beside the recovery card, unasked when session
confirmations are skipped, as everywhere else (R-CR7XB); the outcome's "Keep the tab strip and the shell tabs usable"
covers it. None of the others changes a security, consent or approval rule.

### Concerns

- R-3BX7G (supervisor wire): no. A refusal's text and the timing of an existing hint change; no message or field does.
- R-6D400 (terminal and agent host wire): no. PRs 6 and 7 act after adoption and change nothing exchanged with a host.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): no. The new state is in memory, and the tab record's format and reading are unchanged.
- R-QMPWJ (running sessions): no. Sessions and tabs from an older version take the same paths.
- R-C5698 (installer and updater layout): no.
- An older or newer component sees a different message, version, stored format, meaning or default: no.
- What survives a restart, or what a running session needs after an update: no.
- Installer or updater layout, Mac bundle, or release site: no.
- The commands agents are taught, or what an agent sees in its terminal: no.
- An outbound connection, credential flow, trust decision or destructive action: in reach, but no new one. PR 8 makes
  Close usable on tabs that were hidden, and Cmd+W beside the card depends on which tab is shown; both ask as elsewhere
  (R-CR7XB, R-DT3YT, R-M0DN7, R-X3S14). PR 1 asks no less often, and PRs 2 and 5 only refuse more.
- A per-harness or per-provider branch outside its place: no. PR 8's new surface applies to every agent alike.

### Approved sentences in full

The entries above give these as edits. Once the named PR is in, the sentence reads as here, which is what the maintainer
approved. Where another plan has changed the same sentence on `main` first, keep its change and make only this plan's.

- **R-M0DN7**, PR 8: "Both do nothing with no session open, while a card covers every tab (the recovery card beside
  shell tabs covers only the main tab, R-S4T8H), while a dialog or menu holds the keyboard, or while the focused
  terminal, or a focused text field of a directly integrated agent's surface (its prompt editor or its open form's,
  R-YC4WY), has marked text from an input method."
- **R-M0DN7**, PR 8: "The new-tab chord also does nothing while New terminal is refused: while a request on the session
  or a change to its environment is pending, or one of its lifecycle questions is open (R-DEXZZ), or while the recovery
  card applies (R-S4T8H)."
- **R-M0DN7**, PR 8: "Exception: while a card covers every tab, or the recovery card is shown in the main tab's place,
  the Mac's `Cmd+W` still deletes the session, as on the main terminal."
- **R-3VXG8**, PR 8: "Replace, from the top row or the card, still asks while the session has an open terminal tab."
- **R-W9PAV**, PR 4: "The failure shows under the tab strip, or in that window notice, and the tab stays, but Farhelm
  does not try again on its own: the user retries by closing the tab again."

## Release note

No release note needed.
