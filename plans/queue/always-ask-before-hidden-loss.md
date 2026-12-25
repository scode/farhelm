# Ask even with confirmations off

NOTE: This is a plan for an unattended run, not a spec. The module spec tree wins over it, except where this file
carries a rule edit as an explicit step.

You are the executing agent. This file is your goal, and you have no other context from its planning. It schedules
triage outcomes recorded in `TRIAGE_OUTCOMES.md`, which the maintainer decided on 2026-12-24.

This plan starts only once `menus-act-on-what-you-chose.md` is on main: both change the bulk Restart/Replace code,
leaving a session, and the terminal tabs. The question this one adds builds on the other's filtered list of marked
sessions.

## Where to run, and how to resume

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace
containing your working directory. Confirm first that one of that checkout's remotes points at the repository (SSH and
HTTPS URLs both match). If none does, stop, write nothing, and say that the goal has to be started from a checkout of
the project. Project paths in this file are relative to the checkout's root.

Then follow `plans/.agents/executing.md`, "Executing one plan". The working log is `log.md` in the directory that
`cargo xtask records path plan/always-ask-before-hidden-loss` prints, once you hold the plan's claim. Invoke the
`agent-resumeable` skill with that file's path. If the log exists, read it and resume where it left off, checking it
against the version control state and the open `plan/always-ask-before-hidden-loss/` pull requests. If it does not
exist, this is a fresh start.

Before the first change, read what the "Executing triage outcomes" section of `review_feedback_queue/AGENTS.md` lists.
For each finding, read its ledger entry and its feedback file. The code has moved since the triage: confirm each problem
still exists before fixing it, and put a problem that is already gone in the report instead of inventing work.

## How to work

- The maintainer requires that no part of your own work goes to a weaker model or a lower effort than your own. Do not
  invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, stop it: this
  file is the maintainer's instruction to do so. Sub-agents at your own model and effort are fine, and worth considering
  where they finish the work sooner at the same quality. Agents that could conflict can work in separate worktrees or jj
  workspaces, and you merge the results. You own the stack and every pull request. Launch a model you cannot reach
  natively through `scode-harness-shellout`.
- The reviews this file and the plans flow require are not delegation of your work and are exempt from that rule: the
  review gate, the scope reassessment (at your own model and effort), and the sub-agents `plans/AGENTS.md`, "Sub-agents
  this file requires", lists, the spec-compliance review among them.
- Build a linear stack with the `jjstack` skill, on `main@origin` or on this plan's own open pull requests when
  resuming, never on another plan's. One draft pull request per triage outcome, as
  `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", requires, with the bookmarks given
  under "Pull requests". When a pull request turns out wrong, restructure it instead of stacking a correction on top.
  Never mark one ready, and never merge.
- Never edit anything under `plans/`. The plan's state moves only through the queue script.
- Log design decisions that could have gone another way in the working log as they happen, labelled DECISION.

### Resource watchdog

Right after the resume protocol and before any delegation, start the watchdog that ships with the `scode-build-goal`
skill: `scripts/watchdog` next to that skill's `SKILL.md`, with symlinks resolved. Follow the skill's "Resource
watchdog" item for arming, proving, acting on and stopping it. Write no watchdog of your own.

- Status file: `farhelm-plan-always-ask-before-hidden-loss-watchdog.json` in the parent directory of the executing
  checkout (`plans/.agents/outside-files.md`, "Files outside the repository").
- Watched paths: the checkout's root, the home directory, `/tmp`, the status file's directory, your scratch directory,
  and any build directory you later create on another filesystem. Interval 60 seconds, default alert levels.
- Run `watchdog check` before every launch of a delegate or a large build, and at natural boundaries. A shortage means:
  stop launching, free what this run owns, and resume once the check passes.

### Scope reassessment

Before you build something substantially different from the outline below (a new subsystem, persistent state or a
compatibility layer it does not name, or a second copy of an existing mechanism), have a fresh-context sub-agent review
the departure. Give it this file, the outcomes, the current diff, what you want to change and why, and the simpler
alternative you ruled out, with this charter:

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

Do the same when a component keeps needing corrections after repeated reviews, before another round of repairs.

### Review gate

Before you finish a pull request, one fresh-context agent reviews its changes. The maintainer requires Opus at high
effort for it. Give the reviewer the checkout's root, the commit range, the file its findings go to, this file's goal
and acceptance criteria, and this charter in full. When tests or fixtures changed, include the whole text of
`.agents/test-authoring.md`.

> Review the changes of one pull request in the range you are given. Look for general correctness (bugs, unhandled
> cases, broken invariants, behavior that departs from the goal's acceptance criteria), design (whether the shape of the
> change fits the codebase and the goal, and whether a simpler shape would do) and idiomatic code for the languages
> involved. For changed tests, also apply the checklist included in this prompt. Report findings to the named file, most
> severe first, each with the file, the quoted code, what is wrong and the smallest fix. Say so when you find nothing.
> Edit nothing and touch no version control state.

Address the findings before moving on. Then run the spec-compliance review on every pull request that needs one, as
`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, describe.

