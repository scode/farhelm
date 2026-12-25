# Recent setups and the switcher keep their place

Clicks and Enter in the session launcher's side column, the quick switcher and the template list always act on the row
the user chose. When a row cannot be used, the reason appears where the user pressed.

## Goal

- A press on a recent setup in the launcher's side column fills the form from that setup or does nothing. It never fills
  it from a setup that moved into its place while the button was down.
- A template's shortcut chooses its folder by the session that was open at the press, even when the user opens another
  session before the launch goes out: that session's folder if it is on the target host, else the host's last used
  folder. An open New dialog still follows the open session.
- A template named `heading` and the "Templates" section title do not share an element id.
- Enter on a side column row that cannot be used shows its reason under the search field, on the Agent and the Command
  tab alike. That includes a recent setup with a retired container choice.
- The words of a highlighted search result that cannot be used are as readable as those of any highlighted result.
- With an agent chosen, a folder typed in the spelling an earlier launch used brings up the recent setups of that
  folder, also when the folder's saved spelling is another one.
- Typing `~/src` in the quick switcher finds sessions whose folder is shown as `~/src…`, and marks the matching
  characters.
- The quick switcher's hint says that Enter on an unmatched name opens New with that name. It no longer says that it
  starts a session.
- In the switcher's `tl:` list, a template added, removed or renamed elsewhere never moves the highlight or Enter to
  another template.
- When templates cannot be read for a moment, the template list (Cmd+J) and the `tl:` list keep the chosen template.
- While a launch is pending or a host change is under way, the switcher's New, Quick launch and template rows are drawn
  as unavailable with the reason. Enter on one leaves the switcher open with the typed text and shows the reason.
- Picking a session that the current listing proves gone keeps the switcher open, says "That session is no longer
  available" and removes the row. The sidebar's filters and the open session stay as they are.

## Outcomes

- `trailing-launcher-start-recents-slot-keyed.md` (`fix spec+code`): name each recent setup row by the setup it shows,
  as search results do, and extend the rule about presses on vanished rows (R-WHFSN) to recent setups. The entry expects
  most of the diff to be tests and docs scripts. PR 2.
- `session-click-redirects-pending-quick-launch.md` (`fix code`): remember which session was open at the press and use
  it for a launch still out of sight, as the waking case already does. An open New dialog can keep following the open
  session. PR 3.
- `trailing-launcher-template-heading-id-collision.md` (`fix code`): give the section title an id that no template row
  can produce. PR 1.
- `refused-side-column-row-silent-on-enter.md` (`fix code`): show the reason under the search field on Enter, as search
  results do, leaving the disabled state's accessibility aside. PR 1.
- `refused-search-row-unreadable-on-highlight.md` (`fix code`): use the highlighted text colors whenever the row is
  drawn with the highlight fill, disabled or not. PR 1.
- `retired-container-refusal-hidden-on-command-tab.md` (`fix code`): show the reason under the search field, as typed
  search does, so it appears on both tabs. Size gate: if the diff for this outcome goes over about 100 lines (code,
  tests and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), it blocks. PR 1.
- `recent-setups-vanish-for-other-spelling.md` (`fix code`): also match the typed path against the spellings recorded
  with the recent launches, which carry both the typed and the real path. PR 1.
- `switcher-search-misses-home-abbreviation.md` (`fix code`): match the abbreviated folder as well as the raw one, take
  the better result, and adjust the highlighting for a match in the abbreviated form. PR 4.
- `switcher-hint-says-enter-starts-session.md` (`fix code`): change the visible words to match the screen-reader
  sentence, for example "on no match opens New with that name". PR 4.
- `cmd-j-choice-lost-after-failed-template-read.md` (`fix code`): keep the remembered choice while the templates cannot
  be listed, with a test that turns the list unavailable and back. PR 4.
- `switcher-template-highlight-moves-on-push.md` (`fix code`): remember the chosen template by name in `tl:` mode too,
  reusing what Cmd+J does. PR 5.
- `switcher-launch-rows-silent-while-launcher-busy.md` (`fix spec+code`): draw the rows as unavailable with the reason
  other New buttons already show ("Wait for the pending launch to finish"), and leave the switcher open with the typed
  name on Enter. Do it after the queued plan that changes the same conditions. The rule (R-SETXJ) states the behavior.
  PR 6.
- `switcher-pick-of-gone-session-is-silent.md` (`fix code`): at the pick, if the current list proves the session gone,
  keep the switcher open, say "That session is no longer available" and drop the row. With a filter on, either accept
  the gap or ask the helm first. PR 7.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

### By the maintainer (2026-12-24)

- Stray input is ignored as the council advised, which covers the recent setups, the `tl:` list and the template list.
- The user's last choice wins, and typed text stays where it is. That covers the hidden quick launch and the recent
  setups of a folder typed in another spelling.
- Whatever was refused or dropped is reported where the user acted. Only rarity and small consequence weighed against
  extreme complexity would be a reason to leave a case out.
- Everything works with the keyboard alone. Every message that says something untrue gets the smallest correction that
  makes it true. The ordinary bugs and the small internal loose ends in this plan are fixed.

### By the planner

- **Rows get their id from the setup, not from their position (PR 2).** Remembering the pressed setup, the entry's
  alternative, would need its own mouse tracking. R-SAMRN already asks for ids that name the thing.
- **The docs screenshot scripts stay untouched (PR 2).** The entry expects edits there, but
  `review_feedback_queue/.agents/execute-outcomes.md` and `website/AGENTS.md`, "Regular changes do not edit docs pages",
  forbid them in a triage fix, and `scripts/docs-shots/release-notes.py` describes published, frozen shots. A note in
  `website/docs-notes.d/` tells the next docs session that `scripts/docs-shots/start-a-session.py` still names
  `launcher-recent-0` and `launcher-recent-2`, and that `launcher-recent-heading` and `launcher-recents` are fixed ids.
- **The hidden launcher stores the session of the press (PR 3).** Ignoring the open session, as a waking launch does,
  would be enough for most cases, because the default is pending only when that session gave no folder. It would be
  wrong for a template sequence that switches from host A to B and back to A, where the session on A counts again. The
  template step that switches hosts and the folder default settled later both use the stored session. It is stored as
  the listed row, not as a key, because a session the sidebar's filter hides leaves the pushed list once another one is
  opened.
