# Improve shortened file edits in the chat view

NOTE: This file is addressed to the session that executes it, unattended, as one plan of the queue in `plans/`. It is
self-contained apart from the repository files it cites. The module spec tree stays authoritative over it, and a
`## Decisions` entry in this file wins over anything in its body that it contradicts.

## Goal

When a directly integrated agent makes a large edit, the chat view of the Farhelm interface shows a shortened version of
it. The user reviews the agent's work there, so what is missing has to be obvious and what is shown has to be the useful
part. Today neither holds: room for text is divided evenly even when most parts don't need it, parts past the 64th
vanish without a word, a very long changed line is cut before the place where it differs, and the `+/−` counts cover
only the lines that are left.

After this plan:

1. A call's room is shared by need. The result doesn't depend on the order of its parts, and an insertion, a deletion or
   a new file can use the room its empty side doesn't need.
2. A call that lost parts says how many, as "parts", on its folded row and again at the end of its open drawer.
3. An overlong changed line shows excerpts of the old and new text that start at the same place, around the first
   difference, with a marker at each end left out.
4. A shortened edit shows its real `+/−` totals from before the cut, including the parts past the 64th, always with the
   word `shortened`. When those totals aren't known, the counts are of what is left and the word is `partial`. This
   holds on the folded row, on the 12-line preview's toggle, in copies and for screen readers. A pane too narrow for the
   word and the counts gives up the counts.
5. In an open drawer a note sits directly under each shortened file.
6. Edits saved by older builds are marked `partial` wherever the saved data shows that something is missing. Totals are
   never invented for them.
7. Tool approval prompts stay separate from all this. They carry and show the exact action, uncut, with no cue or note.

An ordinary edit that fits looks as it did before.

## The checkout

This goal runs in the checkout the executing session runs in: the nearest Git worktree or jj workspace containing the
session's working directory (a `.git` file counts as well as a `.git` directory). First confirm that this checkout is
one of the project, the GitHub repository `scode/farhelm`: any of its remotes points there, over SSH or HTTPS, with or
without `.git`. Never try an enclosing checkout after the nearest one fails. If it isn't the project, stop before the
resume protocol, write nothing, the log included, and report that the goal has to be started from a checkout of the
project.

Every repository path in this file is relative to that checkout's root. Read the current state (commits, bookmarks, open
PRs, where `main` is) when you start. What this file says about code is how it stood at planning time, so check it
before relying on it.

## Working log and resuming

The working log is the plan's record, `plan/chat-shortened-file-edits`: the file `log.md` in the directory that
`cargo xtask records path plan/chat-shortened-file-edits` prints once you hold the claim
(`plans/.agents/outside-files.md`, "Files outside the repository"). Never create a log beside the checkout.

Right after the checkout check, invoke the `agent-resumeable` skill with that `log.md`. If the log exists, an earlier
holder already started. Read all of it and the record's `notes/`, compare it with what GitHub shows (open
`plan/chat-shortened-file-edits/*` PRs and their bookmarks), and carry on from there instead of starting over. The
resume check in `plans/.agents/executing.md`, "Executing one plan", step 7, applies. If it doesn't exist, this is a
fresh start. When records are pushed is in `plans/.agents/outside-files.md`, "When records are pushed".

Log major design decisions as they happen, each with a scannable `DECISION` label and the alternatives considered. The
maintainer goes through them later, and an unlogged decision is a hidden one.

## Execution mode: no workhorse

The maintainer chose no-workhorse mode for this plan.

- Never send a unit of your own decomposition to a weaker model or a lower effort than your own.
- Never invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, this is
  the maintainer's instruction to stop it.
- Sub-agents at your own model and effort are fine, and worth considering when they would finish the work sooner without
  costing quality. That is your call. Concurrent agents that could conflict can work in separate worktrees or jj
  workspaces, placed by `AGENTS.md`, "Agent scratch space", and you merge the results. You own the stack and every PR.
- Give each sub-agent a bounded unit within the outline below. A new mechanism the outline doesn't have is outside its
  task: it leaves that part undone and says so in its report, with the checks it ran and what is incomplete.
- Launch a sub-agent natively, with model and effort set explicitly where the mechanism allows. When the model isn't
  available natively, use the `scode-harness-shellout` skill.

These sub-agents are required by `plans/AGENTS.md`, "Sub-agents this file requires", and are exempt from the ban on
delegating to another model or effort:

- the resume check;
- the cold read of a Blocked question, and of the report;
- the spec-compliance review, on qualifying PRs and on the whole stack;
- the final user-facing text review, on the model that file names for it and no other.

The review gate keeps the model and effort demanded below. The scope reassessment review runs at your own model and
effort.

## Resource watchdog

Start this right after the resume protocol and before the first delegation or slow build. It is mandatory: a full disk
or an out-of-memory kill ends an unattended run with no other signal. Don't write a watchdog of your own. Use the Deno
script `scripts/watchdog` that comes with the `scode-build-goal` skill. Find the skill's directory at run time through
your harness, and resolve symlinks so that you always run the same file. The script's module docs describe each
subcommand's output.

**What it watches.** The status file is `farhelm-plan-chat-shortened-file-edits-watchdog.json` in the parent directory
of the executing checkout, derived as the skill's "Placing the files" section says. Never put it in the record's
directory. Pass each of these to `sample` as `--path`: the checkout's root, the home directory, the system's temporary
directory, the directory holding the status file, your own scratch directory, and any worktree or build directory you
later create on another filesystem (restart the sampler with it added). Sample every 60 seconds, with the script's
default alert levels.

**Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool, and
`watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
Every line either prints is a notification, and a quiet sample prints nothing. The observer reports `STALE` once the
status file is two sample intervals old, which catches a sampler that hangs without exiting. Keep the two in step:
whenever either is re-armed or restarted, stop the other and arm both again, observer first, then run `check`. An expiry
notice is routine. A monitor exit is a monitoring failure.

**Codex.** Load the `skillette` skill and use its `skillette-codex-wake-on-exit` entry for two separate runs: first the
observer, `watchdog observe --status <file> --exit-on-event`, then the sampler with the same arguments as in Claude
Code. Then run `check` and keep working. The observer goes first because it relays only events recorded after it
started. It exits with status 10 and prints the event, on the first new event or when the heartbeat goes stale. The
sampler never exits on purpose, so its run wakes you only if it dies. On an observer callback, acknowledge it and arm a
fresh observer. After a `STALE`, also stop the hung sampler with `wake-on-exit stop`, act on any alert in that run's
`stdout.log`, and arm a new sampler. Then run `check` and act. Stop your own runs only through their handles. The
wake-up arrives when the current turn ends, and only in an interactive session with a connected client. A `codex exec`
session uses the fallback.

**Fallback.** When the harness has neither mechanism, or the mechanism fails verification, say so in the log, run the
sampler as a plain background process, and rely on `check` before launches and at natural boundaries. Don't poll the
status file on a timer, don't lengthen the interval, and don't take a process-exit notification for delivery of the
alerts of a sampler that is still running. Without `deno` there is no watchdog at all, which counts as a dead monitor:
launches pause until it is installed.

**Verification.** In each session, before starting the real monitors, prove the mechanism on throwaway status files in
your scratch directory with `--interval 5`, run the same way as the real ones:

- a sampler with `--synthetic-alert` delivers an `ALERT`;
- a sampler killed through the `pid` in its status file is reported as an exit;
- a sampler with `--stall-after 2`, watched by its own observer armed first, produces `STALE` within two intervals of
  the sample it missed.

Stop the throwaway runs afterwards.

**Acting on it.** An `ALERT` or `WORSE` line, or `check` reporting a shortage, is an instruction to act. Stop launching
sub-agents and builds, remove worktrees and build caches this run owns, and wait for or stop your own sub-agent most
likely responsible. Resume launches only once `check` passes. If nothing the run owns can free enough, log the shortage
as a blocker and keep launches paused (`plans/.agents/executing.md`, "Executing one plan", says how to give a claim back
for a disk alert that can't be cleared). Never touch another agent's processes or directories. A `STALE` or `ERROR`
line, a monitor exit, or a `check` that fails on heartbeat age or an unreadable source pauses new launches until
monitoring is restored and `check` passes. Stop a hung sampler before starting its replacement, through its handle or
the `pid` in the status file, so that two never write the same file. A sampler that dies again before writing a sample,
or a source that stays unreadable after a restart, is logged as a blocker and not retried before the next natural
boundary, with launches still paused. `RECOVERED` and `FRESH` need nothing beyond that `check`. Run
`watchdog check --status <file>` before every new workload launch and at natural boundaries (a sub-agent returning, a PR
finished, a handoff).

**Lifecycle.** Log the monitor handles, the status file, the watched paths and the delivery mechanism, and carry the
watchdog's state in every handoff note. If the heartbeat is still fresh when a session starts, an earlier session's
monitors are running: stop them through the logged handles, or otherwise through the `pid` in the status file, before
starting your own. Ignore callbacks from runs this session didn't arm. A resumed session runs `check` before its first
launch, because the sampler doesn't repeat an alert it already delivered. Stop your monitors when the plan closes.

## Where the requirements come from

Keep these four sources apart. A reviewer may challenge the planner's choices, but not the maintainer's request or a
binding rule.

### 1. The covered TODO entry, verbatim

This is the one entry the plan covers. It is in `TODO.md`, under `## Plan follow-ups`.

> - **Improve shortened file edits in the chat view: room sharing, omitted-part counts, around-difference excerpts, and
>   real pre-cut totals.** Fix the remaining rough edges in how the chat view trims and summarizes large edit tool calls
>   in one coordinated follow-up (`review_feedback_queue/cut-diff-shows-untouched-lines-changed.md`; triage
>   `review_feedback_queue/distant-edits-drawn-as-rewrite.md` first so diff line-counting and trimming are not reworked
>   twice):
>   - Distribute a tool call's size budget dynamically across its parts regardless of order so longer edits borrow
>     unused room from shorter ones, and let pure insertions, pure deletions, and new files use the unused room from the
>     empty other side.
>   - Visibly report how many parts of a tool call were omitted past the 64-part cap even before expanding (saying
>     "parts" unless distinct file counts are known).
>   - When an overlong changed line still exceeds its room, show aligned before-and-after excerpts around the first
>     difference (marking omitted beginnings and endings) rather than only matching prefixes.
>   - Send and show real pre-cut `+/−` totals on the tool call's header row (including edits omitted past 64) alongside
>     a visible shortened cue everywhere counts appear — folded row, 12-line preview, copied summaries, and screen
>     readers — hiding the counts rather than showing them unqualified in narrow panes where the cue does not fit. Place
>     the truncation note directly under each shortened file when expanded instead of once after the last file, and mark
>     already-saved edits carrying the existing truncation note (or calls without full totals) as partial. Keep tool
>     approval prompts separate and complete. From plan `direct-transcript-reads-right`.

"Calls without full totals" means calls that were cut and lack totals. An edit that lost nothing has no totals on the
stream either, and it shows plain counts.

### 2. The maintainer's decisions

Don't reverse these.

- **Queue the plan now.** The entry asks to triage `review_feedback_queue/distant-edits-drawn-as-rewrite.md` first. The
  maintainer chose not to wait, and accepted that line counting, the choice of kept lines and the excerpts may be partly
  redone if that report is accepted later. So don't wait for it, don't build the real line diff it proposes, and leave
  the report in the queue. If its triage lands while you work, the scope here stays the same. Mention it in the report.
- **No-workhorse mode**, as above.
- **Review gate: Opus at high effort**, as below.
- **Spec updates are authorized.** The maintainer authorized all spec updates that follow from this plan, which covers
  every edit under `### Must change`. A rule change that isn't listed there and needs the maintainer is still a block.
- **No release note**, recorded in the last section.

### 3. Binding repository constraints

- One protocol bump, in the PR that adds the fields: `R-GHG95`, `R-BHMV9`, `R-62WE3`, `R-Y8JWQ`.
- Permission requests stay whole: `R-2G0T3`, `R-N40W8`.
- Events stay within 128 KiB and 512 parts. Older or hostile checkpoints restore without a panic, a silent gap or
  invented totals: `R-PS4ZX`, `R-77XBE`, `R-HADPJ`. The one loss that can't be recognized is the accepted gap in
  `R-F20D9`'s new text.
- Checkpoint formats 1 to 9 stay readable and their golden blobs byte-identical: `R-AE47K`, `R-FTVTY`.
- A completed call that a settled form's row stands for keeps its own row if any of its output was left out: `R-YC4WY`.
- How a call ended stays readable down to a 720×560 window, the accessible name and a copy keep the whole stat, and a
  cut row's links do nothing: `R-F20D9`, `R-R6TZG`, `R-Z6HX9`, `R-NZ6AQ`, `R-NFHM0`.
- `AGENTS.md`, "Code rules", "Conventional Commits", "Changelog fragments", "TODO.md and FLAKES.md", "Tests and
  validation" and "Instructions by path", each as it stands when you run.

### 4. The planner's implementation choices

These are proposals with reasons, already through a scope review and a spec-compliance review. You can depart from one
for a good reason that you log. A substantial departure goes through "Scope reassessment" first.

**Wire shape.** `ToolBody::Diff` gains `truncated: bool`. `ToolCallStarted`, `ToolCallUpdated` and `ToolCallFinished`
gain `diff_totals: Option<ToolDiffTotals>`, where `ToolDiffTotals { added: u64, removed: u64 }`, and
`omitted_parts: u32`. All default on read and are skipped when they hold their defaults. Set `truncated` only when a
changed line was left out or cut inside. Clamping the identical line kept beside an insertion or deletion loses no
change and never sets it. Fields rather than a closing text part, because text can name neither the file nor the size of
the whole edit, and an agent's own output could contain it.

