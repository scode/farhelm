# Select and copy text in agent conversations

## Outcome

A user trying to copy a few words out of a wrapped reply on 0.48.2 got the entire paragraph. Selecting the opening line
as well put the reply age into the paste. Preserve #7299's age exclusion. Make the highlighted span and clipboard agree
in the shared direct-agent transcript for Antigravity, Codex and Claude Code. Follow the effort's "Select text in the
transcript". The user agreed to all nine gestures. No changes to ordinary PTY terminals, paste handling, prompt or form
editing, protocol, storage, harnesses or conversation history.

Plan against the Claude conversation stack through #7484 (68 drafts at inspection). The stack's direct pane changes
through that point concern setup, refusals and dictation. Neither the row-based selection nor host text layout was
replaced. Execute only after `claude-conversation.md` lands, as required by the queue dependency. Recheck the final
shared rows and tests against main, accommodate minor differences, never depend on a branch. Preserve Claude visibility
and privacy rules. Do not expose withheld text, hidden attachment paths or hidden tool payloads.

## What the user sees

- Drag from either direction on ordinary transcript text, including prompts, replies, thoughts, code, quotes, exposed
  tool output, notices and settled forms. Select only the characters crossed, even within a styled word. Resolve
  endpoints to nearest boundaries of user-perceived characters. No gutter, bullet added by the UI, disclosure triangle,
  quote rule, layout padding, hidden Markdown, concealed URL or reply age. Preserve actual spaces, blank lines and hard
  breaks between selected portions. Wrapping adds nothing. A drag from the middle of one paragraph into another takes
  the suffix, everything between, then the prefix. Moving back to the anchor gives an empty selection and leaves the
  clipboard alone.
- A double-click on ordinary text selects one terminal-style word. In `feature-sized`, selecting `sized` by double-click
  copies `feature-sized`. Share the pinned word separator predicate or constant from
  `crates/gui/farhelm-grid-model/src/selection.rs` via its crate's `src/lib.rs`. Leave terminal behavior intact. Do not
  copy the list or depend on grid state. Stop at hard breaks and cell edges. Treat a clicked non-space separator as one
  character. A triple-click selects the logical line (one paragraph if wrapped), or the current cell in a table.
  Whitespace alone on double-click does nothing. Use the platform click count. Single clicks retain their actions. Links
  and disclosure controls retain normal click priority, with no new delayed launch or multi-click action there. Dragging
  on link text selects text and never opens, reveals, toggles, tunnels or invokes a menu. A press moved beyond the
  existing threshold stays a drag even after returning. Preserve right-click and keyboard link actions, hover
  suppression, active editor priority and Copy shortcuts. Copy once on completed nonempty selection, including
  multi-click release, and keep the highlight for another Copy. On stale, cancelled or empty selection do not write.
- Table selection is continuous in reading order, not rectangular. Drag within a single cell for a substring. Across
  cells or rows take the end of the first cell, complete intervening explicit cells including offscreen columns, and the
  beginning of the last. Use a tab between cells and a newline between rows, preserve explicit empties, omit synthetic
  padding and trailing missing cells. Crossing a table boundary follows the same rule as crossing paragraphs. Include
  the real header only once. Keep Copy table independent, including headings, full retained table and existing feedback.
  Preserve horizontal pan, scrollbars, pinned heading hit rules, edge clipping and column freeze during drag.
- On a closed command showing `run cargo test`, dragging over `cargo test` copies exactly that substring even in a
  narrow pane. A clipped tail is never included, even when crossing the row. Keep a genuine shortening mark within a
  path. Apply the same rule to folded thoughts, recordings and settled forms. The counts in a work-group heading are one
  selectable unit with the full summary as today, never the hidden bodies. Never append a separate status or time, even
  to a whole row. Text such as “failed” in an actual reply stays. Preserve dedicated Copy buttons.
- Keep the existing selection tint from the theme over just the selected glyphs. A selection from history in
  review-history through running in the next cell paints just those fragments and copies `history`, a tab and `running`.
  After a click opens a line, follows a link or dismisses something, later clicks in that series select and copy
  nothing. Keep existing click handling on links, file paths and folds. A Mac activation click and its series select and
  copy nothing.