- **The better of the raw and the abbreviated folder counts (PR 4),** as the entry says. Searches that work today keep
  finding the same sessions. The only change in order is that a query starting with `/` right after the home folder now
  counts as a word start, since `~` is no letter.
- **A chosen `tl:` template that is gone stays chosen (PR 5).** Enter then opens New with the refusal that exists for a
  missing template, as in the Cmd+J list. The exact-name preference (R-PZRJ5) stays the Cmd+J list's alone.
- **One condition for all launch rows (PR 6):** the one that already disables New and its companions
  (`menu::launcher_wait`). A New form waiting for the user does not make them unavailable, since the plan this one waits
  for makes such a pick bring that form back.
- **Auto-repeats of a held Enter pick nothing in the switcher and the template list (PR 6).** A refused Enter now leaves
  the dialog open, so a held key could otherwise launch when the wait ends, or open the session below a removed one.
- **With a filter on, the gap is accepted (PR 7),** as the entry allows. Asking the helm first would delay every pick
  under a filter to cover a rare race. The new rule names the gap.
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-WHFSN.

## Implementation outline

All paths are under `crates/gui/farhelm-gui/src/` unless they start with `CONTRACT/`, `scripts/` or `website/`.

### PR 1: small fixes in the side column

- **Section title.** In `draw_start_rows` (`launcher/view/search/start.rs`), change `launcher-template-heading` to
  `launcher-templates-heading`. Template rows are `launcher-template-<name>`, so none can produce it. Test: with a
  template named `heading`, title and row have different ids and a click on the row applies the template.
- **Enter on an unusable row.** `take_start_row` returns silently when `row_disabled` gives a reason. Put the reason in
  `search_box.refusal`, redraw and return, as `take_search_row` does. The line is already drawn under the field on both
  tabs (`command_notices`) and cleared by typing and by the arrows. The highlight stays. Test: in Restart with, Down and
  Enter on a recent setup show the reason and change nothing.
- **Retired container choice.** In the same function, write `RETIRED_CONTAINER_REASON` to `search_box.refusal` instead
  of `self.notice`, which only the Agent tab draws. Point the two existing tests in `launcher/recents_view_tests.rs`
  (`a_retired_container_setup_is_refused` and `taking_a_usable_setup_clears_the_retired_container_refusal`) at the new
  place, keeping their names and file, and run the first on both tabs.
- **Readable words.** In `typed_choice` (same file), pick the ink, the quiet ink and the mark colors by `filled`. Keep
  `selected` for the Enter key cap alone. Test: a highlighted result that is refused uses the highlight's inks and shows
  no key cap.
- **Other spelling.** `canonical_destination` (`launcher/recents.rs`) looks only at the saved folders. When none has the
  typed spelling, use the `canonical_cwd` of the newest launch whose `cwd` is that spelling, that has a `canonical_cwd`
  and that has neither a repository nor an environment target. The merged history also holds environment launches, whose
  home path says nothing about the host's folder. An older launch without a canonical path also matches when its own
  `cwd` is the typed spelling, so resolving the spelling hides no row that shows today; it keeps its own group
  (R-WJ053). Extend `aliases_group_by_canonical_folder` in `launcher/recents_tests.rs` with the reverse direction, with
  an environment launch that must not count, and with such an older launch.
- Not built: accessibility state for disabled rows, and a second message area.
- Rules: R-TWC9W, R-0GZCQ, R-NY78N, R-S6TPM, R-X617Z, R-VZ0AB, R-X7A0R, R-QXVGM, R-2J498, R-WJ053.

### PR 2: recent setup rows keep their identity

- `draw_start_rows` names recent rows `launcher-recent-<position>`. `search_option_id` (`launcher/view/search.rs`)
  already hashes a recent setup's host and `setup_key`. Move those few lines into a helper both use, and name the row
  `launcher-recent-<hash>`. The hash is hexadecimal, so it cannot equal `launcher-recent-heading`.
- Tests: a press on a recent setup whose row is removed, or replaced by another, before the release applies nothing,
  modeled on `a_press_whose_template_is_removed_before_release_applies_nothing` in `launcher/search_view_tests.rs`. It
  fails today by filling the form from the replacement.
- About 65 test uses of the position-based id move to one helper that finds the nth recent row, like the existing
  `search_option` helpers: in `launcher/view_tests.rs`, `launcher/recents_view_tests.rs`, `launcher/checkout_tests.rs`,
  `launcher/folder_default_tests.rs`, `launcher/environment_recents_tests.rs` and `goldens/launcher.rs`. Golden pictures
  do not change.
- Edit R-WHFSN with its history entry, and add the note in `website/docs-notes.d/`.
- Not built: tracking of the pressed setup, or a second, position-based id for tests.
- Rules: R-WHFSN, R-SAMRN, R-VZ0AB, R-G9KB0, R-DTNEW.

### PR 3: a quick launch keeps the session it was pressed beside

- `prepare_unseen` (`launcher/view.rs`) stores a copy of the open session's row in the launcher it creates, next to
  `quick_launch_unseen`. A key would not do: a session a filter hides leaves the pushed list when the user opens another
  one (R-GR6H6). The field's docs say that the copy records the press and is never drawn as current state (R-H800G).
- `session_folder` and `default_folder` (`launcher/entry.rs`) take that row instead of a key. Their other callers look
  the row up in the current listing first. The comparison with the host's recorded identity stays (R-8X97J, R-DVF7R).
- `settle_folder_default` (`launcher/view/history.rs`) uses that session while `quick_launch_unseen` is set and the
  launch is not waking. The waking case keeps using no session, and a shown New keeps using the current one.
- `apply_from_store` (`templates/dispatch.rs`) takes the session's row as a parameter. The page path captures it at the
  press. A press in the open launcher and a switcher pick, which opens New at once, pass the current one.
