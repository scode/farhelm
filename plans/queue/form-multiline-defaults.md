# Allow ordinary line breaks in multi-line suggested defaults for Antigravity question forms

NOTE: This is a plan for an unattended run, not a spec. The module spec tree (`AGENTS.md`, "Farhelm agent instructions")
stays authoritative over anything this file says, except where this file carries a spec edit as an explicit step.

You are the executing agent. This file is your goal, and you have no other context from its planning.

## Checkout and resume protocol

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace
containing your working directory. Confirm first that one of that checkout's remotes points at `scode/farhelm` (SSH and
HTTPS URLs both match, with or without `.git`). If none does, stop before the resume protocol, write nothing (no log
either), and say that the goal must be started from a checkout of `scode/farhelm`. Every project path in this file is
relative to the root of the checkout the executing session runs in.

Follow `plans/.agents/executing.md`, "Executing one plan". Once you hold the plan's claim, run
`cargo xtask records path plan/form-multiline-defaults`; `log.md` in that directory is this plan's working log
(`plans/.agents/outside-files.md`, "Files outside the repository"). Invoke the `agent-resumeable` skill with that
`log.md` path. If `log.md` already exists, read all of it and resume where the previous session left off, cross-checking
against VCS state and any open `plan/form-multiline-defaults/*` PRs rather than starting over. If it does not exist,
this is a fresh start.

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
  `plan/form-multiline-defaults/<nn>-<short-name>`. Restructure any PR that needs fixing instead of stacking a
  correction on top. Never mark a PR ready and never merge. Follow `AGENTS.md`, "Conventional Commits", "Changelog
  fragments", and "Tests and validation" (plus `.agents/test-evidence.md` and `.agents/validation.md`). Never edit
  anything under `plans/`, `website/src/content/docs/` (except `custom-agent-contract.md`), or `scripts/docs-shots/`.
- **Decision logging:** Log every non-trivial design choice as `DECISION` in the working log with the alternatives
  considered.
- **Resource watchdog:** Right after the resume protocol and before any delegation or large build, arm the watchdog
  script `scripts/watchdog` next to the `scode-build-goal` skill's `SKILL.md` (with symlinks resolved via `realpath`),
  following `scode-build-goal`, "Resource watchdog" (including its throwaway verification, acting on alerts, and
  shutdown at close). Status file: `farhelm-plan-form-multiline-defaults-watchdog.json` in the parent directory of the
  executing checkout (never inside the record directory). Watched paths: the executing checkout root, `$HOME`, `/tmp`,
  the status file's parent directory, your scratch directory, and any worktree/build directory on another filesystem.
  Interval: 60 seconds, default alert levels.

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

Allow ordinary line breaks in suggested default answers for multi-line plain-text fields (`format: None`) in Antigravity
question forms, across both incoming `elicitation/create` requests and admitted/restored checkpoints, while keeping
tabs, standalone carriage returns, line/paragraph separators, bidi/invisible controls, and line breaks on single-line
formatted fields (`date`, `date-time`, `email`, `uri`) rejected everywhere.

Original `TODO.md` entry (verbatim):

> **Allow ordinary line breaks in multi-line suggested defaults for Antigravity question forms.** In
> `crates/farhelm-supervisor/src/direct_agent/acp/elicitation.rs` (`read_text` and `questions_inconsistent`), allow
> ordinary line breaks in suggested default answers for multi-line plain-text fields (`format: None`), while keeping
> tabs, standalone carriage returns, and other invisible characters rejected everywhere and line breaks rejected on
> single-line formatted fields (dates, emails, URIs). Cover incoming forms, restored checkpoints, tests, and the
> supervisor contract. From plan `direct-agent-antigravity-questions`.

Note on symbol name: the checkpoint and live-admission validator in
`crates/farhelm-supervisor/src/direct_agent/acp/elicitation.rs` is `questions_fit` (not `questions_inconsistent`, which
only checks `forms_offered`, `open_turn`, and IDs).

