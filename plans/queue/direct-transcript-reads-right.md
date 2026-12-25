# Replies in the Farhelm interface read as written

In the Farhelm interface (a conversation with a directly integrated agent), replies, thoughts, tables, links and edits
show what the agent wrote and did. No line goes missing, and nothing claims a change or an end that didn't happen.

## Goal

Each of these can be checked in the Farhelm interface, and in a test:

- A reply line such as three backticks, a command and three backticks shows its text, and the lines after it read as
  prose. A code block fenced with four backticks shows a three-backtick fence inside it.
- Inline code in double backticks shows the backticks it contains, and bold or italics around it ends in the right
  place.
- One link without its closing parenthesis no longer turns off code, bold, italics and links in the rest of the line.
- A prompt sent with a recording has no stray `\r` row after the folded instruction, also with Windows line breaks.
- A table indented by four or more columns, with the same indentation on every line, is drawn as a table there.
- In a line with two labels side by side, a path inside the second one is shortened like any other.
- If a wider pane pulls back a table that was scrolled sideways, a link that ends up under the resting pointer does
  nothing until the pointer moves.
- Clicking a refused file link again without moving the pointer shows the same explanation again.
- When the host refuses something you sent while the agent writes, the reply or thought goes on in one piece, with the
  refusal below it.
- After a reconnect, no thought is open that you didn't open.
- A prompt that a newer one overtook doesn't say `Turn complete`.
- The heading of a running thought says `Thinking` until something other than an ordinary notice follows it.
- An edit to a large file never shows lines before or after the change as changed. If the change is too long, a line
  below it says that some of it is missing.

## Outcomes

- `double-backtick-code-loses-backticks.md`, `fix code`, PR 1: match an opening run of backticks with a closing run of
  the same length, in the inline reader and in the search for the end of bold and italics. Drop one padding space at
  each end as standard Markdown does. Tests. About 40 lines.
- `trailing-inline-markdown-unclosed-link-whitespace-break.md`, `fix code`, PR 1: go on after the whitespace instead of
  leaving the loop, and remember that no closing bracket follows so that crafted lines cause no repeated scans. About 30
  lines.
- `trailing-prompt-parts-misses-crlf-after-instruction.md`, `fix code`, PR 1: strip `\r\n` as well as `\n` after the
  instruction, with one test line. About 8 lines.
- `one-line-code-fence-hides-reply-text.md`, `fix code`, PR 2: a line opens a fence only if no backtick follows its
  marker. Remember the fence's length, and close only on a bare fence at least as long. About 60 lines.
- `indented-reply-table-stays-raw.md`, `fix spec+code`, PR 3: accept a table whose heading, delimiter and rows share an
  indentation, drawn at that indentation. R-PW8TS states it. About 60 lines.
- `trailing-links-linked-adjacent-label-touching-skips-path.md`, `fix code`, PR 4: look for any label that contains the
  path instead of the first one that touches it, with one test. About 15 lines. **Size gate:** over about 100 lines
  (code, tests and docs together, not counting `TRIAGE_OUTCOMES.md`, the queue removal and the changelog fragment) is a
  block.
- `trailing-wider-pane-moves-panned-table-links.md`, `fix code`, PR 4: remember the sideways offset a table was drawn at
  beside its widths, and report the table as moved when either changes. Test widening the pane over a scrolled table.
  About 45 lines. **Size gate:** the same 100 lines, counted for this fix alone.
- `trailing-direct-agent-second-click-refused-file-silent.md`, `fix code`, PR 4: when a file click is refused, mark the
  hold as belonging to a downloadable file and keep the first refusal's reason, so that the repeat shows the same words.
  Add one test beside the web link's. About 30 lines. **Size gate:** the same 100 lines, counted for this fix alone.
- `refused-input-splits-streaming-reply.md`, `fix code`, PR 5: let later text continue the reply or thought that was
  streaming when a notice only this viewer sees arrived, and draw the notice after it. About 50 lines.
- `thought-fold-moves-after-reattach.md`, `fix code`, PR 6: a live-only refusal no longer ends the thought (shared with
  the finding above, PR 5), and choices for a turn whose start was cut are dropped. About 90 lines.
- `overtaken-prompt-shows-turn-complete.md`, `fix spec+code`, PR 7: leave the line out when the next item is another
  prompt, which also hides a truly empty turn followed by a message. R-P2FZ3 states it. About 40 lines.
- `notice-mid-thought-ends-thinking-label.md`, `fix code`, PR 7: ignore trailing ordinary notices when deciding whether
  the thought is still the newest activity, with one test. About 20 lines.
- `cut-diff-shows-untouched-lines-changed.md`, `fix code`, PR 8: reduce the diff to its changed region before cutting
  it, as approvals already do. If the change itself is too big, cut it so that the missing part is marked as cut and not
  drawn as a change. About 70 lines.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

By the maintainer, on 2026-12-24:

- Fix all thirteen, each as its Completion criteria say.
- `Turn complete` goes whenever a prompt comes right after the turn, even if the turn really was empty. The stream isn't
  changed to tell the two apart.
- An indented table needs one indentation on all of its lines and is drawn there.
- On wrong or useless messages: "Each gets the smallest correction that makes it true". On what stays on screen: "A
  message is tied to what it is about and goes away with it."

By the planner:

- A refusal gets its own notice kind, `InputRefused`, in place of `Warning`. Today a refused setting, mode change,
  permission answer, stop or `/clear` arrives as the same warning that the conversation keeps, so the app can't tell
  whether the text around it will be joined again after a reattach. The text of the notice is no evidence, and joining
  across every warning would move recorded ones. One more value of an existing enum is the smallest message that says
  it, and the model needs no separate flag on its items. If protocol 117 has shipped by then, this bumps the version,
  which is no reason to avoid it (R-Y8JWQ).
- A cut diff is marked by one text part at the end of the call's body, not by a new field, and not by one part per diff,
  which every count of parts would have to know about. Saved checkpoints and the stream then stay as they are, and
  desktops of the same version draw it.
- The file click returns its reason instead of finished words. The repeat can then be a different action (Shift-click
  copies), and its words name that action. This reaches into the terminal's caller. It is the first thing to drop, for
  the remembered words, if the fix nears its size gate.
- Table indentation is taken from the leading spaces and tabs of the lines. Farhelm's reader knows no lists, and it
  isn't taught any.
- A thought's choice is dropped only when its number may have moved: when the history was cut, or when a Restart or a
  load may have brought another conversation. In a conversation loaded whole, thoughts belong to no turn but keep their
  numbers, so their choices survive a reattach as today. A plain Restart loads the same conversation, but the app can't
  tell, and one click opens the thought again.
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-PW8TS,
  R-F20D9, R-P2FZ3, R-W4Y0S, R-BGGMT.

