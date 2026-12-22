# Apply Mac Loopback Protection to All Parsed-Host Loopback Links

Key macOS loopback locality gating, remote-host disclosure, and Cmd-click refusal off the parsed host
(covering >4096-byte, port-0, and non-strict OSC 8 loopback links), keeping non-strict OSC 8 links clickable with full
protection (Option A).

## Goal

Execute the recorded triage outcome `## trailing-non-strict-loopback-uri-bypasses-mac-refusal.md` (`fix spec+code`) in
`TRIAGE_OUTCOMES.md` following `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": build one
reviewable commit, bookmark `plan/non-strict-loopback-mac-refusal/01-mac-loopback-parsed-host`, and draft PR on
`scode/farhelm`.

**Dependency:** This plan runs after `tunnel-hint-covered-presentation-wait.md` lands on `main` (also declared in
`plans/queue/INDEX.md`).

`Tunnels::destination` currently classifies loopback links only through strict `tunnel_port` (`<= 4096` raw bytes,
`plain == true`, nonzero port), allowing non-strict OSC 8 loopback URIs (`" http://localhost:5173/admin"`,
`"http:localhost:5173/admin"`), `>4096`-byte printed loopback URLs, and port-`0` loopback URLs (`http://localhost:0/`)
to bypass Mac locality refusal and remote-host warnings and open local Mac loopback even on Cmd-click. Per Q11 and
Option A confirmed on the planning page, keep non-strict OSC 8 links clickable (`R-017WP` unchanged) while keying Mac
locality gating, remote-host warning, and Cmd-click refusal off the parsed `Url` host (`loopback_port(&Url)`) for every
actionable loopback link.

### Acceptance criteria

- Extract parsed-host loopback classification (`loopback_port(&Url) -> Option<u16>` or equivalent, handling port `0` too
  as a non-tunnelable loopback address) in `crates/gui/farhelm-grid-model/src/links.rs` and reuse it inside
  `tunnel_port(uri)` so loopback classification is separate from strict raw tunnelability (`plain`, `<= 4096` raw UTF-8
  bytes, nonzero port).
- Represent untunnelable remote loopback destinations in `Tunnels::destination`
  (`crates/gui/farhelm-gui/src/terminal/tunnels.rs`, e.g., `Remote { hint, tunnelable: bool }`) and wire both terminal
  (`terminal/tunnels.rs`, `terminal/disclosure.rs`, `terminal/attached.rs`, `terminal.rs`) and direct-agent transcripts
  (`direct_agent/links.rs`) so every actionable link whose parsed host is in `R-RN9SB`'s set waits for known locality on
  macOS, shows a remote-host disclosure (tunnel hint when tunnelable, remote-host warning explaining that plain click
  opens on this Mac and Cmd-click cannot tunnel when not), and refuses Cmd-click with an explanation instead of opening
  locally on this Mac.
- Update `R-47Y29` and `R-EAST9` (`CONTRACT/open-url-and-tunnels.md`), `R-2VP7A` (`CONTRACT/terminal-links.md`),
  `R-SZ05K` (`crates/gui/farhelm-gui/src/terminal/CONTRACT.md`), `R-E8249`
  (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`), `R-458GX` (`crates/gui/farhelm-grid-model/CONTRACT.md`),
  `R-99F5K` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`), and `R-NFHM0`
  (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, also replacing unrouted `R-XVKZJ` with `R-VSRPH` in `R-NFHM0`
  and `direct_agent/links.rs`) — leaving `R-017WP` unchanged per Option A.
- Fix manifest honesty in `crates/gui/farhelm-gui/src/terminal/CONTRACT.md`: add `"crates/farhelm-helm/src/preferences"`
  to `wire_depends`.
- Record the Q11 + Option A decisions in `spec-lore/HISTORY.md` and the `terminal`, `farhelm-grid-model`, and
  `direct_agent` `HISTORY.md` files (`R-SMCM7`, `R-4DGJ9`).
- Add unit and GPUI tests across `farhelm-grid-model/tests/links.rs`, `terminal/`, and `direct_agent/tests.rs`
  (including updating `a_shorter_serialization_cannot_qualify_an_overlong_link_for_a_tunnel` to verify the overlong
  printed loopback URL still cannot tunnel while getting Mac locality gating, remote-host warning, and Cmd-click
  refusal), covering `>4096`-byte URLs, port `0`, and non-strict OSC 8 spellings.
- Run the step-11 user-facing text review per `.agents/user-facing-text-review.md` (`gemini-4-neon`, `high`) for the new
  non-tunnelable remote-host disclosure and Cmd-click refusal wording.
