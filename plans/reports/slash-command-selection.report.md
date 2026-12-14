## What this was about

The slash-command menu in a direct agent session (type `/` in the editor) had seven ways to run Farhelm's own `/clear`,
or to send something other than what the user wrote, when the user meant something else or never saw it coming. `/clear`
starts a new conversation and throws away every prompt waiting to be sent, so each of these could lose queued work
without warning. Triage decided each one separately; this plan fixed all seven, one PR each, in the order the triage
outcomes were planned:

- Tab-completing an agent's own command whose name ends in a space (an agent's `clear `) closed the menu, and Enter then
  read the draft as Farhelm's `/clear`. Decision: Tab then Enter does what a click on that row does.
- An agent command name shown with invisible or direction-changing characters written as visible escapes was read back
  to the raw name even when the user had typed or pasted that spelling, so pasted text could go out with a hidden
  character. Decision: typed or pasted text goes as written; only a name Farhelm itself put in the editor is read back.
- A prompt that had already gone to the agent as the agent's own `/clear`, brought back by Up in the history or put back
  after a lost connection, ran Farhelm's `/clear` on Enter. Decision: it stays a prompt until its command name is
  edited.
- When the host dropped and the editor was hidden under the unavailable-host card, the menu's close was treated like
  Escape, so the user's arrow pick was forgotten and the next Enter ran `/clear`. Decision: Farhelm remembers that a
  pick was made, so the next Enter does not fall back to reading the draft; it shows "That command is no longer shown.
  Choose again." instead.
- The agent withdrawing a command just before Down made Down wrap onto `/clear`, which the user never saw highlighted; a
  quick Enter ran it. Decision: the arrows move over the rows the user saw, and a pick that vanished is refused rather
  than replaced.
- Scrolling a long menu with the mouse wheel left `/clear` highlighted off screen as the default, and Enter ran it.
  Decision: Enter runs the default only when it is visible; an arrow choice still runs.
- Pressing on a menu row, pressing Undo to get back the draft the `/` replaced, and releasing could still run the row,
  clearing the draft Undo had just restored. Decision: cancel the click if the menu closed or the draft changed before
  release.

As you asked mid-run, the stack was never rebased onto main: it is still built on the main commit it started from, and
main has since gained the spec-module splits and summary tightening. The careful rebase is left to landing.

## Things you should know

- One visible behavior change follows from the first decision: after Tab-completing the agent's own `clear` and then
  dismissing the menu with Escape, Enter now sends the agent's command instead of running Farhelm's `/clear`.
- Enter in the menu is now refused, with the draft, attachments and queue left alone, in more situations than before: a
  default row that is scrolled out of view, or that the screen did not show highlighted a moment ago (the agent changed
  the current model, say), or an arrow pick the agent withdrew before the screen showed it. When the default is out of
  view, Enter scrolls it back into view, and a second Enter runs it. When the default is already in view but the screen
  is a frame behind, the refusal is silent: nothing visibly happens, and the next Enter works. The spec allows ignoring
  the key there; whether that should show something is your call (see below).