## Implementation and evidence

Default to one cohesive change covering both steps. If the geometry work alone needs independent review, split it with
its tests and preserve existing behavior in that first PR. Never split a test, spec or fixture from the behavior it
covers.

1. Replace whole-row selection for ordinary text in direct_agent/view.rs. Introduce one ordered selection with anchor
   and moving end in the row cache, text index (RowSentence::texts has one entry for prose and one per explicit cell)
   and an exclusive boundary in displayed text. Keep direction until normalizing for drawing and copy. Use the same
   range for live feedback, release and later Copy. Preserve SelectionEdits checks through the last row, refresh before
   writes, clear on replaced or withdrawn text, folds, snapshots, session change and inert or stale frames. Survive
   appends below, clock updates, resize and wrapping. Follow existing exceptions for reworded groups above. No stale
   press or duplicate write through window and row handlers. Keep existing draft selection precedence and Mac Copy
   routing. On Linux Ctrl+Shift+C copies the transcript. Plain Ctrl+C retains its editor and stop behavior.
2. Use the same machinery for Markdown table headings and cells in direct_agent/view.rs and transcript.rs. Map cell
   boundaries to existing explicit-cell spelling. Pan and reflow move geometry, never offsets. Clamp a drag onto a
   pinned heading from below to the start of the first readable body row, preserve heading origins and scrollbar
   ownership. No layout of offscreen rows just to highlight them. Preserve Copy table including ✓ Copied. No new scroll
   modes.

For both steps use actual painted text geometry in host_text.rs for hit testing and highlight. Reuse text layout and
link geometry where sound. A point maps through wrap, alignment, offsets and clipping into the displayed spelling, not a
fixed-width x division. Map painted bytes with directional isolates back to escaped HostSentence::shown_text, never raw
source or accessibility labels. Keep synthetic isolates out of copied text. Preserve grapheme clusters, RTL runs,
combining marks, the displayed spelling of tabs including cell escapes, emoji and wide glyphs. Clamp before and after
text and in row gaps consistently. Render just selected fragments behind glyphs, without changing shaping, wrapping,
colors of unrelated text or accessibility. Share one painted layout across both lookups. Keep the link registry and link
checks restricted to actual link targets. Reuse TextProbe geometry or its inner layout on mounted selectable text. Try
HostSentence range backgrounds first. Only add boxes for demonstrated shaping or RTL defects. Strip inserted
column-break marks as well as isolates in the mapping owned by host_text.rs. Drop it when retired. Avoid per-character
elements, full transcript reshaping, rebuilding a flat string on motion or scanning all cells each frame. Serialize
selected spans only when copying through components::write_clipboard.

### Stability and clicks

Keep the drag flag independently of span validity through click dispatch. Returning to the start or losing the selection
mid-drag cannot reactivate a click. Match consecutive presses to the same drawn content and location. Suppress selection
and copy on later clicks after activation, dismissal, movement or reveal in that series. Keep judging each file click
independently. Extend multi-click drags by the original unit, preserving the first unit. Each completed nonempty release
writes once, even on identical text. A triple-click may already have copied a word on the second release. No blank-space
copy. Clamp an active drag into blank space above the first row to its start. Ignore a press starting there.

Drop on a web reveal as on a fold. Keep the existing invalidation policy except for a true append into the last selected
row. Preserve the exact range without growing it only while the same item's displayed prefix through its end, cells and
character boundaries remain intact. Drop on Markdown reinterpretation or merging characters that invalidate the
boundary. Replacement and withdrawal always invalidate, even identical replacement. Test during drag and after release.
Keep whole visible escape tokens intact. Missing cells clamp at the end of the last explicit cell. Surplus lines behave
as prose. Don't add leading or trailing separators for untouched neighbours.

Reconcile matching feedback entries under the repository rules in the fixing PR, including
growing-reply-drops-selection-silently, trailing-work-heading-drag-click, trailing-upward-drag-misses-first-lines and
slipped-click-copies-whole-paragraph. Narrow unresolved cases, leave unrelated work alone. Check the parallel
user-experience-tweaks finding transcript-selects-whole-lines-only at delivery. No new scrolling behavior, raw tab
recovery, copy controls or settings.

