# Goal: Open remote loopback links through a tunnel in ACP sessions

## The goal

Restore macOS localhost-tunnel parity for remote loopback web links in directly integrated agent (ACP) transcripts so
they match ordinary Farhelm terminals (`CONTRACT/open-url-and-tunnels.md`, `R-EAST9`; `CONTRACT/global.md`, `R-KJ5VF`).

### Acceptance criteria

1. **Hover disclosure on macOS for remote sessions:** Hovering a loopback web address (`localhost`, `*.localhost`,
   `127.0.0.0/8`, `::1`, `0.0.0.0`, `::`, per `R-RN9SB`) in a remote directly integrated agent's transcript on macOS
   shows the terminal's tunnel hover hint via `Tunnels::hint(url, self.platform, false)` (naming host and port, offering
   `⌘-click` to open through a tunnel, and saying a plain click opens it on this Mac). Updating the hint text (for
   example after the tunnel snapshot arrives or a host alias refreshes) updates an open disclosure card.
2. **Cmd-click tunnel opening:** Once that hover disclosure was painted, fully visible, and uncovered at press
   (`R-7RPY1`), pressing **⌘-click** (`Platform::Mac` with `modifiers.platform` alone and no other modifier) opens the
   link through the session's shared `Tunnels` entity (`Tunnels::open`), honoring first-tunnel consent (`R-NM54E`,
   `R-Z0J91`) and helm-side URL rewriting and browser opening (`R-6D18Q`). A plain click or `Cmd` combined with another
   modifier (such as `Cmd+Shift-click`) continues to open the URL directly on the Mac. Clicking (plain or `Cmd-click`)
   while the disclosure was not visible is refused with the terminal's explanation.
3. **Tunnel failure notices:** `DirectAgentView` renders `tunnels::notice_line(&self.tunnels, window, cx)` stacked
   beside `self.links.message(cx)` in its top overlay (hidden while `self.inert`, per `R-CZFGC` and `R-WHJ9X`), fixing
   the pre-existing `R-14Z7Z` omission on the direct-agent surface.
4. **Local sessions and non-Mac platforms unchanged:** Local sessions and non-Mac platforms show no loopback tunnel
   hover and open loopback links directly on click or modifier-click (`R-RN9SB`).
5. **Cleanup, specs, docs, and TODO:** Remove the now-unused `Tunnels::port_hint` (and fold `remote_port_hint` into
   `Tunnels::hint`), share the macOS tunnel-gesture predicate in `tunnels::is_open_gesture(modifiers, platform)` across
   terminals and direct-agent transcripts, apply every rule edit in `## Spec compliance`, record the superseding
   decision in `spec-lore/HISTORY.md` (`R-4DGJ9`), update `website/src/content/docs/docs/using/work-in-a-session.mdx`,
   cover all behaviors with GUI tests in `crates/gui/farhelm-gui/src/direct_agent/tests.rs`, and remove the covered
   `TODO.md` entry in the last code PR.

## Decisions already made

The maintainer settled these decisions during planning. Do not silently reverse them:

- **Click gesture is `⌘-click` (not `Shift-click`):** Although the original TODO entry wrote "Shift-click", Farhelm
  terminals use `⌘-click` (Command alone with no other modifier) on macOS (`R-EAST9`), while `Cmd+Shift-click` opens
  raw, `Shift+Cmd-click` copies file contents, and `Shift-click` selects ranges in the session list. The maintainer
  confirmed `⌘-click` parity with terminals (`R-KJ5VF`).
- **Product rule updates approved:** The maintainer approved the exact wording updates for `R-EAST9`
  (`CONTRACT/open-url-and-tunnels.md`) and `R-Z6HX9` (`CONTRACT/direct-agents.md`, superseding 2026-12-08 approval 17)
  recorded in `## Spec compliance`.
- **PR review gate:** Single fresh-context `gpt-6.2-sol` agent at `high` reasoning effort with the general review
  charter below.
- **Release note:** `No release note needed.` (recorded in `## Release note`; PRs still carry changelog fragments per
  `AGENTS.md`, "Changelog fragments").

## Implementation outline and requirement sources

### Requirement sources