### When something is unclear

Nobody is watching this run. Never ask the maintainer anything in conversation: no question tool, no approval prompt, no
offer of more work, no turn that ends waiting for a reply. Decide a fork that stays within the agreed scope yourself and
log it. If a decision only the maintainer can make is missing (a real change of scope, a weakened guarantee, dropped
behavior, or a rule change that needs them and that this file does not list), finish what does not depend on it, then
block as `plans/.agents/executing.md`, "Executing one plan", step 10, describes. Things worth knowing and possible
follow-ups go in the report as statements.

## Goal

With **Skip session confirmations** on, Farhelm still asks in the few cases where a press can end something the user is
not looking at. Replace asks when the session has open terminal tabs, from every place that offers it
(`card-replace-ends-hidden-shell-tabs.md`) and for marked sessions
(`trailing-bulk-replace-skipped-confirm-closes-tabs.md`). On a Mac, the Cmd+W pressed right after a terminal tab
vanished asks before it deletes the session (`cmd-w-after-tab-exit-deletes-session.md`). Deleting a saved credential
asks in place, whatever the setting (`credential-delete-asks-nothing.md`).

Bulk Restart/Replace also asks one question with confirmations on, where it used to leave out sessions with open tabs.
And the close-tab shortcut does nothing until the tab it would close has been shown again after switching sessions
(`close-shortcut-ends-unseen-session-tab.md`).

## Acceptance criteria

Replace of one session (`card-replace-ends-hidden-shell-tabs.md`):

- With confirmations skipped and at least one open terminal tab, Replace asks from the session's menu, the header and
  the recovery card. The question says how many tabs it closes. Cancel sends nothing.
- With confirmations skipped and no open tab, Replace still runs on the click.

Bulk Restart/Replace (`trailing-bulk-replace-skipped-confirm-closes-tabs.md`):

- If the press would replace at least one session that has an open terminal tab, one question covers the whole press,
  with confirmations on or off. It lists every session it will act on and says for each whether it restarts or is
  replaced, and what that ends: open tabs, and an agent that may still be running. Cancel sends nothing for any of them
  and keeps the marks.
- While the question is open, a session leaves it, with a line on its row, if the failed run it listed is no longer the
  one shown, if its agent runs again, or if it can no longer be started from here. Confirm sends nothing for that
  session. If none is left, the question closes.
- If no session to be replaced has an open tab, the press runs at once, as today, with either setting.
- With confirmations on, a session whose agent has ended and that has open tabs is no longer left out.
- With confirmations on, a session whose agent may still be running is left out with its line, as today.
- A session that can resume is restarted, never replaced. Its tabs stay open, and they do not cause a question.
- The setting's help says that replacing a session with open terminal tabs still asks.

Cmd+W on a Mac (`cmd-w-after-tab-exit-deletes-session.md`):

- With confirmations skipped, the shown terminal tab goes and the main terminal takes its place. If the next key press
  or click is Cmd+W, it asks before deleting the session.
- A Cmd+W pressed before the main terminal is on screen does nothing, as today, and does not use this up: the next one
  still asks.
- After any other key press or click, Cmd+W deletes at once again, as the setting says.
- If another terminal tab took the place, Cmd+W closes that tab as today.
- The setting's help names this case.

Credentials (`credential-delete-asks-nothing.md`):

- Delete in the credential editor asks in place, naming the credential, with focus on Cancel. Cancel, and Enter right
  after opening, delete nothing. Confirming deletes.
- It asks with confirmations skipped too. Delete stays unavailable while a recipe or host uses the credential.

Close-tab shortcut (`close-shortcut-ends-unseen-session-tab.md`):

- After leaving a session with a terminal tab shown and coming back, the shortcut does nothing until that tab has been
  on screen again. After that it works as usual.

## Settled decisions

### Decided by the maintainer

- One answer settled the first four, on 2026-12-24, "Ask in all four": "Replace asks when tabs are open, as Delete does.
  Cmd+W asks once right after a tab vanishes. Deleting a credential asks, like deleting a recipe does."
- "as long as the circumstances under which we still require confirmation are sufficiently rare, justified, not
  unreasonable, and not annoying, exceptions are acceptable." Each entry adds: "The added question must stay rare: ask
  only in the case described."