- Tests, the first two failing today:
  - With no session open, or one on another host, press the shortcut of a template without a folder and open a session
    on the target host before the history answers. The launch goes to the host's last folder from the history, not to
    the opened session's.
  - The same with a template that switches the host, where the session is opened while the model catalog is out.
  - With the open session hidden by a filter, a sequence that switches from its host to another and back, and another
    session opened while the catalog is out, still launches in the first session's folder.
  - An open New still follows the open session.
  - Model, in `templates/dispatch_tests.rs`: `a_suspended_quick_launch_keeps_its_folder_default_when_selection_moves`.
- When the hidden launcher is shown after all, `show` clears `quick_launch_unseen`, so it follows the open session as
  any New does.
- Edit R-FB2G4 and R-P2NN2, and the comment in `settle_folder_default` that speaks of hidden wakes alone.
- `templates/dispatch.rs` uses `launcher/launch`. If `launch-answers-tell-the-truth` has not declared that in the
  templates manifest's `depends`, add it.
- Rules: R-FB2G4, R-JAC03, R-XH3G1, R-6F4V1, R-P2NN2, R-0JG2N, R-JDHR5, R-QNDMB, R-GR6H6, R-8X97J, R-DVF7R.

### PR 4: small fixes in the switcher

All in `session_list/quick_switcher.rs`.

- **Home abbreviation.** `ranked` also ranks `abbreviate_home(cwd)` and takes the best of host, raw folder and
  abbreviated folder. `abbreviated_path_marks` marks the abbreviated spelling directly when it matched in a better tier
  than the raw folder, or when the raw folder did not match; otherwise it does what it does today. Tests: `~/src` finds
  and marks a session in the `src` folder of the home directory; `abbreviating_home_keeps_the_selected_path_occurrence`
  stays as it is.
- **Hint.** `header_hints` says "on no match opens New with that name". Extend `each_hint_strip_reads_as_one_sentence`.
- **Choice after a failed read.** `render` stores `chosen(…)`, which is `None` while the templates cannot be listed.
  Store it only when they are listed. Test in `quick_switcher/template_list_tests.rs`: choose the second template, make
  the collection unavailable and then available again, and Enter starts the second template.
- Edit R-6HPXC, and R-WN9TW for the failed read. Update the module docs' "Matching" and the docs of `ranked`, which say
  that only the raw folder is matched.
- Rules: R-Z5PDW, R-6HPXC, R-5Z8ZW, R-KBCWJ, R-ZRXNE, R-S1SXV, R-WN9TW, R-PZRJ5, R-MVFNJ, R-7W7CZ.

### PR 5: `tl:` templates are chosen by name

- `chosen`, `selection`, `step`, `edited`, `pick_selected` and the store in `render` (all in
  `session_list/quick_switcher.rs`) decide by `Mode::Templates`. Decide by `Rows.templates.is_some()` instead, which
  holds in both template lists and also after a failed read. The `tl:` section then uses the same `choice` and `arrowed`
  fields. As in PR 4, the choice is stored only while the templates are listed. `Rows.exact` stays `None` for `tl:`.
  Sessions keep their position.
- Every edit whose new text is a `tl:` query runs the template half of `edited`, which clears the choice and takes the
  first row. Every other edit runs the session half.
- Tests: with the second `tl:` template highlighted, a push that adds one above it, and one that removes the template
  above it, leave Enter on the same template; a push that removes the chosen one makes Enter open New with the existing
  refusal; a failed read and its recovery keep the choice.
- One more test pins the exception for the Cmd+J list: with `build` typed and `build-all` highlighted, a push that adds
  `build` moves Enter to it before an arrow key and not after one.
- Edit R-WN9TW and R-3MAZA, and update the module docs' "Templates" and "The template list" paragraphs.
- Rules: R-3MAZA, R-5Q8F9, R-C13SA, R-XEKMZ, R-PZRJ5, R-TD05W, R-66XHN.

### PR 6: launch rows say when they are unavailable

- `render` reads `menu::launcher_wait` once and draws the New, Quick launch and template rows with `OptionRow::disabled`
  and the reason as hover help, in both modes. The launch slot and the operation store already redraw what reads them.
  Session rows stay usable (R-4F4BY).
- `pick_new` and `hand_off` check the same condition before they close the switcher. When it holds, they keep the
  switcher open and set one small field, `refused`, that says why the last pick was refused. `render` draws it with the
  existing `alert` helper as "Wait for the pending launch to finish" or the host change's words. An edit, an arrow key
  or the next pick clears it, and it is not drawn once the wait is over.
- The field's submit handler ignores `Submitted { held: true }`, in both modes.
- Tests: `a_refused_new_closes_the_switcher_and_returns_focus` pins the silent close and changes to the new behavior;
  the same for the Quick launch row, a `tl:` pick and a Cmd+J list that was open when the launcher became busy; the rows
  become usable when the wait ends and the reason goes; the rows are unavailable while a quick launch is being prepared;
  with only a refused New form waiting they are usable and Enter brings the form back; a held Enter picks nothing.
- Not built: a wait that launches by itself when the launcher is free, and new words.
- Edit R-SETXJ, R-G2CDR, R-NS099 and R-4F4BY. Update the module docs, which describe the silent close, and the docs of
  `menu::launcher_wait`, which list its users. The code cites R-4F4BY for the held Enter, not R-9RDJC, whose part the
  session list does not declare.
- Rules: R-SETXJ, R-0GZCQ, R-KJ5VF, R-G2CDR, R-QC80N, R-BSNBS, R-NS099, R-DMFYA, R-4F4BY, R-4J7VJ.

### PR 7: picking a session that is gone

- `pick` asks `session::listing_proves_gone` for the row's session before it closes the switcher. When it is gone, take
  the row out of the switcher's own listing, lower the listing's total by one (the heading shows it), and set `refused`
  from PR 6 to a second case, "That session is no longer available". Nothing else runs, so selection, filters and the
  Hosts panel stay as they are.
- A click handler captures the row's position in the listing, which was safe while the listing never changed. Capture
  the session key instead.
- Tests in `quick_switcher/tests.rs`: with the listing complete and one listed session deleted, Enter and a click on it
  keep the switcher open with the words, drop the row, and leave the open session and the filters alone; a filtered
  listing lets the pick through as today; a second pick opens the row it is on.