## Implementation outline

Unless a path is given, files are in `crates/gui/farhelm-gui/src/direct_agent/`. All thirteen findings were confirmed by
reading `main` after `direct-agent-viewport-rendering` landed. Nothing was run.

### PR 1: inline markup

In `transcript.rs`:

- Add one helper that takes the text at a backtick, counts the run and finds the next run of exactly that length. It
  returns the content and what follows. `inline` and `emphasis_end` both use it in place of
  `find('`')`and`split_once('`')`. When a run has no partner, the whole run is text and the reader goes on after it. The
  content loses one space at each end if it has one at both and isn't only spaces.
- Pair the runs in one backward pass per line that remembers the next run of each length, so that a crafted line isn't
  searched again for every run.
- `labels` already pairs brackets by their distance from the end. Give it the two characters as parameters and call it
  for parentheses too, so that `destination` becomes a lookup. `inline` and `emphasis_end` get one value that holds all
  pairs of the line. Then a missing `)` is known at once, however many `[a](` a line holds. When a link has no end,
  `inline` emits the literal part up to the first whitespace and continues there instead of `break`. `emphasis_end` goes
  on from the same place instead of giving up with `ok_or(inner.len())`. Bold and italics must keep skipping what the
  literal part covers.
- `prompt_parts`: strip one `\r\n` or `\n`. A lone `\r` stays, which `recording_boundary_keeps_a_bare_carriage_return`
  pins.

Not built: a Markdown parser, links across lines, any change to how a label's own markers are read.

Tests: a double-backtick span with a backtick in it, with and without padding, alone and inside bold; an unmatched run;
text, code and a good link after an unclosed one, inside bold too; the `\r\n` line. For the scans, follow the existing
tests of crafted lines, if there are any, and otherwise reason about it in the PR; don't time anything. Rules: R-Z6HX9
("unfinished links show as written"), R-67S0N.

### PR 2: code fences

`ReplyBlocks` in `transcript.rs` is the one owner of fences, for the rows and for `table::find`. Its `fence` keeps the
quote depth and the length of the opening run. `read` opens a fence for three or more backticks with no backtick in the
rest of the line. While one is open, only a run at least as long with nothing but whitespace after it closes it. Any
other line in it is `Place::Code`. A one-line ` ```cargo test``` ` is then ordinary text, which PR 1 draws as code.
Update the comments on `ReplyBlocks` and `reply_into`. Indentation before a fence and the end of a quote work as today.

Not built: tilde fences.

Tests: the one-line fence with prose after it, also through copying; a four-backtick block around a three-backtick one;
a worded fence inside an open block; a table after a one-line fence. Extend
`every_prefix_of_a_reply_reads_like_its_start` in `table.rs` with one of them.

### PR 3: indented tables

- `table.rs`: split the indentation test out of `starts_block`. A line's lead is its leading spaces and tabs if there
  are four or more spaces or a tab among them, and empty otherwise. `find` remembers the header's lead. The delimiter
  and the rows need the same one, and the checks for headings and list items, `cells`, `delimiter` and
  `begins_delimiter` read the line without it (a tab is content to `cells`). An unfinished line that holds only a
  beginning of the lead may still become the delimiter, so it counts as pending. `Table` carries the lead's length.
- `transcript.rs`: `table_row` takes the line without the lead. `TableRows` gets the lead's width in columns, counted
  after tabs are expanded.
- `grid.rs`: `Tables::lay_out` takes that width off `room`, at most half of the room, and `Grid` keeps it.
- `view.rs`: `table_lead` draws it as blank space. The table's tools, rows and scrollbar all start with `table_lead`, so
  nothing else moves.

Not built: lists, tables whose lines are indented differently.

Update the comment on `starts_block`, which calls such lines indented code.

Tests: four spaces, a tab, inside a quote, a row with another indentation, a surplus row (it starts at the table's
indentation, and a copy leaves that out); the first two replace the indented cases in `a_near_miss_stays_prose`, whose
lines with unequal indentation stay prose. Add an indented reply to `every_prefix_of_a_reply_reads_like_its_start`, and
one view test that the table is drawn further in and still fits a narrow pane. Rules: R-PW8TS, R-Q76YA (the pending
delimiter), R-9AFFA.

### PR 4: links and clicks

- `links.rs`, `linked`: if any label contains the path, add it to `label_paths`. If any label touches it, make no link.
- `grid.rs`: `Tables::drawn` keeps the widths and the pan, and `columns_moved` compares both (rename it to say so). The
  only new case is `Pans::offset` pulling the view back when the pane widens. A pan the user makes is still reported at
  once by `pan_table`. The next draw then reports it a second time, which should change nothing;
  `a_panned_link_waits_for_the_pointer` has to stay green. If it does make a difference, let `pan_table` update `drawn`.
- `terminal/files.rs`: `FileLinks::clicked` returns the `Hidden` reason (still nothing for a file over the limit), and
  its two callers (`links.rs` and `terminal/attached.rs`) turn it into words with `file_words` and the click's action.
  In `links.rs`, `held_back_file` and `Press.file_held_back` become an optional reason: `left` sets `NotVisible` as now,
  and `released` sets what `clicked` returned. `end_hold` and `file_status_shown` clear it as today. The terminal keeps
  its behavior.

Not built: anything for the terminal's own second click, which this outcome doesn't cover.

Tests: a line with two touching labels; the pane widened over a scrolled table with the pointer at rest, beside
`a_panned_link_waits_for_the_pointer`, with its helpers; the second click on a covered file link beside
`a_refused_loopback_address_stays_held_back_under_a_still_pointer`. Rules: R-NFHM0, R-8CCXS, R-9XT34.

### PR 5: refused input

- `crates/farhelm-proto/src/direct_agent.rs`: `NoticeKind::InputRefused`. `validate` refuses it in a snapshot's
  transcript, as it does `PromptRefused`. Bump `PROTOCOL_VERSION` only if 117 is in a release or release candidate tag
  by then (R-62WE3).
- `crates/farhelm-supervisor/src/service/direct_stream.rs`: `Refusal::into_output` uses it for `Refused::Other`.
- `crates/farhelm-supervisor/src/direct_agent/transcript.rs`: `Transcript::push` drops a notice of that kind, as it
  drops `PromptRefused`. Farhelm never saves one, but a damaged or hostile checkpoint could hold one, and then every
  viewer would refuse every snapshot of the session (R-HADPJ).
- `transcript.rs`: `PromptRefused` makes an item of that kind too, drawn like a warning. One helper finds the newest
  item that isn't one. The two delta arms of `add` join that item, `reply_end` and the reply's age ask what comes after
  the reply without counting refusals, `Tables::pending` uses it, and `trim` keeps that item as it keeps the newest now
  (R-9AFFA).