Use the existing click guards in links.rs and the selection handlers in view.rs. Audit both release paths and the later
fold handlers. Preserve the existing 4 px drag threshold. Clamp below and above text to the appropriate end and in
padding to the nearest boundary. Don't reinterpret a click in blank space as text. Keep row, cell and display offsets
stable on resize. If a changed clip makes selected text unavailable, invalidate that range rather than copying invisible
text. Treat reflow separately from a change of spelling.

Keep the last visible text boundary of a folded row alongside its measured geometry, including rows since scrolled away.
Use the same clipping decision for paint and copy. Refresh it with the inputs that determine the cut. Never reshape
offscreen rows on pointer motion or Copy. If narrowing the pane cuts off a selected part, drop the selection. This does
not apply to shrinking a work-group summary, which remains one unit.

### Verification

Use the existing GUI harness with actual pointer positions, painted geometry and clipboard assertions. Replace whole-row
assumptions rather than merely deleting tests. Cover every gesture above, forward and reverse, cross-paragraph and
cross-table, wrap at two widths, long scrolled text, a link inside emphasis, an escaped control, mixed scripts and
emoji. Verify selecting “feature-sized PRs” in a long paragraph produces precisely that string without adjacent words or
a displayed 1m. Check one write on release, re-copy from the menu and shortcut, no accidental stop via Ctrl+Shift+C, no
write on stale release, no disclosure or fold after drag. Exercise appends and replacement between press, release and
Copy, virtualization, zoom and scrolling. Verify that each harness uses the shared behavior with synthetic rows. Select
across a clipped command, scroll it out of reach and Copy again. Expect identical text. Repeat after resize and check
invalidation if the cut moves into the selection. Test that a Mac activation click and the remaining clicks of its
double- or triple-click series select and copy nothing.

For cells Alpha | Beta | Gamma drag from before p to after Be and expect `pha\tBe` (literal tab), then reverse. Test row
transitions, empty cells, ragged rows, right alignment, pinned headings, clipped first/last cells, a panned table with
an intervening offscreen column, and Copy table after partial selection. Keep existing viewport work and link-probe
counters meaningful. Verify a long transcript stays bounded by visible layout during interaction and selected text at
copy. Include rendered evidence for partial fills in styled prose and a wrapped table. Use recorded focused tests,
platform checks and static checks per repository instructions. Report limitations and any unavailable platform evidence
honestly.

## Execution

Start in the checkout the session began in. Confirm its nearest worktree or jj workspace belongs to scode/farhelm before
writing anything. Stop on mismatch. Use repository-relative paths. Resolve log.md under the directory from
`cargo xtask records path plan/transcript-text-selection`. Immediately use agent-resumeable there, reading the existing
log in full and reconciling the claim, open PRs and latest decisions before continuing. Follow
`plans/.agents/executing.md`, "Executing one plan", including its independent resume check.

### Resource checks

After resume and before delegation use the scode-build-goal skill's scripts/watchdog resolved with realpath. Place
farhelm-plan-transcript-text-selection-watchdog.json in the executing checkout's parent directory outside the record.
Sample every 60 seconds with a --path for the checkout, home, system temporary directory, status directory and session
scratch. Restart the sampler with additional paths for worktrees and build directories on other filesystems. Use the
default alerts for less than 5 GiB free (a quarter of smaller volumes) or under both 10% and 20 GiB, and available
memory including cgroups below both 10% and 4 GiB. Expect a further alert on each quarter lost and on recovery. Record
all handles and paths in the log.

- **Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool, and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
  Every line either prints is a notification, and a quiet sample prints nothing. The observer reports `STALE` once the
  status file is two sample intervals old, which catches a sampler that hangs without exiting. Keep the two in step:
  whenever either is re-armed or restarted, stop the other and arm both again, observer first, then run `check`. An
  expiry notice is routine, not an exit; a monitor exit is a monitoring failure.