- Add the new rule. Update the NOTE at `picked_from_switcher` (`session_list/filters.rs`), which says that opening a
  pick is never refused, the docs of `pick`, which say that the listing never changes, the docs of
  `session::listing_proves_gone`, which list its users, and the switcher's module docs.
- A session created just before the switcher's read is not refused by mistake: the helm sends remaining changes before
  it answers a read (R-6XCCZ), so the pushed listing is at least as new as the switcher's.
- Not built: asking the helm, and removing rows before the user picks them.
- Rules: R-N0X7F, R-84SW3, R-GKGJR, R-SXMET, R-4F4BY, R-CAC7H, R-269TH, R-6XCCZ, R-YAEY1.

## PR stack

| # | Bookmark                     | Findings                                                                                                                                                                                                                                                | Rough size | Rule files                                                                                                            |
| - | ---------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------- | --------------------------------------------------------------------------------------------------------------------- |
| 1 | `01-side-column-fixes`       | `trailing-launcher-template-heading-id-collision.md`, `refused-side-column-row-silent-on-enter.md`, `refused-search-row-unreadable-on-highlight.md`, `retired-container-refusal-hidden-on-command-tab.md`, `recent-setups-vanish-for-other-spelling.md` | 90 lines   | none                                                                                                                  |
| 2 | `02-recent-row-identity`     | `trailing-launcher-start-recents-slot-keyed.md`                                                                                                                                                                                                         | 130 lines  | `CONTRACT/launcher-composer.md`, `spec-lore/HISTORY.md`                                                               |
| 3 | `03-quick-launch-session`    | `session-click-redirects-pending-quick-launch.md`                                                                                                                                                                                                       | 80 lines   | `crates/gui/farhelm-gui/src/templates/INTERNALS.md`, `CONTRACT/launcher-flow.md`                                      |
| 4 | `04-switcher-fixes`          | `switcher-search-misses-home-abbreviation.md`, `switcher-hint-says-enter-starts-session.md`, `cmd-j-choice-lost-after-failed-template-read.md`                                                                                                          | 70 lines   | `crates/gui/farhelm-gui/src/templates/INTERNALS.md`, `CONTRACT/desktop-chrome-and-ui.md`                              |
| 5 | `05-template-choice-by-name` | `switcher-template-highlight-moves-on-push.md`                                                                                                                                                                                                          | 50 lines   | `crates/gui/farhelm-gui/src/templates/INTERNALS.md`, `CONTRACT/desktop-chrome-and-ui.md`                              |
| 6 | `06-unavailable-launch-rows` | `switcher-launch-rows-silent-while-launcher-busy.md`                                                                                                                                                                                                    | 100 lines  | `crates/gui/farhelm-gui/src/templates/INTERNALS.md`, `CONTRACT/desktop-chrome-and-ui.md`, `CONTRACT/launcher-flow.md` |
| 7 | `07-gone-session-pick`       | `switcher-pick-of-gone-session-is-silent.md`                                                                                                                                                                                                            | 70 lines   | `CONTRACT/desktop-chrome-and-ui.md`                                                                                   |

## Dependencies

- `launch-answers-tell-the-truth`: it changes what the switcher's template and Quick launch picks do while a New form
  waits, and rewrites R-SETXJ. PR 6 changes the same picks and the same rule. It waits in turn for
  `menus-act-on-what-you-chose`, the plan that changes when quick launches are blocked and that the outcome says to wait
  for.

Shared text only, in either order; keep the other plan's words:

- `folders-stay-with-their-machine` also edits `settle_folder_default`: it changes when the default is settled, PR 3
  changes for which session.
- `templates-apply-what-they-show` changes what the Quick launch row starts, in `session_list/quick_switcher.rs` and
  `templates/rows.rs`.
- `launcher-finds-agents-and-models` works in the launcher's search code and in `launcher/view/history.rs`, next to PRs
  1 to 3.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/launcher-lists-stay-steady`: after claiming the plan, find its directory with
`cargo xtask records path plan/launcher-lists-stay-steady`, then invoke the `agent-resumeable` skill with that file's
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/launcher-lists-stay-steady/<nn>-<short-name>`. Never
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
`farhelm-plan-launcher-lists-stay-steady-watchdog.json` in the parent directory of the executing checkout, never in the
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

- R-G9KB0, R-DT3YT, R-5NHH8, R-XRNS6, R-NX2GG, R-P2EH0, R-QH32R: input acts on the row that was shown; only the accepted
  early-input gaps remain, and Enter acts on an arrow-key highlight even out of view.
- R-SAMRN, R-VZ0AB: element ids name the thing and are unique.
- R-0GZCQ, R-THAT6, R-R6TZG: a refused action says why, beside the field, and no dialog closes as though it had worked.
- R-KJ5VF: the switcher's launch rows are unavailable under the same condition, with the same words, as New elsewhere.
- R-TWC9W, R-NY78N, R-X617Z, R-Q6GC6, R-7Y3X4, R-S6TPM, R-DTNEW, R-KSDXN, R-N11WK: the side column's refusals, keyboard
  and marks.
- R-X7A0R, R-QXVGM: an Experimental badge follows the fill.
- R-2J498, R-WJ053, R-Z9J65, R-RSGN2, R-28N2Z: how recent setups group, sort and refresh.
- R-EJQPF, R-AQDRR, R-CK99T, R-5QZ93, R-RHA5A, R-9E7MH, R-SM6K2: recent setups and folders stay tied to the
  installation, recipe and place they came from.
- R-GR6H6, R-4J40Y, R-8X97J, R-DVF7R: a session outside the filter is pushed only while it is open, and its host is
  compared by recorded identity.
- R-JAC03, R-XH3G1, R-6F4V1, R-BE3BQ, R-0JG2N, R-JDHR5, R-P46SB, R-QNDMB: how that default is found, settled and
  re-seeded.
- R-WF938: New beside an environment session starts in that recipe and place.
- R-J3WHH, R-2TKVM, R-680DB, R-RH01T, R-ATB8Q, R-12PKE, R-PTJQY, R-PRE6K, R-SNQ66: how a quick launch is held, ends,
  shows New and is named.