- Remove `review_feedback_queue/trailing-non-strict-loopback-uri-bypasses-mac-refusal.md` and its entry in
  `review_feedback_queue/INDEX.md` in the same PR.
- Move the `## trailing-non-strict-loopback-uri-bypasses-mac-refusal.md` entry from `TRIAGE_OUTCOMES.md` to the end of
  `TRIAGE_OUTCOMES_ARCHIVE.md` with its final `Execution:` field recording the commit/bookmark and PR URL in the same PR
  (`review_feedback_queue/AGENTS.md`, "Lifecycle").
- Leave a changelog fragment under `releasing/changelog.d/` when required by `AGENTS.md`, "Changelog fragments"
  (describing what the PR built, and noting any departure from `## Release note` in its context paragraphs per
  `plans/.agents/executing.md`, "Executing one plan", step 8).
- Never edit `plans/`, user-facing docs under `website/src/content/docs/` (except `custom-agent-contract.md` when
  applicable, which is not touched here), or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit
  docs pages").

## Decisions already made

### Maintainer request and recorded decisions

- Triage outcome `trailing-non-strict-loopback-uri-bypasses-mac-refusal.md` (Q11, `fix spec+code`): key Mac loopback
  protection off the parsed host.
- Planning-page decision (2026-12-22): Maintainer chose **Option A** — keep non-strict OSC 8 spellings clickable with
  full Mac loopback protection and Cmd-click refusal (`R-017WP` unchanged) and approved the proposed `R-47Y29` wording.
- **Planning-page batch decisions (2026-12-22):** Schedule as its own single-outcome plan in `[pending]` state; run in
  no-workhorse mode; require a single fresh-context **opus high** per-PR review gate with the general charter below.

### Binding repository constraints

- `CONTRACT/open-url-and-tunnels.md` (`R-47Y29`, `R-RN9SB`, `R-EAST9`, `R-Z0J91`, `R-CBPTF`): helm-side raw-URL tunnel
  eligibility stays unchanged; non-tunnelable loopback links never call `/tunnels/open` and never open local Mac
  loopback on Cmd-click.
- `CONTRACT/file-links.md` (`R-017WP`): unchanged under Option A.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "Code rules".
- Follow `plans/AGENTS.md`, `plans/.agents/executing.md`, and `plans/.agents/outside-files.md`.

### Planner-proposed implementation choices

- Unify `>4096`-byte, port-`0`, and non-strict OSC 8 loopback handling via one parsed-host `loopback_port(&Url)` /
  `is_loopback_host(&Url)` helper in `farhelm-grid-model/src/links.rs` and `Remote { hint, tunnelable: bool }` in
  `Tunnels::destination`.

## Implementation outline

Separate parsed-host loopback classification from strict `tunnel_port` in `farhelm-grid-model/src/links.rs`, extend
`Tunnels::destination` and disclosure/click handling in `terminal/tunnels.rs`, `terminal/disclosure.rs`,
`terminal/attached.rs`, `terminal.rs`, and `direct_agent/links.rs` to show a remote-host non-tunnelable warning and
refuse Cmd-click (while gating on locality and visible/uncovered presentation), update all 8 specs + manifest
`wire_depends` + `HISTORY.md` files, and add grid-model/terminal/direct-agent tests.

### Planned paths

- `crates/gui/farhelm-grid-model/src/links.rs`
- `crates/gui/farhelm-grid-model/src/link_disclosure.rs`
- `crates/gui/farhelm-grid-model/tests/links.rs`
- `crates/gui/farhelm-grid-model/CONTRACT.md`
- `crates/gui/farhelm-gui/src/terminal/tunnels.rs`
- `crates/gui/farhelm-gui/src/terminal/disclosure.rs`
- `crates/gui/farhelm-gui/src/terminal/attached.rs`
- `crates/gui/farhelm-gui/src/terminal.rs`
- `crates/gui/farhelm-gui/src/direct_agent/links.rs`
- `crates/gui/farhelm-gui/src/direct_agent/tests.rs`
- `CONTRACT/open-url-and-tunnels.md`
- `CONTRACT/terminal-links.md`
- `crates/gui/farhelm-gui/src/terminal/CONTRACT.md`
- `crates/gui/farhelm-gui/src/terminal/INTERNALS.md`
- `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`
- `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`
- `spec-lore/HISTORY.md`
- `spec-lore/crates/gui/farhelm-gui/src/terminal/HISTORY.md`
- `spec-lore/crates/gui/farhelm-grid-model/HISTORY.md`
- `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`

