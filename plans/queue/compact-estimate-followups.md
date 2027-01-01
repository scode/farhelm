# Accept Codex >= 0.180.0 post-compaction estimates and verify Claude compaction against the real SDK

## Goal

Finish two follow-ups from `context-after-compact` (#7537, #7538, #7541) under `efforts/direct-agent-experience.md`:

1. **Codex post-compaction estimate version floor (`>= 0.180.0`).** Today Farhelm accepts a Codex post-compaction
   context estimate only when Codex reports exact version `0.180.0`, so any routine Codex update (`0.180.1`, `0.181.0`,
   `0.181.0-alpha.1`) drops the context meter after `/compact`. Change the version check to accept SemVer `>= 0.180.0`
   (standard SemVer precedence) while keeping every existing sanity check on event order, single report, zero breakdown,
   model attribution, and ambiguity rejection. Update unit tests,
   `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`,
   `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`, and `releasing/changelog.d/manual-compact.md`.
2. **Real-Claude `/compact` integration check (`scripts/claude-host-proof/run.py --driver`).** Extend the existing
   loopback-only rootless Podman driver integration test (`isolated_claude_driver` in
   `crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs`, shared `isolated_*` helpers in
   `crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs`, and `scripts/claude-host-proof/messages.ts`, spending
   zero paid API turns) so Farhelm's production Claude compaction and passive context-summary code runs end to end
   against the real pinned Claude Agent SDK and CLI both before and after `/clear`, and run
   `python3 -B scripts/claude-host-proof/run.py --driver` once to confirm it passes.

### Acceptance criteria

- Codex post-compaction context estimates (`ContextSource::CodexEstimate`) are accepted when the verified responder
  version (`initialize.userAgent` first whitespace-delimited token `farhelm/<ver>`, or a fresh thread's
  `thread.cliVersion`) parses as SemVer `>= 0.180.0` (`0.180.0`, `0.180.1`, `0.181.0-alpha.1`, `0.181.0`, `1.0.0`), and
  rejected when `< 0.180.0` (`0.179.9`, `0.180.0-alpha.1`), missing, or unparseable.
- A resumed thread's `cliVersion` still does not identify the live responder on this stream (keep existing `opened()`
  rule).
- All existing Codex compaction safety checks (dedicated root turn, single report between `item/started` and
  `item/completed`, zero input/cached/output/reasoning/cache-write breakdown, `totalTokens != modelContextWindow`,
  model/turn/root match, withholding on overlap, gap, Stop, or ambiguity) remain intact and covered by unit tests.
- Existing checkpoint formats (including format 17/18 golden blobs serializing `"peer":"V180"`) stay readable and
  writable without a checkpoint format bump (`R-AE47K`, `R-FTVTY`).
- `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-GB1W8` detail and `enforced_by` if any test is renamed or
  split), `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md` (dated `2027-01-01 (R-GB1W8)` confirmation
  entry under `## Manual compaction`), and `releasing/changelog.d/manual-compact.md` reflect the `>= 0.180.0` floor.
- `scripts/claude-host-proof/messages.ts`, `crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs`,
  `crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs`, and `scripts/claude-host-proof/README.md`
  exercise manual `/compact` through Farhelm's production launch shim, `agent-host`, Rust driver, Node adapter, and real
  pinned Claude Agent SDK + CLI:
  - confirm `/compact` is advertised in live commands on the real SDK;
  - run manual `/compact` **both before and after `/clear`**:
    - pre-`/clear` pass placed after `"cold complete"` (not right after `"first complete"`, so earlier reload/history
      assertions through `proof-four` stay undisturbed);
    - post-`/clear` pass placed after `"proof-five"` (after confirming the post-`/clear` session with a prompt, per
      `R-KJKNC`);
  - in each pass, verify the local mock Messages server serves the compaction request and receives no extra model call
    for `getContextUsage({ detail: "summary" })` (relying on `driverProof`'s existing strict `/v1/messages` route/turn
    checks rather than adding extra request-counting machinery), verify Farhelm reports `CompactStatus::Succeeded` and
    updates `view().meta.context` with a `ContextSource::ClaudeEstimate` reading (rendered with `~` against the
    effective window), and verify a follow-up prompt continues the same conversation.