1. **User request and later decisions (verbatim TODO + planning answers):**
   - TODO entry: _"Restore Shift-click to open with Tunnel in ACP sessions. When using ACP, it looks like Shift-click to
     open with Tunnel is no longer available as an option."_
   - Settled gesture: `⌘-click` on macOS matching Farhelm terminals.
   - Settled product rules: `R-EAST9` and `R-Z6HX9` verbatim as listed in `## Spec compliance`.
2. **Binding repository constraints:**
   - `CONTRACT/open-url-and-tunnels.md` (`R-EAST9`, `R-RN9SB`, `R-NM54E`, `R-Z0J91`, `R-6D9A7`, `R-4BWD2`, `R-QHW81`,
     `R-CBPTF`, `R-RNSFG`, `R-0FQEB`, `R-C5RDQ`, `R-PSNSB`, `R-AJBAY`, `R-SGXW9`, `R-14Z7Z`, `R-Z7T07`, `R-6D18Q`).
   - `CONTRACT/direct-agents.md` (`R-Z6HX9`, `R-TVR0D`), `CONTRACT/terminal-links.md` (`R-7RPY1`, `R-2VP7A`, `R-Y6G4A`),
     `CONTRACT/global.md` (`R-KJ5VF`, `R-0GZCQ`, `R-7RVP9`, `R-BN9KY`), `CONTRACT/security.md` (`R-ZRGPV`, `R-07RYQ`),
     `CONTRACT/session-view.md` (`R-WHJ9X`), `CONTRACT/environments-containers.md` (`R-GCBXV`).
   - `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`R-99F5K`, `R-CZFGC`, `R-67S0N`),
     `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-NFHM0`), `crates/gui/INTERNALS.md` (`R-4K6V3`,
     `R-8MRC4`, `R-G645K`), `crates/INTERNALS.md` (`R-WKWRY`), `INTERNALS.md` (`R-4DGJ9`).
3. **Planner-proposed implementation choices (with reasons):**
   - **Reuse existing `Tunnels` entity and `TranscriptLinks` gate:** `DirectAgentView` already owns
     `tunnels: Entity<Tunnels>` shared with shell tabs (`MainSurface::tunnels`), exposes `tunnels::pill`, calls
     `tunnels::follow_loopback_hover`, and enforces hover visibility before clicks. Keep `TranscriptLinks` separate from
     `AttachedTerminal` because their link sources and features differ; reuse leaf helpers in `terminal/tunnels.rs`.
   - **Pass existing `LinkTarget::Web(url)` directly to `Tunnels::open`:** Do not store a second raw printed string on
     `LinkTarget::Web`. `url::Url::parse` → `to_string()` → `url::Url::parse` in the helm's `classify_url`/`rewrite_url`
     is idempotent, and passing the already-normalized `url` avoids a 4096-byte boundary mismatch between hover and
     open.
   - **Extract one shared pure predicate `tunnels::is_open_gesture(modifiers, platform)`:** Place the 6-clause macOS
     Command-only check in `crates/gui/farhelm-gui/src/terminal/tunnels.rs` and call it from both
     `crates/gui/farhelm-gui/src/terminal/attached.rs` and `crates/gui/farhelm-gui/src/direct_agent/links.rs` so the
     gesture cannot drift from `Tunnels::hint`'s `⌘-click` text.
   - **Remove dead helper:** Delete `Tunnels::port_hint` (sole caller was `direct_agent/links.rs`) and fold its
     single-caller helper `remote_port_hint` back into `Tunnels::hint`.

### Repository-grounded outline and PR shape

This change is small enough for 1–2 focused PRs (for example, PR 1: shared helper, direct-agent link/notice wiring, and
tests; PR 2: spec updates, `spec-lore/HISTORY.md`, user docs, and `TODO.md` removal — or one cohesive PR if keeping code
and its co-changed specs together makes the diff cleaner per `plans/.agents/executing.md`, step 8):

1. `crates/gui/farhelm-gui/src/terminal/tunnels.rs` and `crates/gui/farhelm-gui/src/terminal/attached.rs`:
   - Add `pub(crate) fn is_open_gesture(modifiers: Modifiers, platform: Platform) -> bool` in `tunnels.rs` and call it
     from `attached.rs`.
   - Remove `Tunnels::port_hint` and fold `remote_port_hint` into `Tunnels::hint`.
2. `crates/gui/farhelm-gui/src/direct_agent/links.rs`:
   - Switch `TranscriptLinks::hint` from `tunnels.port_hint(url, self.platform)` to
     `tunnels.hint(url, self.platform, false)`.
   - Compare `shown.hint` as well as `shown.link` in `place_disclosure` so live host/tunnel refreshes update an open
     hover disclosure.
   - In `TranscriptLinks::released` (`LinkTarget::Web(url)`), after the
     `press.hinted && let Err(hidden) = press.visibility` refusal guard, if
     `tunnels::is_open_gesture(modifiers, self.platform) && press.hinted`, take `Mark::take(cx)` and call
     `self.tunnels.update(cx, |tunnels, cx| tunnels.open(url, &mark, window, cx))` and return.
   - Update comments in `links.rs` that previously stated transcripts offer no tunnel (citing `R-EAST9`, `R-Z6HX9`,
     `R-99F5K`).
3. `crates/gui/farhelm-gui/src/direct_agent/view.rs`:
   - Stack `tunnels::notice_line(&self.tunnels, window, cx)` beside `self.links.message(cx)` in the existing top overlay
     (`flex().flex_col().gap(px(4.))`, hidden while `self.inert`).
4. Specs, history, docs, tests, and TODO:
   - Update `CONTRACT/open-url-and-tunnels.md` (`R-EAST9`), `CONTRACT/direct-agents.md` (`R-Z6HX9`),
     `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`R-99F5K`),
     `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-NFHM0`), and `spec-lore/HISTORY.md` (recording that the
     maintainer's decision supersedes 2026-12-08 approval 17 on `R-Z6HX9`/`R-99F5K`).
   - Update `website/src/content/docs/docs/using/work-in-a-session.mdx` (around lines 201–205) so it states that
     `Cmd-click` on a remote loopback link in the transcript opens through a tunnel just like in shell tabs.
   - Update and expand `crates/gui/farhelm-gui/src/direct_agent/tests.rs` (update `LOOPBACK_HINT` and existing loopback
     tests; add coverage for `Cmd-click` consent prompt → tunnel open, `Cmd-click` with existing consent,
     `Cmd+Shift-click` opening raw, refused `Cmd-click` when hover is not visible, `place_disclosure` refreshing on hint
     change, `tunnels::notice_line` appearing/dismissing and staying hidden while `self.inert`, and local/non-Mac links
     staying unchanged). Update `enforced_by` on the edited rules.
   - Remove the covered `TODO.md` entry in the last code PR, and add the changelog fragment per `AGENTS.md`, "Changelog
     fragments".

## Scope reassessment

Before implementing a substantial departure from the outline above, run a fresh-context review at the executing
session's own model and effort using the charter below verbatim. Supply the original request, decisions, outline,
current diff, and proposed departure (what changed, why it is necessary, and which simpler alternative was ruled out). A
new parser, installation registry, recovery protocol, or compatibility layer can signal such a departure, and so can a
new mechanism that does the job of an existing one or a generalization the outline did not plan. A close
reuse-versus-duplication call that planning did not foresee is a routine fork when every option stays within the agreed
scope: decide it after the reassessment and log it as `DECISION`. Repeated corrective reviews of the same component also
require reassessing its necessity before another repair round. Give any same-model sub-agent bounded units within the
outline; unapproved new mechanisms are outside its task. If discovered mid-unit, leave that part unimplemented and
report the dependency back, with checks and incomplete work stated honestly.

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

## The checkout

This goal runs inside a checkout of `scode/farhelm`, identified by any remote pointing at GitHub repository
`scode/farhelm` (comparing host, owner, and name, SSH or HTTPS, with or without `.git`). The checkout is the nearest Git
worktree or jj workspace containing the session's working directory (a `.git` file counts as well as a `.git`
directory); an enclosing checkout is never tried after the nearest one fails. Confirm this first before the resume
protocol. If the nearest checkout is not `scode/farhelm`, stop before writing anything (no log, no edits) and report the
mismatch. Every repository path in this goal file is relative to the root of the checkout the executing session runs in.