- Replace: "Replace with open tabs always asks".
- Cmd+W: "The next Cmd+W after a shown tab vanishes asks first".
- Credential: "Ask in place, starting on Cancel".
- Adopted on 2026-12-24 beyond the ledger, carried by PR 2: "Bulk Replace asks once, also with confirmations on. Today,
  sessions with open tabs are left out of a bulk Replace when confirmations are on. Without this, people who want
  confirmations get less than people who turned them off."
- The shortcut finding was "Recorded without asking, as clearly settled by R-M0DN7". Its criteria: "Parking a session's
  terminal set clears that record", and "Size gate: over about 100 lines of diff, block and bring the item back."

### Repository constraints

- An answer covers only what the question on screen said (R-MSEN9, R-CYFE7, R-G7ACS). A bulk answer can lose targets and
  never gain them, and a changed target needs a new answer.
- Requests carry the shown state as a precondition even when a question is skipped (R-9BG71).
- Replace creates the new session before it removes the old one, so a refused removal leaves two sessions. That is why
  the batch must not send a Replace it knows may be refused (R-HEN3Y).
- Closing Settings waits for a credential Delete already sent (R-NR1D5, R-PEX44, R-4EZSC). An unanswered Delete question
  in a form's own footer does not hold Settings open (R-T2QB1).
- Test changes follow `.agents/test-authoring.md`. New wording gets the user-facing text review
  (`.agents/user-facing-text-review.md`).

### The planner's choices

- **The single-session rule comes first in the stack.** The bulk change uses the same test for open tabs, so each PR is
  whole on its own.
- **Replace reuses Delete's test for open tabs** (`delete::asks_despite_skipping`). The maintainer asked for "as Delete
  does", and one test cannot drift apart.
- **With confirmations on, only sessions whose sole remaining process is an open tab join the batch.** The addition is
  about sessions with open tabs. An agent that may still be running stays with its session's own Replace.
- **The bulk question lists every session the press acts on.** An answer covers only what was listed, and the question
  for bulk Stop and Delete already works this way.
- **Cmd+W expires on the next input, not after a time.** The finding is a habit: the tab goes, and the next key is
  Cmd+W. Any other key or click means the user has seen the change. A timer would be a guess, and would need a clock in
  tests.
- **Any way the tab goes counts**: `exit`, a close from the shortcut or its button, or another window closing it. What
  matters is that Cmd+W's meaning changed under the user's hand.
- **It applies only when Cmd+W would delete the session.** Asking when another tab took over would annoy someone closing
  several tabs in a row.
- **A listed session whose row shows a newer run leaves the question instead of being reworded.** A row names its run
  only for a chat-view agent's failed run. In every other case the sign of a newer run is that the agent runs again. For
  bulk Stop and Delete, R-G7ACS accepts that a question follows a newer failed run whose words look the same. The
  maintainer accepted that gap for those questions only, so this one does not get it.

### Fallbacks

- If the Stop and Delete question's `Target` cannot carry a Restart/Replace row without changing what it does for Stop
  and Delete, add a third form of `BulkQuestion` beside its two, with the same rewording and the same filter on Confirm.

## Implementation outline

All code is in the desktop app, under `crates/gui/farhelm-gui/src/`. No protocol, helm, supervisor or stored state
changes are expected.

**Single Replace.** `begin` in `session_list/replace.rs` is the one place that decides between asking and sending, for
the session's menu, the header (`act_from_header` in `session_pane/header.rs`) and the card (`replace_from_card` in
`session_pane/card.rs`). Its `skipped` branch sends only when `delete::asks_despite_skipping(row)` is false. The
question already names open tabs (`replace::consequence`), and the card already draws it in place.

**Bulk Replace.** In `session_list/bulk.rs`:

- `How::of` returns a Replace whenever the setting is skipped, or the row's guard (`delete::guard`) is `NothingAlive` or
  `AgentEnded`. Any other guard with confirmations on is `CannotStart::WouldEnd`, as today. `AgentEnded` is exactly "the
  agent has ended and there are tabs to close". `DrawnStart::unavailable` follows from this.
- `bulk_start` asks when a target it will replace lists an open tab, and otherwise runs the batch as today.
- The drawn start target records this with its frame, as `DrawnTarget` records `asks` for Stop and Delete.
- Asking extends the question bulk Stop and Delete use (`BulkQuestion::Lifecycle`, with its `Asked` and `Target`), not
  the one for environments. Its rows, whole-value comparison, rewording and marked-and-shown filter in `confirm_bulk`
  already fit. A target gains a start form: its `How` and the failed run its row named.