- **Codex.** Arm the observer, `watchdog observe --status <file> --exit-on-event`, and then the sampler, with the same
  arguments as in Claude Code, as two separate runs through the `skillette-codex-wake-on-exit` mechanism (load the
  `skillette` skill and follow that entry), then run `check` and keep working on the goal. The observer goes first
  because it relays only events recorded after it started. The sampler keeps sampling and never exits on purpose, so its
  run wakes the session only if it dies. The observer exits with status 10, printing the event, on the first event the
  sampler records after the observer started or on a heartbeat going stale (one already stale when it starts does not
  count). On that callback, acknowledge it and arm a fresh observer; after a `STALE`, also stop the hung sampler with
  `wake-on-exit stop` (which queues no wake-up), act on any alert in that run's `stdout.log` (it may have been unable to
  write the status file), and arm a new one; then run `check` and act. Stop this session's own runs only through their
  handles. The wake-up arrives when the current turn ends, and only an interactive session with a connected client
  receives it; a `codex exec` session uses the fallback below.
- **Acting on it.** A shortage (an `ALERT` or `WORSE` line, or `check` reporting a resource short) is an instruction to
  act, not to note: stop launching new delegates, remove gated worktrees and build caches the run owns, wait for or kill
  the delegate most likely responsible, and resume launches only once `check` passes again. When nothing the run owns
  can free enough, record the shortage in the log as a blocker; launches stay paused. A monitoring failure (a `STALE` or
  `ERROR` line, a monitor exit, or `check` failing on heartbeat age or an unreadable source) pauses new launches until
  monitoring is restored and `check` passes: restart a dead or hung sampler, after stopping a hung one (its Monitor, its
  wake-on-exit run, or the `pid` in the status file) so two never write the same status file. A sampler that dies again
  before writing a sample, or a source that stays unreadable after a restart, is logged as a blocker and not retried
  before the next natural boundary; launches stay paused. A `RECOVERED` or `FRESH` line needs nothing beyond that
  `check`. Run `watchdog check --status <file>` before every new workload launch, batched with other required
  observations, and at natural boundaries (a delegate returning, a PR finished, a handoff).
- **Verification.** In each session, before starting the real monitors, prove the mechanism on new throwaway status
  files in the scratch directory with `--interval 5`, run the same way as the real ones: a sampler run with
  `--synthetic-alert` delivers an `ALERT`; a sampler killed through the `pid` in its status file is reported as an exit;
  and a sampler run with `--stall-after 2`, watched by its own observer armed first, produces `STALE` within two sample
  intervals of the sample it missed. In Codex these callbacks, like the real ones, arrive at turn ends. Stop the
  throwaway runs afterwards.
- **Fallback.** When the harness has neither mechanism, or the mechanism fails verification, say so in the log, run the
  sampler as a plain background process, and rely on `check` before launches and at boundaries. Do not poll the status
  file on a timer, do not lengthen the sampling interval to save model turns, and do not count a process-exit
  notification as delivering intermediate alerts from a sampler that is still running. Without `deno` there is no
  watchdog at all, which is a dead monitor: launches pause until it is installed.
- **Lifecycle.** Record the monitor handles (Monitor task ids, or wake-on-exit run ids and directories), the status and
  watched paths, and the delivery mechanism in the log, and carry the watchdog's running state in every handoff note so
  a resumed session reconciles the existing monitors or restarts them. When the status file's heartbeat is still fresh
  at the start of a session, an earlier session's monitors are still running: stop them through the handles the log
  records where that works (a resumed Codex thread can still use its own), and otherwise kill the `pid` the status file
  names, before starting this session's own. Ignore callbacks from runs this session did not arm. A resumed session runs
  `check` before its first launch, because the sampler does not repeat an alert it already delivered. Stop the owned
  monitors (`TaskStop`, or `wake-on-exit stop`) when the goal is done.

### Delivery

Work in no-workhorse mode. Never load or follow scode-galaxy-brain or scode-model-routing. No delegation to weaker
models or lower effort. The resume, blocked-question and report readers, spec review and wording review required under
`plans/AGENTS.md`, "Sub-agents this file requires", and the designated PR review are exempt. Use separate workspaces for
concurrent writers. Use scode-harness-shellout for unavailable native reviewers.

Before any substantial departure or another round of repeated corrective reviews, give an independent fresh reader the
request, decisions, outline, diff, proposed change, reason and simpler alternative ruled out. Name a private findings
file and give this charter.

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