**One diff type for approvals and the transcript.** `PermissionRequest` keeps sharing `ToolBody::Diff`, and decoding
refuses a `truncated` diff there. Splitting the type would duplicate validation and drawing with no difference a user
could see.

**One shared counting function.** `diff_line_counts(old, new) -> ToolDiffTotals` in `farhelm-proto`, where an empty text
has no lines. The supervisor uses it for totals, and the desktop for calls without totals, in place of its local
`diff_counts`.

**When totals are sent.** Only when the call had a diff, something was lost (`omitted_parts > 0` or a `truncated` diff),
and the supervisor still had the whole content. An ordinary uncut edit has none and shows plain counts.

**Room across parts.** Reduce each diff once, with `diff_as_drawn`. If the whole call fits its room, cut nothing.
Otherwise clamp each kept identical line to `MAX_SHARED_LINE`, measure what each part needs, and share the room so that
every part gets what it needs up to a common fair share, whatever the order.

**Room within a diff.** A small helper that allocates nothing. A new file gets all of the part's room. An insertion or
deletion gets all of it less the identical line kept on both sides. In a replacement, one side's unused room goes to the
other.

**Excerpts.** Only a side's first changed line is ever cut inside. When both sides have changed lines and either first
line is over its room, both excerpts start at the same place: the start of the line if the first difference fits in a
prefix, otherwise a character boundary shortly before the first difference. Mark an omitted beginning with
`[N bytes cut] … `, and reuse `clamp_line` on the rest for the ending. With no other side to align with, keep a prefix.

**One pass in `cut_tool_event`.** Remove the `shrink_body` pre-pass, so that the three event variants are unwrapped
once. `cut_tool_event` computes totals before cutting if the event has none, tries the `MAX_EVENT_BYTES / 6` text cut
first, and only then drops paths and parts. Dropped parts add to `omitted_parts`, saturating. `cut_marker` remains for
omitted **paths** only. A `CUT_DIFF_TEXT` from an older checkpoint stays last, outside the 64 and the count, and is
never added to a new event. `without_text` has to account for `truncated: true` when it measures a part.

**Restore.** Two steps in `restore_events`, around `fit_event`. They exist because `fit_event` returns an event that
already fits at its first line, so a small saved call is never cut again and would otherwise show plain counts.

1. _Before fitting_, for a tool event with no `diff_totals`, no `omitted_parts` and no `truncated` diff: if its last
   part, ignoring a trailing `CUT_DIFF_TEXT`, is exactly a `cut_marker` text that names parts, move that number into
   `omitted_parts`. If the text also named paths, leave a marker that names only the paths. Recognize it by building
   `cut_marker(paths, parts)` from the parsed numbers and comparing, in a small helper next to `cut_marker`, so that the
   format lives in one place.
2. _After fitting_, if the saved event had no `diff_totals`, clear any that fitting computed. This build's own saved
   events always fit, so one that needs cutting on restore came from an older build and may have lost parts without a
   word.

With these, `cut_tool_event` needs no check of its own for older content: a live event always starts whole or carries
its totals.

**The desktop's cue.** A call is _cut_ when any of its diffs is `truncated`, when `omitted_parts > 0`, or when its last
body part is `CUT_DIFF_TEXT`. A cut call says `shortened` if it has `diff_totals` and `partial` if not. The desktop
interprets no other text. It checks only the last part, where the supervisor always put the sentence, and leaves that
part out of text line counts.

**The row's stat.** Replace the flat string with a small `RowStat` that holds the counts, the cue, the omitted count and
how the call ended. An omitted count always comes with a cue.

**A narrow folded row.** Show everything if it fits. Otherwise give up the counts, then the number of parts, then the
cue if a status remains. Cut what is left last with `…`, never drop it. The counts go first because a missing part is
what the user can't otherwise notice. A call that isn't cut keeps today's cut from the start, so `exit unknown` survives
as it does now. If anything was cut or left out, the row counts as cut and its links do nothing. The accessible name and
a copy always have everything.

**The preview's toggle.** `… N more lines (shortened)` or `(partial)`, the singular included.

**Notes in an open drawer.** A `BodyLine::Note`, drawn by `Row::app` because the words are Farhelm's and must never be
linked, sits directly under each `truncated` diff: `Shortened to fit: some of this file's changed text is not shown.` At
the end comes `N parts not shown` when parts were left out, so that a scrolled 64-part drawer doesn't end silently. An
older call keeps its one sentence, since nothing says which of its files was cut. The text review may reword the notes,
but the per-file one has to stay true both when later lines are missing and when one long line is only cut inside.

## Implementation outline

The work extends paths that exist. In `crates/farhelm-supervisor/src/direct_agent/transcript.rs`, `fit_body` and
`fit_event` already hold a tool call to its bounds. In `crates/gui/farhelm-gui/src/direct_agent/`, `transcript.rs`
builds the rows and `view.rs` fits a folded row to its pane. Reuse these rather than building beside them:

- `diff_as_drawn` and `diff_common_lines` for every comparison, on both sides of the wire;
- `clamp_line` for the end of an excerpt, and `keep_within` for the last cut;
- `cut_marker` for omitted paths, and as the only definition of the older text's format;
- `RESTART_SEPARATOR` in `crates/farhelm-proto/src/direct_agent.rs` as the precedent for a string that the supervisor
  writes into checkpoints and the desktop has to recognize, which is what `CUT_DIFF_TEXT` becomes;
- `body_lines` and `body_row`, which drawers and approval details already share, and `drawer_into` for the preview.

New persistent state is limited to optional fields inside transcript events that a checkpoint already holds. There is no
new checkpoint format, table, preference, parser or subsystem. Expect a medium change: three PRs, roughly 350 to 550
lines of code without tests, specs and mechanical struct-literal updates. That is an estimate, not a target. The effort
is in the cutting code, the restore of older checkpoints and the narrow row.

Out of scope: a real line diff, context lines or line numbers in a diff, any change to what an approval sends or shows,
work groups' headers and the activity line, and the wording of anything else in the chat view.

Other queued plans, `direct-agent-codex` and `keep-typed-messages`, were expected to edit some of the same rules
(`R-PS4ZX`, `R-MG4R6`, `R-77XBE`, `R-F20D9`, and for Codex also `R-BGGMT` and `R-Z6HX9`). This plan depends on neither
and waits for neither. Edit those rules sentence by sentence so the landing rebase stays easy.

## The PR stack

Three PRs, in this order. The desktop comes before the supervisor on purpose. Its change is harmless while the new
fields are absent, and it already handles the older sentence. The other way around, a shortened edit would show no cue
at all between the two.

### PR 1: `plan/chat-shortened-file-edits/01-stream-fields`

The fields, their validation, the shared constant and counting function, and the protocol bump. Nothing the user sees
changes.

