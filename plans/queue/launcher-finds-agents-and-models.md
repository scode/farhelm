# The launcher's search and model field do what was typed

Words typed into the session launcher's search find the agent, model, folder or setup they name, or say truthfully why
nothing shows. The model field keeps what you type, and a launch you ask for from the keyboard either starts or says why
not.

## Goal

- **Old agent chosen.** With an agent chosen that Farhelm no longer offers (an old Grok or Cursor session opened with
  Clone or Replace with), search works as if no agent were chosen: "grok" offers Grok Build 2.x first, a model word
  offers models, and "yolo" and "guarded" offer the permission. While the old session's saved custom permission flags
  are shown, those two words ask for an agent first instead, so the flags stay readable. As today, a permission that was
  the old agent's default is dropped when you switch.
- **Shell chosen.** With Bash or Zsh chosen, "grok" offers the agent and a model word offers models. A search that finds
  no model points to the Model field only when the form shows one.
- **"farhelm" and "helm".** These words list matching folders and recent setups before Antigravity (Farhelm), so Enter
  takes the folder. The agent is still found.
- **Unread history.** A `folder:` or `recent:` search says that the history is loading, could not be loaded, or cannot
  be read because the host is not connected. It says "no match" only when the history was read.
- **Effort words.** With a built-in agent chosen that offers efforts, typing "high" before the model list is read never
  offers to name the session "high". The results say that the efforts are loading, or that they could not be loaded.
- **Leftover message.** Enter in an empty model field closes the list and removes any message under the field.
- **Fixed elsewhere.** A message under the model field goes away when you settle it by any control: agent buttons,
  search, a recent setup, Undo, Reset choices or a template. Restart is then no longer refused for it.
- **Typing again.** After a pick or Escape in the model field, new typing replaces the words shown there instead of
  joining them.
- **Reopening the list.** With the model list closed and the field still focused, a click in the field, Up or Down opens
  the list.
- **Another app.** Switching to another app and back leaves the typed model text, its message, the highlighted row and
  the open or closed list as they were.
- **Click elsewhere.** With text typed in the model field, a click on the launcher's empty space, or on a Mac on a
  button, applies it, or keeps it with a reason, as leaving the field does. It is never thrown away.
- **"Launch without".** When this answer cannot launch, the launcher shows the reason that Launch would show, or says
  what changed or is still being saved.
- **Enter on an agent button.** Enter on Grok Build 2.x or Antigravity chooses it and launches when there is nothing to
  ask, also when that agent was already chosen. A click on Launch in the same moment works too. If you change the setup
  before the launch goes out, it is canceled and the launcher says so.

## Outcomes

- `trailing-retired-grok-launcher-search-hides-grok-build.md` (fix code): treat a retired agent as no agent chosen when
  the search decides what a word means. Add search tests for "grok", a model and a permission word. It can be fixed with
  the shell finding. PR 1.
- `shell-chosen-search-cannot-switch-to-grok.md` (fix code): treat a chosen shell as no agent when deciding whether the
  word names an agent or a model. PR 1.
- `trailing-launcher-search-farhelm-picks-antigravity.md` (fix code): rank an agent that matches only through the word
  in parentheses below folder and recent matches. The alternative given is explicit search words for agents. PR 8.
- `effort-word-names-session-while-models-load.md` (fix code): while the model list is unread, show a loading message
  for known effort words instead of the name row, and add a loading text for the effort search. PR 2.
- `history-search-says-no-match-while-unread.md` (fix spec+code): pass the history's state to the search and say
  loading, failed or not connected instead of no match, as repositories and templates do. The rule states the behavior.
  PR 3.
- `trailing-model-enter-empty-leaves-stale-row-error.md` (fix code): clear the error when Enter on an empty field closes
  the list. PR 4.
- `model-refusal-outlives-its-fix.md` (fix code): clear the model error whenever a completed choice changes the agent or
  the model, whichever control made it. PR 4.
- `model-typing-joins-harness-default-label.md` (fix code): select or empty the displayed text when typing starts again
  after a pick, so new typing replaces it. PR 4.
- `model-list-does-not-reopen.md` (fix code): open the list on a click in the already focused field and on Up or Down
  while it is closed, as the folder field does for the arrows. PR 4.
- `app-switch-wipes-typed-model.md` (fix code): ignore focus changes caused by the window losing or regaining
  activation, so the typed text and list state stay as they were. PR 5.
- `launch-without-setup-does-nothing-silently.md` (fix code): when the answer cannot launch, show the same reason or
  missing-field marks that the Launch button would. PR 6.
- `enter-on-hook-agent-chip-never-launches.md` (fix code): remember the press and launch when the setting read finds
  nothing to ask. The alternative given is to skip the read when the same agent is already chosen and its setup is known
  to be on. PR 7.

None of these entries states a size gate.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

### By the maintainer (2026-12-24)

- The separate, ordinary bugs are fixed: "Fix them all". (Old agent, shell, and the "farhelm" word.)
- Every untrue message gets the smallest correction that makes it true. (Unread history, the Model field that is not
  there, and the reasons of "Launch without".)
- What you typed or chose last always wins, and focus and typed text stay where they are. (Effort words, the app switch,
  and typing again after a pick.)
- A message is tied to what it is about and goes away with it. (Both leftover messages under the model field.)
- Everything works with only the keyboard. (Reopening the list, and Enter on an agent button.)
- An action that fails, is refused or is dropped says so where you are looking. ("Launch without", and a remembered
  launch that an edit cancels.)
- The rule wording that the questions page of 2026-12-24 showed for this plan was approved as shown: R-5N5HH, R-6HS4Y,
  R-5BEXS, R-Q8HQG (PRs 6 and 7) and the new rule. R-5N5HH stands below exactly as approved. The other texts were
  corrected after that, and the maintainer approved the corrected texts later that day. "Must change" marks each. For
  the new rule, the page said in plain words that in Replace with the remembered launch goes out without another press
  and deletes the old session, with the permission shown at the press. The maintainer approved that.

### By the planner

- **Retired and shell differ for permission and effort words.** A retired agent counts as no agent for every word,
  because nobody can launch it. A shell counts as none only for agent and model words, as its outcome says. A shell
  takes no permission or effort (R-8TXJ4), so "yolo" must not put one on a shell draft.
- **Saved Custom flags of a retired agent stay visible.** The maintainer approved word for word on 2026-12-13 that they
  stay shown until the user switches agents (R-P2C21). Picking Guarded or YOLO would remove them, and the outcome does
  not mention them. So while such flags are shown, neither is offered and the search says "Choose a harness first". The
  more specific decision wins, and no permission rule changes.
- **One condition decides whether the Model field is mentioned.** It covers a retired agent, a shell, Grok Build 2.x and
  the Command tab alike.
- **Ranking, not separate search words.** The list of agents stays as it is, and the changelog already tells users that
  "farhelm" finds this agent. The rule looks at the name's shape, never at one agent (R-48XTJ).
- **An agent found by "farhelm" alone still replaces the session-name row.** The outcome asks for rank only, and `name:`
  names the session.
- **A failed model list gets its own words for effort words.** The outcome names only the loading case. Naming the
  session "high" would be as wrong after a failure, and "loading" would be untrue.
- **"No host chosen" keeps "No folder matches".** Without a host there is no history to wait for. The same holds when
  the destination is a new environment and the host chosen before is not connected.
- **A recent-setups search waits for both histories.** It searches the host's launches and the launches into new
  environments, so it says "no match" only when both were read. With no host chosen only the second counts.
- **A vanished row's message drops with an agent change, and so does its text.** `launch-answers-tell-the-truth` keeps
  refused text and tries it again when an agent is chosen, except text whose highlighted row left the list. The outcome
  wants that message gone after an agent change. Without it the text would sit there unapplied and unexplained, so the
  later choice replaces both.
- **A chosen model is selected, and "Harness default" becomes a placeholder.** The chosen model stays readable after a
  pick, and an arrow key first still lets you edit a real id. "Harness default" is no id, so the focused field is empty
  then and only shows those words as its placeholder; they can never become part of a typed id. An id that holds
  invisible characters is shown spelled out, and that spelling must never be saved (R-3K9DF), so there the field is
  emptied instead.
- **The template sequence shortcut does nothing while the shown model is selected.** That is what R-V68XJ says for any
  selected text in a launcher field: on a Mac the same keys cut it. Moving the caret or leaving the field brings the
  shortcut back.
- **A click in the focused, closed model field empties it**, unless it holds text not yet applied. That is what focusing
  it does, so there is one way of opening.
- **Remember the press instead of skipping the read.** Skipping helps only when the agent was already chosen. Then the
  first Enter on another agent's button would still be lost.
- **A remembered press covers only what was shown.** It keeps the stop or replace permission of its frame and the
  destination set at the press, including by the same key, as the question's answers do (R-5BEXS, R-MSEN9), and any edit
  drops it with the "Launch canceled" line that `launch-answers-tell-the-truth` uses for a launch waiting for its
  checkout folder.
- **Only a press that could launch is remembered.** A refused draft shows its reason at the press, as for any other
  agent. A refusal also drops a press remembered before it: after "Not launched." nothing may start by itself.
- **A click on Launch during the setting read is remembered too**, because Enter and Launch must behave alike (R-KJ5VF).
  Today Launch is busy during the read and ignores the click.
- **A click that keeps focus in the model field counts as leaving it.** That is a click on empty space (R-K8WN2), or on
  a Mac a click on a button, which takes no focus there. It closes the list, and the code would take that for Escape and
  drop the typed text. The answer that what you typed last always wins settles it. Text that was refused there is tried
  again at the next such click and when the user chooses an agent, because otherwise it would stay stuck while the field
  has focus.
- **"Moved on" is counted from the remembered press**, for the launch and for the setup question. Otherwise a question
  would open without focus after Space on the agent and a click on Launch, but with focus after Enter (R-DJG9G).
- **Dropping a retired agent's default permission on a switch stays as today.** From YOLO to Guarded it passes without a
  word; from Guarded to an agent that starts with YOLO it raises the danger banner (R-2456G). Carrying the pick over
  would change R-8RFZD, which keeps a default YOLO from moving to another agent and which the maintainer approved word
  for word. R-6HS4Y now names the case.
- **"Launch without" waits while the line about a dropped template has not been shown yet.** The press does nothing and
  the question stays, as any Launch press on such a frame does nothing. The question would otherwise vanish without a
  word.
- **Custom agents and shells do not count for that ranking.** Their rows have groups of their own, so only another
  built-in agent keeps Antigravity (Farhelm) in its usual place.
- **A press that Launch ignores today stays ignored.** While the host's YOLO setting is being saved, Enter on any agent
  button does nothing, so it is not remembered either (R-KJ5VF).
- **The ranking of "farhelm" has its own PR.** Only the shell finding may share the PR of the retired agent, by its
  outcome's words.
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-6HS4Y,
  R-5BEXS, R-Q8HQG, NEW.