Remove unjustified complexity. Keep helpers within the outline and have them flag unapproved dependencies without
building them. Record consequential decisions with alternatives as DECISION in the log. Never ask in conversation.
Settle routine choices and log them. If scope, weaker guarantees, required evidence or authorization needs a decision,
finish independent work then block under step 10. Reviews do not authorize changes. Put follow-ups in the report.

Use jjstack on main@origin or this plan's resumed stack, per step 6. Use bookmarks
`plan/transcript-text-selection/<nn>-<short-name>`. Correct the original PR even on resume. Follow step 9 before each
push. Keep PRs draft through delivery. Never mark ready or merge. Do not edit plans, website docs or screenshot
scenarios. Follow AGENTS.md for validation, commits and changelog. Remove the covered TODO in the final code PR.

Before finishing each PR require one fresh-context Opus High reviewer. Supply the range, goal, private findings path and
verbatim test-authoring checklist where applicable. Review correctness, unhandled cases, invariants, acceptance
criteria, design fit, simpler approaches and idiomatic code. Write findings in descending severity with file, quoted
code, issue and smallest fix. Edit nothing else or VCS state. Address findings before proceeding.

Finish when every draft exists, meets the goal and latest Decisions and passes review. Complete step 11 for the whole
stack and delivery. Report what you learned, remaining selection limitations and how much of the history roadmap to plan
next. Leave the brief, Status, direction, decisions, Review of transcript-text-selection and new TODOs to plan review.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

### Must honor

- R-07RYQ, R-TVR0D, R-BHA03: copies hold the escaped spelling, never raw text or drawing-only isolates.
- R-V21EK, R-67S0N: keep each value's isolate and reading order. Tabs in table cells stay visible escapes.
- R-KB6F9: write only through `components::write_clipboard`. R-3FK26: clipboard failures stay silent.
- R-NFHM0, R-99F5K, R-M5XPE: a drag opens nothing, link clicks keep priority, and chat file clicks are each judged
  alone. Link probes stay limited to rows and cells with links.
- R-9AFFA: a selection measures nothing, ticks alone leave it intact, no `ShapedLine` per cell, and work stays bounded
  by the rows in reach.
- R-Q76YA: a press that can select holds the reader's place and hides the pill.
- R-W4Y0S, R-F20D9: folds and what a folded row shows are unchanged.
- R-6V6DF, R-RXA7R: later clicks of a series, and Mac activation clicks, act on nothing new.
- R-DBDAA: Ctrl+C keeps its stop behavior on Linux. The chat copy chord there is Ctrl+Shift+C.
- R-48XTJ: no per-harness branches. R-N40W8: a permission request's Copy still takes its raw text.
- R-BGGMT, R-BHMV9: leave the shared line layout, diff drawing, counting and reduction unchanged.
- R-5B6V2: replacement or withdrawal retires the selection, even if the text reads the same.
- R-6A50T: a fresh snapshot replaces the transcript, and no selection carries over.
- R-KJ5VF: every way to copy the selection gives the same text.
- R-BN9KY, R-569FE: copy only escaped displayed text, without the direction marks added for drawing.
- R-F64VS, R-4DGJ9: keep displayed text and the exclusion of reply ages. Record in `spec-lore/HISTORY.md` that the
  2026-12-30 answers supersede the December 21 and 26 exceptions for clipped folded lines and the December 29 inclusion
  of tool and turn times, approval waits and form ages. Update every rule that repeats them. Work-group headings keep
  their full summary including any time in the summary itself.
- R-5HAG9: no non-Rust runtime code in the app.
- R-Z6HX9: links stay inert on clipped folded lines.
- R-Z6HX9: no copy includes a hidden destination. Copy table and Copy link stay independent of the selection.
- R-Z6HX9: only fully visible table targets act, and a link moved under the pointer waits for pointer movement.
- R-PW8TS: hold every table's columns during a drag. One selectable heading. A drag onto a pinned heading goes no
  further than the first row below it. Vertical input never pans a table.
- R-3WY57: updating an age alone leaves the selection intact. Keep timing on screen. Apply the folded clipping rule
  below.