- A refusal that comes when nothing is streaming stays where it is. One after a finished thought still ends the group
  while it is on screen, like any notice.

Not built: moving the refusal elsewhere, joining across recorded warnings.

Tests: the finding's own check, for `PromptRefused` and for the new kind: a reply cut inside a code block, a table and a
word, then the rest, gives the same rows as a snapshot of the reply alone, plus the refusal at the end, and shows no age
in between. A thought likewise, with the same number for the next thought. The snapshot refuses the kind, the
supervisor's transcript drops it, and a restored checkpoint that holds one gives a valid snapshot without it. A trim
with a refusal below a reply still arriving keeps the reply. The kind gets a round-trip sample (R-BXCXR). Change the
expectation in `a_refused_prompt_is_named_and_other_refused_input_is_a_warning` and check the end-to-end tests that read
warnings (`crates/farhelm/tests/e2e/direct_agents.rs`). Rules: R-MG4R6, R-6A50T, R-HCKBW, R-1RGP7, R-3WY57, R-A70GF.

### PR 6: thought folds

In `Transcript::rebuild`, after the replay, drop entries of `folds` for thoughts, also those inside `FoldKey::Full`:

- those of no turn, if the view before or after leaves out earlier output, if the snapshot's `run` isn't the one of the
  previous snapshot, or if the agent was still starting in the view before the reattach, since a load's replay can
  replace the transcript within the run (R-ZE9PQ). `run` is the same across reattaches and differs after a Restart, and
  `Unknown` matches nothing;
- those of the snapshot's running turn, if the replay held no `TurnStarted` for it (`last_started` says so);
- those of the turn that was running in the previous snapshot without its `TurnStarted`. Its live thoughts were numbered
  from the cut, and a later snapshot can reach further back, for example once a large permission request is answered.
  The view remembers that one turn until the next rebuild, also after the turn ends. A start that only the view's own
  trim dropped moves no number and doesn't count.

The work groups' choices already refuse thoughts of no turn (`identity`). For the remembered turn they must refuse them
too, so leave its thoughts out of what `by_identity` collects. PR 5 has settled the refusal route.

Not built: keys made from a thought's text or place.

Tests, each from the finding: the refusal between two halves of a thought, then a snapshot without it; a running turn
whose start the snapshot lacks, then a new thought; a snapshot without the turn's start, a live thought opened, then a
snapshot that has the start; two snapshots cut at different places; loaded history kept whole, whose choice stays on a
reattach and goes when the run changes, or when it was made while the agent was starting and the load then replaces the
transcript; a start that only the view's own trim dropped, whose choice stays; the outer row of work that holds only
thoughts of the remembered turn, and of work that also holds a call. Rule: R-W4Y0S.

### PR 7: turn end and Thinking

- `transcript/work.rs`, `work`: no empty end when the next item is an `Item::Prompt`, passing over refusals of this
  viewer's input with PR 5's helper. They are gone after a reattach, so they can't decide it. The supervisor sends the
  end and the newer prompt in one step, so the line normally never shows.
- `transcript.rs`: `Turn complete` is turn settlement and never new output (R-Q76YA). Outside a replay, add its row to
  `fold_rows` when a live end makes it and take it out when a live prompt removes it, deciding both from the last item
  that isn't a refusal, without laying out the transcript again. The count of new lines is then right whether the prompt
  comes at once or much later. `turn_boundaries_only_draw_an_empty_or_an_exceptional_end` expects no such count today
  and changes. `clicks_at_both_levels_never_count_as_output` says that no event takes a row away, so its spec gains this
  case.
- `transcript/work.rs`: `Transcript::thinking` already ignores ordinary notices and ends at everything else, so the last
  group's extra condition `group.items.end == items.len()` goes. The group still has to be the last one and hold no
  call.

Tests: end, prompt, start gives no line, live and replayed; the same with a refusal between end and prompt; a reader who
scrolled up before the end sees the right count of new lines, with the prompt at once and much later; a truly empty last
turn keeps its line. An ordinary notice after a thought leaves `Thinking`; an `OutputLost` notice and a Restart end it
(beside `lost_output_takes_the_turns_time_and_the_thinking_with_it`). Rules: R-P2FZ3, R-F20D9, R-S4ME6 (what the
supervisor sends stays).

### PR 8: long edits

In `crates/farhelm-supervisor/src/direct_agent/transcript.rs`, `fit_body` ends in the same loop as `cut_body_text`. Let
it call that function with its own total, so that diffs are cut in one place, which also reports whether it cut one:

- Run `diff_as_drawn` (`crates/farhelm-proto/src/direct_agent.rs`), as `Supplied::of` in `acp.rs` does for requests.
- If a side is still over its half of the share, take the changed region that `diff_common_lines` gives for the exact
  lines, and keep each side's first lines of it, whole, up to that half. If one side has none (a pure insertion or
  deletion), keep one identical line beside the change on both sides, before or after it as in the text. Otherwise the
  kept side would be drawn as removed or added in the wrong place. If not even the first line fits, cut inside it with
  `clamp_text`.
- If any diff was cut, the body ends with one `ToolBody::Text` part with a fixed sentence, such as "Some of these
  changes are too long to show, and the line counts leave them out."
- A body can pass through `cut_body_text` again (`shrink_body`, `cut_tool_event`). So that function takes the sentence
  off the end before it shares, and puts it back once, last, if it was there or if it cut a diff itself.
  `cut_tool_event` does the same around its count of parts, so that the sentence uses up none of the 64, never counts as
  left out and comes after the line that names the parts left out. `CUT_MARKER_ROOM` has room for it beside the line
  about parts left out.

`tool_stat` ignores text beside a diff, so the row's `+N −M` counts the lines that are shown, and the sentence says so.

Not built: a field on the diff, keeping the end of a long change, repairing edits that older builds saved.