### Acceptance criteria

- Incoming `elicitation/create` plain-text fields (`format: None`) accept suggested defaults containing `\n` (including
  blank lines such as `"Subject\n\nBody"`).
- Incoming `elicitation/create` plain-text fields (`format: None`) normalize `\r\n` line breaks to `\n` before checking
  for lone `\r` / unsafe characters and before `QuestionField::check` (`minLength`/`maxLength`) and storage, so raw
  `\r\n` never enters checkpoints or the GUI editor buffer.
- Tabs (`\t`), standalone `\r`, U+2028, U+2029, bidirectional controls, and all other `is_presentation_unsafe`
  characters remain rejected on incoming forms and restored checkpoints.
- Single-line formatted text fields (`date`, `date-time`, `email`, `uri`, i.e., `format: Some(_)`) reject `\n`, `\r\n`,
  and lone `\r` on both incoming forms (`read_text`) and restored checkpoints (`questions_fit`).
- Restored checkpoints (`questions_fit`) accept `\n` in `WaitFieldKind::Text { format: None, default: Some(_) }` and
  refuse any `\r` (including `\r\n`), `\t`, U+2028/U+2029, other unsafe characters, and `\n` on formatted fields.
- `farhelm_proto::text::is_presentation_unsafe` stays unchanged for all other callers.
- The GUI opens a clean multi-line plain-text default (with blank lines, no hidden characters) in `question_dock` with
  no hidden-character warning banner and submits it verbatim.
- `R-FW5K0` in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` and
  `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md` match the approved wording below.
- The covered `TODO.md` entry is removed in this PR.

## Decisions already made

### By the maintainer (2026-12-26)

- **CRLF handling and `R-FW5K0` rule text (approved Option A verbatim):** Normalize incoming `\r\n` line breaks to `\n`
  in unformatted plain-text defaults (`format: None`) before `minLength`/`maxLength` checks and storage; keep tabs,
  standalone carriage returns, U+2028/U+2029, other control/invisible characters, and line breaks in formatted fields
  rejected; refuse any `\r` in restored checkpoints. Exact approved `R-FW5K0` detail text is recorded under
  `## Spec compliance`.
- **Review gate:** Single fresh-context reviewer on Opus at high effort.
- **Release note:** `No release note needed.` (no highlight; leave a `kind: fixed` changelog fragment per `AGENTS.md`).

### Repository constraints

- `R-AE47K`, `R-HADPJ`, `R-FTVTY`: Existing checkpoint formats stay frozen with no format bump or golden regeneration;
  restored checkpoints remain treated as untrusted input.
- `R-07RYQ`, `R-BN9KY`, `R-99X1Y`: Keep `farhelm_proto::text::is_presentation_unsafe` untouched; never let raw `\r` into
  GPUI Kit's `TextareaState` (where `set_value` preserves `\r` invisibly while `layout_lines` / `spelled_out_lines`
  strips `\r\n`).
- `R-77XBE`, `R-7KWMV`, `R-BHMV9`: No wire type or protocol version change (`farhelm-proto` and GUI already support `\n`
  in `format: None` text defaults).
- `R-SMCM7`, `R-F64VS`: Record the maintainer's 2026-12-26 confirmation in
  `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`.

### Planner choices

- Keep the `\n` exception in a private helper in `crates/farhelm-supervisor/src/direct_agent/acp/elicitation.rs` shared
  by `read_text` and `questions_fit`, rather than modifying shared `farhelm_proto::text::is_presentation_unsafe` (whose
  other callers require single-line safety).

## Implementation outline

One PR on `main@origin`:

1. **`plan/form-multiline-defaults/01-multiline-form-defaults`** —
   `fix(supervisor): allow line breaks in multi-line question form defaults`
   - `crates/farhelm-supervisor/src/direct_agent/acp/elicitation.rs`:
     - Add a private character-check helper (e.g., `has_unsafe_default_char(text: &str, allow_newline: bool) -> bool`)
       that rejects any `ch` where `is_presentation_unsafe(ch) && !(allow_newline && ch == '\n')`.
     - In `read_text`: when `format.is_none()` and `default` is `Some(text)`, normalize `"\r\n"` to `"\n"` first, then
       check `has_unsafe_default_char(&text, true)` (which still rejects lone `\r`, `\t`, U+2028/U+2029, bidi/invisible
       controls); when `format.is_some()`, do not normalize and check `has_unsafe_default_char(&text, false)`. Pass the
       normalized default into `WaitFieldKind::Text` so `QuestionField::check` validates `minLength`/`maxLength` on the
       normalized string.
     - In `questions_fit`: match `WaitFieldKind::Text { format, default: Some(default), .. }` (binding `format` instead
       of `..`), and reject whenever `has_unsafe_default_char(default, format.is_none())` is true (never accepting any
       `\r` on restore).
     - Update the local comment above the check in `read_text` (and document `questions_fit`) with the local rationale
       and `(R-FW5K0, R-YC4WY)` citation without restating GUI contracts.
   - `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`: update `R-FW5K0` detail verbatim to the approved text in
     `## Spec compliance` (keep summary unchanged; update `enforced_by` if new test function names are added).
   - `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`: add a dated entry recording the 2026-12-26
     maintainer confirmation of `R-FW5K0` (`R-SMCM7`).
   - Tests:
     - `crates/farhelm-supervisor/src/direct_agent/acp/tests/questions.rs`: extend
       `a_form_farhelm_cannot_show_as_meant_is_declined` (or add focused siblings) covering plain-text `\n` including
       blank lines, `\r\n` normalization to `\n`, `minLength`/`maxLength` evaluated on normalized text, and rejection of
       `\t`, lone `\r`, `\r\r\n`, U+2028/U+2029, and `\n` / `\r\n` on `date`, `date-time`, `email`, `uri`; extend
       `a_restored_driver_answers_the_form_the_saved_one_held` to round-trip a multi-line plain-text default through
       checkpoint save/restore and submission.
     - `crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs`: add restore tests proving a plain-text `\n`
       default restores cleanly while tampered checkpoints with `\t`, `\r`, `\r\n`, `\u{202e}`, or `\n` on a formatted
       field are refused with `"a pending question whose default holds hidden characters"`.
     - `crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs`: add a test opening a clean multi-line plain-text
       default (with a blank line, no hidden chars) in `question_dock`, asserting no hidden-character warning banner,
       and submitting it verbatim.
   - Remove the covered entry from `TODO.md` and add a `releasing/changelog.d/` fragment (`kind: fixed`).

## Done criterion

The single PR exists, passes its narrow supervisor and GUI unit tests, clippy, `scripts/spec-for check`,
`releasing/check-changelog.py format`, `scripts/check-test-sleeps.py`, its Opus high review gate, the step-8/step-11
spec-compliance review, and (if any user-facing wording changed; none is planned) the user-facing text review, and
satisfies any latest `## Decisions` entry. Delivering the report is the executor's closing step.

## Spec compliance

Planning routing commands:

- `python3 -B scripts/spec-for crates/farhelm-supervisor/src/direct_agent/acp/elicitation.rs crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs`
- `python3 -B scripts/spec-for --part direct-agents`

Execution runs the spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and
`.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed under `### Must change` below, if
it meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block. Verified local text and spec
corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-AE47K` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`): Keep existing format 1–9 checkpoints readable
  with no format bump or golden regeneration.
- `R-HADPJ` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`): Keep restored checkpoints validated as untrusted
  input in `questions_fit`, refusing tabs, any `\r` (including `\r\n`), U+2028/U+2029, bidi/invisible controls, and `\n`
  on formatted fields without panicking.
- `R-FTVTY` (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`): Frozen driver checkpoint types stay unchanged.
- `R-07RYQ` (`CONTRACT/security.md`) & `R-99X1Y` (`crates/gui/farhelm-gui/src/components/INTERNALS.md`): Keep
  `farhelm_proto::text::is_presentation_unsafe` unchanged; never pass raw `\r` into `TextareaState`; keep variation
  selectors and other `R-07RYQ` characters shown spelled out above the text box.