- R-Z2PG9: withheld Codex text is gone from selection and copy in the same update.
- R-MQKCY: a closed recording never copies its instruction or path.
- R-P2FZ3: hold the reader's place during a drag. Claude and Codex reasoning only as supplied summaries.
- R-N40W8, R-YC4WY: the request bar and open form keep their own copying and selection.
- R-ATSYP, R-0HQSX: editor copy and stop keys are unchanged, and an ended session's transcript can still be selected.
- R-D132T, R-TASG4, R-8NRAE, R-VW7J4, R-Y6G4A, R-MMYJW: terminal selection, copy and link clicks do not change.
- R-3FK26, R-SPM3V, R-4YZ96: clipboard failures stay silent and copying never blocks the window.
- R-KB6F9: every transcript copy is counted, so it cancels an older pending file copy.
- R-7KPFS, R-BHA03, R-V21EK: select and copy the escaped spelling only, without isolates, and keep reading order in
  right-to-left text.
- R-ZXHK1: the highlight color comes from theme tokens.
- R-5AS7H: Copy table still says `✓ Copied`, whatever is selected.
- R-WZMRH: the surface stays uncached and notifies itself.
- R-VE9DD: use the real text system for wrapping, truncation and glyph position tests.
- R-C65ZF: preserve Mac Edit menu Copy throughout the surface with the existing editor priority.
- R-CZFGC, R-G9KB0: act on the frame shown. Abandon a held press on tab switch or when parking the surface.
- R-Z6HX9, R-NFHM0: hover and the right-click menu leave selection alone.

### Must change

Edit summary and detail with the behavior in the same PR. Update module comments, enforced_by tests and the
corresponding product and module spec-lore histories. Record the maintainer's choices below. The remaining edits follow
from the nine agreed gestures.

Lead R-Z6HX9's copy summary with “Copying gives the selected part of what the surface shows.” Lead R-NZ6AQ with “Select
displayed text between character boundaries and copy its escaped spelling through a tracked clipboard write.” Keep Mac
editor priority, then apply the two passages below. Keep the table, append and invalidation exceptions in both the
summaries and details.

- In `crates/gui/farhelm-grid-model/CONTRACT.md`, name the direct-agent pane as a consumer and record the shared
  separator contract (new ID at implementation). “Terminal and direct-agent double-click share one exported set of word
  separators. Changing it changes both.” Only the separators are shared.

- R-Z6HX9 (CONTRACT/direct-agents.md) and R-NZ6AQ (direct_agent/INTERNALS.md). Current: “A folded row copies its whole
  summary line with long paths still shortened, even where the pane's edge cuts it.” “A work group's row always copies
  its whole summary, also where a narrow pane shows a shorter one, and nothing the group holds.” “Select whole rows and
  copy displayed sentences”. Replace the whole-row and clipping clauses, including the exception about escaped text past
  the edge, with the approved text in both rules:

  > Select displayed text in a folded row by character. Omit the clipped tail and the pane's cut mark. Keep shortened
  > paths as shown. Work-group headings select and copy as one full summary. Never include hidden bodies.

- In both rules replace “Selection keeps stats and visible times other than a reply's age” and equivalent language on
  folded counts, timing and settled forms with the approved wording:

  > Select and copy the displayed text without separate status or time labels, including on settled forms. Work-group
  > counts remain part of the summary.

  A heading's own words, including `Worked for 48s` or `3 reads · 1 failed · Turn 48s`, are its summary. Keep it intact.
  In both details omit separate line and edit counts, status, waits and times. Keep time in the text itself, as in a
  recording or `Turn complete · 4s`. Only the outer work-group heading is atomic. Select an inner exploration heading by
  character. Remove the old requirements to append stats and times and consult the draw clock for separate labels. In
  R-NZ6AQ replace “The row of a settled form (R-YC4WY) copies what it shows, folded or open, with its age” with “The row
  of a settled form (R-YC4WY) copies its selected text, folded or open, without separate status or time labels.”

- R-F20D9 detail. Replace “counts as cut for its links and its copy” with “counts as cut for its links”. Keep the
  accessible name complete.