## Implementation outline

Paths are under `crates/gui/farhelm-gui/src/` unless they start with `crates/`. The plan builds on
`launch-answers-tell-the-truth`. Read its landed code first: names below are today's, and where it already does a step,
only confirm it with the test.

### PR 1: what a word names

Extend `search` in `launcher/search.rs`.

- Let the local `harness` be `None` for a retired agent (`LaunchHarness::is_retired`) and for a shell (`is_shell`). Let
  `agent_without_harness` be true for no agent and for a retired one, but not for a shell. Every later test in `search`
  (`names_agent`, the model filter, efforts, permissions, `needs_harness`) already reads these two.
- Give `empty_message` whether the form shows a Model field: on the Agent tab, with no agent or one that is not retired
  and whose `offers_model` is true. Ask the draft's own agent, not the local `harness`. Otherwise the words are "No
  model matches."
- In Restart with, rows that would switch the agent stay disabled with their reason (`held_by_row` in
  `launcher/view/search.rs`). A permission equal to an old agent's default is still dropped on the switch, as today
  (R-8RFZD); the new agent's default then applies.
- When a retired agent's draft holds the Custom permission, offer no Guarded or YOLO row, and let those words and an
  empty `perms:` result use the "Choose a harness first" message. Pass that fact in `Inputs`, which holds the agent but
  not the permission.
- Change R-5N5HH, R-6HS4Y, R-PZ31S and R-HX6HR ("Must change"). In
  `crates/gui/farhelm-gui/src/launcher/search/CONTRACT.md`, add `"R-XCQ5R"`, `"R-WQSFF"` and `"R-HPYP7"` to
  `implements_rules`: a search pick can open the setup offer, and search decides how a retired Cursor is treated.
- Correct the docs of `needs_harness` and the comment in `search` that starts "With an agent set, use model scope": both
  say only what happens with no agent or a chosen one. Correct the module docs under "A chosen harness scopes" the same
  way, citing R-5N5HH and R-6HS4Y.
- Tests in `launcher/search_tests.rs`: with old Grok chosen, "grok" preselects Grok Build 2.x with and without the model
  list, "opus" offers Claude's model, "yolo" and "guarded" offer the permission, and "high" asks for a harness; with
  Bash chosen, "grok" preselects the agent with and without the model list, "opus" offers the model, and "yolo" offers
  no permission; `model:nope` with Bash, old Grok, Grok Build 2.x and on the Command tab says only "No model matches.",
  and with Codex or no agent it still names the field. In `launcher/search_view_tests.rs`: in a Clone of old Grok with
  Custom flags, "yolo" offers no row, asks for a harness and leaves the flags shown, and after a switch to an offered
  agent "yolo" picks YOLO; a permission picked for a retired agent that equals its default is dropped on the switch, so
  "yolo" on old Cursor and then Claude gives Guarded (R-8RFZD).
- Rules honored: R-8TXJ4, R-EYQVX, R-T7A0N, R-DG1QC, R-1EK0W, R-48XTJ, R-98DHP, R-GV6GH, R-DGSFQ, R-FYFY9, R-HPYP7,
  R-SN1KA, R-WQSFF, R-WCS3E, R-8RFZD, R-KT8B8, R-CHJ9S, R-P2C21, R-N5DJ6, R-T0FGA.

### PR 2: effort words before the model list

Extend the name fallback and `empty_message` in `launcher/search.rs`.

- When, on the Agent tab, the catalog is `None`, the chosen agent offers efforts and does not use the custom catalog
  (`uses_custom_catalog`), and the unlabelled value is one of `EFFORT_ORDER`'s words, add no name row. `needs_harness`
  already compares against those words; share that comparison.
- The same state gives a message for that word and for an `effort:` query with no rows: "Loading efforts…" as a hint
  while `catalog_pending`, and "Couldn't load efforts. Use Retry in the form, then try again." as a warning after a
  failed read. The form's Retry line is `catalog_error_line` in `launcher/view.rs`.
- Rows that do match, such as a folder named "high", show as today.
- Once the list is read, an effort word the agent does not offer names the session as today.
- Correct the comment on `catalog_pending`, which allows a loading reason only for a pending list of models, and the
  module docs under "The name fallback" (cite R-PZ31S).
- Change R-PZ31S ("Must change").
- Not built: guessing which efforts the agent offers before the list is read.
- Tests in `launcher/search_tests.rs`: "high" with Codex and no list has no rows and the loading hint; the same after a
  failed read has the warning; `effort:high` likewise; `effort:default` still offers its row; "high" with a custom agent
  or OpenCode, which has no efforts, still names the session; "highway" still names it; on the Command tab "high" names
  it too.
- Rules honored: R-CZ78B, R-EDRXC, R-EYQVX, R-QXVGM, R-0GZCQ.

### PR 3: folder and recent searches tell the history's state

Extend `launcher/view/history.rs`, `search_results` in `launcher/view/search.rs`, and `empty_message` in
`launcher/search.rs`.

- Add to `Inputs` the state of the host's history and of the new-environment history. One small ordered enum serves
  both: read (or nothing to read), not connected, failed, loading.
- The host's state comes from what `LaunchHistory` already holds, in this order: no host chosen means nothing to read;
  `history_key` is `None` means not connected, or nothing to read when a new environment is the destination; an answer
  for the current key means read, also after a later failure; `failed` equal to the current key means failed; otherwise
  loading.
- The new-environment read drops its error today. Record the failure. Correct the docs in `history.rs` that say a failed
  read just offers no history, the one on `LaunchHistory::environment` included.
- `folder:` looks at the host's state. `recent:` looks at both and takes the larger state.
- Words: "Loading recent folders…" and "Loading recent setups…" as hints; "Couldn't load recent folders. Type a path
  instead.", "Couldn't load all recent setups. Close this dialog and open it again to try again.", "This host isn't
  connected, so its recent folders can't be searched." and "This host isn't connected, so its recent setups can't be
  searched." as warnings. A suspended host's checkout setups can still be listed in the empty search, so the words must
  not say "listed".
- Rows that are offered show as today, whatever the state, disabled ones with their reason included (R-NY78N).
- Change R-PZ31S ("Must change"), and add `"R-SM6K2"` to `implements_rules` in `launcher/search/CONTRACT.md`: search now
  says when the launches into new environments are unread.
- Not built: a retry of the history reads, or new words in the folder field's own list ("No recent folders").
- Tests in `launcher/search_tests.rs`: each state for both labels, no host chosen, and the mixed states of `recent:`.
  `no_history_offers_no_history_rows` pins the old message and changes. In `launcher/search_view_tests.rs`: a held read
  shows loading, its answer replaces the line without typing, a refused read shows the failure, and a disconnected host
  shows its line; a failed new-environment read shows the failure for `recent:` only; `folder:` and `recent:` with a new
  environment as the destination never speak of a disconnected host chosen before, and still say "loading" for a
  connected one.
- Uncertain: a read of either history that could not be sent leaves its state at loading. That should only happen
  without a connection to the helm, when the launcher closes. Confirm it and change neither, or record a failure for
  both.
- Rules honored: R-QXVGM, R-0GZCQ, R-5QZ93, R-FB2G4, R-R6TZG, R-28N2Z, R-CK99T, R-AQDRR, R-SM6K2, R-9E7MH, R-P46SB,
  R-NY78N.

### PR 4: small repairs in the model field

Extend `launcher/view/model_field.rs`, and `sync_fields` in `launcher/view.rs`.

- **Enter on an empty field.** The `ModelEnterTarget::Nothing` arm also clears `ModelField::error`. After
  `launch-answers-tell-the-truth`, an error refuses Launch in every mode, so check that leaving an empty field does not
  keep one either.
- **Change made elsewhere.** `launch-answers-tell-the-truth` already drops kept text and its message when a choice sets
  a model, on Reset choices, and for an agent without a model choice, and it retries kept text when an agent is chosen.
  Confirm with the tests below that this also holds when the draft ends up the same, such as picking the model it
  already has. Two cases remain: another agent chosen while the message is about a vanished row, and an Undo that
  changes the agent or the model. Both drop the text and its message.
- Do this in `sync_fields`, which every such choice calls just before `changed`; `changed` has no window to set text
  with. If the landed code has one place that notices an agent change, add it there and store nothing. If the detection
  is spread over the controls, let the message remember the agent (custom agent included) and model it was said about,
  and let that comparison replace those checks. The retry runs first: text it refuses again carries a new message about
  the new agent, which stays.
- **Typing again.** Put "show the chosen model" in one helper used by `close_model_list` and `sync_fields`. For a chosen
  model it sets the text, and selects it all (`TextInputState::select_all`) when the field has focus. With no model
  chosen, or when the shown spelling differs from the raw id (R-3K9DF), it empties the focused field instead, with
  "Harness default" or that spelling as the placeholder (`TextInputState::set_placeholder`). Leaving the field shows the
  text again. This applies after a pick and after Escape.
- `close_model_list` always selects. `sync_fields` keeps its test that the text differs, and otherwise neither sets nor
  selects anything. It also runs from `render` when the history settles the default folder, and must not move the user's
  caret then (R-RBT5F). It leaves alone text not yet applied, and a focused field that the helper emptied while the
  chosen model is still the one it was emptied for. When the chosen model differs, it runs the helper again. The
  placeholder always names the model the draft holds now, also when opening the list empties the field.
- **A click elsewhere that keeps focus.** A click on empty space (R-K8WN2), or on a Mac on a button, closes the list and
  leaves focus in the field, so `model_row` must not take it for Escape. Tell the two apart by the popover's dismissal
  hook (`Popover::on_dismiss`), which Escape asks and an outside press does not (R-KB711), and resolve the text as
  leaving the field does. `model_row` only notices the closed list. The text is resolved just after the frame
  (`cx.defer_in`), as the focus listeners do, because a change made while the form is drawn would leave an outdated
  footer and lose its redraw (R-6A4K7). If the landed code of `launch-answers-tell-the-truth` already does this, only
  the test remains.
- **The same with the list already closed.** A press outside the field, while it has focus and holds text not yet
  applied, resolves that text again, except text whose highlighted row left the list (R-WHFSN). An agent the user
  chooses retries kept text at once, also when the click left focus in the field. Only the retry that an arriving model
  list causes waits until the user leaves the field (R-RBT5F). If the landed retry waits in both cases, narrow it. When
  the list answers while the field has focus and holds text that waited for it, keep the text, the caret and the pending
  state, and replace the reason with "The model list is loaded. Press Enter or leave the field to apply this text." It
  is a hint, drawn as ordinary text like the loading line it replaces (R-QXVGM), and the text still counts as not
  applied. If the read failed, show the error of `launch-answers-tell-the-truth` instead.
- **Enter with the list closed.** When the focused field holds text not yet applied, a fresh Enter resolves it exactly
  as with the list open, also text whose highlighted row had left the list. With nothing unapplied, Enter on a closed
  list still does nothing.