- `python3 -B scripts/claude-host-proof/run.py --driver` passes cleanly in a recorded run (zero paid API turns). If
  running against the real pinned SDK exposes a bug in Farhelm's Claude compaction adapter/driver, check git tags first
  before editing `claude-v3.mjs` (never edit a shipped/tagged adapter under its existing filename per `R-A2BX8`,
  `R-TA0BV`, `R-A9FF3`, `R-KGEXY`; if still untagged, update `pi_extension.rs`'s byte pin and `claude-v3.test.mjs`), add
  unit regression tests in the same stack, and re-run `run.py --driver` to green.
- The last code PR removes this plan's covered entry from `TODO.md`.

## Decisions already made

- **Codex floor `>= 0.180.0` (maintainer adopted council confident Q3, 2027-01-01).** Keep all existing event-order and
  token-count sanity checks; drop the exact-`0.180.0` ceiling so routine Codex updates do not break the context meter.
- **Automated local Podman real-Claude compaction check, zero paid turns (maintainer adopted council confident Q2,
  2027-01-01).** Explicitly authorized to run `python3 -B scripts/claude-host-proof/run.py --driver` during this plan's
  execution (this is the maintainer opt-in required by `.agents/validation.md`). Do not run paid live-account tests
  (`--claude-direct` / real vendor turns).
- **Run `/compact` both before and after `/clear` (maintainer planning-page answer, 2027-01-01).** Use one shared helper
  across both passes: after `"cold complete"` (before `/clear`) and after `"proof-five"` (after `/clear`).
- **Per-PR code reviewer (maintainer planning-page answer, 2027-01-01).** Option 1: Opus high single fresh-context
  reviewer.
- **Effort brief ownership (`efforts/direct-agent-experience.md`).** Leave `efforts/direct-agent-experience.md`
  untouched during execution (`Status:`, direction, existing decisions, `## Review of compact-estimate-followups`, and
  new TODOs all belong to plan review). Reassess the effort in the delivery report, explaining what was learned and
  recommending how much to take on next (or stopping).
- **Scope exclusions.** Leave the rare Codex Stop-turn overlap as landed (settled in review of `context-after-compact`).
  Leave how `scripts/claude-host-proof/run.py --driver` is scheduled or wired into CI to the separate Near-term TODO
  (#7585). Leave `website/src/content/docs/` untouched (`website/AGENTS.md`, "Regular changes do not edit docs pages").

## Implementation outline and requirement sources

### Requirement sources

- **Maintainer request and decisions:** Adopt `context-after-compact` council Q2 and Q3 (2027-01-01): Codex `>= 0.180.0`
  floor with existing sanity checks; extend and run `scripts/claude-host-proof/run.py --driver` (zero paid turns) for
  `/compact` and passive context-summary verification, running `/compact` both before and after `/clear` (planning-page
  answer, 2027-01-01).
- **Binding repository constraints:**
  - `INTERNALS.md` `R-K9N6P` (Codex display-only recomputed estimate inside verified manual compaction);
  - `INTERNALS.md` `R-SMCM7` (record dated maintainer confirmation in module history);
  - `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` `R-AE47K` /
    `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` `R-FTVTY` (checkpoint format compatibility and golden
    blobs);
  - `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` `R-BED4Q`, `R-GB1W8`, `R-KJKNC`, `R-A6JEC` (Codex and
    Claude compaction rules and pinned `0.3.354`/`2.1.354` Claude floor);
  - `SHARED/running-sessions.md` `R-A2BX8`, `R-KGEXY`, `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md` `R-TA0BV`,
    `crates/farhelm-supervisor/INTERNALS.md` `R-A9FF3` (existing Claude adapter versions, never mutate a tagged adapter
    file in place, byte pin);
  - `.agents/test-evidence.md`, `.agents/test-authoring.md` (including never modifying process environment variables in
    tests), and `.agents/validation.md` (recorded test runs, sleep checker, opt-in local Podman proof authorized here).
- **Planner-proposed implementation choices:**
  - Keep a private `supports_estimate(version: &str) -> bool` helper in
    `crates/farhelm-supervisor/src/direct_agent/codex/compact.rs` using `semver::Version` directly
    (`Version::parse(v).is_ok_and(|ver| ver >= Version::new(0, 180, 0))`). Do not generalize
    `direct_agent/claude/setup.rs::supported`, which intentionally rejects prereleases. Call it from both
    `State::initialize` (after stripping `farhelm/` from the first whitespace-delimited token of `userAgent`) and
    `State::opened` (for `!resume` fresh thread `cliVersion` via `version.as_str().is_some_and(supports_estimate)`).
  - Keep `Peer::V180` serialized as `"V180"` (keep the variant name with an updated doc comment, or
    `#[serde(rename = "V180")]`) so checkpoint format 17/18 and its golden blobs stay untouched with no format bump.
  - Place any new `isolated_*` compaction helper(s) in `crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs`
    beside the existing `isolated_*` helpers so `crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs`
    reuses them without duplicating driver plumbing, and extend `scripts/claude-host-proof/messages.ts` in place using
    `driverProof`'s existing strict `/v1/messages` route/turn checks rather than adding extra request-counting
    machinery.
  - **PR slicing (2 PRs):**
    1. `plan/compact-estimate-followups/01-codex-version-floor`: update
       `crates/farhelm-supervisor/src/direct_agent/codex/compact.rs`,
       `crates/farhelm-supervisor/src/direct_agent/codex/tests/compact.rs`,
       `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-GB1W8` detail),
       `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md` (`2027-01-01 (R-GB1W8)` entry), and
       `releasing/changelog.d/manual-compact.md`.
    2. `plan/compact-estimate-followups/02-claude-driver-compact-proof`: extend `scripts/claude-host-proof/messages.ts`,
       `crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs`,
       `crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs`, and `scripts/claude-host-proof/README.md`
       (plus any real-SDK adapter bug fix discovered when running `run.py --driver`, obeying `R-A2BX8`/`R-TA0BV`), run
       `python3 -B scripts/claude-host-proof/run.py --driver` in a recorded run, and remove the covered `TODO.md` entry.
  - **Pinned SDK `0.3.354` fallback:** `scripts/claude-host-proof/stage.py` currently pins SDK `0.3.354` / CLI `2.1.354`
    (the same floor declared in `claude-v2.mjs` / `claude-v3.mjs` / `claude/setup.rs`). If running `run.py --driver`
    proves `0.3.354` lacks `getContextUsage({ detail: "summary" })` or fails manual `/compact` in a way that cannot be
    fixed in Farhelm's adapter without raising Farhelm's minimum supported Claude SDK/CLI version, block for a
    maintainer decision (`plans/.agents/executing.md` step 10) rather than silently raising the supported floor.

## Scope reassessment

Before implementing a substantial departure from the outline above, run a fresh-context review at your own model and
effort with this exact charter:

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

Supply the request, decisions, outline, current diff, and proposed departure.

## Checkout, resume protocol, execution mode, and workflow

- **Checkout:** Run inside the checkout the executing session runs in (the nearest Git worktree or jj workspace whose
  remote targets `scode/farhelm`). Confirm the nearest checkout targets `scode/farhelm` before writing anything; stop
  without creating a log if it does not. All repository paths in this plan are relative to that checkout root.
- **Resume protocol:** After claiming the plan per `plans/.agents/executing.md`, find the plan's working log with
  `cargo xtask records path plan/compact-estimate-followups` (`log.md` there, plus `notes/`). Follow `agent-resumeable`
  semantics and `plans/.agents/executing.md` step 7 on resume.
- **Execution mode:** No-workhorse mode. Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at
  any point (if galaxy-brain is already active, stop it). Same-model sub-agents at your own model and effort are allowed
  at your judgment (with separate worktrees/jj workspaces if concurrent writers would conflict). The sub-agents required
  by `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads, spec-compliance review, user-facing
  text review) are exempt and always run.
- **PR discipline:** Linear `jjstack` stack based on step 6's `main@origin` (do not rebase mid-stack or before delivery;
  leave rebasing to the landing monitor). Bookmarks: `plan/compact-estimate-followups/<nn>-<short-name>`. Keep all PRs
  as drafts; never mark ready or merge. Restructure a PR in place instead of stacking fixups on top. Never edit `plans/`
  or user-facing docs under `website/src/content/docs/` (`website/AGENTS.md`, "Regular changes do not edit docs pages").
  Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", and "Tests and validation".
- **Review gate:** Before finishing each PR, delegate an independent fresh-context code review at **opus high** (via
  native sub-agent or `scode-harness-shellout`) using this charter: review the PR's changes for general correctness
  (bugs, unhandled cases, broken invariants, wrong behavior against the goal's acceptance criteria), design (whether the
  shape of the change fits the codebase and the goal, and whether a simpler shape would), and idiomatic code for the
  languages involved; report findings to a named file in your scratch directory, most severe first, with the file,
  quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state. Address findings before moving
  on.
- **Resource watchdog:** Start the `scode-build-goal` watchdog (`scripts/watchdog`) watching the executing checkout
  root, home directory, `/tmp`, the status file's directory, and your scratch directory, with status file
  `farhelm-plan-compact-estimate-followups-watchdog.json` in the parent directory of the executing checkout (never
  inside the record directory).
- **Decision logging:** Log consequential implementation choices as `DECISION` in the plan's working log.
- **Unattended fallback:** Never ask the maintainer anything in conversation, not even an optional question or offer
  (`plans/AGENTS.md`, "Unattended means no questions"). Resolve routine forks within scope and log as `DECISION`; if a
  decision only the maintainer can make arises (such as needing to raise the supported Claude SDK floor past `0.3.354`,
  lacking any Linux x86-64 rootless Podman host/boat to run `run.py --driver`, or an unlisted category 1/2 spec change),
  block per `plans/.agents/executing.md` step 10. Things to know and possible follow-ups go in the delivery report.
- **Done criterion:** Every PR in the stack exists as a draft, has passed its review gate, validation (including a
  recorded passing `python3 -B scripts/claude-host-proof/run.py --driver` run), step 11 whole-stack spec-compliance
  review (and user-facing text review if any user-visible copy changed), and satisfies the latest `## Decisions` entry.
  Deliver the report per `plans/.agents/executing.md` step 11, including an effort reassessment for
  `efforts/direct-agent-experience.md`.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

Reviewed at planning against
`scripts/spec-for crates/farhelm-supervisor/src/direct_agent/codex/compact.rs crates/farhelm-supervisor/src/direct_agent/CONTRACT.md spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs scripts/claude-host-proof/messages.ts`.

### Must honor

- `INTERNALS.md` `R-K9N6P`: Codex display-only recomputed estimate inside a verified manual compaction only, relying on
  OpenAI's public implementation for field meanings and ordering; no new private interfaces.
- `INTERNALS.md` `R-SMCM7` and `R-4DGJ9`: record the dated `2027-01-01 (R-GB1W8)` maintainer confirmation in
  `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md` and keep all affected contracts aligned.
- `CONTRACT/direct-agents.md` `R-KYVNC` and `R-3VV6W`: manual compaction preserves the conversation and never asks the
  model another question to measure context; show Codex manual-compaction and Claude SDK readings as estimates (`~`,
  Claude against the effective window).
- `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` `R-AE47K` and
  `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` `R-FTVTY`: checkpoint format compatibility and format 17/18
  golden blobs stay valid without a format bump (keep `"V180"` serialized peer tag).
- `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` `R-BED4Q`, `R-GB1W8`, `R-KJKNC`: Codex and Claude compaction
  safety checks, ambiguity withholding (including ignoring a resumed thread's `cliVersion`), and Claude v2/v3 summary
  behavior (confirming the post-`/clear` session with a prompt before compacting).
- `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` `R-A6JEC`: preserve the declared Claude Agent SDK (`0.3.354`)
  and Claude Code (`2.1.354`) minimum floor; block for a maintainer decision rather than silently raising it if the
  pinned SDK lacks summary support or fails `/compact`.
- `SHARED/running-sessions.md` `R-A2BX8`, `R-KGEXY`, `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md` `R-TA0BV`,
  and `crates/farhelm-supervisor/INTERNALS.md` `R-A9FF3`: keep existing Claude adapter versions readable/working, never
  edit a tagged/shipped adapter file under its existing filename, and keep `pi_extension.rs`'s byte pin and
  `claude-v3.test.mjs` aligned if an untagged adapter fix is needed.

### Must change

- `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-GB1W8` detail, follows directly from the settled
  maintainer decision on 2027-01-01):
  - Current: `Require verified responder version 0.180.0 for this reading (R-K9N6P).`
  - Planned: `Require verified responder version 0.180.0 or later (SemVer precedence) for this reading (R-K9N6P).`
  - Step: updated in PR 1 alongside `codex/compact.rs`, `codex/tests/compact.rs` (keeping `enforced_by` aligned), and a
    `2027-01-01 (R-GB1W8)` confirmation entry under `## Manual compaction` in
    `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`.

### Planning checklist of concerns

- `R-3BX7G` (helm–supervisor wire): No — no wire message, framing, or protocol version change.
- `R-6D400` (terminal/agent host protocol & checkpoints): Yes (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`
  `R-AE47K` and `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` `R-FTVTY` opened) —
  `codex::compact::Peer::V180` is serialized in checkpoints; preserving its `"V180"` serde spelling avoids any
  checkpoint format change and keeps all existing golden blobs valid.
- `R-RDJKN` (release site / feedback endpoint): No.
- `R-ZM4W8` (persisted state / restarts): Yes (same checkpoint check above; no schema or file format change).
- `R-QMPWJ` (older sessions / resumed conversations): Yes (`SHARED/running-sessions.md` opened) — resumed Codex threads
  continue ignoring `thread.cliVersion` (creator version) and relying on live responder `initialize.userAgent`; existing
  Claude v1/v2/v3 sessions and adapters are preserved.
- `R-C5698` (installer / updater / release bundle): No.
- Path-independent concerns:
  - Outbound connections / credentials / trust / destructive actions: No new production outbound connections; the
    developer test `scripts/claude-host-proof/run.py --driver` already stages pinned npm archives by SHA-512 and runs
    offline inside loopback-only rootless Podman with a dummy key and zero paid turns.
  - Per-harness/per-provider dispatch outside mapped places: No (changes live inside `direct_agent/codex/` and the
    Claude driver proof test).
  - CLI surface agents are taught: No.
  - Short UI operations: Not applicable (no UI controls changed).

Execution-time spec-compliance review runs once for the whole stack at `plans/.agents/executing.md` step 11, governed by
`.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed above that needs the maintainer
(`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a block. Verified local text and spec
corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
