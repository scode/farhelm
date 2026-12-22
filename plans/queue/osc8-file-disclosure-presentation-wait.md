# Require Presented Frame for OSC 8 and File Disclosures

Remove the tunnel_hint-only opt-out from disclosure::witnessed so OSC 8 hyperlink and file disclosures also wait for a
presented frame, and update R-7RPY1, R-M5XPE, R-SZ05K, R-PZMVY, and R-E8249.

## Goal

Execute the recorded triage outcome `## trailing-osc8-and-file-disclosure-skip-presentation-wait.md` (`fix spec+code`)
in `TRIAGE_OUTCOMES.md` following `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": build
one reviewable commit, bookmark `plan/osc8-file-disclosure-presentation-wait/01-osc8-file-presentation-wait`, and draft
PR on `scode/farhelm`.

`disclosure::witnessed` (`crates/gui/farhelm-gui/src/terminal/disclosure.rs`) and `files::panel`
(`crates/gui/farhelm-gui/src/terminal/files.rs`) gate `awaiting_presentation` behind `tunnel_hint == true`, letting
unpresented dirty draws admit clicks on spoofed OSC 8 hyperlinks (including on Linux) and file disclosures (including
Cmd/Ctrl-click download-and-open). Remove `tunnel_hint: bool` so every link and file disclosure waits for a presented
frame (keeping unpresented-but-fitting file clicks silent per `R-M5XPE` while clipped/covered ones still refuse with an
explanation per `R-FAJVX`), and update `R-7RPY1`, `R-M5XPE`, `R-SZ05K`, `R-PZMVY`, and `R-E8249`.

### Acceptance criteria

- Remove the `tunnel_hint: bool` parameter/branch from `disclosure::witnessed`, `DisclosureView::panel`, and
  `files::panel` so OSC 8 hyperlinks, tunnel hints, and file disclosures all wait for `prompt::when_shown` presentation
  before admitting clicks.
- Keep unpresented-but-fitting-uncovered file-link clicks silent per `R-M5XPE` (do NOT route them into
  `FileLinks::clicked`'s "Enlarge the window" refusal, which belongs only to clipped/covered disclosures per `R-FAJVX`),
  while keeping refusal explanations on unpresented OSC 8 / tunnel-hint clicks per `R-7RPY1`.
- Update `R-7RPY1` (`CONTRACT/terminal-links.md`), `R-M5XPE` (`CONTRACT/file-links.md`), `R-SZ05K`
  (`crates/gui/farhelm-gui/src/terminal/CONTRACT.md`), and `R-PZMVY` / `R-E8249`
  (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`) plus `spec-lore/HISTORY.md` and
  `spec-lore/crates/gui/farhelm-gui/src/terminal/HISTORY.md` (`R-SMCM7`), and remove stale tunnel-hint-only /
  painted-only comments in `disclosure.rs` and `files.rs`.
- Add deterministic GPUI regression tests in `terminal/attached/tests.rs`, `terminal/files/tests.rs`, and
  `direct_agent/tests.rs` confirming unpresented OSC 8 disclosures (including Linux) refuse clicks and unpresented
  fitting file disclosures stay silent until presented.
- Remove `review_feedback_queue/trailing-osc8-and-file-disclosure-skip-presentation-wait.md` and its entry in
  `review_feedback_queue/INDEX.md` in the same PR.
- Move the `## trailing-osc8-and-file-disclosure-skip-presentation-wait.md` entry from `TRIAGE_OUTCOMES.md` to the end
  of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final `Execution:` field recording the commit/bookmark and PR URL in the same
  PR (`review_feedback_queue/AGENTS.md`, "Lifecycle").
- Leave a changelog fragment under `releasing/changelog.d/` when required by `AGENTS.md`, "Changelog fragments"
  (describing what the PR built, and noting any departure from `## Release note` in its context paragraphs per
  `plans/.agents/executing.md`, "Executing one plan", step 8).