- **Reopening.** `model_arrow` on a closed list calls `model_focused` and then moves the highlight, as `folder_arrow`
  does. A left press on the field's wrapper calls `model_focused` when the field already has focus and its list is
  closed. The press that first focuses the field must not open the list twice: `focus::focus_as_the_press_began` tells
  the two presses apart.
- Correct the docs on `ModelField::error` and `model_display`, the comment in `launcher/view_tests.rs` that says
  "typing, not a click, opens the list again", and the module docs under "Focusing it", which name only one way to open
  (cite R-CE2QH).
- Change R-BFTM7 and R-CE2QH ("Must change"), and the manifest in
  `crates/gui/farhelm-gui/src/launcher/model/CONTRACT.md`. This module now decides how typing, the highlight, clicks and
  app switches treat focus, so add `"keyboard-focus"` to `implements` and remove that part's single rules `"R-ZQ9X6"`,
  `"R-RBT5F"` and `"R-R6TZG"` from `implements_rules`. Add `"R-XCQ5R"` and `"R-NJ651"` there: a pick in this field can
  open the setup offer, and its selected text decides whether the template shortcut works. Add
  `"crates/gui/farhelm-gui/src/focus"` and `"crates/gui/farhelm-gui/src/launcher/launch"` (for `check_hook_question`) to
  `depends`, and `"crates/gui/farhelm-gui/src/layers"` when the field supplies or reads the popover's dismissal hook.
- Not built: a general "completed choice" event, or a change to `TextInput`.
- Tests in `launcher/view_tests.rs`: a highlighted row vanishes, Enter shows the message, and a second Enter clears it,
  as Tab from the emptied field does, and Launch then goes out; the same message goes when another agent is chosen, and
  when Undo changes the agent; with "Codex doesn't offer sonnet…" showing, clicking Claude, a search pick, Reset choices
  and a template that sets a model each remove the line; after a pick, typing "opus" gives "opus", and after Escape with
  no model it does too, also with Left or End pressed first; the emptied field shows "Harness default" as its
  placeholder, and leaving it chooses nothing; after a pick and Left, a history answer that settles the folder keeps the
  caret, and the next character goes in there; a Clone whose model id holds an invisible character has an empty field
  after Escape, and typing never saves the spelled-out form; Down and a click each reopen the closed list, and the next
  key filters; a click on kept text keeps it; after typing an id, a click on a label in the form applies it, or keeps it
  with its reason, and Escape while the list is open still discards it; after a vanished row's message, a click on a
  label and then Enter applies the typed id, and the same for a family word whose list arrived meanwhile; with the field
  emptied for "Harness default", a template shortcut that sets a model shows that model, and a field reopened with a
  model chosen never shows "Harness default"; with `focus::set_click_focuses_controls(false, cx)`, as on a Mac, a click
  on Launch after typing an id never discards it: the create carries it, or that press is refused and the next one
  carries it; there too, "sonnet" typed under Codex and a click on Claude applies the model and leaves no message, and a
  family word typed before the model list is read, then a click on Launch, then the list, is carried by a later click on
  Launch, and once the list has arrived the line no longer says that models are loading.
  `the_model_error_lasts_until_a_pick_or_escape` tabs away to avoid the joined text; drop that detour and its comment.
- Tests in `launcher/restart_with_tests.rs`: after a refused model, a search pick of the source's own model lets Restart
  go out, and so does Reset choices with nothing else changed.
- Uncertain: whether the kit's own press handler places the caret after ours. If the emptied text and that handler
  clash, defer the opening as the focus listener does.
- Rules honored: R-0S9JG, R-WHFSN, R-95K17, R-JE7NV, R-CE2QH, R-58YZZ, R-0WA5C, R-YPHS5, R-9RDJC, R-RBT5F, R-1A6DV,
  R-EC8PY, R-3K9DF, R-07RYQ, R-QGM1Z, R-6S398, R-XB084, R-XCQ5R, R-9GM3R, R-V68XJ, R-NJ651, R-K8WN2, R-KB711, R-X7RG1,
  R-WNTDZ, R-6A4K7, R-QXVGM, R-TZDNA, R-ESBSE, R-JDHR5, R-6F4V1.

### PR 5: switching to another app

Extend `model_focused`, `model_blurred` and `model_row` in `launcher/view/model_field.rs`.

- GPUI reports a blur when the window loses activation and a focus when it regains it. Both listeners are deferred, so
  they can read `window.is_window_active()`.
- `model_blurred` in an inactive window changes nothing and remembers that the window left while the field had focus.
  `model_focused` with that mark set clears the mark and changes nothing.
- Coming back with a click on another control can move focus in the same frame that reactivates the window. The field
  then gets no blur. So when the row is drawn in an active window with the mark set and the field without focus, clear
  the mark and, deferred to just after the frame as the focus listeners do (`cx.defer_in`), treat the field as left. A
  change made while the form is drawn would leave an outdated footer and lose its redraw (R-6A4K7).
- Remove the "Known gap" sentence of R-BFTM7 ("Must change"), and correct the module docs on leaving the field. Add the
  round-trip test to `enforced_by` of R-2805S, whose text stays.
- Not built: a change to GPUI, or the same treatment for the folder field and the search box, whose text already stays.
- Tests in `launcher/view_tests.rs`, in process with `deactivate_window` and a reactivated window (R-9CBSD): typed text,
  the highlighted row and the open list survive the round trip, and Enter then applies the highlighted row; a list
  closed with Escape stays closed; an unapplied text keeps its message; returning with a click on another field resolves
  the text as leaving does; leaving with Tab still resolves it.
- Uncertain: whether the layer manager keeps the list open while the window is inactive. No code that closes it was
  found.
- Rules honored: R-RBT5F, R-1A872, R-ARD2Y, R-9CBSD, R-P7CB7, R-8E0C9, R-ZQ9X6, R-QH32R, R-2805S, R-6A4K7.

### PR 6: "Launch without" says why

Extend `continue_launch` in `launcher/view/hook_question.rs`.

- `launch-answers-tell-the-truth` sets `pressed` there when the launcher refuses, which shows Launch's reason. Confirm
  it with the tests below.
- What remains are answers that end silently while the draft could launch. Each gets a true reason through
  `wake_refused`:
  - The destination changed, or the shown frame could not launch: "The setup changed after this question was shown.
    Check it and launch again."
  - `custom_chips_changed` stops `press_at`: "The list of custom agents changed. Check it and launch again." Give this
    reason only when the list differs from the one shown. That check also stops a press when the list's frame was
    redrawn and not yet shown; that alone is no change, and an answer must not be refused for it.
  - `yolo_in_flight` stops it, because a YOLO answer that an edit retired is still being saved: "Farhelm was still
    saving the host's YOLO setting. Launch again once it is saved."
- Before it takes the question away, `continue_launch` for "Launch without" makes the check for a "Template not applied"
  line that has not been shown yet, which `launch-answers-tell-the-truth` adds to `press_at`. If it refuses, the press
  does nothing and the question stays. Do not use `wake_refused` there, because it would replace that line.
- When the list of custom agents, the YOLO save or that check stops the saving answer, the launcher also says that the
  setting was saved, in the existing words without "your session settings changed". It must not replace the line about
  the dropped template: if both use one place, show one line that says both. The saved line is otherwise unchanged.
- Change R-5BEXS, R-Q8HQG and R-TZDNA ("Must change"). In `crates/gui/farhelm-gui/src/templates/CONTRACT.md`, add
  `"R-5BEXS"` to `implements_rules`: an applied or dropped template decides whether an answer launches.
- Not built: keeping the question open except for that case, or disabling its answer.
- Tests in `launcher/view_tests.rs`: "Launch without" on the Command tab with an empty command shows the reason in the
  alert and sends nothing; the same with an unreadable wrapper prefix; "Launch without" while a retired YOLO question's
  write is out shows the saving reason and sends nothing, and "Set up and launch" there shows that reason and the saved
  line. In `launcher/folder_default_tests.rs` or `launcher/replace_with_tests.rs`: a destination that changes under the
  question shows its sentence, and the next press on Launch launches once. In `templates/dispatch_tests.rs`: with a
  template waiting and the question open, an edit drops the template, and "Launch without" before the line is shown
  keeps the question and sends nothing; after it is shown, it launches. "Set up and launch" whose save ends before that
  line is shown sends nothing and says both that the setting was saved and that the template was not applied. An answer
  whose frame had not shown an applied template says why.
- Rules honored: R-ZZS4P, R-ZS29Q, R-MDAXG, R-NGHY8, R-Q8HQG, R-0GZCQ, R-ZVB57, R-SK9D8, R-NDFEJ, R-YA7TT, R-Y0FQK,
  R-JGR7C, R-MC5FK.

### PR 7: Enter on an agent button launches

Extend `HookQuestion`, `check_hook_question` and `continue_launch` in `launcher/view/hook_question.rs`, and `press_at`
and the Launch button in `launcher/view.rs`.

- When `press_at` finds the setting read still out and the draft can launch, it stores the press on `HookQuestion`
  instead of dropping it: its mark, the source permission `press_at` was given from the frame the user was shown (never
  the live `source_consent`), and the destination the draft has after the choice that came with the press. A later press
  replaces the stored one.
- A draft that is refused shows its reason at once, by setting `pressed` as `submit` does, stores nothing, and drops a
  press stored earlier. Otherwise that press could still launch after "Not launched." was shown.
- Every other check in `press_at` runs first, including those `launch-answers-tell-the-truth` adds. A press it would
  ignore is never stored: a Replace with press whose frame showed no permission, one whose own edit dropped a waiting
  template (R-YPHS5), or one made while the host's YOLO setting is being saved.
- Launch is not busy, and its source action stays available, while only the setting read is out. Both are still held
  while the setup question is open or a setting is being saved. Split `hook_answer_pending` for this and correct its
  comment. `retire_hook_answer` keeps the combined meaning (read still out, or question open), so that an unanswered
  offer still returns with its tab (R-XCQ5R).
- When the read ends without a question, because setup is on, the read failed or the hint was dismissed meanwhile, the
  callback passes the stored press to `continue_launch`. That launches when the draft is ready and the destination is
  the same. Otherwise it says why, as in PR 6. For a changed destination the words are "The setup changed after you
  pressed Launch. Check it and launch again."
- The press already passed the check of the shown custom agent list. When the read ends, compare the registered agents
  with the list as it was at the press, and refuse only if they differ. A list frame that was redrawn and not yet shown
  is no change.
- When the read ends with a question, the stored press is dropped, and the question's answer decides. The question
  counts moving on from that press if there was one, not from the agent choice (R-DJG9G).
- A key or click during the read that edits nothing does not cancel the launch. It counts as moving on, so the session
  then starts without taking focus (R-8E0C9).