- A command pick the user saw highlighted and the agent withdrew later still reads the draft as typed, as before this
  plan, rather than being refused. Only a pick the user never saw highlighted is refused. The triage decision did not
  address this case; keeping it was my call, recorded in the spec's history, because the user watched the highlight
  leave, and nothing is discarded either way (Farhelm's `/clear` is still never run in its place).
- If the user presses Escape and the editor disappears in the same frame (the host drops at that moment), the close
  counts as one Farhelm made, not the user's, so an arrow pick is remembered and the next Enter asks for a fresh choice
  until the user edits the draft. It errs toward refusing and costs an edit, never a `/clear`, so I left it as an
  accepted gap.
- A click on a menu row is now bound to the press: closing the menu or any edit between press and release cancels it,
  even an edit undone again before the release.
- The prompt history now keeps a prompt sent with an agent command's raw name apart from one typed as its visible
  escape, which it used to merge as repeats.
- Two narrow paste cases still send a Tab-completed agent command under its raw name rather than as the text written.
  Both need a paste of exactly the visible escaped spelling Farhelm itself put in the editor: select-all and paste it,
  or (on Wayland, where another app's clipboard can read as empty at the moment of the paste) paste it at a second
  cursor. Enter then sends the agent's own command, as it did before this plan, instead of the pasted characters. The
  user pasted the very spelling the menu wrote, so what goes out is what they picked a moment earlier, and Farhelm's
  `/clear` is never run in its place. Closing either needs the text input to report what a paste replaced, a new
  interface, so I documented both as accepted gaps.

## Open questions and possible follow-ups

- Silent refusals (above): when the default row is in view but the screen is a frame behind, a refused Enter does
  nothing visible and the next Enter works. Options: leave it silent (no new UI; the window is about one frame), or show
  the existing "That command is no longer shown. Choose again." note (the user learns why nothing happened, but the note
  would flash for a refusal that clears itself almost at once, and its wording is wrong for a row that is still there).
  I recommend leaving it silent unless you see people press Enter twice and get confused.
- A trackpad flick that overshoots the top of the menu leaves Enter refusing a default `/clear` while the momentum keeps
  pushing (about a second), though the screen shows the row at the top. Nothing is lost, and Enter works again once the
  momentum stops. The fix is a one-line change in how the menu records its scroll position (clamp the overshoot). I left
  it out because it touches the new guard after review had finished. I recommend a Plan follow-ups entry for it.
- The GUI's state rules say a child view never calls into its parent through a handle, because re-entrant updates panic
  (store rule R-0M22M). Many popovers and dialogs do it anyway. The slash menu already did for a row click before this
  plan, and the seventh PR adds a second call to record the press, so the slash menu now does it twice, against the rule
  as worded; the whole-stack spec review accepted this as matching existing practice and raised the question. All of
  these run from event handling, where the panic cannot happen. Options: narrow the rule to forbid only re-entrant
  updates, which matches practice; say popover content is not a child view; or keep the rule and file a cleanup of every
  popover (for the slash menu, emitting events its view subscribes to). I recommend narrowing the rule, as a follow-up.
  If you keep the rule instead, the cleanup includes reworking how the seventh PR records the press; nothing else in
  this plan changes either way.
- Pre-existing issues the reviews found, outside this plan's outcomes and recorded only here and in the plan's record. I
  recommend a Plan follow-ups entry for the first two (the second can lose a draft); the rest are minor:
  - On Wayland, pasting a file or image from another app can be missed for the same empty-clipboard reason.
  - If an attachment finishes uploading, or the user removes one, while they step through the prompt history with Up or
    Down, the unsent draft they were writing before the walk is replaced, so that draft can be lost.
  - When the window leaves the menu no room to show its rows, an arrow pick made there is lost if the user then steps
    through the prompt history with Up or Down.
  - After switching sessions and back, the restored draft's cursor is not at the end, so Backspace does nothing until
    the user moves it.
- The fourth PR makes Enter show "That command is no longer shown. Choose again." when a pick was lost with the editor,
  and by then the menu is closed, so there is nothing on screen to choose from until the user edits the draft or reopens
  the menu. Nothing is lost. I recommend a small Plan follow-ups entry to word the note for a closed menu ("Type / to
  choose a command again", say).
- For the queued plans that build on this one: two pending triage outcomes and the queued plan about where the slash
  menu's default comes from still describe the old row-click behavior (by its old handler name, `run_slash_entry`); a
  click is now bound to the press that started it. The queued prompt-history plan changes the same spec rules and must
  start from this stack's wording. This plan's second PR probably also fixes the triage item about literal escapes after
  a trailing slash (`trailing-slash-literal-escape.md`), which the prompt-history plan schedules. Those plans wait on
  this one, their executors start from main once it has landed, and their spec-compliance reviews check them against the
  rules as they stand then, so the stale handler name needs nothing. For the trailing-slash item, the options are a
  short Decisions entry on the prompt-history plan (through a small planning PR) telling its executor to check first
  whether it is already fixed, or nothing, accepting that its executor may rebuild a fix for a bug that is already gone.
  I recommend the Decisions entry; it is one sentence and saves a PR of work if the item is fixed.
- Two behaviors have no test pinning them. First, a row the user chose with Tab, and the row of a recalled prompt, still
  run on Enter when scrolled out of view, because they count as the user's explicit choice (the name is in the editor).
  Second, the refusal of an arrow pick the screen never showed ends when the user presses Escape or Ctrl+C, steps
  through the history, or presses Tab. I recommend a Plan follow-ups entry for these tests.

## The PRs

- [#5459](https://github.com/scode/farhelm/pull/5459/changes): Tab then Enter on an agent command sends it to the agent.
- [#5469](https://github.com/scode/farhelm/pull/5469/changes): typed and pasted slash prompts go exactly as written.
- [#5477](https://github.com/scode/farhelm/pull/5477/changes): a recalled or put-back slash prompt stays a prompt.
- [#5508](https://github.com/scode/farhelm/pull/5508/changes): a pick lost when the editor went no longer lets Enter
  read the draft.
- [#5560](https://github.com/scode/farhelm/pull/5560/changes): the arrows step over the rows the user saw.
- [#5581](https://github.com/scode/farhelm/pull/5581/changes): Enter never runs a default scrolled out of view.
- [#5584](https://github.com/scode/farhelm/pull/5584/changes): a click is cancelled if the menu or draft changed.

## Checks

Run now, after the last change (the fifth PR's one-line spec summary edit from the whole-stack review, Markdown only):

- `dprint check` on the edited spec file, and `spec-for check --warnings` at the fifth PR and at the tip (0 errors,
  warnings unchanged from the base).

Reused from the tip's last code revision, still valid because only that Markdown summary changed since:

- The whole Farhelm GUI crate's tests: 4112 passed, 4 skipped (run 9b28a5cf).
- `cargo clippy -p farhelm-gui --all-targets -- -D warnings`, `cargo fmt --all -- --check`, the test-delay rationale
  check (`check-test-sleeps.py`), and the changelog format check (`check-changelog.py format`).

Run per PR at its final code, each later covered by the tip run above: the direct-agent and drafts tests, all passing
(#5459 run ea3cf24b, #5469 run 003c5501, #5477 run 1cb74982, #5508 run 7480c51b, #5560 run 6e62bb90, #5581 run b8009beb,
#5584 run 8efe3dfa), plus red checks: each new guard was disabled in turn and the test written for it failed, and only
that test. The plan's record (`plan/slash-command-selection`) lists every run.

Skipped: the other crates' tests, the end-to-end and installer suites and CI, because the stack touches only the GUI
crate and its specs; CI runs only on demand.

## Review gate

Every PR went through a spec-compliance review and an independent code review, both repeated after each fix that changed
behavior, with one exception named below, until the code review had no High or Medium finding left.

By its last spec review, no PR is clean at its final revision: every PR was reviewed, then corrected locally. For #5459,
#5469, #5477, #5508 and #5581 the last spec review prescribed text fixes, which I made after it and checked with
`spec-for check`, without a new review. For #5560 and #5584 the last spec review was clean; #5560 then took the
whole-stack review's summary fix below, and #5584 took the code review's comment, test and wording fixes described next.

Each PR's last code review had no High or Medium finding. Every PR was then corrected locally, not re-reviewed: Low
findings and nits fixed in comments, tests, docs and wording. The one exception is a small code change in the first PR,
made after both its last code review and its last spec review and not re-reviewed: a completed agent command is
re-highlighted only while the menu is open, which restores behavior its reviewed spec text already stated and is pinned
by an extended test (red without the change). Low findings were fixed, except those listed under things you should know
and open questions and possible follow-ups above; the plan's record has every finding and its disposition.

The whole-stack spec review ran before delivery, in two parts, over the stack from its base to its tip: the stack was
reviewed, then corrected locally. It found no broken, stale or missing rule, and nothing that blocks this plan; the one
rule-versus-practice question it raised (a child view calling into its parent) is under open questions. Its one required
fix was wording: a spec rule's one-line summary now states a condition that was previously only in its detail (what the
menu accepts from the last frame shown must still hold after a redraw replaces that frame). I made that edit in the
fifth PR and checked it with `spec-for check --warnings`; no behavior, test or routing changed, so the review was not
repeated. Its other record-only notes:

- Optional wording: the summary of the rule that keeps the agent's own `/clear` apart from Farhelm's could say plainly
  that it means Farhelm's clear request, not a prompt reading `/clear` (R-BWGME); and the menu rule's detail could name
  two gaps that today only code comments mention: the Wayland paste at a second cursor and the Escape case, both under
  things you should know.
- Optional test: a supervisor test that a prompt whose text is `/clear` discards nothing on the host.

### Landing

#### What else landed, and how it met this plan

This stack was built on an older main. Since then main gained, among others:

- direct-agent-runtime-stability and direct-agent-startup-and-replay: a direct agent's views close when its host goes
  away, it shows as unknown while its host is unreachable, and it catches up with its host before it is served.
- direct-agent-clear-and-restart: the supervisor's side of `/clear` and Restart for direct agents.
- tunnels-and-transcript-links: transcript links in a direct agent's view behave like terminal links.
- A compression of the desktop app's direct-agent rule summaries, to keep that module's summary section under its size
  limit.

Two more plans landed in the same round, after this one: direct-agent-supervisor-lifecycle (the supervisor's Delete,
Stop, Restart and startup reclaim for direct agents) and config-export-import (a configuration export and import in
Settings). Neither touches the slash menu or the prompt editor.

The rebase conflicted in the shared triage and review-queue records, where both sides were kept, and in the desktop
app's direct-agent rules. Main had compressed the summary lines of the rules this plan edits: what Enter does in the
prompt editor, how the slash menu picks and refuses rows, and what a prompt draft keeps. The landing rewrote the plan's
three summary edits in main's compressed form, kept main's other compressed lines, and put the plan's history entries
after main's.

The cross-plan review, the monitor's and an independent one, found no interaction in the code. Main's direct-agent
changes since the stack's base reached the prompt editor only through transcript links and the reconnect path. A
transcript link press never touches the slash menu's press, and prompts put back on a reconnect still take this plan's
put-back path. It did find that the landing's rewrite of the Enter rule's summary had dropped the pointer to the
exceptions this plan added, such as an agent command that was Tab-completed and then withdrawn by the agent (Enter then
asks for a fresh choice rather than sending it). The summary alone would have promised a send the code refuses.

#### Reviews at landing

The spec-compliance review ran on the rebased stack in one shard. It found two things to fix in this work, both in that
same Enter rule's summary line:

- The compressed wording ended the special handling of a Tab-completed agent command, and of a recalled or put-back
  prompt, on any edit of the draft. The plan's rule detail and its recorded decision end it only on an edit of the
  command's name, so a summary-only reader would have let Farhelm's `/clear` run (and discard queued prompts) after a
  user merely typed a space.
- The rewritten line took that module's summary section 12 bytes over its size limit, which made the spec-tree check
  fail.

The landing replaced the line with one that ends the handling only on an edit of the command's name and points to the
exceptions in the menu rule's detail. That fixes the dropped pointer and both review findings at once. The new line
follows the rules' unchanged detail and history and changes no behavior or routing, so it closed locally without another
review, after the spec-tree check and the delta routing (no newly routed rules) confirmed it.

So: reviewed, then corrected locally.

The reviews recorded points that need nothing now:

- The product-level rule about the direct-agent slash menu (R-QHC43) says its summary leaves navigation to the detail,
  but since main's compression the detail no longer describes navigation, and the product rules no longer say that
  Escape closes the menu without clearing the draft. The module rules still say so. Worth a small follow-up on main.
- The prompt module's new declaration that it implements the terminal-tabs part could be narrowed to the one close-chord
  rule it touches.
- Two optional wording suggestions on the menu and read-back summaries.

Nothing in the executor's report was made untrue by the landing, beyond the summary wording above being rewritten in
main's compressed form.

#### Checks

The round's three plans were checked together, stacked in queue order on the rebased main: slash-command-selection, then
direct-agent-supervisor-lifecycle, then config-export-import.

Checks run now, on the round's rebased stack with the configuration plan's compile fix but before the landing's other
fixes (each plan's notes describe its fixes):

- On the arm64 Linux test worker: `cargo clippy --workspace --all-targets`, clean apart from one warning already on
  main; `cargo build -p farhelm --bins`; the library and binary unit tests of every crate the three plans change,
  through `python3 scripts/record-test-run.py` (`cargo nextest run --lib --bins` with `-p` for `farhelm-gui`,
  `farhelm-helm`, `farhelm-helm-client`, `farhelm-proto`, `farhelm-supervisor` and `farhelm`, c1131013: 9105 passed, 19
  ignored by design); the `session_hold` integration test the lifecycle plan changes (28379c0a: 7 passed); the
  end-to-end modules over direct agents and restarts, `direct_agents`, `structured_launches`, `host_restarts` and
  `restart_with_resume` (b10bec84: 69 passed; one test, `the_protocol_survives_a_login_zsh`, skipped itself at runtime
  because the worker has no zsh, and none of the plans touches it).
- Locally: the desktop app's screenshot goldens, full comparison (`python3 scripts/check-gui-goldens.py` through the
  recorder, 925c8298: every picture matches). The slash plan changes the prompt editor's drawing and the configuration
  plan adds a Settings page.

Checks run now, after the fixes:

- On the test worker, after the configuration plan's code fixes: `cargo clippy -p farhelm-gui --all-targets`, clean; the
  desktop app's whole Settings test module (`cargo nextest run -p farhelm-gui --lib -E 'test(/^settings::/)'`). Its
  first run (b946f980) failed one test, the configuration landing's new scroll test, whose setup shrank the window
  before clicking Export, so the click missed; with the window shrunk after the export starts, the rerun (ebbf3757)
  passed all 333 tests, both new tests among them. Only rule text and one code comment changed after that run.
- A red check of the configuration landing's two new tests on the test worker: with both of its code fixes undone, both
  tests fail (2663ffb8). Without the scroll fix, the outcome line is drawn far below the visible part of the page;
  without the refusal, the import goes ahead.
- Locally, at the final head: `python3 -B scripts/spec-for check` (0 errors); `cargo fmt --check`; `dprint check` on the
  changed files; `python3 releasing/check-changelog.py format`; `python -B scripts/check-test-sleeps.py` (0
  unexplained); `python3 scripts/check-agents-md.py`.

Reused: the clippy, build, library, integration, end-to-end and golden runs above were on the head before the fixes.
Since then the slash and lifecycle plans changed only rule text, and the configuration plan changed rule text, its
Settings page's close refusal and import refusal, and two tests. The Settings rerun and the clippy run cover those code
changes, and neither changes any drawing at rest, so the earlier runs still cover the final head.

Skipped: the full test battery, because the runs above cover every crate and end-to-end area the plans change.
