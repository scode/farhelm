# Dedicated missing-file reminder row and open-form Up hint in the Farhelm interface

NOTE: This is a plan for an unattended run, not a spec. The module spec tree (`AGENTS.md`, "Farhelm agent instructions")
stays authoritative over anything this file says, except where this file carries a spec edit as an explicit step.

You are the executing agent. This file is your goal, and you have no other context from its planning.

This plan starts only once `keep-typed-messages.md` is on `main` (it depends on `keep-typed-messages.md`'s unified
outbox note and updated `R-A70GF`).

## Checkout and resume protocol

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace
containing your working directory. Confirm first that one of that checkout's remotes points at `scode/farhelm` (SSH and
HTTPS URLs both match, with or without `.git`). If none does, stop before the resume protocol, write nothing (no log
either), and say that the goal must be started from a checkout of `scode/farhelm`. Every project path in this file is
relative to the root of the checkout the executing session runs in.

Follow `plans/.agents/executing.md`, "Executing one plan". Once you hold the plan's claim, run
`cargo xtask records path plan/returned-prompt-missing-file-row`; `log.md` in that directory is this plan's working log
(`plans/.agents/outside-files.md`, "Files outside the repository"). Invoke the `agent-resumeable` skill with that
`log.md` path. If `log.md` already exists, read all of it and resume where the previous session left off, cross-checking
against VCS state and any open `plan/returned-prompt-missing-file-row/*` PRs rather than starting over. If it does not
exist, this is a fresh start.

## Execution mode, PR discipline, and watchdog

- **No-workhorse mode (explicit maintainer requirement):** Do not send any unit of your own decomposition to a weaker
  model or lower effort than your own. Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at
  any point; if galaxy-brain is already active, stop it (this file is the maintainer's instruction to do so). Sub-agents
  at your own model and effort are allowed whenever they finish work sooner without costing quality (concurrent writers
  use separate worktrees or jj workspaces whose results you merge back). Launch any model you cannot reach natively via
  `scode-harness-shellout`. You own the stack and every PR.
- **Exempt reviews:** The review gate below, scope reassessment (at your own model and effort), and the sub-agents
  listed in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads, spec-compliance review,
  user-facing text review) are exempt from any delegation ban.
- **PR discipline:** Build a linear stack of draft PRs using the `jjstack` skill on `main@origin` (or on this plan's own
  open PRs when resuming), never on another plan's PRs. Use the bookmark
  `plan/returned-prompt-missing-file-row/<nn>-<short-name>`. Restructure any PR that needs fixing instead of stacking a
  correction on top. Never mark a PR ready and never merge. Follow `AGENTS.md`, "Conventional Commits", "Changelog
  fragments", and "Tests and validation" (plus `.agents/test-evidence.md` and `.agents/validation.md`). Never edit
  anything under `plans/`, `website/src/content/docs/` (except `custom-agent-contract.md`), or `scripts/docs-shots/`.
- **Decision logging:** Log every non-trivial design choice as `DECISION` in the working log with the alternatives
  considered.
- **Resource watchdog:** Right after the resume protocol and before any delegation or large build, arm the watchdog
  script `scripts/watchdog` next to the `scode-build-goal` skill's `SKILL.md` (with symlinks resolved via `realpath`),
  following `scode-build-goal`, "Resource watchdog". Status file:
  `farhelm-plan-returned-prompt-missing-file-row-watchdog.json` in the parent directory of the executing checkout (never
  inside the record directory). Watched paths: the executing checkout root, `$HOME`, `/tmp`, the status file's parent
  directory, your scratch directory, and any worktree/build directory on another filesystem. Interval: 60 seconds,
  default alert levels.

### Scope reassessment

Before implementing a substantial departure from the outline below (a new subsystem, persistent state, compatibility
layer, or duplicate of an existing mechanism), or after repeated corrective reviews of the same component, run a
fresh-context sub-agent at your own model and effort with this charter in full, supplying this file, the current diff,
what changed and why, and the simpler alternative ruled out:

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

### Review gate

Before finishing any PR, run one fresh-context reviewer on **Opus at high effort** (explicit demand; launch natively or
via `scode-harness-shellout`). Supply the checkout root, commit range, output findings path in your scratch directory,
this file's goal/decisions/outline, the full text of `.agents/test-authoring.md` whenever tests or fixtures changed, and
this charter in full:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Resolve all findings before moving on, then run the spec-compliance review per `plans/.agents/executing.md`, "Executing
one plan", steps 8 and 11.

### Unattended fallback