- R-WTM2M, R-Z5PDW, R-SXMET, R-KBCWJ, R-5Z8ZW, R-3Q5QY, R-ZRXNE, R-WWYEG, R-S1SXV, R-5Q8F9, R-C13SA, R-DMFYA, R-08XQZ,
  R-7W7CZ, R-VGB46: the quick switcher and its order.
- R-N0X7F, R-84SW3, R-NJQ00: a refused pick leaves the filters and the Hosts panel alone, and other pending work never
  blocks a session pick.
- R-269TH, R-6XCCZ, R-YAEY1, R-JM7BE, R-39S32: only a complete, unfiltered, successful listing proves a session gone,
  and changes arrive before a reply.
- R-GKGJR, R-VWVKA, R-XDDVD, R-CAC7H, R-H800G: the switcher's own listing, the session copy PR 3 keeps, rows and frame,
  and focus after a pick.
- R-2F5EB, R-CD1K3, R-PZRJ5, R-4TAWW, R-66XHN, R-N1B4X, R-NBMCM, R-TD05W, R-XEKMZ, R-RTA1T, R-9356G, R-ZXYFC, R-N5DJ6,
  R-T3Z7X, R-MVFNJ, R-4FH5Z, R-2ECM7, R-EYW5X, R-NRZS2, R-42F0M, R-G2G6C: the template list and template picks.
- R-QC80N, R-BSNBS, R-QAPWR: a waiting New form comes back, in the text the plan this one waits for leaves.
- R-0762X, R-S5F31: launches and host changes exclude each other, and a pending launch stays busy.
- R-9RDJC, R-9K1CK, R-TJPYT: a held Enter never launches or answers something new.
- R-4J7VJ, R-NPQ44, R-NJES0, R-1A6DV, R-EC8PY: rows keep their label, role and help beside the list, and never take
  focus.
- R-6A4K7, R-T7BJX, R-VE9DD, R-RQX27: how GUI code redraws and is tested.

### Must change

- **R-WHFSN**, `CONTRACT/launcher-composer.md`, PR 2. Follows from the outcome, which names it. The maintainer settled
  its current text on 2026-12-13, so `spec-lore/HISTORY.md` gets this entry after the one of that date: "2026-12-24
  (R-WHFSN): the maintainer extended the silent drop of a press whose row is removed and redrawn before the release to
  the empty field's recent setups, whose rows were still named by position; source: triage outcome
  `trailing-launcher-start-recents-slot-keyed.md`, plan `launcher-lists-stay-steady`".
  - Current summary: "If a highlighted or clicked choice disappeared, the field shows a fixed message, keeps the query
    and clears the highlight, and that Enter applies and launches nothing; a press on a search result or template whose
    row is removed and redrawn before its release applies nothing and shows no message (detail)."
  - Proposed summary: "If a highlighted or clicked choice disappeared, the field shows a fixed message, keeps the query
    and clears the highlight, and that Enter applies and launches nothing; a press on a search result, recent setup or
    template whose row is removed and redrawn before its release applies nothing and shows no message (detail)."
  - Current detail: "If an explicitly highlighted choice disappears before Enter, or a clicked row has already
    disappeared, the field shows "That option is no longer available. Pick another from the list.", keeps the query and
    clears the highlight. That Enter applies no choice and launches nothing. The same rule applies to the empty field's
    recent setups and templates. A press on a search result or on the empty field's template whose row is removed and
    redrawn before the release clicks no row (R-G9KB0: its target is no longer in view): it applies and launches
    nothing, shows no message, and never reaches the row drawn in its place."
  - Proposed detail: "If an explicitly highlighted choice disappears before Enter, or a clicked row has already
    disappeared, the field shows "That option is no longer available. Pick another from the list.", keeps the query and
    clears the highlight. That Enter applies no choice and launches nothing. The same rule applies to the empty field's
    recent setups and templates. A press on a search result or on the empty field's recent setup or template whose row
    is removed and redrawn before the release clicks no row (R-G9KB0: its target is no longer in view): it applies and
    launches nothing, shows no message, and never reaches the row drawn in its place."
  - Add the new test to `enforced_by`.
- **R-FB2G4**, `CONTRACT/launcher-flow.md`, PR 3. Follows from the outcome.
  - Current summary: "The create form prefills the folder: the selected session's directory on that installation, else
    the newest plain-folder recent setup there, else `~`."
  - Proposed summary: "The create form prefills the folder: the selected session's directory on that installation (for a
    quick launch out of sight, the session open at the press), else the newest plain-folder recent setup there, else
    `~`."
  - Current detail: "The create form prefills the folder for the target host: the selected session's directory when that
    session is on the target host's installation; else the directory of the newest recent setup on that installation
    that launched into a plain folder (a fresh managed checkout does not count); else `~`, which each host expands to
    its own home."
  - Proposed detail: "The create form prefills the folder for the target host: the selected session's directory when
    that session is on the target host's installation; else the directory of the newest recent setup on that
    installation that launched into a plain folder (a fresh managed checkout does not count); else `~`, which each host
    expands to its own home. A quick launch still out of sight counts the session that was open when the user pressed,
    whatever they open meanwhile. An open New form counts the session open when its folder is decided."
  - Add the first new test to `enforced_by`.
- **R-P2NN2**, `crates/gui/farhelm-gui/src/templates/INTERNALS.md`, PR 3. Follows from the outcome.
  - Current summary: "Templates and bindings are read at the press; hosts, wrapper prefixes and default folders when the
    batch applies; a press waits for the catalog, and an unseen launch with a pending folder default and no
    template-chosen folder or checkout also for launch history."
  - Proposed summary: "Templates and bindings are read at the press, and so is which session counts as open for the
    default folder of a launch out of sight; hosts, wrapper prefixes and default folders when the batch applies; a press
    waits for the catalog, and an unseen launch with a pending folder default and no template-chosen folder or checkout
    also for launch history."
  - Current detail: "Templates and bindings are read from the store at the press, and the hosts, remembered wrapper
    prefixes and default folders when the batch applies. A press waits for the catalog, and a press that launches out of
    sight also waits for the host's launch history while New's folder default is pending and the templates chose neither
    a folder nor a managed checkout."
  - Proposed detail: "Templates and bindings are read from the store at the press, and the hosts, remembered wrapper
    prefixes and default folders when the batch applies. Where New's folder default looks at the open session (R-FB2G4),
    a launch out of sight uses the session that was open at the press, whatever the user opens meanwhile. A press waits
    for the catalog, and a press that launches out of sight also waits for the host's launch history while New's folder
    default is pending and the templates chose neither a folder nor a managed checkout."
  - Add the new test to `enforced_by`.
