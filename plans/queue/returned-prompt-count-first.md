# Goal: notes about returned prompts say how many there are before quoting the first

You are the executing agent. This file is self-contained: you have none of the planning conversation. It is run under
`plans/.agents/executing.md`, "Executing one plan", whose steps govern claiming, pushing, blocking, delivering and
closing. Where this file cites an instruction file, follow that file as it stands when you run.

## The checkout

The goal runs inside a checkout of the project, which is the GitHub repository `scode/farhelm`. The checkout is the
nearest Git worktree or jj workspace containing your working directory (the innermost one; a `.git` file counts). Your
first action is to confirm that one of its remotes points at that repository. If none does, stop before the resume
protocol, write nothing (the log included), and say that the goal has to be started from a checkout of the project. Do
not try an enclosing checkout instead. Every project path below is relative to that checkout's root.

Read the state of `main`, bookmarks and PRs when you start. Line numbers are left out on purpose; find the named
functions.

## The goal

In an Antigravity (Farhelm) session, prompts can come back unsent: the host rejects them, the connection drops, the user
takes them back from the queue, or the agent restarts. When they cannot go back into the prompt editor, a note quotes
the first and then counts the rest: "The agent restarted before confirming this prompt: fix the tests · 2 more are in
the prompt history (Up)." The note is cut to two lines, so a long first prompt hides the count, and with it that other
prompts came back at all. Put the count before the quote.

When the agent ends, or can take no more prompts, with several prompts still being sent, the note names the first and
does not mention the others, although the app drops them all and keeps no copy of their text. Say how many were lost.

The request, verbatim from `TODO.md`, "Plan follow-ups":

> **Put the additional-prompt count before the quoted prompt in two-line returned-prompt notes.** In the direct-agent
> Restart note and the notes for prompts that could not return to the editor because the user was already typing, the
> quoted first line currently precedes the count of additional prompts saved to prompt history, and two-line truncation
> can hide the count completely when the first line is long. Reorder those notes so the count appears before the quoted
> prompt (and consider counting all dropped in-flight prompts when a direct agent exits, matching the Restart note).
> From plan `direct-agent-prompt-ids`.

### Acceptance criteria

1. In every note that quotes a returned prompt and counts others, the count comes before the quote. With the main pane
   at its narrowest supported width (320 px), the count is inside the two visible lines however long the quoted line is.
2. The words are those in "The notes' words" below.
3. The note's accessible name still holds the whole note, the quote included.
4. While the agent takes no prompts and no editor is drawn, no note that quotes a prompt mentions Up or re-attaching
   files. If a Restart brings the editor back while a note about prompts that came back is up, it mentions them again.
5. When the agent exits, fails to set up or loses its session with several prompts still being sent, the note says how
   many were lost, before it quotes the first. With one such prompt it reads as today.
6. That count holds only prompts whose text is gone. It never counts one that is in the prompt history or back in the
   editor.
7. Which prompts are kept, returned or sent does not change.

## Decisions already made

Asked for by the maintainer (the request above): the count before the quote, in the Restart note and in the notes for
prompts that could not return to the editor.

Settled by the maintainer on the planning questions page on 2026-12-23:

- **When the agent ends, the note says how many prompts were lost.** The maintainer chose this over leaving that note as
  it is. It does not get the text back, and the view keeps no copy: do not push these prompts to the view's prompt
  history, even though a Restart does so and the code for it is near. In
  `product-council/decisions/2026-12-23-unsent-messages-when-agent-exits.md` the maintainer wants the text back, but not
  kept in the open view, where switching sessions loses it. Keeping it on the host is separate work, not part of this
  plan.
- **That separate work has its own TODO entry,** "Keep prompts an Antigravity (Farhelm) agent never got, on the host",
  added by the planning PR that added this plan. It is not yours to add, change or remove.
- **The reviewer for every PR is `opus` at high effort** ("Review gate").
- **No release note is needed.**

Binding repository constraints:

- A prompt is never resent (R-A70GF).
- The open view keeps no copy of the lost prompts' text. The maintainer rejected that on 2026-12-23, in the review
  above.
- A note never claims more than is known: a prompt cut off by a Restart is "unconfirmed", not "unsent" (R-A70GF).
- Quoted text stays escaped, and joins the app's words only in a `HostSentence` (R-TVR0D, R-67S0N).

