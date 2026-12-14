### What this was about

Eleven triage outcomes from reviews of the Settings dialogs, the quick switcher, Rename, Welcome, Wayland paste and the
recent change that returns focus to where it was when a dialog or question closes, each fixed in its own PR:

- **Custom agent footers took presses meant for another page.** Holding the mouse on one custom agent's Save, switching
  to another custom agent's page with the keyboard and releasing saved the second agent's draft, because every custom
  agent page used the same button ids. The ids are now per page, and Save and Discard act only on the draft the screen
  last showed.
- **A refused save that stopped Settings from closing was often off screen.** When closing waits on a save and the save
  is refused, Settings stays open on that page, but in a low-height window the reason sat below the fold. Settings now
  scrolls the refused control and its reason into view. A credential save that did not reach every host also no longer
  moves focus to the host list's Add button, whose scroll-into-view hid the list of hosts it had just scrolled to.
- **The Settings search lost the user's selection** whenever the custom agent list changed elsewhere (another window,
  the CLI, an agent), so a following Enter opened a page the user had not picked. The selection now follows its entry.
- **Discard in "Save changes before closing?" looked broken** when a draft changed while the question was open (a custom
  agent deleted elsewhere, say): the question closed and Settings stayed open on an unrelated page. Discard now shows
  the changed draft's form, as Save already did.
- **A closing Save could dismiss a leftover Delete question.** While a close's Save ran, the user could open the Delete
  question for a leftover Tensorlake sandbox or Podman container, or confirm one; when the Save finished Settings closed
  anyway, dropping the question and hiding a failed Delete. Settings now stays open over such a question or Delete.
- **The quick switcher's header hints were fragments to a screen reader.** The strip that teaches its hidden commands
  now carries one spoken sentence per mode.
- **Rename hid characters an agent or the CLI had slipped into a title** (zero-width or right-to-left marks). The dialog
  now shows the title escaped when escaping changes it.
- **The Welcome dialog showed a ⌘N hint that does nothing there**, since global shortcuts are off while it is open. The
  dialog drops it; the empty pane, where ⌘N works, keeps it.
- **On Wayland, Enter can submit a form before a paste lands.** The rule on Wayland paste ordering now says so, as you
  chose at planning (state the tradeoff rather than make Enter wait). Documentation only.
- **The quiet hours Start and End search results opened at the top of Notifications** with both hour selects out of
  sight. They now open at the selects.
- **Two questions still sent focus to a fixed place after the focus-return change.** Cancelling the Stop or Delete
  question for marked sessions now returns focus to where it was before (on the Mac usually the terminal) rather than to
  the marked bar's menu. In the Templates editor, Keep editing or Escape on "Save these changes before leaving?" now
  returns to the field the user was editing, such as Model, instead of always to Name, falling back to Name only when
  focus had left the editor.

You approved every spec rule change these needed, word for word, at planning (2026-12-13).

### Things you should know

- **Mac clicks in the Templates leave question.** On the Mac a click on a Templates button gives focus to no control,
  and the dialog itself takes focus. Judged by where focus is when the question opens, every Mac click (another
  template, Duplicate, Close) would have counted as leaving the editor and sent Keep editing to Name, which contradicts
  the approved Templates rule naming "a macOS click" from Model as a case that stays in the editor. The question
  therefore judges by where focus was as that click's press began, a record that goes stale at the next key or click. I
  kept the approved product texts word for word; read very literally, the general focus-return rule's exception and the
  Templates leave-question rule could be taken to send such a click to Name (R-DK175, R-W310D, R-1AB5B). All reviewers
  agreed the reading is sound and needs no new approval.
- **Linux differs from the Mac in two places,** both following the rule that a Linux click focuses the button:
  cancelling the marked sessions' Stop or Delete question returns to the pressed button, and in Templates a click on
  another template, New or Close moves focus out of the editor first, so Keep editing then goes to Name.
- **Settings stays open over a leftover Delete without saying why.** It stays on the page already shown (see the open
  questions).
- **An ordinary credential Save (not part of a close) that does not reach every host still moves focus to Add,** as
  before; only the close path changed.
- **The Wayland rule names only Enter.** Clicking Send overtakes a pending paste the same way, and Settings fields that
  lock only while saving can still take a late paste after submit. The approved text was kept word for word.
- **One spec part got a size allowance:** the approved Wayland paste text took its part 239 bytes over the size budget,
  and that was allowed rather than trimming unrelated rules.
- **Not observed on real hardware:** the quick switcher's spoken hints were checked through the accessibility tree, not
  with a screen reader; the Welcome dialog's change is proven end to end only for the Mac, where the ⌘N hint appears.