- `crates/farhelm-proto/src/direct_agent.rs`: add the fields and `diff_line_counts`. Move `CUT_DIFF_TEXT` here from the
  supervisor and export it, with its text unchanged.
- `PermissionRequest::validate` refuses a `truncated` diff. `DirectAgentOutput::validate` refuses `diff_totals` or a
  nonzero `omitted_parts` on an update or finish without a body.
- `crates/farhelm-proto/src/lib.rs`: raise `PROTOCOL_VERSION` by one from the value on your stack's base (119 at
  planning time), with the test that pins it.
- Update struct literals wherever the compiler asks, tests included.
- **Specs:** `R-MG4R6` and `R-77XBE` (`### Must change`, 1 and 2), and an entry for the new protocol version in
  `spec-lore/crates/farhelm-proto/HISTORY.md`. Don't edit `R-BGGMT` here: what its new text describes arrives in PR 3.
- **Tests:**
  - round trips that cover the new fields on all three events and on the diff (`R-BXCXR`), and defaults left out of the
    JSON;
  - both refusals, and that the transcript's cut record of a permission request still validates;
  - `diff_line_counts` edge cases, and that it counts a whole diff and its `diff_as_drawn` reduction the same.

### PR 2: `plan/chat-shortened-file-edits/02-show-shortened-edits`

What the desktop shows.

- `crates/gui/farhelm-gui/src/direct_agent/transcript.rs`:
  - store the totals and the omitted count on `ToolCall`. Replace them together with a supplied body, and keep them when
    an update has none;
  - `absorbed()` also requires `omitted_parts == 0 && diff_totals.is_none()`;
  - use `diff_line_counts` in place of `diff_counts`;
  - add `RowStat`, `BodyLine::Note`, and the cue on `drawer_into`. Thoughts pass no cue, and `detail_rows` never draws a
    note.
- `crates/gui/farhelm-gui/src/direct_agent/view.rs`: `folded_title` applies the narrow row's order within the share of
  the row it uses today. `stat_label` keeps the whole stat as its accessible name whatever is drawn. `copy_selection`
  copies the whole stat.
- **Specs:** `R-F20D9`, `R-Z6HX9`, `R-NZ6AQ` and `R-NFHM0` (`### Must change`, 3 to 6), with their history entries.
- **Tests**, with the real text system (`R-VE9DD`):
  - an uncut edit shows no cue. A cut one shows `shortened` with totals and `partial` without. A call that ends with the
    older sentence, and one with left-out parts and no edit, show `partial`;
  - where the cue and the omitted count fit but the full stat doesn't, the row reads `shortened · N parts not shown`;
  - a completed shortened edit at the pane's narrowest and the largest text still shows some of its cue;
  - an uncut command still cuts its line count first, and a command with left-out parts keeps `exit unknown` at 720×560;
  - links are off when anything is cut or left out, and on for a `shortened` edit that fits;
  - copies and the accessible name keep everything at every width;
  - the toggle's cue, singular included. Per-file notes in place, drawn as app text without links. The closing note
    about left-out parts;
  - `absorbed()` is false for a form-linked call whose parts were all left out;
  - approval details show no cue and no note.
- If a rendered golden scene changes on purpose, update the desktop goldens as `plans/AGENTS.md`, "Trivial fixes go in
  the work, not the report", describes.

### PR 3: `plan/chat-shortened-file-edits/03-share-room-and-count`

What the supervisor cuts and counts, and the bookkeeping. This is the last code PR.

- `crates/farhelm-supervisor/src/direct_agent/transcript.rs`: `fit_body` returns the body with its totals and omitted
  count, both taken before the 64-part cap and any cut. A part whose path the stream can't carry is still left out
  uncounted. Then the room sharing, the excerpts, `truncated` in place of the sentence, and the single pass in
  `cut_tool_event`.
- `crates/farhelm-supervisor/src/direct_agent/checkpoint.rs`: the two restore steps.
- `crates/farhelm-supervisor/src/direct_agent/acp.rs`: pass the new fields into the three events. `Supplied::of`, which
  builds permission requests, stays untouched.
- **Comments:** give `CUT_DIFF_TEXT` this doc, which is true only from this PR on: "What earlier supervisors put last in
  a tool call's body when a diff in it lost changed lines. Checkpoints still hold it and viewers recognize a shortened
  call by it, so the text never changes (R-BGGMT)." These docs go stale and need updating: `ToolBody::Diff`, `fit_body`,
  `fit_event`, `cut_body_text`, `cut_diff` (its accepted gap), `cut_tool_event`, `has_too_many_parts`,
  `CUT_MARKER_ROOM`, `restore_events`, the module header, and those of the tests about the closing sentence. Cite
  `R-BGGMT` and `R-77XBE` instead of restating when totals are absent.
- **Specs:** `R-BGGMT` and `R-PS4ZX` (`### Must change`, 7 and 8), with history and the manifest's summary allowance.
  Update `enforced_by` of both rules for every test that is renamed, added or changes meaning. Among them are
  `a_change_too_long_to_show_keeps_its_first_lines_and_says_so`, `an_enormous_line_is_cut_without_moving_the_change`,
  `the_sentence_about_a_cut_diff_is_no_part_of_the_call` and
  `an_older_checkpoints_full_body_of_cut_diffs_is_fitted_valid`. `R-HADPJ` in the supervisor's contract cites the last
  one too.
- **Tests:**
  - sharing gives the same result in any part order. Insertions, deletions and new files use the empty side's room. An
    enormous identical line takes no share from the others;
  - a call that fits keeps its identical lines whole, and a clamped identical line alone leaves `truncated` unset;
  - with a short first line and an enormous second one, the second is left out whole and the diff is `truncated`;
  - excerpts start at the same place on both sides, also when only one side is over its room, with multi-byte text, and
    when only the line ending differs;
  - totals and the omitted count past 64 parts. Totals when only paths or escaping push a whole call over the bound. 64
    `truncated` diffs stay within it;
  - restore: a small saved call ending in `… [6 parts not shown]` comes back with `omitted_parts: 6` and no totals. The
    text that names paths and parts is split correctly. The same text in live output changes nothing. An oversized older
    call gets no totals. The older sentence survives with 64 and with 512 parts and with huge paths.
    `omitted_parts: u32::MAX` doesn't overflow;
  - permission requests stay whole.
- **Bookkeeping, in this PR:**
  - remove the covered entry, "Improve shortened file edits in the chat view: room sharing, omitted-part counts,
    around-difference excerpts, and real pre-cut totals", from `TODO.md`, whole;
  - remove `review_feedback_queue/cut-diff-shows-untouched-lines-changed.md` and its line in
    `review_feedback_queue/INDEX.md`. What remains of that item is parts dropped silently past 64 and room that isn't
    shared, and this plan fixes both (`review_feedback_queue/AGENTS.md`, "Lifecycle");
  - leave `review_feedback_queue/distant-edits-drawn-as-rewrite.md` in place.