### Planned PR

1. **`plan/non-strict-loopback-mac-refusal/01-mac-loopback-parsed-host`** — implements
   `## trailing-non-strict-loopback-uri-bypasses-mac-refusal.md` (`fix spec+code`), including any listed
   spec/manifest/history updates, regression tests, queue removal, `TRIAGE_OUTCOMES.md` graduation to
   `TRIAGE_OUTCOMES_ARCHIVE.md`, and changelog fragment (if required).

### Validation

- Run targeted tests in `farhelm-grid-model` (`tests/links.rs`) and `farhelm-gui` (`terminal::*`, `direct_agent::tests`)
  via `python3 scripts/record-test-run.py`.
- Run `python -B scripts/check-test-sleeps.py` and `python3 -B scripts/spec-for check`.
- **User-facing text review:** Because this PR adds or changes user-visible in-app wording, run the single holistic
  user-facing text review at step 11 per `.agents/user-facing-text-review.md` (hard-coded to `gemini-4-neon` at `high`
  effort via Antigravity; never substitute another model).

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
`cargo xtask records path plan/non-strict-loopback-mac-refusal` (`plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists or open
`plan/non-strict-loopback-mac-refusal/*` PRs exist on GitHub, read the entire log and open PRs and run step 7 of
`plans/.agents/executing.md`, "Executing one plan" (including its mandatory resume-check sub-agent) before changing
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
`farhelm-plan-non-strict-loopback-mac-refusal-watchdog.json` in the parent directory of the executing checkout (derived
per `scode-build-goal`, "Placing the files" — never inside the `plan/non-strict-loopback-mac-refusal` record directory).
Watch the executing checkout root, the home directory, `/tmp`, the parent directory holding the status file, the
executing session's scratch directory, and any worktree or build directory created on another filesystem, at a 60-second
interval with default alert thresholds. Verify delivery on throwaway scratch files first; use Claude Code's Monitor
pair, Codex's `skillette-codex-wake-on-exit` pair, or the documented fallback when neither is available; run
`watchdog check` before launches and at boundaries; act on `ALERT`/`WORSE`/`STALE`/`ERROR` as `scode-build-goal`
requires; and stop owned monitors when closing the plan.

### PR discipline

Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, 9, and 11). Base the PR
on `main@origin` (or on the plan's own open PR when resuming; never another plan's PRs; do not rebase onto `main@origin`
mid-run or before delivery). Use bookmark `plan/non-strict-loopback-mac-refusal/01-mac-loopback-parsed-host`. Keep the
PR a draft — never mark it ready and never merge. Restructure/amend the PR in place rather than stacking fixup commits
on top. Before every push of a bookmark, confirm `queue status` still shows your claim id and push
`plan/non-strict-loopback-mac-refusal` and `executor` records first (`plans/.agents/outside-files.md`, "When records are
pushed").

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

Record consequential implementation choices in `plan/non-strict-loopback-mac-refusal`'s `log.md` with a scannable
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

The goal is achieved when draft PR `plan/non-strict-loopback-mac-refusal/01-mac-loopback-parsed-host` exists on GitHub,
satisfies all acceptance criteria and the latest `## Decisions` entry (if any), passes its **opus high** review gate,
passes its combined step-8/step-11 spec-compliance review (and step-11 user-facing text review if user-visible text
changed), and passes targeted validation. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, step 11), not part of the goal.

## Spec compliance

**Planned routing command:**

```sh
python3 -B scripts/spec-for crates/gui/farhelm-grid-model/src/links.rs crates/gui/farhelm-grid-model/src/link_disclosure.rs crates/gui/farhelm-gui/src/terminal/tunnels.rs crates/gui/farhelm-gui/src/terminal/disclosure.rs crates/gui/farhelm-gui/src/terminal/attached.rs crates/gui/farhelm-gui/src/terminal.rs crates/gui/farhelm-gui/src/direct_agent/links.rs CONTRACT/open-url-and-tunnels.md CONTRACT/terminal-links.md crates/gui/farhelm-gui/src/terminal/CONTRACT.md crates/gui/farhelm-grid-model/CONTRACT.md crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md
```

### Must honor

- `R-017WP` (`CONTRACT/file-links.md`): Unchanged under Option A; OSC 8 http/https hyperlinks stay actionable.
- `R-RN9SB`, `R-6D18Q`, `R-NM54E`, `R-Z0J91`, `R-CBPTF`, `R-0FQEB`, `R-14Z7Z` (`CONTRACT/open-url-and-tunnels.md`) &
  `R-VZT7S` (`farhelm-helm/src/sessions/CONTRACT.md`): Tunnel eligibility stays strict raw `<= 4096` bytes with nonzero
  port; helm owns tunnel opening and first-tunnel consent.
- `R-VSRPH`, `R-MMYJW` (`CONTRACT/terminal-links.md`) & `R-Z6HX9` (`CONTRACT/direct-agents.md`): Terminal link-click
  setting governs PTY terminals; transcripts handle clicks directly.
- `R-TS3VJ` (`prompt/CONTRACT.md`) & `R-PKRA3` (`layers/CONTRACT.md`): Remote-host disclosures honor visible/uncovered
  presentation wait.
- `R-KJ5VF` (`CONTRACT/global.md`): Terminals and direct-agent transcripts behave uniformly.

### Must change

**`R-47Y29`** (`CONTRACT/open-url-and-tunnels.md`) — _confirmed with the maintainer on the planning questions page
(Option A, 2026-12-22)_:

- **Current summary:**
  `In the Mac app, until Farhelm knows whether a session runs on this Mac, a click or Cmd-click on a loopback link (R-RN9SB) in its terminal or directly integrated agent's transcript is refused with an explanation; in a remote session either click also needs the host-and-port hover on screen at mouse down.`
- **Proposed summary:**
  `In the Mac app, for every actionable link whose parsed host is loopback (R-RN9SB) in a terminal or directly integrated agent's transcript, clicks and Cmd-clicks are refused with an explanation until Farhelm knows whether the session runs on this Mac; in a remote session either click also needs the remote-host hover presented fully visible and uncovered on screen at mouse down and unchanged at release, and Cmd-click on a loopback link that cannot be tunneled is refused with an explanation rather than opening on this Mac.`
- **Proposed detail (Option A):** Cover every actionable link whose parsed destination host is in `R-RN9SB`'s set,
  including links whose raw URL cannot be tunneled (`>4096` raw bytes, port `0`, or non-strict OSC 8 spellings),
  requiring locality knowledge, presented visible/uncovered remote-host hover (tunnel hint or non-tunnelable warning),
  and Cmd-click refusal instead of local open when non-tunnelable.

**`R-EAST9`** (`CONTRACT/open-url-and-tunnels.md`) — _follows directly from Q11 / Option A_: qualify summary to
`a tunnelable loopback link` and add `(non-tunnelable loopback links: R-47Y29)`.

**`R-2VP7A`** (`CONTRACT/terminal-links.md`) — _follows directly from Q11 / Option A_: update summary/detail from
`(apart from the remote-localhost tunnel hint)` to `(apart from the Mac remote-localhost disclosure, R-47Y29, R-EAST9)`.

**`R-SZ05K`** (`crates/gui/farhelm-gui/src/terminal/CONTRACT.md`) — _follows directly from Q11 / Option A_: extend
summary and detail to every actionable link whose parsed host is in `R-RN9SB`'s set, adding remote-host non-tunnelable
warning and Cmd-click refusal.

**`R-E8249`** (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`) — _follows directly from Q11_: qualify printed web
link carve-out to non-remote-loopback links on macOS.

**`R-458GX`** (`crates/gui/farhelm-grid-model/CONTRACT.md`) — _follows directly from Q11 / Option A_: separate
parsed-host loopback classification (for every `web_target` in `R-RN9SB`'s set) from strict raw `tunnel_port`
eligibility.

**`R-99F5K`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) & **`R-NFHM0`**
(`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) — _follows directly from Q11 / Option A_: cover all actionable
loopback links (including `>4096`-byte and port-`0` printed URLs), require presented/visible/uncovered remote-host
hover, refuse Cmd-click when non-tunnelable, align `R-99F5K` detail to "parsed serialization", and replace unrouted
`R-XVKZJ` with `R-VSRPH` in `R-NFHM0` and `direct_agent/links.rs`.

**Manifest fix (`crates/gui/farhelm-gui/src/terminal/CONTRACT.md`)**: add `"crates/farhelm-helm/src/preferences"` to
`wire_depends`.

### Concern answers

- Root triggers (`R-3BX7G`, `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`): all **No**.
- Path-independent checklist: trust/destructive action **Yes** (strengthens cross-host Mac loopback link protection
  across terminals and transcripts; opened `CONTRACT/open-url-and-tunnels.md`, `CONTRACT/terminal-links.md`,
  `CONTRACT/file-links.md`, `crates/gui/farhelm-grid-model/CONTRACT.md`,
  `crates/gui/farhelm-gui/src/terminal/CONTRACT.md`, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`); all others
  **No**.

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