## Resume protocol

Right after confirming the checkout, resolve the plan's working log by rule (`plans/.agents/outside-files.md`, "Files
outside the repository"): run `cargo xtask records path plan/acp-shift-click-tunnel` from the executing checkout root
and use `<record-dir>/log.md`. Invoke the `agent-resumeable` skill with that `log.md` path. If `log.md` already exists,
read it in full and cross-check it against reality (VCS state, open `plan/acp-shift-click-tunnel/*` PRs, and any
`## Decisions` entries appended to this plan file) before resuming where the previous session left off; if it does not
exist, start fresh. Follow `plans/.agents/executing.md`, "Executing one plan", for record pushes, resume check, and
closing.

## Execution mode

**No-workhorse mode** (explicitly selected for this plan). Do not send any unit of your own decomposition to a weaker
model or a lower effort than your own. Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at
any point; if `scode-galaxy-brain` is already active when this run starts, this explicit no-workhorse choice is the
instruction to stop it.

Same-model sub-agents at your own model and effort are allowed at your judgment when they help finish sooner without
costing quality (using separate worktrees or jj workspaces if concurrent writers might conflict, while you own the
`jjstack` stack and every PR). The sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires" (the resume
check, the cold reads of any Blocked question and of the delivery report, and the mandatory spec-compliance reviews at
steps 8 and 11 of `plans/.agents/executing.md`), are exempt from any restriction on delegation and run as fresh-context
read-only native sub-agents on your own model. The per-PR review gate keeps the exact model and effort demanded below,
and the scope reassessment review runs at your own model and effort. When a demanded model is unavailable natively, use
`$scode-harness-shellout` for launch mechanics.