### Files the plan expects to touch

- `crates/farhelm-proto/src/`: `lib.rs`, `direct_agent.rs`, `direct_agent/tests.rs`, `direct_agent/CONTRACT.md`
- `crates/farhelm-supervisor/src/direct_agent/`: `transcript.rs`, `acp.rs`, `acp/tests.rs`, `checkpoint.rs`,
  `checkpoint/tests.rs`, `runtime/tests.rs`, `CONTRACT.md`
- `crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs`
- `crates/gui/farhelm-gui/src/direct_agent/`: `transcript.rs`, `transcript/work.rs`, `view.rs`, `tests.rs`,
  `CONTRACT.md`, `INTERNALS.md`, and in `tests/` the files `questions.rs`, `rendering.rs`, `work.rs`, `geometry.rs`,
  `pinned_time.rs` and `tables.rs`
- `crates/gui/farhelm-gui/src/goldens/direct_agent.rs`
- `CONTRACT/direct-agents.md`
- `spec-lore/HISTORY.md`, and `HISTORY.md` under `spec-lore/crates/farhelm-proto/`,
  `spec-lore/crates/farhelm-supervisor/src/direct_agent/` and `spec-lore/crates/gui/farhelm-gui/src/direct_agent/`
- `releasing/changelog.d/long-edits.md`, `TODO.md`, `review_feedback_queue/INDEX.md` and the feedback item above

A file missing here is not a problem in itself. Route it with `scripts/spec-for` like the rest.

## PR discipline

- Build a linear stack with the `jjstack` skill. Bookmarks are `plan/chat-shortened-file-edits/<nn>-<short-name>`, as
  above.
- PRs are drafts. Never mark one ready and never merge. The landing monitor does that.
- The stack's base is `main@origin` as `plans/.agents/executing.md`, "Executing one plan", step 6, sets it up, or this
  plan's own open PRs on a resume. It is never another plan's PRs. After step 6, don't rebase onto `main@origin` again,
  neither between PRs nor before delivery. If `main` moves in a way that matters, say so in the report.
- A PR that needs correcting is restructured, not corrected by a later one. That includes PRs an earlier holder built.
  Code added in one PR and deleted in a later one means the stack has the wrong shape.
- Before every push of a bookmark, follow step 9 of the same section.
- Never edit `plans/`. The plan's state moves only through the queue script.
- Never edit pages under `website/src/content/docs/` or anything under `scripts/docs-shots/`. This plan doesn't change
  the public custom-agent contract, so the exception for `custom-agent-contract.md` doesn't apply. No note in
  `website/docs-notes.d/` is planned, since the change is plain from the diff and the contracts.
- For commit messages and PR titles follow `AGENTS.md`, "Conventional Commits", for changelog fragments its "Changelog
  fragments", and for checks its "Tests and validation" with the files that section names. Follow them as they stand
  when you run. Nothing here adds to them or replaces them.
- PRs 2 and 3 each update the existing fragment `releasing/changelog.d/long-edits.md` for their own change, since it
  describes the behavior this plan replaces. If a release has swept it by then, add a new fragment.
- Fold a small, obvious and unambiguous detail into the PR that owns it (`plans/AGENTS.md`, "Trivial fixes go in the
  work, not the report").

## Review gate

Every PR gets one independent review before it is finished. This is an explicit demand for **`opus` at `high` effort**:
a single agent with fresh context, meaning it starts with none of this session's conversation. Don't choose another
model or effort for it, and don't replace it with a swarm. Launch it natively or through the `scode-harness-shellout`
skill, which owns the launch mechanics. If Opus can't be reached at all after retrying, that is a block, not a reason to
substitute.

The reviewer has no other context, so its prompt carries this charter in full:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

The prompt also gives the root of the checkout, the commit range or bookmark to review, this goal file with its
acceptance criteria and any `## Decisions`, and the findings file in your scratch directory. Where the PR changes tests
or fixtures, add what `AGENTS.md`, "Tests and validation", says to supply to the reviewer.

Address what it finds before moving on, and log how each finding was settled. A finding is not authorization to widen
the scope or weaken a guarantee. Finish this gate before starting a PR's spec-compliance review, so that code fixes
don't invalidate a finished one.

## Scope reassessment

Before implementing a substantial departure from the outline, get a fresh-context review of it at your own model and
effort, with the charter below. A new parser, recovery step or compatibility layer can signal such a departure. So can a
new mechanism that does the job of an existing one, or a generalization the outline didn't plan. These are examples, not
a blacklist. Repeated corrective reviews of the same component also call for reassessing whether it is needed before
another repair round. Don't review every helper, and use an existing review checkpoint when it can answer the question.

Supply the TODO entry, the maintainer's decisions, the outline, the current diff, and the proposed departure: what
changed, why it is needed, and which simpler alternative was ruled out. Name the private findings file in the prompt.
The charter, in full:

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

A close call between reuse and duplication is a routine fork when every option stays within the agreed scope: decide it
after the reassessment and log it as a DECISION. A departure that expands the scope or weakens a guarantee falls under
the next section.

## When you hit a fork

Nobody is watching this conversation, and a question asked in it stalls the plan until someone happens to look. So never
ask the maintainer anything there: no direct question, no question tool, no approval or plan-mode prompt, no optional
offer such as "should I also", no menu of next steps, and no turn that ends waiting for a confirmation. This holds
whatever a skill or your harness suggests (`plans/AGENTS.md`, "Unattended means no questions").

Every fork goes one of two ways:

- **You decide it.** This covers routine implementation choices within the agreed scope. Take the option that best fits
  this plan, its `## Decisions` and the specs, log it as a DECISION, and carry on. You may remove machinery the planner
  proposed when the requested behavior and the repository's rules still hold without it.
- **It is a block.** This covers a decision only the maintainer can make: a material expansion of scope, a weakened
  guarantee, a requested behavior left out, or a rule change that needs the maintainer and that this file doesn't
  approve. First finish the independent work that is authorized. Then push what is consistent, write the question, and
  block as `plans/.agents/executing.md`, "Executing one plan", step 10, says. A logged decision or a review finding
  never stands in for that answer.

Things the maintainer should know, optional extras and possible follow-ups go into the report as statements. None of
them is a reason to stop. If a `## Decisions` entry reduces the scope, drop the excluded code and checks instead of
keeping them as hidden requirements.

## Finishing

Follow `plans/.agents/executing.md`, "Executing one plan", steps 11 and 12. After the whole-stack spec-compliance
review, run the user-facing text review once (`.agents/user-facing-text-review.md`). It covers the cue words, the notes,
the toggle, and the toggle's hover help, `Show every line`, which is untrue for a cut call. Settle that hover help even
if the review doesn't raise it (`R-4J7VJ`, `R-01W00`). If the toggle's words change, change their quotation in
`R-F20D9`, `R-Z6HX9` and `R-NFHM0` together.

## Done

The goal is achieved when all three PRs exist as open drafts in a linear stack, meet the acceptance criteria below, and
have each passed their review gate, and when the latest `## Decisions` entry, if there is one, is satisfied. Merging is
not part of it. Delivering the report is your closing step as executor, not part of the goal.

Acceptance criteria, over the whole stack:

- [ ] The seven outcomes under "Goal" hold, each backed by a test from the lists above.
- [ ] No permission request is shortened, marked or annotated, and decoding refuses one with a `truncated` diff.
- [ ] No counts of a cut call appear without `shortened` or `partial` at any pane width or text size, on screen, in a
      copy or in an accessible name. The one exception is the accepted gap for older calls that dropped parts without
      recording it.
- [ ] A restored older call never gets totals, and restoring never panics or drops an event silently.
- [ ] `PROTOCOL_VERSION` rises exactly once, in PR 1. Checkpoint formats and their golden blobs are unchanged.
- [ ] Every edit under `### Must change` is made in its PR, and `python3 -B scripts/spec-for check` passes on each PR.
- [ ] The covered `TODO.md` entry is gone, and so are the fixed feedback item and its index line.

## Spec compliance

The planning review ran on the draft in three shards, over two passes, and its findings are worked into the text above
and below. At execution, `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, say when the review runs.
All three PRs edit spec files, so each one gets it, and then the whole stack does. What needs another pass after a fix
is decided only by `.agents/spec-compliance-review.md`, "Repeating a review". Text and spec corrections verified locally
under that rule don't restart ordinary code review, scope reassessment or unaffected runtime checks.

A rule change that isn't on the `### Must change` list and needs the maintainer (`.agents/spec-compliance-review.md`,
"Rules that need the maintainer") is a block. Any other unlisted rule edit is an explicit co-change, reviewed on its
merits.