- **Custom agent Command search results** still keep focus in the search field rather than opening at the Command field,
  as they did before; only the quiet hours results changed.
- **Built on an older main.** As instructed, the stack was built on the main it was claimed at and not rebased; main has
  since reorganized spec modules and tightened summaries, so the landing rebase carries it across those.

### Open questions and possible follow-ups

- **Say outright that a Mac click is judged from before its press?** Options: add a clause such as "for a click, before
  its press" to the general focus-return rule and the Templates leave-question rule, or leave the texts as they are and
  rely on the Templates rule, which already names a macOS click from Model as staying in the editor. Recommendation: add
  the clause; it changes no behavior and closes the literal-reading gap above.
- **Should the Templates dialog keep focus in the field on clicks that land on something that cannot take focus,** like
  the dialogs an approved rule lists as doing so (R-K8WN2)? Yes: Mac clicks inside it leave focus in the field
  everywhere, including after Escape out of a menu opened from it (today that returns focus to the dialog, not the
  field); it adds a dialog to an approved list, so it needs your approval. No: the leave question already behaves as
  approved. Recommendation: no for now; revisit only if the menu case bothers anyone.
- **Trash confirmation focus.** Cancelling the Trash dialog's global confirmation deliberately puts focus on "Delete
  all", Mac clicks included, which the general focus-return rule's list of exceptions does not cover (R-SD38R, R-DK175).
  It predates this plan. Options: add it to the exceptions (the confirmation takes focus when it opens, so returning to
  the button that asked keeps a keyboard user at the action), or make it return to where focus was before, like every
  other question (consistent, but focus may land outside the dialog's footer). Recommendation: add the exception.
- **Should Settings say why it stayed open over a leftover Delete?** Options: leave it (it stays on the page already
  shown, with no explanation); jump to the leftover's page (explains it, but can clear a search and move focus after the
  user moved on, which no rule allows today); or show a short notice on the current page. Recommendation: leave it; it
  only happens when a Delete is pending while a closing Save finishes.
- **Focus after a keyboard Save on "Add custom agent"** lands on the footer's Close (noticed, unchanged here). Where it
  should land (the new agent's page, say) is undecided. Recommendation: a small follow-up to decide and fix.
- **Another queued plan may need a touch-up:** the core regression tests plan (`core-regression-tests`) may cite the old
  custom agent Delete button id, which the first PR made per page; its file should be checked before it runs.
- **Optional tests.** Recommended: a Mac click on a pinned row's Move up while the terminal has focus (covers the
  pinned-row Move part of the focus-return cleanup, so far tested only from the keyboard), and a closing Save over a
  Tensorlake leftover's Delete question. Lower value: Enter pressed during a slow Wayland paste; Tensorlake's key and
  file-type refusals in a low-height Settings window; the "Current name" line Rename shows when renaming a group.

### The PRs

- #5453 fix: keep held presses off other custom agents' footer buttons
- #5470 fix: scroll to the reason a Settings close stopped
- #5476 fix: keep the Settings search selection across agent catalog pushes
- #5478 fix: show the changed draft when Discard leaves Settings open
- #5483 fix: keep Settings open over a leftover Delete when a close save ends
- #5486 fix: name the quick switcher's header hints for screen readers
- #5507 fix: show a hidden-character title escaped in Rename
- #5510 fix: drop the inert ⌘N hint from the Welcome dialog
- #5514 docs: say Enter can overtake a Wayland text-field paste
- #5521 fix: open quiet hours' search results at their hour selects
- #5550 fix: return focus where it was from bulk and Templates questions

### Checks

- **Run, per PR:** each PR's own tests and its module's test group through the test recorder, all passing; for every
  behavior fix, a negative check showing the new tests fail without the fix (retained); clippy with warnings denied,
  rustfmt, the test-sleep checker, the changelog format check, dprint on changed Markdown and the spec checker (no
  errors) on each PR. The recorder run ids are listed per PR in the plan's working log
  (`plan/settings-dialogs-and-focus`).
- **Run, whole stack:** the full desktop GUI library test suite (4,068 tests, all passing; recorder run
  `ceb95ec9-ca69-4100-be01-f6e7a6cbf2f5`) on the top PR with every lower PR beneath it.
- **Reused:** the top PR changed after that full run only in comments, test docstrings, one test assertion removed (it
  could never fail) and a type alias; a focused run of the affected test groups (537 tests) passed on that revision
  (recorder run `f6c390f3-b29d-4906-8bff-b04c367217a9`).
- **Skipped:** GUI pixel goldens (no drawn pixels changed); runtime tests for the Wayland PR (documentation only); helm,
  supervisor, installer and provisioning suites (nothing outside the desktop GUI and its specs changed).