- A Replace row uses the words of `replace::consequence`, which name the agent as well as the tabs. A Restart row says
  so when it stops an agent that may still be running.
- On a change of the store, the question shows a session's new action when it switches between Restart and Replace. It
  drops a session, with a line, when the failed run its row names is no longer the one listed (another run, or none
  where there was one, or the reverse), when `How::of` no longer gives an action, when the row is no longer one
  Restart/Replace is for (`startable`, which `How::of` does not check), or when its environment freezes. If only its
  last tab went, the question stays and still needs an answer.
- `confirm_bulk` turns a start target into `Queued::Start` with the `How` the question showed and the answer's mark. The
  check at its turn (`changed_since_press`) stays: a first tab opened since then stops that session with the existing
  line. One more tab beside those the question named does not, as with the session's own Replace.
- `REPLACE_WOULD_END` no longer needs to mention a terminal tab. `skip_session_confirmations_help` in
  `environment_ui.rs` names Replace beside Delete.

**Cmd+W.** `MainView::delete_or_close_tab` in `main_view.rs` calls `TerminalSet::close_shown`, and falls through to the
header's Delete when the main terminal is shown. `TerminalSet` (`terminal/set.rs`) records a `focus::Mark` when its
shown tab goes and the main terminal takes over: in `follow_tabs`, and where a confirmed close moves the choice. When
the Mac's shortcut falls through, the session pane asks if this press is the first since that mark. The Cmd+W key-down
is counted before its handler runs, so "none since" is never true; `focus.rs` needs a small way to compare. When
`close_shown` refuses the first press since the mark because the main terminal is not on screen yet, it takes the mark
again, so that press does not count. If anything else was pressed in between, it does not.

Make the decision in `session_pane.rs`, in a step only the Mac's shortcut uses: a click on the header's Delete keeps
following the setting. Pass "always ask" to `delete::begin` as an argument instead of changing its target. The mark is
per terminal set, in memory. `skip_session_confirmations_help` gains a sentence, for example "On a Mac, Cmd+W pressed
right after a terminal tab closes also asks."

**Credential.** `Editor::footer` in `settings/credentials/editor.rs` sends the Delete straight from its button. Add a
step that asks, following `ask_delete` in `settings/custom_agents.rs`: `prompt::ask_inline`, `starts_on_cancel`, drawn
in the footer's place, on the credential's frozen name. The confirmed answer calls the existing `delete`, which keeps
its own checks: if a recipe or host started using the credential meanwhile, nothing is sent, and the editor shows Delete
unavailable with the reason it already gives. A save that starts takes the question away. Update the function's comment
that says no question is asked.

Suggested words: "Delete this credential?", then "Delete <name>? Farhelm can't show or restore its secret." with
"Delete" and "Cancel".

**Close-tab shortcut.** `SessionPane::park` in `session_pane.rs` clears the terminal set's `shown_choice`
(`ActionFrame::clear`). With nothing recorded and a tab chosen, `close_shown` already does nothing.

**Out of scope:** Restart's questions, Stop, Replace with (its launch button already confirms), the wording of existing
Delete questions, other places a credential goes away, and Linux's delete shortcut, which has its own keys.

## Pull requests

1. **`plan/always-ask-before-hidden-loss/01-replace-with-tabs`**,
   `fix(gui): ask before replace closes open terminal tabs`
   - Finding: `card-replace-ends-hidden-shell-tabs.md`.
   - The single-session rule, for the card, the header and the session's menu, and the setting's help.
   - Rules: R-CR7XB, R-0CP42, R-3VXG8, R-9H18Q.
   - Tests: in `session_pane/card_tests.rs`, with confirmations skipped and a tab open, the card asks, names the tab,
     and Cancel sends nothing; `skipped_confirmations_replace_from_the_card_at_once` stays for a session without tabs.
     In `session_list/lifecycle_tests.rs`, the same pair from the session's menu and the header, updating
     `skipped_confirmations_stop_and_replace_on_the_click_with_their_rows_guards`. In `settings/transfer_tests.rs`,
     `the_skip_confirmations_help_names_configuration_import` also checks for Replace.