Tests in the supervisor: one line inserted near the top of a 100 KB file; a one-line edit far past the old cut, with
both texts equally long; a change too long for its share; a long insertion at the start and one at the end of a file;
several diffs in one call, one of them cut; a full list of 64 parts with the sentence. Fitting an event again changes
nothing that is drawn (two cut sides can end in the same line by chance, which a second reduction drops and the viewer
hides anyway). Check them with `diff_common_lines`, as the viewer reads them. Rules: R-BGGMT, R-PS4ZX, R-2G0T3 (the
request's own copy is untouched), R-77XBE, R-7KWMV.

## PR stack

| # | Bookmark              | Findings                                                                                                                                                             | Rough size | Rule files edited                                                                                                                                    |
| - | --------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------- | ---------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1 | `01-inline-markup`    | `double-backtick-code-loses-backticks`, `trailing-inline-markdown-unclosed-link-whitespace-break`, `trailing-prompt-parts-misses-crlf-after-instruction`             | 90         | none                                                                                                                                                 |
| 2 | `02-code-fences`      | `one-line-code-fence-hides-reply-text`                                                                                                                               | 60         | none                                                                                                                                                 |
| 3 | `03-indented-tables`  | `indented-reply-table-stays-raw`                                                                                                                                     | 90         | `CONTRACT/direct-agents.md`                                                                                                                          |
| 4 | `04-links-and-clicks` | `trailing-links-linked-adjacent-label-touching-skips-path`, `trailing-wider-pane-moves-panned-table-links`, `trailing-direct-agent-second-click-refused-file-silent` | 100        | none                                                                                                                                                 |
| 5 | `05-refused-input`    | `refused-input-splits-streaming-reply`                                                                                                                               | 130        | `CONTRACT/direct-agents.md`, the desktop's direct-agent `CONTRACT.md` and `INTERNALS.md`, the protocol's and supervisor's direct-agent `CONTRACT.md` |
| 6 | `06-thought-folds`    | `thought-fold-moves-after-reattach`                                                                                                                                  | 100        | `CONTRACT/direct-agents.md`, the desktop's direct-agent `INTERNALS.md`                                                                               |
| 7 | `07-turn-end`         | `overtaken-prompt-shows-turn-complete`, `notice-mid-thought-ends-thinking-label`                                                                                     | 70         | `CONTRACT/direct-agents.md`, the desktop's direct-agent `CONTRACT.md` and `INTERNALS.md`                                                             |
| 8 | `08-long-edits`       | `cut-diff-shows-untouched-lines-changed`                                                                                                                             | 100        | the protocol's and the supervisor's direct-agent `CONTRACT.md`                                                                                       |

PR 2 comes after PR 1 because a one-line fence then reads as inline code. PR 6 and PR 7 rely on PR 5.

## Dependencies

None.

Shared text and code, which work in either order. Start from the text then on `main`, add only this plan's change and
keep the other plan's words:

- `direct-approvals-show-the-action` passes the action it keeps through `fit_body`. Its diffs are reduced already, and
  reducing them again changes nothing.
- `keep-typed-messages` and `direct-agent-codex` (both held) edit R-F20D9. `direct-agent-codex` also edits R-P2FZ3,
  R-PW8TS, R-W4Y0S, R-MG4R6, R-6A50T, R-BGGMT and R-PS4ZX, and gives replies and thoughts IDs of their own. If it lands
  first, PR 5 and PR 6 use those IDs instead, as far as they settle the same cases.
- `direct-history-survives-restart` changes how snapshots are sent, not what these fixes read from them.
- The open planning branch `plans/chat-message-redesign` takes none of these findings. Its `stop-first-then-clear` adds
  a refusal of its own for `/clear` and another live-only message. If that is on `main` first, its refusal makes an item
  of the kind `InputRefused` too. It and that branch's `keep-typed-messages` edit other sentences of R-P2FZ3, R-F20D9,
  R-MG4R6, R-6A50T and R-HCKBW. Whichever plan is second shares or bumps the protocol version by R-62WE3.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/direct-transcript-reads-right`: after claiming the plan, find its directory with
`cargo xtask records path plan/direct-transcript-reads-right`, then invoke the `agent-resumeable` skill with that file's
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/direct-transcript-reads-right/<nn>-<short-name>`.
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
`farhelm-plan-direct-transcript-reads-right-watchdog.json` in the parent directory of the executing checkout, never in
the record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch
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

- R-Z6HX9: unfinished links show as written, folded and open rows copy what they show, literal links keep their
  spelling.
- R-67S0N, R-TVR0D, R-07RYQ: every string of the agent is still drawn and copied escaped, a lone `\r` included.
- R-PW8TS: a table never joins across blocks, quotes or gaps. Columns, panning and the pinned header work as before for
  an indented table.
- R-NFHM0: a link that a table's layout or pan moves under the pointer waits for the pointer. A refused click holds its
  link back, and a second one is refused again. A label owns its whole hit.
- R-8CCXS, R-9XT34, R-M5XPE, R-7RPY1: a refused file click downloads nothing, a file over the limit stays silent, and
  the terminal's words and behavior don't change.
- R-3WY57: a reply still arriving shows no age, and later work never makes one younger.
- R-F20D9: every other notice still ends a work group. Ordinary notices don't interrupt a thought.
- R-Q76YA, R-9AFFA: counts, the reader's place and the trim's bounds hold with refusals below a reply, a line that goes,
  and an indented table.
- R-S4ME6, R-7SXR6, R-N0Z5E: the supervisor still ends an overtaken turn as finished, with nothing in between.
- R-A70GF, R-1RGP7: a refused prompt still settles by its ID, and refusals keep their bounded backlog.
- R-GHG95, R-BHMV9, R-62WE3, R-Y8JWQ: a new notice kind joins only a version that hasn't shipped, or bumps it.
- R-BXCXR: the new kind has a round-trip sample.
- R-P2FZ3, the rest of it: every other notice still ends a stretch, and all other folds stay as the user left them.
- R-VVYHG, R-ZE9PQ, R-HCKBW: a refusal is never kept and reaches only the viewer that sent the input.
- R-ATSYP: prompts typed during a turn still go out at once and in order.
- R-MQKCY: only the line break after a recording's instruction changes.
- R-FTVTY, R-48NJ4, R-4DZA6: transcript parts still decode tolerantly, the catch-up keeps its shape, and the helm relays
  the new kind unread.
- R-STXSN, R-4DGJ9: module rules and the product part change together.
- R-W3HK1, R-77XBE, R-7KWMV: messages stay decodable and within their bounds.
- R-PS4ZX, R-HADPJ, R-AE47K: fitted events stay within the bound, fitting them again on a restore changes nothing that
  is drawn, and an untrusted checkpoint can't stop a session from opening.
- R-2G0T3, R-N40W8: a permission request and what it shows aren't touched.
- R-48XTJ: no branch on a single agent in shared code.

### Must change

Each quote is one or more whole sentences or clauses. The rest of the rule stays, and so does its `enforced_by` list, to
which each PR adds its new tests. Each PR also adds a dated entry to the history of the module (or
`spec-lore/HISTORY.md` for `CONTRACT/direct-agents.md`) that names the outcome.

None of these is about security, approvals or a cross-cutting principle, so none needs the maintainer beyond the outcome
that decides it. R-P2FZ3, R-F20D9, R-PW8TS and R-W4Y0S record earlier choices of the maintainer, which these outcomes
refine.

**R-PW8TS, summary** (`CONTRACT/direct-agents.md`), PR 3. Follows from the outcome `indented-reply-table-stays-raw.md`.

Current:

> Require a complete matching header and delimiter in one quote context outside code, never joining across blocks or
> gaps.

Proposed:

> Require a complete matching header and delimiter in one quote context outside code, never joining across blocks or
> gaps. A table indented by four or more columns needs the same indentation on every line, and is drawn that far in
> (limit in detail).

**R-PW8TS, detail** (`CONTRACT/direct-agents.md`), PR 3. Follows from the outcome.

Current:

> Both need to be complete, in the same quote context and outside code.

Proposed:

> Both need to be complete, in the same quote context and outside code. Up to three spaces before a line mean nothing.
> With four or more, or with a tab among them, as in a list item, the header, the delimiter and every row need exactly
> the same indentation, and a line with another one ends the table. Such a table is drawn that far in, a row with too
> many cells included, but the indentation never takes more than half of the pane's room for text. It is no part of any
> row, so a copy leaves it out (R-Z6HX9).

**R-PW8TS, detail, rows with too many cells** (`CONTRACT/direct-agents.md`), PR 3. Follows from the outcome.

Current:

> A row with more cells than the header stays as the agent wrote it, over the whole width of the pane, and the table
> goes on after it.

Proposed:

> A row with more cells than the header stays as the agent wrote it, apart from an indented table's indentation (above),
> over the whole width that leaves in the pane, and the table goes on after it.

**R-F20D9, summary** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`), PR 5. Follows from the outcome
`refused-input-splits-streaming-reply.md`.

Current:

> Answered asks leave one line, queued/`sending…` rows show host-queued and in-flight prompts, startup notices hide on
> ready/lost, and closed surfaces replace the editor with a calm status line.

Proposed:

> Answered asks leave one line, queued/`sending…` rows show host-queued and in-flight prompts, a refusal of the user's
> own input stays below a reply or thought still arriving and never splits it, startup notices hide on ready/lost, and
> closed surfaces replace the editor with a calm status line.

**R-F20D9, detail** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`), PR 5. Follows from the outcome.

