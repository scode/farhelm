# Keep your place in a prompt

## Request

- Preserve cursor and selection as audio arrives. Put the cursor at the end on recall or return, restore the old draft
  selection and make history navigation respect wrapped lines after editing or moving. From plan
  `recall-prompt-attachments`.

### Agreed scope

Today a finished upload can move the cursor. Preserve the cursor and selection in recalled and ordinary drafts. While
you’re composing characters, Farhelm may still tell you it skipped adding your preset text for audio attachments.
Deferring it would add complexity for a rare case. Today recalled and returned messages can put the cursor at the start.
Start at the end, restore your own draft’s selection and let repeated Up and Down browse until you edit or move. Then
navigate wrapped lines first so Up won’t replace a draft midway through a paragraph.

## Implementation outline and acceptance checks

Extend the direct prompt's existing history and editor state. Preserve selection across audio insertion, respect active
composition and the existing skip notice. Restore the displaced draft with its original selection. Repeated history
steps stay in history until editing or moving. Reuse editor layout for visual-line boundaries after that. Exercise
recall and return, a backwards selection, multiline wraps, audio and composition. Keep attachment handling and send
behavior intact.

Preserve existing contracts except for explicit changes needed for this request. Update each affected rule with its
implementation. Use narrow regression checks. Remove the covered TODOs in the final PR.

Keep this policy in DirectAgentView and Browse. Store the displaced draft's selection only for this walk. Moving ends
consecutive browsing but retains the draft. Editing ends the walk. Restore directional byte selections through the
shared text input, using the existing paste recovery mechanism. Take the current selection at audio completion and
preserve suffix-only undo. Recall and return still clear undo between prompts. Use the underlying editor layout for
visual rows at the active end through the component, preserving caret_line for logical lines. Check with real text and
reversed selections.

Keep low-level editor access inside components. Use supported geometry, including both sides of a wrap. Explicitly
position the caret before Backspace in the recording removal test.

## Running this goal

First verify that the nearest Git worktree or jj workspace containing the working directory (a Git file counts) has a
remote for the Farhelm project on GitHub, scode/farhelm. Never try an enclosing checkout on failure. If wrong, stop
before writing anything, even a log, and report that this needs a Farhelm checkout. All project paths are relative to
the root of the checkout the executing session runs in.

Immediately invoke `agent-resumeable` with the resolved absolute path of log.md in the record
`plan/prompt-edit-position` returned after claiming by `cargo xtask records path plan/prompt-edit-position`. Follow
`plans/.agents/outside-files.md`, "Files outside the repository". Start fresh if absent. Otherwise read the entire log,
check the actual checkout, GitHub PRs and Decisions, and resume from verified progress.

### Resource watchdog

Immediately after resume setup, before delegation, start the Deno watchdog from scripts/watchdog beside the installed
scode-build-goal skill, resolved with realpath. Use `farhelm-plan-prompt-edit-position-watchdog.json` in the executing
checkout's parent, outside the record. Follow that skill's “Resource watchdog” procedure throughout. Log handles,
delivery method, status and watched paths, and preserve running state across handoffs. On resume reconcile a fresh
heartbeat first. Stop the old sampler by recorded handles where possible, otherwise by its recorded pid, before starting
yours. Ignore callbacks you didn't arm.

Pass each watched directory to sample with --path. Include the checkout root, home, system temporary directory, status
directory and session scratch. Restart to include new build directories or worktrees on other filesystems. Sample every
60 seconds. Keep default alerts for disk under 5 GiB free (one quarter for volumes smaller than 20 GiB), or under both
10% and 20 GiB, and memory including cgroups under both 10% and 4 GiB. Expect one notice per shortage, further quarter
lost and recovery.

Prove delivery each session with separate disposable scratch status files and --interval 5. Verify ALERT with
--synthetic-alert, an exit after killing the test sampler by its recorded pid, and STALE within two missed intervals
using --stall-after 2 with observer armed first. Stop test runs. Use the same mechanisms for tests and real runs.

- Claude Code uses two 30-minute Monitors. Start `watchdog observe --status <file>` before
  `watchdog sample --status <file> --path <dir> ...`. Treat every line as a notice. On expiry or restart stop the pair
  and rearm together in that order, then check. Actual exit is failure.
- Interactive Codex uses the skillette skill's codex-wake-on-exit procedure for two separate runs, observer first with
  --exit-on-event, then sampler as above. Check and continue. Callbacks arrive at turn ends. Acknowledge and rearm the
  observer on exit 10. On STALE stop the hung sampler through wake-on-exit stop, handle any alert in its stdout.log and
  restart it. Sampler exit is failure. Check again. Use only owned handles.
- Without reliable delivery (including one-shot Codex or failed verification), log why and run the sampler in the
  background with explicit checks. Never poll on a timer or increase the interval. Without Deno pause launches pending
  installation.

