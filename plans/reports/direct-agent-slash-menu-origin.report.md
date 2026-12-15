### What this was about

This plan carried out 17 decisions from the review-feedback triage of 2026-12-12, all about the slash-command menu in a
directly integrated agent session (an agent like Antigravity that runs over ACP rather than in a terminal). Typing `/`
at the start of a one-line prompt opens a menu of Farhelm's own commands (`/clear`, `/model`, `/effort`) and the
commands the agent advertises. The findings fell into four groups, each now fixed as triaged:

- **Enter could run something the user never saw.** If the agent changed its command list in the moment before a key
  press, Enter could run whatever row had slid into the default position, or a command the agent had just re-listed,
  before the screen showed it. Running the wrong command can send a prompt with its attached files, or discard waiting
  prompts. Enter now refuses with "That command is no longer shown. Choose again." until the screen has actually shown
  the row (PRs 01 and 02). A row click now becomes the pick before it runs, so a refused click can no longer leave a
  stale warning standing or fall back to Farhelm's `/clear` (PR 08).
- **Agent commands could pass for Farhelm's.** An agent could advertise its own `/clear` with a description identical to
  Farhelm's, and the two rows looked and read the same. The menu now groups Farhelm's commands first under a "Farhelm"
  header and the agent's under the agent's name. Each row carries Farhelm's new small F-and-cursor mark or the agent's
  harness mark, a short origin pill that survives truncation, and an origin prefix for screen readers. A typed name that
  both share (`/clear` plus Enter) always runs Farhelm's, with the menu open or closed (PR 04, the design from the
  mockup you approved).
- **Keyboard and pointer behaved inconsistently.** The rule about hover moving a menu's highlight now exempts the slash
  menu and the field-driven suggestion lists, matching what they already did (PR 03). A row click returns focus to the
  editor if it had moved away (PR 05). Tab completion keeps the editor's undo history (PR 09). Tab on an agent command
  named like one of Farhelm's choices (an agent's `model pro` beside a `pro` model) no longer leaves a menu of Farhelm's
  models open with nothing highlighted (PR 16).
- **Notes and labels could be missing, stale or wrong.** The "No matching command" line is now announced to screen
  readers (PR 10). A setting the agent lists with no choices gets a note saying so instead of a silent no-op (PR 11).
  The status line shows the menu's own keys while the menu is open (PR 13), and names a blank-named model or effort by
  its identifier (PR 14). A long choice name no longer hides its "current" marker, and the row's hover help shows the
  full name (PR 06). A note that the agent offers no such setting now goes away once the agent advertises it (PR 17). A
  menu hidden for lack of room now closes on a click outside it (PR 15). Two PRs change no behavior: one moves a
  status-line test onto the real text system (PR 07), and one makes the menu treat the agent's command names and
  descriptions as untrusted text from the moment it reads them, not only when it draws them (PR 12).

### Things you should know

- **The Farhelm-or-agent labels differ from the mockup in a few small ways.** The agent's header and pill use the
  harness's product name, "Antigravity (ACP)", not "Antigravity". Marks sit on the rows, not on the headers. Rows for a
  `/model` or `/effort` choice carry no origin, since every choice is Farhelm's. In a session whose agent the app cannot
  identify, the agent's rows show a plain "Agent" with the Terminal mark. The agent's mark keeps its identity color on
  unselected rows and turns white on the highlighted row.
- **The approved hover rule names more lists than the approved text did.** Read literally, your approved wording
  ("dropdown or context menu ... field-driven suggestion lists") left the launcher's Host picker and its folder dropdown
  in neither group. Their hover already never moved the highlight, and another rule already grouped them with the
  field-driven lists, so the rule now names them among the exempt lists. The guarantee you approved (a resting pointer
  cannot redirect Enter) is unchanged.
- **Tab on an agent command named like a Farhelm choice: the fix was the menu, not Enter** (PR 16). Before this PR,
  Enter after Tab on the agent's `model pro` already sent the agent's command, thanks to the earlier
  slash-command-selection plan. What was wrong was the open menu listing Farhelm's `pro` with nothing highlighted. The
  menu now stays closed over such a name while Enter would send the agent's command, including after Backspace, extra
  spaces or a prompt recalled from history. If the agent withdraws the command, Enter sets Farhelm's `pro` model as
  typed, and the menu shows that choice again. If the agent advertises the command again, the menu closes again.