Current:

> A queued or sent prompt makes no group.

Proposed:

> A queued or sent prompt makes no group. The refusal of a prompt this viewer sent, or of an input without an ID
> (R-MG4R6), is a notice too, but a reply or a thought that is still arriving goes on where it was, and the refusal
> stays below it. No other viewer gets it and no snapshot holds it, so the reply with its code blocks and tables, and
> the thought with its number (R-W4Y0S), read the same before and after a reattach. The reply shows no age before it is
> over (R-3WY57).

**R-P2FZ3, detail** (`CONTRACT/direct-agents.md`), PR 5. Follows from the outcome. The summary doesn't mention notices.
The new sentence goes before the one quoted here.

Current:

> A request that still waits is never inside a group.

Proposed:

> The one exception is the notice that the host refused something the user just sent: a reply or a thought that is still
> arriving goes on as one piece, and the notice stays below it. A request that still waits is never inside a group.

**R-9AFFA, summary** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`), PR 5. Follows from the outcome.

Current:

> Trim oldest items to three-quarters past 8192 items or 2 MiB (keeping newest and shown startup notices, excluding
> waiting permission requests).

Proposed:

> Trim oldest items to three-quarters past 8192 items or 2 MiB (keeping the newest, the item that only refusals of this
> viewer's input follow, and shown startup notices, excluding waiting permission requests).

**R-9AFFA, detail** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`), PR 5. Follows from the outcome.

Current:

> (the newest item stays whatever its size)

Proposed:

> (the newest item stays whatever its size, and so does the newest one that isn't a refusal of this viewer's input,
> since a reply or thought can go on above such a refusal, R-F20D9)

**R-MG4R6, detail, the list of events** (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`), PR 5. Follows from the
outcome.

Current:

> notices (checkout preparation, information, warnings, errors)

Proposed:

> notices (checkout preparation, information, warnings, errors, and the refusal of a viewer's input that has no ID to
> name)

**R-MG4R6, summary** (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`), PR 5. Follows from the outcome (the
planner's way to tell such a notice apart).

Current:

> Protocol-neutral events and inputs carry phase, held prompts, live changes to both, prompt retraction and refusal,
> form questions with the user's answers and how each was resolved, lost turn continuity (live signal and retained
> `OutputLost` warning) and one fixed Restart information notice text.

Proposed:

> Protocol-neutral events and inputs carry phase, held prompts, live changes to both, prompt retraction, the refusal of
> any viewer input (always told apart from a warning the conversation keeps), form questions with the user's answers and
> how each was resolved, lost turn continuity (live signal and retained `OutputLost` warning) and one fixed Restart
> information notice text.

**R-MG4R6, detail** (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`), PR 5. Follows from the outcome. The new
paragraph goes after the one quoted here.

Current:

> `QuestionResponseRefused` is live only and goes to the one viewer whose response was refused. It names that response
> by the submission ID the viewer made for it and leaves the question waiting unless a `QuestionResolved` says
> otherwise.

Proposed:

> `QuestionResponseRefused` is live only and goes to the one viewer whose response was refused. It names that response
> by the submission ID the viewer made for it and leaves the question waiting unless a `QuestionResolved` says
> otherwise. A refused input that is neither a prompt nor a question response has no ID to name. Its viewer gets a
> notice of the kind `InputRefused`, which is live only as well. No warning that the conversation keeps has that kind,
> so a viewer can tell the two apart.

**R-6A50T, detail** (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`), PR 5. Follows from the outcome. The summary
already excludes every refusal.

Current:

> Refuse a transcript containing a snapshot, `PhaseChanged`, `QueueUpdated`, `TurnUncertain`, `QuestionRequested`,
> `PromptRefused` or `QuestionResponseRefused`.

Proposed:

> Refuse a transcript containing a snapshot, `PhaseChanged`, `QueueUpdated`, `TurnUncertain`, `QuestionRequested`,
> `PromptRefused`, `QuestionResponseRefused` or a notice of the kind `InputRefused`.