Run `watchdog check --status <file>` before each launch including the first, after arming and on returns, PR completion
and handoffs. On ALERT, WORSE or shortage stop launches, remove only owned disposable caches and gated worktrees, wait
for or stop the responsible owned delegate. On ERROR, STALE, exit or failed monitoring pause launches and restore the
pair, stopping any hung sampler first. A second death before sampling or a source still unreadable after restart waits
until the next natural boundary. Log unresolved shortages or monitoring failures as blockers. Resume only on passing
check, including after FRESH or RECOVERED. Stop owned monitors at close using TaskStop or wake-on-exit stop as
applicable.

### Implementation and review

Use no-workhorse mode. Never load, invoke or follow scode-galaxy-brain or scode-model-routing. If galaxy-brain is
already running, block before dependent work. Never delegate your own work to a weaker model or lower effort. Consider
same-model, same-effort agents where faster without losing quality, in isolated worktrees or jj workspaces if necessary.
Own integration and the stack. Required independent reviews remain exempt, including the resume check, blocked question
and report cold reads, spec review and final wording review under `plans/AGENTS.md`, "Sub-agents this file requires".
Launch natively or use scode-harness-shellout when a requested model is unavailable natively.

Before a substantial departure from the outline or another round of repeated corrections to one component, reassess
necessity with a fresh reader at your model and effort. Reuse a suitable independent checkpoint. Supply request,
decisions, outline, diff, proposed departure, reason and simpler alternative ruled out. Give bounded assignments.
Delegates leave unapproved mechanisms unbuilt and report dependencies, checks and omissions at handoff. Supply this
charter and a private findings path.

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

Follow `plans/.agents/executing.md`, "Executing one plan", including setup, claim checks, records pushes, tests,
delivery and close. Using jjstack, make a linear stack of small coherent draft PRs from main@origin or this plan's own
open stack on resume. Stay on the step 6 base. Use `plan/prompt-edit-position/<nn>-<short-name>` bookmarks. Restructure
earlier PRs, including inherited ones, to avoid churn and corrections on top. Never mark ready or merge. Never edit
plans/ directly. Use the queue script for transitions. Follow root AGENTS.md for commit wording, changelog fragments,
documentation and validation. Leave website documentation and screenshot scripts alone. Remove all covered TODOs in the
last PR.

Before finishing each PR, require one fresh-context Opus high reader with none of your conversation. Give it the
checkout root, exact range or bookmark and a private findings file. Review general correctness, bugs, missed cases,
invariants, acceptance criteria, design fit and simpler alternatives, and idiomatic use of each language. Report most
severe first with file, quoted code, problem and smallest fix. Edit nothing else and touch no VCS state. Address
findings before moving on.

Never ask the maintainer anything in conversation, including optional offers. Log consequential decisions as DECISION
with alternatives as they arise. Settle routine forks in scope, including close reuse choices after reassessment. Remove
needless machinery. For expanded scope, weakened guarantees or omitted requirements use only an agreed fallback.
Otherwise continue independent authorized work and block dependent work under step 10. Neither reviews nor logging
confer approval. On a reduction remove excluded work and its gates. Put caveats and possible follow-ups in the report.

Done when the open PRs collectively meet the acceptance criteria, each has passed review and the latest Decisions are
satisfied. Step 11 review and report delivery and step 12 close follow.

## Spec compliance

Follow `plans/.agents/executing.md`, "Executing one plan", step 11 for the whole stack and
`.agents/spec-compliance-review.md`, "Repeating a review". Block on any unlisted change requiring maintainer approval.
Verified local text and spec corrections do not restart ordinary review, scope reassessment or unaffected runtime
checks.

### Must honor

- R-A70GF Return only known unsent messages to an empty editor. Keep uncertain returns in history and preserve notes and
  files.
- R-DBDAA Preserve Escape and Ctrl+C priority and take-back confirmation.
- R-1S9PD Each upload keeps its receiving draft and slot even across history changes.
- R-04EA0 Keep the recorded byte range tied to its own instruction and chip.
- R-MQKCY Fold only intact instructions with their recordings.
- R-FSQB0 Typing remains live throughout upload.
- R-PGWZB Keep files separate by prompt during recall.
- R-PRYFD Count chips and pending uploads against the same 32 slots.
- R-3J7J9 Retain the recording until delivered or discarded.
- R-MC1DX Keep existing upload and retry conditions.
- R-6VHWT Leave consumed dictation keys and marked text alone.
- R-51AQN Menu arrows precede history. Restoration is no edit. Preserve picks and literal message meaning through suffix
  undo.
