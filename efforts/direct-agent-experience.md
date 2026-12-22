# Make a direct agent turn easy to follow

Status: paused

When I return to a session, I want to see what the agent is doing, who needs me and how long I've been waiting. Start
with Antigravity (ACP). Once the basic experience works there, add direct Codex support to the same surface. Keep the
existing terminal modes available. Claude Code informs design decisions only. A direct Claude Code integration and child
conversation history are out of scope.

See the [direct Codex design](#direct-codex-design-ahead-of-the-ui-refresh) for the proposed integration and the checks
to repeat after the visual redesign.

Use [the animated turn](https://snippets.scode.org/s/agent-turn/) as the visual target for the direct-agent pane. The
decisions here take precedence over the demo. Keep pinned children deferred on Antigravity and omit child history. The
recording, example agents and timings are illustrative.

## Visual redesign before Codex

**Resumed 2026-12-21.** In real use, two short exchanges were dominated by turn labels, a protocol notice, the dictation
instructions and three copies of a long audio path. The transcript and timing plans delivered the interactions. Their
tests didn't establish whether the conversation looked like the proposal.

Plan all three pieces in one sitting. The layout establishes the visual target. The voice work needs information that
today's prompts don't retain, while reply formatting can proceed without it. Give each its own plan and make both
follow-ups depend on the layout with `(after …)`. Carry the visual target and comparison below into each goal. The
maintainer wants the whole phase to run without intermediate visual sign-off. Don't hold a plan for a layout review.
Have the reviewers compare the rendered result with the mock and correct discrepancies as the work lands.

### Conversation and activity

- Match the mock's terminal pane, excluding the replay controls. Give each prompt a subtle full-width tint, a strong
  leading mark and breathing room. Let the reply stand out. Separate exchanges more than adjacent lines within one. Keep
  the monospace grid. Make secondary text quieter through weight, size and spacing while keeping it legible.
- Pin the [current activity line](#pinned-turn-spinner) above the editor, with plan progress and elapsed time. Keep
  reply ages and durations visually aligned with what they measure. Keep the frozen duration on a quiet completion row.
  Drop redundant turn dividers and the repeated “turn N done” header. Keep cancellations, refusals, limits and recovery
  states unmistakable.
- A folded thought or tool gets one visual line even with a long title. Make disclosure obvious. Nest expanded output
  under the action with an indented rule. Use restrained color for changed lines and a clear failure marker. Follow the
  [command folding decision](#command-folding) below. Preserve access to the full retained details and scrollback.
- Retain the quiet experimental notice (R-X7A0R). Handle the documented session information update quietly at its source
  so new turns don't show `unhandled session_info_update`. Preserve notices for genuinely unknown updates (R-GB1W8),
  older history, actionable errors and lost-output warnings.
- Separate the composer and its hints from the conversation with thin rules. Check the transition from idle through
  listening and upload, including the meter, timer and input picker. Keep the exact approval and draft usable together.
  Preserve the existing approval safeguards and dictation send policy.

### Sent voice prompts

- Show a sent recording as one expandable prompt, e.g. `Voice prompt · voice-1.wav · 0:06` when duration is known. Put
  the generated instruction and full attachment path inside. Keep the user's own text visible. Fold only what Farhelm
  knows it generated. Never guess from a filename or matching prose. Leave the editable draft and the prompt sent to the
  harness intact.
- Plan for the origin of the generated instruction and the recording duration to survive queueing, retraction, recall,
  reattachment and supervisor restart. Today's prompt records contain only text and attachment paths. Check protocol and
  checkpoint compatibility. Show edited instructions and anything of uncertain origin in full, including older or
  replayed prompts without that information.

### Formatted replies and paths

- In the attachment row, tool title and reply, shorten long paths in the middle to keep the filename visible. Preserve
  the full text on expansion. Don't infer that a relative path and a file URI refer to the same file.
- Show Markdown quotes, emphasis, code and links readably, including the agent's quoted interpretation of a recording. A
  compact label can disclose the full target. It can't open a hidden destination. Keep `file://` links inert. Preserve
  existing checks on fully displayed web addresses and file paths, escaping and copy of visible text (R-Z6HX9). Keep
  approval details exact throughout.

### Tables in replies

**2026-12-22.** Asked which plans landed in the last 24 hours, Antigravity sent a perfectly usable four-column Markdown
table. Farhelm styled the links and code but drew the pipes and separator as text. A long summary wrapped back under the
timestamp. I want to scan down the plan names and across to the corresponding PRs, even in a narrow pane. **Keep the
grid at every width.** Wrap within cells first. If readable columns no longer fit, scroll the table sideways, all
columns together. Never turn rows into vertical lists of fields.

Try the [animated table comparison](https://snippets.scode.org/s/reply-tables/). Toggle sticky headers partway through a
table, try the narrow pane and stream a reply. The browser mock uses illustrative data and preset column proportions.
Judge actual scrolling, wrapping and links in the desktop app.

Plan this as one follow-up after command folding and the spinner. Use the same assistant text for live Antigravity
replies, replay and later direct Codex sessions. Leave the agent instructions, tools, protocol, stored text and ordinary
PTY terminals alone.

#### Recognize the table

1. In the desktop direct agent transcript, recognize a block within a single reply before styling individual lines
   (`reply_into` in `transcript.rs`). Use the [GFM table syntax](https://github.github.com/gfm/#tables-extension) for
   the header, matching delimiter row, optional outer pipes, escaped pipes and column alignment. Respect quote
   boundaries and keep fenced code literal, including Markdown examples. Only assistant replies qualify. Leave prompts,
   thoughts, shell output and permission details alone.
2. Retain source ranges and one selectable logical row per header or body row. Share column geometry across those rows
   in `view.rs`. Reuse the existing inline styles, escaped host text and link handling per cell.
3. Require an unescaped table pipe on each body line (an outer pipe counts, even for one column). A completed pipe-free
   line ends the table even without a blank line. Pad missing trailing cells. Show an overfull line literally in place
   across the pane and continue with the same columns on the next valid row. These departures from GFM keep prose out of
   the table and surplus cells visible. An incomplete header or delimiter stays text. Don't join across a tool, a reply
   boundary or missing history. Never drop the tail of an interrupted answer.

#### Fit the table to the pane

Use the transcript font, a bold header, a quiet rule below it and subtle separation between logical rows. Keep the reply
mark and age in their usual places once per reply. No box around each cell. For example, a narrower rendering of two
rows from the reported case might look like this (illustrative widths).

```text
Landed (PST)  Plan                    PRs            Summary
──────────────────────────────────────────────────────────────────────────
12-21 23:46   direct-agent-           #5896, #5898   Draw links and quotes
              readable-replies                       in replies and shorten
                                                     long paths
12-21 19:52   direct-agent-turn-      #5887, #5888   Match the pane to the
              layout                  #5890, #5893   animated proposal
```

- Measure styled, escaped display text with the actual font and available width after gutters, gaps and timing. Start at
  natural widths. Protect short values such as dates and counts. Let lists wrap between PR numbers and long identifiers
  break at separators before squeezing prose. Wrap prose at words and split an unbroken token only at grapheme
  boundaries. A single long URL shouldn't dictate the width of every row.
- Give each column a minimum useful width. As a starting point try 12 monospace cells for long identifiers and 20 for
  prose, capped at natural width. Tune against the scenes below. When the minima don't fit, keep them and let the table
  overflow locally. Use the
  [Codex sizing approach](https://github.com/openai/codex/blob/rust-v0.179.0/codex-rs/tui/src/markdown_render.rs) as a
  reference. Its vertical fallback is expressly out of scope.
- Keep header and body on one horizontal offset per table. Support a trackpad, a draggable scrollbar and keyboard access
  on Mac and Linux. Show a directional cue on each side with more content, including midway down a tall table. Keep the
  cue clear of text. Keep the scrollbar reachable at the lower edge of the visible part of a tall table. Support
  Shift+wheel for a mouse. Leave frozen columns and a separate expanded view for later.

**One vertical scroll.** Add a sticky header row last, so it can be dropped independently. Once the header reaches the
top of the visible transcript, keep the column names there, aligned with their cells even while panning. The bottom of
the table pushes the header away with its last row. Skip sticking if the header would crowd out the body. Reserve no
extra space. Never pin the reply mark or age. Keep one logical header for selection, copy and accessibility. Don't let a
covered link respond through it.

The transcript owns vertical motion everywhere, including over the header, cells and scrollbar. No inner vertical
viewport, pause at table boundaries, scroll snapping or click to enter or leave. A predominantly vertical gesture with
slight sideways drift should coast straight through. Pan only on deliberate horizontal input. Never turn leftover
horizontal motion into vertical motion or let momentum move the next table.

#### Keep the reader's place

Show the header as soon as the delimiter line is complete. Show incoming cell text as it arrives. Size from the header
and first three complete valid rows, then hold widths through the rest of the stream. Use the same sample for replay.
Bound the measurement sample by bytes too, without cutting off displayed values. Don't resize on partial rows, during a
selection drag or merely because the reply ended. A late outlier wraps. Reuse unchanged rows and measurements. Keep work
bounded for very large tables and avoid allocating a dense rectangle for sparse input. On resize or text size change,
recompute the layout and clamp the offset. A sealed reply and the same retained text on reattach must produce the same
layout at the same width.

Keep following the bottom if already there. Otherwise hold the first visible logical row below any sticky header and its
position through reflow. Horizontal scrolling neither resumes following nor moves adjacent tables. Keep selection across
appends below it. Rewrapping and replacing delimiter syntax with a rule don't count as new output. Retire table state
when its reply goes away. Identical tables must scroll independently.

#### Input and copy

- Preserve the editor's Shift+Tab route to Transcript and Shift+PageUp/PageDown. Give a wide table an accessible name
  and keyboard access through the shared focus and scroll components. Left and Right pan only the focused table. Keep
  the editor's arrows for editing. Expose headers with cell values in reading order. While the table has focus, Up,
  Down, Page Up, Page Down, Space, Home and End still scroll the transcript. Specify this exception to the shared
  sideways stop in R-2ZY9Q and the transcript tab order in R-7Q1B1 with the change. Leave other stops alone. Keep
  Transcript nearest the editor among transcript stops. Return focus there if a focused table goes away. Never take
  focus on arrival. Keep the focused row clear of sticky content.
- Keep link checks and disclosure (R-Z6HX9) inside the cell. Never join targets across cells. A drag, a clipped target
  or content moving under a stationary pointer must never open a link. Test again after panning and after revealing a
  destination. Invalidate stale hit targets and hover checks on pan or reflow. Keep file URIs inert.
- Normal selection copies whole logical rows including offscreen cells. Separate displayed values with tabs and rows
  with newlines. Omit padding, rules and soft wraps. Preserve escaped text, visible labels and existing timing behavior.
  Offer a whole-table copy as tab-separated text once complete, accessible by keyboard as well as pointer. Include
  headers and all retained rows, omit reply metadata. Keep tabs and line breaks within a cell visibly escaped. Copy only
  displayed values, including the label of a closed link. Use the tracked clipboard path. Specify these distinctions in
  the copy rules (R-Z6HX9, R-NZ6AQ) as part of the work.

**Later improvement, outside the first table plan.** Offer a separate Copy Markdown action that explicitly includes link
destinations, even those behind closed labels. Preserve source syntax and escape unsafe characters visibly. Test with a
misleading label and an undisclosed destination. Keep ordinary copy unchanged.

#### What the prototypes settled

**2026-12-22.** These were isolated experiments with constructed inputs. They settle how to start. Desktop integration,
actual links, keyboard navigation, performance and physical trackpad momentum still need checking.

- **Keep rows in the transcript.** In a headless Linux GPUI 0.3.12 window, nesting horizontal overflow inside vertical
  overflow moved both offsets by 45 pixels on a vertical event and another 40 on a horizontal one. Restricting both axes
  still let two pixels of sideways drift through on a 60-pixel vertical scroll. With flat rows clipped and shifted by a
  shared X offset, all 18 synthetic vertical steps matched with sticking on and off, including reversal and push-off.
  Panning at the limits left Y alone. A simulated resize with explicit anchor correction kept the same row three pixels
  from the top. Use one clipped rectangle for sticky paint and hit testing. In the experiment an overlay at the viewport
  origin used unscrolled header and last-row bounds plus the transcript offset once. Clamp the top to the last row's
  bottom minus the header height as the table leaves.
- **Choose the axis per event.** Over overflow try `abs(dx) > 1.5 * abs(dy)` for intentional pans. Drop incidental Y on
  those events even at the ends. Otherwise route vertical motion normally and ignore drift. Convert Shift+wheel once,
  only if it hasn't already become X. Gesture phases aren't reliable across platforms. Remember only the X owner across
  a burst, never capture Y. Compare against ordinary transcript rows too.
- **Scan only the table syntax locally.** In 12 Rust examples, `pulldown-cmark` 0.13.6 with tables and offsets kept
  surplus text in the row range but omitted excess cell events and absorbed pipe-free prose. A 10,562-byte sparse input
  with 512 columns and 2,000 body rows produced 263,170 cell starts for 2,512 explicit cells. These are counts, not
  timings. Keep explicit ranges, split at pipes after an even backslash run, map decoded escapes back to source bytes
  and reprocess the terminating line. Omit implicit trailing cells from copy. Copy an overfull line as one escaped
  literal line.
- **Freeze the sample.** Try the [width and streaming study](https://snippets.scode.org/s/table-widths/). Across seven
  examples at every integer width from 32 to 145 the allocator respected its budget, never shrank a column as space grew
  and ignored late outliers. The plans example needed 57 cells minimum and 105 unwrapped. At 80 it gave the columns 11,
  19, 10 and 32 plus eight for spacing. Start with six cells per column, twelve without a nonempty sample. Keep a list
  item together. Cap natural widths at 256 cells. Distribute spare space in fixed order up to natural widths, two units
  for prose to one elsewhere per round. These are adjustable defaults. Use shaped text in the app.

#### Evidence to bring back

Recreate the 15-row reply with a simulated agent, introductory prose, four PR links in one cell, inline code, italic
review notes and a trailing paragraph. Compare before and after in the desktop renderer at normal width, at 720×560 with
the sidebar open and at larger terminal text sizes. Show natural fit, wrapped fit and overflow scrolled both ways. Check
row tracking, edge cues and the last column midway down the table. Record a continuous scroll down and back through two
tall tables with prose between. Compare sticking on and off, including a tall wrapped header. Keep it only if the
transcript follows the same motion throughout the gesture, including momentum, slight sideways drift and reversals, with
no jump, stall, duplicate heading or hidden content at either boundary. Test the vertical keys at both ends of
horizontal travel and resize until overflow disappears.

Split the stream inside the delimiter, an escaped pipe and a link. Append an unusually long final row while reading
above the bottom. Exercise cancellation, resize, two identical tables, replay and a history cut. Check actual clipboard
contents, keyboard reach, pointer hit testing and selection. Include wide characters, combining marks, misleading
controls, malformed rows, shell pipelines and fenced examples. Verify large and sparse replies stay responsive and all
retained values remain reachable. Record the comparisons and any deliberate differences in the report.

### Command folding

**2026-12-22.** In RC.9 a short question left several screens of command output between the prompt and the answer.
Antigravity can report a completed tool without a documented process exit code. Each such command stayed open with up to
12 lines of output. This decision supersedes the expanded default in the audit and earlier reviews below.

- Keep a command open while it runs. Once the tool reports completion, fold it to one line. Show the command, duration
  and output count where available. When the exit code is missing, show `exit unknown` without a success mark. Only a
  documented zero exit with successful completion warrants a success indication.
- Keep reported failures, nonzero exits, refusals and cancellations open. Missing completion evidence after a gap
  doesn't count as completion. Never parse the title or output for status, even a line saying the command exited with
  code 0 (R-K9N6P).
- Manual choices win over these defaults. Keep the retained output available on expansion. Apply the same defaults on
  replay and preserve the reader's scroll position.

Update R-F20D9 with the implementation. Compare the Command stage with compact output on and off in the
[animated example](https://snippets.scode.org/s/turn-spinners/). Include several long completed commands without exit
codes followed by a reported failure in the desktop comparison. Only the failure should start expanded.

### Repeated subagent calls

**2026-12-22.** A parallel review filled the pane with two runs of ten identical `tool Run invoke_subagent` rows, each
showing `0:00` and no detail. Keep the thinking update between the runs so you can see when the agent decided to do more
work. Aim for this when both runs finish.

```text
▸ 10 calls · Run invoke_subagent
▸ thinking: Scaling verification across the remaining compliance shards…
▸ 10 calls · Run invoke_subagent
```

Count calls. One invocation can take several prompts (see [what the hooks add](#what-the-hooks-add)). Finishing the call
tells us nothing about how many children started or whether they're still working. Keep pinned child status separate.
Don't sum durations or show a row of zeroes.

**Proposed grouping rules**

- Fold two or more adjacent completed generic calls in one turn when their full titles are identical and nonempty and
  they have no body or locations. Compare the original titles before shortening and escape them for display. Count
  retained calls once each, regardless of updates. Never parse a title for a tool name or infer an outcome from it
  (R-K9N6P). This also handles a renamed tool. If the harness supplies a documented operation identity later, consider a
  friendlier label such as `10 subagent calls`.
- Leave singletons alone. Keep running, failed, refused, cancelled and uncertain calls separate. A different title, an
  approval, a thought, any other intervening row or a history gap breaks the run. Keep actionable details visible.
- Reuse the read/search group interaction. Opening the count shows each original call with its own duration and drawer.
  Preserve manual choices and the reader's place as calls finish, history trims or the viewer reattaches. Check the
  example above live and on replay, then fail a call in the middle and verify it stays visible.

R-P2FZ3 currently limits grouping to reads and searches. Update it and R-F20D9 alongside the behavior, preserving
R-W4Y0S. Check the reported shape against the retained call fields before settling the empty-detail test. If a row only
looks empty because the view omits something, account for that explicitly before grouping it.

### Pinned turn spinner

**2026-12-22.** Use [option A, pinned above the editor](https://snippets.scode.org/s/turn-spinners/). In RC.9, the pane
can look idle both immediately after Enter and after a thinking update. Keep one compact line outside the scrolling
transcript with a teal dot spinner, the current action and elapsed turn time when known. Use this line for the running
turn's existing header information, including plan progress. Don't repeat the action or clock at the top of the pane.

- Show the spinner with “Sending” as soon as the user submits an idle prompt. Hand off to the running turn without a
  blank interval. A queued prompt doesn't start a new clock or replace the current activity.
- Keep the spinner moving between events, including while a thought is folded, while a tool runs and while reading
  earlier output. Animate locally without adding transcript rows, moving the scroll position or announcing every frame.
  With reduced motion, keep the label and clock visible with a static indicator.
- When the turn needs an answer, replace the spinner with a steady waiting indicator. Keep the request, voice controls
  and draft accessible. Resume motion when work continues. Stop on rejection, completion, cancellation, failure or
  disconnect. On reconnect show activity only from current state.

Reconcile the sticky header in `CONTRACT/direct-agents.md` and R-F20D9 with this placement during implementation. Check
motion in the running desktop pane. Hold back the first update, pause again after a thought and scroll a long command
offscreen. A still image can't establish that the indicator keeps moving.

### Redraw CPU on long conversations

**2026-12-22 (added during `direct-agent-pinned-spinner` review, updated during `direct-agent-reply-tables` review).**
Every 4 Hz redraw currently rebuilds the entire direct-agent conversation, even for content scrolled out of view.
Measurements during `direct-agent-pinned-spinner` (in an optimized build with debug checks on) put the main thread at
72% of a core at 400 entries and 98% at about 8,000 entries even without moving dots — which also forced the spinner
down from 10 Hz to 4 Hz. Measurements during `direct-agent-reply-tables` (optimized build, rough under host load) showed
that Markdown tables amplify this by roughly 3× compared to the same text without a table: one redraw took ~26 ms for a
40-row table (8 ms plain text), ~129 ms for 200 rows (44 ms plain text), ~0.86 s for 2,000 rows (0.27 s plain text), and
~0.58 s for a mostly empty 512-column × 2,000-row table. Because the whole conversation redraws whenever anything
changes (including the 4 Hz spinner), a table stays that expensive for as long as it remains in the conversation even
after you scroll past it — causing scrolling stutter at hundreds of rows and falling behind during turns at thousands.
Rendering a single conversation should not consume that much CPU. Keep this inside the effort so we design a real
architectural fix for direct-agent conversation redraws (covering both long plain transcripts and large tables, while
preserving screen-reader accessibility rather than dropping it behind a naive cache wrapper).

### How to judge the result

At planning, save fixed reference frames from Prompt, Thinking, Approval, Voice + approval, Failure, Edit and Reply. Use
the command folding defaults above. Antigravity shows only available edit details and has no pinned children. Identify
any required changes to the transcript defaults and startup rules (R-F20D9, R-0STE1) before execution.

Start the layout plan with reproducible scenes in the real desktop renderer using synthetic data. Capture the current
pane before changing it. Reuse the scenes across plans and for future visual regression checks.

1. Recreate the reported case. A typed “Testing, testing.” gets a short reply after a long thought and two reads. A
   voice prompt follows, then a read of a deeply nested WAV and a reply containing a Markdown file link and quote.
   Include the routine session update. At a glance the reader should find both prompts and answers. Expand the audio row
   and verify that the original instruction and path are still available.
2. Recreate the mock's busy turn with supported events. Capture thinking, overlapping tools, grouped reads, an approval
   with a draft and recording, a failed command, an edit and the final reply. Check the transition back to idle, a
   reconnect and the aged reply. Look for jumps, clipping and controls obscuring the conversation.

Each plan must show the affected scenes before and after alongside the reference frames at comparable pane widths.
Include a normal window and the 720×560 minimum. Inspect the rendered result for hierarchy, contrast, spacing and
density. Exercise transitions in the app with a simulated agent. Stage recording states for screenshots and reserve real
microphone checks for macOS. Record the comparison, where to see the images and deliberate differences in the report. A
passing layout test or an updated screenshot baseline alone cannot establish visual fidelity.

Once all three pieces land, show the combined result to the maintainer for tweaks before planning direct Codex. Check
the remaining live behavior with opt-in as described below.

## What the turn should feel like

- Keep the flat terminal layout, local editor and streaming replies. Show the current operation on the
  [pinned line](#pinned-turn-spinner). Prefer a concrete action over an older progress report. Only say “Thinking” when
  reported. Fall back to “Working” when that is all we know. Show plan progress when supplied.
- Group consecutive reads and searches and [repeated empty tool calls](#repeated-subagent-calls). Show live command
  output, apply the [command folding defaults](#command-folding) and show small diffs inline. Keep the command, paths
  and available details accessible. Respect manual folds, selection, copying and scrolling back through output.
- Show reply age by default, with exact local time on hover. Distinguish that from elapsed turn, operation, subagent and
  approval wait times. Freeze durations on completion. Include waits in turn time and count parallel work once. Preserve
  timestamps across reattachment. Omit unavailable times. Never date replayed history by when it was loaded.
- Pin active subagents above the prompt. Give each a stable row with the assignment, latest known action, state and
  elapsed time where available. If space runs out, prioritize agents needing attention and offer the rest through a
  count. Keep confirmed background work visible after a parent reply. Leave a compact record at the delegation point
  only if the harness reliably links the two. With just a child ID and root, use a stable neutral label and record
  completion where reported. Never match by timing or order. No child transcript collection, polling, replay or
  drill-down.
- Keep the exact approval request and the draft visible together. Attribute a request only when its source is known.
  Keep voice controls above the editor without hiding approvals or pinned work. Coordinate with the separate voice
  dictation work, which owns when dictated text goes into a draft for review and when it can be sent automatically.

## Constraints for every plan

Apply R-K9N6P in INTERNALS.md. Cite the provider's documented contract for each dependency in the plan. Recheck the
versions and modes being targeted. Leave a feature out if it requires guessing. No Farhelm-generated summaries,
including calls to another model. Show progress or reasoning summaries supplied by the harness. Formatting a reported
action, counting reads and displaying elapsed time are fine.

Every plan, including work specific to one harness, must say what changes, if anything, when applied to
[Codex app-server](https://developers.openai.com/codex/app-server/) and the
[Claude Agent SDK](https://code.claude.com/docs/en/agent-sdk/typescript). For example, a Codex thread can outlive a
delegation call and a Claude task can report progress without a new assistant message. A harness might provide a stable
child identity without a role, or tool activity without a summary. Keep capability decisions in the harness integration
(R-48XTJ). Let shared UI consume the capabilities and the events actually supplied for this session. Support richer
features independently. Missing detail must neither disable unrelated features nor produce fake progress. After a gap,
distinguish unknown state from idle, success and failure.

## Evidence and open questions

In isolated trials with Antigravity CLI 1.6.1, the parent sent thought chunks and tools. The delegation tool finished in
about a tenth of a second while the child worked for roughly another twenty seconds. Even advertising the
[ACP subagents capability](https://agentclientprotocol.com/protocol/v1/subagents) yielded no child announcements. That
capability is optional. Never equate a successful spawn with a finished child, or use a parent reply to infer that
children stopped.

[Antigravity ACP hooks](https://antigravity.google/docs/ide/extensions/acp/) and the
[hook field reference](https://antigravity.google/docs/hooks/) are promising. A workspace hook saw separate conversation
IDs, a common root, child tool activity and a child Stop. The parent reported Stop with fullyIdle false. The apparent
link from the spawn result to the child ID was inside free text. Do not parse it. Can we identify children reliably
without pairing them to a specific assignment? Can we distinguish concurrent and nested work, reused children, stale
events after restart, and requests needing user input? Which facts survive reconnect? Keep optional activity reports
separate from authority to approve or control a session.

Check that any hook documentation applies to the CLI running in ACP mode. R-C30Z4 rules out persistent hooks, workspace
trust setup and a Settings switch. Keep the checkout untouched (R-GQKEJ). Only a protocol permission request puts the
session in Waiting (R-CGZ9J). Raise any proposed exception with the maintainer before planning it.

## How far to plan

The first Antigravity round below has landed. The visual redesign above is next. The later review decisions supersede
the original sequence where they differ.

Start the first planning round with an audit of the existing Antigravity adapter against R-K9N6P. In particular, the
adapter cites observations or assumptions for mid-turn prompts (R-7SXR6), Guarded mode IDs and how to detect a
permission bypass. Check resume, configuration and instruction delivery too. Record evidence and gaps here. Bring
unsupported behavior to the maintainer before changing it. Don't build new work on those assumptions.

In the same sitting, plan the transcript and timing changes separately. Make work that depends on an audit finding wait
for its resolution, or leave that dependency out. Order the plans if they share rows or replay changes. Include the
approval and draft layout in the transcript work.

Voice layout changes must wait until voice dictation lands. If the dictation plan is still queued, put
`(after voice-dictated-prompts.md)` on the queue entry for any plan that changes the voice layout. Split that work out
if the rest of the transcript can land independently.

The subagent investigation can proceed independently. Both investigations deliver documented findings and open questions
in this brief for maintainer review. Neither authorizes changes to the adapter or hook setup.

Next, plan pinned rows for what the investigation establishes. If there's no documented way to identify active children,
keep the delegation call visible as a tool and bring the gap to the maintainer. Bring any new installation or
configuration requirement to the maintainer too.

With opt-in for live trials, reassess on a real Antigravity turn with parallel work, a failed command, an approval and a
reconnect. Check that a reader can tell what is current and what needs attention even when optional signals are missing.
Resolve material gaps with the maintainer before calling the experience ready. Then plan direct Codex launch,
interaction and recovery against the documented app-server interface, followed by the richer activity it can supply.
Revisit the split once the shared surface exists. Do not require Antigravity to match Codex.

## Direct Codex design ahead of the UI refresh

**2026-12-21.** The maintainer wants this design work in parallel with the visual redesign. Keep the implementation out
of the queue until we've seen that work together. This section is a proposal for later planning. It neither changes the
product contract nor assigns work to an existing plan.

Decisions from the maintainer:

- Use the host's normal Codex setup. Defer sign-in and OAuth work in Farhelm.
- Enter steers an active turn immediately. The same turn and elapsed clock continue.
- Guarded keeps terminal Codex's automatic reviewer. Offer human review separately.
- Start fresh or resume a thread created by Farhelm's direct Codex driver. This supersedes the earlier decision to
  accept ordinary Codex IDs. No external import, terminal-to-direct conversion or thread browser. Keep child history,
  generated summaries and undocumented interfaces out of scope.
- Verify and use the documented experimental opt-in for manual review. Decline unclear grants.
- Warn and ask before resuming a thread with an active goal.
- While showing Waiting, protect confirmed background work from idle suspension and unconfirmed Restart.

See [what the Codex probes established](#what-the-codex-probes-established) for results against three releases. The
parts most likely to change the scope are [startup and project trust](#launch-and-authority),
[resume and goal consent](#opening-the-connection), [approval details](#requests-that-need-a-person) and
[which children we can see](#pinned-subagents-without-child-history). Settle those before promising parity with terminal
Codex. The [turn walkthrough](#one-turn-from-the-editor-to-completion) and
[recovery cases](#reconnection-cancellation-and-replacement) describe what the shared surface needs.

### Evidence and what still needs proving

Use the [app-server guide](https://learn.chatgpt.com/docs/app-server) for behavior and the CLI's published schema for
message shapes. At capture, `codex --version` was 0.179.0. Its default `codex app-server generate-json-schema` bundle
matched the
[release schema](https://github.com/openai/codex/blob/rust-v0.179.0/codex-rs/app-server-protocol/schema/json/codex_app_server_protocol.schemas.json)
byte for byte. The
[release notes for the protocol](https://github.com/openai/codex/blob/rust-v0.179.0/codex-rs/app-server/README.md) cover
live resume, managed approvals, trust and provider admission. Also check the
[configuration reference](https://learn.chatgpt.com/docs/config-file/config-reference) and
[CLI releases](https://github.com/openai/codex/releases).

I compared the default schemas at 0.174.0, 0.177.4 and 0.179.0. They agree on the presence of `expectedTurnId`,
`clientUserMessageId`, `excludeTurns`, child parent IDs, both collaboration item types and `localAudio`. That's a sample
across the support window (R-J5SR4), not proof of runtime delivery. Refresh it when planning. Generate again with
`--experimental` to identify gated fields. The CLI calls app-server experimental even though the interface is
documented. Default to `experimentalApi: false` except on verified manual-review connections. A generated type can still
carry an explicit experimental warning. Don't depend on it to make an ordinary session safe.

In particular, on 0.179.0 the default command approval schema omits `availableDecisions` and `additionalPermissions`,
even though the rolling guide discusses them. Child filters on `thread/list`, named permission profiles on start,
forcing history mode, collaboration-mode selection and managed human checkpoints also need special treatment. A field in
a newer build doesn't establish that an older build sends it. If a documented action can't be represented faithfully,
refuse that action and explain why. Don't parse an error sentence, output, display name, process listing or vendor
database to fill in the missing fact.

### What owns what

Keep terminal Codex intact. Add a distinct experimental structured launch, proposed as **Codex (direct)** with
`codex-direct` as its machine name. The existing `codex` selector still means the terminal. The user can have both open.
They share model families and the Codex mark. They don't share a running agent, a transcript or a way of finding a
conversation.

| Owner                                                           | Work to plan                                                                                                                                                                                                                                                               |
| --------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `farhelm-proto` launch, launcher, session launch and agent kind | Add distinct durable launch and runtime identities. Update every exhaustive decision, built-in list, labels, capability, permission and model mapping. Old serialized Codex still means terminal. Validate new requests at both ends.                                      |
| Helm launch composition and agent requests                      | Resolve host, directory, checkout, wrapper, environment, permission and model choices once. Show the resolved values on the agent approval card. Keep host policy and authorization on the helm.                                                                           |
| Supervisor `agent_kind`, launch shim and service core           | Select a direct driver, construct the child and adopt it on supervisor restart. Keep the host process, launch generation, cleanup and session store authoritative. No screen reader, terminal injection, report pin, vendor-file locator or Farhelm-installed Codex hooks. |
| Supervisor `direct_agent`                                       | Add a sibling of the ACP driver behind `DirectAgentDriver`. Wire both `new_driver` and `restore_driver`. The driver consumes lines, viewer actions and supplied time and produces effects. No network or filesystem work in the reducer.                                   |
| Existing agent host and direct runtime                          | One private stdio child per session. Keep pipes, process ownership, journal, input positions, checkpoint writes, bounded transcript, status and viewer fan-out. No new agent-host wire or shared daemon assumed.                                                           |
| Direct stream and desktop                                       | Project typed items, controls, pending decisions and children into the existing pane. Preserve the terminal tab beside it, selection, copying, accessibility and key handling. Keep vendor JSON out of the GUI.                                                            |

Inventory all decisions reachable from `LaunchHarness::AntigravityAcp` **and** terminal Codex. The former finds
direct-only assumptions, the latter finds Codex-specific features a new variant could silently lose. Check
`crates/farhelm-supervisor/src/agent_kind/mod.rs` for the ownership map (R-48XTJ). Include launch search, keyboard
shortcuts, held selections, recents, templates, quick launches, settings, defaults, model refresh, marks, tooltips,
experimental notices and help. Exercise CLI list, create, initial prompt, `--conversation`, info, clone, inherited
spawn, Restart with, Replace, stop, delete and notifications. Remove hardcoded Antigravity wording from shared direct
surfaces. A command template can't declare a direct harness (R-YHNGN). Keep `farhelm agent prompt` disabled.

Check provisioning for local, SSH, sandbox and container destinations. Reuse the Codex installation, version and
endpoint policy. Don't require ACP, a second binary or a desktop-local Codex on behalf of a remote host. Shell tabs
remain ordinary PTYs. Preserve managed checkout setup, branch choice, launch approval, environment billing consent,
inheritance and idle suspension. A running turn, unanswered request or known active child must participate in the same
host lifecycle decisions as other work. Check those decisions separately from UI status.

### Launch and authority

1. Resolve the same session cwd, login environment, session variables, executable and wrapper prefix as a structured
   Codex launch. Preserve the destination's trust decision on every path (R-3WWNF, R-ZTZX0). A user asking to resume an
   ID grants no additional trust.
2. Target `codex --no-daemon app-server --listen stdio://` under that wrapper (R-RA9ED). No PTY, shared socket, remote
   app-server, arbitrary Custom flags or terminal resume arguments. Keep setup output off protocol stdout. Verify flag
   placement, paths with spaces, wrapper failures, cleanup on stop and no orphaned commands.
3. Use explicit documented start/resume fields for policy, cwd and model. Don't copy terminal hook or trust-bypass
   flags. Resolve trust and endpoint configuration before opening the thread. App-server rejects the terminal
   `--profile` mechanism. Use the documented, deprecated `-c` options only where supported, with the restrictions in
   [the launch probes](#launch-probes). Scope R-T7RS3's file handling to launches that accept profiles. A thread
   override applied after project configuration loads is too late to protect startup.
4. Test in fresh isolated homes with an untrusted project, a trusted project overriding settings, symlinked cwd,
   worktree, project hooks and managed requirements. The release guide's no-marker trust exception doesn't promise that
   starting inside a repository leaves trust unchanged. Verify both loaded settings **and** lasting side effects. Do not
   silently trust a checkout, suppress vendor checks or run a project hook before permission. If there is no supported
   way to honor the destination policy, block that launch path and bring the choice back.
5. For a configured Farhelm endpoint, preserve provider ID `farhelm`, tokenless behavior and the existing
   environment-only bearer reference. Never put a token into argv, a protocol trace, profile, error or snapshot. The
   rolling guide describes a mismatch error when the configured provider differs. The release README says the saved
   provider wins over the default. Before resuming, compare the provider from `thread/read` with the one the launch
   intends. Refuse a difference and name both. Check the result too. A provider mismatch, missing definition or policy
   conflict is a visible refusal. Never send the user's prompt through another provider to make resume work. Matching
   provider IDs alone don't prove matching endpoint URLs. Check project overrides and provider precedence without
   sending data to a fallback. Distinguish `modelProviderMismatch`, `modelProviderNotConfigured` and
   `modelProviderPolicyConflict` by structured error data. A bare `-32600` doesn't identify any of them.
6. Respect the existing instruction pointer switch, blocked-agent instruction, user-provided extras and their order
   (R-ANJE2, R-035YF). Keep existing developer and project instructions. Use the documented `thread/inject_items`
   operation once on the new root, as described in [instruction delivery](#instruction-delivery). Never replace
   `baseInstructions`, impersonate a user or synthesize an extra first prompt.
7. Codex owns sign-in and credentials on the destination. Use the normal authenticated installation or configured API
   provider. If needed, `account/read` with `refreshToken: false` distinguishes missing required OpenAI authentication
   from a provider requiring none. Don't require a ChatGPT account for a custom endpoint. Keep identity and token
   details out of the transcript. On expiry, stop sending, preserve the draft and explain where to authenticate and how
   to retry. No Farhelm login, token import, refresh service, OAuth callback, credential forwarding or home sync. A new
   sandbox doesn't inherit a desktop subscription. Recheck the guide's **Auth endpoints** restrictions for the intended
   distribution and deployment before shipping. An existing login doesn't settle permission for a new client, commercial
   product or hosted service.

### Opening the connection

Speak newline-delimited UTF-8 JSON over the child pipes, using the app-server envelope without ACP's `jsonrpc` member.
Send one `initialize` with honest client name, title and Farhelm version. Select `capabilities.experimentalApi` once by
reviewer mode. Keep attestation off. Wait for the matching result, send `initialized`, then issue requests. A connection
is a new process stream, not every viewer attach. Never initialize a still-running process again on supervisor adoption.

Keep client request IDs distinct from the server's request namespace, even when both sides choose 1. Preserve string
versus numeric IDs. Keep a bounded table of outstanding methods, targets and generations. A reply consumes exactly one
entry. Notifications have no id. Process server requests while awaiting replies. Unknown notifications don't change
authority. Unknown requests get an appropriate error. Reject ambiguous envelopes and invalid IDs. Avoid unbounded
logging of stdout, stderr, tool payloads and configuration. Bound each wait for a protocol answer, with separate
treatment for a human decision and a long-running turn. The driver has no clock of its own. Check runtime wakeups for
deadlines even when stdout is silent. A timeout on a mutation is an unknown outcome, never a retry cue.

| Operation        | Request and result                                                                                                                                                                                                                                                                                      |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| New              | `thread/start` with `ephemeral: false`, cwd and launch settings. Validate the returned thread, policy and provider before accepting input. Capture the root from the correlated response. A `thread/started` notification alone can name a child.                                                       |
| Resume by ID     | Accept only a current root from a matching durable Farhelm direct launch on this host. Reject an unknown ID before any Codex lookup. Check metadata and goal, then use `thread/resume` with that ID and `excludeTurns: true`. Reject a different identity, incompatible cwd, child or ephemeral thread. |
| Restart          | Use the captured root in a fresh process, same cwd and kind. Follow the existing confirmation and failed-start rules. Restart with may change launch choices. Plain Restart preserves settled choices. No replay of an initial prompt.                                                                  |
| Reattach         | Serve Farhelm's bounded snapshot, `ReplayComplete`, then live updates. No Codex resume, new prompt, command rerun or fresh timestamp.                                                                                                                                                                   |
| Replace or clone | Follow the existing fresh-launch and confirmation rules. Don't reuse a conversation just because model, host or directory matches. Deleting a Farhelm session never issues `thread/delete` or archives Codex history.                                                                                   |

Use the existing session capture as the proof of origin. A typed ID can only select a captured root that would also
qualify for Restart. Check it on the supervisor, including for CLI, template, agent and Restart with paths. Don't trust
the caller's assertion of origin, Codex's `source` or the mere existence of an ID. No separate registry of past
conversations. A cleared or deleted session doesn't leave an import route. Keep terminal Codex unchanged.

Use `thread.id`, never `sessionId` (shared across a tree), `forkedFromId`, a rollout path, title or `turn.id`. Keep
Farhelm's own session and launch generation separate. Honor the 128-byte opening ID limit. A new thread can exist before
there's a persisted conversation to resume. The release README explicitly says an unused thread may not survive restart.
Neither a live `thread/read` nor `ephemeral: false` establishes persistence. Distinguish an active binding from Restart
eligibility. Refuse missing or ambiguous identities. No silent fresh start. Check for a known live owner before allowing
a second writer, including terminal Codex. The protocol gives no general cross-process lock. Explain the limitation for
an external client editing the same conversation.

Before resume or Restart, use `thread/goal/get` on the captured ID. A cold resume started work without input in the
probe. On an active goal warn that work and spending may resume before the first prompt. Ask on the owning helm,
including on an agent-initiated launch. Bind consent to the host, thread, goal and current launch. Recheck after the
user answers. A changed goal requires a fresh decision. Declining leaves the current session intact. Don't mutate the
goal. Use a metadata-only check before stopping an existing run. If the goal state is unknown, warn and require
confirmation as well. A read followed by resume can't exclude an outside writer.

### Permission choices before the first prompt

Keep the helm's existing policy for who may launch with fewer protections, confirmation banners, remembered choices,
template overrides, clone and Restart with. Propose a separate **reviewer choice within Guarded** rather than treating
manual review as Custom or YOLO. Carry it through persisted launch, preview, approval and settings. Use the same RPC
controls on new, resume and clear.

| Choice                     | `approvalPolicy` | `approvalsReviewer`          | `sandbox`            |
| -------------------------- | ---------------- | ---------------------------- | -------------------- |
| Guarded (default)          | `on-request`     | `auto_review`                | `workspace-write`    |
| Guarded with human review  | `on-request`     | `user`                       | `workspace-write`    |
| Explicitly authorized YOLO | `never`          | No automatic reviewer needed | `danger-full-access` |

Manual review means a human answers the requests Codex raises. It doesn't imply asking for every read or write. Farhelm
must never implement auto-review by approving requests itself. Project trust, sandbox access and reviewer selection are
separate. Check effective `approvalPolicy`, `approvalsReviewer` and the full returned `sandbox` (including writable
roots and network) against allowed settings. Validate `thread/settings/updated` as well. A named profile, external
sandbox or legacy projection which can't establish the intended protection needs a specific decision. No falling back
from automatic review to manual or vice versa without telling the user. On unexpected widening, withhold prompts and
grants, latch the unrestricted warning where applicable and contain active work. An interruption request alone doesn't
establish containment. Reconcile with R-3CZP5 and host approval rules before enabling the path. A managed denial must
never be bypassed.

While automatic review runs keep the item pending. It doesn't need the user's attention. The release schema marks both
`item/autoApprovalReview/started` and `item/autoApprovalReview/completed` unstable. Don't require them or infer a
reviewer from silence. Show an explicit decline separately from command failure and keep it open. Use a supplied,
displayable reason when available. Keep warnings and strict review requirements visible. Offer to steer or Restart with
manual review. Don't replay the command or call `thread/approveGuardianDeniedAction`. An interrupted turn can be the
result of repeated denials even without a separate error event. Name the cause only on explicit evidence such as
`tooManyDenials`. Don't label every interruption a user cancellation.

### Models, effort and other controls

Use the helm's Codex catalog for launcher names, family resolution, stale templates, agent CLI and validation. Don't
silently replace it with whatever a remote host reports (R-N4N6K). After initialize, page `model/list` for the selected
provider. Check advertised visibility, model wire name, supported reasoning efforts, defaults and input modalities.
Distinguish catalog aliases, model IDs and the value accepted by `turn/start`. Keep the provider default when the launch
selection is blank. A missing list mustn't make a valid default-only provider unusable. Surface a named choice that the
provider rejects or replaces. Never guess capabilities from a model name.

Use `thread/start` or `thread/resume` for the model. There is no top-level effort field there. Test the documented
configuration key `model_reasoning_effort` and check returned `reasoningEffort`. The supported turn overrides are
`model` and `effort`. They set future defaults. Don't send them on a steer. Treat `/model` and `/effort` changes without
a documented immediate settings RPC as explicit **next turn** choices. Show pending separately from active, retain
through queueing, settle from confirmed thread settings, handle `model/rerouted` separately and don't persist an
optimistic choice as accepted. If a change cannot be confirmed, show that and preserve the last settled state. Check
what happens to a pending selection on rejection, restart, retraction and clear. Reconcile the timing of acceptance with
R-A6JEC. Don't start a dummy turn just to change a setting.

Keep Farhelm's slash menu and its origin labels. Don't advertise terminal slash commands as app-server commands.
`thread/compact/start` is a candidate for an explicit compact action later. Compaction preserves the thread. Skills may
eventually use `skills/list` and typed skill input. Defer skill browsing, shell escape, review mode launch, fork,
rollback, thread management, goals, plugins, MCP setup, account screens and service-tier controls. Surface meaningful
events from configured tools even without controls for managing them. Don't expose arbitrary `command/exec`, `fs/*` or
configuration writes through a remote agent message.

### One turn from the editor to completion

Keep the existing queue at the host. Extend the boolean `SessionMeta.mid_turn_prompts` into a behavior the client can
display and the driver enforces. There are three distinct cases: wait for the turn, split at a prompt (Antigravity
today), or steer in place. R-ATSYP and R-S4ME6 need a Codex exception. Don't change the other two.

1. Accept a launch prompt once after configuration. On ordinary Enter while idle, send `turn/start` with the root ID and
   ordered `input`. Correlate the returned turn and `turn/started` regardless of order. Start one display turn, never
   two. A pending start serializes later submissions until the actual ID is known.
2. While running, Enter immediately sends `turn/steer` with `expectedTurnId` equal to the active turn. The returned
   `turnId` must match. Echo one user message inside the same turn. Keep tools, plan, cancellation target and clock.
   Serialize rapid steers in submission order. No new `turn/started` is expected.
3. Offer an explicit **Queue** action. Keep one host queue with two delivery intents. Keep order within each. Explicitly
   queued work stays queued across steers. A steer is intentionally earlier than that queued work. A submission intended
   for a particular turn must never silently land in its successor. Show whether input is sending, held for the next
   turn, accepted or rejected.
4. Use `clientUserMessageId` to correlate `userMessage.clientId` where supplied. Check its echo on start, steer, history
   and reconnect. It isn't an idempotency guarantee. A stale steer may race completion. On definite rejection keep the
   text and attachments recoverable with an explicit send-as-new-turn choice. On unknown delivery warn and reconcile.
   Don't resend or match on text. Two identical prompts are legitimate.
5. Escape on an empty editor retracts the newest still-queued prompt first. Respect draft, menu, IME, dictation,
   keyboard repeat and Ctrl+C rules. With no queued prompt send one `turn/interrupt` for the exact active pair. If the
   ID is pending, bind cancellation to that start. Cancel outstanding decisions for the target. The interrupt reply
   acknowledges the request. Finish on `turn/completed`, handling completion racing cancellation.
6. Terminate with the actual `completed`, `failed` or `interrupted` status. A final answer, usage update, tool exit or
   `error` with `willRetry` doesn't end the turn. Keep a terminal error visible even when there was partial output. Only
   drain eligible queued input after settling the prior turn and any unresolved blocking state.

Propose a Queue action beside Send with Ctrl+Enter while busy. Keep Shift+Enter for a newline. Hide Queue when idle.
While starting, bind Enter to that pending start. During a blocking decision hold the steer for that turn, following
today's approval rule. During cancellation or a known non-steerable turn keep the draft and offer Queue. If a held steer
expires or Codex reports `activeTurnNotSteerable`, offer recovery beside the prompt without overwriting a newer draft.
Escape retracts the newest held entry of either kind. A stale retraction never becomes cancellation.

Bind the submission intent at the viewer. Carry the expected run and observed turn through the helm to the supervisor
for cancel as well as send. Give each submission its own Farhelm ID before sending. Separate host receipt from Codex
delivery. Carry bounded dispositions by ID through checkpoints, queue events and snapshots. A retraction key can change
on adoption. It isn't the submission ID. For this adapter replace text matching, inference from a later receipt and
targetless cancellation (R-A70GF, R-HCKBW). Otherwise even a correct `expectedTurnId` can steer the wrong turn if the
supervisor picks the ID when input arrives. Use a local pending-start key before Codex has assigned an ID. Recheck queue
eligibility at dispatch. The schema contemplates `turn/start` adding input to active work. It isn't a documented
compare-and-start operation. Keep explicit queues on the host until confirmed idle. Never send a second copy if an
unexpected turn receives the first. Surface the discrepancy and pause automatic delivery. Show where the prompt landed
and verify settings independently. Label Queue as waiting for the current work to finish. It can't guarantee an
exclusive next turn.

A root turn can start without a submission. Give it its own clock, transcript and controls. Hold launch and queued input
until idle. While active without a reliable turn key, offer neither steering nor a guessed interrupt. Never assign an
unsolicited turn to a pending start by arrival order alone.

For example, a root starts T1, command C starts, the user steers twice, then explicitly queues Q. The first steer is
accepted. T1 completes before the second. Q can start T2 once T1 settles. A late T1 rejection belongs beside the second
steer, never in T2's draft. C can still report its result by its original key. A retry of the same command may ask
twice. Each approval has its own lifetime.

### Files, images and dictation

Keep uploads on the session host with today's chips, paste/drop handling, 32-attachment cap, cancellation, failure,
cleanup and queued byte limits. Build one `input` array from the original text and references. Use text with
`text_elements` as the schema requires. Preserve ordering and boundaries. Ordinary documents have no generic local-file
input variant. Pass their host paths as unambiguous text references, never as shell syntax or a claim that Codex read
them. Name the fallback to the user when the sandbox may not allow reads.

Check `model/list` for the effective model's `inputModalities` (`text`, `image`, `audio`). For supported models use
`localImage` and investigate `localAudio` for the existing WAV. Both take host paths. Confirm actual format, duration,
request size and sandbox behavior before enabling each. A path accepted by an SDK doesn't establish that the selected
model consumes the bytes. Check that an attachment belongs to this session and is the intended completed upload before
asking Codex to read it. Never dereference a path supplied by a reply, child or history as new input. Avoid sending the
same media twice. No new cloud file upload, external transcription or inferred voice text. If native audio is
unavailable, offer the existing explicit path-based workflow with its limitations or keep the recording in the draft.
Never silently discard it or submit the instruction alone.

Reuse the eventual voice origin and duration records. A `localAudio` item isn't proof Farhelm generated a preamble. Fold
only intact generated text, preserve mixed drafts and make recall text-only as the voice plan specifies. Never auto-send
into an approval or question. Check the upload race against draft edits, queued work, focus loss, clear, a different
turn and reconnect. A recording started for one conversation mustn't steer another.

### Rendering the stream

Use a run generation and `(threadId, turnId, itemId)` for live identity. Map to compact stable local keys. Keep an
item's original position and update it in place, including interleaved text. `item/started` establishes the initial
snapshot. Deltas extend that item. `item/completed` is authoritative, not another copy to append. Replace a differing
preview without appending duplicates or moving the reader. A late delta can't reopen a completed item. Completion
without a start can supply a result but no invented start time. Preserve the difference between absent, truncated and
empty content. The current append-only text stream needs an explicit plan for keyed correction and snapshot equivalence
before claiming this works.

| Evidence                                                                                     | Result in Farhelm                                                                                                                                                                                                                                                                                      |
| -------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `userMessage`, `agentMessage`, `item/agentMessage/delta`                                     | Reconcile the user's echo, stream commentary and answer blocks, style Markdown. Phase may be absent. An answer can precede turn completion. Don't turn a hook prompt or tool result into user speech.                                                                                                  |
| `reasoning.summary`, `item/reasoning/summaryPartAdded`, `summaryTextDelta`                   | Group by item and summary index. Show only provider-supplied summaries. Ignore raw reasoning content and text deltas. Show thinking on actual current evidence, working otherwise.                                                                                                                     |
| `turn/plan/updated`, plan items and deltas                                                   | Replace the checklist from structured steps. A plan's streamed prose is separate. Don't count lines in it as steps.                                                                                                                                                                                    |
| `commandExecution`, output deltas and terminal interactions                                  | Show command, cwd, latest output and accessible retained details. Use structured `commandActions` for reads/searches only where unambiguous. Don't reclassify a compound shell command from its spelling. Apply [command folding](#command-folding) using the reported status and optional `exitCode`. |
| `fileChange`, `item/fileChange/patchUpdated`, output and `turn/diff/updated`                 | Render typed add/delete/update/move and the actual patch. Keep apply output separate. Don't fabricate old/new file bodies from a unified diff or display the cumulative turn diff again as an edit. Proposed, applied and failed changes must look different.                                          |
| `mcpToolCall`, `item/mcpToolCall/progress`, dynamic tools, web search, image view/generation | Show bounded supplied names, progress, paths, outcomes and safe details. No automatic link opening, executable UI from tools, fetching remote resources or dumping binary/base64 data.                                                                                                                 |
| Hook, automatic review, sleep, review mode, compaction and limits                            | Report concrete activity and consequential warnings. Don't create a human approval from automatic review. Avoid raw hook payloads, duplicated lifecycle noise and fake progress. Usage, cost and quota displays can wait.                                                                              |
| Unknown item or method                                                                       | Preserve a bounded notice where relevant, keep the transcript usable, and disable any dependent inference. An unrecognized request never implies consent.                                                                                                                                              |

Check display restrictions before projecting a message. Honor `agentMessage.moderation.display` on recovered answers,
including hide and block. Don't leak withheld content through copy, search, accessibility or a stale preview. Verify
which streaming events are safe to render before completion. Never substitute raw response events for a missing message.
Test an asynchronous reply outside the normal foreground sequence.

Keep R-3WY57's supervisor observation clock for comparable live durations. Distinguish Codex seconds on turns from
milliseconds on item timestamps and durations. Don't assign observation time to replay. Preserve known ages through
reattach. Only adopt historical provider timestamps for a matching meaning. A thread's update time isn't a reply's last
text. Don't add parallel durations. Loss of timing evidence hides that duration. Keep the visual phase's contrast,
header priority, path disclosure, copy, selection, scroll anchor, accessibility and non-ticking announcements.

### Requests that need a person

Keep a bounded registry, separate from retained transcript rows. Key by process generation and the server's typed
JSON-RPC request ID. Preserve thread, turn, item, optional callback `approvalId`, exact action, options, arrival time
and displayed revision. The same item can request approval several times, including sandbox retries or subcommands.
Respond to the RPC ID. Never use the item ID as the callback. Check the active request again on the supervisor before
writing. The command's requested action can differ from a parent tool's summary.

Keep the exact request above the draft. Show the origin including a confirmed child, the remaining count and waiting
time. Present each distinct decision without moving the user's selected answer onto a replacement. Retain R-N40W8's 400
ms protection from actual presentation on the current connection, fresh press, full option visibility and draft-safe
keys. Recheck hidden tabs, reconnect overlays, modals, dictation and inactive windows against the open approval feedback
before depending on it. Timers and streaming output never arm an unseen action.

| Server request                                                                 | First supported behavior                                                                                                                                                                                                                                                                                                    |
| ------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `item/commandExecution/requestApproval`                                        | Show the exact command, cwd, environment and reason. Distinguish `writeStdin` from running a command. Offer valid one-time accept, decline and cancel where defined. Never substitute the old command for missing stdin or subcommand details. No persistent rules, session-wide allows or automatic amendments by default. |
| Same request with `networkApprovalContext`                                     | Network access only. Codex groups by host, protocol and port. The default schema gives us host and protocol only. Explain grouping and decline when the port or effective scope can't be established. Don't guess a default port.                                                                                           |
| `item/fileChange/requestApproval`                                              | Use the matching pending `fileChange` item for the full diff. Invalidate on patch change. Decline missing or incomplete changes and non-null `grantRoot`. The latter may grant session-long writes.                                                                                                                         |
| `item/permissions/requestApproval`                                             | Render the actual filesystem and network scope, including restrictions. Return only an explicitly granted subset with turn scope. Empty grant on denial. If exact scope can't be represented, grant nothing and say why.                                                                                                    |
| `item/tool/requestUserInput`                                                   | Experimental. Map local choices (wire options have labels and descriptions, no IDs) to answer strings under each question ID. Respect `isBlocking` and `isOther`. Refuse secret input for now. Never auto-answer, rely on deprecated `autoResolutionMs`, or answer via chat. A connector can ask for consent this way.      |
| `mcpServer/elicitation/request`                                                | Can arrive without a turn ID. For unsupported forms or URLs respond with `action: "decline"` and `content: null`. Don't improvise a browser, secret form or delegated login.                                                                                                                                                |
| Dynamic tool callback, attestation, external token refresh and legacy requests | Don't opt into these facilities. Return the documented negative result or unsupported-method error. Never run a local command or produce credentials for the server.                                                                                                                                                        |

Check each response against the version's allowed decision set. Don't infer additional privileges from a generic accept
label. Managed `humanCommand` requires an experimental capability. Without a capable client the release documentation
says the command is rejected. Show that limitation, never substitute auto-review. The default command request gives no
indication that extra access was omitted. We can't detect the affected subset. For manual review verify the documented
`experimentalApi` opt-in across supported releases, including `additionalPermissions` and `availableDecisions`. This is
a connection-wide change. Check other newly possible requests and notifications, and don't advertise
`requiredHumanApproval` implicitly. Verify a known expanded grant reaches the UI intact. If completeness or the allowed
decisions can't be established, disable command allows and explain the limitation before launch. Never approve an
incomplete fallback request in automatic mode either.

For unsupported questions, including secret fields, return a protocol error and show the consequence. The question
response has no decline variant. Verify how a failed callback affects the turn. Support ordinary questions once the
documented flow checks out, with `answers` keyed by question ID, each containing an array of answer strings under
`answers`. An asynchronous `agentMessage.questions` without a callback is readable content only. It can't create an
approval, an answer RPC or a blocking wait.

Once an answer is submitted disable duplicate input. Distinguish sent, confirmed and withdrawn. `serverRequest/resolved`
may mean somebody else answered or the server cleared it. It doesn't prove the user's choice ran. Reconcile races with
item completion, turn interruption, replacement and transport loss. Reject stale answers. Keep several prompts in a
stable order and advance only after retiring the displayed one. Time and notify each actionable wait once. A status flag
without a request can indicate waiting but can never manufacture a button. Propose Waiting for an actionable approval or
a blocking question. Keep nonblocking requests available without stopping input. Use existing sound preferences and
transitions (R-E7RV8). Keep automatic review out of Waiting.

### Pinned subagents without child history

A delegation call, the child thread and one run of that child have different lifetimes. Record a small current roster
with a stable thread key and a separate run or observed interval. Take the parent link from `Thread.parentThreadId`, not
the tree's shared session ID. Match only explicit edges from a known parent. A fork isn't a child. A send, wait or list
call isn't a new child. Keep unrelated threads off the surface.

The guide lists `collabToolCall` with a single receiver. The release schema uses `collabAgentToolCall` with several and
also defines `subAgentActivity`. Use the published schema for the fields it specifies. Don't infer delivery, order or
completeness from a type. Compare both native runtimes where `multiAgentVersion` is supplied. Pin only confirmed
delegations. For thread metadata require `source.subAgent.thread_spawn` with matching parent IDs. Review, compaction and
memory workers don't belong in the roster. Keep a bare activity event as parent activity until attributable. It supplies
a path usable as a label, no assignment or success verdict. Omit the action if no linked, user-facing progress is
supplied.

| Evidence                                                               | Safe use                                                                                                                                                                                                                                                |
| ---------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `collabAgentToolCall`                                                  | Use sender, receiver IDs, specific tool, prompt where appropriate and per-receiver `agentsStates`. Preserve a delegation record. A multi-target operation does not supply separate assignments. Completion of the call isn't completion of its targets. |
| `subAgentActivity`                                                     | Correlate the explicit agent thread ID and activity kind. A start, interaction, interruption or completion is evidence of that event. Don't count a second report of the same start twice or equate completion with success.                            |
| `thread/started`, `thread/status/changed`, `thread/read` without turns | Confirm a known thread, role, nickname and current state where delivered. Active flags distinguish waiting for approval or user input. Idle is not proof of a successful assignment. `notLoaded` is not proof of death.                                 |
| Root-visible request, state or progress with a reliable child link     | Attribute the action or decision and prioritize it. Never fetch child messages to fill a blank. Treat a status message as displayable only if documented as user-facing progress.                                                                       |

Pin live rows above the composer in stable order. Show role or neutral label, known assignment, latest supplied action,
elapsed interval and status where known. Prioritize waiting and failed work, use the mock's three-row target and an
accessible overflow count. Keep targets stable under the pointer. A confirmed child can remain active after a parent
reply. Retire completed intervals to their known delegation or to a compact event at the observation point. A later
follow-up can reactivate the same row. Keep interrupted, failed, unobserved and completed distinct. No child input,
cancellation controls, transcript requests, persisted child conversation history or local summarization. Don't collect
child messages just because a notification includes them.

The schema doesn't promise subscription to every child when starting or resuming the root. Demonstrate actual delivery
for parallel children, nested children, follow-up, a child approval and a parent that replies first. After a gap, mark
affected rows unknown. For previously known IDs try bounded metadata-only reads once per recovery, with explicit
authorization by ancestry. Discard unrelated metadata and previews. No blanket `thread/list`, child resume, repeated
transcript polling or experimental descendant filters. If reliable live state or recovery is missing, show only
substantiated activity and mark coverage incomplete. Don't leave a spinner running forever from an old spawn. Bring the
exact gap back before promising an exhaustive roster.

### Waiting and working at the same time

Carry attention and ongoing work separately through the direct stream, session listings, fresh suspension check and
supervisor consent check. The parent may have replied, one child may need an answer and another may be writing. Display
Waiting and the actionable request. Keep the sandbox awake and apply working-agent Restart confirmation (including
existing explicit confirmation preferences). A waiting-only session retains today's rules. Reconcile R-AM9XZ and R-ZHVGQ
for mixed activity. After a gap use the existing unknown-state safeguards until evidence returns. Don't treat missing
evidence as confirmed activity or a waiting-only state.

A command can also outlive its turn. Keep tracking it by ID after interruption and include confirmed running commands in
those checks. Distinguish a background command from an item whose completion may have been lost. Don't promise Escape
stops it. Individual background terminal management is experimental and outside this proposal. Explain the difference
between interrupting a turn and stopping the session.

### Reconnection, cancellation and replacement

The hardest case is a surviving agent process with a new supervisor. A viewer connection, the supervisor's connection to
its agent host and the child's stdio conversation can fail independently.

| Event                                         | Required outcome                                                                                                                                                                                                                                                            |
| --------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Viewer leaves, reconnects or helm restarts    | Work continues. Rebuild from one bounded snapshot with current items, roster, settings, queue, pending requests and clocks. Re-arm visible decisions. Don't repeat alerts or send input.                                                                                    |
| Supervisor dies between recording and writing | Restore protocol identity, pending operations and the write-ahead bytes. Reconcile host input positions. Replay only bytes the host didn't accept. Verify queued retraction and accepted clear before publishing them.                                                      |
| Supervisor dies after write but before reply  | Continue the same initialized stream. Replay the journal from the checkpoint and match the existing ID. Transport acceptance doesn't prove semantic acceptance. Don't retry a turn, steer, grant or clear on ambiguity.                                                     |
| Missing stdout, malformed or oversized lines  | Invalidate affected actions and times. Withdraw unsafe grants. Reconcile a known root through documented read methods. Reads cannot reconstruct an absent approval callback. If control state stays uncertain, stop sending and surface recovery rather than claiming idle. |
| Agent exits or stdout closes                  | Respect setup failure versus normal exit and the existing five-second broken-stream rule. Surface bounded, redacted diagnostics. Keep the transcript. Never switch automatically to terminal Codex or a fresh thread.                                                       |
| Restart or reopening by ID                    | New app-server, new request namespace. Reapply policy, validate provider, identity and settings. Leave shell tabs alone. An already running thread can resume with unfinished items. Ignore stale completions from the old generation.                                      |

For plain Restart with retained Farhelm history, carry it over the separator and mark unfinished old calls cancelled per
R-TK73X. Don't append the same history from Codex. No vendor history import. When reconciling missing root items, page
`thread/turns/list` for turn IDs and `thread/items/list` for detail. Summary pages omit delegation and tools. Keep page,
byte and time limits. Use only the matching backwards cursor in descending order. Merge by ID, including a repeated
anchor. Keep live decisions actionable during recovery. A resumed unfinished item may be sent as a fresh start with
accumulated text. A running command can complete without its start. Test both. Don't replay old waits, alerts or
automatic actions.

For `/clear`, keep the atomic discard and counts for queued prompts, even when the conversation switch is refused
(R-QHC43, R-BWGME). A ready idle root starts a **new persistent thread** with the same validated options and
`sessionStartSource: "clear"` where supported. Never resend an initial prompt. Hold new submissions during the switch.
Keep old and candidate IDs separate. Publish the new snapshot, replacement binding and fresh queue only after a
recoverable commit. Before commit a definite failure keeps the old identity and reports held input. On ambiguity don't
create another thread or deliver to either until reconciled. After commit ignore late old events and unsubscribe from
the retired thread. Unsubscribe is not cancellation. Never delete or archive the old conversation. Refuse the switch
while known work or unresolved decisions could be stranded. Keep Restart's refusal before viewer detach while clear
holds input (R-BWGME). Don't assume closing a root or interrupting the parent cancels its children.

The capture writer currently keeps the last ID when given no new value (R-K32D7). Give a successful switch a durable
state meaning **current thread, resume unconfirmed**. Withdraw the old offer everywhere, including the store, before
exposing the switch. A reboot mustn't resurrect it. Require documented evidence of persistence before promotion or raise
that missing guarantee when planning. Test immediate Restart, supervisor adoption and reboot between clear and first
input. Keep one-shot named selections separate from the previous capture.

### Storage and migration checklist

- Keep the agent-host contract intact. Check the direct stream, stored launches, checkpoint discriminator, protocol
  hello, viewer snapshots and versioned fixtures together. Use a distinct Codex driver tag. Old ACP checkpoints keep
  their own decoder. Refuse unsupported state without killing the surviving host. Bump the helm protocol for
  incompatible changes (R-Y8JWQ). Choose format numbers from main at execution, after the voice changes.
- Persist only bounded state needed to resume the same conversation. Include outstanding request types and IDs, prompt
  correlation, steers, selected and pending settings, clear state, item keys, request actions and options, child
  relationships and time evidence. Never rely on transcript retention for a permission decision.
- Verify the runtime's per-step outbound bound for pagination, concurrent cancellations and errors. Budget the current 4
  MiB stdout line limit, 16 MiB checkpoint slot, 2 MiB / 8192-event transcript, 4096-event snapshot and 16-prompt / 128
  KiB queue against actual encoded sizes. Exercise escape expansion, big patches, long output and page overflow. Shed
  history before control state. Refuse unsendable input explicitly. Don't lose approval details through a preview cap or
  a dropped update.
- On reconnect bind answer and retract keys to fresh viewer state. Test two simultaneous viewers or replacement
  attachments for duplicate decisions. Treat all remote strings, paths, role labels and Markdown as untrusted. Keep the
  helm's host isolation, link disclosure and redaction rules. No provider payload may initiate local file reads, browser
  sign-in, shell commands, network connections or credential transfer by itself.

### What the Codex probes established

On 2026-12-21 I ran the Linux Codex CLI at 0.174.0, 0.177.4 and 0.179.0 in separate scratch homes. Each app-server spoke
stdio to a test client and used a loopback [Responses](https://developers.openai.com/api/reference/resources/responses/)
provider. The provider returned scripted answers and tool calls. Codex itself handled configuration, prompt assembly,
approval routing, child agents, persistence and cold resume. No account, live model or Farhelm installation was
involved. These are observations to turn into regression cases. R-K9N6P still requires a documented interface and
meaning for every dependency.

To repeat, use an empty home, a scratch project with a repository marker, distinct developer instruction markers in user
and project config and another in AGENTS.md. Start a fresh process for each cold read. Make the provider record only
marker presence, request order and whether authorization was present. For the tests below, use the tool definitions that
the installed Codex sends to the provider. Don't hardcode them in Farhelm. No command needs to be approved.

### Launch probes

- On 0.179.0 `codex --no-daemon --profile NAME app-server --listen stdio://` failed before initialization. The CLI
  explicitly excludes app-server from the commands accepting profiles. All three accepted
  `codex --no-daemon app-server --listen stdio://` with separate `-c` arguments for `projects`, `model_provider` and
  `model_providers.farhelm`. Use the documented
  [configuration keys](https://learn.chatgpt.com/docs/config-file/config-reference) and TOML encoding. Never interpolate
  paths into shell source. The installed app-server help calls this mechanism deprecated. If it stops working, refuse a
  launch that needs these overrides.
- Explicit untrusted overrode a saved trusted project. The provider saw only the base instruction. With trusted
  selected, the request contained the project instruction and AGENTS.md marker, and the project effort was high. A start
  override of `config.model_reasoning_effort` to low came back as low and reached the provider. The user config file
  remained byte-for-byte unchanged. The untrusted warning explicitly exempts skills. This doesn't prove isolation or
  cover every managed setting, hook, worktree or symlink.
- **A provider name collision can send credentials to the wrong endpoint.** On 0.179.0 a project-level provider
  definition was ignored. With a user-level provider of the same name and a dummy `env_key`, overriding the URL and
  omitting the key retained the old key. The local server got an Authorization header. Passing the whole providers table
  also merged the old field. On a clean home the same tokenless launch sent none.
- For a Farhelm endpoint, check for a conflicting provider **before** applying the new URL in a process that could
  already be making requests. Use a separate unmodified configuration read on the destination with the same wrapper and
  trust constraints. Refuse a pre-existing conflicting definition, including inherited auth, headers, auxiliary
  endpoints and unknown settings that affect routing. Keep configuration local and out of traces, checkpoints and viewer
  messages. Verify the effective provider again before opening a thread. This assumes a stable user configuration during
  launch. If the preflight itself can't run safely, leave that endpoint path unavailable. Normal host Codex
  configuration needs no Farhelm provider override.

### Instruction delivery

On 0.179.0 setting `developerInstructions` on a fresh thread replaced the effective developer instruction. On resume it
didn't add the new marker to the next request. Reading `config/read` with cwd and composing the whole string worked for
a new thread, but that would make Farhelm responsible for reconstructing the right instructions on every path.

Instead, after verifying the new thread, call [`thread/inject_items`](https://learn.chatgpt.com/docs/app-server) with
one Responses message, role `developer`, and one `input_text` block containing the Farhelm instructions. Wait for
success before releasing input. All three releases delivered the original marker and the added marker together. The
added marker survived process replacement without reinjection. It didn't create a user message. A fresh child without
inherited history didn't receive it. Don't promise instructions in every child.

Record completion with the root binding, including the disabled case. Repeat for a fresh `/clear` root only. Never
blindly retry an ambiguous injection. Withhold the launch prompt and report uncertainty. A fresh root that hasn't run
can be abandoned explicitly. Treat this as persistent conversation context. Reopening the thread elsewhere can carry it
along. Turning the switch off prevents new injections and cannot erase old instructions. Explain that consequence and
reconcile R-ANJE2 and R-035YF before shipping. Keep secrets out. The protocol doesn't promise that this survives
arbitrary compaction.

### Turn and recovery probes

- Two overlapping `turn/start` calls returned the **same turn ID** on all three versions. A late steer failed with
  `-32600`. On 0.179.0 a valid steer returned the original turn and the user items carried the supplied client IDs. Use
  the queue and stale-target rules above, including for identical prompts.
- `thread/goal/get` returned an active goal before resume in a new process. All three started generating automatically
  after resume, before any user input. Consent and provider checks must precede the RPC. A separate no-goal read
  returned null. Don't treat an error as null.
- On 0.179.0 an unused root disappeared on cold read. A root with just an injected instruction was readable after
  process exit across the sample. Don't inject a dummy message to force storage. For a new root with no accepted work
  keep resume unconfirmed. Before replacing a running process verify a candidate from a separate cold metadata read,
  checking the exact ID and host context. A later failed resume still fails visibly. Never revert to the pre-clear ID.
- On 0.179.0 `localAudio` accepted a one-second silent WAV. The provider received text saying the audio was omitted and
  no audio bytes. The model didn't advertise audio in this configuration. Keep the draft on unknown support, even when
  the RPC would succeed. Positive audio support needs a capable provider.

### Child and approval probes

- With the first multi-agent runtime, two parallel spawns on 0.179.0 supplied distinct receiver IDs, prompts and
  `pendingInit`. One child finished before the parent and one after. Sending a follow-up reused the ID. The send result
  still described the previous completed run before the next child turn started. Don't retire a new interval from that
  snapshot.
- With `multi_agent_v2` enabled on all three, two spawns produced separate `subAgentActivity` items with paths and IDs.
  A follow-up produced `interacted` and another turn on the same ID. Child turn events and parent completion items both
  arrived. Count each interval once. The activity item itself completed well before the child. No separate assignment
  text came with it.
- Child status can arrive before the parent has announced the receiver. Hold bounded provisional state keyed by thread,
  without message bodies. Resolve ancestry using metadata. The v2 spelling is
  `source.subAgent.thread_spawn.parent_thread_id`. Don't depend on a child `thread/started`. In both runtimes the parent
  stream carried child items, so filter before transcript storage. Cold root summary pages omitted collaboration, full
  pages retained it. A metadata read of a known cold child returned `notLoaded`. The experimental descendant filter also
  returned unloaded metadata. It isn't necessary for live pins and doesn't restore a lost live state.
- A child requested approval for a harmless escalated command after the parent replied. The child had
  `waitingOnApproval`, a callback with its own thread and turn IDs and a resolution notification. Cancelling interrupted
  that child turn. The parent had already completed. Never discard a child request on root completion or let it
  authorize a root action.
- For that command all three builds offered one-time accept, a policy amendment and cancel. They didn't offer decline.
  Restrict the UI to the intersection of supplied and supported choices. When approval is unsafe and decline is absent,
  cancel explicitly and explain the interruption. On 0.179.0 even the default connection included `availableDecisions`
  despite its absence in the default schema. Don't depend on that. The tested command requested escalation, not a
  granular extra grant. Keep the documented opt-in and withhold grants whose full scope can't be verified.
- Automatic review produced review events and additional provider requests without a human prompt. The scripted reviewer
  returned no valid affirmative decision. The command was declined. That verifies routing, not reviewer quality,
  successful execution or sandbox enforcement. The Linux host warned about missing namespace support. No shell execution
  or real-account billing claim follows from these probes.

### What to settle before scheduling

Refresh the design once the combined Antigravity pane is visible. Run the same example through both adapters on paper
and with fixtures. Include a voice prompt, steering while a command runs, a child waiting on a decision, a lost viewer,
a failed command and a late final answer. Check the actual keyboard bindings, transcript grouping, truncation and
timestamp placement against the landed UI. A capability absent on Antigravity should leave no empty row. Check the same
design against Claude Code's parent tool links and permission callbacks without adding a Claude adapter.

I'd plan the following together as separate pieces once the contracts below are settled. The separation matters because
we can prove that a conversation survives a supervisor upgrade without waiting for a particular model to spawn a
subagent.

1. **Establish the supported configuration.** Use the probe outcomes as regression cases. Check for release drift since
   the sample. Start with the normal host provider. Keep explicit endpoints behind the collision check and granular
   approval allows behind evidence of complete scope. The remaining work is to verify those limits through Farhelm's
   actual wrapper, host and persistence paths. Bring back any change in authority, billing or where a prompt goes.
2. **Make one complete conversation work.** Land the host boundary and persistence first, then exercise new sessions,
   captured-ID resume and Restart through the actual session controls. Include input, safe request handling,
   interruption, steering, queueing, basic transcript, status, reconnect and errors before advertising the mode. Land
   related spec changes with the behavior. Avoid exposing a half-working launch choice between changes.
3. **Fill in the richer activity.** Work from the same normalized fixtures for tools, plans, usage, per-item timing,
   children and voice. Keep the child and media work separable. Settle live attribution and recovery independently. A
   model accepting images tells us nothing about audio. Leave unsupported paths off and report the specific gap.

For deterministic coverage use a scripted stdio peer behind the real agent host. Split a frame across a supervisor
upgrade, interleave callbacks and deltas, duplicate a completion, inject a newer item type, force replay loss and kill
the peer after it accepts a steer. Delay a viewer cancellation across turn completion, race a queued start with an
automatic goal turn, and test a child approval while a sibling is busy. Assert both what the viewer sees and exactly
what the peer received. Include old checkpoints, large history, two identical prompts, different request ID types, stale
buttons, and a replacement thread whose first event beats its response. Run the same UI scenarios with Antigravity
fixtures and keep terminal Codex launch, status, resume and permissions covered.

Separately, with the usual opt-in, check real local and remote hosts, including Linux and macOS, against the supported
CLI range. Use isolated projects and harmless actions. Verify that an external ID is refused and a captured one resumes,
a Guarded decision, a human decision, a steer racing completion, an interrupted turn, a delegation and a cold resume.
Record version, settings, observed omissions and sanitized event order. Compare rendered panes at wide and narrow
widths, including a pending child request while scrolled back. A passing protocol test won't catch another screen full
of boilerplate.

## Interface audit findings

**The original folding decision is superseded by [command folding](#command-folding).** A successful tool call can leave
the command's exit status unknown. Sending another prompt while Antigravity is working steers the same turn according to
Google. Farhelm ends one turn and starts another. Don't use that boundary to measure how long the agent worked.

This audit covers local `agy acp` in Guarded and YOLO over ACP v1, targeting Antigravity CLI 1.6.1 and checking the
assumptions behind the 1.5.28 adapter observation and the 1.5.30 notes in TODO.md.
[Google's ACP guide](https://antigravity.google/docs/ide/extensions/acp/) covers third-party clients. It's a rolling
reference. The [release history](https://antigravity.google/docs/changelog/) snapshots available during review differed
on whether they included 1.6.1. The findings describe the published interface. Coverage of individual builds across
Farhelm's two-week support window remains unverified (R-J5SR4). Trials can't establish support (R-K9N6P).

The implementation references below are to the supervisor's `direct_agent/antigravity.rs` and `direct_agent/acp.rs`
unless otherwise stated. The rules describe what Farhelm intends. The findings leave them and the running adapter
unchanged.

### What the transcript can show

[ACP v1 tool calls](https://agentclientprotocol.com/protocol/v1/tool-calls) identify a call by `toolCallId`. A
`tool_call_update` can change individual fields. Supplied `content` replaces the array. Google describes commands, paths
and streamed edits. Neither reference promises a complete command line or a live stdout stream for every call.

- `start_tool` reads the title, `locations` (path and line) and bounded text and diff content (path, old and new text).
  `tool_kind` recognizes read, edit, delete, move, search, execute, think and fetch. Anything else becomes Other.
  `update_tool` drops updates for forgotten calls, ignores kind changes and sends only the outcome and optional body
  with a finishing update. A missing detail can also mean Farhelm dropped it.
- `completed` and `failed` report tool success and failure. Other statuses leave a new call open. `execute` includes
  running code. Neither Google nor ACP v1 says a completed execution implies exit zero or specifies a reliable exit
  field here. `rawOutput` is arbitrary JSON and the driver doesn't read it.
  [ACP client terminals](https://agentclientprotocol.com/protocol/v1/terminals) have a nullable `exitCode`, but Farhelm
  disables that capability. This is why `antigravity-acp-turn-transcript` kept completed commands expanded by default
  (R-F20D9). Never infer success from the title or output.
- [Content blocks](https://agentclientprotocol.com/protocol/v1/content) support text and resource links. A file URI
  doesn't establish access. Farhelm shows assistant and thought text as it arrives, and treats each replayed user text
  chunk as a prompt during load. It ignores message IDs. A chunk needn't be a whole message. Replay arrival gives no
  original timestamp.
- Farhelm replaces its bounded [plan](https://agentclientprotocol.com/protocol/v1/agent-plan) checklist on update, keeps
  content and status, ignores priority and treats unknown states as pending. It takes names and descriptions from
  [command updates](https://agentclientprotocol.com/protocol/v1/slash-commands) and sends agent commands as ordinary
  prompts. Its own `/clear` is separate. It ignores usage updates, limits notices for unknown updates and stray output
  and refuses unknown requests (R-GB1W8). Silence gives no evidence of idle time.

### Steering and cancellation

**Turn boundary contradicted.** Google's [Work with the agent](https://antigravity.google/docs/ide/extensions/acp/)
describes same-turn steering. [ACP v1 turns](https://agentclientprotocol.com/protocol/v1/prompt-turn) describe another
prompt after the response. Neither explains which overlapping reply ends the work, in what order replies arrive, or
whether background commands survive steering.
[ACP v2's preview](https://agentclientprotocol.com/protocol/v2/prompt-lifecycle) separates prompt insertion from
foreground state. Farhelm speaks v1.

`takes_prompt_mid_turn` always returns true. Once ready, Farhelm sends immediately unless it knows of a pending
permission request or has sent a cancel on the turn. It synthesizes `end_turn`, ignores the earlier prompt's eventual
reply and carries running calls into a new turn (R-ATSYP, R-7SXR6, R-S4ME6). That can hide a stop or error. Even for a
single prompt, Farhelm assumes normal completion if the required `stopReason` is missing or unknown. Only `end_turn`
explicitly reports that. It recognizes token and request limits, refusal and cancellation separately.

ACP uses `session/cancel`, cancelled answers to outstanding permission requests and a cancelled prompt response. Updates
can still arrive in between. Google says cancellation ends open calls and abandons permission requests. Farhelm also
marks unfinished calls Cancelled locally at ordinary turn end and when clearing replayed calls after load. Neither a
local label nor a closed tool call establishes that every background process exited.

### Launch and permissions

**Documented launch.** The helm's `launches.rs` uses Google's `agy acp` over standard input and output. YOLO adds
`--dangerously-skip-permissions` for automatic tool approval. Google's
[CLI permission rules](https://antigravity.google/docs/permissions/) give explicit deny and ask rules priority even over
that preset. Google limits its recommendation to sandboxed or disposable environments. The supervisor skips the initial
mode switch for YOLO. Offering just Guarded and YOLO, defaulting to Guarded without a flag and borrowing the terminal
agent's model catalog are Farhelm choices in `farhelm-proto/src/launch.rs` (R-GXK7M, R-X38P6).

**Documented Guarded IDs.** Farhelm prefers `auto`, which can approve edits and safe commands and asks before
irreversible actions. Availability depends on account and OS sandbox support. The fallback `default` asks about edits
and commands subject to [permission settings](https://antigravity.google/docs/permissions/). Guarded doesn't promise a
question for every action.

**Optional mode reports.** The deprecated [session modes](https://agentclientprotocol.com/protocol/v1/session-modes)
interface supports `session/set_mode` and `current_mode_update`. The
[v1 schema](https://agentclientprotocol.com/protocol/v1/schema) allows missing or null `modes` on new, resume and load.
Google doesn't promise them on every opening. Unless already in a mode Farhelm accepts, a failed or unavailable switch
fails Guarded setup before a prompt, including on Restart and after a successful conversation switch with `/clear`
(R-3CZP5).

Google also exposes the `mode` config option.
[ACP recommends](https://agentclientprotocol.com/protocol/v1/session-config-options) clients supporting config options
use those exclusively. Agents should keep both interfaces in sync, but needn't. Farhelm treats the mode option and the
`switch_mode` tool as Other. Guarded and the observed YOLO flag can miss a change reported only through configuration.

**Unverified bypass detection.** Farhelm accepts IDs ignoring ASCII case, even an unlisted current ID, but excludes
listed modes whose ID or name contains `yolo`, `bypass`, `skip` or `dangerous` ignoring case. Google documents neither
matching rule nor a full bypass among its four listed modes. A label can wrongly prevent launch or misstate whether a
switch enabled YOLO. Opening alone never sets the observed YOLO flag. A switch classified as unrestricted sets it even
if its answer was lost. It survives switching back and clearing, but a supervisor restart can clear it without a listed
unrestricted current mode.

**Questions and approvals.** Only a pending `session/request_permission` puts the session in Waiting at the supervisor
(R-CGZ9J). Google describes [elicitation](https://agentclientprotocol.com/protocol/v1/elicitation) forms for questions.
Farhelm doesn't advertise that capability, so the agent asks in chat without triggering Waiting.

The [tool permission protocol](https://agentclientprotocol.com/protocol/v1/tool-calls) supplies a session ID, a tool
update and choices. Farhelm answers with the selected option ID or cancellation. The option name gives the scope. The
allow/reject and once/always kinds are presentation hints. Farhelm maps unknown kinds to AllowOnce. For a restored
request missing its action, it trusts rejection kinds as safe refusals and won't send an approval. Farhelm fixes the
displayed action and choices at arrival, filling omitted fields from the running call. It cancels unshowable, oversized,
wrong-session or replay requests and withdraws uncertain requests after output loss. Its reconnect and stale-answer
safeguards are local (R-N40W8, R-2G0T3).

### Opening and continuing conversations

**Unchecked negotiation.** [Initialization](https://agentclientprotocol.com/protocol/v1/initialization) requires
compatible versions. Farhelm identifies itself as `farhelm`, requests version 1, disables client file and terminal
operations, but doesn't check the returned version. Google documents reuse of CLI credentials. A client needing
interactive sign-in can fail here.

**Documented continuation.** [Session setup](https://agentclientprotocol.com/protocol/v1/session-setup) covers an
absolute working directory, an empty MCP server list and independent sessions on one connection. The initial prompt
follows setup over ACP. For a named start or Restart, Farhelm prefers `session/resume` without history
(`agentCapabilities.sessionCapabilities.resume`, an object). It accepts any non-null advertisement, even malformed
`false`. When unavailable or refused it tries `session/load` if `agentCapabilities.loadSession` is true. Load replays
updates before success. Failure to continue leaves the carried transcript, sends no initial prompt and never substitutes
a fresh chat (R-JE2Q9, R-A6JEC). Google supports CLI conversations and imports conversations from earlier ACP extension
releases under the same ID. Reopening App and IDE conversations fails with `-32002`.

**Local ID restrictions.** The v1 schema requires a unique string `sessionId` on new. Neither reopen response defines a
replacement ID. Farhelm keeps the requested ID by default but accepts a returned one, which could redirect later prompts
and capture. Neither reference guarantees Farhelm's ID restrictions.

- Opening needs a nonempty ID without controls, at most 128 bytes (`MAX_SENT_CONVERSATION_ID`). An overlong requested ID
  fails before sending it.
- Named starts and capture also require graphic ASCII without quotes or backslash, no leading dash, no reserved
  placeholder and no `pi:`, `omp:`, `codex:`, `grok:` or `claude:` prefix (supervisor `agent_kind/mod.rs`,
  `accepts_reported_conversation`, and `farhelm-proto/src/conversation.rs`). Farhelm reports an ID for capture only with
  a continuation capability. A usable live ID can thus fail capture for Restart.
- Farhelm's `/clear` discards held prompts on a ready run and asks for `session/new` only when idle and otherwise clear
  to switch. It requires a different, capture-compatible ID even without continuation. An invalid ID leaves the old
  conversation but doesn't restore discarded prompts. It never repeats the initial prompt (R-QHC43, R-BWGME).

### Settings and instructions

**Documented IDs, unreliable categories.** Google documents `model` and `thought_level` as option IDs. The account
determines the models and the model determines the available thinking levels. There's no guarantee the terminal catalog
matches. Farhelm identifies them by optional `category`, which
[v1 configuration options](https://agentclientprotocol.com/protocol/v1/session-config-options) reserve for presentation.
ACP explicitly forbids requiring categories for correctness. Farhelm relies on them to apply launch choices, so a
missing category can prevent setting the requested model or effort. Farhelm flattens groups recursively and ignores
option type. The documented select shapes are flat or grouped one level deep.

**Unconfirmed settings.** Farhelm matches launch choices by value ID then label ignoring ASCII case, and carried choices
by exact ID. It applies model before effort because the options can change. `session/set_config_option` takes a session
ID, config ID and offered value and returns the complete configuration. A `config_option_update` can replace it too.
Neither document promises request-order replies. Farhelm assumes that order. A select requires `currentValue`. Farhelm
can infer the first choice when omitted, fill in a requested value still offered on success or trust a bare
acknowledgment. That can show or save a wrong model or effort across Restart and `/clear`. ACP also defines ordered
initial `configOptions` on new, load and resume when `sessionCapabilities.options` is advertised. Google support for
that capability is unverified.

**Unverified instruction delivery.** Unless instructions are off, Farhelm sends `_meta.antigravity.systemPrompt.append`
on new (including clear), load and resume without negotiation (R-C30Z4).
[ACP extensibility](https://agentclientprotocol.com/protocol/v1/extensibility) allows custom metadata. That page gives
no blanket requirement to ignore unknown keys and Google's guide doesn't document this key. A successful opening doesn't
establish delivery. The standard session setup above defines a different, top-level `systemPrompt` with text blocks and
mode `append` when advertised through `sessionCapabilities.systemPrompt`. Google support is unverified. On reopen the
agent may retain earlier instructions when omitted or defer a change.

### Decisions for review

These are the audit's recommendations for the maintainer to consider before changing behavior.

- How should Guarded handle unknown modes? Read and set the documented `mode` option by exact ID and stop sending
  prompts when approval behavior is unknown, even if that limits mode switching.
- Should questions outside approvals get their own indicator? Consider elicitation separately and keep Waiting specific
  to permissions.
- Should prompts queue until the reply? Give up immediate steering until there's a documented way to track overlapping
  replies within one turn. Defer timing that depends on this boundary.
- When should opening fail? Reject incompatible negotiation and conflicting reopen IDs to avoid misdirecting prompts.
  Allow a usable new session with a visible warning if Restart can't recover it.
- Which settings should carry over? Use Google's IDs and leave incomplete answers unconfirmed even if that loses a
  selection.
- When can Farhelm send instructions? Require advertised standard append and otherwise omit them, with no hooks, trust
  setup or checkout changes.

### What transfers

Keep unknown outcomes visible and let each integration say what it can report (R-48XTJ).
[Codex app-server](https://learn.chatgpt.com/docs/app-server) steers the active turn with `turn/steer` and a matching
`expectedTurnId` and documents an optional `commandExecution.exitCode`. The
[Claude Agent SDK](https://code.claude.com/docs/en/agent-sdk/typescript) can combine queued inputs into one turn after
an interrupt and report elapsed seconds in `tool_progress` independently of assistant text. Progress alone says nothing
about exit status. Each provider needs its own evidence for permissions, identity, replay, settings, instructions, turn
boundaries and command results.

## Subagent event contract findings

The supported minimum is the delegation tool call when reported (R-F20D9), alongside the session's own turn and
permission state. A child can outlive the call and the parent's first reply. An open turn doesn't identify which
children are still busy. Hold off on pinned rows.

This review checked the rolling guides on 2026-12-20 against Antigravity CLI 1.6.1 (the trial version and latest entry
checked in the [CLI changelog](https://github.com/google-antigravity/antigravity-cli/blob/main/CHANGELOG.md)). The trial
establishes no contract (R-K9N6P). Google's [ACP guide](https://antigravity.google/docs/ide/extensions/acp/) documents
`agy acp` over ACP v1. Farhelm's Guarded prefers `auto` when available and falls back to `default`
(`direct_agent/antigravity.rs`). Auto allows edits and safe commands and asks about irreversible actions. CLI rules can
also allow or deny without asking. YOLO (`--dangerously-skip-permissions`) auto-approves tool permission requests unless
explicit CLI deny or ask rules apply (see "Launch and permissions" above). Neither mode promises a separate child event
stream or reliable hook delivery.

### What Google documents about background work

The [CLI release notes](https://github.com/google-antigravity/antigravity-cli/blob/main/CHANGELOG.md) describe behavior
relevant to the editor without specifying a child identity on the wire.

- 1.5.15 keeps the prompt turn open across wake-ups for non-daemon background work and subagents. Daemons needn't hold
  it open. This explains why the session can still show Running after a reply. Don't infer a child outcome from a turn
  boundary, particularly when another prompt interrupts it (R-7SXR6).
- 1.5.10 describes forwarding activity and permission requests after a turn and stopping background work and subagents
  on prompt cancellation or session close. Neither operation supplies a per-child receipt.
- 1.5.16 describes forwarding child approvals, forms and questions to the editor and routing answers back in `default`
  and `accept-edits`. Don't extrapolate to `auto` or YOLO. The note doesn't say which session ID arrives. A request
  relayed on the root alone can't identify the child. 1.6.0 mentions a 60-second permission timeout specifically for
  `self` and hidden `run_workflow` workers. Don't use that as a general ACP deadline.

### What a client can learn over ACP

[Initialization](https://agentclientprotocol.com/protocol/v1/initialization) selects a major version.
[Subagents](https://agentclientprotocol.com/protocol/v1/subagents) are optional even within v1. Farhelm's
`direct_agent/acp.rs` omits `clientCapabilities.subagents`, so the server must withhold child announcements. In the
separate trial the client sent `subagents: {}`. That lets the server expose children. It need never do so. There's no
corresponding server flag. The first `subagent_update` is the evidence, and even then some work can stay on the parent.
Google's [ACP server guide](https://antigravity.google/docs/cli/acp/) makes no commitment to expose children in either
mode.

For a server that exposes children, the protocol distinguishes ownership, assignments and activity.

- An announcement's `params.sessionId` names the immediate parent. Its `update.sessionId` identifies a child
  conversation that can take more work. This distinguishes siblings and preserves nesting. Tool updates can interleave
  across sessions. A call ID is local to its session. A tool's optional `session` reference can link the operation to a
  child, including a wait on an existing child. A role (`description`) or reference alone doesn't identify an
  assignment. A `session_message` can name the parent as `senderSessionId` and link both views via `senderMessageId` and
  `recipientMessageId`. Use only an explicit assignment link. Otherwise use a neutral label. Never match by timing,
  order or spawn text.
- The parent's update reports the child's foreground state when known. `running` can outlast a parent reply.
  `requires_action` says someone needs to act. `idle` allows reuse and needn't give a reason. `unknown` reports lost
  visibility. Attribute permission requests by their own session ID, including a parent's request to delegate. Keep the
  original request with its source even across reuse. A state change grants no authority to answer or cancel.
- On disconnect, drop any claim of current activity. Reconnect through the parent and discard old child state and
  capabilities. With `session/load`, only updates after the successful response can confirm current state. With
  `session/resume`, updates can be current even before the response, but discard them on failure. Restoration is
  provider-dependent. Missing evidence leaves the outcome unknown.

Advertising support would commit the client to handling child requests, session messages and method restrictions even
outside a parent turn. No child history is needed for this investigation.

### What the hooks add

The ACP guide lists only workspace `.agents/hooks.json` and global `~/.gemini/config/hooks.json`. The
[native hook reference](https://antigravity.google/docs/hooks/) explicitly includes custom ACP clients in the CLI's
discovery and execution model, including installed plugins. The
[CLI plugin guide](https://antigravity.google/docs/plugins/) lists `~/.gemini/config/plugins/`. The
[discovery guide](https://antigravity.google/docs/customization-discovery/) also lists workspace `.agents/plugins/`. The
ACP flag list gives no per-launch hook file. CLI settings aren't a hook location.

- A delivered event identifies a conversation by UUID. From CLI 1.5.22, `rootConversationId` equals `conversationId` at
  the root and identifies the top ancestor otherwise. Given a known root, distinct IDs can distinguish concurrent child
  conversations even without an assignment. They don't tell us the immediate parent of a nested child, whether the child
  is on its first assignment or which ACP session ID corresponds to the UUID.
- Native `SessionStart` describes a new conversation without promising every child start or identifying reuse.
  `PreToolUse` and `PostToolUse` can identify the reporting conversation's tool and arguments. One `invoke_subagent` can
  take multiple prompts. Its call ID identifies the call. The post-hook result is replaceable text, with no documented
  mapping from each prompt to a child UUID. Don't parse it. `send_message` doesn't specify a UUID format for
  `Recipient`. `manage_subagents` can take `ConversationIds` for management operations, but its arguments don't confirm
  delivery, reuse or termination.
- A child's `Stop` reports the end of an execution loop. A hook can even request continuation. On the parent,
  `fullyIdle: false` can mean a background command is still running. It doesn't identify a child. `true` covers the
  agent, background commands and asynchronous tasks. The reference doesn't say whether that includes subagents. No hook
  here identifies an outstanding approval. A tool about to run may never need one.
- A timed-out user hook can lose an event while execution continues. The reference gives no complete roster, replay
  guarantee or generation marker that would separate delayed reports from fresh work after a supervisor or app restart.
  `executionNum` counts execution attempts. It cannot establish freshness across reconnects.

Don't carry the native fields over to [portable plugin hooks](https://antigravity.google/docs/build-plugins/). Their
`session_id` names the root even for a child's tool. They omit child starts and limit Stop to normal top-level
completion.

### Why the existing capture hook can't supply the rows

Farhelm's opt-in Antigravity terminal integration installs a global plugin under `~/.gemini/config/plugins/farhelm/`
(`agent_kind/antigravity.rs` and `persistent_hooks.rs`). SessionStart and Stop call the stable forwarder without
`--announce`, credentials or a session ID in the files. Disabling setup leaves the files in place. A globally enabled
plugin can therefore run outside the intended session. Launch must work without it.

The reporter in `crates/farhelm/src/hook.rs` rejects marked children, but its Antigravity parser supplies no child
marker and ignores the root ID. It answers with `{}` even on failure. The supervisor's `hook_report.rs` keeps only the
latest Antigravity report per session. A same-process child can overwrite the parent's report before the terminal
integration checks the transcript and rejects the child. A single slot can't preserve concurrent activity or recover
missed events. Keep it separate. Direct sessions get their restart identity over the protocol and refuse hook capture
even if that plugin runs.

Farhelm currently ignores updates with a known different session ID and cancels such permission requests. Changing the
initialization flag alone would lose child activity. Only an outstanding protocol permission request puts the ACP
session in Waiting at the supervisor. The app separately shows blocked sessions as Waiting. Preserve the actual request
and choices. Treat activity as untrusted display data, never as permission to act. Farhelm's own reattachment can
recover recorded state, but cannot reconstruct events the agent never supplied.

### What transfers to other harnesses

The [Codex app-server](https://learn.chatgpt.com/docs/app-server) v2 API separates a collaboration call from the thread
that can outlive it. Associate a prompt only with an explicit target or new thread ID. Loaded threads can report status
changes without a message. Use the thread, turn and item on the approval request. After a gap, `thread/read` can check a
known thread's status. `notLoaded` leaves its outcome unknown. With experimental APIs enabled, `thread/list` can filter
by `parentThreadId` for children or `ancestorThreadId` for descendants. Resuming the parent alone doesn't guarantee that
list or redelivery of child requests.

The [Claude Agent SDK for TypeScript](https://code.claude.com/docs/en/agent-sdk/typescript) reports `local_agent` tasks.
SDK 0.3.292+ distinguishes runs of one `task_id` by `run_id`. Use `tool_use_id` for the call link when present. A
background task can outlive the call and report tools via `task_progress` without an assistant message. Use
`canUseTool`'s optional `agentID` for permission origin. With that SDK and Claude Code 2.1.203+, `reinitialize()` on a
running CLI can redeliver pending requests and refresh the background task set. The explicit pending-request list
requires 2.1.268+. Deduplicate by request ID. The snapshot excludes foreground work. Reset the set on CLI restart.

### Decisions before planning pinned rows

Continue the transcript and timing work on their own evidence. Revisit rows when the target version exposes ACP children
with current state. [Subagents stabilized](https://agentclientprotocol.com/announcements/subagents-stabilized) on
2026-11-20. Reassess before negotiating [ACP v2 Preview](https://agentclientprotocol.com/announcements/acp-v2-preview),
where clients must handle children even though agents still choose whether to expose them. Check support in the
integration (R-48XTJ) and handle child requests before advertising the capability. Don't require assignment links to
show a confirmed active child.

The alternative for review is whether a best-effort record of observed child activity would be useful even though it
can't say who's still working. The recommendation is to skip it. It would need an approved source of events. The
terminal opt-in doesn't authorize ACP setup (R-C30Z4). No workspace writes, trust changes, new Settings switch,
persistent plugin or edits to vendor configuration or records are authorized. A documented one-launch option that left
vendor state alone would avoid persistent installation, but wouldn't fix lost events. Bring any new setup or exception
to the maintainer before planning it.

## Review of antigravity-acp-interface-audit

- **Landed PRs:** [#5845](https://github.com/scode/farhelm/pull/5845/changes).
- **What was learned:** Completed ACP `execute` tool calls do not guarantee exit code 0 (only that the tool call
  finished), so `antigravity-acp-turn-transcript` keeps completed commands expanded by default. The audit also found
  that Farhelm's Antigravity adapter watches only the deprecated `modes` interface while ignoring ACP's newer
  `configOptions` `mode` option, sends mid-turn steering prompts by synthesizing a turn split and ignoring the earlier
  reply, and delivers Farhelm's system instructions through the undocumented `_meta.antigravity.systemPrompt.append`
  key.
- **Decision (2026-12-21):** **Continue** (`Status: open`), keeping `antigravity-acp-turn-transcript` and
  `antigravity-acp-turn-timing` moving, with explicit maintainer-approved exceptions to preserve working functionality:
  - **Keep mid-turn steering:** Do not remove mid-turn steering or switch to queueing prompts. Accept the discarded
    earlier prompt reply and mid-turn clock split until ACP v2 provides proper turn steering.
  - **Keep `_meta.antigravity.systemPrompt.append`:** Keep sending Farhelm's system instructions this way so basic
    instruction delivery does not break; migrate to standard ACP `systemPrompt` append later once Antigravity actually
    advertises support for it (tracked in `TODO.md` under `## Plan follow-ups`, outside this effort).
  - **Migrate mode observation/switching to `configOptions`:** Capture one focused TODO in `TODO.md`
    (`## Plan follow-ups`, linked to this effort) to read and set Antigravity permission modes through the
    non-deprecated `configOptions` (`id: "mode"`) interface instead of relying solely on deprecated `modes`.
  - **Ignore hypothetical defensive checks:** Do not spend work on the four non-active defensive items (reopen
    `sessionId` mismatch, `initialize` `protocolVersion` assertion, live-vs-capture conversation ID format gap, and
    missing-`currentValue` fallback).

## Review of antigravity-subagent-event-contract

- **Landed PRs:** [#5844](https://github.com/scode/farhelm/pull/5844/changes).
- **What was learned:** Neither ACP v1 nor Antigravity hooks support reliable live subagent tracking today: Google makes
  no commitment to emit ACP child updates even when opted in, and hooks can drop events on timeout, cannot attribute
  children to delegation prompts without parsing free text, offer no way to recover active children after reconnect or
  restart, and would require an unauthorized ACP hook setup (`R-C30Z4`).
- **Decision (2026-12-21):** **Continue** (`Status: open`) with no new subagent TODOs. Keep Antigravity subagent
  delegation visible as a regular tool call, skip any best-effort hook-based activity strip, keep
  `antigravity-acp-turn-transcript` and `antigravity-acp-turn-timing` moving, and revisit pinned subagent rows when
  Google documents live child state and reconnect recovery (or ACP v2) or when direct Codex support is planned.

## Review of antigravity-acp-turn-transcript

- **Landed PRs:** [#5848](https://github.com/scode/farhelm/pull/5848/changes),
  [#5849](https://github.com/scode/farhelm/pull/5849/changes).
- **What was learned:** The protocol-neutral turn header, exploration grouping, inline drawer expansion, and
  details-first approval/draft layout fit cleanly at the 720×560 minimum window with visible-only hotkey/click
  enforcement. Completed Antigravity commands stay open by default because ACP does not guarantee exit code 0 on
  completion (confirmed by the interface audit), while the confirmed-success folding path is ready for harnesses that
  supply explicit exit confirmation. Voice dictation later integrated its recording bar into the same permission/draft
  layout budget, so the brief's post-dictation voice-layout step is complete.
- **Decision (2026-12-21):** **Continue** (`Status: open`) with no new TODOs yet. Let `antigravity-acp-mode-config`
  land, then run the brief's opt-in live Antigravity trial before planning direct Codex support.

## Review of antigravity-acp-turn-timing

- **Landed PRs:** [#5855](https://github.com/scode/farhelm/pull/5855/changes),
  [#5857](https://github.com/scode/farhelm/pull/5857/changes),
  [#5858](https://github.com/scode/farhelm/pull/5858/changes).
- **What was learned:** Per-block reply ages (with local-time hover) and live/frozen turn, tool, and approval durations
  work cleanly across reattachment and supervisor restarts using checkpoint format 5 and protocol version 110, omitting
  unavailable times on replay and lost-output turns. Active voice recording shares the view's one-second clock when
  listening so its timer stays smooth beside a finished reply. Wall-clock elapsed durations still include time a
  Tensorlake sandbox spends frozen during an idle suspension, and sessions restored from pre-format-5 supervisors that
  dropped an oversized message mid-turn cannot reliably distinguish that loss from ordinary warnings.
- **Decision (2026-12-21):** **Continue** (`Status: open`) with no new TODOs yet. After `antigravity-acp-mode-config` is
  reviewed, run one opt-in live Antigravity trial (parallel tools, failed command, approval, `/clear`, reconnect) to
  verify real-world event cadence, pacing, and mode confirmation, then plan direct Codex support in one sitting as
  separate plans (core launch/interaction/recovery first, then richer Codex-specific activity/subagents). Keep pinned
  subagent rows deferred as previously decided.

## Review of antigravity-acp-mode-config

- **Landed PRs:** [#5860](https://github.com/scode/farhelm/pull/5860/changes).
- **What was learned:** Antigravity (ACP) permission modes now read and switch exclusively through ACP's `configOptions`
  (`id: "mode"`) across new sessions, Restart, reopened conversations, and `/clear`, with strict Guarded confirmation
  (`auto` or `default`) and best-effort keyword YOLO latching, while keeping formats 1–5 checkpoint adoption intact.
  Live verification against `agy acp` 1.6.1 during review confirmed no drift: the full Farhelm supervisor `acp_base`
  drift test passed (Guarded `session/new`, turn 1, Restart via `session/resume`, and recall turn; recorded run
  `8a0df925-9e62-4c95-96a5-dcae2db6ed79`), and a direct wire probe (Guarded and YOLO) confirmed `agy acp` 1.6.1 returns
  full `configOptions` with `id: "mode"` and `currentValue` on `session/new`, `session/resume`, `session/load`, and
  `session/set_config_option` replies (offering `default`, `accept-edits`, and `plan`; `auto` was unavailable on the
  test host without the OS sandbox, so Guarded confirmed `default`).
- **Decision (2026-12-21):** **Pause** (`Status: paused`) with no new TODOs. Every planned Antigravity piece of this
  effort is now on `main`; pause here so the maintainer can try the finished Antigravity (ACP) experience in real use
  and see what issues come up before moving on to direct Codex support.

## Review of direct-agent-turn-layout

- **Landed PRs:** [#5887](https://github.com/scode/farhelm/pull/5887/changes),
  [#5888](https://github.com/scode/farhelm/pull/5888/changes),
  [#5890](https://github.com/scode/farhelm/pull/5890/changes),
  [#5893](https://github.com/scode/farhelm/pull/5893/changes).
- **What was learned:** The redesigned direct-agent conversation pane establishes tinted prompt bands, distinct replies,
  nested tool details, quiet handling of routine `session_info_update` notices, and compact approval/recording layouts
  down to 720×560. Open tool rows still wrap titles at 60% width when paired with a short status (narrowed later by
  `direct-agent-command-folding`), and the header spacing nit was superseded when `direct-agent-pinned-spinner` moved
  the header above the editor.
- **Decision (2026-12-22):** **Continue** (`Status: open`) with no new TODOs now. Let `direct-agent-reply-tables` finish
  and land, then do the combined Mac walkthrough before planning direct Codex support.

## Review of direct-agent-voice-prompts

- **Landed PRs:** [#5895](https://github.com/scode/farhelm/pull/5895/changes),
  [#5897](https://github.com/scode/farhelm/pull/5897/changes).
- **What was learned:** Sent voice recordings now collapse into a single expandable row (revealing Farhelm's generated
  instruction and the unshortened clickable audio path on open) while keeping user-typed text visible and preserving
  recording metadata across queueing, retraction, recall, reconnect, and supervisor restart (protocol 112, checkpoint
  format 6). Physical Mac microphone dictation remains for the combined walkthrough.
- **Decision (2026-12-22):** **Continue** (`Status: open`) with no new TODOs now. Let `direct-agent-reply-tables` finish
  and land, then include live Mac microphone dictation in the combined walkthrough.

## Review of direct-agent-readable-replies

- **Landed PRs:** [#5896](https://github.com/scode/farhelm/pull/5896/changes),
  [#5898](https://github.com/scode/farhelm/pull/5898/changes).
- **What was learned:** Replies now render Markdown quotes, italics, and labelled links with click-to-reveal disclosure
  for shortened paths and mismatched destinations, while keeping opened voice-prompt paths unshortened. Folded tool
  titles currently use a fixed 17-character path budget regardless of pane width, to be judged during the combined
  walkthrough.
- **Decision (2026-12-22):** **Continue** (`Status: open`) with no new TODOs now. Let `direct-agent-reply-tables` finish
  and land, then evaluate the 17-character path shortening in the combined walkthrough.

## Review of direct-agent-command-folding

- **Landed PRs:** [#5915](https://github.com/scode/farhelm/pull/5915/changes).
- **What was learned:** Completed Antigravity commands now fold automatically to one line with line count,
  `exit unknown`, and duration (no success mark), leaving running, failed, cancelled, incomplete, and user-rejected
  commands open and exposing tool status to screen readers.
- **Decision (2026-12-22):** **Continue** (`Status: open`) with no new TODOs now. Let `direct-agent-reply-tables` finish
  and land, then check completed, failed, and rejected commands in the combined walkthrough.

## Review of direct-agent-pinned-spinner

- **Landed PRs:** [#5916](https://github.com/scode/farhelm/pull/5916/changes),
  [#5918](https://github.com/scode/farhelm/pull/5918/changes),
  [#5919](https://github.com/scode/farhelm/pull/5919/changes).
- **What was learned:** One compact line pinned above the editor replaces the top turn header and `Agent ready` row with
  a 4 Hz moving dot spinner from Enter (`Sending`) through quiet stretches, steady amber waiting on approvals, and fixes
  for waiting-between-turns, permanent disconnect clocks, and hidden-tab redraws. Measurements showed that every 4 Hz
  redraw rebuilds the entire direct-agent conversation (72% of a core at 400 entries and 98% at about 8,000 entries even
  without dots in an optimized build with debug checks on), forcing the spinner down from 10 Hz to 4 Hz and exposing a
  real architectural redraw problem that needs a dedicated fix.
- **Decision (2026-12-22):** **Continue** (`Status: open`) with no new TODOs now. Incorporate the direct-agent
  conversation redraw CPU problem into this effort to design an architectural fix later, let `direct-agent-reply-tables`
  finish and land, and then do the combined Mac walkthrough before planning direct Codex support.

## Review of direct-agent-reply-tables

- **Landed PRs:** [#5922](https://github.com/scode/farhelm/pull/5922/changes),
  [#5924](https://github.com/scode/farhelm/pull/5924/changes),
  [#5927](https://github.com/scode/farhelm/pull/5927/changes),
  [#5928](https://github.com/scode/farhelm/pull/5928/changes),
  [#5932](https://github.com/scode/farhelm/pull/5932/changes),
  [#5933](https://github.com/scode/farhelm/pull/5933/changes),
  [#5940](https://github.com/scode/farhelm/pull/5940/changes),
  [#5951](https://github.com/scode/farhelm/pull/5951/changes).
- **What was learned:** Antigravity (ACP) Markdown tables now render as aligned, horizontally pannable columns with
  sticky headers, edge arrows, and whole-table TSV copy, completing every planned piece of the visual redesign phase.
  Landing fixed fractional-scale Linux link hits, scrollbar drag leaks on session hide/dim, and two quadratic/per-cell
  slow spots. Trackpad panning thresholds (`1.5×` sideways-to-down, `6 px` minimum) and allowing swipes started over
  plain text to pan a table scrolling under the pointer remain synthetic guesses to judge on a real Mac trackpad. Large
  tables also redraw ~3× slower than plain text (~129 ms at 200 rows, ~0.86 s at 2,000 rows, even when scrolled off
  screen), compounding the existing full-conversation redraw CPU problem recorded under "Redraw CPU on long
  conversations" above.
- **Decision (2026-12-22):** **Pause** (`Status: paused`) with no new TODOs. Incorporate the large-table redraw numbers
  into the brief's "Redraw CPU on long conversations" section so they are addressed together later, and pause here for
  the combined Mac walkthrough with a real Antigravity session before planning a follow-up polish/redraw-CPU pass or
  direct Codex support.
