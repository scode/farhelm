# Show a sent recording as one line

Dictating to a directly integrated agent sends Farhelm's instruction to transcribe the recording along with the WAV. The
transcript then shows that whole instruction and the WAV's long path as if the user had typed them. Show one line the
user can open instead.

This plan runs after `direct-agent-turn-layout.md` has landed. Build on its rows and its screenshot scenes.

## What was asked

The TODO.md entry this plan covers:

> **Compact sent voice prompts in the direct-agent transcript.** After the layout work, retain enough information to
> fold intact generated instructions without hiding user edits. Compare the result with the mock after reconnect too.

The effort brief adds, under "Sent voice prompts":

> - Show a sent recording as one expandable prompt, e.g. `Voice prompt · voice-1.wav · 0:06` when duration is known. Put
>   the generated instruction and full attachment path inside. Keep the user's own text visible. Fold only what Farhelm
>   knows it generated. Never guess from a filename or matching prose. Leave the editable draft and the prompt sent to
>   the harness intact.
> - Plan for the origin of the generated instruction and the recording duration to survive queueing, retraction, recall,
>   reattachment and supervisor restart. Today's prompt records contain only text and attachment paths. Check protocol
>   and checkpoint compatibility. Show edited instructions and anything of uncertain origin in full, including older or
>   replayed prompts without that information.

The maintainer asked for the whole phase to run without intermediate visual sign-off. They also settled (2026-12-21)
that pressing Up on an old voice prompt keeps bringing back text alone.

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

Then exercise the transitions in the real app: upload, sending, queued, taken back, sent and reconnect. Stage the
recording. Use `scripts/gui-agent.py` (`docs/gui-agent.md`) and the scripted ACP agent, `farhelm-fixtures fake-acp`, and
watch for jumps, clipping and controls covering the conversation. Start it the way
`crates/farhelm/tests/e2e/direct_agents.rs` does: a launch wrapper prefix running a script that ignores its arguments
and execs `fake-acp`. Never launch Antigravity (ACP) without that wrapper, since a plain start runs the real `agy` and
can spend vendor turns. The fake has no reads, searches or ordinary failed commands. The scenes cover those. Add nothing
to the fake or the script for them. Don't open a real microphone. That check is for macOS and goes in the report as one
for the maintainer.

The report says what was compared, names the scenes and where their pictures are stored, and lists the deliberate
differences. Don't wait for a visual sign-off. The maintainer looks at the combined result once all three pieces of this
phase have landed.

## Acceptance criteria

- A dictated prompt shows as one line, `Voice prompt · <file name> · <m:ss>`, in the prompt band. The file name is the
  last part of the host path in every state. While the prompt is on its way or queued, its one row shows the first line
  the user wrote. With none, a lone recording shows its line there, and several attachments show their count, as today.
  Once it is in the transcript, opening it shows the instruction and the full path. The fold behaves like the other
  folds (R-W4Y0S).
- When the user typed something too, their text shows as an ordinary prompt with the recording's line below it. Only the
  instruction Farhelm inserted is folded.
- Several recordings in one prompt get a line each. Other attachments show as they do for any prompt.
- If the user changed any part of the instruction, all the text shows. If the recording's chip was removed, the text
  shows and there's no recording line. A recording attached without its instruction gets the line with only the path
  inside.
- All that holds after a reattach, a supervisor restart, and a prompt that comes back into the editor with its chips
  (taken back from the queue, refused, or cut off by a lost connection) and is sent again. A prompt that goes to the
  prompt history instead keeps text alone, as today.
- Prompts from before this change, prompts an agent replays, and a saved transcript prompt whose record doesn't fit its
  text show in full, as today.
- The editor, chips, the text and attachments the agent receives, and when dictation sends by itself (R-27FD6) are
  unchanged.

## Decisions already made

- **What is recorded.** Each prompt gets an optional list of recordings: which attachment it is (each at most once), the
  length of the audio in milliseconds, and the byte range of the inserted instruction in the prompt text, absent when
  there was none. Ranges don't overlap. The duration comes from the captured sample count.
- **Who records it.** Only the app that recorded the audio. A file named `voice-1.wav` or text matching the configured
  instruction proves nothing. The supervisor stores and returns the list and never sends it to the agent. A replayed
  prompt, a launch's initial prompt and a prompt from another agent have none.
- **Following edits.** The editor keeps the range as text is edited before or after it, and drops it for good when an
  edit touches the instruction. Compare the text before and after with `diff_common_lines` on its bytes
  (`crates/farhelm-proto/src/direct_agent.rs`). Where that is ambiguous at the instruction's edge, drop the range. An
  edit that leaves the instruction's bytes in place, such as pasting the same words over it, may keep it. Leave
  `slash::Completed` alone. It follows a command name and has its own contract.