### Must honor

- `R-2G0T3`, `R-N40W8`: approval prompts carry and show the exact, uncut action from the request's own data, with no cue
  or note.
- `R-YC4WY`: a form-linked call keeps its row if any of its output was left out.
- `R-P2FZ3`: a folded row takes one line at every width and wraps in full once open. Group rows and the activity line
  stay as they are.
- `R-3WY57`: tool times stay separate from the stat, with their room and labels.
- `R-Q52B9`, `R-XJGTX`: stats, cues and notes follow the terminal text size.
- `R-VVYHG`, `R-RRTQ6`, `R-0HQSX`: transcript bounds and durability are unchanged.
- `R-TVR0D`, `R-07RYQ`, `R-67S0N`, `R-7KPFS`, `R-BHA03`, `R-N9C6S`: agent and host text, excerpts included, is drawn
  escaped. Only Farhelm's own words are app text.
- `R-R6TZG`: the whole stat, the notes and the toggle's words reach assistive technology at every width.
- `R-4J7VJ`, `R-01W00`: the preview toggle's hover help stays true for a cut call.
- `R-W4PPP`, `R-A06TZ`, `R-7Q1B1`, `R-K1HWE`, `R-1AA63`: no new tab stops or focus moves. Scrolling and the ask bar's
  guard stay as they are.
- `R-W4Y0S`, `R-Q76YA`, `R-9AFFA`: fold choices, following and row measurement survive. A changed stat is a changed row.
- `R-48NJ4`, `R-6TMK4`: an undecodable message goes through the existing fault path.
- `R-A373P`, `R-3WZ1J`, `R-ZXHK1`, `R-KB6F9`, `R-NJES0`, `R-SAMRN`, `R-VE9DD`, `R-44AXK`, `R-RQX27`, `R-T2TN6`,
  `R-4K6V3`, `R-8MRC4`, `R-G645K`: readable panes, theme tokens, counted clipboard writes, labeled controls, and GUI
  construction and test rules.
- `R-GHG95`, `R-BHMV9`, `R-62WE3`, `R-Y8JWQ`: one protocol bump, with the fields.
- `R-AF6SM`, `R-HECB1`, `R-JS9B1`, `R-5V0X2`: no code for another protocol version's messages. Recognizing
  `CUT_DIFF_TEXT` reads stored data.
- `R-5MTN3`: the types, `CUT_DIFF_TEXT` and `diff_line_counts` exist once, in `farhelm-proto`.
- `R-6A50T`, `R-7KWMV`, `R-W3HK1`, `R-1RGP7`, `R-5B6V2`, `R-BXCXR`: snapshot, bounds, envelope, call identity and
  round-trip samples.
- `R-4DZA6`, `R-G31KT`: the helm relays the stream unchanged and within its bounds.
- `R-AE47K`, `R-FTVTY`, `R-HADPJ`: older checkpoints stay readable, golden blobs byte-identical, with no panic and no
  silent gap.
- `R-FZ8NX`, `R-7J8AC`, `R-W79B6`, `R-A2BX8`, `R-SNEXS`, `R-02TNB`: no stored data is lost, and what sessions and hosts
  hold is unchanged.
- `R-K9N6P`, `R-48XTJ`: documented agent fields only, no per-agent branch.
- `R-BN9KY`, `R-569FE`, `R-765KA`, `R-B9WN9`: remote input is validated, and the global trust and scope rules hold.
- `R-STXSN`, `R-SMCM7`, `R-F64VS`, `R-4DGJ9`, `R-QDBET`, `R-5HAG9`: root authority and language rules. Rules about the
  same behavior change together.
- `R-C3KTG`, `R-07KG1`, `R-9ET1B`, `R-8F135`, `R-TPVZ8`, `R-WKWRY`: crate layering, wire tests and lints.

### Must change

All eight are **routine** edits: each follows directly from the TODO entry. None was put to the maintainer word by word.
The maintainer's authorization of all spec updates that follow from this plan covers them, `R-77XBE`'s new refusal on
permission requests included, which only tightens a guarantee.

The new texts have been reviewed but not run through `python3 -B scripts/spec-for check`. Fit them to what it asks
without changing their meaning. If a rule's current text has moved on since planning, keep what the newer text adds.
Date each history entry with the day of the edit.

#### 1. `R-MG4R6`, detail (PR 1, routine)

In `crates/farhelm-proto/src/direct_agent/CONTRACT.md`.

- **Current:** "tool calls with a coarse kind and a diff or text body,"
- **New:** "tool calls with a coarse kind and a diff or text body, where an event with a body can mark its diffs as
  shortened and carry the whole edit's line counts and the number of parts left out (R-BGGMT, R-77XBE),"

#### 2. `R-77XBE`, summary and detail (PR 1, routine)

In `crates/farhelm-proto/src/direct_agent/CONTRACT.md`. Add both refusal tests to `enforced_by`.

- **Current summary:** "(a permission request or a choice offers at least one option, a question asks at least one
  field)"
- **New summary:** "(a permission request or a choice offers at least one option, a question asks at least one field, a
  permission request has no shortened diff, and an event without a body has no counts for one)"