### Review gate

Every PR passed its independent code review (Opus 5.5, high effort), and every PR that edited a spec had its own
spec-compliance review. Several were corrected locally after review (wording, comments, tests); the Templates PR was
reviewed again after its Mac-click change, and once more on the fixes that followed. The final whole-stack
spec-compliance review, in three parts, was clean at this revision: nothing violated, stale or missing and nothing
needing your decision, apart from the notes under "Things you should know" and the follow-ups above.

### Landing

#### What else landed, and how it met this plan

This stack was built on an older main. Since then main gained terminal-tabs-menus-and-streams,
launcher-and-template-fixes, experimental-agent-labels, direct-agent-startup-and-replay, a batch of retired-agent, host
credential, conversation clear and notification fixes, and a reorganization of the spec files that split Settings' rules
into one module per section. This was the round's only plan.

The rebase conflicted in the shared triage and review-queue records, where both sides were kept, and in two places of
the last PR (focus returning from the marked sessions' questions and from the Templates leave question):

- Main had just changed the marked sessions' menu so that a metadata action keeps focus in the terminal. Both changes
  rest on the same rule, that closing something returns focus to where it was before it opened, and they agree. The
  merge keeps main's description of how the menu returns focus, and nothing left calls the helpers this plan removed.
- Main had bound the Templates editor's controls to the editor that drew them. The merge keeps that binding and adds
  this plan's tracking of where focus is inside the editor around it.

Apart from those two merges, the plan's changes came through line for line. The cross-plan review and the spec reviews
found no other interaction; in particular, the Settings rules the plan edits stayed where the reorganization left them
and still read as the plan assumed.

#### Reviews at landing

The cross-plan review and the spec-compliance review (two shards) ran on the rebased stack. The landing made three
fixes:

- The first PR makes custom agent footer buttons act only on the page the window showed, and its code cites the rule
  that input acts on the frame the user was shown. Since the reorganization that code belongs to the new Custom agents
  module, which did not declare that rule, so future changes there would not have been checked against it. The module
  now declares it. Because that widens what reviews of the module read, a fresh delta review checked the fixed stack. It
  found the same gap in the Settings search module, whose fix in this plan keeps Enter on the result the user was shown,
  and judged that code compliant with the rule; the search module now declares it too.
- The approved Templates rule said that Keep editing or Escape go to the Name field after a click on Close "when that
  click moved focus outside the editor". On the Mac a click on Close leaves no control focused, so read literally that
  sent focus to Name, against the other approved Templates rule, which names a Mac click from Model as staying in the
  editor, and against the code. The rule now says a press that focused no control is judged by where focus was as the
  press began. Behavior is unchanged, and a history entry records the edit. This answers the report's first open
  question the way the report recommended, for the Templates rule only; the general focus-return rule keeps its approved
  text. If you prefer the original wording, that is a follow-up.
- A code comment on the marked bar's Stop and Delete buttons still said they were where a cancelled question returns
  focus; it now says what this plan made true (worded as the delta review proposed).

The reviews also noted that the general focus-return rule lists its exceptions as if complete while the Trash
confirmation is another one. That predates this plan, and the report already raises it as an open question.

So: reviewed, then verified via delta review (the manifest edges and the Templates clause), with the code comment
corrected locally.

#### Checks

Checks run now, on the rebased stack before the landing fixes:

- `python3 -B scripts/spec-for check`: 0 errors; `cargo fmt --check`; `dprint check` on the changed Markdown files;
  `python3 releasing/check-changelog.py format`; `python -B scripts/check-test-sleeps.py` (0 unexplained);
  `python3 scripts/check-agents-md.py`: all pass.
- On the arm64 Linux test worker: `cargo clippy` (workspace with all targets, and the shipped binaries) clean apart from
  one warning already on main; the desktop app's library tests through `python3 scripts/record-test-run.py` (9bf62e71,
  4125 passed).
- The full GPUI golden comparison, `python3 scripts/check-gui-goldens.py` through the recorder (b4bb24cf): every picture
  matches. The executor had skipped it; the landing ran it because the plan changes drawing code in Settings, Welcome,
  Rename, the quick switcher, the prompt and the shared radio group.

After the landing fixes only two module manifests, rule text, history and one code comment changed, checked with
`spec-for check` (0 errors, and the one new warning gone), `dprint check` and `cargo fmt --check`; the runs above still
cover the code.

Skipped: helm, supervisor, protocol and end-to-end suites, because the plan changes nothing outside the desktop app and
its specs; the full test battery and the desktop and browser suites, because the runs above cover every crate the plan
changes.