- **A range belongs to the draft the instruction went into.** The chips stay in place while Up shows an older entry, so
  a prompt sent or edited from that entry carries its recordings without a range. The editor also doesn't report the
  surface's own changes, such as Tab completion (R-F8PMQ), so compare there too. Test sending and editing a recalled
  entry with a recording's chip attached, and dictating during a walk.
- **The file name on the closed line isn't a link.** It would resolve against the session's directory and could reach
  another file of that name. The full path inside is the link, under today's rules.
- **The range is measured on the text that is sent.** The draft shows an agent's command name escaped and sends it raw
  (R-3K9DF). Apply the same step when that name is rewritten on sending and when a prompt comes back.
- **A record that doesn't fit.** On the stream it is a malformed message, like any other broken bound (R-77XBE). When a
  checkpoint is read, drop the list from a transcript prompt it doesn't fit, before the event is validated, and keep the
  prompt. That includes a list that can't be read at all. On a waiting prompt, a bad list makes the checkpoint
  unreadable, like any other bad driver state. When `fit_event` in the supervisor's `transcript.rs` cuts a prompt's
  text, it drops the list.
- **Matching stays on content.** A prompt on its way is still matched to the supervisor's answer by text and attachments
  (R-A70GF). The recording list isn't part of the match.
- **The fold is keyed by the recording's host path** (R-YWXPG), so it needs no counters and survives a rebuild. If the
  same file appears in two prompts, they open together.
- **Prompt history keeps text alone** (the maintainer's answer to the brief's "recall"). Recalling an old voice prompt
  with Up brings back the instruction without the WAV. Sent like that, it has no recording and shows in full. Stepping
  back down to the draft a walk set aside, or reopening a kept draft, brings its recording list back with its chips.
- **Copying** a closed line copies that line. Copying an open one copies what's drawn (R-NZ6AQ).
- **The path inside an opened voice prompt is never shortened.** `direct-agent-readable-replies.md` shortens other
  attachment paths. Whichever plan lands second keeps this and covers it in a scene.
- **Compatibility.** The protocol version goes up by one, since the queue entry's measured size changes (R-7KWMV,
  R-BHMV9). The checkpoint gets a new format number with golden blobs of its own. Every older format is still read and
  adopted, with no recordings. A waiting prompt that carries the field under an older header, even empty or null, makes
  the checkpoint unreadable (R-HADPJ). A transcript or set-aside event that carries it there loses the list and is kept
  (R-FTVTY).
- **For Codex app-server and the Claude Agent SDK nothing changes.** The record is Farhelm's own and never depends on
  what the harness echoes.

## Implementation outline

Two PRs.

1. **`01-origin`.** Add the recording list to `UserPrompt`, `SendPrompt` and the queue entry in
   `crates/farhelm-proto/src/direct_agent.rs`, with its bounds and `queued_prompt_bytes`. Carry it through the
   supervisor's queue, transcript events and checkpoint (`acp.rs`, `runtime.rs`, `transcript.rs`, `checkpoint.rs` in
   `crates/farhelm-supervisor/src/direct_agent/`). The app and the supervisor's stream side share the protocol's type
   and checks. The driver's checkpointed queue entry keeps its own frozen copy, as its text and attachments do
   (R-FTVTY), and a test pins that it measures as `queued_prompt_bytes` does. Bump the protocol
   (`crates/farhelm-proto/src/lib.rs`) and add the checkpoint format and its blobs. Senders leave the list empty. Rule
   edits 1 to 3 and their part of 12.
2. **`02-compact`.** Pass the duration with the WAV from `crates/gui/farhelm-gui/src/voice/controller.rs` through the
   existing voice value in `terminal/attachments.rs` to the chip. A terminal ignores it. Track the instruction's range
   in the draft. Keep both in every record of a prompt or draft that keeps attachments today: in flight, handed back,
   retracting, set aside by a history walk, and kept while the view is closed (`drafts.rs`). Add the list to the
   transcript model's prompt item and draw the line there, and the closed line in the sending and queued rows of a
   prompt that is one recording alone. Those rows have no folds. Extend the layout plan's scenes with the closed and
   open line, typed text plus a recording, an edited instruction, a queued one, and the same after a reattach. Rule
   edits 4 to 12. Remove the TODO entry.

Prompt history, the supervisor's matching (`last_prompt`, `sent_prompts`) and the note about an unsent prompt stay on
text and attachments.

## The effort