- `R-TVR0D`, `R-YC4WY` (`CONTRACT/direct-agents.md`): Multi-line plain-text defaults open cleanly in the multi-line box
  without a false hidden-character banner while rendering safely in review and transcript rows.
- `R-77XBE`, `R-7KWMV`, `R-BHMV9`, `R-Y8JWQ` (`crates/farhelm-proto/CONTRACT.md`,
  `crates/farhelm-proto/src/direct_agent/CONTRACT.md`, `INTERNALS.md`): Wire types, bounds, and protocol version remain
  unchanged.
- `R-BN9KY`, `R-569FE` (`CONTRACT/global.md`): Untrusted agent defaults stay validated at the supervisor boundary.
- `R-SMCM7`, `R-F64VS` (`INTERNALS.md`): Record the 2026-12-26 maintainer confirmation in
  `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`.
- `R-48XTJ` (`INTERNALS.md`): Keep the change inside the ACP elicitation adapter with no per-harness branch in shared
  code.

### Must change

- **`R-FW5K0`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, detail only; **confirmed verbatim with the
  maintainer on 2026-12-26**):
  - **Current text (detail):**
    > So do limits nothing can meet, a choice listed twice, a field or choice with no name to show, a default the
    > field's own rules refuse, and a text default with control, direction-changing or invisible formatting characters,
    > which the user would send without having seen them. The further characters that R-07RYQ spells out, variation
    > selectors among them, don't make a form unsupported: the app shows such a default spelled out above its text box
    > (R-YC4WY).
  - **Planned new text (detail):**
    > So do limits nothing can meet, a choice listed twice, a field or choice with no name to show, a default the
    > field's own rules refuse, and a text default with control, direction-changing or invisible formatting characters,
    > which the user would send without having seen them—except ordinary line breaks in an unformatted free-text field,
    > which its multi-line box shows as line breaks. Incoming `\r\n` line breaks in an unformatted default are
    > normalized to `\n` before length limits are checked; tabs, standalone carriage returns, line and paragraph
    > separators (U+2028, U+2029), all other control or invisible characters, and line breaks in a formatted field
    > (`date`, `date-time`, `email`, `uri`) still decline the form, and restored checkpoints refuse any `\r`. The
    > further characters that R-07RYQ spells out, variation selectors among them, don't make a form unsupported: the app
    > shows such a default spelled out above its text box (R-YC4WY).
  - **History (`spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`):** Add a dated entry recording this
    maintainer-confirmed update to `R-FW5K0` (`R-SMCM7`).

### Planning checklist of concerns

- `R-3BX7G` (helm–supervisor wire): No.
- `R-6D400` (running hosts / checkpoints across builds): Yes — opened
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-AE47K`, `R-HADPJ`, `R-FW5K0`) and
  `CONTRACT/durability-and-upgrades.md`. Relaxing `questions_fit` for `\n` on `format: None` is strictly
  backwards-compatible for older checkpoints and needs no format bump.
- `R-RDJKN` (release site / feedback): No.
- `R-ZM4W8` (restart / stored format): Yes — same checkpoint restore check (`questions_fit`), opened
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` and `CONTRACT/durability-and-upgrades.md`.
- `R-QMPWJ` (older farhelm session / resumed conversation): No.
- `R-C5698` (installer / updater): No.
- Path-independent concerns: Wire/protocol/format compatibility: No format bump; Restart survival: Checked
  (`questions_fit` accepts `\n` on `format: None`, refuses `\r`); Installer/updater/release site: No; CLI/terminal: No;
  Outbound/credentials/trust/destructive: Checked (`R-FW5K0` trust boundary confirmed with maintainer on 2026-12-26;
  `R-07RYQ` preserved); Per-harness/per-provider outside maps: No.

## Release note

No release note needed.