- Never edit `plans/`, user-facing docs under `website/src/content/docs/` (except `custom-agent-contract.md` when
  applicable, which is not touched here), or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit
  docs pages").

## Decisions already made

### Maintainer request and recorded decisions

- Triage outcome `trailing-osc8-and-file-disclosure-skip-presentation-wait.md` (Q2, `fix spec+code`).
- **Planning-page batch decisions (2026-12-22):** Schedule as its own single-outcome plan in `[pending]` state; run in
  no-workhorse mode; require a single fresh-context **opus high** per-PR review gate with the general charter below.

### Binding repository constraints

- `CONTRACT/file-links.md` (`R-M5XPE`, `R-FAJVX`), `CONTRACT/terminal-links.md` (`R-7RPY1`),
  `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (`R-TS3VJ`), `CONTRACT/helm-connection.md` (`R-G9KB0`, `R-YT23K`).
- `crates/gui/farhelm-gui/src/terminal/INTERNALS.md` (`R-HS80C`): files over the 100 MB limit stay silent on click.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "Code rules".
- Follow `plans/AGENTS.md`, `plans/.agents/executing.md`, and `plans/.agents/outside-files.md`.

### Planner-proposed implementation choices

- Ordered BEFORE `tunnel-hint-covered-presentation-wait.md` (per planning review) so `tunnel_hint: bool` is removed once
  cleanly before adding visible/uncovered presentation re-arming with zero throwaway branches.

## Implementation outline

Remove `tunnel_hint: bool` from `disclosure::witnessed`, `DisclosureView::panel`, and `files::panel`, distinguish
unpresented-but-fitting file panels from clipped/covered ones so `R-M5XPE` and `R-FAJVX` both hold, update `R-7RPY1`,
`R-M5XPE`, `R-SZ05K`, `R-PZMVY`, `R-E8249` and `HISTORY.md`, and add GPUI tests.

### Planned paths

- `crates/gui/farhelm-gui/src/terminal/disclosure.rs`
- `crates/gui/farhelm-gui/src/terminal/files.rs`
- `crates/gui/farhelm-gui/src/terminal/attached.rs`
- `crates/gui/farhelm-gui/src/direct_agent/links.rs`
- `crates/gui/farhelm-gui/src/terminal/attached/tests.rs`
- `crates/gui/farhelm-gui/src/terminal/files/tests.rs`
- `crates/gui/farhelm-gui/src/direct_agent/tests.rs`
- `CONTRACT/file-links.md`
- `CONTRACT/terminal-links.md`
- `crates/gui/farhelm-gui/src/terminal/CONTRACT.md`
- `crates/gui/farhelm-gui/src/terminal/INTERNALS.md`
- `spec-lore/HISTORY.md`
- `spec-lore/crates/gui/farhelm-gui/src/terminal/HISTORY.md`

### Planned PR

1. **`plan/osc8-file-disclosure-presentation-wait/01-osc8-file-presentation-wait`** — implements
   `## trailing-osc8-and-file-disclosure-skip-presentation-wait.md` (`fix spec+code`), including any listed
   spec/manifest/history updates, regression tests, queue removal, `TRIAGE_OUTCOMES.md` graduation to
   `TRIAGE_OUTCOMES_ARCHIVE.md`, and changelog fragment (if required).

### Validation

- Run targeted GPUI tests in `terminal::{attached,disclosure,files}::tests` and `direct_agent::tests` via
  `python3 scripts/record-test-run.py`.
- Run `python -B scripts/check-test-sleeps.py` and `python3 -B scripts/spec-for check`.

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, adding a new parser, persistence layer,
recovery protocol, compatibility layer, duplicated mechanism, or unplanned generalization), run a fresh-context review
at the executing session's own model and effort with this exact charter:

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

Supply the original triage outcome, settled decisions, this outline, the current diff, and the proposed departure (what
changed, why it is necessary, and what simpler alternative was ruled out). Resolve routine forks within agreed scope
after reassessment and log them as `DECISION`; block under Unattended fallback if the departure expands scope, weakens a
guarantee, or omits required behavior. Also reassess necessity before launching a repeated corrective review of the same
component. If delegating a bounded unit to a same-model sub-agent and it discovers an unplanned mechanism, it must stop
that part and report back honestly rather than inventing unapproved machinery.

