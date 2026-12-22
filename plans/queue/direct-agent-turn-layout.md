# Make the direct-agent pane look like the proposal

In a session with a directly integrated agent (Antigravity (ACP)), prompts, answers and tool output run together under
turn labels and a protocol notice. Redesign the pane so someone returning to it sees the conversation, what the agent is
doing and whether it needs them.

## What was asked

The TODO.md entry this plan covers:

> **Match the direct-agent conversation and activity layout to the animated proposal.** Start with reproducible desktop
> screenshots. Redesign the transcript, current work, tool details, approvals and composer. Compare the result side by
> side with the mock using the effort's scenes.

The effort brief adds, under "Conversation and activity":

> - Match the mock's terminal pane, excluding the replay controls. Give each prompt a subtle full-width tint, a strong
>   leading mark and breathing room. Let the reply stand out. Separate exchanges more than adjacent lines within one.
>   Keep the monospace grid. Make secondary text quieter through weight, size and spacing while keeping it legible.
> - Give current work a distinct one-line header, with plan progress and elapsed time. Keep reply ages and durations
>   visually aligned with what they measure. Keep the frozen duration on a quiet completion row. Drop redundant turn
>   dividers and the repeated “turn N done” header. Keep cancellations, refusals, limits and recovery states
>   unmistakable.
> - A folded thought or tool gets one visual line even with a long title. Make disclosure obvious. Nest expanded output
>   under the action with an indented rule. Use restrained color for changed lines and a clear failure marker. Keep
>   failed and unknown command outcomes open. Preserve access to the full retained details, manual folds and scrollback.
> - Retain the quiet experimental notice (R-X7A0R). Handle the documented session information update quietly at its
>   source so new turns don't show `unhandled session_info_update`. Preserve notices for genuinely unknown updates
>   (R-GB1W8), older history, actionable errors and lost-output warnings.
> - Separate the composer and its hints from the conversation with thin rules. Check the transition from idle through
>   listening and upload, including the meter, timer and input picker. Keep the exact approval and draft usable
>   together. Preserve the existing approval safeguards and dictation send policy.

The maintainer asked for the whole phase to run without intermediate visual sign-off. They also settled what a cut-off
row does (2026-12-21): copying it gives the whole line, and its links work only once it is open.

## Visual target and comparison