- Leave the effort brief to plan review: its `Status:`, direction, decisions, `## Review of direct-agent-voice-prompts`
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
- **Log and resume.** The working log is `log.md` in the plan's record, `plan/direct-agent-voice-prompts`, whose
  directory `cargo xtask records path plan/direct-agent-voice-prompts` prints after you claim the plan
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
  `plan/direct-agent-voice-prompts/<nn>-<short-name>`. PRs stay drafts. Never mark one ready and never merge. Correct a
  PR by restructuring it, not by adding a fix on top. Code added in one PR and deleted in a later one means the stack is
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
  `farhelm-plan-direct-agent-voice-prompts-watchdog.json` in the parent directory of this checkout, never in the record.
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
"Repeating a review". A rule change that isn't listed here and needs the maintainer is a block. The layout plan lands
first and rewords R-P2FZ3 and R-F20D9. Apply the insertions below to its text. The IDs R-NEW1 to R-NEW3 are
placeholders: mint real ones with `scripts/spec-for new-id`.

### Must honor

- R-27FD6, R-CTAZT, R-D30DP: the instruction goes in literally, sends itself under today's conditions, and dictation
  into a terminal is untouched.
- R-EX0PX, R-MC1DX: count samples, not elapsed time. The WAV is unchanged.
- R-A70GF, R-PXT0D, R-HCKBW: nothing is resent, and the list never decides a match.
- R-7KWMV: the app and the supervisor measure a prompt, list included, with the same function. 60 KiB still holds.
- R-77XBE, R-HADPJ: every field is bounded and checked. A hostile list never panics the supervisor. A bad event never
  drops the rest.
- R-GHG95, R-BHMV9, R-BXCXR: one protocol bump, in the PR that adds the field. Rename
  `protocol_version_is_pinned_at_111`. Samples cover prompts with and without a list.
- R-FTVTY, R-AE47K: frozen parts keep their own types and refuse unknown fields. Transcript events decode tolerantly.
  Formats 1–5 and their blobs stay as they are.
- R-650Q4, R-ACCKR, R-ZE9PQ: the list is checkpointed with its queue entry and leaves with it. The queue keeps its
  bounds.
- R-48NJ4: a snapshot this build writes passes its own checks.
- R-D4659, R-TK73X: a prompt from another agent never carries a list. A transcript carried across Restart keeps its
  lists.
- R-3K9DF, R-51AQN: a command name is shown escaped and sent raw.
- R-67S0N, R-N9C6S, R-TVR0D: file name, path and instruction are drawn as host text, joined to Farhelm's words only in a
  host sentence.
- R-W4Y0S, R-Q76YA, R-9AFFA: a fold stays as the user left it, never counts as new output, and keeps row identity and
  the cache.
- R-7Q1B1, R-R6TZG: the fold is click-only with hover help. Its words, length and state reach assistive technology.
- R-NZ6AQ, R-Z6HX9: a copy is what is drawn.
- R-1S9PD, R-DBDAA: chips come back only into an empty editor. Removing one drops its recording.
- R-NFHM0, R-57YR9, R-N67K8: only the opened recording's full path is a link.
- R-PS4ZX: an event cut to fit its bound is still valid. The queue's 128 KiB includes the list.
- R-5V0X2: no shim for another protocol version's messages. Only checkpoints of older formats are read.
- R-PFA82: a UI session reset drops recordings with the draft.
- R-48XTJ, R-K9N6P: no branch on the harness and no reading of what it echoes.

### Must change

All follow directly from the TODO entry and the brief, except the sentences on prompt history, which the maintainer
confirmed (2026-12-21).

**1. New rule R-NEW2, `crates/farhelm-proto/src/direct_agent/CONTRACT.md`, "What the stream carries"** (`01-origin`).
Current text: no current rule.

> - R-NEW2: A prompt can list the recordings Farhelm's dictation attached to it (which attachment, audio length, byte
>   range of the inserted instruction). Only the app that recorded writes the list, the agent never gets it, no list
>   means the origin is unknown, and every field is bounded (detail).

> ### R-NEW2: A prompt's recordings
>
> The list travels on the send input, the held prompt and the `UserPrompt`. The supervisor stores and returns it
> unchanged and acts on nothing in it. A prompt from another agent, a launch's initial prompt and a `session/load`
> replay have none. A viewer draws from the list alone and never infers a recording from a file name or matching text.
>
> Each entry names one of the prompt's attachments, each at most once. The length is in milliseconds, at most 600,000.
> The range is absent when no intact instruction is in the text. Otherwise it is nonempty, falls on character boundaries
> inside the text and overlaps no other entry's. A message that breaks this is refused (R-77XBE). Cutting a prompt's
> text to fit drops its list. Omit an empty list, so a prompt without recordings encodes as it did before. The list
> counts toward the prompt bound and the queue's measure (R-7KWMV).