Chosen by the planner, open to a simpler equivalent:

- **One sentence shape for prompts that came back.** Today's words before the quote, then ", and N more came back". It
  is true whatever the others' reasons were, so no reason has to be compared or named. Today's count names the others'
  reason when it differs; that detail goes. The cost: a counted prompt that a reconnect cut off is no longer called
  unconfirmed, though it may have run, so the user could send it twice.
- **Different words for lost prompts.** They did not come back, so that shape would be false. The words say "lost" of
  the quoted prompt too: only what the note shows is left of it.
- **No Up or re-attach hint while there is no editor.** Today a note naming a rejected or taken-back prompt still says
  "Up recalls it" after the agent has ended, when Up does nothing. These are the same strings, and
  `review_feedback_queue/trailing-closed-direct-agent-named-unsent-up-hint.md` asks for this.
- **In a narrow pane the words before the quote can push the quote out of view.** The count matters more there, and the
  whole note is in its accessible name.

### The notes' words

A note about prompts that came back reads `<lead><others><hint>: <quote>`.

`<lead>` is today's text without its hint:

- `Rejected by the host`
- `Taken back from the queue` (also with files, where today's note says "Removed from the queue")
- `Connection dropped before confirmation`
- `The agent restarted before confirming this prompt`
- `The agent restarted, so this prompt wasn't sent`

`<others>` is `, and N more came back`, or nothing for a prompt alone.

`<hint>` is nothing while no editor is drawn. Otherwise:

|                                      | No files             | With files                                        |
| ------------------------------------ | -------------------- | ------------------------------------------------- |
| With others                          | ` (Up recalls them)` | ` (press Up to recall, and re-attach 3 files)`    |
| Alone, rejected or taken back        | ` (Up recalls it)`   | ` (press Up to recall, and re-attach its 1 file)` |
| Alone, connection dropped or Restart | nothing              | ` (re-attach its 1 file)`                         |

So a rejected prompt with two others reads "Rejected by the host, and 2 more came back (Up recalls them): fix the
tests". A note about one prompt reads as today, except for "Removed" above and the hint while no editor is drawn. The
note that a prompt is back in the editor, and the count that is left after it, quote nothing and do not change.

When the agent ended or takes no more prompts, and others were lost with the quoted one:

- `The agent ended, so this prompt and N more were lost: `
- `The agent cannot take prompts, so this one and N more were lost: `

For one prompt alone, today's `The agent ended before this prompt was sent: ` and
`The agent cannot take prompts, so this one was not sent: ` stay. None of these mentions Up or files, since nothing can
be recalled, also after a Restart.

The user-facing text review may lead you to polish these within their meaning; log that as a DECISION and list the final
words in the report.

## Implementation outline

One PR. All in `crates/gui/farhelm-gui/src/direct_agent/view.rs` unless said otherwise. Find the named items.

- `prompt_warnings` draws `Unsent::Named` and `Unsent::Replaced` as a lead (`named_text`, `replaced_text`), the quote
  (`named_prompt`), then `more_unsent_text`. Replace the two lead functions, with their separate branches for files, by
  one that takes the lead, the number of others, the file total and whether the surface is closed, and returns
  everything before the quote. `prompt_warnings` already computes `closed` at draw time, which is what brings the hint
  back after a Restart.
- `more_unsent_text` then serves only the note about a prompt back in the editor. Drop the parameter and doc text that
  existed for the quoted case.
- Keep the two-line clamp. The count's place is what makes it safe.
- Update the docs these changes make false, the one on `UNSENT_NAMED_TEXT` included: its promise that the start of the
  quote shows at the narrowest width now holds only for a note about one prompt.
- `Unsent::Dropped` gains the number of others lost. `drop_unsendable` names the prompt waiting to go back in the
  editor, or else the first on its way, and clears the rest: count the rest there. Prompts that came back earlier, with
  the waiting one (`Restore::more`) or counted by the note this one replaces, are in the prompt history and are not
  counted. Nor is one already back in the editor, which stays in the kept draft. As today, this note takes their note's
  place without mentioning them.
- Everything else about `Dropped` stays: `in_history` and `count` treat it as now, since nothing it names is in the
  prompt history. `HandedBack` gains no value. Update the docs of `Unsent`, `drop_unsendable`, the two constants and the
  module's "Prompts and the queue", which say that the note names only the first.

Bookkeeping, in the same PR:

- Remove the TODO entry quoted under "The goal", the only one this plan implements.
- Remove `review_feedback_queue/trailing-closed-direct-agent-named-unsent-up-hint.md` and its `INDEX.md` line
  (`review_feedback_queue/AGENTS.md`).
- Narrow `review_feedback_queue/trailing-closed-run-cutoff-retraction-maybe-sent.md` and its `INDEX.md` line: the note
  no longer asks to attach files again on a surface without an editor. The rest stands: a closed run names such a prompt
  as unconfirmed rather than as dropped, a second cut-off prompt overwrites that note, and with an earlier note up the
  prompt is only counted.
- Narrow `review_feedback_queue/trailing-closed-run-discards-later-in-flight-prompts.md` and its `INDEX.md` line, bucket
  unchanged: the note now counts the lost prompts, and what remains is that their text is gone. Replace its sentence
  that `TODO.md` asks to consider the count with a pointer to the maintainer's review in
  `product-council/decisions/2026-12-23-unsent-messages-when-agent-exits.md`, which wants the text kept on the host. If
  `TODO.md` has an entry for that work, point to it too.
- Extend the unreleased fragment `releasing/changelog.d/direct-agent-prompt-ids-settle.md`, whose second paragraph
  describes the Restart note, with the count's place and with the count of prompts lost when the agent ends. If a
  release has taken that fragment, add a new one per `AGENTS.md`, "Changelog fragments".
- Run the user-facing text review (`.agents/user-facing-text-review.md`) once at the end.

### Tests

Follow `.agents/test-authoring.md`. Most existing tests of these notes build the expected text through the same
functions, so they follow the change. Write the full literal sentence, count included, once per lead, so that the words
are checked.

- A layout test with the real text system (R-VE9DD): for every lead, with a first line far longer than two lines and a
  file hint, the count is inside the visible lines at a 320 px pane, also at the largest terminal text size, where the
  gutter is wider. Every lead, because where a line breaks matters more than its length.
- One rejected prompt with files, named beside a draft, with no other prompts in the note; then the agent ends. The note
  drops the Up and re-attach words, and regains them after a Restart. Keep it a lone note: that is the case the queued
  finding is about.
- Others with a different reason than the quoted prompt: the note says "came back" and names no reason.
- `the_agent_ending_drops_the_queue_and_names_the_first_unsent_prompt`: with two prompts on their way the note says that
  one more was lost, in literal words, and neither is in the prompt history. The same for a run that failed or lost its
  session, with its words. Rename the test if its name no longer fits.
- A prompt waiting to go back in the editor when the agent exits, with one that came back with it and one still on its
  way: the note names the waiting one and counts one lost, not two.
- `a_new_dropped_prompt_warning_takes_precedence_over_the_history_count` stays as it is: one prompt is dropped there.
- The layout test covers the two "lost" leads too.

### Out of scope

Keeping or recalling the text of prompts lost when the agent ends, prompts the host had queued (each has its own
warning), the notes about a prompt back in the editor, warnings from the supervisor, what the notes claim about a
take-back the connection cut off, and restoring attachments.

### Scope reassessment

The expected size is a few dozen lines of product code, much of it text, plus tests, rules and comments. A new kind of
note, a new reason value, any change to which prompts are kept, returned or sent or to when a session's view is kept, or
a change outside the direct agent surface would be a substantial departure. Before implementing one, run a fresh-context
review at your own model and effort. Give it the request, the decisions, this outline, the current diff and the proposed
departure (what changed, why it is necessary, which simpler alternative was ruled out), a private findings file, and
this charter:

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

Repeated corrective reviews of the same component also call for this before another round of repairs. A close
reuse-versus-duplication call within the agreed scope is yours to make after the review; log it as a DECISION.
Sub-agents you give work to stay inside this outline: an unapproved mechanism is left unimplemented and reported back.

## Resume protocol

After the checkout check, and once you hold the plan's claim, invoke the `agent-resumeable` skill with the plan's
working log: `log.md` in the directory that `cargo xtask records path plan/returned-prompt-count-first` prints
(`plans/.agents/outside-files.md`, "Files outside the repository"). If the log exists, read all of it, compare it with
the open PRs and the repository, and continue from where the work stands. If it does not, this is a fresh start. Nothing
is logged beside the checkout.

## Execution mode

No-workhorse mode, the default for plans. Send no unit of your own decomposition to a weaker model or a lower effort
than your own. Do not invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already
active when you start, stop it for this goal. Sub-agents at your own model and effort are allowed when they would finish
the work sooner at the same quality, though this change is probably too small for that to pay. If concurrent agents
could conflict, give them separate jj workspaces and merge the results yourself. You own the stack and the PRs.

The review gate and the scope reassessment are not units of your decomposition. Neither are the sub-agents that
`plans/AGENTS.md`, "Sub-agents this file requires", lists (the resume check, the cold reads, the spec-compliance review,
and the user-facing text review at the model that file fixes): they are exempt from this section. Launch a sub-agent
natively when the harness has the model, and through `scode-harness-shellout` otherwise.

## PR discipline

Use the `jjstack` skill. One PR is expected, with the bookmark `plan/returned-prompt-count-first/01-count-first`. If you
find a reason to split, keep a linear stack, with each spec edit in the PR whose code makes the old text false.
Bookmarks are `plan/returned-prompt-count-first/<nn>-<short-name>`.

The base is `main@origin`, or this plan's own open PRs on a resume; never another plan's PRs. Set it up as
`plans/.agents/executing.md`, "Executing one plan", step 6 says, and stay on it: no rebase onto a newer `main` during
the run or before delivery. PRs stay drafts. Never mark one ready and never merge. When a PR needs correcting, including
one from an earlier run of this plan, restructure it instead of adding a correction on top. Never edit `plans/`.

Commit and PR text follow `AGENTS.md`, "Conventional Commits". Do not edit pages under `website/src/content/docs/` or
anything under `scripts/docs-shots/`. This change needs no `website/docs-notes.d/` note.

## Review gate

Before any PR is finished, have its changes reviewed by one fresh-context agent on **opus at high effort**. The
maintainer chose this reviewer, so it is an explicit demand for the model and effort. Its prompt names the repository
root, the commit range or bookmark, a findings file in your scratch directory, and carries this charter in full, since
the reviewer has no other context:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS state.

Include this file's acceptance criteria in the prompt. For test changes, also give it the full text of
`.agents/test-authoring.md`. Address what it finds before moving on. The spec-compliance review comes after this gate,
not before it.

## Validation

Choose checks per `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, and `.agents/validation.md`,
"Finishing work" plus the entries that apply. This is a desktop app change with spec, Markdown and test edits, so expect
the affected `farhelm-gui` tests run through `python3 scripts/record-test-run.py`, clippy and formatting, the test-sleep
check, `python3 -B scripts/spec-for check`, `python3 releasing/check-changelog.py format`, and
`python3 -B scripts/todo-picker.py check`. Do not run the whole battery. The live-install fence in `AGENTS.md` applies
throughout.

## Resource watchdog

Right after the resume protocol and before the first delegation, start the `scode-build-goal` skill's own watchdog, the
Deno script `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. Do not write another one.

- **Status file:** `farhelm-plan-returned-prompt-count-first-watchdog.json` in the parent directory of the executing
  checkout, derived as that skill's "Placing the files" describes. It never goes in the record's directory.
- **Watched paths,** each passed as `--path`: the checkout root, the home directory, the system temp directory, the
  status file's directory, your scratch directory, and any worktree or build directory you later create on another
  filesystem (restart the sampler to add one). The interval is 60 seconds, with the script's default alert levels.
- **Claude Code:** run `watchdog observe --status <file>` under one Monitor and
  `watchdog sample --status <file> --path <dir>...` under a second, both at the maximum timeout. When either expires or
  restarts, stop the other, arm both again with the observer first, then run `check`. An expiry is routine; a monitor
  exit is a monitoring failure.
- **Codex:** arm `watchdog observe --status <file> --exit-on-event` and then the sampler as two runs of the
  `skillette-codex-wake-on-exit` mechanism, then run `check` and carry on. After each callback, acknowledge it and arm a
  fresh observer. After a `STALE`, also stop the hung sampler through its handle, act on any alert in its output, and
  arm a new one. A `codex exec` session uses the fallback.
- **Acting on it:** on `ALERT`, `WORSE`, or a `check` that reports a shortage, stop launching work, remove worktrees and
  build caches this run owns, wait for or stop the job most likely responsible, and resume once `check` passes. If
  nothing you own frees enough, log it as a blocker and keep launches paused. On `STALE`, `ERROR`, a monitor exit or a
  failing `check`, pause launches, stop a hung sampler before starting another so that two never write the same file,
  and resume once `check` passes. A sampler that dies again before writing a sample, or a source still unreadable after
  a restart, is logged as a blocker and retried at the next natural boundary. `RECOVERED` and `FRESH` need only a
  `check`. Run `watchdog check --status <file>` before every new workload and at natural boundaries.
- **Verification,** once per session before the real monitors, on throwaway status files in your scratch directory with
  `--interval 5`: a sampler with `--synthetic-alert` delivers an `ALERT`; a sampler killed through the `pid` in its
  status file is reported as an exit; a sampler with `--stall-after 2`, watched by an observer armed first, gives
  `STALE` within two intervals of the missed sample. Stop the throwaway runs.
- **Fallback:** if neither mechanism exists or verification fails, log that, run the sampler as a plain background
  process, and rely on `check`. Do not poll the status file on a timer. Without `deno`, launches pause until it is
  installed.
- **Lifecycle:** log the monitor handles, status path, watched paths and mechanism, and include them in handoff notes.
  If the status file's heartbeat is still fresh at the start of a session, stop the earlier session's monitors through
  their logged handles, or else the `pid` in the file, before starting yours. Ignore callbacks from runs this session
  did not start. A resumed session runs `check` before its first launch. Stop your monitors when the plan closes.

## Decisions and the unattended fallback

Log major design decisions in the working log as you make them, labelled DECISION, with the alternatives, above all ones
that could reasonably have gone the other way.

Nobody is watching this run. Never ask the maintainer anything in conversation: no question tool, no optional question,
no offer of more work, no closing "should I also". Every fork is either yours to decide and log, or a block. Decide
routine implementation forks inside the agreed scope, and drop planner-invented machinery that the acceptance criteria
turn out not to need. Block, per `plans/.agents/executing.md`, "Executing one plan" (Blocking), when the remaining work
needs a material widening of scope, a weakened guarantee, a dropped acceptance criterion, or a rule change that needs
the maintainer and is not listed below. Finish independent authorized work first. A review finding or a log entry is not
authorization. Things worth knowing and possible follow-ups go into the report as statements.

If the note left when the agent ends has already changed on your base, for instance because the work that keeps those
prompts on the host landed first, do not call prompts lost that are kept. Drop that part, log it and say so in the
report. That is not a block.

## Done criterion

Every PR of the plan exists as an open draft and has passed its review gate, and the latest `## Decisions` entry in this
file, if there is one, is satisfied. Writing and delivering the report is your closing step under
`plans/.agents/executing.md`, not part of the goal. Merging is not yours.

## Spec compliance

Reviewed at planning per `.agents/spec-compliance-review.md`. The execution-time review is the one
`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 require. `.agents/spec-compliance-review.md`,
"Repeating a review", decides whether anything is reviewed again. Verified local text and spec corrections do not
restart the code review, scope reassessment or unaffected runtime checks. A rule change not listed here that needs the
maintainer is a block.

### Must honor

- R-PXT0D, R-A70GF: a prompt is sent once, only its ID settles it, and nothing is resent.
- R-A70GF: a put-back note's lifetime, setting changes leaving other notes, the uncertainty note after `/clear`,
  "unconfirmed" never called "unsent", and a snapshot settling cut-off prompts before any is named or counted.
- R-ATSYP, R-DBDAA: what Escape and Ctrl+C take back, and a prompt named beside a draft kept under Up with the number of
  files to add again, while there is an editor.
- R-1S9PD: the note says how many files to attach again while the surface takes files, and never hides an attachment
  refusal.
- R-RBT5F, R-F8PMQ: a returned prompt never touches the draft, and the prompt history is unchanged.
- R-CZFGC: when a surface with unsettled prompts or a note is kept.
- R-HCKBW, R-ACCKR: what the supervisor held is its own to drop, with its own warnings.
- R-F20D9, R-0HQSX: the closed status line replaces the editor.
- R-TVR0D, R-67S0N, R-R6TZG: quoted text is escaped, and the whole note is in its accessible name.
- R-3WZ1J, R-VE9DD: the main pane's narrowest width, tested with the real text system.
- R-SMCM7, R-F64VS: the maintainer approved the words "The agent restarted before confirming this prompt" and rejected
  keeping lost prompts in the open view. Both decisions stand.

### Must change

**R-A70GF** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`).