- **Current detail:** "A permission request offers at least one option."
- **New detail:** "A permission request offers at least one option, and none of its diffs is marked `truncated`: what
  the user approves is never shortened (R-2G0T3). A tool call update or finish without a body carries neither
  `diff_totals` nor a nonzero `omitted_parts`, which describe a body."

#### 3. `R-F20D9`, summary and detail (PR 2, routine)

In `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`. Add the new tests to `enforced_by`, and update the size
allowances in this module's manifest if `spec-for check` asks.

- **Current summary:** "A folded row takes one line, cut with `…`, and shows its whole first title line once open."
  Nothing about shortened calls.
- **New summary:** keep that sentence and add after it:

  > A tool call marked as cut for length (R-BGGMT, R-PS4ZX) says so wherever its counts show: `shortened` beside an
  > edit's `+/−` totals from before the cut, `partial` when it lacks those totals, and how many parts were left out. A
  > narrow folded row gives up the counts before it would show them without that word (gap for older saved calls in
  > detail).

- **Current detail:** "When a folded command's count and status don't fit their share of the row, cut the line count
  first. `exit unknown` and the duration stay readable down to a 720×560 window at the default text size." Nothing about
  shortened calls.
- **New detail:** keep that paragraph and insert after it:

  > A tool call can reach the app cut for length (R-BGGMT, R-PS4ZX). Its row then shows an edit's `+/−` totals from
  > before the cut with `shortened`, as in `+1234 −567 · shortened · 12 parts not shown · failed`. If such a call has no
  > totals, the counts are of what is left and the row says `partial` instead. That goes for a call with left-out parts
  > and no edit, and for an edit saved by an older build with the sentence that it is too long to show in full. A call
  > that lost nothing has no totals either, and shows its counts without a word. Say `parts`, not files, since one file
  > can have several.
  >
  > If that doesn't fit a folded row's share, leave out the counts first, then the number of parts, then the word if a
  > status remains. Cut what is left last with `…` rather than leave it out. A row with any of it cut or left out counts
  > as cut for its links and its copy (R-Z6HX9), and its accessible name keeps everything. The words that open the rest
  > of a preview carry `shortened` or `partial` too, because the lines they count are only those that are left.
  >
  > In the open drawer, a note directly under each shortened file says that some of its changed text is missing, and a
  > last line says how many parts were left out. Both are the app's own words and never links. An older edit keeps its
  > one sentence at the end, since nothing says which of its files was cut. Accepted gap: a call saved before parts past
  > the 64th were counted can have lost some without a word. Nothing saved tells it from a whole one, so its counts show
  > without `partial`.

- **History**, in `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`:

  > (R-F20D9): a shortened tool call shows its totals from before the cut and says that it is shortened. The counts used
  > to cover only the lines that were left. In a narrow row the counts go before the number of missing parts, since a
  > missing part is what the user can't otherwise notice. The app doesn't interpret the older `… [N parts not shown]`
  > text itself, because an agent's output could contain it. Source: TODO entry "Improve shortened file edits in the
  > chat view", plan `chat-shortened-file-edits`.

#### 4. `R-Z6HX9`, summary and detail (PR 2, routine)

In `CONTRACT/direct-agents.md`.

- **Current summary:** "except that a folded row cut at the pane's edge copies its whole line with long paths still
  shortened, and a folded or narrowed work-group header its full untruncated summary row with displayed timing (never
  hidden bodies). A cut folded row's links do nothing."
- **New summary:** "except that a folded row that doesn't fit the pane copies its whole line, counts and status with
  long paths still shortened, and a folded or narrowed work-group header its full untruncated summary row with displayed
  timing (never hidden bodies). While a folded row doesn't fit, its counts and status included, its links do nothing."
- **Current detail, first place:** "A folded row copies its whole summary line with long paths still shortened, even
  where the pane's edge cuts it."
- **New detail, first place:** keep it and add: "That includes its counts and status in full, also where a narrow pane
  cuts them or leaves some out (R-F20D9)."
- **Current detail, second place:** "While a folded row is cut, its links do nothing."
- **New detail, second place:** "While the pane cuts a folded row, its counts or its status, or leaves some of them out,
  its links do nothing. An edit marked `shortened` or `partial` keeps its links as long as the row itself fits."
- **History**, in `spec-lore/HISTORY.md`:

  > (R-Z6HX9): the 2026-12-21 exception for copying a cut folded row, and the rule that its links do nothing, also cover
  > a row that leaves out some of its counts or status in a narrow pane. Both follow from the earlier choice. Source:
  > plan `chat-shortened-file-edits`.

#### 5. `R-NZ6AQ`, detail (PR 2, routine)

In `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`.

- **Current:** "A folded row cut at the pane's edge copies its whole sentence, without the edge's `…` but keeping the
  `…` in each shortened path (R-Z6HX9)."
- **New:** keep it and add: "Its stat is copied whole too, whatever a narrow pane cuts or leaves out of it (R-F20D9)."

#### 6. `R-NFHM0`, detail (PR 2, routine)

In `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`.

- **Current:** "While a folded row is cut at the pane's edge, none of its links gets a hover, check or click."
- **New:** "While a folded row is cut at the pane's edge, or its stat is cut or partly left out (R-F20D9), none of its
  links gets a hover, check or click." The sentence after it stays.

#### 7. `R-BGGMT`, summary and detail (PR 3, routine)

In `crates/farhelm-proto/src/direct_agent/CONTRACT.md`.

- **Current summary:**

  > A viewer draws a diff as changed lines only; the supervisor drops only byte-identical surrounding lines so both draw
  > identically (R-2G0T3), and shortens a tool call's diff, never a permission request's, only within its changed lines,
  > saying so in the call's body; changing either side bumps the protocol unless every desktop at that version still
  > draws the same lines (detail).

- **New summary:**

  > A viewer draws a diff as changed lines only; the supervisor drops only byte-identical surrounding lines so both draw
  > identically (R-2G0T3), and shortens a tool call's diff, never a permission request's, only within its changed lines,
  > marking that diff `truncated` and giving the call the whole edit's line counts where it still knows them; changing
  > the drawing, the counting or the reduction bumps the protocol unless every desktop at that version still draws and
  > counts the same lines (detail).

- **Current detail**, the passage to replace:

  > If it is still too long for its event (R-PS4ZX), the supervisor keeps the first changed lines of each side and
  > leaves out the later ones, never the identical line beside a pure insertion or deletion, and a text part at the end
  > of the call's body says that some of its changes are missing. So cutting never makes a line outside the changed
  > region look like a change. Only a first line too long by itself is cut inside, with its own marker, and so is a long
  > identical line kept beside an insertion or deletion, the same on both sides, so that it is still not drawn. Accepted
  > gap: two first lines that are cut inside can come out the same, and then no change is drawn and only the text part
  > tells of it.