Add this to the manifest of the same file, whose summary goes over the 2.5 KB limit:

> ```toml
> [[allowance]]
> file = "CONTRACT.md"
> kind = "summary"
> reason = "R-NEW2's summary names who may write a prompt's recording list, that the agent never gets it and what its absence means, beside the snapshot and prompt-bound terms of R-6A50T and R-7KWMV; with the other 9 rule summaries it comes to about 2.8 KB, over the 2.5 KB cap"
> ```

**2. R-6A50T, detail, same file** (`01-origin`).

Current:

> Keep known times from format 5 checkpoints.

New:

> Keep known times from checkpoints of format 5 or later.

**3. R-AE47K, detail, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`** (`01-origin`). The summary stays. Claim
the new blobs in the manifest as the format 5 ones are, and add an entry on format 6 to that module's history.

Current:

> Format 5 is what this build writes. Its only addition to format 4's frozen state is optional `requested_at_ms` on each
> `PermissionWait` in `AcpState.permissions`.

New:

> Format 6 is what this build writes. Its only addition to format 5's frozen state is the optional recording list on
> each waiting prompt in `AcpState.queued`, in a frozen type of the driver's own (R-FTVTY). Under formats 1–5 refuse
> even an empty or null list on a waiting prompt (R-HADPJ), and restore waiting prompts without recordings. The
> transcript's `UserPrompt` events and those in `set_aside` carry the list as a tolerant part. Drop it there when
> reading formats 1–5, and in any format when it can't be read or doesn't fit its prompt, and keep the prompt. On a
> waiting prompt under format 6, such a list makes the checkpoint unreadable (R-HADPJ).
>
> Format 5 is still read and adopted. Its only addition to format 4's frozen state is optional `requested_at_ms` on each
> `PermissionWait` in `AcpState.permissions`.

Current:

> Format 5 keeps the observations in the embedded events (R-FTVTY).

New:

> Formats 5 and 6 keep the observations in the embedded events (R-FTVTY).

Current:

> Refuse `open_tools` from formats 1 and 2 under formats 3–5.

New:

> Refuse `open_tools` from formats 1 and 2 under formats 3–6.

**4. New rule R-NEW1, `CONTRACT/direct-agents.md`, "The surface"** (`02-compact`). Current text: no current rule. Add
its ID to `implements_rules` in `crates/gui/farhelm-gui/src/voice/CONTRACT.md`, which supplies the length.

> - R-NEW1: A recording dictated into a prompt shows in the transcript as one line,
>   `Voice prompt · <file name> · <m:ss>`. Opening it shows the instruction Farhelm inserted and the file's full path.
>   Fold only an instruction Farhelm recorded inserting and the user left unedited. Everything else in the prompt stays
>   visible there. A prompt on its way or queued keeps one row, which names the user's own text first (detail).

> ### R-NEW1: Sent recordings
>
> Text the user wrote shows as an ordinary prompt with a line below it for each recording. If the user changed the
> instruction, all the text shows and the line holds only the path. The same line stands for a recording attached
> without its instruction. A recording whose chip was removed has no line. The file name is the last part of the host
> path, and the length is that of the captured audio.
>
> A prompt on its way or queued has one row, which doesn't open. The first line the user wrote names it, or the first
> line of an instruction the user changed. With no such line, a lone recording shows its line there, and several
> attachments show their count.
>
> This survives reattaching, a supervisor restart, and a prompt that comes back into the editor with its chips and is
> sent again. A prompt recalled from the prompt history has text alone (R-A70GF), so it shows in full. Prompts from
> earlier versions and prompts the agent replays show in full, since nothing says where their text came from. Farhelm
> never guesses from a file name or matching words. The agent receives the same text and files either way.

**5. R-P2FZ3, summary, same file** (`02-compact`).

Current:

> collapsible tool and thought rows

New:

> collapsible tool, thought and recording rows (R-NEW1)

Current:

> Manual folds stay put for retained thoughts, calls and groups, even after a group loses its first members.

New:

> Manual folds stay put for retained thoughts, calls, groups and recordings, even after a group loses its first members.

**6. R-F20D9, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`** (`02-compact`).

Summary, current:

> By default fold thoughts, completed or cancelled read/search/fetch/think calls

New:

> By default fold thoughts, recordings in prompts (R-NEW1), completed or cancelled read/search/fetch/think calls

Detail, new, after the paragraph on thoughts and drawers:

> A recording starts folded to its line. The `sending…` and queued rows name a prompt as R-NEW1 says and don't open.
> Take the file name from the last component of its host path in every state, since the name its chip showed doesn't
> survive a reattach (R-A70GF).

**7. R-W4Y0S, detail, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`** (`02-compact`), new, after the first
paragraph:

> Key a recording's fold (R-NEW1) by its attachment's host path. Every upload gets a path of its own (R-YWXPG), so the
> choice holds across a rebuild. Two prompts that carry the same file open together.

Add `crates/farhelm-supervisor/src/service`, which owns R-YWXPG, to `wire_depends` in
`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`.

**8. R-A70GF, detail, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`** (`02-compact`).

Current:

> with its attachment chips, each under the name it showed when sent, and a note,

New:

> with its attachment chips, each under the name it showed when sent, its recordings (R-NEW2) and a note,

Current:

> (its chips named after their host files, since the host's queue lists paths alone)

New:

> (its chips named after their host files, since the host's queue doesn't carry the names the app showed)

Current:

> so they are matched by content.

New:

> so they are matched by content (text and attachments, never the recording list).

**9. R-F8PMQ, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`** (`02-compact`).

Summary, current:

> The editor's draft and chips are kept per UI session and session key,

New:

> The editor's draft, chips and recordings are kept per UI session and session key,

Detail, current:

> writes the draft and chips to `drafts::PromptDrafts`

New:

> writes the draft, chips and recordings (R-NEW3) to `drafts::PromptDrafts`

Detail, current:

> restores the set-aside draft, its intact command record and its lost pick into the editor

New:

> restores the set-aside draft, its recordings, its intact command record and its lost pick into the editor

Detail, current:

> and without attachment chips or a lost slash-menu pick.

New:

> and without attachment chips, recordings or a lost slash-menu pick.

**10. New rule R-NEW3, same file, "Keys, attachments, drafts and copy"** (`02-compact`). Current text: no current rule.

> - R-NEW3: Track the instruction dictation inserts as a byte range of the draft it went into, never of an entry a
>   history walk shows. An edit that touches it drops the range for good, and other edits, including escaping a command
>   name ahead of it, move it (detail).

> ### R-NEW3: Tracking an inserted instruction
>
> The editor reports only that its text changed, and nothing for a change the surface makes itself (R-F8PMQ). Find every
> change by comparing the text before and after (common start and end). Where that is ambiguous at the instruction's
> edge, drop the range: the cost is that the text shows in full. An edit that leaves the instruction's bytes in place
> counts as outside it. Putting a prompt back can escape its command name, and sending can turn the name back to its raw
> form (R-51AQN). Move the range by the same amount each time.
>
> A recording belongs to its chip. Removing the chip drops the recording and leaves the text. A dropped range leaves the
> recording with its length and path.
>
> Chips stay in place while a history walk shows another entry (R-F8PMQ), so a prompt sent or edited from that entry
> carries its recordings without a range. The range comes back only with the set-aside draft. An instruction inserted
> during a walk gets its range in the set-aside draft.

**11. R-NFHM0, detail, same file** (`02-compact`).

Current:

> The ask bar's copy of a request's own details offers none.

New:

> The ask bar's copy of a request's own details offers none. Neither does the file name on a recording's closed line
> (R-NEW1), which would resolve against the session's directory. The full path in the opened recording does.

**12. Histories and tests** (each PR for the rules it changes). `01-origin`: an entry in
`spec-lore/crates/farhelm-proto/HISTORY.md` for R-NEW2, R-6A50T and R-BHMV9, saying what the new protocol version adds
and why an older peer is refused. `02-compact`: one line per changed rule in the GUI module's `HISTORY.md`, and R-NEW1,
R-P2FZ3 and the maintainer's answer on prompt history in `spec-lore/HISTORY.md`. Update the rule counts in the allowance
reasons of the GUI module's `INTERNALS.md`. Give each new rule its `enforced_by` in the PR that adds it, and add the new
tests to the changed rules'.

### Concerns

- R-3BX7G, older or newer peers: yes. A new optional field and a protocol bump (edits 1 and 2).
- R-6D400, running hosts: the checkpoint body only. Hosts treat it as opaque, and neither host protocol changes.
- R-ZM4W8, what survives a restart: yes, checkpoint format 6 (edit 3). No database or preference change.
- R-QMPWJ, sessions from an older Farhelm: yes. Running hosts hold older checkpoints, all still adopted (R-AE47K).
- R-RDJKN, R-C5698, CLI, credentials, trust, destructive actions, harness branches: no.

## Release note

No release note needed.