**R-HCKBW, detail** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`), PR 5. Follows from the outcome. The
summary doesn't name the message.

Current:

> A refused input causes no event; its refusal, which names the prompt when it was one, the question and the submission
> when it was a response to one (`QuestionResponseRefused`), and is a plain warning otherwise, goes to that viewer alone
> on its own path (`crates/farhelm-supervisor/src/service/direct_stream.rs`), never inside one step's events, but in any
> order relative to the events of other inputs on that attachment, earlier ones included.

Proposed:

> A refused input causes no event; its refusal, which names the prompt when it was one, the question and the submission
> when it was a response to one (`QuestionResponseRefused`), and is an `InputRefused` notice otherwise, goes to that
> viewer alone on its own path (`crates/farhelm-supervisor/src/service/direct_stream.rs`), never inside one step's
> events, but in any order relative to the events of other inputs on that attachment, earlier ones included.

**R-P2FZ3, summary** (`CONTRACT/direct-agents.md`), PR 6. Follows from the outcome
`thought-fold-moves-after-reattach.md`.

Current:

> Manual folds stay put for retained thoughts, calls, outer and inner groups, and recordings, even after a group loses
> its first members.

Proposed:

> Manual folds stay put for retained thoughts, calls, outer and inner groups, and recordings, even after a group loses
> its first members, except that a reattach closes a thought again, and work that holds only such thoughts, when it
> can't tell which one the user opened (detail).

**R-P2FZ3, detail** (`CONTRACT/direct-agents.md`), PR 6. Follows from the outcome.

Current:

> That includes both group folds for surviving members even if the start of the group drops out of the transcript,
> locally or on reattach (R-W4Y0S).

Proposed:

> That includes both group folds for surviving members even if the start of the group drops out of the transcript,
> locally or on reattach (R-W4Y0S). Thoughts are the exception. A thought is known by its place in its turn. When a
> reattach can't rely on that place, it closes the thought instead of opening the wrong one, and also the outer row of
> work that holds nothing else to know it by. That is so when the start of the thought's turn is missing from what the
> host sends, or was missing from what it sent at the last attach. For a thought that belongs to no known turn, as in a
> loaded history, it is so when earlier output is cut away, or when the agent was restarted or still starting.

**R-W4Y0S, summary** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`), PR 6. Follows from the outcome.

Current:

> Conflicting choices split a group, and a thought's choice never passes to one cut from its turn (exceptions after lost
> output in detail).

Proposed:

> Conflicting choices split a group, and a thought's choice never passes to another thought: a reattach drops the
> choices whose numbering a cut, a Restart or a load may have moved (exceptions after lost output in detail).

**R-W4Y0S, detail** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`), PR 6. Follows from the outcome.

Current:

> A thought outside any turn (one from before the first `TurnStarted`, or whose turn the bound cut away) is keyed by no
> turn at all, so it never shares a key with a real turn's thought.

Proposed:

> A thought outside any turn (one from before the first `TurnStarted`, or whose turn the bound cut away) is keyed by no
> turn at all, so it never shares a key with a real turn's thought. Its number counts from where the history was cut or
> the load began. So, as an exception to the carrying over above, a snapshot's rebuild drops the choices made on
> thoughts outside any turn, full-body expansion included, in three cases: the view leaves out earlier output before or
> after it; the snapshot names another run (R-6A50T), whose loaded conversation can be a different one; or the agent was
> still starting before the reattach, since a load's replay replaces the transcript within the run (R-ZE9PQ). A running
> turn whose `TurnStarted` a snapshot doesn't hold has its next live thought numbered from the start again. So the
> rebuild also drops the choices on that turn's thoughts if its start is missing from the snapshot or was missing from
> the snapshot before it, the work group's choice on them included. A start that only the desktop's own trim dropped
> (R-9AFFA) moves no number and drops no choice. Otherwise a loaded history shown whole keeps its choices for as long as
> the run lasts.

**R-P2FZ3, summary** (`CONTRACT/direct-agents.md`), PR 7. Follows from the outcome
`overtaken-prompt-shows-turn-complete.md`.

Current:

> a plain reply with no work leaves no completion row, and a normal stop known to have had neither work nor reply leaves
> a quiet `Turn complete` row (with compact duration when known, e.g. `Turn complete · 4s`).

Proposed:

> a plain reply with no work leaves no completion row, and a normal stop known to have had neither work nor reply leaves
> a quiet `Turn complete` row (with compact duration when known, e.g. `Turn complete · 4s`) unless a prompt comes right
> after it.

**R-P2FZ3, detail** (`CONTRACT/direct-agents.md`), PR 7. Follows from the outcome.

Current:

> A turn that ends normally with neither work nor a reply leaves a quiet `Turn complete`, unless output was lost or its
> start is cut away, since what is missing may be what it did.

Proposed:

> A turn that ends normally with neither work nor a reply leaves a quiet `Turn complete`, unless output was lost or its
> start is cut away, since what is missing may be what it did. It leaves none either when the next thing in the
> conversation, apart from a refusal of something the user sent, is another prompt. An agent that takes prompts during a
> turn may still be working on the first one then, and nothing says whether it is. So the row of a turn that really came
> to nothing goes as well once a prompt follows it.

**R-F20D9, summary** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`), PR 7. Follows from the outcome.

Current:

> Plain replies without work leave no normal footer; a normal stop known to have had neither work nor reply leaves a
> quiet `Turn complete` row (with compact duration when known).

Proposed:

> Plain replies without work leave no normal footer; a normal stop known to have had neither work nor reply leaves a
> quiet `Turn complete` row (with compact duration when known) unless a prompt comes right after it.

**R-F20D9, detail** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`), PR 7. Follows from the outcome.

Current:

> A turn that lost output or whose start is cut away gets none, since what is missing may be what it did.

Proposed:

> A turn that lost output or whose start is cut away gets none, since what is missing may be what it did. Nor does one
> that a prompt follows directly, since the agent may still be working on what the turn was about (R-P2FZ3). A refusal
> of this viewer's own input between the two doesn't count, since it is gone after a reattach.

**R-Q76YA, detail** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`), PR 7. Follows from the outcome. The
summary already leaves turn settlement out of the count.

Current:

> Include every drawer for that call (R-5B6V2), changes to group folds and body expansion, and startup notices hidden on
> ready (R-20EX4).

Proposed:

> Include every drawer for that call (R-5B6V2), changes to group folds and body expansion, startup notices hidden on
> ready (R-20EX4), and a `Turn complete` that comes with a turn's end or goes because a prompt follows it (R-F20D9).

**R-BGGMT, summary** (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`), PR 8. Follows from the outcome
`cut-diff-shows-untouched-lines-changed.md`. What a permission request carries doesn't change.

Current:

> A viewer draws a diff as changed lines only; permission request diffs drop only byte-identical surrounding lines so
> both draw identically (R-2G0T3);

Proposed:

> A viewer draws a diff as changed lines only; the supervisor drops only byte-identical surrounding lines so both draw
> identically (R-2G0T3), and shortens a tool call's diff, never a permission request's, only within its changed lines,
> saying so in the call's body;

**R-BGGMT, detail** (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`), PR 8. Follows from the outcome.

Current:

> It keeps the identical lines the viewer's comparison needs to draw what the whole texts would draw, and one beside a
> pure insertion or deletion; a new file is sent whole.

Proposed:

> It keeps the identical lines the viewer's comparison needs to draw what the whole texts would draw, and one beside a
> pure insertion or deletion; a new file is sent whole. A diff in a tool call's own events is reduced the same way
> first. If it is still too long for its event (R-PS4ZX), the supervisor keeps the first changed lines of each side and
> leaves out the later ones, never the identical line beside a pure insertion or deletion, and a text part at the end of
> the call's body says that some of its changes are missing. So cutting never makes a line outside the changed region
> look like a change. Only a first line too long by itself is cut inside, with its own marker.

**R-PS4ZX, detail** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`), PR 8. Follows from the outcome. The
summary stays true.

Current:

> A tool call event is measured as the whole encoded event: its paths, labels and escaped text count, and one that its
> paths still keep past the bound keeps the paths that fit and at most 64 of the parts that fit, and says how many it
> left out.

Proposed:

> A tool call event is measured as the whole encoded event: its paths, labels and escaped text count, and one that its
> paths still keep past the bound keeps the paths that fit and at most 64 of the parts that fit, and says how many it
> left out. The text part that says a diff was cut (R-BGGMT) comes last, uses up none of the 64 and never counts as left
> out.

### Concerns

- R-3BX7G (supervisor wire): yes, PR 5 adds a notice kind and PR 8 changes what a tool call's diff holds. Desktops of
  the same version draw the reduced diff as they drew the whole one, so PR 8 needs no bump.
- R-6D400 (terminal and agent host wire): no. Neither host's protocol nor its frames change.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): no new format. Checkpoints hold the same event types with shorter diffs and one more text
  part, which every build reads. A refusal is never kept, so Farhelm never writes the new kind to a checkpoint, and one
  found in there is dropped.
- R-QMPWJ (running sessions): yes, read. A session started by an older build keeps its saved edits as they were cut, and
  fitting them again is harmless. Nothing it can hand over is refused.
- R-C5698 (installer and updater layout): no.
- Does it change what an older or newer component sees? Yes, PR 5 as above. No fixture pins the direct-agent stream's
  notice kinds; the round-trip tests get the new one.
- Does it change what survives a restart? No. Fold choices live only in the view (R-W4Y0S).
- Installer, updater, Mac bundle or release site? No.
- The CLI surface agents are taught, or what an agent sees in its terminal? No.
- An outbound connection, a credential flow, a trust decision or a destructive action? No. A repeated file click only
  repeats the refusal.
- A per-harness or per-provider branch outside the listed places? No.

### Approved sentences in full

The entries above give these as edits. Once the named PR is in, the sentence reads as here, which is what the maintainer
approved. Where another plan has changed the same sentence on `main` first, keep its change and make only this plan's.

- **R-PW8TS**, PR 3: "A table indented by four or more columns needs the same indentation on every line, and is drawn
  that far in (limit in detail)."
- **R-PW8TS**, PR 3: "With four or more, or with a tab among them, as in a list item, the header, the delimiter and
  every row need exactly the same indentation, and a line with another one ends the table."
- **R-PW8TS**, PR 3: "Such a table is drawn that far in, a row with too many cells included, but the indentation never
  takes more than half of the pane's room for text."
- **R-PW8TS**, PR 3: "It is no part of any row, so a copy leaves it out (R-Z6HX9)."
- **R-PW8TS**, PR 3: "A row with more cells than the header stays as the agent wrote it, apart from an indented table's
  indentation (above), over the whole width that leaves in the pane, and the table goes on after it."
- **R-F20D9**, PR 5: "Answered asks leave one line, queued/`sending…` rows show host-queued and in-flight prompts, a
  refusal of the user's own input stays below a reply or thought still arriving and never splits it, startup notices
  hide on ready/lost, and closed surfaces replace the editor with a calm status line."
- **R-F20D9**, PR 5: "The refusal of a prompt this viewer sent, or of an input without an ID (R-MG4R6), is a notice too,
  but a reply or a thought that is still arriving goes on where it was, and the refusal stays below it."
- **R-F20D9**, PR 5: "No other viewer gets it and no snapshot holds it, so the reply with its code blocks and tables,
  and the thought with its number (R-W4Y0S), read the same before and after a reattach."
- **R-F20D9**, PR 5: "The reply shows no age before it is over (R-3WY57)."
- **R-P2FZ3**, PR 5: "The one exception is the notice that the host refused something the user just sent: a reply or a
  thought that is still arriving goes on as one piece, and the notice stays below it."
- **R-P2FZ3**, PR 6: "Manual folds stay put for retained thoughts, calls, outer and inner groups, and recordings, even
  after a group loses its first members, except that a reattach closes a thought again, and work that holds only such
  thoughts, when it can't tell which one the user opened (detail)."
- **R-P2FZ3**, PR 6: "When a reattach can't rely on that place, it closes the thought instead of opening the wrong one,
  and also the outer row of work that holds nothing else to know it by."
- **R-P2FZ3**, PR 6: "That is so when the start of the thought's turn is missing from what the host sends, or was
  missing from what it sent at the last attach."
- **R-P2FZ3**, PR 6: "For a thought that belongs to no known turn, as in a loaded history, it is so when earlier output
  is cut away, or when the agent was restarted or still starting."
- **R-W4Y0S**, PR 6: "Conflicting choices split a group, and a thought's choice never passes to another thought: a
  reattach drops the choices whose numbering a cut, a Restart or a load may have moved (exceptions after lost output in
  detail)."
- **R-W4Y0S**, PR 6: "Its number counts from where the history was cut or the load began."
- **R-W4Y0S**, PR 6: "So, as an exception to the carrying over above, a snapshot's rebuild drops the choices made on
  thoughts outside any turn, full-body expansion included, in three cases: the view leaves out earlier output before or
  after it; the snapshot names another run (R-6A50T), whose loaded conversation can be a different one; or the agent was
  still starting before the reattach, since a load's replay replaces the transcript within the run (R-ZE9PQ)."
- **R-W4Y0S**, PR 6: "A running turn whose `TurnStarted` a snapshot doesn't hold has its next live thought numbered from
  the start again."
- **R-W4Y0S**, PR 6: "So the rebuild also drops the choices on that turn's thoughts if its start is missing from the
  snapshot or was missing from the snapshot before it, the work group's choice on them included."
- **R-W4Y0S**, PR 6: "A start that only the desktop's own trim dropped (R-9AFFA) moves no number and drops no choice."
- **R-W4Y0S**, PR 6: "Otherwise a loaded history shown whole keeps its choices for as long as the run lasts."
- **R-P2FZ3**, PR 7: "a plain reply with no work leaves no completion row, and a normal stop known to have had neither
  work nor reply leaves a quiet `Turn complete` row (with compact duration when known, e.g. `Turn complete · 4s`) unless
  a prompt comes right after it."
- **R-P2FZ3**, PR 7: "It leaves none either when the next thing in the conversation, apart from a refusal of something
  the user sent, is another prompt."
- **R-P2FZ3**, PR 7: "An agent that takes prompts during a turn may still be working on the first one then, and nothing
  says whether it is."
- **R-P2FZ3**, PR 7: "So the row of a turn that really came to nothing goes as well once a prompt follows it."
- **R-F20D9**, PR 7: "Plain replies without work leave no normal footer; a normal stop known to have had neither work
  nor reply leaves a quiet `Turn complete` row (with compact duration when known) unless a prompt comes right after it."
- **R-F20D9**, PR 7: "Nor does one that a prompt follows directly, since the agent may still be working on what the turn
  was about (R-P2FZ3)."
- **R-F20D9**, PR 7: "A refusal of this viewer's own input between the two doesn't count, since it is gone after a
  reattach."
- **R-BGGMT**, PR 8: "A viewer draws a diff as changed lines only; the supervisor drops only byte-identical surrounding
  lines so both draw identically (R-2G0T3), and shortens a tool call's diff, never a permission request's, only within
  its changed lines, saying so in the call's body;"
- **R-BGGMT**, PR 8: "A diff in a tool call's own events is reduced the same way first."
- **R-BGGMT**, PR 8: "If it is still too long for its event (R-PS4ZX), the supervisor keeps the first changed lines of
  each side and leaves out the later ones, never the identical line beside a pure insertion or deletion, and a text part
  at the end of the call's body says that some of its changes are missing."
- **R-BGGMT**, PR 8: "So cutting never makes a line outside the changed region look like a change."

## Release note

No release note needed.

## Decisions

### 2026-12-25: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-25 (claim a78922).
>
> ### What is done
>
> In the Farhelm interface, some replies did not show what the agent wrote or did. Lines of a reply went missing,
> refused input cut a reply in two, a prompt that a newer one overtook said `Turn complete`, and an edit to a large file
> could show lines nobody touched as changed. On 2026-12-24 you decided to fix all thirteen of these findings.
>
> Everything you decided is built, in eight draft pull requests:
> [#6246](https://github.com/scode/farhelm/pull/6246/changes),
> [#6248](https://github.com/scode/farhelm/pull/6248/changes),
> [#6252](https://github.com/scode/farhelm/pull/6252/changes),
> [#6269](https://github.com/scode/farhelm/pull/6269/changes),
> [#6271](https://github.com/scode/farhelm/pull/6271/changes),
> [#6275](https://github.com/scode/farhelm/pull/6275/changes),
> [#6278](https://github.com/scode/farhelm/pull/6278/changes) and
> [#6279](https://github.com/scode/farhelm/pull/6279/changes). The tests that cover it pass, and the code reviews and
> the spec-compliance reviews are finished. A draft of the report is in the plan's record
> (`plan/direct-transcript-reads-right`).
>
> ### What is missing
>
> A plan that changes text users see gets one last review of that wording. The repository's rules allow only one
> reviewer for it, Gemini Neon through the Antigravity command line tool, and forbid a substitute. That tool is signed
> out on the machine this plan ran on, so the review has not happened.
>
> The plan adds one sentence for users and changes no other. When an agent's edit is too long to show whole, the opened
> edit shows its first changed lines. Below them it now says:
>
>> Some of these changes are too long to show, and the line counts leave them out.
>
> The line counts are the numbers in the edit's row, such as `+12 −3`, which count only the lines that are shown. The
> planner suggested this sentence in the plan.
>
> ### The question
>
> How should the wording review be settled?
>
> 1. **Run the review on a machine where Antigravity is signed in**, over the whole stack (commits
>    `6cb2d3f221ad6ced6059cc3852c4b7284be11a5b..5ccf38619b0010de91a5a054d9753a7d076300a2`), and put its findings in the
>    answer. The landing monitor did this for earlier plans on its own machine. The next agent to take this plan applies
>    the findings, reruns the tests that quote the sentence, and delivers. If no machine is signed in, it costs you one
>    sign-in.
> 2. **Accept this one sentence as it is, as an exception to that rule for this plan only.** The next agent delivers
>    without the review, and the report says so. The risk is small: nothing is lost if the sentence is clumsy. A later
>    change of the wording has one catch. Farhelm saves the sentence with the edit, so edits recorded before that change
>    would keep the old words.
>
> Recommendation: the first if a machine is signed in, since the review of one sentence is quick. Otherwise the second,
> rather than holding eight finished fixes back for it.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**The answer is the first option. The wording review is done, so nobody has to sign in for this plan, and nothing is
waived.** The landing monitor's machine is signed in to Antigravity. The monitor ran the review there as
`.agents/user-facing-text-review.md` requires: on `gemini-4-neon` at `high` effort, over the whole stack as pushed
(`6cb2d3f2..5ccf3861`, #6246 to #6279). Its findings follow in full. Treat them like the findings of a review you ran
yourself: take what is right, keep the meaning, and say in the report which ones you took and who ran the review.

- Don't run the review again, unless you change user-visible wording beyond these findings. If you have to and
  Antigravity is signed out where you are, block again and name the changed sentences.
- There is one finding, about the plan's one new sentence. Before you take its wording, check in the code that it is
  true in every case where the sentence can appear: that the counts in the edit's row cover only lines the opened edit
  shows (also when one long line is cut in the middle, and when an edit touches several files), and that the row with
  the counts always stands above the sentence. If a case makes it false, keep the finding's point (say plainly that the
  edit isn't shown in full, and which numbers are too low) in words that are true. That needs no new review.
- Farhelm saves this sentence with the edit, so get it right before delivery: edits recorded with the old words keep
  them.
- Where a rule, a test, a changelog draft or a reference picture quotes a sentence you change, change it too. The rules'
  meaning stays as it is.
- Then rerun the tests that quote the messages and deliver.

### Findings

- **Location**: `crates/farhelm-supervisor/src/direct_agent/transcript.rs:529-530` (Antigravity (Farhelm) transcript ->
  opened edit drawer, below the shown diff lines when a file change is truncated)
- **Before**: `Some of these changes are too long to show, and the line counts leave them out.`
- **After**: `This edit is too long to show in full. The +/− counts above only include the lines shown.`
- **Why**: Unclear referents and indirect wording (`.agents/user-facing-text-review.md`, clarity & AI/robotic phrasing;
  `website/EDITORIAL_RULES.md`, "Every page is user facing"): "Some of these changes" awkwardly points at the lines
  already shown and leaves unclear whether whole changes were skipped or the edit was cut short; "the line counts" does
  not clearly identify the `+N −M` summary on the edit header above (unlike neighbouring `… [N parts not shown]` /
  `… N more lines` labels); and "leave them out" is indirect and imprecise when a single long line is cut mid-line
  (still counted in `+1 −0`). No spec rule quotes this string verbatim (governed by `R-BGGMT` / `R-PS4ZX`).