## PR discipline

- Build a linear stack of reviewable draft PRs using the `jjstack` skill on top of `main@origin` (or the plan's own open
  `plan/acp-shift-click-tunnel/*` PRs when resuming, never another plan's PRs), per `plans/.agents/executing.md`,
  "Executing one plan".
- Name bookmarks `plan/acp-shift-click-tunnel/<nn>-<short-name>`.
- Keep every PR a **draft**; never mark a PR ready and never merge.
- Before every push of a plan bookmark, run `queue status` and confirm the line still carries your claim id, then push
  the records (`plan/acp-shift-click-tunnel` and `executor`) before pushing the bookmark (`plans/.agents/executing.md`,
  step 9).
- Restructure commits in the stack rather than stacking corrective commits on top, including any open PRs built by an
  earlier run of this plan.
- Never edit anything under `plans/` in code PRs.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", and "Tests and validation" (plus
  `.agents/validation.md` and `.agents/test-evidence.md`). Run `python3 -B scripts/spec-for check` before creating or
  updating any PR that edits a spec file or rule-ID citation.
- Remove the covered `TODO.md` entry in the last code PR.

## Review gate

Before finishing any PR in the stack, run an independent review with a **single fresh-context `gpt-6.2-sol` agent at
`high` reasoning effort** (explicit demand — never substitute a weaker model or lower effort; launch natively if
supported or via `$scode-harness-shellout` without hardcoding a CLI command here). Give the reviewer the full charter
below, the executing checkout root, the exact commit range or bookmark to review, and a private findings file in your
scratch directory; give it none of the executing session's conversation:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address every valid finding in the stack before moving on. Remember this gate runs **in addition to** the mandatory
spec-compliance review in `plans/.agents/executing.md`, steps 8 and 11.

## Resource watchdog

Right after the resume protocol and before any delegation or heavy build, start the `scode-build-goal` skill's resource
watchdog (`scripts/watchdog` next to `scode-build-goal`'s `SKILL.md`, resolved via `realpath`) to monitor memory and
disk for the rest of the run:

- **What it watches:** Status file at `farhelm-plan-acp-shift-click-tunnel-watchdog.json` in the parent directory of the
  executing checkout (never inside the `plan/acp-shift-click-tunnel` record directory, per
  `plans/.agents/outside-files.md`). Pass `--path` for the executing checkout root, `$HOME`, `/tmp`, the directory
  holding the status file, your scratch directory, and any worktree/build directory on another filesystem. Sampling
  interval: 60 seconds, with the script's default thresholds (disk under 5 GiB free or under 25% on volumes <20 GiB, or
  under 10% while <20 GiB; memory/cgroup under 10% available while <4 GiB).