2. **`plan/always-ask-before-hidden-loss/02-bulk-replace`**, `fix(gui): ask once before a bulk replace closes tabs`
   - Finding: `trailing-bulk-replace-skipped-confirm-closes-tabs.md`, and the maintainer's addition for confirmations
     on.
   - Rules: R-HEN3Y, R-4B1FS, R-CR7XB, R-BTHWQ, R-MVW5B, R-G7ACS, R-BW9DK, R-9H18Q.
   - Tests in `session_list/bulk_start_tests.rs`: with either setting, two sessions with tabs and one without give one
     question that lists all three, Cancel sends nothing and keeps the marks, and Confirm sends each with the guard
     shown; no tabs, no question; a session that can resume and has tabs restarts unasked; a tab opened while the
     question is open rewords it; a session unmarked meanwhile is left out; a listed session whose failed run is
     replaced by another with the same error text leaves the question, whether it would be restarted or replaced, and
     Confirm sends nothing for it; so does a terminal agent's session whose agent runs again, with confirmations
     skipped; an agent that may still be running is named in its row; with confirmations on, a possibly running agent is
     still left out with its line. Update the tests there that expect a session with tabs to be left out or sent
     unasked.
3. **`plan/always-ask-before-hidden-loss/03-cmd-w-after-tab`**, `fix(gui): ask when Cmd+W follows a vanished tab`
   - Finding: `cmd-w-after-tab-exit-deletes-session.md`.
   - Rules: R-X3S14, R-CR7XB, R-0CP42.
   - In `settings/transfer_tests.rs`, the help names the case. Tests in `terminal/set/tests.rs`, beside
     `a_second_cmd_w_while_the_tabs_close_is_in_flight_does_nothing`: the shown tab exits, the next Cmd+W asks and sends
     nothing; the same after closing the tab with Cmd+W; a Cmd+W refused before the main terminal shows, then another
     once it does, asks; with another key or a click in between, Cmd+W deletes unasked, also when a refused Cmd+W came
     after that key; the header's Delete button follows the setting; with another tab taking over, Cmd+W closes that
     tab.
4. **`plan/always-ask-before-hidden-loss/04-credential-delete`**, `fix(gui): ask before deleting a saved credential`
   - Finding: `credential-delete-asks-nothing.md`.
   - Rules: R-RW2E7, R-4PAGG, R-YNKQ8, R-2805S, R-2JC9M.
   - Manifest: add `crates/gui/farhelm-gui/src/prompt` to `depends` in
     `crates/gui/farhelm-gui/src/settings/credentials/CONTRACT.md`.
   - Tests in `settings/credential_tests.rs`: Delete asks with focus on Cancel and sends nothing until confirmed, also
     with confirmations skipped; the question goes when a save starts; confirming after a recipe began using the
     credential sends nothing and shows why. Tests that press Delete once now confirm it too
     (`a_close_waits_for_a_credential_delete`, `a_refused_credential_delete_stops_the_close_that_waited_for_it`,
     `back_and_cancel_wait_for_a_save_or_delete`).
5. **`plan/always-ask-before-hidden-loss/05-close-shortcut-after-return`**,
   `fix(gui): ignore the close-tab shortcut until its tab is shown`
   - Finding: `close-shortcut-ends-unseen-session-tab.md`.
   - Rules: none change (R-M0DN7 already requires it).
   - Test beside `escape_waits_for_a_parked_surface_to_be_shown_again`: leave a session with a tab shown, return, and
     press the shortcut before the next frame; nothing is sent, also when the session became unavailable meanwhile, and
     no Delete starts. After `show_next_frame` it closes the tab.

## Done

Every pull request listed above exists as an open draft, holds its ledger and queue bookkeeping, and has passed its
review gate, and the latest `## Decisions` entry in this file, if there is one, is satisfied. Delivering the report is
your closing step, not part of the goal. Merging is not your job.

## Spec compliance

The planning review checked this plan against the module spec tree. `plans/.agents/executing.md`, "Executing one plan",
steps 8 and 11, run the review again on the built work, and `.agents/spec-compliance-review.md`, "Repeating a review",
says when a pass has to be repeated. Each rule edit below belongs in the pull request named with it. A rule change that
needs the maintainer and is not listed here is a block. Verified local text and spec corrections do not restart ordinary
code review, scope reassessment or unaffected runtime checks.

Each pull request that settles or changes a rule below by the maintainer's decision also adds one dated entry to that
rule's `HISTORY.md` under `spec-lore/`: the rule IDs, what the maintainer decided and on which date, and the triage
outcome as the source. The date is 2026-12-24 unless this file gives another. Where the history already records a
confirmation or a choice this replaces, the entry says so (R-SMCM7, R-4DGJ9).

### Must honor

- R-KJ5VF (`CONTRACT/global.md`): Replace asks by the same rule from every control.
- R-0GZCQ (`CONTRACT/global.md`): a refused credential Delete shows its error and closes nothing.
- R-MSEN9, R-9BG71, R-T55JR, R-WDCMN (`CONTRACT/destructive-consent.md`): what an answer covers, the preconditions sent,
  naming what still runs and would stop, and where focus goes after an answer.