## Execution protocol

### Checkout check

This goal runs inside a checkout of `scode/farhelm` (the checkout the executing session runs in). Confirm first that the
nearest Git worktree or jj workspace containing the working directory has a remote pointing at `scode/farhelm`
(comparing host, owner, and name; never fall back to an enclosing checkout). If it does not, stop immediately before the
resume protocol, write nothing (not even a log), and report the mismatch. Every repository file path in this goal is
relative to that checkout's root.

### Resume protocol

Immediately after the checkout check, resolve the plan's working log directory with
`cargo xtask records path plan/osc8-file-disclosure-presentation-wait` (`plans/.agents/outside-files.md`, "Files outside
the repository") and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists or
open `plan/osc8-file-disclosure-presentation-wait/*` PRs exist on GitHub, read the entire log and open PRs and run step
7 of `plans/.agents/executing.md`, "Executing one plan" (including its mandatory resume-check sub-agent) before changing
anything; otherwise start fresh.

### Execution mode

Run in **no-workhorse mode**:

- Never send any unit of the executing agent's own decomposition to a weaker model or lower effort than the executing
  session's own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when the run starts, this goal file is the maintainer's explicit instruction to stop it.
- Same-model sub-agents at the executing session's own model and effort are allowed at the executor's judgment (using
  separate worktrees or jj workspaces if concurrent writers would otherwise conflict); the executing session owns the
  `jjstack` stack and PR.
- The sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires" — the resume check, the spec-compliance
  review (at the executing session's model), cold reads of Blocked questions and reports, and (when user-visible in-app
  text changes) the step-11 holistic user-facing text review (`gemini-4-neon` at `high` effort via Antigravity) — are
  mandatory and exempt from any delegation restriction, and are never routed through galaxy-brain.

### Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` skill's Deno resource watchdog
(`scripts/watchdog` next to the `scode-build-goal` skill, resolved with `realpath` at run time). Put its status file at
`farhelm-plan-osc8-file-disclosure-presentation-wait-watchdog.json` in the parent directory of the executing checkout
(derived per `scode-build-goal`, "Placing the files" — never inside the `plan/osc8-file-disclosure-presentation-wait`
record directory). Watch the executing checkout root, the home directory, `/tmp`, the parent directory holding the
status file, the executing session's scratch directory, and any worktree or build directory created on another
filesystem, at a 60-second interval with default alert thresholds. Verify delivery on throwaway scratch files first; use
Claude Code's Monitor pair, Codex's `skillette-codex-wake-on-exit` pair, or the documented fallback when neither is
available; run `watchdog check` before launches and at boundaries; act on `ALERT`/`WORSE`/`STALE`/`ERROR` as
`scode-build-goal` requires; and stop owned monitors when closing the plan.

### PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, 9, and 11). Base the PR
on `main@origin` (or on the plan's own open PR when resuming; never another plan's PRs; do not rebase onto `main@origin`
mid-run or before delivery). Use bookmark `plan/osc8-file-disclosure-presentation-wait/01-osc8-file-presentation-wait`.
Keep the PR a draft — never mark it ready and never merge. Restructure/amend the PR in place rather than stacking fixup
commits on top. Before every push of a bookmark, confirm `queue status` still shows your claim id and push
`plan/osc8-file-disclosure-presentation-wait` and `executor` records first (`plans/.agents/outside-files.md`, "When
records are pushed").

### Review gate

Before finishing the PR (and before launching the step-8/step-11 spec-compliance review so code-review fixes do not
invalidate it), delegate a fresh-context review of the PR to a single agent on **opus high** (launched natively when
available or via `$scode-harness-shellout`, never hardcoding a shell command here) using this exact charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file in the executor's
> scratch directory, most severe first, with the file, the quoted code, what is wrong, and the smallest fix; edit
> nothing and touch no VCS state.

Supply the full charter, the executing checkout root, the commit range or bookmark, and the scratch file path for
findings (plus the full text of `.agents/test-authoring.md` verbatim whenever the PR changes tests or fixtures, per
`AGENTS.md`, "Tests and validation"); address every valid finding before proceeding.

### Decision logging

Record consequential implementation choices in `plan/osc8-file-disclosure-presentation-wait`'s `log.md` with a scannable
`DECISION` label and the alternatives considered.

### Unattended fallback

This plan runs unattended (`plans/AGENTS.md`, "Unattended means no questions"): never ask the maintainer anything in
conversation — no question tool, no approval prompt, no optional follow-up offer, and no turn waiting for a reply.
Resolve routine implementation forks within agreed scope and log them as `DECISION`. If a decision only the maintainer
can make arises — a material scope expansion, weakened guarantee, omitted required behavior, exceeded size gate, or
unapproved maintainer-gated rule change (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") — push
consistent work, write the Blocked question per `plans/.agents/maintainer-writing.md`, have a fresh-context sub-agent
cold-read it, push records, run `queue block`, and close (`plans/.agents/executing.md`, step 10). Put things the
maintainer should know and non-blocking follow-ups into the delivery report as statements.

### Done criterion

The goal is achieved when draft PR `plan/osc8-file-disclosure-presentation-wait/01-osc8-file-presentation-wait` exists
on GitHub, satisfies all acceptance criteria and the latest `## Decisions` entry (if any), passes its **opus high**
review gate, passes its combined step-8/step-11 spec-compliance review (and step-11 user-facing text review if
user-visible text changed), and passes targeted validation. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, step 11), not part of the goal.

## Spec compliance

**Planned routing command:**

```sh
python3 -B scripts/spec-for crates/gui/farhelm-gui/src/terminal/disclosure.rs crates/gui/farhelm-gui/src/terminal/files.rs crates/gui/farhelm-gui/src/terminal/attached.rs crates/gui/farhelm-gui/src/direct_agent/links.rs CONTRACT/file-links.md CONTRACT/terminal-links.md crates/gui/farhelm-gui/src/terminal/CONTRACT.md crates/gui/farhelm-gui/src/terminal/INTERNALS.md
```

### Must honor

- `R-FAJVX` (`CONTRACT/file-links.md`) & `R-8CCXS`, `R-HS80C` (`terminal/CONTRACT.md`, `terminal/INTERNALS.md`):
  Clipped/covered downloadable file disclosures still refuse with an explanation; files over 100 MB stay silent;
  unpresented-but-fitting file clicks stay silent per `R-M5XPE`.
- `R-TS3VJ` (`prompt/CONTRACT.md`) & `R-G9KB0`, `R-YT23K` (`CONTRACT/helm-connection.md`): Disclosures admit clicks only
  once presented.
- `R-6NG78`, `R-EDXZZ`, `R-XH6XQ`, `R-TYWK4`, `R-6WGM2` (`CONTRACT/file-links.md`): File transfer/open/copy safeguards
  stay intact.
- `R-KJ5VF` (`CONTRACT/global.md`): Terminal and direct-agent disclosures behave uniformly.

### Must change

**`R-7RPY1`** (`CONTRACT/terminal-links.md`) — _follows directly from maintainer Q2 decision (scoped to first-paint
presentation wait; clipped/covered re-arming lands in `tunnel-hint-covered-presentation-wait.md`)_:

- **Current summary:**
  `The hover discloses the target only while fully visible and uncovered; a click (or a Cmd-click tunnel open) without that is refused with an explanation.`
- **Proposed summary:**
  `The hover discloses the target only once presented on screen, while fully visible and uncovered; a click (or a Cmd-click tunnel open) without that is refused with an explanation.`
- **Proposed detail:** State that an unpresented dirty draw does not count: the disclosure must have been presented on
  screen as well as fully visible inside the window and uncovered at press.

**`R-M5XPE`** (`CONTRACT/file-links.md`) — _follows directly from maintainer Q2 decision (scoped to first-paint
presentation wait; clipped/covered re-arming lands in `tunnel-hint-covered-presentation-wait.md`)_:

- **Current summary:**
  `A file transfer needs a press while the disclosure is painted and fully visible and a release on the same unchanged link; a redraw that changes the link text, or a cover observed at press or release, blocks it (details in detail).`
- **Proposed summary:**
  `A file transfer needs a press while the disclosure has been presented on screen and is fully visible and uncovered, and a release on the same unchanged link; a redraw that changes the link text, or a cover observed at press or release, blocks it (details in detail).`
- **Proposed detail:**
  `A click before the disclosure is presented does nothing (unless the painted disclosure was clipped or covered, R-FAJVX). To transfer or open the file, the user presses while that hover's disclosure has been presented on screen and is fully visible, then releases on the same link before the disclosure is replaced. ...`

**`R-SZ05K`** (`crates/gui/farhelm-gui/src/terminal/CONTRACT.md`) — _follows directly from maintainer Q2 decision (also
fixes pre-existing under-specified summary)_:

- **Current summary:** `Refuse and explain Mac loopback clicks on unknown or changed destinations (detail).`
- **Proposed summary:**
  `On macOS, tunnelable loopback links Farhelm handles (R-VSRPH) require known session locality unchanged from mouse down through release and, in remote sessions, a presented, fully visible, uncovered remote-host display; a click without that is refused with an explanation (scope in detail).`
- **Proposed detail:** State that for a remote session the display must already have been presented on screen and be
  fully visible and uncovered showing the host and port (`R-EAST9`, `R-E8249`).

**`R-PZMVY`** (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`) — _follows directly from maintainer Q2 decision_:

- **Current summary:**
  `A file click needs a painted display at press and the same display and ready check at release, with the link found again from the live text; a new check never inherits an earlier press.`
- **Proposed summary:**
  `A file click needs a presented, fully visible display at press and the same display and ready check at release, with the link found again from the live text; a new check never inherits an earlier press.`
  (With matching detail update referencing `R-E8249` and `prompt::when_shown`.)

**`R-E8249`** (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`) — _follows directly from maintainer Q2 decision_:

- **Current summary:**
  `When a clickable link has a display, a click is refused before any open or transfer if the display lies outside the content area or another Farhelm surface (a surface that blocks the pointer, or the sequence pill, the launch pill or a tooltip, R-PKRA3) covers any part of it.`
- **Proposed summary:**
  `When a clickable link has a display (OSC 8 hyperlink, remote loopback disclosure, or file disclosure), a click is blocked before any open or transfer unless the display has been presented on screen (R-TS3VJ), lies inside the content area, and no other Farhelm surface (a surface that blocks the pointer, or the sequence pill, the launch pill or a tooltip, R-PKRA3) covers any part of it.`
  (With matching detail update citing `prompt::when_shown` and `R-TS3VJ`, noting that unpresented-but-fitting-uncovered
  file clicks stay silent per `R-M5XPE` while clipped/covered file clicks per `R-FAJVX` and unpresented/clipped/covered
  web link clicks per `R-7RPY1` refuse with an explanation.)

### Concern answers

- Root triggers (`R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`): all **No**.
- Path-independent checklist: trust/destructive action **Yes** (tightens OSC 8 and cross-host file disclosure click
  authorization; opened `CONTRACT/file-links.md`, `CONTRACT/terminal-links.md`, `CONTRACT/helm-connection.md`,
  `crates/gui/farhelm-gui/src/terminal/INTERNALS.md`); all others **No**.

### Execution-time review

Run the spec-compliance review per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 (because this is a
one-PR plan, a single fresh-context spec-compliance review commissioned for both step 8 and step 11 scopes — exact base,
final candidate, full plan reconciliation, current `## Decisions`, and complete coverage — satisfies both steps) and
follow `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed under `### Must change`
above that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a block (step 10).
Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime
checks.

## Release note

No release note needed.