- **Claude Code:** Run `watchdog observe --status <file>` under the Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor at the maximum 30-minute timeout; keep both
  in step and run `check` after re-arming.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first, then `watchdog sample ...`, as two separate
  runs via `skillette-codex-wake-on-exit`, then run `check`. On exit 10, acknowledge, re-arm observer (and restart
  sampler on `STALE`), run `check`, and act.
- **Verification:** Once per session before starting the real monitors, verify the delivery mechanism on throwaway
  status files in your scratch directory with `--interval 5` (`--synthetic-alert`, killing the sampler `pid`, and
  `--stall-after 2` for `STALE`), then stop the throwaway runs.
- **Fallback:** If the harness has neither mechanism or verification fails, log that, run `sample` as a plain background
  process, and rely on `watchdog check --status <file>` before every workload launch and at natural boundaries. Without
  `deno`, pause launches until installed.
- **Acting on it & lifecycle:** On `ALERT`/`WORSE` or failing `check`, pause launches, reclaim owned worktrees/caches,
  and resume only once `check` passes (or record as a blocker if nothing owned can free enough). On `STALE`/`ERROR`/dead
  sampler, stop any hung sampler (`pid` in status file) and restore monitoring before launching. Record handles, watched
  paths, and mechanism in `log.md`; stop owned monitors on close.

## Decision logging

Log consequential design or implementation decisions in `log.md` as they happen with a scannable `DECISION` label,
stating the alternatives considered and why you picked the chosen path.

## Unattended fallback

Resolve routine implementation forks within the agreed scope and log consequential ones as `DECISION`. Remove
unnecessary planner-invented machinery when the requested behavior and repository constraints still hold.

Never ask the maintainer anything in conversation — not a direct question, not a harness question tool prompt, not an
optional "want me to also…?" offer (`plans/AGENTS.md`, "Unattended means no questions"). Every fork either stays within
settled decisions and specs (decide, log as `DECISION`, carry on) or requires a decision only the maintainer can make (a
material scope expansion, weakened guarantee, omitted required behavior, or an unapproved change to a root product rule
or approval-conditioned rule), in which case push consistent work and **block** per `plans/.agents/executing.md`,
"Executing one plan", step 10. Things the maintainer should know and possible follow-ups go into the delivery report as
statements, never as questions or blocks.

## Done criterion

The goal is achieved when a linear stack of draft `plan/acp-shift-click-tunnel/*` PRs exists on top of `main@origin`,
every PR has passed its `gpt-6.2-sol` high review gate and the required validation, every planned spec edit and the
`TODO.md` removal are included, and the latest `## Decisions` entry (if any) is satisfied. Running the whole-stack
spec-compliance review and delivering the report are the executor's closing steps (`plans/.agents/executing.md`, steps
11–12), not part of this goal.

## Spec compliance

Execution must run the mandatory spec-compliance review (`.agents/spec-compliance-review.md`) on every PR that edits a
spec file and on the whole stack before delivery (`plans/.agents/executing.md`, steps 8 and 11). Any rule change not
listed under **Must change** below, if it needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need
the maintainer"), is a block (step 10).

### Must honor

- `R-KJ5VF` (`CONTRACT/global.md`): controls performing the same tunnel-open operation on the same session behave
  identically and share state across terminals and direct-agent transcripts.
- `R-0GZCQ` (`CONTRACT/global.md`): every failed tunnel read, consent save, open, or close surfaces a concrete,
  actionable error.
- `R-7RVP9` (`CONTRACT/global.md`) and `R-ZRGPV` (`CONTRACT/security.md`): localhost tunnels ride the existing
  helm-to-supervisor connection as a consented raw-TCP relay.
- `R-BN9KY` (`CONTRACT/global.md`): agent-printed URLs remain untrusted; validation, hover-visibility gating, and
  first-tunnel consent stay enforced.
- `R-RN9SB` (`CONTRACT/open-url-and-tunnels.md`): the tunnel offer covers `localhost`, `*.localhost`, `127.0.0.0/8`,
  `::1`, `0.0.0.0`, and `::` in remote sessions in the Mac app only, never local sessions or non-Mac apps.