- `changed` drops the stored press, so an edit made meanwhile is never launched by an earlier key, and sets the lasting
  line of `launch-answers-tell-the-truth`: "Launch canceled, because you changed the setup. Launch again when you're
  ready." Storing a press clears that line, so an Enter that both edits and launches does not leave it. An Enter whose
  choice also drops a waiting template stores nothing, so the line stays and says both, as
  `launch-answers-tell-the-truth` does for the checkout wait. The choice made by the same Enter runs before the press
  and does not drop it. A caller of `changed` that is not a user's edit drops the press with the changed-destination
  words instead. A template applied during the read is a user's edit, and its banner must not hide the canceled line;
  `launch-answers-tell-the-truth` already solves this for the checkout wait.
- A closed launcher drops the press and says nothing.
- Correct the docs of `check_hook_question` and `continue_launch`, and the comment in `press_at` on its early return:
  all three speak only of answers.
- Add a new rule after R-XCQ5R and change R-Q8HQG ("Must change"). Add the new rule's ID to `implements_rules` of the
  `templates` module (a template applied during the read cancels the launch) and of the `launcher/search` module (Enter
  on the empty search box and on a recent setup there can come during the read), and of `launcher/model` and
  `launcher/recents` (a pick there cancels the launch). In `website/CONTRACT.md`, add `"agent-integration"` to the parts
  of `agents/antigravity.md`, which describes the setup offer; the page itself stays.
- Not built: a cache of the setting, a time limit, or a busy look for the read, which is a short request to the helm.
- Tests in `launcher/view_tests.rs`: Enter on Grok Build 2.x with setup on sends one create when the read answers, and
  none before; the same when the agent was already chosen, when the read fails, and for a click on Launch during the
  read; with setup off the question opens and nothing is sent; an edit before the answer sends nothing and shows the
  canceled line; two presses send one create; a press stored for Grok Build 2.x, then a press refused because the host
  disconnected, then a reconnect before the read answers sends nothing; a held Enter sends nothing more; an incomplete
  draft shows its reason at the press and never launches by itself; on a sleeping host that can be woken, a history
  answer that settles another folder during the read sends nothing and shows its sentence (on a connected host such a
  press is refused at once, R-XH3G1); a changed list of custom agents when the read answers sends nothing and shows its
  reason; Enter on Grok Build 2.x while the host's YOLO setting is being saved is not remembered; Enter on Grok Build
  2.x and then on another agent during the read sends one create, for the second agent, and shows no canceled line; a
  click elsewhere that edits nothing still sends one create, and its session does not take focus; an app switch during
  the read is not moving on; Enter on the Agent tab with a parked Grok choice and setup on, with the read answered
  before the next frame is shown, sends one create; a click on Launch during the read with setup off puts focus on the
  question's Cancel, and a key pressed after that click leaves focus alone; closing the launcher sends nothing.
- Test in `launcher/search_view_tests.rs`: Enter on the empty search box during the read sends one create when the read
  answers.
- Tests in `launcher/replace_with_tests.rs`: Enter and a click on Launch during the read each replace once; after a
  refused second press nothing is replaced or deleted; a source whose warning changes meanwhile, or just before the
  press on a frame not yet shown, sends only the permission of the frame that was shown. In
  `templates/dispatch_tests.rs`: with a template waiting, Enter on Grok Build 2.x shows that the template was dropped,
  nothing is sent when the read answers, and the next press launches; a template applied during the read cancels the
  launch and leaves the canceled line readable; with a launch remembered and a template waiting, Enter on another agent
  sends nothing and shows one line that says both.
- Rules honored: R-YPHS5, R-9RDJC, R-XCQ5R, R-MDAXG, R-5BEXS, R-MSEN9, R-2PHC8, R-9BG71, R-DT3YT, R-TS3VJ, R-C6E1B,
  R-KJ5VF, R-XH3G1, R-VQ08N, R-JKVMN, R-G9KB0, R-5NHH8, R-NDFEJ, R-3D40R, R-PPBCM, R-FD7CR, R-YPT41, R-DJG9G, R-V4P1S,
  R-51X61, R-9K1CK, R-8E0C9, R-XRNS6, R-397JH, R-2TZ5M, R-TZDNA, R-VPWKV, R-DRAAD.

### PR 8: "farhelm" finds folders first

Extend `search` in `launcher/search.rs`. It needs none of the other PRs.

- Add a small helper that says whether an unlabelled value matches a built-in agent's `harness_word` only inside its
  trailing parentheses: the part in parentheses contains the value and the name before it does not.
- When every row in the Harnesses group matched only that way, sort that group after Recent setups. Do it in the
  existing `rows.sort_by_key`. When another built-in agent also matches, the group keeps its place, so its heading never
  appears twice. Custom agents and shells are separate groups and do not count.
- `harness:` queries do not change.
- Correct the docs of `Group` and the comment above `rows.sort_by_key`: groups come in this order, except that the
  Harnesses group follows Recent setups in the case R-EYQVX names.
- Change R-EYQVX ("Must change"). If `releasing/changelog.d/antigravity-farhelm-name.md` is still unreleased, edit it
  instead of adding a fragment.
- Not built: search words per agent, a new group, or a change to the name row.
- Tests in `launcher/search_tests.rs`: "helm" preselects a saved folder and a recent setup before the agent, still lists
  the agent, and `harness:farhelm` preselects it; a letter that also matches another built-in agent's name keeps one
  Harnesses group in its usual place, and "(" moves it down; "h" lists the agent after a matching folder although Bash
  and Zsh match; with no folder or setup matching, "farhelm" preselects the agent.
- Rules honored: R-T7A0N, R-DG1QC, R-1EK0W, R-48XTJ, R-98DHP, R-N5DJ6, R-KT8B8, R-CHJ9S, R-CZ78B.

## PR stack

| # | Bookmark                 | Findings                                                                                                                                                                    | Size (lines) | Rule files edited                                                                                                                                                                                                                        |
| - | ------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1 | `01-search-agent-words`  | `trailing-retired-grok-launcher-search-hides-grok-build.md`, `shell-chosen-search-cannot-switch-to-grok.md`                                                                 | 95           | `CONTRACT/launcher-composer.md`, `crates/farhelm-proto/src/launch/CONTRACT.md`, manifest of `launcher/search/CONTRACT.md`                                                                                                                |
| 2 | `02-effort-words`        | `effort-word-names-session-while-models-load.md`                                                                                                                            | 50           | `CONTRACT/launcher-composer.md`                                                                                                                                                                                                          |
| 3 | `03-history-state`       | `history-search-says-no-match-while-unread.md`                                                                                                                              | 90           | `CONTRACT/launcher-composer.md`, manifest of `launcher/search/CONTRACT.md`                                                                                                                                                               |
| 4 | `04-model-field-repairs` | `trailing-model-enter-empty-leaves-stale-row-error.md`, `model-refusal-outlives-its-fix.md`, `model-typing-joins-harness-default-label.md`, `model-list-does-not-reopen.md` | 180          | `CONTRACT/launcher-composer.md`, `launcher/model/INTERNALS.md`, manifest of `launcher/model/CONTRACT.md`                                                                                                                                 |
| 5 | `05-app-switch`          | `app-switch-wipes-typed-model.md`                                                                                                                                           | 50           | `CONTRACT/launcher-composer.md`, `enforced_by` in `CONTRACT/keyboard-focus.md`                                                                                                                                                           |
| 6 | `06-launch-without`      | `launch-without-setup-does-nothing-silently.md`                                                                                                                             | 65           | `CONTRACT/agent-integration.md`, `CONTRACT/session-creation.md`, `templates/INTERNALS.md`, manifest of `templates/CONTRACT.md`                                                                                                           |
| 7 | `07-enter-on-agent`      | `enter-on-hook-agent-chip-never-launches.md`                                                                                                                                | 85           | `CONTRACT/agent-integration.md`, `CONTRACT/session-creation.md`, manifests of `templates/CONTRACT.md`, `launcher/search/CONTRACT.md`, `launcher/model/CONTRACT.md` and `launcher/recents/CONTRACT.md`, docs map in `website/CONTRACT.md` |
| 8 | `08-farhelm-ranking`     | `trailing-launcher-search-farhelm-picks-antigravity.md`                                                                                                                     | 40           | `CONTRACT/launcher-composer.md`                                                                                                                                                                                                          |

PR 1 holds two fixes, one of about 50 lines, because they change the same few lines and the outcomes say that they can
be fixed together. That is more specific than the general answer that a fix which changes a rule about approvals keeps
its own PR. PR 6 keeps apart from PR 7 because each settles one outcome in the consent path of a launch, and PR 7 uses
its reasons.

## Dependencies

- `launch-answers-tell-the-truth`. It changes what leaving and focusing the model field do, keeps text that could not be
  applied together with its error, makes that error refuse Launch in every mode, adds the detail of R-BFTM7, makes
  `continue_launch` show the launcher's refusal, and adds the "Launch canceled" line and the check for a dropped
  template. PRs 4, 5, 6 and 7 change the same actions and state.

Shared text only, no order needed: `folders-stay-with-their-machine` (`launcher/view/history.rs`, and the folder default
call in `continue_launch`), and `templates-apply-what-they-show` (applying templates in `launcher/draft.rs`). Also
`agent-name-parentheses` (model rows in `launcher/search.rs` and `launcher/view/model_field.rs`), and
`tests-launcher-and-templates` (a test in `enforced_by` of R-5N5HH; whichever lands later keeps both).

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/launcher-finds-agents-and-models`: after claiming the plan, find its directory with
`cargo xtask records path plan/launcher-finds-agents-and-models`, then invoke the `agent-resumeable` skill with that
file's absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/launcher-finds-agents-and-models/<nn>-<short-name>`.
Never mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by
stacking a correction on top.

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
`farhelm-plan-launcher-finds-agents-and-models-watchdog.json` in the parent directory of the executing checkout, never
in the record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch
directory, and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run
its `check` before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-DG1QC, R-T7A0N, R-1EK0W, R-GV6GH, R-WCS3E, R-KT8B8, R-CHJ9S: what search words, labels and shell words match, per
  tab, and how groups are shown.
- R-8TXJ4, R-68T8R, R-B94ZK, R-DGSFQ, R-65SFS, R-KRCHY: no agent options for a shell, and model or effort choices only
  for agents that have them.
- R-ZN25R, R-0S0W2, R-6HFD1: an agent change makes a checkout preview out of date, and what the list of custom agents
  shows.
- R-SN1KA, R-FYFY9, R-WQSFF, R-HPYP7: a retired agent stays readable, is never offered, and needs an explicit change.
- R-P2C21, R-2NW45, R-RRFDG, R-6PJ1J: a retired agent's saved Custom words stay shown until the switch, Custom and its
  words go together, and Custom or YOLO counts as YOLO.
- R-N5DJ6: the Templates group keeps its place between Harnesses and Models.
- R-48XTJ: no branch on one agent in shared code.
- R-98DHP, R-58YZZ, R-PZTP9, R-0WA5C, R-95K17, R-XB084, R-6S398: whose model a name is, what typed text means, and the
  list's order.