- **R-6HPXC**, `CONTRACT/desktop-chrome-and-ui.md`, PR 4. Follows from the outcome. The summary stays.
  - Current detail: "Title matches come before matches only in host name or directory. Within each of those groups,
    sessions where the typed text appears unbroken at a word start come first, then those where it appears unbroken
    anywhere, then those where its characters are scattered. A word start is the start of the value, or right after a
    character that is not a letter or digit; camelCase does not start a word. In the second group the better of host
    name and directory counts. Most recent activity comes first among equally good matches. With nothing typed, sessions
    appear in most-recent-activity order."
  - Proposed detail: "Title matches come before matches only in host name or directory. Within each of those groups,
    sessions where the typed text appears unbroken at a word start come first, then those where it appears unbroken
    anywhere, then those where its characters are scattered. A word start is the start of the value, or right after a
    character that is not a letter or digit; camelCase does not start a word. In the second group the best of host name,
    full directory and directory as shown, with the home folder as `~` (R-KBCWJ), counts. Most recent activity comes
    first among equally good matches. With nothing typed, sessions appear in most-recent-activity order."
  - Add the `~/src` test to `enforced_by`.
- **R-3MAZA**, same file, PR 5. Follows from the outcome. The detail stays.
  - Current summary: "A leading `tl:` (case-insensitive) replaces sessions and the New row with matching templates via
    the launcher's template search; `tl:` alone lists all."
  - Proposed summary: "A leading `tl:` (case-insensitive) replaces sessions and the New row with matching templates via
    the launcher's template search; `tl:` alone lists all, and a template changed elsewhere never moves the choice to
    another one (R-WN9TW)."
  - Add the `tl:` push test to `enforced_by`.
- **R-WN9TW**, `crates/gui/farhelm-gui/src/templates/INTERNALS.md`, PRs 4 and 5. Follows from the outcomes. PR 4 covers
  the failed read, PR 5 the `tl:` section.
  - Current heading: "Cmd+J keeps its choice by name". PR 5: "Template choices are kept by name".
  - Current summary (the rule has no detail): "The Cmd+J list keeps its choice as a template name, so a pushed change
    never hands Enter to another template."
  - Proposed summary, PR 4: "The Cmd+J list keeps its choice as a template name, so a pushed change or a failed template
    read never hands Enter to another template, except that it prefers an exact name until the arrows move (R-PZRJ5)."
  - Proposed summary, PR 5: "The Cmd+J list and the switcher's `tl:` section keep their choice as a template name, so a
    pushed change or a failed template read never hands Enter to another template, except that Cmd+J prefers an exact
    name until the arrows move (R-PZRJ5)."
  - Proposed detail, PR 5: "A chosen template that is deleted or renamed stays chosen and is drawn on no row. Enter then
    opens New with the missing-template refusal (R-MVFNJ for Cmd+J, R-XEKMZ for `tl:`). While the templates cannot be
    read, Enter picks nothing and the choice is kept for when they return. An edit of the query chooses afresh."
  - The exception for exact names is how the list works today (R-PZRJ5); the current text leaves it out.
  - PR 4 replaces `review` in `enforced_by` with its test and the existing
    `a_pick_uses_the_template_as_the_store_holds_it_now` (`quick_switcher/template_list_tests.rs`), which covers a
    pushed change in the Cmd+J list. PR 5 adds its own.
- **R-SETXJ**, same file, PR 6. Follows from the outcome, which names it. The current text is what
  `launch-answers-tell-the-truth` leaves.
  - Current summary: "Switcher section picks, the Quick launch row and Cmd+J picks act only once the switcher has
    closed; they do nothing while the launcher is busy, and bring back a waiting New form instead of acting (R-G2CDR)."
  - Proposed summary: "Switcher section picks, the Quick launch row and Cmd+J picks act only once the switcher has
    closed, and bring back a waiting New form instead of acting (R-G2CDR); while the launcher is busy, their rows and
    the New session row are unavailable with the reason, and Enter on one keeps the switcher open with its text and
    shows the reason."
  - Current detail: "All three (section pick, Quick launch row, Cmd+J pick) act only once the switcher has closed, since
    the page path refuses while a dialog holds the keyboard; they do nothing while the launcher is busy, and bring back
    a waiting New form instead of acting (R-G2CDR)."
  - Proposed detail: "All three (section pick, Quick launch row, Cmd+J pick) act only once the switcher has closed,
    since the page path refuses while a dialog holds the keyboard; they bring back a waiting New form instead of acting
    (R-G2CDR). The launcher is busy while a quick launch is being prepared, a launch is pending or a host change is in
    flight, the condition that also disables New. Their rows and the New session row then show that wait as their
    reason, a click on one does nothing, and Enter on one leaves the switcher open with its text and shows the reason
    until the wait ends or the user types, moves the highlight or picks again."
  - Add the new tests to `enforced_by` and keep `review`: none of them checks that a pick acts only once the switcher
    has closed.
- **R-G2CDR**, `CONTRACT/launcher-flow.md`, PR 6. Follows from the outcome. The summary stays. The current text is the
  sentence `launch-answers-tell-the-truth` adds to the detail; the rest of the detail stays as that plan leaves it.
  - Current: "While a launch is busy, a host change is in flight, or a dialog or menu is open, the press still does
    nothing (R-QC80N, R-BSNBS)."
  - Proposed: "While a launch is busy, a host change is in flight, or a dialog or menu is open, a shortcut press still
    does nothing (R-QC80N, R-BSNBS). Enter on a template, the Quick launch row or the New session row in the quick
    switcher, or on a template in the template list, while a launch is busy or a host change is in flight leaves that
    list open and shows the reason (R-SETXJ)."
  - Add the busy-pick test to `enforced_by`.