- R-HXPNJ, R-KZ5JW (`CONTRACT/destructive-consent.md`): what the switch never skips. Unchanged.
- R-CYFE7, R-DT3YT, R-TS3VJ, R-45WFZ, R-2TZ5M, R-0Q647 (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`): frozen
  questions, drawn state, answers only once shown, and focus after a bulk question.
- R-CA47T (`crates/gui/farhelm-gui/src/session_pane/CONTRACT.md`): the card's Replace asks inline and reuses the row's.
- R-S4T8H, R-GG433, R-PWN9D (`CONTRACT/session-view.md`): the card hides the tab strip; header questions.
- R-PAD9D (`CONTRACT/sessions-delete.md`): a Delete with open tabs always asks. Unchanged.
- R-CH7N8, R-3V5KZ, R-QJK5S, R-T6SEX, R-YRP81, R-87FAP, R-E517W, R-Q4DVY, R-7VQSH (`CONTRACT/session-list.md`): Restart
  when possible, when the button is offered, rows left out, changed rows, one request per host at a time, failures and
  progress on their rows, marks.
- R-M429Y, R-399SH (`crates/farhelm-proto/CONTRACT.md`): the host's checks on a marked Replace, and the guard.
- R-5939G (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`): guards come from the displayed snapshot.
- R-M0DN7, R-XEHXG, R-453WA (`CONTRACT/terminal-tabs.md`): the close-tab shortcut acts only on a tab on screen, and a
  refused Cmd+W does not use up the question.
- R-6V6DF, R-8E0C9, R-KR9GC, R-DK175 (`CONTRACT/keyboard-focus.md`): fresh input, what counts as one, focus inside
  dialogs, focus on closing.
- R-CQFT2, R-4G1V6, R-87W6Z (`CONTRACT/environments-credentials.md`): Delete is unavailable while the credential is
  used; the editor's other promises hold.
- R-NR1D5, R-56SP9, R-T2QB1 (`CONTRACT/settings-and-preferences.md`), R-4EZSC
  (`crates/gui/farhelm-gui/src/settings/INTERNALS.md`) and R-PEX44
  (`crates/gui/farhelm-gui/src/settings/credentials/INTERNALS.md`): closing Settings around a credential Delete.

### Must change

- **R-CR7XB** (`CONTRACT/destructive-consent.md`), PRs 1, 2 and 3.
  - Current: "Exceptions: an environment session's Delete (R-KZ5JW); any session Delete (single or bulk) while a target
    has an open terminal tab (R-PAD9D, the sessions-delete part); and the questions of R-HXPNJ."
  - Planned: "Exceptions: an environment session's Delete (R-KZ5JW); any session Delete (single or bulk) while a target
    has an open terminal tab (R-PAD9D, the sessions-delete part); a Replace, single or bulk, that would close an open
    terminal tab; the Mac's `Cmd+W` right after a shown terminal tab went (R-X3S14); and the questions of R-HXPNJ." PR 1
    adds Replace without "single or bulk"; PR 2 adds those words; PR 3 adds the `Cmd+W` clause.
  - PR 2 also changes "the running-program check of the marked bar's Restart/Replace Replace" to "the marked bar's check
    for an agent that may still be running, for sessions it would Replace".
  - Follows from the settled decision; the ledger names the rule.
- **R-0CP42** (`CONTRACT/destructive-consent.md`), PRs 1 and 3.
  - Current: "notes the exclusions: YOLO, host, trash and configuration-import questions, deleting a session with open
    terminal tabs (R-PAD9D), and deleting a sandbox or container session (R-KZ5JW)."
  - Planned, PR 1: "deleting or replacing a session with open terminal tabs (R-PAD9D, R-CR7XB)". PR 3 adds to the
    exclusions: "and, on a Mac, the `Cmd+W` pressed right after a shown terminal tab went (R-X3S14)".
  - Follows from the settled decision; the ledger names the rule.
- **R-3VXG8** (`CONTRACT/session-view.md`), PR 1.
  - Current summary: "Skip session confirmations applies to the top row's Stop, Delete, Replace and Restart questions,
    the interrupted card's Replace and tab Close, with the screen's consent and existing guards (limits in R-CR7XB)."
  - Planned: the summary stays; the detail adds "Replace, from the top row or the card, still asks while the session has
    an open terminal tab, which the card does not show."
  - Follows from the settled decision; the ledger names the rule.