- R-3K9DF, R-07RYQ: a model id is shown escaped, and that spelling is never saved.
- R-8RFZD, R-05AM3, R-53JY9, R-TZYXB, R-TBNWK, R-T0FGA, R-ZHT0B, R-KQFHG, R-2456G, R-5RZZ4, R-QGM1Z: what follows when a
  choice switches the agent, and what Reset choices restores.
- R-VWK8B, R-VBMRS, R-THAT6, R-EJQPF, R-KSDXN: Undo, Restart with and the other launcher behavior next to these changes.
- R-CZ78B, R-EDRXC, R-765KA: unmatched text offers a visible name row, and text never silently becomes a name. The
  effort words of R-PZ31S are a narrow exception.
- R-17G3N, R-P3FVM, R-Q6GC6: taking a result clears the box and launches nothing; Enter on a recent setup in the empty
  box launches it.
- R-QXVGM: loading lines are ordinary text, misses and failures use the warning color.
- R-0GZCQ, R-ZVB57: every refused or dropped launch says why, beside Launch.
- R-KJ5VF: Enter and a click on Launch behave the same.
- R-0S9JG, R-WHFSN, R-JE7NV: a vanished highlighted row applies nothing and says so.
- R-RBT5F, R-WNTDZ: a refresh never changes what the user is typing, and text it makes invalid says so without moving
  focus. An agent the user chooses is not a refresh.
- R-YPHS5, R-9RDJC, R-9TKH5: Enter on a choice button chooses and launches; Enter in the model field only chooses; a
  held Enter never launches. A choice that drops a waiting template launches nothing (R-YPHS5 as
  `launch-answers-tell-the-truth` leaves it).
- R-PPBCM, R-FD7CR, R-YPT41: what Enter does on a choice control, held and modified keys included.
- R-EZ7S8, R-QHP63: which messages use the plain line, and which dropped launches get the alert.
- R-VPWKV: setup never becomes a condition of launching, so a failed read still launches.
- R-XCQ5R, R-MDAXG, R-3D40R, R-0WHNW, R-KPPX6, R-ZZS4P, R-ZS29Q, R-NGHY8, R-SK9D8: when the setup question is asked, and
  what its answers do and carry.
- R-MSEN9, R-2PHC8, R-9BG71, R-DT3YT, R-TS3VJ, R-G9KB0, R-5NHH8, R-XRNS6, R-397JH, R-2TZ5M: a launch sends only the
  permission and destination that were shown, that permission leaves with it, and live state may still refuse it.
- R-Y0FQK, R-JGR7C, R-MC5FK, R-W3WBW, R-M95NG: what a YOLO answer covers, and what its running save holds.
- The rule on waiting templates that `launch-answers-tell-the-truth` adds: a press that drops a waiting template, or
  whose frame had not shown an applied one, launches nothing.
- R-V68XJ, R-NJ651, R-ESBSE, R-VYHXV, R-B589R: where the template shortcuts work, and focus when a template applies.
- R-RMC2Y, R-53A55: which permission a successful launch remembers, and that Guarded is the default.
- R-VPVPC: an invalid `gh:` entry never launches a hidden folder.
- R-WPQ75: whether a finished Replace with opens its replacement.
- R-NDFEJ, R-YA7TT, R-JKVMN, R-XH3G1, R-VQ08N: a YOLO launch is still confirmed, a checkout keeps its folder, an
  untouched folder waits for its default, and one press starts one session.
- R-C6E1B: a session opens only if the user has not moved on since the press.
- R-5QZ93, R-FB2G4, R-AQDRR, R-CK99T, R-28N2Z, R-SM6K2, R-9E7MH: the history belongs to the chosen host's installation
  and connection, when it is read again, and that recent setups in new environments need no connected host.
- R-P46SB: which folder New uses when the history cannot be read.
- R-8E0C9, R-P7CB7: switching to another app is not moving on.
- R-JM7S7, R-KR9GC, R-6V6DF, R-45WFZ, R-TJPYT: Enter on the launcher itself presses its main action, focus stays inside
  it, and a held key does not cross a change of focus.
- R-DJG9G, R-1AA63, R-V4P1S, R-51X61, R-895Y0, R-9K1CK: the setup question or launch that follows the setting read takes
  focus only if the user has not moved on, the question starts on Cancel, and a held Enter answers nothing.
- R-9GM3R, R-ZQ9X6, R-QH32R: Enter uses the model list's keyboard highlight, which follows its row and is refused when
  that row is gone, also after an app switch.
- R-2805S: an app switch does not close the model list.
- R-K8WN2, R-PCB77, R-KB711, R-DBKX9, R-RWZ0K, R-X9JFN, R-RPNXY, R-X7RG1: a click on empty space keeps focus in the
  field, and only Escape asks a popover's dismissal hook and closes one layer.
- R-JEQ5E, R-DK175, R-S0XCJ, R-Y35VV: what happens to focus, held keys and failures when a remembered launch closes the
  launcher.
- R-6DWQA, R-S5F31, R-0762X, R-S6TPM, R-W091R, R-P2EH0, R-T7TEN, R-5F6PH, R-SBTHP, R-VR614: other launcher behavior
  close to these changes: the setup question's live source warning, the busy launcher, notices, agents without options,
  and the prompt draft.
- R-88QMK, R-XENXN, R-REJTJ, R-QR5S8, R-NBMCM, R-01R5P, R-6F4V1, R-JDHR5: Enter on the closed host picker presses
  Launch, so it is remembered like any other press; how long the launcher's banners and refusals stay beside the new
  lines; a template pick never launches; a template's edits count as the user's own; and the default folder is filled in
  once, also after an Undo.
- R-DRAAD: Launch is held while the Save as template panel is open, so a remembered press whose setting read ends then
  starts nothing and says why.
- R-169ME: the reasons and lines that PRs 6 and 7 add stay beside the actions, in the bounded scroll region.
- R-D5KC3, R-BN12N: Enter on the closed host picker launches, so it is remembered. The picker stays enabled while only
  the setup setting is read, because no launch has been sent yet, and is disabled once one is.
- R-1BKS4: `name:` still names the session with any word, "farhelm" and effort words included.
- R-R6TZG: reasons reach assistive technology.
- R-6A4K7: a change that needs a redraw is not made while the form is drawn.
- R-NY78N: recent setups stay disabled, with their reason, in Replace with and Restart with.
- R-EPZTY, R-H5QV0, R-G1BPM, R-NHF77: a remembered press into a new sandbox fixes the recipe and place, not the size. A
  launch that skips the sandbox question uses the recipe's current saved size, and one that asks sends the size its
  question showed.
- R-2ZPSB, R-0AXBD, R-M542Q, R-WEMXD: a remembered press is no YOLO answer; the question it leads to binds as today.
- R-MN60Z, R-0Y1C2: only a saved setting lets "Set up and launch" go on.
- R-1ZYR9, R-SBZ3E: how a remembered launch that is refused comes back, and what a refused Replace with leaves.
- R-1A6DV, R-EC8PY: the model list floats without taking focus.
- R-J71VR, R-MGT79: only the shared focus code moves focus, and no move is deferred by hand.
- R-1A872, R-ARD2Y, R-9CBSD: focus reactions are tested in process.
- R-F64VS, R-SMCM7, R-4DGJ9: changed maintainer decisions are recorded, and rules that depend on them change with them.

### Must change

The behavior of these changes needs no new decision by the maintainer. "Corrected after the approval" marks a text that
differs from the first one approved on 2026-12-24; the maintainer has approved it as quoted here, later that day. Each
PR also updates the rule's `enforced_by` with its tests and adds a dated entry to `spec-lore/HISTORY.md` that names the
rule, the maintainer's decision of 2026-12-24 and the triage outcome. NEW stands for a new rule; mint its ID with
`scripts/spec-for new-id`. Where only the summary or only the detail is quoted, the other part stays.

- **R-5N5HH**, `CONTRACT/launcher-composer.md`, PR 1. Follows from the outcomes for the retired agent and the shell.
  Approved as written on 2026-12-24. The history entry also names the decision of 2026-12-08, whose part on borrowed
  catalogs stands.
  - Current summary: "An exact family word in launcher search preselects its latest model (first matching owning harness
    if none chosen). A word naming both an agent (registration ID for custom agents) and a family picks the agent when
    none is selected."
  - Proposed summary: "An exact family word in launcher search preselects its latest model (first matching owning
    harness if none chosen). A word naming both an agent (registration ID for custom agents) and a family picks the
    agent when none is selected; a shell or an agent no longer offered counts as none."
  - Current detail: "When a word names both an agent and a model family, such as `grok`, typing it alone chooses that
    agent if none is selected, even while models are loading. For custom agents the exact word is the registration ID.
    The display name is searchable (R-DG1QC) but has no such priority. With an agent selected, the word searches for
    models on that agent. `model:grok` explicitly searches for the model family. An experimental variant that borrows
    another harness's catalog does not own its families: with no agent chosen, `neon` preselects Antigravity (TUI)'s
    model, never Antigravity (Farhelm)'s (R-98DHP)."
  - Proposed detail: "When a word names both an agent and a model family, such as `grok`, typing it alone chooses that
    agent if none is selected, even while models are loading. For custom agents the exact word is the registration ID.
    The display name is searchable (R-DG1QC) but has no such priority. With an agent selected, the word searches for
    models on that agent. A chosen shell, or a chosen agent that Farhelm no longer offers, counts as no agent here, for
    this and every other agent or model word. `model:grok` explicitly searches for the model family. An experimental
    variant that borrows another harness's catalog does not own its families: with no agent chosen, `neon` preselects
    Antigravity (TUI)'s model, never Antigravity (Farhelm)'s (R-98DHP)."
- **R-6HS4Y**, `CONTRACT/launcher-composer.md`, PR 1. Follows from the outcome for the retired agent. The history entry
  also names the decision of 2026-12-13 on R-P2C21, which the new exception keeps. Corrected after the approval.
  - Current summary: "On the Agent tab Guarded and YOLO can be chosen before a harness; other permission actions appear
    only when the harness can represent them; the Command tab offers none."
  - Proposed summary: "On the Agent tab Guarded and YOLO can be chosen before a harness (an agent no longer offered
    counts as none, but a choice equal to its default is still cleared on the switch, and while its saved Custom words
    are shown neither is offered; detail); other permission actions appear only when the harness can represent them; the
    Command tab offers none."
  - Current detail: "On the Agent tab, Guarded and YOLO can be chosen before a harness by their bare words or `perms:`
    choices."
  - Proposed detail: "On the Agent tab, Guarded and YOLO can be chosen before a harness by their bare words or `perms:`
    choices. An agent that Farhelm no longer offers counts as no harness here and in R-PZ31S, except that while its
    saved Custom words are shown (R-P2C21) neither is offered and the search asks for a harness first. A choice equal to
    such an agent's default is still cleared when the user switches (R-8RFZD), such as YOLO with old Cursor or Guarded
    with old Grok. A shell does not count as none: it takes no permission or effort (R-8TXJ4)."