- **New detail** for that passage:

  > If the call is still too long for its event (R-PS4ZX), the supervisor keeps the first changed lines of each side of
  > a diff and leaves out the later ones, never the identical line beside a pure insertion or deletion, and marks that
  > diff `truncated`. Room that one part of the call, or one side of a diff, doesn't need goes to those that do,
  > whatever their order. So cutting never makes a line outside the changed region look like a change. Only a side's
  > first changed line is ever cut inside, when it is too long by itself or when the other side's is, with a marker for
  > each end left out. When both sides have changed lines, both cuts start at the same place: the start of the line, or
  > shortly before the first difference. In a call that is too long, a long identical line kept beside an insertion or
  > deletion is cut too, in any of its diffs and the same on both sides, so that it is still not drawn. That alone
  > doesn't make the diff `truncated`, since no change is missing.
  >
  > A call with a `truncated` diff or with parts left out (`omitted_parts`) carries `diff_totals`: the added and removed
  > lines of all its diffs before any cut, counted as a viewer counts a whole diff (`diff_line_counts`, where an empty
  > text has no lines). They are absent when the call has no diff, or when the supervisor can't know that it has the
  > whole content, as with a call from an older checkpoint. Such a call's body can end with the text `CUT_DIFF_TEXT`,
  > which earlier supervisors wrote instead of the mark. Viewers recognize those calls by that text, so it never
  > changes. Accepted gap: when the room is too small for the markers and the difference, two first lines that are cut
  > inside can come out the same, and then no change is drawn and only the mark tells of it.

- **Current last sentence:** "so changing the drawing or the reduction bumps the protocol (R-BHMV9), unless every
  desktop build at that version still draws the whole texts' changed lines from either build's reduction."
- **New last sentence:** "so changing the drawing, the counting or the reduction bumps the protocol (R-BHMV9), unless
  every desktop build at that version still draws and counts the whole texts' changed lines from either build's
  reduction."
- **Manifest**, same file: in the `summary` allowance, replace "about 3.5 KB" with the size `spec-for check` reports,
  and add "R-BGGMT also says how a shortened diff is marked and counted".
- **History**, in `spec-lore/crates/farhelm-proto/HISTORY.md`:

  > (R-BGGMT): supersedes the text part that said a diff was cut. A text part could name neither the file nor the size
  > of the whole edit, and the counts beside it covered only the lines shown. The mark is now a field of the diff, and
  > the counts and the number of parts left out are fields of the event, so neither takes a part's place. The old text
  > stays as `CUT_DIFF_TEXT` because checkpoints hold it. Source: plan `chat-shortened-file-edits`.

#### 8. `R-PS4ZX`, detail (PR 3, routine)

In `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`. The summary stays true and unchanged.

- **Current**, the passage to replace:

  > A tool call event is measured as the whole encoded event: its paths, labels and escaped text count, and one that its
  > paths still keep past the bound, or whose body has more parts than the stream allows (R-77XBE) once the text part
  > about a cut diff is added, as an older checkpoint's can, keeps the paths that fit and at most 64 of the parts that
  > fit, and says how many it left out. The text part that says a diff was cut (R-BGGMT) comes last, uses up none of the
  > 64 and never counts as left out.

- **New:**

  > A tool call event is measured as the whole encoded event: its paths, labels and escaped text count, and one that its
  > paths still keep past the bound, or whose body has more parts than the stream allows (R-77XBE), as an older
  > checkpoint's can, keeps the paths that fit and at most 64 of the parts that fit. Parts left out, then or when the
  > agent's own content was first held to 64, are counted in `omitted_parts` (R-BGGMT). Paths left out are counted in a
  > text part at the end of the body. A part whose path the stream can't carry is left out uncounted. A call restored
  > without `diff_totals` never gets them from what is left of it. If an older build's text at the end of its body
  > counts parts left out, a restore moves that number to `omitted_parts`. An older checkpoint's text about a cut diff
  > (R-BGGMT) stays last, uses up none of the 64 and never counts as left out.

- The two sentences after it, "An update that carries no body says nothing: ..." and "That cut is made before the event
  is kept or shown, ...", stay.
- **History**, in `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`:

  > (R-PS4ZX): the number of parts left out moved from a text part to `omitted_parts`, so the 64-part cap on what the
  > agent sent is reported too. It used to drop parts silently. A restore turns the older text into that number, so that
  > viewers need not interpret text an agent could have written. An agent's own closing text with exactly those words is
  > then taken for it, which at worst marks a whole call `partial`. A restored call without totals gets none, because
  > they could only count what is left. Source: plan `chat-shortened-file-edits`.

### Planning checklist of concerns

- **`R-3BX7G` (supervisor wire): yes.** New fields, stricter decoding, the sentence no longer sent, one protocol bump.
  Contracts opened: `crates/farhelm-proto/CONTRACT.md` and its `direct_agent`, `grid` and `launch` contracts,
  `crates/SHARED/agent-credentials.md`, `CONTRACT/durability-and-upgrades.md`, the supervisor's and the desktop's
  `direct_agent` contracts, and `crates/farhelm-helm/src/sessions/CONTRACT.md`. The grid, launch and credentials
  contracts are unaffected.
- **`R-6D400` (terminal and agent host wire): yes, for checkpoint contents only.** The transcript events inside a direct
  agent's checkpoint gain optional fields, and older ones are fitted differently on restore. No host frame, tag, hello,
  journal rule or child spec changes, and the host still holds the checkpoint as an opaque blob (`R-02TNB`). Contracts
  opened: `crates/terminal-host/SPEC.md`, `crates/terminal-host/CONTRACT.md`, `crates/agent-host/CONTRACT.md`,
  `crates/farhelm-supervisor/src/hosts/CONTRACT.md`, `SHARED/running-sessions.md` and
  `CONTRACT/durability-and-upgrades.md`.
- **`R-RDJKN` (release site): no.** Nothing the site serves changes.
- **`R-C5698` (installer layout): no.** Nothing installed or updated moves.
- **`R-ZM4W8` (persisted state): yes.** Checkpoints hold the new fields inside tolerantly decoded events. No format,
  table or preference changes. Contracts opened: `CONTRACT/durability-and-upgrades.md` and the supervisor's
  `direct_agent` contract.
- **`R-QMPWJ` (running sessions): yes.** Running agent hosts hold checkpoints from older supervisors, which stay
  readable and are marked `partial` where the loss is known. Contracts opened: `SHARED/running-sessions.md`,
  `CONTRACT/durability-and-upgrades.md` and the supervisor's `direct_agent` contract.
- **Does an older or newer component see a difference: yes**, as above. Pinned JSON samples change with it, golden
  checkpoint blobs don't.
- **Does it change what survives a restart: yes.** The marks, totals and counts are in the checkpoint.
- **Installer, updater, Mac bundle or release site: no.**
- **The CLI, or what an agent sees: no.**
- **An outbound connection, credential flow, trust decision or destructive action: no.** Decoding of approvals only gets
  stricter.
- **A per-harness or per-provider branch: no.**

## Release note

No release note needed.