- **R-9H18Q** (`CONTRACT/sessions-restart.md`), PRs 1 and 2.
  - Current: "Replace keeps its confirmation unless session confirmations are skipped; the marked bar's Restart/Replace
    replaces unasked only when it shows nothing that may still be running, or confirmations are skipped."
  - Planned: "Replace keeps its confirmation unless session confirmations are skipped and the session shows no open
    terminal tab; the marked bar's Restart/Replace asks once when a session it would replace shows an open terminal tab,
    and otherwise replaces unasked only sessions that show nothing that may still be running, or any when confirmations
    are skipped." PR 1 changes the first half, PR 2 the second.
  - Follows from the settled decision.
- **R-HEN3Y** (`CONTRACT/session-list.md`), PR 2.
  - Current summary: "Restart/Replace leaves out a row whose Replace would end something possibly running, with a line
    pointing to its own Replace, unless session confirmations are skipped."
  - Planned summary: "Restart/Replace leaves out a row whose Replace would end an agent that may still be running, with
    a line pointing to its own Replace, unless session confirmations are skipped; an open terminal tab does not leave a
    row out, but makes the press ask (R-4B1FS)." In the detail, "Because Replace's own question is skipped, a row whose
    Replace would end something that may still be running, such as an open terminal tab, is left out" becomes "A row
    whose Replace would end an agent that may still be running is left out". The last sentence and the why stay. Title:
    "Rows whose Replace would end a running agent".
  - Follows from the settled decision (the ledger names the rule) and the maintainer's addition of 2026-12-24.
- **R-4B1FS** (`CONTRACT/session-list.md`), PR 2.
  - Current: "Restart/Replace runs on the click with no question; each request is the row's unasked one (Restart with an
    unasked click's consent, Replace with the displayed row's Delete guard)." Title: "Restart/Replace asks nothing".
  - Planned: "Restart/Replace runs on the click with no question, unless a session it would replace shows an open
    terminal tab: then one question covers the whole press, whether or not session confirmations are skipped. Each
    request is the row's unasked one (Restart with an unasked click's consent, Replace with the displayed row's Delete
    guard)." Title: "When Restart/Replace asks". The detail adds: "The question lists every session it would act on. A
    session whose listed failed run is no longer the one shown, whose agent runs again, or that can no longer be started
    from here leaves it with a line on its row. Cancel sends nothing and keeps the marks."
  - Follows from the settled decision and the maintainer's addition of 2026-12-24.
- **R-BTHWQ** (`CONTRACT/destructive-consent.md`), PR 2.
  - Current summary: "Bulk Stop and Delete ask once if any target needs confirmation, unless Skip session confirmations
    is on; environment Delete and bulk Delete of any target with open terminal tabs always ask. …"
  - Planned: "…environment Delete, bulk Delete of any target with open terminal tabs, and Restart/Replace when it would
    replace such a target always ask. …" The detail adds the same case with a pointer to R-4B1FS.
  - Follows from the settled decision and the maintainer's addition of 2026-12-24.
- **R-MVW5B** (`CONTRACT/destructive-consent.md`), PR 2.
  - Current detail starts: "Repeat single Delete's conditional managed-checkout warning."
  - Planned: adds "A Restart/Replace question says for each row whether it restarts or is replaced, which open tabs a
    Replace closes, and whether an agent that may still be running is stopped."
  - Follows from the settled decision.
- **R-G7ACS** (`CONTRACT/destructive-consent.md`), PR 2.
  - Current detail: "Accepted gap: an open bulk Stop, Delete, or Stop and suspend question follows a newer failed run."
  - Planned: that text stays. The detail adds after the gap: "A Restart/Replace question (R-4B1FS) does not share this
    gap: a session whose listed failed run changes, whose agent runs again, or that can no longer be started leaves the
    question with a line on its row."
  - Follows from the maintainer's addition of 2026-12-24. No guarantee is weakened.