- **R-PZ31S**, `CONTRACT/launcher-composer.md`, PR 1. Follows from the maintainer's answer on untrue messages.
  - Current detail: "The reason shows in the results area: a missing name, no matching choice, a pending model or
    template list, or the owner/repo form a repository needs. Unknown model ids belong in the model field. On the Agent
    tab, an unmatched effort or permission word, or an `effort:` or `perms:` query with no offered row, asks for a
    harness first when none is chosen."
  - Proposed detail: "The reason shows in the results area: a missing name, no matching choice, a pending model or
    template list, or the owner/repo form a repository needs. Unknown model ids belong in the model field, which the
    reason names only where the form shows one. On the Agent tab, an unmatched effort or permission word, or an
    `effort:` or `perms:` query with no offered row, asks for a harness first when none is chosen (R-6HS4Y says when an
    agent no longer offered counts as none)."
- **R-HX6HR**, `crates/farhelm-proto/src/launch/CONTRACT.md`, PR 1. Follows from the outcomes for the retired agent and
  the shell. Its history entry goes to `spec-lore/crates/farhelm-proto/src/launch/HISTORY.md`.
  - Current summary: "Before the catalog arrives the launcher waits on an exact family word in `CATALOG_FAMILIES` rather
    than treating it as custom, except an unlabelled exact agent name with no agent selected; a helm test pins that
    list."
  - Proposed summary: "Before the catalog arrives the launcher waits on an exact family word in `CATALOG_FAMILIES`
    rather than treating it as custom, except an unlabelled exact agent name with no agent selected (R-5N5HH says which
    chosen agents count as none); a helm test pins that list."
  - Current detail: "The list is `CATALOG_FAMILIES` in `crates/farhelm-proto/src/launcher.rs`, and the helm test pins it
    to the set the helm serves. An unlabelled exact agent name with no agent selected, such as `grok`, already has a
    meaning and need not wait."
  - Proposed detail: "The list is `CATALOG_FAMILIES` in `crates/farhelm-proto/src/launcher.rs`, and the helm test pins
    it to the set the helm serves. An unlabelled exact agent name with no agent selected, such as `grok`, already has a
    meaning and need not wait; a chosen shell or an agent no longer offered counts as none (R-5N5HH)."
- **R-PZ31S** again, PR 2. Follows from the outcome. The current detail is the one PR 1 leaves.
  - Current summary: "Scoped queries with no results show a live reason (missing name, no match, pending list, or
    repository owner/repo form); on the Agent tab, an unmatched effort or permission query with no offered row asks for
    a harness first when none is chosen."
  - Proposed summary: "Scoped queries with no results show a live reason (missing name, no match, pending list, or
    repository owner/repo form); on the Agent tab, an unmatched effort or permission query with no offered row asks for
    a harness first when none is chosen, and an effort word waits for a model list its agent still needs (detail)."
  - Proposed detail: "The reason shows in the results area: a missing name, no matching choice, a pending model or
    template list, or the owner/repo form a repository needs. Unknown model ids belong in the model field, which the
    reason names only where the form shows one. On the Agent tab, an unmatched effort or permission word, or an
    `effort:` or `perms:` query with no offered row, asks for a harness first when none is chosen (R-6HS4Y says when an
    agent no longer offered counts as none). With a built-in agent chosen there that offers efforts, an effort word or
    `effort:` query with no offered row says, until the model list is read, that the efforts are loading or could not be
    loaded. Such a word offers no session name meanwhile (R-CZ78B)."
- **R-PZ31S** again, PR 3. Follows from the outcome, which says that the rule states the behavior. The current text is
  the one PR 2 leaves.
  - Proposed summary: "Scoped queries with no results show a live reason (missing name, no match, pending list, folder
    or setup history not read, or repository owner/repo form); on the Agent tab, an unmatched effort or permission query
    with no offered row asks for a harness first when none is chosen, and an effort word waits for a model list its
    agent still needs (detail)."
  - Proposed detail: "The reason shows in the results area: a missing name, no matching choice, a pending model or
    template list, or the owner/repo form a repository needs. A `folder:` or `recent:` query says that nothing matches
    only when no history it searches is still unread: the chosen host's, and for recent setups also the launches into
    new environments. Otherwise it says that the history is loading, could not be loaded, or cannot be searched because
    the host is not connected. With no host chosen, or with a new environment as the destination and the host chosen
    before not connected, there is no host history to wait for. Unknown model ids belong in the model field, which the
    reason names only where the form shows one. On the Agent tab, an unmatched effort or permission word, or an
    `effort:` or `perms:` query with no offered row, asks for a harness first when none is chosen (R-6HS4Y says when an
    agent no longer offered counts as none). With a built-in agent chosen there that offers efforts, an effort word or
    `effort:` query with no offered row says, until the model list is read, that the efforts are loading or could not be
    loaded. Such a word offers no session name meanwhile (R-CZ78B)."
- **R-BFTM7**, `CONTRACT/launcher-composer.md`, PR 4. Follows from the outcome of `model-refusal-outlives-its-fix.md`.
  The current texts are the ones `launch-answers-tell-the-truth` leaves.
  - Current summary: "A custom model id is typed into the model field and applied with Enter, on leaving the field or by
    picking a template; it needs a chosen harness, and text not yet applied blocks the launch."
  - Proposed summary: "A custom model id is typed into the model field and applied with Enter, on leaving the field, on
    a click outside it or by picking a template; it needs a chosen harness, and text not yet applied blocks the launch."
  - Current sentences of the detail: "Text that cannot be applied stays with its reason, also when the user returns to
    the field, and is tried again when a harness is chosen or the model list arrives, though never while the user is in
    the field (R-RBT5F)." and "Escape discards the text. A later choice of a model, or of an agent type that offers
    none, replaces it."
  - Proposed detail: "This holds in New, Clone, Replace with and Restart with, wherever the model field is shown.
    Leaving the field resolves typed text as Enter does, except that a highlight on the row that switches the list
    counts as none. A click outside the field and its list that leaves focus in the field, on the launcher's empty space
    (R-K8WN2) or on a control that takes no focus from a click, as on a Mac, resolves it the same way, whether the list
    is open or closed. Enter still applies text kept this way, with the list open or closed. Picking a template, by
    shortcut included, first resolves the text the same way, even if the field keeps focus and even if the template is
    then refused or has to wait. Text that cannot be applied stays with its reason, also when the user returns to the
    field. It is tried again when a harness is chosen, also by a click that left focus in the field, and when the model
    list arrives, though while the user is in the field an arriving list changes only the reason, never the text
    (R-RBT5F). Text refused because its highlighted row left the list is not tried again until the user types, moves the
    highlight or presses Enter (R-WHFSN). With nothing typed, leaving chooses nothing, even with a row highlighted, and
    drops any reason still shown there. Escape that closes the list, Enter in the emptied field, and Reset choices,
    discard the text and its reason; with the list already closed, Escape closes the launcher as usual (R-X7RG1). A
    later choice of a model by any control, even of the model already chosen, or of an agent type that offers none,
    replaces them. So does an Undo that changes the agent or the model, and a later choice of another agent when the
    text's highlighted row had left the list. Known gap: switching to another app discards text not yet applied."
- **R-BFTM7** again, PR 5. Follows from the outcome of `app-switch-wipes-typed-model.md`.
  - Current sentence of the detail: "Known gap: switching to another app discards text not yet applied."
  - Proposed detail: PR 4's text with that sentence replaced, in full: "This holds in New, Clone, Replace with and
    Restart with, wherever the model field is shown. Leaving the field resolves typed text as Enter does, except that a
    highlight on the row that switches the list counts as none. A click outside the field and its list that leaves focus
    in the field, on the launcher's empty space (R-K8WN2) or on a control that takes no focus from a click, as on a Mac,
    resolves it the same way, whether the list is open or closed. Enter still applies text kept this way, with the list
    open or closed. Picking a template, by shortcut included, first resolves the text the same way, even if the field
    keeps focus and even if the template is then refused or has to wait. Text that cannot be applied stays with its
    reason, also when the user returns to the field. It is tried again when a harness is chosen, also by a click that
    left focus in the field, and when the model list arrives, though while the user is in the field an arriving list
    changes only the reason, never the text (R-RBT5F). Text refused because its highlighted row left the list is not
    tried again until the user types, moves the highlight or presses Enter (R-WHFSN). With nothing typed, leaving
    chooses nothing, even with a row highlighted, and drops any reason still shown there. Escape that closes the list,
    Enter in the emptied field, and Reset choices, discard the text and its reason; with the list already closed, Escape
    closes the launcher as usual (R-X7RG1). A later choice of a model by any control, even of the model already chosen,
    or of an agent type that offers none, replaces them. So does an Undo that changes the agent or the model, and a
    later choice of another agent when the text's highlighted row had left the list. Switching to another app is not
    leaving the field: the text, its reason and the list stay as they were."
- **R-CE2QH**, `crates/gui/farhelm-gui/src/launcher/model/INTERNALS.md`, PR 4. Follows from the outcomes of
  `model-list-does-not-reopen.md` and `model-typing-joins-harness-default-label.md`. Its history entry goes to
  `spec-lore/crates/gui/farhelm-gui/src/launcher/HISTORY.md`. The "Why" stays.
  - Current summary: "The model field is a bounded combobox over the selected harness's catalog that can reveal other
    harnesses' rows suffixed with their harness, and accepts a custom ID only after an explicit harness choice."
  - Proposed summary: "The model field is a bounded combobox over the selected harness's catalog that can reveal other
    harnesses' rows suffixed with their harness, opens on focus and, while focused and closed, on a click, Up, Down or
    typing (which replaces the shown choice; detail), and accepts a custom ID only after an explicit harness choice."
  - Current detail: "Beyond R-98DHP (picking another harness's model switches harness; custom IDs need an explicit
    harness), the list is the selected harness's catalog filtered by the typed text, and the full list suffixes each
    foreign row with its harness."
  - Proposed detail: "Beyond R-98DHP (picking another harness's model switches harness; custom IDs need an explicit
    harness), the list is the selected harness's catalog filtered by the typed text, and the full list suffixes each
    foreign row with its harness. The list opens when the field takes focus, and in a focused field with a closed list
    on a click, Up, Down or typing. After a choice or Escape, text typed there replaces the shown choice instead of
    joining it. Opening the list by focus, a click, Up or Down empties the field, unless it holds text not yet applied
    (R-BFTM7). A shown model id can still be edited in place by first moving the caret with the keyboard. An id that
    holds invisible characters cannot, since its spelled-out form must never be saved (R-3K9DF). The words "Harness
    default" never become part of a typed id."