- **Enter never runs a row the user has not seen, but the two "Choose again" refusals lift slightly differently.** When
  the agent swaps the menu's default row just before Enter, Enter refuses (PR 01); when the agent re-lists a command the
  user had picked and it had withdrawn, Enter also refuses (PR 02). If the agent then puts back the row the user saw,
  the second refusal lifts only once the screen has shown that row again, normally the next frame. The first can lift
  before the screen has redrawn it, because the user already saw that exact row before the swap; what Enter then runs is
  still that row. Making the first wait for a redraw too would change nothing the user could notice, so it was left as
  is.
- **A click outside a hidden menu now dismisses its pick.** After such a click, Enter on `/clear` runs Farhelm's
  built-in rather than the agent's row the hidden menu had highlighted. That is how Escape already behaved. The menu's
  own spec rule names only Escape as dismissing the hidden pick, while the general popover rule already says a click
  outside closes the menu, so nothing contradicts the new behavior; a follow-up below suggests naming the click too.
- **A refusal for a typed value stays.** PR 17 retires the "no such setting" and "no choices" notes once the agent's
  settings answer them. It deliberately leaves "This agent offers no model called X" up even if the agent later lists X:
  that value was the user's word, not the agent's.

### Open questions and possible follow-ups

- **The menu's spec rule could name the outside click.** It says Escape dismisses a hidden menu's pick; a click outside
  now does too (PR 15). I recommend adding one sentence to that rule; nothing is wrong without it, since the general
  popover rule already covers the click.
- **The status-line half of the long-names finding has no record.** A very long model name can still cut the effort off
  the status line under the editor. The completion criteria covered only the menu half, and the queue item is now
  removed.
- **The Host picker's hover exemption has no test.** The launcher and quick-switcher half of the hover rule is enforced
  only by review.
- **A section header can scroll off above its first row.** Wrapping from the bottom to `/clear`, or Up into the first
  agent row, can leave that section's header out of view; the pill and mark still tell the rows apart.
- **The key hint under the editor says "Esc cancels the turn" whenever a turn runs**, even with text in the draft, where
  Escape does not cancel. This predates the plan. The prompt editor's hover help still says "Enter sends it" while the
  menu is open.
- **Tab on a `/model` or `/effort` row with no choices** fills the command and closes the menu silently; the next Enter
  explains it. Same as for a setting the agent does not offer.
- **Accessibility edges.** The "No matching command" status sits inside the list, so some screen readers may announce an
  empty list first. A choice's hover help doubles as its accessible description, so a screen reader may read the full
  choice name twice.
- **Smaller edges, recorded for completeness:** Redo after undoing a completion counts as typing, so it can reopen a
  menu the user closed with Escape; input-method composition during Tab is untested; a choice identifier made only of
  spaces still draws blank; a refused click while the agent is not ready is untested.
- **The session's stored copy of the agent's commands and settings is still unmarked.** The menu now treats the agent's
  names and descriptions as untrusted text from the moment it reads them, but the session's stored copy of what the
  agent advertised is still unmarked. Nothing draws it unescaped today (the status line escapes it when drawing), so
  marking it too is optional hardening the triage left for later.

### The PRs

- 01, #5614: Enter asks to choose again when the default row changed unseen.
- 02, #5619: A re-listed pick stays refused until the menu shows it.
- 03, #5621: The hover-highlight rule exempts the slash menu and suggestion lists (spec only, plus a test).
- 04, #5622: Farhelm and agent commands are told apart by header, mark, pill and screen-reader prefix; Farhelm's wins on
  a shared name.
