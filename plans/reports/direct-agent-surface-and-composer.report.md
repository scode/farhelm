### Since the last delivery

The same twelve PRs as in the first delivery; none was added or dropped. All twelve were rebased twice: by the landing
monitor onto a main that by then held other plans' changes to the same prompt box (the slash-menu work among them), and
by me onto the newest main, which had gained only queue bookkeeping and a TODO.md entry since. What changed in them:

- **Pasting files into the prompt box (#5647), by the landing monitor:** one paragraph of the prompt box's slash-command
  rule, which main had rewritten, was merged by hand so it carries both main's wording and this PR's paste change.
- **The inert view and the prompt box's stale state (#5644, #5651), by the landing monitor:** the transcript selection
  rule's summary and detail now say what these PRs made true: going inert drops the selection (#5644), and on a Mac,
  Copy prefers the prompt box's own selection only while the box is drawn and focused (#5651). A history entry in #5651
  was rewrapped.
- **Bookkeeping, by the landing monitor:** three stray blank lines that the rebase left in the review-queue and triage
  bookkeeping files were removed.
- **Pasting files into the prompt box (#5647), by me, for the decision below:** the rule for pasting into a text field
  (R-5W6NH), summary and detail, now says that of two text-field pastes still on their way only one lands, and it may be
  the earlier one, with the clipboard as it stood then; a history entry records the decision. The code comments on the
  paste path, one test's description, the changelog entry and the PR description no longer say that pasting again always
  replaces the earlier paste. No behavior changed.

The landing monitor stopped this plan at landing, before merging anything, over the Wayland double-paste case the first
delivery already raised as an open question (described under "Things you should know"): the pasting rule promised that a
second paste drops the first, while the prompt box, like every text field, can land the first of two pastes of another
program's text and drop the second once the editor library's own clipboard read is waiting. It answered the question on
your behalf on 2026-12-15: accept the behavior, reword the rule, and change no paste code. That decision is in "Plan
decisions to revisit" in TODO.md if you want to revisit it. As a result, the "pasted again" part of the triage criterion
for #5647 ("drop late plain-text insertion if the user edited, moved the cursor, left the field, or pasted again before
the async read finishes", which triage recorded without asking you because the existing paste rules already required it)
now holds only while the prompt box's own clipboard read is waiting; once the paste has been handed to the editor
library, of two quick pastes of another program's text only one lands, possibly the earlier.

### What this was about

Thirteen review findings from the trailing code review, all about the directly integrated agent's view (the Antigravity
ACP session): its transcript, its prompt box, and what it shows around them. You triaged them on 2026-12-12 (some were
recorded without asking because the rules already settled them) and answered the planning questions on 2026-12-13: keep
removable chips visible when an upload finishes after the agent closed, run the prompt box's clipboard paste through the
view's existing paste queue, and the approved wording for the two launch-settings rules. Each finding got its own PR, in
one stack, except the thirteenth (Down in an empty prompt history not restoring the draft), which another plan
(prompt-history-drafts) had already fixed before this stack's base, so it was dropped.

- **An inert view still took keys and focus** (#5644). Under the unreachable host's card, the "↓ N new lines" pill was
  still a Tab stop, keys still reached the view, and a row selection or an open link preview survived, the preview
  floating above the veil. Going inert now clears them all and draws no pill, key handling or hover, as an inert
  terminal already did.
- **Pasting a file or screenshot into the prompt box did not attach it** (#5647). The prompt box read the clipboard the
  way a plain text field does. On Wayland that read sees nothing of another program's clipboard, and on macOS it reads
  text first, so an image copied with a text label pasted the label. The paste now reads the clipboard the way the
  session terminal does (files, then images, then text), through the view's paste queue as you chose; plain text is then
  handed to the editor's own paste (see "Things you should know"). Text that comes back after you typed, moved the
  cursor or left the box is dropped, and of two pastes still on their way only one lands.
- **Status lines were invisible to screen readers** (#5648). The header (connecting, starting, ready, setup failed,
  connection lost, ended), the connecting placeholder and the line that replaces the prompt box after the agent closes
  had no accessibility role. The header is now a label and the other two are status lines.
- **Stale prompt-box state blocked shortcuts, Copy and Escape** (#5651). Unfinished input-method text left in a hidden
  or unfocused prompt box held back session Delete, Rename and the tab shortcuts; a selection left in it won over the
  transcript selection on Mac Copy; Edit > Copy was disabled outside the prompt box; and an empty prompt box swallowed
  the Escape that closes a tooltip or puts focus help away. Composition and selection now count only for a drawn,
  focused prompt box, the view handles Edit > Copy, and an idle Escape goes on. The focus rule for composition and the
  tab-shortcut rules were clarified to match.
- **A files-only prompt cut off by a reconnect could vanish** (#5652). Reconnect compared prompts by text alone, so a
  prompt of attached files with no text read as delivered when an earlier files-only prompt existed. It now compares
  text and files, and a prompt put back keeps each file under the name its chip showed. Also in this finding: an agent
  question with more than nine choices no longer shows a key number beside the tenth and later ones. The two "refusal
  hidden behind a note" items in this finding were already fixed on this base and only gained tests.
- **Whitespace-only edits showed as `+0 −0`, and drawer clicks could hit the wrong drawer** (#5654). Diffs compared
  lines after laying them out, so a tab-for-spaces, line-ending or final-newline change compared equal, and a permission
  request could ask you to approve a change it did not show. A click on a drawer whose tool call ID the agent had reused
  took its state from the oldest drawer with that ID. A closed view also kept its clock and a pending paste running, and
  per-turn reasoning counts were never trimmed. All fixed; the wire format is unchanged.
- **Warnings about a files-only prompt named nothing** (#5655). Notes after a failed setup, a restart, a reconnect or an
  uncertain send before `/clear` named the prompt by its first line, which is empty for a prompt of files alone, so they
  ended in a bare colon. They now use the first non-blank line, else the one file's name, else a count ("2
  attachments").
- **The "it is back in the editor" note outlived the prompt** (#5656). After Ctrl+C, editing the prompt away or
  `/clear`, the note still said the prompt was back in the editor. It now goes when the editor holds neither the
  prompt's text nor its chips, and on `/clear`.
- **The "↓ N new lines" count shrank or stalled across a reconnect** (#5657). A shorter snapshot (the one sent when the
  agent reports ready drops the setup notices) cut the count you had not read, and after drawers had been opened, later
  output showed no pill for a while. The count shown before a snapshot is now the count after it, and new rows count at
  once.
- **Launch-settings hovers promised more than they knew** (#5658). The row's agent and permission hovers and the details
  bar's command help said the model, effort and mode were "Set through the agent's protocol", but an agent that does not
  offer the requested model or effort keeps its own with a warning. They now say "Requested", and the two rules use the
  wording you approved (R-SEM24, R-X68AF).
- **An upload error could cover the transcript's last rows** (#5659). The upload strip was drawn over the bottom-right
  corner of the transcript, as on a terminal, so the supervisor's count of what `/clear` discarded could sit under it
  with no way to scroll it into view. The strip is now its own row between the transcript and the prompt box, taking
  room only while it shows. Terminals keep the overlay.
- **A file that finished uploading after the agent closed was invisible** (#5660). When setup failed, the agent exited
  or the connection was lost mid-upload, the file still landed on the host and on the kept draft with nothing on screen,
  and chips already on the draft vanished too. As you chose, the draft's chips now stay visible and removable beside the
  closed line.

### Things you should know

- **Multi-cursor paste regressed, and the final review caught it.** As first built, #5647 inserted the whole pasted text
  at every cursor, where the editor library had put one clipboard line at each cursor. The whole-stack review flagged
  it; one reviewer judged it a new accepted gap that would need your word. Rather than ask, I removed the regression:
  once files and images are ruled out, the text is handed back to the editor library's own paste, so its per-cursor
  split applies as before. The cost is that on Wayland a text paste from another program reads the clipboard twice, so
  something copied between the two reads wins.
- **"A second paste replaces the first" is not absolute on Wayland, and the rule now says so.** Your triage asked that
  pasted text be dropped if you paste again before it arrives. That holds while the prompt box's own clipboard read is
  waiting. But once a text paste from another program has been handed to the editor library (above) and the library's
  own read is waiting, only one of two quick pastes lands, normally the first, with the clipboard as it was then. That
  is how the library treats every text field (a doubled Ctrl+V pastes once), and how this prompt box behaved before the
  plan. Closing it would mean bringing the multi-cursor regression back for exactly that clipboard. The landing monitor
  accepted it on your behalf and the pasting rule (R-5W6NH) was reworded to match (see "Since the last delivery").
- **On macOS, a clipboard holding text plus an image of that text now attaches the image.** The prompt box now prefers
  an image to text, as the session terminal's paste already did. Copied spreadsheet cells might be such a clipboard;
  that is a guess, not tested, and the changelog fragment asks the curator to check before using it.
- **The upload strip behaves differently now.** It shows about two lines (it shares the room the editor's height budget
  already kept for the slash menu, so many failures cannot squeeze the prompt box or a permission request's buttons),
  scrolls to each new message even if you had scrolled back, and shows a thin bar when it holds more. It is a keyboard
  stop whenever it shows, between the permission details and the transcript in the Tab order, and a click on it takes
  focus. Screen readers treat it as a status, so a new failure is announced as it arrives; other scrollable areas are
  announced as regions, and the rule saying so now names the strip as its one exception. Once failures overflow, the
  "Attaching…" busy line scrolls out of view. The open slash menu still covers it, as it covered the overlay.
- **Chips on a closed surface** sit above the closed line, are removable (removal updates the kept draft), and are
  hidden while the surface is inert. New files are still refused there with the closed line's reason. There is no
  separate notice naming where a late file landed; your chips choice covers it. The chip's tooltip still says "Attached
  to the next prompt", which on a closed surface means the prompt after a restart.
- **An extra review-feedback-queue item went away with #5647.** An untriaged finding is fixed by the same change: on
  Wayland, pasting another program's text with a second cursor over a Tab-completed agent command whose name holds
  hidden characters left Enter sending the hidden name instead of the pasted text. Its queue file and index line were
  removed in that PR, as the review queue's rules require for a fix. It had no triage outcome.
- **Some sub-items were already fixed on this base.** The refusals hidden behind an unsent-prompt note (#5652) and the
  growing map of answered permission requests (#5654) were fixed by earlier plans; those PRs add tests or nothing for
  them.
- **Mac Cmd+C already copied transcript rows** from outside the prompt box before #5651; only the Edit menu's Copy was
  disabled there. That is worked out from the code, not tried on a Mac.
- **An empty prompt box keeps a few more Escapes than your triage wording names.** Your triage said it should stop
  Escape only when it takes back a queued prompt or interrupts the agent. It also keeps three related presses, as the
  rule for that key already said before this plan (R-DBDAA) and the plan's outline asked: an Escape aimed at a waiting
  prompt it cannot take back yet because files are still attached to the box or an upload is running (it explains why
  instead); an Escape aimed at a waiting prompt that the host has meanwhile sent or not yet received (it does nothing);
  and the repeats of an Escape held down. Every other Escape in an empty box goes on to close a tooltip or put focus
  help away. The tooltip and focus-help rules (R-X7RG1, R-MJM9P) were reworded in this plan to name these cases. If you
  want the narrower behavior, that is a follow-up.
- **The put-back note's lifetime has edges.** Ctrl+C with files still attached keeps it (files count as a draft, per
  #5652). When the note also counted prompts that went to the prompt history, it shrinks to that count rather than
  vanishing, since it is their only mention. Selecting all and typing over the prompt keeps it, since only emptiness is
  checked. A `/model` or `/effort` change leaves it in place, as its rule requires (see the follow-ups).
- **A whitespace-only edit shows as a removed and an added line that look alike**, since tabs and line endings are still
  drawn as layout. Older desktops still compare laid-out lines; nothing on the wire changed, and the diff rule now says
  so.
- **Files-only prompt names mix words.** One note can say a prompt had "2 files" and then name the same prompt "2
  attachments"; I kept "N attachments" because it is your triage decision's own example. Rows for prompts held at the
  host name a file by the last part of its host path, which is all the host's queue lists; likewise a prompt taken back
  from the host's queue with Escape still shows host file names.
- **The status header is a label, not announced on change**, and its accessible name leaves out the elapsed time and the
  ◐ ● ✕ marks, so a screen reader is not told every second. The closed line is the one that announces why the prompt box
  went.
- **The unread count carries over what it showed**: if you had no unread lines before a reconnect, the count starts
  again from zero.

### Open questions and possible follow-ups

- The rule for unsent-prompt notes (R-A70GF) keeps the "back in the editor" note across a `/model` or `/effort` change,
  even when that empties the editor (select all, type `/model x`, Enter), so the note can still claim a prompt the
  editor no longer holds. I recommend letting a setting change retire the put-back note when it leaves the editor empty.
  It changes what a rule promises, so I left it for you.
- A regular terminal's catch-up placeholder (the line shown while a terminal connects) is invisible to screen readers in
  the same way #5648 fixed for the agent view. Worth a small follow-up.
- Three code comments about input-method composition (in the shortcut and key-binding code) still describe terminals
  only. Worth fixing whenever that code is next touched.
- The capped upload strip's "more lines" bar is untested, because it is drawn in a way the tests cannot inspect. I would
  leave it.
- A tool call's output that shrinks live below what you had seen, without a drawer change, still hides later rows from
  the new-lines count until it is made up. That predates this plan and the rule's formula allows it, though its plain
  wording reads broader. I would leave it; it needs a shrinking live output and a scrolled-up view at once.
- Small spec tidy-ups the reviews recorded, none changing behavior: the rule on where background work is kept says views
  hold none, but the agent view keeps its own clipboard read (pre-existing, R-6HJWY); the permission hover for an
  unguarded launch says the mode was requested through the protocol, though its stored command carries the
  skip-permissions flag (pre-existing, R-X68AF); the Antigravity rule and its module scope still say launch choices are
  "applied" over the protocol (R-GXK7M); the launch-settings ownership rule's summary omits the fallback (R-A6JEC); the
  transcript-copy rule's summary omits going inert (R-NZ6AQ); the put-back note's lifetime is written only in code docs;
  the focus rule for closed surfaces names chip Tab stops only in its detail (R-40VYY). I'd batch these into one small
  spec tidy-up.
- Possible tests: the new-tab and close-tab shortcuts with a composing agent prompt box (R-M0DN7); Mac Cmd+C from the
  transcript's scroll stop; the strip disappearing while the transcript follows the bottom.
- The docs pages on keyboard shortcuts and on working in a session say Shift+Tab from the prompt box may pass attachment
  and permission buttons on the way to the transcript; they do not mention the upload-error row, which is now also a
  stop on that path. Worth a one-line docs fix.
- The rule that names the upload strip's screen-reader exception (R-2ZY9Q) could list the strip's keyboard test among
  the tests that check it. Optional.
- Cosmetic: chips beside the closed line are indented by the editor's gutter.

### The PRs

- #5644 `fix: keep an inert direct-agent view out of reach under the veil`
- #5647 `fix: attach files and images pasted into a direct agent's prompt`
- #5648 `fix: expose direct-agent status lines to screen readers`
- #5651 `fix: stop stale prompt-box state from blocking agent shortcuts`
- #5652 `fix: keep attachments on prompts a reconnect hands back`
- #5654 `fix: show whitespace edits in agent diffs and toggle the clicked drawer`
- #5655 `fix: name file-only prompts in agent warnings`
- #5656 `fix: drop the put-back note once its prompt leaves the editor`
- #5657 `fix: keep the new-lines count across a shorter agent snapshot`
- #5658 `fix: say agent launch settings were requested, not set`
- #5659 `fix: keep agent upload errors from covering the transcript's last rows`
- #5660 `fix: keep attached files visible after a direct agent closes`

### Checks

Test runs went through `scripts/record-test-run.py` and are identified by run id. All are
`cargo nextest run -p farhelm-gui --lib` selections over the changed areas unless noted, all on Linux, using the GUI
toolkit's test platform with its simulated clipboard. Nothing was tried by hand against a real Wayland or macOS
clipboard, or on a Mac. Each PR was checked when it was built, on top of the PRs below it, and again after its review
fixes.

- **At the stack tip as first delivered (before any rebase):** run 0596188d, the agent view, upload strip and components
  tests: 596 passed (the skips are the rest of the crate, outside the selection). Earlier, run 745d83bf covered a wider
  set (agent view, terminal, components, focus and session pane: 1320 passed) at a tip that already held both late
  fixes, #5647's paste hand-back and #5659's keyboard rework of the upload strip; after it, only #5659's tests, code
  comments and rule text changed (its review follow-ups).
- **Per PR, with mutation checks** (the fix disabled, the new tests confirmed to fail):
  - #5644: runs 8f7375ff, 57081957 (487 passed), 302feadc (27 passed) and feeaa320 (489 passed); mutation runs 1e238b7e
    and 3a76bb2f.
  - #5647: runs 8b45474b (13 passed), c331a56b (493 passed), 1216d97a (376 passed); after the hand-back, 16be196e (14
    passed), cdbcd71e (377 passed), fa6ada21 (15 passed) and b0926d47 (378 passed); mutation runs 5a67d70a, 1d89f080,
    277edee3 and 51d4b3df.
  - #5648: runs d5aaa57f (2 passed), 67888d1e (356 passed), c00af1b2 (117 passed), 7efa6f51 (2 passed) and 40206606 (356
    passed); mutation run e8b8980e.
  - #5651: runs 2e8d9a06 (4 passed), 560dcd67 (742 passed) and e248e8d5 (478 passed); mutation runs b808eb90, ced0b4d3
    and 997b2bd5.
  - #5652: runs f482f986 (365 passed), 13feceb3 (7 passed) and 1697e304 (7 passed); mutation runs a7b31eb2, a931749c,
    a2dd3ba2, f36baf6e, 56550754, 2c88f894 and 1ae8c6c9. The reviewer also ran 140 related tests (6efe6e61, passed).
  - #5654: runs 4c5c2a09 (32 passed), a625e6e4 (1 passed), 6102f247 (120 passed) and 3f56a532 (28 passed); mutation runs
    ad1b17bb, 44aecfe0 and a1a7c399. Clippy covered `-p farhelm-proto` too.
  - #5655: runs ae1e4946 (8 passed), 86f63960 (495 passed) and 5dbb4102 (10 passed); mutation runs 10846890 and
    c2f79cce.
  - #5656: runs 34d7ed5c (17 passed), 9c59c71b (382 passed), e49f1ac9 (382 passed), 7a27e28b (23 passed) and 08c4d90f
    (386 passed); mutation runs 61fd8d74, 0e43b5d2, d18ce1ff, 207f9cf9 and f2018352 (7486077d is a guard test that
    passes either way, as intended).
  - #5657: runs 375dd08f (2 passed), 84518092 (388 passed) and 1ccc9dbe (2 passed); mutation run b8d80861.
  - #5658: run 3d722633 (44 passed). A wording change; no mutation check.
  - #5659: runs da43bb6e (3 passed), 52478066 (623 passed), 12ce4d6d (624 passed); after the keyboard rework, b742a5d7
    (3 passed), 415f1ff3 (427 passed), dd04aba4 (190 passed) and 75fe0050 (428 passed); mutation runs a7da122b,
    d250bec3, f44cc8a6, 561d9e45, e4d2b446, 9b0ccf63 and 5aa403b2. The strip's "more lines" bar is not covered.
  - #5660: runs 93846c0f (3 passed), 9e76f256 (395 passed) and dbd4650a (6 passed); mutation run ba971cb2.
- **On every PR:** `cargo fmt --all -- --check`, `cargo clippy -p farhelm-gui --all-targets -- -D warnings`,
  `scripts/check-test-sleeps.py` (no unexplained test delays), `releasing/check-changelog.py format`, and
  `scripts/spec-for check` (0 errors; #5654 adds one expected warning, because the diff rule now names the release whose
  desktops still compare laid-out lines, and the checker flags version numbers in rules as possible history; the
  reviewer judged it a live statement about older desktops). `dprint` on the changed Markdown for the PRs that edit
  specs or docs, and `scripts/check-agents-md.py` for #5647.
- **Failed runs kept as evidence, all fixed in this session before the PR was pushed:** 2ab1134c (#5652: a test that
  typed 72,000 keystrokes timed out; reworked to paste), fb8663d2, 41a09bf8 and b53c61e8 (#5654: a test that a closed
  view stops its clock counted redraws, which was the wrong signal, since an idle view redraws twice a second), c730125e
  (#5655: an existing test expected the old blank label) and 1140b0c2 (#5659: an existing test's setup assumed the
  overlay strip). Run 5e7db88d was started without arguments by mistake and stopped at compile; it is not evidence.

After the tip run, only two code comments (#5651) and one changelog sentence (#5659) changed;
`cargo fmt --all -- --check`, `releasing/check-changelog.py format` and `scripts/spec-for check` ran again on them, and
no tests did.

Since the last delivery: the runs above were made before any rebase. The landing monitor's careful rebase onto main
(which by then held other plans' changes to the same prompt box, among them the slash-menu work) ran its own checks on
the rebased stack, all passing: `cargo clippy` for the desktop app's crate and the shared protocol crate; the desktop
app's whole library test suite, run 3f069945 (4404 passed; the 4 skipped are the screenshot comparisons, run separately
below, and an image writer); the protocol crate's agent tests, run 0bc87f96 (25 passed); the screenshot comparisons, run
d0faa181; and `cargo fmt`, `releasing/check-changelog.py format`, `scripts/check-test-sleeps.py` and
`scripts/spec-for check`. Its own fixes after those runs changed only Markdown. My rebase after it brought in only queue
bookkeeping and a TODO.md entry, so no tests ran for it. The #5647 amendment changed only a rule's text, a history
entry, code comments, one test's description, the changelog entry and the commit message, so no tests ran for it either;
`cargo fmt --all -- --check`, `dprint check` on the three changed Markdown files, `releasing/check-changelog.py format`
and `scripts/spec-for check` (0 errors, no warning on the changed files) did, and
`cargo clippy -p farhelm-gui --all-targets -- -D warnings` ran clean at the final stack tip, since clippy reads doc
comments. The landing monitor's runs above are reused for the rebased stack, for the reasons given.

Skipped: the full workspace test battery and the end-to-end suites. Every code change is in the desktop app's crate,
plus comments and one rule's text in the shared protocol crate, besides spec, docs and changelog text; nothing touches
the helm, the supervisor, the wire format or stored data, and the runs above cover the affected modules whole. Also
skipped: trying the paste and Copy fixes by hand on a Wayland desktop or a Mac, since an unattended run has neither; the
tests drive the same code paths with a simulated clipboard, so a difference in how a real clipboard answers would not
show in them.

### Review gate

Code review: each PR had its own fresh Opus 5.5 review at high effort, as you chose at planning. Their findings were
fixed before the PR was pushed, among them:

- a selection could start on the frame before the veil, and nothing tested that going inert clears a selection (#5644);
- the multi-cursor change and the macOS text-plus-image caveat had to be documented (#5647, before the later rework);
- the ◐ ● ✕ marks were in the header's accessible name (#5648);
- the code docs overstated how Mac Cmd+C reached the view, and several Escape cases were untested (#5651);
- a retire test relied on a false premise about clipboard reads (#5654);
- an edit during a history walk dropped the put-back prompt but left the note claiming it (#5656);
- the changelog fragment put the command field at the top of the session rather than in the bar below (#5658);
- the upload strip, first capped at half the pane, broke the prompt box's and permission request's height budgets
  (#5659).

The two late amendments had their own Opus 5.5 reviews. For the #5647 hand-back: a commit message still describing the
removed gap, a wrong doc sentence, the Wayland second-paste gap left undocumented, and a missing test that files still
come first after a handed-back paste; all fixed. For the #5659 keyboard rework: the status role against the scroll-stop
rule (kept, with a cited exception, so new failures are still announced), a keyboard test that could not show End
moving, and the Tab order untested; all fixed, and the busy line scrolling out and a click taking focus documented as
deliberate.

Declined: a Cmd+C binding on the transcript's scroll stop (#5651, outside the triaged scope, and it turned out Cmd+C
already worked); rewording "N attachments" (#5655, your triage example); a test that an inert view's keyboard shortcuts
are off (#5644, it mirrors the terminal's, which is tested).

Spec-compliance review: each PR that changed a spec file had its own fresh review before its first push, and the whole
stack had one before delivery.

- #5657: reviewed clean at this revision.
- #5660: reviewed clean, then rebased onto #5659's keyboard rework with three text conflicts (a rule's detail, a code
  comment and a history entry) resolved by keeping #5660's reviewed wording beside #5659's; the result was verified via
  the whole-stack and final delta reviews.
- #5647 and #5651: reviewed, then verified via delta review (a fresh reviewer checked the fixes; #5651 took two delta
  rounds, for the Cmd+C mechanism and the tab-shortcut rule's routing).
- #5644, #5652 and #5658: reviewed, then corrected locally (wording and citation fixes, and the lists of tests named as
  checking each rule, checked against the rules they cite).
- #5654: reviewed, then verified via delta review, then corrected locally.
- #5648, #5655, #5656 and #5659 changed no spec file when first built, so I screened them against the plan's spec list
  instead; the spec edits #5659 gained at the end are covered by the whole-stack review below.
- Whole stack: reviewed in three parts, which found three things to fix. The upload strip could be scrolled only with
  the mouse wheel and could hide the newest failure, so #5659 made it a named keyboard scroll stop that keeps the newest
  line in view and shows a cue when it holds more. The multi-cursor paste regression in #5647 was fixed by handing text
  back to the editor library's paste (see "Things you should know"). The Escape rules in #5651 (the focus-help rule and
  the tooltip rule's exceptions, R-MJM9P, R-X7RG1, R-DBDAA) did not name every Escape an empty prompt box keeps; their
  wording was corrected locally to record that existing behavior. A fresh delta review of those fixes followed.

The final delta review, in two parts, found two stale code comments in #5651 that still said Escape goes on unless the
prompt box did something with it (the box also keeps a stale press that does nothing); they were corrected locally, and
the changelog fragment for #5659 now names the Up and Down arrows instead of "the arrow keys". One part judged the
Wayland double-paste case (described under "Things you should know") a violation of the paste-ordering rule (R-5W6NH);
the other judged it worth recording but not a violation, because the repository already reads that rule as the library
behaves for every text field. I judged it not a violation and kept the behavior. At landing, both of the landing
monitor's spec reviewers flagged the rule's wording too, which led to the block and the rewording described under "Since
the last delivery".

- Whole stack, first delivery: reviewed, then verified via delta review, then corrected locally (the two comments and
  the changelog sentence above).
- Since the last delivery (the #5647 amendment): reviewed, then corrected locally. A fresh spec reviewer checked the
  reworded pasting rule against the code and the decision, over the whole stack. It found it true for every text field,
  the prompt box and terminals, and found that nothing else in the stack still promised that a second paste wins. It
  asked for two text fixes: the summary's new clause had to name text fields, since a terminal passes both pastes to the
  program in order, and two code comments repeated the rule instead of citing it. A fresh Opus 5.5 review at high effort
  found no blocker. It pointed out that "the earlier paste lands" is only the usual case: once both pastes have reached
  the editor library, whichever of its clipboard reads answers first lands. That is what the rule already says ("may be
  the earlier"), so only the comments, one test description and the PR description were corrected. It also tightened the
  changelog wording. All of these were fixed and checked locally; the fixes brought no further rules into scope.

The reviews also recorded items that need nothing now; they are under "Open questions and possible follow-ups".

### Landing

#### What else landed, and how it met this plan

This is the plan's second landing attempt. The first one rebased the stack onto a main that had gained other plans'
changes to the same prompt box (the slash-menu work, `/clear` recovery and the last part of the prompt-history work),
reviewed it, and then blocked over the Wayland double-paste wording before merging anything; the report's "Since the
last delivery" section describes those merges and the first attempt's fixes. The executor then rebuilt the stack on that
rebased version, reworded the pasting rule as the answer asked, and moved it onto the newest main.

Since the executor's final rebase, main gained only queue bookkeeping (this plan's own delivery). This plan was the only
one in the round. The rebase applied with no conflict, and each PR's own changes were identical before and after it.
Neither side changed the wire protocol or a database schema.

#### Fixes the landing made

None in this landing. The fixes from the first attempt (the hand-merged slash-command paragraph, three stray blank lines
in bookkeeping files, and the transcript-copy rule's summary and detail) are in the stack as delivered and are listed in
the report.

#### Reviews at landing

The landing's spec-compliance review was skipped, because all four conditions for skipping it on a clean rebase held:
the executor's whole-stack review before this delivery covered the reworded pasting rule and left nothing unresolved
(two wording fixes, corrected locally); this plan was the only one in the round; main gained only queue bookkeeping
since the stack's base; and the rebase changed nothing in the stack's own diff, checked by comparing the diffs before
and after it. The first attempt's spec review had covered everything else in the stack, and its only open finding was
the double-paste wording the answer settled. I also read the rewording against the answer: the rule's summary and
detail, the history entry, the code comments, one test's description and the release-note draft all match it, and
nothing in the stack still promises that a second paste always replaces the first.

The check for interactions with other plans' changes on main (the cross-plan review) had nothing new to compare: nothing
outside queue bookkeeping reached main since the stack's base. In the first attempt, I and an independent reviewer had
checked the stack against everything main gained up to then, and found no functional interaction.

#### Things you should know

- **One follow-up in the report is already done.** Its list of small spec tidy-ups says the transcript-copy rule's
  summary omits going inert (R-NZ6AQ); the first landing attempt added that, as the report's "Since the last delivery"
  says. Nothing else in the report was made untrue by the landing.
- **Two small items from the first attempt's cross-plan reviewer, recorded only here:**
  - Pasting over a prompt recalled from history, while still walking the history, can leave the "back in the editor"
    note showing after the put-back prompt it names is gone. It is another edge of the note's lifetime, which the
    report's "Things you should know" already lists.
  - A code comment that another plan added on main still says Shift+Tab from the prompt box goes to the transcript; with
    this plan, Shift+Tab can now stop on the upload-error row before reaching the transcript. That is the same gap as
    the report's docs follow-up for the keyboard shortcut pages, and could be fixed with it.

#### Checks

Checks run now, on the plan's rebased stack: on the arm64 Linux test worker,
`cargo clippy -p farhelm-gui -p farhelm-proto --all-targets -- -D warnings` (clean); locally,
`python3 -B scripts/spec-for check` (0 errors), `scripts/spec-for --diff <base>..<tip> --since <last reviewed tip>` (no
further spec rules came into scope), `cargo fmt --check`, `dprint check` on the changed files,
`python3 releasing/check-changelog.py format`, and `python -B scripts/check-test-sleeps.py` (0 unexplained).

Reused: the first landing attempt's runs on its rebased stack, through `python3 scripts/record-test-run.py`: the desktop
app's whole library test binary on the arm64 Linux test worker (`cargo nextest run -p farhelm-gui --lib`, 3f069945: 4404
passed), the protocol crate's direct-agent tests (`cargo nextest run -p farhelm-proto --lib` filtered to
`direct_agent::`, 0bc87f96: 25 passed), and the screenshot comparisons, locally (`python3 scripts/check-gui-goldens.py`,
d0faa181). Since those runs, the stack changed only rule and history text, the release-note draft, and code comments and
one test's description, so they still cover its behavior.

Skipped: the rest of the Rust workspace and the JavaScript, desktop-bundle, installer and provisioning tests. The stack
changes only the desktop app, and only comments and one rule's text in the shared protocol crate, whose tests ran; the
docs website build was skipped too, since the two docs page edits are prose only.