- `R-NM54E`, `R-Z0J91`, `R-6D9A7`, `R-4BWD2` (`CONTRACT/open-url-and-tunnels.md`): first tunnel requires accepting the
  security warning, consent is a shared helm preference off until accepted, and revoking it closes existing tunnels.
- `R-QHW81`, `R-CBPTF`, `R-RNSFG`, `R-0FQEB`, `R-C5RDQ`, `R-PSNSB`, `R-6D18Q` (`CONTRACT/open-url-and-tunnels.md`): helm
  binds a kernel-chosen `127.0.0.1` port, rewrites and opens the URL natively, confines relays to loopback, and ties
  tunnel lifetime to the session, quit, or consent.
- `R-AJBAY`, `R-SGXW9`, `R-14Z7Z`, `R-Z7T07` (`CONTRACT/open-url-and-tunnels.md`): open tunnels appear in the shared
  top-row pill/list, and tunnel read/open/close failures show in a dismissible notice below the top row (not dismissed
  by list refresh, adding no permanent row).
- `R-GCBXV` (`CONTRACT/environments-containers.md`): container sessions count as remote for localhost tunnels even when
  hosted on the helm's own machine.
- `R-7RPY1` (`CONTRACT/terminal-links.md`), `R-E8249`, `R-5MHWF` (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`): a
  click or `Cmd-click` on a remote loopback link is refused with an explanation unless its hover disclosure was painted,
  fully visible, and uncovered at press.
- `R-2VP7A`, `R-Y6G4A` (`CONTRACT/terminal-links.md`): plain non-loopback web URLs open without a hover display, and
  dragging across a link never opens it or starts a tunnel.
- `R-TVR0D` (`CONTRACT/direct-agents.md`), `R-07RYQ` (`CONTRACT/security.md`), `R-67S0N`
  (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`), `R-7KPFS`, `R-BHA03`, `R-3K9DF`, `R-V21EK`, `R-N9C6S`
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): every host-supplied string in hints and notices renders through
  `HostText`/`HostSentence`.
- `R-CZFGC` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) and `R-WHJ9X` (`CONTRACT/session-view.md`): direct
  agent surface shares `Tunnels` with shell tabs and hides link and tunnel overlays while inert.
- `R-458GX`, `R-NGDBY` (`crates/gui/farhelm-grid-model/CONTRACT.md`): only http/https addresses admitted by `web_target`
  are actionable.
- `R-XVKZJ` (`crates/farhelm-helm/src/preferences/CONTRACT.md`): direct-agent transcript web links ignore
  `terminal_link_click` (`program_owns_clicks = false`).