- **R-5BEXS**, `CONTRACT/agent-integration.md`, PR 6. Follows from the outcome. What an answer allows does not change.
  Corrected after the approval.
  - Current summary: "Both launch answers carry the displayed destination and stop/replace permission; an unavailable
    draft or changed destination needs a fresh press."
  - Proposed summary: "Both launch answers carry the displayed destination and stop/replace permission; an unavailable
    draft or changed destination needs a fresh press (other causes in detail), and the launcher says why (one exception
    in detail), or that setup was saved if the answer saved it."
  - Current detail: "Both answers carry the destination and any permission to stop or replace the source, as displayed
    with the answer. If the draft was unavailable to launch in that frame, or the destination changes, a fresh press is
    needed; after a successful save in that case the launcher says "Restart setup was saved" and asks for a fresh press.
    An available sleeping host can still wake and prepare its folder or checkout."
  - Proposed detail: "Both answers carry the destination and any permission to stop or replace the source, as displayed
    with the answer. A fresh press is needed if the draft was unavailable to launch in that frame or is now, if that
    frame had not yet shown the last applied template (R-TZDNA), if the launcher has not yet shown that a waiting
    template was dropped, if the destination or the list of custom agents changed, if the user edited the form while the
    setting was being saved, or if the host's YOLO setting is still being saved. After "Launch without" the launcher
    then shows the reason beside Launch: the one Launch itself would show, or what changed or is still being saved. The
    one exception: while the line about a dropped template has not been shown yet, "Launch without" does nothing and the
    question stays. After a successful save in such a case it says that Restart setup was saved and asks for a fresh
    press; if a dropped template, the list of custom agents or the YOLO setting was the cause, it says that too. An
    available sleeping host can still wake and prepare its folder or checkout."
- **R-Q8HQG**, `CONTRACT/session-creation.md`, PR 6. Follows from the same outcome. The history entry also names the
  decision of 2026-12-13. The current texts are the ones `launch-answers-tell-the-truth` leaves; the rest of the detail
  stays. Corrected after the approval.
  - Current summary: "In the session launcher, every refused draft, helm or wake-preparation launch, and every launch
    Farhelm drops while it waits for its checkout folder (R-QHP63), shows a bordered warning alert beside the action,
    starting "Not launched." (or "Restart error." in Restart mode) unless the session started or may still start (cases
    in detail); template-refused quick launches follow R-EZ7S8."
  - Proposed summary: "In the session launcher, every refused draft, helm or wake-preparation launch, every launch
    Farhelm drops while it waits for its checkout folder (R-QHP63), and every launch answer to the setup offer that
    cannot launch (exceptions in R-5BEXS), shows a bordered warning alert beside the action, starting "Not launched."
    (or "Restart error." in Restart mode) unless the session started or may still start (cases in detail);
    template-refused quick launches follow R-EZ7S8."
  - Current sentence of the detail: "It also covers a launch that Farhelm dropped while it waited for its checkout
    folder (R-QHP63)."
  - Proposed sentence: "It also covers a launch that Farhelm dropped while it waited for its checkout folder (R-QHP63),
    and a launch answer to the setup offer ("Set up and launch" or "Launch without") that cannot launch, with two
    exceptions (R-5BEXS): after a saved setting the line saying so can stand in its place, and "Launch without" given
    before the launcher has shown that a template was dropped does nothing."