_The order and the hints._ These follow from the request and the queued finding, and don't need the maintainer.

Detail, current text:

> The prompt history keeps text alone, so the note says how many attached files did not come back.

New text:

> The prompt history keeps text alone, so the note says how many attached files did not come back, except that a note
> quoting a prompt leaves that out on a closed surface, which takes no files (R-1S9PD). A note that quotes a prompt and
> counts others gives the count first, since the note is cut to two lines and a long prompt would hide it. In a narrow
> pane the words before the quote can then push the quote out of view, leaving it to the note's accessible name. On a
> closed surface no note offers Up or re-attaching.

Detail, current text (the accepted gap about a Restart that leaves no row):

> A prompt cut off by that reconnect is then named or counted as unconfirmed even if the old run got it.

New text:

> A prompt cut off by that reconnect is then named as unconfirmed, or counted among those that came back, even if the
> old run got it.

Summary: leave its sentences as they are and append one at the very end. Current text:

> setting changes leave all other notes intact (gaps in detail).

New text:

> setting changes leave all other notes intact (gaps in detail). A note that quotes a prompt gives any count of others
> first and, while closed, offers neither Up nor re-attaching.

_The count of lost prompts._ Confirmed by the maintainer, word for word, on 2026-12-23: the four texts below.

Detail, current text:

> except when their own run closes, where the note names only the first (below).

New text:

> except when their own run closes, where the note speaks only for the prompts lost with it (below).

Current text:

> A prompt on its way when the agent ends, fails to set up or loses its protocol session is likewise dropped, and the
> note names the first one that never went; a prompt cut off by a reattach is first settled against the snapshot, so one
> the snapshot shows delivered is never named, and one it does not is dropped, not handed back.

New text:

> Prompts on their way when the agent ends, fails to set up or loses its protocol session are likewise dropped, and so
> is one handed back that is not in the editor yet. The note names that one, or else the first on its way. When others
> on their way are dropped too, it counts them before the quote and says that all were lost. Their text goes neither to
> the editor nor to the prompt history. Prompts already back in the editor or the prompt history stay there, and this
> note leaves them out. A prompt cut off by a reattach is first settled against the snapshot, so one the snapshot shows
> delivered is neither named nor counted, and one it does not is dropped, not handed back.

Current text (the accepted gap about a prompt delivered while the app was away):

> or, on a closed run, dropped and named as unsent.

New text:

> or, on a closed run, dropped and named as unsent or counted as lost.

Summary, current text:

> new runs and closed sessions drop it with a note.

New text:

> new runs and closed sessions drop it with a note naming the first and counting the rest.

Add the new and changed tests to `enforced_by`. R-A70GF and R-DBDAA say that a closed run names a cut-off take-back "as
dropped", which the code already does not do for one that may have gone.
`trailing-closed-run-cutoff-retraction-maybe-sent.md` records that, and this plan does not settle it. R-CZFGC stays
true.

**History** (`spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`, decisions): a dated entry citing R-A70GF.
It gives the reason for the count's place, and says that the maintainer chose to say how many prompts were lost when the
agent ends over leaving that note as it was, with a pointer to the council record for why the view keeps no copy. No
rule is retired and no rule ID is added.

### Planning checklist of concerns

- R-3BX7G, R-6D400 (wire protocols): no. The view already has every number it shows.
- R-RDJKN, R-C5698 (release site, installer, updater): no.
- R-ZM4W8 (persisted state): no. The notes are in the view's memory, as today.
- R-QMPWJ (running sessions), restart survival, older or newer components: no.
- The CLI agents are taught, or what they see: no. Nothing is sent to the agent.
- New outbound connection, credential, trust decision or destructive action: no.
- Per-harness branch: no. The notes are shared by every directly integrated agent.

## Release note

No release note needed.