- **R-NS099**, `CONTRACT/desktop-chrome-and-ui.md`, PR 6. Follows from the outcome. The detail stays.
  - Current summary: "Picking "New session named X" opens New with that name, the default launch target and directory,
    and remembered permission defaults."
  - Proposed summary: "Picking "New session named X" opens New with that name, the default launch target and directory,
    and remembered permission defaults; while New is unavailable, this row and the switcher's template and Quick launch
    rows are too, and Enter on one keeps the switcher open with the reason (R-SETXJ)."
- **R-4F4BY**, `CONTRACT/desktop-chrome-and-ui.md`, PR 6. Routine: it records that a held Enter picks nothing, which the
  refusal the outcome asks for makes necessary.
  - Current summary (the rule has no detail): "Arrow keys choose and Enter opens the selected session, even while a
    session action is pending; the first match starts selected."
  - Proposed summary: "Arrow keys choose and Enter opens the selected session, even while a session action is pending;
    the first match starts selected, and a held Enter picks nothing, here or in the template list."
  - Proposed detail: "A held Enter is an auto-repeating one. A refused pick leaves the dialog open, so a repeat could
    otherwise act on another row, or start a launch when the wait ends."
  - Add the held-Enter test to `enforced_by`.
- **NEW**, `CONTRACT/desktop-chrome-and-ui.md`, "The quick switcher", PR 7. Follows from the outcome. No current rule.
  - Proposed summary: "Picking a session that the helm's pushed listing proves gone opens nothing: the quick switcher
    stays open, says "That session is no longer available" and drops the row (accepted gap in detail)."
  - Proposed detail: "The open session and the sidebar's filters stay as they are (R-N0X7F). Only a complete, unfiltered
    listing counts as proof here; R-269TH's exception for the open session is not used. Accepted gap: under a filter,
    past the listing cap or after a failed read, the pick goes ahead, so the switcher closes, the filters may reset, and
    another session may end up open."
  - `enforced_by`: the new tests.

### Concerns

- R-3BX7G: no. Nothing the helm or a supervisor sends or accepts changes.
- R-6D400: no. Terminal and agent hosts are not touched.
- R-RDJKN: no. Nothing is fetched from the release site or website, and the feedback endpoint is untouched.
- R-ZM4W8: no. The new state lives in open dialogs and in a launcher being prepared; nothing is saved.
- R-QMPWJ: no. Sessions and stored launches are read as before.
- R-C5698: no. Installer, updater and release contents are untouched.
- Older or newer components, wire, persisted format or defaults: no, as above.
- What survives a restart, or what a running session needs after an update: no.
- Installer or updater layout, Mac bundle, release site: no.
- The CLI agents are taught, or what an agent sees in its terminal: no.
- Outbound connections, credentials, trust, destructive actions: no. A quick launch may start in another folder than
  today, namely the one the session open at the press leads to (R-FB2G4). Host, permission and every question stay as
  they are.
- Per-harness or per-provider branches: no. The mark colors in PR 1 only change which ink an existing exhaustive lookup
  uses.

## Release note

No release note needed.

## Decisions