- R-QHC43 Keep the slash menu's key handling and command identity.
- R-P8XKC Keep manual and automatic submission gates.
- R-3K9DF Use the displayed spelling for returned text, including escaped hidden characters in a slash word.
- R-67S0N Retain escaped draft disclosure.
- R-TVR0D Keep host text escaped.
- R-07RYQ Preserve invisible-character protection.
- R-N40W8 Permission selection needs focus in the answers and the existing guard.
- R-K1HWE Keep the held-arrow guard over an empty editor beside a waiting request.
- R-7H6BW Use the coordinator's repeat flag inside binding actions.
- R-7Q1B1 Arrows in the answers still move through options.
- R-YC4WY The form retains its arrows and leaves the prompt cursor and history position intact.
- R-40VYY Preserve editor and form focus routing.
- R-NZ6AQ Only a drawn, focused editor's selection overrides transcript Copy on Mac.
- R-RBT5F A refresh preserves typing, caret and focus.
- R-Y35VV Keep form, menu, voice and focus-handoff priorities.
- R-1AA63 Late results never grab focus here.
- R-GF2M4 An unsolicited result cannot take over editing.
- R-J71VR Keep focus changes in the coordinator.
- R-RSZ8T Keep existing text-field movement shortcuts.
- R-5W6NH Preserve pending-paste invalidation.
- R-G9KB0 Use the displayed editor geometry and target.
- R-5NHH8 Keep the existing early input allowance.
- R-8AQQD Leave unused editor arrows to the control.
- R-D4YBF Caret movement and programmatic replacements must not trigger outer-region reveal.
- R-1CA9Z Keep shared controls under their one owner.
- R-F8C4B Reach Kit controls through components.
- R-BN6N3 Keep Kit in the app crate for supported uses.
- R-SEXFD Keep Kit geometry and selection access inside components.
- R-G645K Handle absent layout without callback unwraps.
- R-6A4K7 Request redraws outside prepaint.
- R-N05K3 Use seeded scheduling for in-process asynchronous tests.
- R-T7BJX Flush outside window updates and draw before querying.
- R-VE9DD Use the real text system for wrap tests.
- R-48XTJ No individual harness or provider checks in shared code.
- R-5HAG9 Keep the desktop runtime in Rust.
- R-N5DRS Keep GPUI and Kit pinned.
- R-47XMQ No framework upgrade in this work.
- R-KJ5VF Equivalent controls share behavior.
- R-0GZCQ Preserve actionable failure reporting.
- R-Q52B9 Use the prompt's current terminal text size for wrapping.
- R-XJGTX Keep text-size shortcuts out of the editor.
- R-9GM3R Keep the slash menu's keyboard highlight independent of hover.
- R-W4PPP Keep scrollable content reachable by keyboard.

### Must change

The following edits follow from settled behavior. Make each in the same PR as its implementation.

- R-ATSYP CONTRACT/direct-agents.md. After “It sets the draft and its files aside and sends nothing.” add “Recalled and
  returned messages start with the caret at the end. Up and Down move through wrapped rows before stepping through
  history, except that consecutive history steps keep browsing until the user edits or moves the caret or selection.
  Stepping back out restores the draft's caret and selection.” In detail after “A prompt the host refuses comes back the
  same way at once.” add “Place the caret at the end of the message shown. When the editor has the arrows, Up steps into
  history from the first displayed row. After a history step, either arrow can step again from any row until the user
  edits or moves the caret or selection. Moving alone keeps the walk open. Then Up steps back only from the first
  displayed row and Down steps forward only from the last. Stepping out restores the draft with its original selection,
  including direction (R-F8PMQ).”
- R-F8PMQ direct_agent/INTERNALS.md. After “Each choice carries its own chips and recordings.” add “Keep the set-aside
  draft's selections for stepping back out (R-ATSYP). Moving the caret or selecting text alone keeps the walk open.” In
  detail replace “restores the set-aside draft with its meaning, chips and recordings without adding it to history.”
  with “restores the set-aside draft with its meaning, chips, recordings and original selections, including their
  direction and which was active, without adding it to history. Moving the caret or selecting text alone changes how the
  next arrow acts (R-ATSYP) but leaves the draft set aside.”
- R-27FD6 CONTRACT/voice-dictation.md. Replace “Preserve drafts and IME composition.” with “Preserve drafts and IME
  composition. Adding audio leaves the caret and selections in place, including on a recalled draft.” In detail replace
  “removable chip and insert the preamble without replacing draft text.” with “removable chip and append the preamble
  without replacing draft text. Keep each caret and selection where it was just before the append, including selection
  direction, whether the receiving draft is shown, recalled or set aside.” Keep the composition exception unchanged.

### Concerns

Local editor actions are synchronous. Existing asynchronous audio upload and composition policies stay intact.

No supervisor message or protocol changes (R-3BX7G), host wire or adoption changes (R-6D400), release site changes
(R-RDJKN), persisted format, defaults or restart changes (R-ZM4W8), new requirements on running sessions or older
checkpoints (R-QMPWJ), installer, bundle or update layout changes (R-C5698). No new connections, credential flows, trust
decisions, destructive actions or harness or provider branches. No agent CLI or terminal change.

## Release note

No release note needed.