- `R-4PRNS`, `R-JTDP4`, `R-Z5KZB` (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`): tunnel consent warning opens raised
  above the approval region with its veil below approval cards.
- `R-VZT7S`, `R-05VEM`, `R-6VNWV`, `R-YMWAA`, `R-056D0`, `R-GR4N4` (`crates/farhelm-helm/src/sessions/CONTRACT.md`):
  `Cmd-click` uses the direct session tunnel-open route with no agent-origin restriction and no URL logging.
- `R-4DGJ9` (`INTERNALS.md`), `R-4K6V3`, `R-8MRC4`, `R-G645K` (`crates/gui/INTERNALS.md`), `R-WKWRY`
  (`crates/INTERNALS.md`): record the superseding decision in `spec-lore/HISTORY.md`, keep docs reconciled, and keep GUI
  clippy bans green.

### Must change

1. **`R-EAST9`** (`CONTRACT/open-url-and-tunnels.md`) — **maintainer-approved at planning**
   - **Current text (summary):**
     `In the Mac app, a loopback link in a remote session's terminal offers Cmd-click to tunnel and open it; the hover names host and port, says a plain click opens on the Mac, and keeps any mismatch warning.`
   - **Approved new text (summary):**
     `In the Mac app, a loopback link in a remote session's terminal or directly integrated agent's transcript offers Cmd-click to tunnel and open it; the hover names host and port, says a plain click opens on the Mac, and keeps any mismatch warning.`
     (Detail unchanged; add the new `direct_agent/tests.rs` test(s) to `enforced_by`.)
2. **`R-Z6HX9`** (`CONTRACT/direct-agents.md`) — **maintainer-approved at planning** _(supersedes 2026-12-08 approval
   17; record in `spec-lore/HISTORY.md` per `R-4DGJ9`)_
   - **Current text (summary):**
     `The agent's replies render as styled monospace markdown with clickable web links and file paths, a web link opening on click, subject to hover disclosure (R-99F5K), whatever the terminals' web link choice, and copying copies what the surface shows.`
   - **Current text (detail excerpt):**
     `A web address opens on click with no confirmation, subject to hover disclosure (R-99F5K), whatever Settings' web link choice, which is about PTY terminals (R-VSRPH): there is no program here to pass a click to.`
   - **Approved new text (summary):**
     `The agent's replies render as styled monospace markdown with clickable web links and file paths, a web link opening on click (or through a tunnel on Cmd-click for a remote loopback link in the Mac app, per R-EAST9), subject to hover disclosure (R-99F5K), whatever the terminals' web link choice, and copying copies what the surface shows.`
   - **Approved new text (detail excerpt):** Update detail so plain click opens on this Mac with no confirmation subject
     to hover disclosure (`R-99F5K`), while macOS `Cmd-click` on a remote loopback link opens through a localhost tunnel
     with `R-Z0J91`'s first-tunnel consent.
3. **`R-99F5K`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) — **module contract edit (reconciled with
   approved `R-EAST9`/`R-Z6HX9`)**
   - **Current text (summary):**
     `In the Mac app, a loopback address in a remote session's transcript shows a hover naming its host and port and saying a click opens it on this Mac; a click, Cmd-click included, opens the address as printed, once that hover has been visible.`
   - **New text (summary):**
     `In the Mac app, a loopback address in a remote session's transcript shows the terminal's tunnel hover naming its host and port; once that hover has been visible, Cmd-click opens it through a localhost tunnel and a plain click (or Cmd with other modifiers) opens it on this Mac as printed.`
     (Update detail for `Tunnels::hint`, `Tunnels::open` with `R-Z0J91` consent, `tunnels::notice_line` overlay per
     `R-14Z7Z`, and updated `enforced_by` tests.)
4. **`R-NFHM0`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`) — **module internals edit**
   - **Current text (detail excerpt):** names `Tunnels::port_hint`, "saying a click opens it on this Mac", and "no
     modifier changes what it opens, and nothing here calls `Tunnels::open`."
   - **New text (detail excerpt):** update paragraph 4 to name `Tunnels::hint` (`program_owns_clicks = false`),
     `shown.hint` comparison in `place_disclosure`, `tunnels::is_open_gesture` invoking `Tunnels::open` on macOS
     `Cmd-click` after the hover visibility guard, plain/other-modifier clicks opening the URL via `cx.open_url`, and
     `tunnels::notice_line` stacked in the top overlay (hidden while inert); update `enforced_by`.

### Concern answers

- **`R-3BX7G` (supervisor wire):** No — reuses existing helm `/api/sessions/{id}/tunnels` and `/tunnels/open`.
- **`R-6D400` (terminal/agent host wire):** No.
- **`R-RDJKN` (release site / web):** No — docs page update only (`work-in-a-session.mdx`).
- **`R-ZM4W8` (persisted state):** No — reuses existing `preferences.tunnel_consent` without schema or default changes.
- **`R-QMPWJ` (running sessions):** No.
- **`R-C5698` (installer / updater layout):** No.
- **Path-independent checklist:**
  - Wire/persisted/snapshot format: No.
  - Restart survival / running session after update: No.
  - Installer/updater/Mac bundle/release site: No.
  - Agent CLI surface / terminal agent view: No.
  - Outbound connection / credential / trust decision / destructive action: **Yes** (routed via `direct_agent` and
    `terminal` manifests) — extends the user-triggered localhost tunnel gesture (crossing the browser `127.0.0.1` trust
    boundary) to direct-agent transcripts on macOS; opened `CONTRACT/open-url-and-tunnels.md`, `CONTRACT/security.md`,
    `CONTRACT/terminal-links.md`, `CONTRACT/direct-agents.md`, and `crates/farhelm-helm/src/sessions/CONTRACT.md`.
  - Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": No — applies uniformly to all directly
    integrated agents via `DirectAgentView`.

## Release note

No release note needed.