The target is the animated turn, frozen in `docs/design/direct-agent-turn/` (published at
https://snippets.scode.org/s/agent-turn/). Run its `capture.ts` for the reference frames at two pane widths. Read
`efforts/direct-agent-experience.md` in full before starting. Its decisions win over the picture.

These differences from the target are expected. Don't "correct" them:

- Antigravity leaves a command without a confirmed exit status open with the existing preview, and has no pinned
  children.
- Diffs show changed lines only, without context or line numbers (R-BGGMT).
- Times keep Farhelm's own forms (R-3WY57): `m:ss` for durations and `now`, `<1m`, `3m` for reply ages. A folded group
  of reads and searches has no timer.
- The header names the current operation, where the picture says "Working" and repeats the operation below the log.
- The completion row carries no count of changed files. Farhelm writes no summaries.
- Farhelm's own status line and voice controls keep their content. The hold hint stays "Keep holding and press any other
  key to cancel.", centered below the microphone row. There is no amber or green frame around the pane while recording.
  The status above the composer carries the state (R-EF4P7).

For each PR that changes what the pane draws, capture the affected scenes before and after and put them beside the
matching reference frames at comparable widths, in a normal window and at 720×560, in both appearances. Look at them for
hierarchy, contrast, spacing and density, and correct what doesn't match before finishing the PR. Give the review gate
the same images and ask it for discrepancies. An updated baseline or a passing layout test proves nothing about
fidelity.

Then exercise the transitions in the real app: idle, listening, upload, running, approval, completion and reconnect.
Stage the recording states. Use `scripts/gui-agent.py` (`docs/gui-agent.md`) and the scripted ACP agent,
`farhelm-fixtures fake-acp`, and watch for jumps, clipping and controls covering the conversation. Start it the way
`crates/farhelm/tests/e2e/direct_agents.rs` does: a launch wrapper prefix running a script that ignores its arguments
and execs `fake-acp`. Never launch Antigravity (ACP) without that wrapper, since a plain start runs the real `agy` and
can spend vendor turns. The fake has no reads, searches or ordinary failed commands. The scenes cover those. Add nothing
to the fake or the script for them. Don't open a real microphone. That check is for macOS and goes in the report as one
for the maintainer.

The report says what was compared, names the scenes and where their pictures are stored, and lists the deliberate
differences. Don't wait for a visual sign-off. The maintainer looks at the combined result once all three pieces of this
phase have landed.

## Acceptance criteria

- A prompt is a full-width tinted band with a strong `›` and space around it. A reply is the brightest ordinary text.
  There's clearly more space between exchanges than between lines of one. Secondary text is quieter and still legible.
- No `── turn N ──` divider and no `turn N done`. Between turns the header reads `● Ready`. While a turn runs it is one
  line with the state glyph and operation on the left, then plan progress, with elapsed time at the right edge.
- A normal completion leaves one quiet row with the frozen duration, or no row when the duration is unknown (R-3WY57). A
  cancelled, refused, limited or failed turn and a lost connection always leave a row, in their own words and color,
  that can't be mistaken for it.
- A folded thought, tool or group is one visual line at every pane width, with an obvious `▸` or `▾`. Its full title is
  there when opened. Open output is indented under a thin vertical rule. Added and removed lines have a light tint. A
  failed call has a clear red marker as well as its word.
- Reply ages and durations sit at the right edge on the line they measure, and never push the action off it.
- Thin rules bound the composer above and below, with hints below. The approval, draft, recording bar, upload progress
  and slash menu fit together at 720×560 at every supported text size, with today's safeguards unchanged. The request's
  action is never cut (R-N40W8).
- A new Antigravity turn shows no `unhandled session_info_update`. An unknown update still shows its notice once.
- Following, scroll position, manual folds, selection, copying and links behave as they do today, except as listed under
  "Spec compliance".

## Decisions already made

- **One line per folded row.** Cut a folded head at the pane's edge with `…`. Copying the row still copies its whole
  line, as it does today. Copy already reads the row's sentence rather than its painted text, so this needs no work.
  While a head is cut, none of its links act. Opening the row brings them back. That needs one fact per row rather than
  new per-link geometry. `line()` in `view.rs` draws the ask bar too, so the cut applies to folded heads only.
- **No divider rows.** A turn's start stays in the model, since folds and the header depend on it (R-W4Y0S). It draws
  nothing and doesn't count toward `↓ N new lines`.
- **Spacing is margin on rows, not blank rows.** Then selection, copying, counts and anchoring see the same rows as
  today.
- **Secondary text is one point smaller.** That covers the transcript's times, stats and quiet notices, and the status
  line, never below the smallest terminal size. Warnings pinned above the editor, an approval's waiting time and key
  line, and the voice controls keep the fixed size they have today, so large text can't crowd out the draft. Prompts,
  replies, titles and open output stay at the terminal size, on its grid.
- **The turn number leaves the screen** and stays in the running header's accessible name.
- **The idle header is `● Ready`**, before and after turns alike. The `Agent ready` row keeps its present rule: only
  before the first turn of the conversation. The last turn's duration is on its completion row.
- **`session_info_update` is a documented part of ACP v1**
  ([session list](https://agentclientprotocol.com/protocol/v1/session-list)): optional `title` and `updatedAt` for the
  client to show. Farhelm shows neither, and has session titles of its own. Consume the update where the driver handles
  `usage_update`. Don't validate its fields or act on them. A notice already in a transcript stays.
- **For Codex app-server and the Claude Agent SDK nothing changes.** The layout draws the shared event stream and
  branches on no harness. Each integration decides which routine updates it consumes.

## Implementation outline

Four PRs. The rows, header, ask bar, composer and voice bar all exist in
`crates/gui/farhelm-gui/src/direct_agent/{transcript,view}.rs` and `src/voice/overlay.rs`. This changes how they're
drawn, plus which rows the model lays out. No new state is persisted and no message changes.

1. **`01-scenes`.** Before changing the pane, add a direct-agent area to the GUI goldens
   (`crates/gui/farhelm-gui/src/goldens/`), drawing the real `DirectAgentView` from synthetic events. Reuse from
   `direct_agent/tests.rs` the event data and stream opener (`opener`, `Opened`, `direct_sessions`, `empty_preferences`,
   `snapshot`, `turn_one`) by making them `pub(crate)`, as `session_list::tests` already is, and
   `voice::controller::show_listening` for listening. Its `Harness` is tied to another kind of test context. Leave it
   there and don't generalize it. Cover the brief's two cases: (a) a typed “Testing, testing.” answered after a long
   thought and two reads, then a voice prompt, a read of a deeply nested WAV, and a reply with a Markdown file link and
   a quote; (b) the busy turn: thinking, overlapping tools, grouped reads, an approval with a draft and a recording, a
   failed command, an edit, the final reply, idle, after a reconnect and an aged reply. Add idle, listening and upload.
   Use a normal pane, plus the pane a 720×560 window leaves for the scenes where space is tight. Publish them. They are
   the "before" pictures. Leave the session update out of the scenes: its fix is in the supervisor, so a scene could
   only lose the notice by editing its data. Update the lists of covered areas in `goldens/mod.rs` and
   `.agents/validation.md`, and add `crates/gui/farhelm-gui/src/direct_agent` and
   `crates/farhelm-proto/src/direct_agent` to `depends` in `crates/gui/farhelm-gui/CONTRACT.md`.
2. **`02-session-info`.** Consume `session_info_update` in `crates/farhelm-supervisor/src/direct_agent/acp.rs`. Extend
   `updates_map_onto_the_stream_and_unknown_ones_show_once` to show that it leaves no notice and takes no slot in the
   bounded record of unknown kinds. That test is the proof for the brief's "routine session update". Rule edit 1.
3. **`03-transcript`.** The prompt band, spacing, reply emphasis, one-line folded heads, disclosure marks, body rule,
   diff tint, failure marker, aligned times, dropped dividers and quiet completion. Rule edits 2 to 6.
4. **`04-chrome`.** The header, ask bar, composer rules and hints, and the recording and upload bars. Remove
   `Transcript::last_turn` if nothing but tests still calls it. Then the full comparison across every scene and the
   simulated-agent pass. Rule edits 7 and 8. Remove the TODO entry.

Reuse the terminal palette and `components`. Add a token only if none fits. Keep the row cache (R-9AFFA) and the
scroll-anchor logic (R-Q76YA) as they are. Correct the module docs in `view.rs` and `transcript.rs` that describe the
divider, `turn N done` and `● ready`.

## The effort

- Leave the effort brief to plan review: its `Status:`, direction, decisions, `## Review of direct-agent-turn-layout`
  and any new TODOs. Don't edit it at all. In the delivery report, reassess the effort: what this work showed, and how
  much to take on next or whether to stop.
- Say in the report what would change when this is applied to
  [Codex app-server](https://developers.openai.com/codex/app-server/) and the
  [Claude Agent SDK](https://code.claude.com/docs/en/agent-sdk/typescript). The expected answer is below under
  "Decisions already made".
- Out of scope: direct Codex or Claude Code integration, child conversation history, pinned children, and summaries
  written by Farhelm or another model. Combining the three pieces and showing them to the maintainer comes after.

## Scope reassessment

Before building a substantial departure from the outline above, have a fresh-context sub-agent at your own model and
effort review it. Give it the request, the decisions, the outline, the current diff and the proposed departure: what
changed, why it's necessary and which simpler alternative you ruled out. A new parser, registry, recovery protocol or
compatibility layer can signal one, and so can a mechanism that repeats an existing one or a generalization the outline
didn't plan. A second corrective review of the same component also calls for reassessing whether the component is needed
before another repair round. The charter, in full:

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

A close reuse-versus-duplication call within the agreed scope is yours to decide after that review. Log it as DECISION.
Sub-agents get bounded units within the outline. One that finds it needs an unplanned mechanism leaves that part out and
says so in its report.

## Running this plan

- **Checkout first.** This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or
  jj workspace containing your working directory. Confirm that one of its remotes points there before anything else. If
  not, stop, write nothing (no log either) and say the plan has to start from a checkout of the project. Every path here
  is relative to that checkout's root.
- **Log and resume.** The working log is `log.md` in the plan's record, `plan/direct-agent-turn-layout`, whose directory
  `cargo xtask records path plan/direct-agent-turn-layout` prints after you claim the plan
  (`plans/.agents/outside-files.md`). Invoke the `agent-resumeable` skill with that file. If it exists, read all of it
  and carry on from there, checking it against the open PRs and VCS state. If it doesn't, this is a fresh start.
- **No weaker delegates.** Never send a unit of this work to a weaker model or lower effort than your own, and never
  invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, this plan is
  the instruction to stop it. Sub-agents at your own model and effort are fine where they would finish sooner at the
  same quality. Give concurrent ones separate worktrees or jj workspaces if they could conflict, and merge the results
  yourself. The sub-agents that `plans/AGENTS.md`, "Sub-agents this file requires", lists are exempt from this
  paragraph: the resume check, the cold reads, the spec-compliance review and the user-facing text review. So is the
  review gate below. Launch a model your harness lacks through `scode-harness-shellout`.
- **PRs.** Build a linear stack with the `jjstack` skill on `main@origin`, or on this plan's own open PRs when resuming,
  per `plans/.agents/executing.md`, "Executing one plan". Never build on another plan's PRs. Bookmarks are
  `plan/direct-agent-turn-layout/<nn>-<short-name>`. PRs stay drafts. Never mark one ready and never merge. Correct a PR
  by restructuring it, not by adding a fix on top. Code added in one PR and deleted in a later one means the stack is
  shaped wrong. Commit messages, changelog fragments and validation follow `AGENTS.md`, "Conventional Commits",
  "Changelog fragments" and "Tests and validation".
- **Review gate.** Before finishing any PR, have its changes reviewed by a single fresh-context agent on Claude Opus 5.6
  at high effort. This is a demand for that model and effort. The prompt names the checkout root, the commit range and a
  findings file, and carries this charter: review the changes for general correctness (bugs, unhandled cases, broken
  invariants, wrong behavior against this plan's acceptance criteria), design (whether the shape of the change fits the
  codebase and the goal, and whether a simpler shape would) and idiomatic code for the languages involved; report
  findings to the named file, most severe first, with the file, the quoted code, what is wrong and the smallest fix;
  edit nothing and touch no VCS state. For changed tests, also give it the full text of `.agents/test-authoring.md`.
  Address the findings before moving on.
- **Resource watchdog.** Right after opening the log and before the first sub-agent, start the watchdog that ships with
  the `scode-build-goal` skill (`scripts/watchdog` beside its `SKILL.md`, symlinks resolved). Follow that skill's
  "Resource watchdog" section for running it under your harness, proving it works on throwaway status files first,
  acting on shortages and stale heartbeats, and the fallback. The status file is
  `farhelm-plan-direct-agent-turn-layout-watchdog.json` in the parent directory of this checkout, never in the record.
  Watch the checkout root, the home directory, `/tmp`, the status file's directory, your scratch directory and any build
  directory you create elsewhere, every 60 seconds at the default alert levels. On a shortage, stop launching work, free
  what this run owns and wait for `check` to pass. Run `check` before each launch. Record the handles in the log and
  stop the monitors at the end.
- **Decisions.** Log major design choices as they happen, labeled DECISION, with the alternatives. Routine forks within
  the scope are yours to settle.
- **Never ask in conversation.** Nobody is watching. Ask the maintainer nothing there, not even an optional question or
  an offer. Decide a fork and log it, or block. Put things worth knowing and possible follow-ups in the report. A
  material scope expansion, a weakened guarantee, a missing required behavior or an unapproved rule change that needs
  the maintainer is a block per `plans/.agents/executing.md`, "Executing one plan", step 10. A review finding or a log
  entry never authorizes one.
- **Off limits.** Never edit `plans/`, the docs pages under `website/src/content/docs/` or `scripts/docs-shots/`. Leave
  a short pointer in `website/docs-notes.d/` only for a gotcha the diff and `CONTRACT/` would hide. Never touch the live
  install.

## Done

Every PR exists as an open draft in one linear stack that together meets the acceptance criteria, each has passed its
review gate, and the latest `## Decisions` entry, if any, is satisfied. The last code PR removes the TODO entry this
plan covers. Merging isn't part of it.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

Lists from the planning review. Each edit under "Must change" is a step of the PR it names, made with the code that
makes the old text false. New wording may be adjusted to what gets built if the promise stays the same. The review runs
again per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and `.agents/spec-compliance-review.md`,
"Repeating a review". A rule change that isn't listed here and needs the maintainer is a block.

### Must honor

- R-GB1W8, R-K9N6P: an unknown update still shows once per run. Rely only on documented updates.
- R-N40W8, R-K1HWE: the ask bar's command, path and diff are never cut. Only a wholly visible option answers, and layout
  changes and ticks leave the 400 ms guard alone.
- R-BGGMT: diffs and the ask bar draw changed lines only.
- R-F20D9: at 720×560 and every text size, details shrink first and the draft, chips, warnings, recording and menu fit.
  Running, failed and outcome-unknown calls stay open. A preview is 12 lines. The row an answered request leaves shows
  the answer and isn't cut.
- R-P2FZ3: flat rows with a 2-cell gutter that holds the disclosure, running and failure marks.
- R-W4Y0S, R-Q76YA, R-9AFFA: folds survive updates, trims and reattach. The reader's row keeps its offset, also when a
  margin changes. Ticks and spacing leave row identity, cached sentences and the selection alone.
- R-NZ6AQ: the gutter, marks, band and body rule are never copied. The selection tint shows over the band.
- R-3WY57: no invented times, no group timer, today's time forms.
- R-6JJR1, R-S3PJN: one clock handle for the view.
- R-YHQG8, R-4WW0S, R-XNP4W: an animated glyph goes through the ticker and rests in inactive windows and under reduced
  motion.
- R-TVR0D, R-67S0N: escape before cutting, so a cut never hides or splits an escape. A cut head's accessible name is
  whole.
- R-R6TZG: status, turn number and times stay readable by assistive technology. Ticks aren't announced.
- R-ATSYP, R-A70GF: queued and `sending…` rows stay distinct from sent prompts, band included.
- R-VVYHG, R-0HQSX: the gap notice and closed line stay distinct from a normal completion.
- R-X7A0R: the dim first-line notice, the `exp` chip and `· exp` stay.
- R-EF4P7, R-27FD6, R-2P4J5, R-MC1DX: recording status in normal flow above the composer, at most ten ticks a second.
  Dictation's send, cancel and limit rules are untouched.
- R-7V91N: only the transcript, editor and status line follow the terminal text size.
- R-1S9PD, R-EDBS2: attachment refusals and upload failures stay visible beside the editor.
- R-99F5K: a remote loopback link still needs its hover shown before a click acts.
- R-QHC43, R-P8XKC, R-7Q1B1: the menu stays above the editor and ask bar with its own key hint. Scroll stops stay. Folds
  stay click-only.
- R-48XTJ: no branch on a harness.
- R-ZXHK1, R-WNZFC: theme tokens and whole-point sizes.
- R-VE9DD, R-RQX27: tests of cutting use the real text system. No `cfg(test)` branch changes the drawing.

### Must change

**1. R-GB1W8, detail, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`** (`02-session-info`; follows directly).
New first paragraph:

> `usage_update` and `session_info_update` are routine updates Farhelm has no use for. They are consumed without a
> notice and without checking their fields. A notice already in a transcript stays.

**2. R-Z6HX9, `CONTRACT/direct-agents.md`** (`03-transcript`; confirmed by the maintainer, 2026-12-21).

Summary, current:

> copying copies what the surface shows.

New:

> copying copies what the surface shows, except that a folded row cut at the pane's edge copies its whole line.

Detail, current:

> A folded row copies its visible summary, an open one its content; the gutter is never copied.

New:

> A folded row copies its summary line whole, even where the pane's edge cuts it. An open row copies its content. The
> gutter is never copied. While a folded row is cut, its links do nothing. They work once the row is open.

**3. R-P2FZ3, `CONTRACT/direct-agents.md`** (row text in `03-transcript`, header text in `04-chrome`; follows directly).

Summary, current:

> flat monospace rows in the terminal palette, a 2-cell status gutter, collapsible tool and thought rows, and a sticky
> turn header with the current operation on one line and plan progress (`plan n/m`).

New:

> flat monospace rows in the terminal palette, a 2-cell status gutter, each sent prompt on a full-width tinted band,
> collapsible tool and thought rows that take one line while folded, and a sticky turn header with the current operation
> on one line, plan progress (`plan n/m`) and elapsed time.

Detail, new, after the first paragraph:

> A folded thought, tool or group takes one line at every pane width. A line too long for the pane is cut at its edge
> and wraps in full once the row is open. No row marks where a turn starts. A turn that ends normally leaves one quiet
> row with its duration, or no row when the duration is unknown (R-3WY57). A cancelled, refused, limited or failed turn
> and a lost connection each say so in their own words.

**4. R-F20D9, rows, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`** (`03-transcript`; follows directly).

Summary, current:

> Click to expand or collapse a 12-line preview.

New:

> Click to expand or collapse a 12-line preview. A folded row takes one line, cut with `…`, and shows its whole first
> title line once open. A turn's start draws no row.

Detail, current:

> Every open drawer initially shows up to 12 body lines. The header takes the title's first line and any remaining title
> lines lead the body and count toward the 12.

New:

> A folded thought, call or group takes one line at every pane width, cut with `…` if needed. Every open drawer
> initially shows up to 12 body lines. Its header wraps to show the title's whole first line. Any remaining title lines
> lead the body and count toward the 12.

Detail, current:

> Show elapsed turn time in the running header and freeze it on the completion row.

New:

> Show elapsed turn time in the running header and freeze it on the completion row. A normal end without a known
> duration leaves no row. A cancelled, refused, limited or failed turn always leaves one, in its own words and color. A
> turn's start draws no row, so it never counts as a new line (R-Q76YA).

**5. R-NZ6AQ and R-NFHM0, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`** (`03-transcript`; confirmed by the
maintainer, 2026-12-21).

R-NZ6AQ, summary, current:

> Select whole rows and copy displayed sentences, stats and visible times

New:

> Select whole rows and copy displayed sentences (a cut folded row's in full), stats and visible times

R-NZ6AQ, detail, after "plus its stat and visible timing.":

> A folded row cut at the pane's edge copies its whole sentence, without the `…`.

R-NFHM0, summary, current:

> match links across styled host text (excluding escapes and ambiguous fragments)

New:

> match links across styled host text (excluding escapes, ambiguous fragments and every link in a cut folded row)

R-NFHM0, detail, after "A printed address that `web_target`'s strict rule refuses is no link.":

> While a folded row is cut at the pane's edge, none of its links gets a hover, check or click. Judge that from the
> painted layout.

**6. R-Q52B9, `CONTRACT/direct-agents.md`, and R-XJGTX, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`**
(`03-transcript`; follows directly from the brief's "weight, size and spacing").

R-Q52B9, summary, current:

> A directly integrated agent's transcript and prompt editor draw at the terminal text size and step with it,

New:

> A directly integrated agent's transcript and prompt editor draw at the terminal text size and step with it, with the
> transcript's times, stats and quiet notices and the status line one point smaller (never below the smallest terminal
> size),

R-Q52B9, detail, new:

> Secondary text stays on whole points (R-WNZFC). Warnings pinned above the editor, an approval's waiting time and key
> line, and the voice controls keep the size of the app's controls, so large terminal text doesn't crowd out the draft
> (R-F20D9).

R-XJGTX, detail, current:

> the transcript and the prompt editor draw at the shared terminal text size (R-0VDWM) and step with it (R-1G35Z)

New:

> the transcript and the prompt editor draw at the shared terminal text size (R-0VDWM), with secondary text one point
> smaller (R-Q52B9), and step with it (R-1G35Z)

**7. R-0STE1, `CONTRACT/direct-agents.md`** (`04-chrome`; follows directly from the brief).

Summary, current:

> with a distinct ready transition and a pre-first-turn ready cue that clears on the first turn

New:

> with a distinct ready transition and an `Agent ready` row that shows before the first turn and clears when it begins

Detail, current:

> `● ready` in green once it takes prompts, and a red line when its setup failed,

New:

> `● Ready` in green whenever it takes prompts and no turn is running, before and after turns alike, and a red line when
> its setup failed,

In the same section, "gets its own ready cue", "the cue shows again until", "shows the cue again too" and "so the cue
still appears after it" become "gets its own `Agent ready` row", "the row shows again until", "shows the row again too"
and "so the row still appears after it".

**8. R-F20D9, header and startup, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`** (`04-chrome`; follows
directly).

Summary, current:

> A ready agent's running turn shows the current operation on one line.

New:

> A ready agent's header shows a running turn's current operation on one line, else `● Ready`.

Detail, current:

> and for a ready agent the turn's own header while a turn runs or once the run has had one, else `● ready` (a prompt
> waiting or on its way does not change it)

New:

> and for a ready agent the turn's own header while a turn runs, else `● Ready`, before and after turns alike (a prompt
> waiting or on its way does not change it)

Detail, current:

> So when a launch prompt's turn starts before the move to ready (R-6A50T), neither shows.

New:

> So when a launch prompt's turn starts before the move to ready (R-6A50T), the header shows that turn and the row never
> appears.

Detail, current:

> show `● ready` again once the agent is ready, and the row too under its conditions: the conversation on screen has had
> no turn.

New:

> show the row again once the agent is ready, under its conditions: the conversation on screen has had no turn.

Detail, current:

> If the action would disappear, omit the turn number on screen before reducing the header's text size. Keep the turn
> number in the accessible name.

New:

> If the action would still disappear, reduce the header's text size. The turn number is only in the accessible name.

Each PR edits only the sentences it makes false, and adds its new tests to `enforced_by`. Record the header change and
the answer on cut rows in `spec-lore/HISTORY.md` beside the earlier entries for R-0STE1 and R-Z6HX9, and the smaller
secondary text with the controls that keep their size beside R-Q52B9's. Record the row and header decisions in
`spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`.

### Concerns

All "no": no message, checkpoint, stored state, installer, CLI, credential or destructive action changes, and the
session update is consumed in the shared ACP driver without a harness branch.

## Release note

No release note needed.