- **R-Q8HQG** again, PR 7. Follows from the outcome of `enter-on-hook-agent-chip-never-launches.md`. The current texts
  are the ones PR 6 leaves. Corrected after the approval.
  - Proposed summary: "In the session launcher, every refused draft, helm or wake-preparation launch, every launch
    Farhelm drops while it waits for its checkout folder (R-QHP63), every launch that cannot go out once the setup
    setting is read (NEW), and every launch answer to the setup offer that cannot launch (exceptions in R-5BEXS), shows
    a bordered warning alert beside the action, starting "Not launched." (or "Restart error." in Restart mode) unless
    the session started or may still start (cases in detail); template-refused quick launches follow R-EZ7S8."
  - Proposed sentences: "It also covers a launch that Farhelm dropped while it waited for its checkout folder (R-QHP63),
    a launch that waited for the setup setting and cannot go out (NEW), and a launch answer to the setup offer ("Set up
    and launch" or "Launch without") that cannot launch, with two exceptions (R-5BEXS): after a saved setting the line
    saying so can stand in its place, and "Launch without" given before the launcher has shown that a template was
    dropped does nothing. A launch that the user's own edit canceled gets a plain line instead (R-QHP63, NEW)."
- **R-TZDNA**, `crates/gui/farhelm-gui/src/templates/INTERNALS.md`, PR 6. Follows from the outcome for "Launch without".
  Its history entry goes to `spec-lore/crates/gui/farhelm-gui/src/templates/HISTORY.md`. The rest of the rule stays.
  - Current sentence, as `launch-answers-tell-the-truth` leaves it: "In every launcher mode, a press of Launch, Enter on
    a recent setup or a hook-setup answer made on a frame that did not yet show the last applied batch does nothing
    (narrower than R-5NHH8)."
  - Proposed sentence: "In every launcher mode, a press of Launch, Enter on a recent setup or a hook-setup answer made
    on a frame that did not yet show the last applied batch launches nothing (narrower than R-5NHH8); what the launcher
    says after a hook-setup answer is in R-5BEXS."
- **R-EYQVX**, `CONTRACT/launcher-composer.md`, PR 8. Follows from the outcome for "farhelm".
  - Current summary: "Launch-composer search matches harnesses, templates (`tl:`), harness-scoped models and efforts,
    permission words, host and name actions, folders and recent setups (list in detail)."
  - Proposed summary: "Launch-composer search matches harnesses, templates (`tl:`), harness-scoped models and efforts,
    permission words, host and name actions, folders and recent setups (list in detail); a built-in agent matched only
    by the words in parentheses after its name ranks below folders and recent setups unless another built-in agent
    matches by its name (detail)."
  - Current detail: "The launch-composer search matches harnesses, launch templates (`tl:name`), models scoped by the
    chosen harness, effort words offered by that harness and model plus `effort:default`, bare `yolo` and `guarded` plus
    the `perms:` choices for those modes, custom and supported approval modes, host and name actions, folders and recent
    setups."
  - Proposed detail: "The launch-composer search matches harnesses, launch templates (`tl:name`), models scoped by the
    chosen harness, effort words offered by that harness and model plus `effort:default`, bare `yolo` and `guarded` plus
    the `perms:` choices for those modes, custom and supported approval modes, host and name actions, folders and recent
    setups. A built-in agent that matches only through the words in parentheses after its name, such as `farhelm`, is
    listed after matching folders and recent setups when every matching built-in agent matches only that way, so it is
    not preselected over them. Registered custom agents and shells have groups of their own and do not count here.
    `harness:` queries are unaffected."
- **NEW**, `CONTRACT/agent-integration.md`, after R-XCQ5R, PR 7. No current rule. Follows from the outcome of
  `enter-on-hook-agent-chip-never-launches.md`: "remember the press and launch when the setting read finds nothing to
  ask". R-MSEN9, R-2PHC8 and R-9BG71 still govern what is sent. Corrected after the approval.
  - Heading: "A launch pressed while the setup setting is read".
  - Proposed summary: "A launch pressed while Farhelm still reads whether to offer setup waits for that read: if there
    is nothing to ask it goes out with the destination set at the press (including by the same key) and any stop or
    replace permission shown then, or the launcher says why it cannot; it gives way to the offer if there is one.
    Closing the launcher or a later refused press drops it, and an edit cancels it, which the launcher says, unless that
    edit is itself a press of Launch (detail)."
  - Proposed detail: "The launch carries the destination the draft has at the press, including one that the same key
    just chose, and any permission to stop or replace the source shown at the press, as an answer does (R-5BEXS); in
    Replace with, that press is also the confirmation of the source's delete (R-2PHC8). If the destination or the list
    of custom agents has changed when the read ends, or the draft can no longer launch, nothing starts and the launcher
    says why beside Launch (R-Q8HQG); a fresh press is needed. A failed read counts as nothing to ask. A later press
    replaces the earlier one, and a later press that is refused drops it too, so at most one session starts, and a press
    made before a refusal starts none. A draft that cannot launch is refused at the press and waits for nothing. A press
    that Launch would ignore anyway, as while the host's YOLO setting is being saved, is not remembered. An edit cancels
    the launch and a plain line says so. When the edit is itself a press of Launch, that press's own result takes the
    line's place, unless the press launches nothing because its choice dropped a waiting template (R-YPHS5): then the
    line stays and says both. A key or click that edits nothing does not cancel it but counts as moving on (R-8E0C9),
    counted from the press for the launch and for the offer alike. Closing the launcher cancels it without a message."

### Concerns

- Supervisor wire (R-3BX7G): no. Only the desktop app changes, and it sends the same requests.
- Terminal and agent host wire (R-6D400): no. Nothing there is touched.
- Release site and web (R-RDJKN): no. Nothing is fetched or published differently.
- Persisted state (R-ZM4W8): no. All new state lives in the open launcher.
- Running sessions (R-QMPWJ): no. No session is read or reached differently.
- Installer and updater layout (R-C5698): no.
- Public interface or shared contract without a contract edit: no. `Inputs` and `HookQuestion` are internal to the app.
- What the command line teaches agents, or what an agent sees in its terminal: no.
- An outbound connection, credential, trust decision or destructive action: yes, for one existing action. In Replace
  with, PR 7 lets a remembered press start the launch that deletes the source. It carries the permission and destination
  shown at the press, any edit cancels it, and the host still checks it. Contracts: `CONTRACT/sessions-lifecycle.md`
  (R-2PHC8) and `CONTRACT/destructive-consent.md` (R-MSEN9, R-9BG71).
- A branch per agent or provider: no. PR 8 looks at the shape of a name, and PRs 1 and 2 at existing methods.

## Release note

No release note needed.

## Decisions

### 2026-12-26: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-26 (claim a32038).
>
> ### What is done
>
> This plan fixes twelve review findings about the session launcher: its search, its Model field, and launching from the
> keyboard. Before, for example, searching for "farhelm" and pressing Enter chose an agent instead of the folder,
> switching to another app threw away a half-typed model, a search said that nothing matched while the history was still
> loading, and Enter on Grok Build 2.x or Antigravity didn't launch. Everything is built, tested and reviewed, in eight
> draft pull requests, [#6649](https://github.com/scode/farhelm/pull/6649/changes),
> [#6650](https://github.com/scode/farhelm/pull/6650/changes),
> [#6682](https://github.com/scode/farhelm/pull/6682/changes),
> [#6704](https://github.com/scode/farhelm/pull/6704/changes),
> [#6705](https://github.com/scode/farhelm/pull/6705/changes),
> [#6707](https://github.com/scode/farhelm/pull/6707/changes),
> [#6710](https://github.com/scode/farhelm/pull/6710/changes) and
> [#6711](https://github.com/scode/farhelm/pull/6711/changes). The delivery report is drafted too, and saved with the
> plan's working notes (record `plan/launcher-finds-agents-and-models`). You don't need it to answer this.
>
> One step is left that this run can't do itself: the review of the wording.
>
> ### Question: how should the wording review be settled?
>
> Every plan that changes text a user sees gets one last review of that wording. The repository's rules allow only one
> reviewer for it, Gemini Neon through the Antigravity command line tool, and forbid a substitute. That tool is signed
> out on the machine this plan ran on, and signing in needs your account.
>
> These are the texts that are new. All are in the session launcher.
>
> - **Search, an effort word such as "high" before the model list has loaded:** "Loading efforts…", or after a failure
>   "Couldn't load efforts. Use Retry in the form, then try again."
> - **Search, a word that matches no model, when the form shows no Model field (with Bash or Zsh, Grok Build 2.x or an
>   agent that Farhelm no longer offers chosen, or on the Command tab):** "No model matches."
> - **Search with `folder:`:** "Loading recent folders…", "Couldn't load recent folders. Type a path instead.", or "This
>   host isn't connected, so its recent folders can't be searched."
> - **Search with `recent:`:** "Loading recent setups…", "Couldn't load all recent setups. Close this dialog and open it
>   again to try again.", or "This host isn't connected, so its recent setups can't be searched."
> - **Under the Model field**, when the model list arrives while you are still typing there, so that what you typed
>   isn't applied yet: "The model list is loaded. Press Enter or leave the field to apply this text."
> - **After "Launch without"**, the answer that starts an agent without setting up Restart, when it can't launch:
>   - "The setup changed after this question was shown. Check it and launch again."
>   - "The list of custom agents changed. Check it and launch again."
>   - "Farhelm was still saving the host's YOLO setting. Launch again once it is saved." This one can't show today; it
>     guards against a later change.
> - **After Enter or a click on Launch, if Farhelm was still checking whether to offer Restart setup and something
>   changed meanwhile:** "The setup changed after you pressed Launch. Check it and launch again."
>
> 1. **The agent that lands the plans runs the review on its machine, if Antigravity is signed in there** (recommended).
>    It gives the findings to take in the answer to this question, and the next agent on this plan applies them and
>    delivers. You do nothing if that machine is signed in, and sign in to Antigravity there once otherwise. Earlier
>    plans that stopped for this reason were settled this way. The eight pull requests wait until then. The commits to
>    review are `a87670ef5e2bbee989fcdc70863aff8522f522af..320d4838cd58f4df599f65770fd3831c4279b91c`.
> 2. **Accept the texts as they are, for this plan only.** The next agent delivers without the review, and the report
>    says so. This is a one-time exception to the rule. An awkward or unclear message could ship and would need a later
>    fix. The risk is small: the texts are short, and none of them warns about losing data or about security.
>
> If no machine is signed in and that can't change soon, take the second.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**The answer is the first option. The wording review is done, so nobody has to sign in for this plan, and nothing is
waived.** The landing monitor's machine is signed in to Antigravity. The monitor ran the review there as
`.agents/user-facing-text-review.md` requires: on `gemini-4-neon` at `high` effort, over the whole stack as pushed
(`a87670ef5e..320d4838cd`, #6649, #6650, #6682, #6704, #6705, #6707, #6710 and #6711). Its findings follow in full. The
list below says which to take. Keep the meaning, and say in the report which ones you took and who ran the review.

- Don't run the review again, unless you change user-visible wording beyond these findings. If you have to and
  Antigravity is signed out where you are, block again and name the changed sentences.
- Take findings 1, 2, 8 and 9 as they are.
- Finding 3: take it if typing a path in the search does choose the folder while the host isn't connected. Confirm that
  with a test. If it doesn't, leave the message as it is.
- Finding 4: take the point about the repetition, but not the words "session launcher". The same message can show in
  Clone and in Replace with, where the dialog has another title. Use "Couldn't load all recent setups. Close this dialog
  and reopen it to try again."
- Finding 5: take it with "what you typed" instead of "this model", because the text may not be a model yet: "Model list
  loaded. Press Enter to apply what you typed."
- Findings 6 and 7: take one message for both, and name the button that is shown. Don't say "Your session settings
  changed". These messages also show when the settings are the same but something else changed, such as what the launch
  would stop or replace, so that would be untrue. Use "The session's setup changed before it could launch. Review it and
  press {action} again.", with `{action}` as the findings describe.
- The texts quoted in this plan's implementation outline give way to these.
- Where a rule, a test, a changelog draft or a reference picture quotes a sentence you change, change it too. The rules'
  meaning stays as it is.
- Then rerun the tests that quote the messages and deliver.

### Findings

1. **Location**: `crates/gui/farhelm-gui/src/launcher/search.rs:1047` — Session launcher -> Search results (effort query
   after model list load failed)
   - **Before**: `Couldn't load efforts. Use Retry in the form, then try again.`
   - **After**: `Couldn't load efforts. Use Retry next to the model list error, then try again.`
   - **Why**: "the form" is internal/developer jargon rather than a visible UI label, and the only `Retry` button sits
     next to "Couldn't load model list: …", not next to an effort control (nearby governing rule: `R-PZ31S`, not quoted
     verbatim).

2. **Location**: `crates/gui/farhelm-gui/src/launcher/search.rs:1087` — Session launcher -> Search results (`model:` or
   model-family query when no Model field is shown)
   - **Before**: `No model matches.`
   - **After**: `No model matches`
   - **Why**: Consistency with all seven sibling single-clause no-match messages in `empty_message` (`No host matches`,
     `No harness matches`, `No effort matches`, `No permissions match`, `No folder matches`, `No recent setup matches`,
     `No template matches`), none of which carry a trailing period (nearby governing rule: `R-PZ31S`, not quoted
     verbatim).

3. **Location**: `crates/gui/farhelm-gui/src/launcher/search.rs:1093` — Session launcher -> Search results (`folder:`
   query while the chosen host isn't connected)
   - **Before**: `This host isn't connected, so its recent folders can't be searched.`
   - **After**: `This host isn't connected, so its recent folders can't be searched. Type a path instead.`
   - **Why**: Omits what the user can do next right in search; typing a path still works when the host is disconnected
     or sleeping, matching the sibling `Failed` message directly below
     (`Couldn't load recent folders. Type a path instead.`) (nearby governing rule: `R-PZ31S`, not quoted verbatim).

4. **Location**: `crates/gui/farhelm-gui/src/launcher/search.rs:1109` — Session launcher -> Search results (`recent:`
   query after host or environment history load failed)
   - **Before**: `Couldn't load all recent setups. Close this dialog and open it again to try again.`
   - **After**: `Couldn't load all recent setups. Close and reopen the session launcher to try again.`
   - **Why**: Eliminates the awkward `"open it again to try again"` repetition and uses the settled user-facing name
     `session launcher` (`website/EDITORIAL_RULES.md`, "Vocabulary") instead of generic `"this dialog"` (nearby
     governing rule: `R-PZ31S`, not quoted verbatim).

5. **Location**: `crates/gui/farhelm-gui/src/launcher/view/model_field.rs:103` — Session launcher -> Agent tab -> status
   line under `Model` (when the model list arrives while focus is still in `Model`)
   - **Before**: `The model list is loaded. Press Enter or leave the field to apply this text.`
   - **After**: `Model list loaded. Press Enter to apply this model.`
   - **Why**: Replaces passive phrasing and UI-mechanics jargon (`"leave the field"`, `"this text"`) with one direct
     action naming what the user is choosing, matching `"this model"` and `"model list"` on line 99 (nearby governing
     rule: `R-BFTM7`, not quoted verbatim).

6. **Location**: `crates/gui/farhelm-gui/src/launcher/view/hook_question.rs:52` — Session launcher -> warning alert
   beside `Launch` / `Replace` after answering "Launch without" on the Restart setup prompt
   - **Before**: `The setup changed after this question was shown. Check it and launch again.`
   - **After**: `Your session settings changed. Review them and press {action} again.` (where `{action}` is
     `self.verb(cx)`, e.g. `Launch` or `Replace`)
   - **Why**: Surface accuracy and consistency — `"this question"` has already closed when the alert renders,
     `"The setup"` collides with "Restart setup", and hardcoded `"launch again"` is wrong in `Replace with`; matches
     `view.rs:3439` (`hook_setup_saved`) and `yolo_question.rs:535` (nearby governing rule: `R-5BEXS`, not quoted
     verbatim).

7. **Location**: `crates/gui/farhelm-gui/src/launcher/view/hook_question.rs:55` — Session launcher -> warning alert
   beside `Launch` / `Replace` when a launch pressed while reading the Restart setup setting can no longer start
   - **Before**: `The setup changed after you pressed Launch. Check it and launch again.`
   - **After**: `Your session settings changed. Review them and press {action} again.` (where `{action}` is
     `self.verb(cx)`, e.g. `Launch` or `Replace`)
   - **Why**: Surface accuracy and consistency — in `Replace with` the button is `Replace` (not `Launch`) and the user
     may have pressed Enter on an agent chip; `"The setup"` collides with "Restart setup", and collapsing to the same
     wording as finding 6 matches `view.rs:3439` and `yolo_question.rs:535` (nearby governing rule:
     `(this plan's new rule)`, not quoted verbatim).

8. **Location**: `crates/gui/farhelm-gui/src/launcher/view/hook_question.rs:56` — Session launcher -> warning alert
   beside `Launch` / `Replace` after "Set up and launch", "Launch without", or a press during the Restart setup read
   when the custom agent list changed
   - **Before**: `The list of custom agents changed. Check it and launch again.`
   - **After**: `The list of custom agents changed. Review your agent choice and press {action} again.` (where
     `{action}` is `self.verb(cx)`, e.g. `Launch` or `Replace`)
   - **Why**: Surface accuracy and clarity — `"launch again"` contradicts the `Replace` button (and
     `"Restart setup saved. Press Replace when you're ready."` directly above it after "Set up and launch"), and
     `"Check it"` is vague compared to reviewing the agent choice (nearby governing rules: `R-5BEXS`,
     `(this plan's new rule)`, not quoted verbatim).

9. **Location**: `crates/gui/farhelm-gui/src/launcher/view/hook_question.rs:61` — Session launcher -> warning alert
   beside `Launch` / `Replace` after "Set up and launch", "Launch without", or a press during the Restart setup read
   while a host's YOLO setting is still being saved
   - **Before**: `Farhelm was still saving the host's YOLO setting. Launch again once it is saved.`
   - **After**: `Farhelm was still saving the host's YOLO setting. Press {action} again once it finishes.` (where
     `{action}` is `self.verb(cx)`, e.g. `Launch` or `Replace`)
   - **Why**: Surface accuracy and repetition — hardcodes `"Launch again"` on `Replace with` and repeats
     `"saving … saved"`; keeping past tense (`"was still saving"`) stays accurate after the write settles, and
     `"once it finishes"` matches `launch.rs:265` and `wake_state.rs:250` (nearby governing rules: `R-5BEXS`,
     `(this plan's new rule)`, not quoted verbatim).