- **R-BW9DK** (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`), PR 2.
  - Current: "The centered bulk Stop, Delete, Suspend and Stop and suspend questions can be reworded in place."
  - Planned: "The centered bulk Stop, Delete, Restart/Replace, Suspend and Stop and suspend questions can be reworded in
    place."
  - Follows from the settled decision.
- **R-X3S14** (`CONTRACT/desktop-chrome-and-ui.md`), PR 3.
  - Current detail: "The shortcut keeps the header Delete's ordinary confirmation and busy rules. In the Mac app it
    deletes while the session's main terminal is shown; with a shell tab shown, Cmd+W closes that tab instead (the
    terminal-tabs part)."
  - Planned: adds "When the shown shell tab goes and the main terminal takes its place, a Cmd+W pressed before any other
    key press or click asks before deleting, even with Skip session confirmations on. A Cmd+W that did nothing because
    the main terminal was not on screen yet (R-M0DN7) does not end this. Why: the press was meant for the tab, and it
    would end the session unasked." The summary's "with its usual confirmation" gains "(and always asking right after a
    shown shell tab went, on Mac)".
  - Follows from the settled decision; the ledger names "R-PAD9D or R-X3S14".
- **R-RW2E7** (`CONTRACT/environments-credentials.md`), PR 4.
  - Current: "Editing a credential opens in place with Back, Name, a write-only secret field, Delete, Cancel and Save."
  - Planned: adds "Delete always asks in place, starting on Cancel, whether or not session confirmations are skipped."
    The detail, empty today, adds: "Why: Farhelm never shows the secret again, and Delete sits beside Cancel and Save."
  - Follows from the settled decision; the ledger names the rule.
- **R-4PAGG** and **R-YNKQ8** (`CONTRACT/keyboard-focus.md`), PR 4.
  - Current R-4PAGG: "Prompts that warn of an unexpected risk, and confirmations that irreversibly delete a disposable
    sandbox or container host or replace the active configuration through an import, start on Cancel."
  - Planned R-4PAGG: "…irreversibly delete a disposable sandbox or container host or a saved credential, or replace the
    active configuration through an import, start on Cancel." Its detail adds at the end "Deleting a saved credential
    starts on Cancel too (R-RW2E7)." R-YNKQ8's summary ends "…as does deleting a disposable sandbox or container host or
    a saved credential, or replacing the configuration through an import (R-4PAGG)." R-4PAGG's title becomes "Unexpected
    risk, disposable host or credential deletion and configuration import start on Cancel".
  - Follows from the settled decision ("starting on Cancel").
- **R-2805S** (`CONTRACT/keyboard-focus.md`), PR 4.
  - Current detail: "a Settings form (a custom agent's or a recipe's)"
  - Planned detail: "a Settings form (a custom agent's, a recipe's or a credential's)". The summary stays.
  - Follows from the settled decision ("Ask in place", "like deleting a recipe does").
- **R-2JC9M** (`crates/gui/farhelm-gui/src/settings/INTERNALS.md`), PR 4.
  - Current detail: "A recipe's or custom agent's inline Delete question can replace that footer row."
  - Planned detail: "A recipe's, custom agent's or credential's inline Delete question can replace that footer row." The
    summary stays.
  - Follows from the settled decision.

Each rule's `enforced_by` list gains the PR's new tests.

### Concern answers

- R-3BX7G (supervisor wire): no. A bulk Replace may now carry, with confirmations on, a guard it already carries with
  them off. No field or meaning changes.
- R-6D400 (terminal and agent host wire): no.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): no. The setting's stored value and default stay; what it skips narrows.
- R-QMPWJ (running sessions): no.
- R-C5698 (installer and updater layout): no.
- What an older or newer component sees: no. Every request already exists.
- What survives a restart: no.
- Installer, updater, bundle or release site: no.
- Commands agents are taught, or what an agent sees: no.
- Outbound connection, credential, trust decision or destructive action: yes. Four destructive actions ask where they
  did not. One reaches further: with confirmations on, a confirmed bulk Replace can now close open tabs. Contracts:
  `CONTRACT/destructive-consent.md`, `CONTRACT/environments-credentials.md`.
- A branch per harness or provider outside its place: no. The setting's help stays in the exhaustive UI module.

### Routing

- `scripts/spec-for crates/gui/farhelm-gui/src/session_list/replace.rs crates/gui/farhelm-gui/src/session_list/bulk.rs crates/gui/farhelm-gui/src/session_pane.rs crates/gui/farhelm-gui/src/session_pane/card.rs crates/gui/farhelm-gui/src/session_pane/header.rs crates/gui/farhelm-gui/src/terminal/set.rs crates/gui/farhelm-gui/src/focus.rs crates/gui/farhelm-gui/src/main_view.rs crates/gui/farhelm-gui/src/settings/credentials/editor.rs crates/gui/farhelm-gui/src/environment_ui.rs crates/gui/farhelm-gui/src/prompt/CONTRACT.md`
- `scripts/spec-for --part destructive-consent`
- `scripts/spec-for --part session-list`
- `scripts/spec-for --part sessions-lifecycle`
- `scripts/spec-for --part sessions-restart`
- `scripts/spec-for --part session-view`
- `scripts/spec-for --part sessions-delete`
- `scripts/spec-for --part desktop-chrome-and-ui`
- `scripts/spec-for --part terminal-tabs`
- `scripts/spec-for --part keyboard-focus`
- `scripts/spec-for --part environments-credentials`
- `scripts/spec-for --part settings-and-preferences`

## Release note

No release note needed.