Nobody is watching this run. Never ask the maintainer anything in conversation: no question tool, no approval prompt, no
offer of more work, and no turn that ends waiting for a reply (`plans/AGENTS.md`, "Unattended means no questions").
Resolve routine implementation forks within the agreed scope yourself and log them as `DECISION`. If a decision only the
maintainer can make is needed (a material scope change, weakened guarantee, omitted behavior, or an unlisted rule change
that meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer"), push what is consistent and block per
`plans/.agents/executing.md`, "Executing one plan", step 10. Put things worth knowing and possible follow-ups in the
delivery report as statements.

## Goal

Move the lost-attachment re-attach reminder for returned prompts in the Farhelm interface onto its own dedicated
unclamped warning row directly below the main returned-prompt note (above the editor, and below any open question form
per `R-P2FZ3`), hide the `"Up recalls …"` / `(Up)` hint while an open question form replaces the editor (restoring it
automatically when the form closes or minimizes), keep short-window layouts reachable for permission requests, open
forms, voice dictation, and the editor, and verify that no remaining post-Restart returned-prompt note uses
present-tense closed-agent wording.

Original `TODO.md` entries merged into this plan with the maintainer's agreement on 2026-12-26 (verbatim):

> **Give the returned-prompt missing-file reminder its own row above the editor.** Whenever returned Antigravity prompts
> lost attachments, show the missing-file re-attach reminder on its own dedicated unclamped row above the editor
> (removing the file hint from the two-line main note) so it is never cut off on narrow panes, keeping the editor and
> permission controls reachable in short windows and accessible to screen readers. From plan
> `returned-prompt-count-first`.

> **Fix two returned-prompt note-lifetime quirks in the Antigravity prompt view.** Hide the "Up recalls …" hint while an
> open question form replaces the editor (restoring it when the editor returns), and phrase the failed/lost-session
> lost-prompt note in the past tense (such as "The agent couldn't take prompts…") while keeping it visible until the
> next send so it does not contradict a ready editor after Restart. Leave the rare multi-viewer retraction quirk alone.
> From plan `returned-prompt-count-first`.

### Acceptance criteria

- On an open surface, whenever any returned-prompt note reports lost attachments (whether the main note is two-line
  clamped or unclamped), the actionable re-attach reminder is rendered on its own dedicated unclamped `HostSentence`
  warning row (`MISSING_FILES_ROW_ID` / `MISSING_FILES_ID`) directly below `NOTE_ROW_ID` inside `prompt_warnings()`
  (above the editor, below any permission request or open question form per `R-P2FZ3`), and the re-attach clause is
  removed from the main note so narrow panes (`320 px`, `TextSize::MAX`) never clip it.
- The dedicated row is exposed to assistive technology via `HostSentence` (`Role::Label` and `aria_label`, `R-R6TZG`,
  `R-67S0N`, `R-BHA03`).
- On a closed surface (`self.closed().is_some()`), `MISSING_FILES_ROW_ID` is omitted and no note offers `Up` or
  re-attaching, while factual lost-file counts (especially for file-only prompts, `R-A70GF` / `R-F8PMQ`) remain
  accurately reported in the main note without offering `Up` or re-attaching.
- Whenever an open question form replaces the editor (`dock_open()`, both auto-opened unengaged and engaged), the
  `"Up recalls …"` / `(Up)` hint is omitted from the returned-prompt note, and reappears automatically when the form is
  minimized or settled.
- While an open question form is open (`dock_open()`), `MISSING_FILES_ROW_ID` remains visible below the form (directly
  under `NOTE_ROW_ID` in `prompt_warnings()`, preserving `R-P2FZ3`).
- Short-window layout budgets (`ASK_CONTROLS`, `fit_composer`, and `question_dock()`'s `DOCK_SHARE` budget) are audited
  and tested with real fonts (`with_real_text_system`, `R-VE9DD`) down to `720×560` (`320×420` / `320×460` / `720×480` /
  `320×560` panes) at `TextSize::MAX` — including permission requests + returned-prompt note + missing-file row +
  attachment refusal + upload strip + chips + slash menu + voice dictation status (hands-free and held), AND open
  question forms + returned-prompt note + missing-file row — keeping buttons, validation errors, editor, and part of the
  transcript above an open form reachable (`R-F20D9`, `R-YC4WY`).
- Because `keep-typed-messages.md` deletes `Unsent::Dropped` (`CLOSED_UNSENT_TEXT`), inspect the landed
  post-`keep-typed-messages` outbox note wording to confirm no surviving post-Restart note uses present-tense
  closed-agent phrasing that contradicts a ready editor (fix if any does; otherwise note confirmation in the report).
- `R-A70GF` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`), `R-F20D9` (`enforced_by` only), and
  `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` are updated together.
- Both covered `TODO.md` entries are removed in this PR.

## Decisions already made

### By the maintainer (2026-12-26)

- **Sequencing and merge:** Order `(after keep-typed-messages.md)` and merge both `returned-prompt-count-first` TODO
  entries into this single plan, treating the old `Unsent::Dropped` past-tense rewrite as superseded once
  `keep-typed-messages.md` deletes `Unsent::Dropped` (while still verifying no remaining post-Restart outbox note uses
  present-tense closed-agent phrasing).
- **Missing-file row scope:** Use the dedicated unclamped row for _every_ returned-prompt note with lost attachments on
  an open surface (while preserving factual lost-file counts on closed surfaces and for file-only prompts without
  offering `Up` or re-attaching).
- **Visibility while a question form is open:** Keep `MISSING_FILES_ROW_ID` visible **below** the open question form
  (with the other warnings, per `R-P2FZ3`), while hiding `"Up recalls …"` / `(Up)` during `dock_open()`.
- **Review gate:** Single fresh-context reviewer on Opus at high effort.
- **Release note:** `No release note needed.` (no highlight; leave a `kind: fixed` changelog fragment per `AGENTS.md`).

### Repository constraints

- `R-P2FZ3` (`CONTRACT/direct-agents.md`): Warning rows sit below the permission request or open question form and above
  the chips, prompt strip, and editor.
- `R-YC4WY` (`CONTRACT/direct-agents.md`) & `R-F20D9` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): Keep
  permission request, editor, and open-form buttons/errors/transcript strip reachable down to `720×560` at
  `TextSize::MAX`, including alongside voice dictation status.
- `R-67S0N`, `R-BHA03`, `R-R6TZG`: Render warnings with `HostSentence` (providing `Role::Label` and `aria_label`).
- `R-Q76YA`: Keep composer height budgets independent of live warnings so showing a warning never clamps a scrolled-up
  reader.
- `R-F8PMQ`: File-only prompts never enter `Up` history and never receive an `Up` hint.
- `R-SAMRN`, `R-A9CWW`, `R-VE9DD`: Static element IDs, `min_w_0` on flex children, real-font layout tests.

## Implementation outline

One PR on `main@origin` (once `keep-typed-messages.md` has landed):

1. **`plan/returned-prompt-missing-file-row/01-missing-file-row-and-dock-hint`** —
   `fix(gui): split returned-prompt file reminder row and hide Up during forms`
   - Read the landed post-`keep-typed-messages.md` outbox note code in `crates/gui/farhelm-gui/src/direct_agent/view.rs`
     (and `drafts.rs` if touched) first.
   - `crates/gui/farhelm-gui/src/direct_agent/view.rs`:
     - Update the returned-prompt note builder so it returns both the main note (`HostSentence` / text) and an optional
       concise missing-file re-attach reminder (e.g., `"Re-attach its 1 file."` / `"Re-attach 3 files."` — concise so it
       fits 1 compact 17 px line even at 320 px width, yet unclamped if wrapped) whenever the surface is open and
       returned prompts lost attachments.
     - Remove the re-attach clause from the main returned-prompt note on open surfaces; preserve factual lost-file
       counts (especially for file-only prompts, where `with_text == 0`) when the surface is closed without offering
       `Up` or re-attaching.
     - Pass `self.dock_open()` into the note builder so `"Up recalls …"` / `(Up)` is omitted whenever
       `closed || dock_open()` (restoring naturally when `dock.shrink()` or settlement triggers `cx.notify()`).
     - Render `MISSING_FILES_ROW_ID` / `MISSING_FILES_ID` as an unclamped `HostSentence` warning row directly under
       `NOTE_ROW_ID` in `prompt_warnings()` (leaving it visible below `question_dock` when `dock_open()`, omitted when
       `closed`).
     - Audit `ASK_CONTROLS`, `fit_composer`, and (in `crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs`)
       `question_dock()`'s `DOCK_SHARE` height cap against the real-font minimum-window tests (including voice dictation
       status — hands-free and held — and open question forms with returned-prompt + missing-file warnings). Keep any
       adjustments strictly inside those existing static budgets (never live warning-height measurement, per `R-Q76YA`),
       checking `420 - voice_room` against `ASK_CONTROLS` (`room_for_menu`) so neither `room_for_menu`, permission
       answers, editor lines, nor open-form buttons/errors/transcript strip break.
     - Verify no surviving post-Restart outbox/returned-prompt note uses present-tense closed-agent phrasing; fix any
       that does.
   - Specs and history:
     - Update `R-A70GF` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, summary, detail, and `enforced_by`,
       keeping summary concise within the file's existing `[[allowance]]`).
     - Update `R-F20D9` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) `enforced_by` only (no prose edit).
     - Add a dated entry to `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` recording the 2026-12-26
       maintainer decisions (`R-SMCM7`).
   - Tests in `crates/gui/farhelm-gui/src/direct_agent/tests.rs` and `tests/questions.rs` (using
     `with_real_text_system`, `R-VE9DD`):
     - Dedicated `MISSING_FILES_ROW_ID` / `MISSING_FILES_ID` renders unclamped and unclipped at `320 px`
       (`TextSize::MAX`) with a long quoted prompt and exposes its full text to screen readers (`Role::Label`,
       `aria_label`), for both quoted and non-quoted returned-prompt notes.
     - Closed surface omits `MISSING_FILES_ROW_ID`, offers neither `Up` nor re-attaching, and still counts lost files on
       file-only / mixed returned prompts.
     - Opening a question form (both auto-opened unengaged and engaged) hides `"Up recalls …"` / `(Up)` while keeping
       `MISSING_FILES_ROW_ID` visible below the form; minimizing, typing-to-dismiss, or settling the form restores the
       `Up` hint.
     - Short-window layout tests: (a) `320×420` (`720×560` window) at `TextSize::MAX` with permission request +
       returned-prompt note + missing-file row + attachment refusal + upload strip + chips + slash menu + voice
       dictation status (hands-free and held); (b) `720×480` and `320×560` at `TextSize::MAX` with an open question form
       - returned-prompt note + missing-file row + validation error keeping buttons, error line, warnings, and part of
         the transcript visible.
   - Remove both covered entries from `TODO.md` and add a `releasing/changelog.d/` fragment (`kind: fixed`).

## Done criterion

The PR exists and passes:

- `python3 scripts/record-test-run.py -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/direct_agent::/)'`
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`, `cargo fmt --all --check`,
  `python3 -B scripts/spec-for check`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/check-gui-lints.py`, `python -B scripts/check-test-sleeps.py`
- Opus high review gate, step-8/step-11 spec-compliance review, and step-11 user-facing text review (since
  returned-prompt and missing-file note copy changes), plus any latest `## Decisions` entry.

## Spec compliance

Planning routing commands:

- `python3 -B scripts/spec-for crates/gui/farhelm-gui/src/direct_agent/view.rs crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs`
- `python3 -B scripts/spec-for --part direct-agents`

Execution runs the spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and
`.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed under `### Must change` below, if
it meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block. Verified local text and spec
corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-P2FZ3` (`CONTRACT/direct-agents.md`): Warning rows (including `MISSING_FILES_ROW_ID`) sit below permission requests
  or open question forms and above chips, prompt strip, and editor.
- `R-YC4WY` (`CONTRACT/direct-agents.md`): Open question forms keep buttons, validation messages, and part of the
  transcript visible at `720×560` and `TextSize::MAX`, and consume `Up`/`Down` while open.
- `R-N40W8`, `R-ATSYP`, `R-Q52B9` (`CONTRACT/direct-agents.md`): Permission request details and options stay visible and
  answerable above the draft; prompt-view recall and composer contracts remain intact.
- `R-F20D9` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): Minimum-window (`720×560`, `TextSize::MAX`) layout
  fits permission requests, warnings, chips, uploads, voice dictation, prompt strip, slash menu, and open forms.
- `R-67S0N` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`), `R-BHA03`
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md`), `R-R6TZG` (`CONTRACT/keyboard-focus.md`): Host-sentence
  rendering and screen-reader visibility.
- `R-1S9PD`, `R-F8PMQ`, `R-CZFGC`, `R-Q76YA`, `R-51AQN`, `R-DBDAA` (`crates/gui/farhelm-gui/src/direct_agent/`).
- `R-SAMRN`, `R-A9CWW`, `R-VE9DD` (`crates/gui/farhelm-gui/INTERNALS.md`), `R-48XTJ` (`INTERNALS.md`).

### Must change

- **`R-A70GF`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, summary + detail + `enforced_by`; **forks
  confirmed with the maintainer on 2026-12-26**):
  - **Current (post-`keep-typed-messages.md`):** One note names the first returned prompt and counts the others and the
    files to add again; quotes give any count of others first and, while closed, offer neither `Up` nor re-attaching;
    file-only prompts still count their files without offering `Up`.
  - **Planned:** Update summary and detail concisely to state that on an open surface every returned-prompt note with
    lost attachments shows its re-attach reminder on a separate unclamped row directly below the main note (keeping it
    visible below an open question form, per `R-P2FZ3`), that closed surfaces omit the row and offer neither `Up` nor
    re-attaching while preserving factual lost-file counts (especially for file-only prompts), and that no note offers
    `Up` while an open question form replaces the editor (`R-YC4WY`), restoring the `Up` hint when the form closes or
    minimizes.
  - **History (`spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`):** Add a dated entry citing `R-A70GF`
    recording the 2026-12-26 maintainer decisions (`R-SMCM7`).
- **`R-F20D9`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`): `enforced_by` update only (no prose edit;
  routine).

### Planning checklist of concerns

- `R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`: All No.
- Path-independent concerns: All No (pure desktop GUI layout and note presentation).

## Release note

No release note needed.