### 2026-12-25: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-25 (claim 801cf8).
>
> ### Where this stands
>
> The plan is built and reviewed, except for one last check that can't run on this machine.
>
> The plan fixes thirteen problems in the lists that start or open sessions: the column of recent setups and templates
> beside the session launcher, the quick switcher, and the template list that Cmd+J opens. Before, a click or Enter
> there could act on another row than the one you chose, or do nothing without saying why. You decided how each one is
> fixed during triage on 2026-12-24. All thirteen are fixed in seven draft PRs, #6551, #6552, #6562, #6563, #6572, #6575
> and #6590, and their tests pass.
>
> What is missing is the review of on-screen wording that every plan needs when it changes what Farhelm says. The
> project's rules allow only one reviewer for it, Gemini 4 Neon through Antigravity, and Antigravity is signed out here.
> An agent may not sign in for you or use another model instead.
>
> These words are new or show in a new place:
>
> - The quick switcher's hint: "on no match opens New with that name". It said "on no match starts a session with that
>   name", which was not true.
> - "That session is no longer available", under the switcher's search field, when you pick a session that was deleted
>   in the meantime.
> - "Wait for the pending launch to finish" and "Wait for the host change to finish" are existing sentences. They now
>   also show in the switcher and the template list, as the help of the greyed-out New, Quick launch and template rows,
>   and under the search field when you press Enter on one.
> - The existing reasons why a row beside the launcher can't be used, such as "You can't change the destination during a
>   restart.", now also show under the launcher's command field when you press Enter on that row.
>
> The first two are in the words the plan gives. The reviewer could also look at the switcher's empty field. It still
> says "Jump to a session, or type a name to start one…", although Enter on a new name opens New. It was left alone
> because the triage decision names only the hint.
>
> ### The question
>
> How should the wording review be settled?
>
> 1. **Run the review on a machine where Antigravity is signed in, and give its findings in the answer** (recommended).
>    The range is `add11fe8a472cab4fffd80cbfa00be21e14f18b6..8b2f2b2042ee791bc68b5b33ad9d8ae04f4e6487`. Earlier plans
>    that stopped for this reason were settled this way, on the machine of the agent that lands the plans. The next
>    agent to take this plan applies the findings and delivers. This needs nothing from you while that machine is signed
>    in, and one sign-in to Antigravity otherwise.
> 2. **Accept the wording as it is, for this plan only.** The next agent delivers the plan without the review, and the
>    report says so. The risk is a clumsy phrase, which can be changed later.
>
> If no machine is signed in and that can't change soon, take the second: two short new phrases aren't worth holding
> back thirteen fixes.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**The answer is the first option. The wording review is done, so nobody has to sign in for this plan, and nothing is
waived.** The landing monitor's machine is signed in to Antigravity. The monitor ran the review there as
`.agents/user-facing-text-review.md` requires: on `gemini-4-neon` at `high` effort, over the whole stack as pushed
(`add11fe8a4..8b2f2b2042`, #6551, #6552, #6562, #6563, #6572, #6575 and #6590). Its findings follow in full. The list
below says which to take. Keep the meaning, and say in the report which ones you took and who ran the review.

- Don't run the review again, unless you change user-visible wording beyond these findings. If you have to and
  Antigravity is signed out where you are, block again and name the changed sentences.
- There are two findings. Take both. Neither changes what the app does, so applying them needs no second wording review.
- The new hint of the first finding is longer than the old one. Check that it still fits its strip in the narrowest
  window. If it doesn't, shorten the words around "the session launcher", and keep that name.
- Correct the three changelog drafts that the review lists under "Changelog fragments and spec rules": the first two say
  "New" where they mean the session launcher, and the third says that every held row would start a session.
- Update the tests, rule text and reference pictures that repeat the old sentences, if any do, and say in the report
  that the review ran at landing's request and what it changed.
- Where a rule, a test, a changelog draft or a reference picture quotes a sentence you change, change it too. The rules'
  meaning stays as it is.
- Then rerun the tests that quote the messages and deliver.

### Findings

1. **Location**: `crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:1471`
   (`Quick switcher -> Empty-field hint strip`)
   - **Before**: `"on no match opens New with that name"`
   - **After**: `"if nothing matches, opens the session launcher with that name"`
   - **Why**: Bare `New` breaks settled user-facing vocabulary (`website/EDITORIAL_RULES.md`, "Vocabulary" — use
     `session launcher`, not bare `New`; `.agents/user-facing-text-review.md`, item 1; the strip's own screen-reader
     label at line 1456 already says `"open the session launcher"`), and `"on no match opens"` is telegraphic programmer
     phrasing. Keeping no closing period fits its sibling `"search templates"` on the same strip. No spec rule quotes
     these exact words (`R-ZRXNE` does not pin them); update `releasing/changelog.d/switcher-shown-folders.md:8-9` in
     lockstep.

2. **Location**: `crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:626`
   (`Quick switcher -> Search field placeholder`)
   - **Before**: `"Jump to a session, or type a name to start one…"`
   - **After**: `"Jump to a session, or type a name for a new one…"`
   - **Why**: Sitting directly above the changed hint, the two together mislead: the placeholder still promises that
     typing a name will start a session, contradicting the hint underneath (`R-C13SA`: a name pick only opens the
     session launcher and never starts a session). No spec rule quotes this placeholder verbatim (`R-ZRXNE` leaves the
     wording open).

### Checked and clean

- **`"That session is no longer available"`** (`crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:552`,
  `Quick switcher -> Refusal alert under search field`): Accurate and plainspoken; `"That session"` fits the row that
  just vanished on pick. Omitting the closing period matches every neighbor in the switcher body
  (`Wait for the pending launch to finish`, `Wait for the host change to finish`, `No sessions match`,
  `No templates match`, `Couldn't load sessions: …`, `Couldn't load templates: …`). Matches
  `CONTRACT/desktop-chrome-and-ui.md` (`(this plan's new rule)`) verbatim.
- **`"Wait for the pending launch to finish"`** (`crates/gui/farhelm-gui/src/session_list/menu.rs:910`) and
  **`"Wait for the host change to finish"`** (`crates/gui/farhelm-gui/src/launcher/launch.rs:429`) in the quick switcher
  and `Cmd+J` template list (hover help of greyed-out New, Quick launch, and template rows, plus the refusal alert under
  the search field on Enter): Accurate on every row where they now appear and consistent with the rest of the app.
  Omitting the closing period fits both the neighboring row tooltips (`NEW_ROW_HELP`, `QUICK_ROW_HELP`,
  `TEMPLATE_ROW_HELP`, `TEMPLATE_LIST_ROW_HELP`, `"Open this session"`) and the switcher's alert/status lines.
- **Refusal reasons beside the session launcher's command field**
  (`crates/gui/farhelm-gui/src/launcher/view/search/start.rs:149,176`):
  `"You can't change the destination during a replace."`, `"You can't change the destination during a restart."`, and
  `RETIRED_CONTAINER_REASON`
  (`"Containerized sessions are retired and support Delete only. Create a new container session from a recipe."`) all
  end with a period, matching their neighbors under the command field (`STALE_ROW`, `TEMPLATE_DROPPED`,
  `LAUNCH_CANCELED`, `environment_refusal`). One pre-existing neighbor detail to be aware of: a disabled template row's
  `held_row_refusal` (`Template "…" was not applied: …`, formatted in `crates/farhelm-proto/src/launcher.rs:924`) has no
  closing period, unlike the other command-field refusals, though `tl:` search results and template-apply failures
  already rendered that shared proto string there before this range.

### Changelog fragments and spec rules (lockstep notes)

- **`CONTRACT/desktop-chrome-and-ui.md` (`(this plan's new rule)`)**: Quotes `"That session is no longer available"`
  verbatim; matches `SESSION_GONE` as-is. No other spec rule in the range quotes the changed strings verbatim
  (`R-ZRXNE`, `R-NS099`, `R-SETXJ`).
- **`releasing/changelog.d/switcher-shown-folders.md:8-9`**: Says
  `"The switcher's hint now says that Enter on an unmatched name opens New with that name"` — update bare `New` to
  `"the session launcher"` in lockstep with Finding 1 (and mention the empty-field placeholder if Finding 2 is folded
  into that PR).
- **`releasing/changelog.d/switcher-template-choice.md:6`**: Says `"Before, Enter could open New with a different one."`
  — uses bare `New` instead of `"the session launcher"` (`releasing/EDITORIAL_GUIDANCE.md`).
- **`releasing/changelog.d/switcher-waits-for-launcher.md:5-6`**: Does not quote the wait sentences verbatim, though
  `"the rows that would start a session"` is slightly loose since `"New session named …"` and `tl:` rows open the
  session launcher rather than starting a session directly.
- **`releasing/changelog.d/switcher-gone-session.md`**: Paraphrases `"That session is no longer available"` accurately;
  no update needed.