- R-Z6HX9 and R-NZ6AQ. Replace “copy the displayed spelling across all columns, including those outside the viewport”
  and its module counterpart “Use R-Z6HX9's table spelling across all cells, including offscreen ones” for selection
  with “Copy the selected portions of the first and last cells and all explicit cells between them in reading order,
  including those outside the viewport. Inside one cell copy only the selected text.” Keep tab and newline spelling,
  explicit empties, surplus lines and independent Copy table. Replace “An open row copies its content” with “An open row
  copies just the selected text.”
- Direct-agents product part, new gesture promise (none today, mint an ID at implementation). “Drag to select displayed
  text by character in either direction across wraps, paragraphs and cells. Double-click a word. Terminal word
  separators end it, so hyphens stay inside. Double-clicking a separator selects only that character. Whitespace selects
  nothing. Triple-click a logical line or table cell. Finish a nonempty selection to copy it once and keep it
  highlighted for Copy. A drag never acts as a click. A click that acts on a control or link takes precedence and later
  clicks in that series select nothing. Preserve the selected text through reflow and output appended after it. Drop it
  on replacement, withdrawal, clipping away selected text or changes to rows above it except a new work-group summary.
  Also drop it on folding, unfolding, address reveal, a replacement snapshot or the pane going inert. Never copy stale
  text.” Include the exceptions in R-Z6HX9, click priority, pinned heading, selection lifetime and clipboard details
  from this goal.
- R-NZ6AQ detail replaces “selection is by whole rows, by index into the view's cached rows” with “Anchor and moving end
  each identify a cached row, a text within the row and a character boundary in its escaped shown text.” Keep tracked
  writes, snapshot and stale checks. R-9AFFA and R-NZ6AQ currently drop on covered row edits. Add “An append to the last
  selected row preserves the span if item identity, displayed text through the end, cell boundaries and both character
  boundaries remain intact. Replacement or withdrawal still invalidates it even when spelled identically.”
- R-NZ6AQ and R-9AFFA summary and detail. Qualify reflow and clock stability with the same rule. “Reflow, clock updates
  and appends below leave the selection intact unless a folded row's cut moves into selected text.” A wider timer can
  take space from the title. Test both sides of that boundary. Add to R-9AFFA detail “Keep the visible end of a folded
  title with its measured height, even out of view. Refresh it when the cut can move, including when time changes width.
  Paint and copy agree without laying out rows on pointer movement or Copy.” Keep only the text offset alongside height.
  Retain no finished frame layout or GPUI layout ID. Align the module comment in `geometry.rs`.
- R-NFHM0: replace “The press also starts a row selection” with “The press can start text selection. Later clicks only
  select on unchanged text if earlier clicks in the series took no action.” Qualify “Only a row or cell that holds a
  link gets a probe” to “Only linked text gets a link probe. Selection may use the same painted layout for all visible
  selectable text. Drop it when no longer painted.” Preserve a completed selection “while its text stays the same” under
  the same append and invalidation rules. Keep hover and link safety.
- R-PW8TS: “ends at the first row below it” becomes “ends at the start of the first readable row below it”. “while rows
  are being selected” becomes “while text is being selected”. Align the summary to “a drag onto it from elsewhere
  selects only to the start of the first readable row below it”. In R-Q76YA and R-9AFFA change “A press that can select
  rows” to “A press that can select text”.

Update tests in the direct_agent module including tests.rs and
tests/{tables,work,reach,bottom,web_menu,questions,strip,rendering}.rs as applicable. Keep explicit tests for clipped
content and status omission, full work counts, early link disclosure, stale drag suppression, timers, and editor copy
priority. Preserve dedicated raw permission Copy. Rename the tests that expect a whole cut drawer or copied times and
update all their enforcement references, including R-P2FZ3.

### Concern checks

Desktop only. No wire, durable state, running host, installer, updater, CLI, harness-visible change, network,
credential, trust, consent or destructive action. No per-harness dispatch. Clipboard writes are immediate and tracked.
The press owns the gesture through release, so it cannot overlap a link or fold action. No new modal or asynchronous
operation. Follow plans/.agents/executing.md step 11 for the whole-stack spec review and
.agents/spec-compliance-review.md “Repeating a review”. Block for any unlisted rule change requiring the maintainer.

## Release note

No release note needed.