- 05, #5624: A row click returns focus to the editor.
- 06, #5625: The current-choice marker stays visible on long names; hover help shows the full name.
- 07, #5628: The status-line truncation test uses the real text system (test only).
- 08, #5631: A clicked row becomes the pick before it runs.
- 09, #5632: Tab completion keeps the editor's undo history.
- 10, #5634: "No matching command" is announced to screen readers.
- 11, #5636: A setting with no choices is explained.
- 12, #5639: The menu marks the agent's text as untrusted from the moment it reads it (refactor).
- 13, #5640: The status line shows the menu's keys while it is open.
- 14, #5643: A blank-named model or effort shows its identifier.
- 15, #5646: A hidden menu closes on a click outside it.
- 16, #5649: The menu stays closed over an agent command named like a choice.
- 17, #5650: The missing-setting note goes once the agent offers the setting.

### Checks run, reused and skipped

- **Run now, at the final stack tip:** the desktop app's direct-agent test module through the test recorder
  (`cargo nextest run -p farhelm-gui --lib -E 'test(/^direct_agent::/)'`), run fc01c569: 359 passed. It ran after the
  whole-stack review's text fixes; since then only the triage records changed (each PR's link filled in).
- **Also run now, at the final stack tip,** every other part of the desktop app the stack touched: the popover layer
  tests (`-E 'test(/^layers_tests::/)'`), run a81cfeb4: 79 passed; and the focus, session pane, components, harness,
  assets and session-list tests
  (`-E 'test(/^focus::/) | test(/^session_pane::/) | test(/^components::/) | test(/^harness::/) | test(/^assets::/) | test(/^session_list::/)'`),
  run 76340f18: 1053 passed. Both with `cargo nextest run -p farhelm-gui --lib` through the recorder.
- **Run per PR while building**, each at that PR's tip through the recorder: the direct-agent module (plus the
  components, focus, layers, harness, assets and session-list tests where a PR touched those), e.g. runs 5bdb6ab8 (PR
  04, 985 passed), 466b20d6 (PR 09, 515 passed), c2165379 (PR 15, 434 passed), ccc0f0e8 (PR 17, 359 passed), and focused
  runs after each review fix (2383c27d for PR 16's re-advertise close, 08c41487 for PR 17's review fixes). Every new or
  changed test was also run red against the code with the fix taken out, and failed at the intended step.
- **Static checks at every PR:** `cargo clippy -p farhelm-gui --all-targets -- -D warnings`, `cargo fmt --check`, the
  test-sleep checker (325 delays, none unannotated), `releasing/check-changelog.py format`, `dprint` on edited specs,
  and `scripts/spec-for check` (0 errors). `dprint` on the edited specs and `scripts/spec-for check` were run again at
  the final tip, after the last spec edit: clean, 0 errors.
- **Skipped:** the full test battery and the JavaScript, desktop-bundle, installer and provisioning suites, since the
  stack changes only the desktop app's direct-agent surface, its popover layer and their specs; the docs website build
  for PR 04's edit to the "Slash commands" section (prose only, no new components).

### Review gate outcome

- **Code review:** every PR had its own fresh Opus 5.5 review at high effort. None found anything that blocks. Each
  finding was fixed in its PR or is listed above as something to know or a follow-up.
- **Spec-compliance review, per PR:** PRs 01, 02 and 04 were reviewed, then their fixes re-checked by a fresh review of
  only the fixes (PR 04 also had the date in its spec change-history note corrected without another pass). PR 05 was
  reviewed clean at its revision. PRs 03, 08 and 13 were reviewed, then got small text fixes that the review rules allow
  closing without another pass, after re-checking them against the reviewed text and running `scripts/spec-for check`.
  PR 16 was reviewed, then a fresh review of only its fixes found the re-advertise case above, fixed in code with a
  test. The remaining PRs changed no spec and needed no per-PR review.
- **Spec-compliance review, whole stack** (two reviewers, complete coverage): reviewed, then fixed without another pass
  (text fixes only, re-checked as above). Nothing needed you and nothing violated a rule. Three text fixes were made:
  the direct-agents menu rule got back its sentences on navigation, Escape and the status line, which an earlier
  tightening on main had dropped without moving them to the detail; the history of the hover-rule change now quotes what
  you approved word for word and says why the Host picker and folder dropdown were named; and the Enter rule's summary
  now states the key-hint promise its detail makes.
