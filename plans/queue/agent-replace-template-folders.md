# Resolve differently spelled template folders on the host in `farhelm agent replace`

## Goal

Update `farhelm agent replace` so that when a launch template specifies a folder spelled differently from the session's
listed `cwd` (such as `~/src/proj` or a symlink path), Farhelm asks the target host whether the template's folder
resolves to the session's verified folder and accepts the template when it matches. Keep refusing templates that point
to a genuinely different or unresolvable folder, another host, a managed checkout repository, or a
recipe/sandbox/container. Also fix the refusal wording so it no longer claims all of a template's other choices can be
passed as CLI flags (which is false for custom permission flags). Leave the desktop app's **Replace with…** and
**Restart with…** dialogs (`crates/gui/farhelm-gui/src/templates/apply.rs`, `R-JCMPE`) unchanged.

### Acceptance criteria

- When `farhelm agent replace --session <id> --template <name>` names a template with a folder destination:
  - Cheap destination checks run synchronously first: confinement inside a session-owned environment, destination flags
    on `edits`, `TemplateDestination::Github`, `launch_target` (recipe/sandbox/container), and template `host` mismatch
    against `claim.identity` keep their existing immediate refusal behavior before any host folder lookup.
  - A non-empty folder matching `shown.cwd` verbatim (ignoring trailing slashes, guarding empty template folder `""`
    against `shown.cwd == "/"`) continues to be accepted without an extra host lookup.
  - Differently spelled template folders are deferred until right after `resolve_replacement`'s existing `shown.cwd`
    canonicalization and `shown.canonical_cwd` drift check (`ErrorKind::Conflict`), sharing **one** `HOST_REPLY_BOUND`
    deadline via `sessions::within_host_read_bound_until(deadline, ...)` across `shown.cwd` and all deferred
    template-folder lookups (staying well inside the relay's 30 s budget, `R-06PFW`, `R-87DJZ`, `R-AWNXH`).
  - Each deferred template folder is resolved on the target host via `client.canonical_launch_directory(path)`
    (`BrowseDirectory` with `membership_only: true`, which expands `~` and canonicalizes symlinks), wrapped in
    `.context(ReadOnlyPhase("checking the template folder for replacement"))`.
  - If the resolved canonical path equals the session's verified canonical folder `cwd`, the template is accepted. The
    replacement launch still runs in the session's verified `cwd`.
  - If the resolved canonical path differs from `cwd`, the request is refused before approval
    (`ErrorKind::InvalidRequest`) via `replacement_template_refusal(name)`.
  - Error classification for template-folder lookups (`R-R73TB`, `R-0GZCQ`, `R-V6QWK`, `R-8K281`, `R-V1P6N`, `R-A9P49`,
    `R-56C4C`):
    - Translate **only** `SupervisorError` where `origin() == ErrorOrigin::SupervisorReply` and
      `matches!(kind(), ErrorKind::InvalidRequest | ErrorKind::NotFound)` into an `ErrorKind::InvalidRequest` refusal
      naming the template **and preserving the host's concrete reason** (e.g. no `HOME`, `~user`, missing directory,
      permission error), recording the case-by-case translation rationale in an inline comment (`R-R73TB`).
    - Propagate `SupervisorTransportError` unchanged (`NotSent`/`SentUnanswered` → retry-safe `Unavailable` via
      `ReadOnlyPhase`; `SentWrongReply`/`SentInvalidReply` → `Internal`), and propagate supervisor `Unavailable` (busy,
      `R-V1P6N`) and `Internal` (`DIRECTORY_BROWSE_TIMEOUT`) unchanged.
    - Translate a helm-origin `within_host_read_bound_until` `ErrorKind::Timeout` (`ErrorOrigin::Helm`) in a
      `ReadOnlyPhase` (for both `shown.cwd` and deferred template-folder lookups — either in
      `agent_requests::outcome_of` for `ReadOnlyPhase` + helm-origin `Timeout`, or in `resolve_replacement`'s
      folder-lookup helper) to `ErrorKind::Unavailable` while preserving the
      `"the host did not answer within ... seconds"` message and adding no `AGENT_MUTATION_UNKNOWN_REMEDY`, with an
      inline `R-R73TB` rationale explaining that `sessions::within_host_read_bound_until`'s `Timeout` is the HTTP 504
      launcher read bound and on a pre-approval read-only agent phase nothing was mutated (`R-8K281`, `R-56C4C`,
      `R-V6QWK`).
- Extract a private `replacement_template_refusal(name: &str)` helper for mismatched template
  host/folder/checkout/recipe refusals, removing both the obsolete
  `"or spells this session's folder differently from farhelm agent sessions"` clause and the inaccurate advice telling
  agents to pass all other template choices as launch flags (noting that custom permission flags cannot be passed as CLI
  flags, or advising agents to omit the template when custom permissions aren't needed, or use a template for this host
  and folder).
- `CONTRACT/agent-cli-launch.md` (`R-NSDWM` summary, detail, and `enforced_by`), `spec-lore/HISTORY.md` (dated
  `2027-01-01 (R-NSDWM)` confirmation entry under `## Replacing another session from the agent CLI`),
  `crates/farhelm-helm/src/agent_requests/CONTRACT.md` (remove `"R-JCMPE"` from `implements_rules` and add `"R-V1P6N"`
  to `implements_rules`), and the stale docstring in `crates/farhelm-helm/src/agent_requests.rs` (citing `R-NSDWM` /
  `R-FEC0R` / `R-A9P49` instead of `R-JCMPE`) are updated together.
- Desktop GUI **Replace with…** and **Restart with…** (`crates/gui/farhelm-gui/src/templates/apply.rs`, `R-JCMPE`) are
  left unchanged. `crates/farhelm/src/agent_instructions.rs` is left unchanged (line 316 already states accurately that
  a template can repeat the host and folder without implying literal spelling).
- Comprehensive unit/helm tests in `crates/farhelm-helm/src/agent_requests.rs` cover:
  - `~/...` acceptance (including a template carrying custom permission flags);
  - symlink path acceptance;
  - empty template folder `""` vs `shown.cwd == "/"` refusal;
  - genuinely different folder refusal and updated refusal wording;
  - host `InvalidRequest` / `NotFound` refusal on template lookup (verifying template name AND host's concrete reason
    are preserved in the `InvalidRequest` refusal);
  - supervisor `Unavailable` / `Internal`, transport failure (`NotSent`/`SentUnanswered` → `Unavailable`;
    `SentWrongReply`/`SentInvalidReply` → `Internal`), and shared read-bound `Timeout` (both on `shown.cwd` and on a
    deferred template-folder lookup returning `Unavailable` without `AGENT_MUTATION_UNKNOWN_REMEDY`);
  - `shown.canonical_cwd` drift refusal (`Conflict`);
  - stacked templates (one matching + one mismatching).
- The PR removes this plan's covered entry from `TODO.md`.

## Decisions already made

- **Scope to `farhelm agent replace` only; leave GUI forms unchanged (maintainer adopted council confident Q2,
  2027-01-01).** Reuse the target host's canonical launch directory lookup (`client.canonical_launch_directory`) in
  `resolve_replacement` so `~` and symlink templates work with `farhelm agent replace` without touching synchronous GUI
  template application (`crates/gui/farhelm-gui/src/templates/apply.rs`, `R-JCMPE`).
- **Fix refusal wording for custom permissions (maintainer adopted council confident Q2, 2027-01-01).** Stop advising
  agents to pass custom permission flags as CLI flags when a template is refused.
- **Per-PR code reviewer (maintainer planning-page answer, 2027-01-01).** Option 1: Opus high single fresh-context
  reviewer.
- **No protocol bump needed.** `client.canonical_launch_directory` already uses the existing
  `ControlMsg::BrowseDirectory` (`membership_only: true`) RPC already called by `resolve_replacement`.
- **Scope exclusions.** Do not change `crates/gui/farhelm-gui/src/templates/apply.rs` or `R-JCMPE`. Do not edit
  `crates/farhelm/src/agent_instructions.rs` or `website/src/content/docs/` (`website/AGENTS.md`, "Regular changes do
  not edit docs pages").

## Implementation outline and requirement sources

### Requirement sources

- **Maintainer request and decisions:** Adopt `agent-replace` council Q2 (2027-01-01): host-resolve differently spelled
  template folders (`~`, symlinks) in `farhelm agent replace`, keep refusing genuinely different or unresolvable
  folders, fix refusal advice regarding custom permission flags, and leave GUI **Replace with…** and **Restart with…**
  dialogs unchanged.
- **Binding repository constraints:**
  - `CONTRACT/agent-cli-launch.md` `R-NSDWM` (Replace destination rules and `canonical_cwd` drift check);
  - `CONTRACT/sessions-lifecycle.md` `R-JCMPE`, `R-8885F` (desktop app **Replace with…** and **Restart with…** retain
    literal folder comparison);
  - `CONTRACT/launcher-flow.md` `R-FEC0R`, `R-A9P49` (canonical folder resolution and actionable directory errors on the
    target host);
  - `CONTRACT/global.md` `R-GKP1N`, `R-0GZCQ`, `R-BN9KY` (symlinks supported, bind mounts and hard links out of scope,
    never hide underlying reasons, untrusted supervisor replies);
  - `INTERNALS.md` `R-R73TB`, `R-SMCM7`, `R-4DGJ9` (structured error classification with inline rationale, record
    maintainer confirmations in history, reconcile affected contracts);
  - `crates/farhelm-helm/src/agent_requests/CONTRACT.md` `R-V6QWK`, `R-P0J9P`, `R-24Q9F`, `R-1QASV` (read-only phase
    error classification, confinement, CLI refusal wording);
  - `crates/SHARED/agent-relay.md` `R-8K281`, `R-56C4C`, `R-87DJZ`, `R-AWNXH`, `R-6DFVM`, `R-9972H` (agent-relay error
    taxonomy, 30 s budget, refusal escaping/bounds, phase rule);
  - `crates/farhelm-helm/src/sessions/CONTRACT.md` `R-06PFW`, `R-A280D`, `R-VG5KV` (shared `HOST_REPLY_BOUND` read
    deadline via `within_host_read_bound_until`, `BrowseDirectory { membership_only: true }`, REST Replace unchanged);
  - `CONTRACT/host-operation-waits.md` `R-V1P6N` (preserve supervisor busy `Unavailable` refusals unchanged);
  - `.agents/user-facing-text-review.md` (mandatory step-11 review for changed CLI refusal wording).
- **Planner-proposed implementation choices:**
  - Keep `check_replacement_destination` synchronous in `crates/farhelm-helm/src/agent_requests.rs`, returning
    `Result<Vec<(String, String)>, ApiError>` of deferred `(template_name, path)` pairs for non-matching template
    folders after all cheap synchronous checks pass (confinement, `edits` destination flags, `Github`, `launch_target`,
    `host` mismatch) and after the guarded trailing-slash fast path (`!path.is_empty()` before trimming trailing slashes
    so `""` never matches `"/"`).
  - Leave `agent_launch::resolve`, `yolo_guard::check_agent_wrapper`, `normalize_launch_workspace_trust`, and
    `resolve_replacement`'s existing single `shown.cwd` resolution + `shown.canonical_cwd` drift check in their current
    order — no early `shown.cwd` resolution and no `cached_cwd`.
  - Compute `let deadline = tokio::time::Instant::now() + HOST_REPLY_BOUND;` once before resolving `shown.cwd` via
    `sessions::within_host_read_bound_until(deadline, ...)` and reuse that same `deadline` for every deferred template
    folder lookup right after the `shown.canonical_cwd` drift check (optionally skipping already-verified identical path
    strings with a tiny local `HashSet`).
  - Extract a private `replacement_template_refusal(name: &str)` helper and a tiny helper translating only
    `ErrorOrigin::SupervisorReply` + `InvalidRequest | NotFound` into an `InvalidRequest` naming the template and
    preserving the host's concrete error message. Explicitly translate helm-origin `within_host_read_bound_until`
    `ErrorKind::Timeout` (`ErrorOrigin::Helm`) in a `ReadOnlyPhase` to `ErrorKind::Unavailable` (preserving the timeout
    message, no `AGENT_MUTATION_UNKNOWN_REMEDY`, inline `R-R73TB` rationale), since `transport_outcome` intercepts only
    `SupervisorTransportError` and propagating `SupervisorError::helm(Timeout)` unchanged would leak
    `ErrorKind::Timeout` on both `shown.cwd` and template-folder lookups.
  - **PR slicing (1 PR):**
    1. `plan/agent-replace-template-folders/01-host-resolve-template-folders`: update
       `crates/farhelm-helm/src/agent_requests.rs` (implementation, updated refusal wording, docstring citation, and
       unit tests), `crates/farhelm-helm/src/agent_requests/CONTRACT.md` (remove `"R-JCMPE"` from `implements_rules` and
       add `"R-V1P6N"` to `implements_rules`), `CONTRACT/agent-cli-launch.md` (`R-NSDWM` summary, detail, and
       `enforced_by`), `spec-lore/HISTORY.md` (`2027-01-01 (R-NSDWM)` entry), `releasing/changelog.d/agent-replace.md`
       (amend unreleased fragment if appropriate), and remove the covered `TODO.md` entry.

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
  `cargo xtask records path plan/agent-replace-template-folders` (`log.md` there, plus `notes/`). Follow
  `agent-resumeable` semantics and `plans/.agents/executing.md` step 7 on resume.
- **Execution mode:** No-workhorse mode. Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at
  any point (if galaxy-brain is already active, stop it). Same-model sub-agents at your own model and effort are allowed
  at your judgment (with separate worktrees/jj workspaces if concurrent writers would conflict). The sub-agents required
  by `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads, spec-compliance review, user-facing
  text review) are exempt and always run.
- **PR discipline:** Linear `jjstack` stack based on step 6's `main@origin` (do not rebase mid-stack or before delivery;
  leave rebasing to the landing monitor). Bookmarks: `plan/agent-replace-template-folders/<nn>-<short-name>`. Keep all
  PRs as drafts; never mark ready or merge. Restructure a PR in place instead of stacking fixups on top. Never edit
  `plans/` or user-facing docs under `website/src/content/docs/` (`website/AGENTS.md`, "Regular changes do not edit docs
  pages"). Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", and "Tests and validation".
- **Review gate:** Before finishing each PR, delegate an independent fresh-context code review at **opus high** (via
  native sub-agent or `scode-harness-shellout`) using this charter: review the PR's changes for general correctness
  (bugs, unhandled cases, broken invariants, wrong behavior against the goal's acceptance criteria), design (whether the
  shape of the change fits the codebase and the goal, and whether a simpler shape would), and idiomatic code for the
  languages involved; report findings to a named file in your scratch directory, most severe first, with the file,
  quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state. Address findings before moving
  on.
- **Resource watchdog:** Start the `scode-build-goal` watchdog (`scripts/watchdog`) watching the executing checkout
  root, home directory, `/tmp`, the status file's directory, and your scratch directory, with status file
  `farhelm-plan-agent-replace-template-folders-watchdog.json` in the parent directory of the executing checkout (never
  inside the record directory).
- **Decision logging:** Log consequential implementation choices as `DECISION` in the plan's working log.
- **Unattended fallback:** Never ask the maintainer anything in conversation, not even an optional question or offer
  (`plans/AGENTS.md`, "Unattended means no questions"). Resolve routine forks within scope and log as `DECISION`; if a
  decision only the maintainer can make arises (such as an unlisted category 1/2 spec change), block per
  `plans/.agents/executing.md` step 10. Things to know and possible follow-ups go in the delivery report.
- **Done criterion:** Every PR in the stack exists as a draft, has passed its review gate, validation, step 11
  whole-stack spec-compliance review, and step 11 user-facing text review (since CLI refusal wording changes), and
  satisfies the latest `## Decisions` entry. Deliver the report per `plans/.agents/executing.md` step 11.

## Spec compliance

Reviewed at planning against
`scripts/spec-for crates/farhelm-helm/src/agent_requests.rs crates/farhelm-helm/src/agent_requests/CONTRACT.md CONTRACT/agent-cli-launch.md spec-lore/HISTORY.md`.

### Must honor

- `CONTRACT/agent-cli-launch.md` `R-NSDWM`: Replace keeps host, folder, and checkout; refuses templates naming another
  host, a genuinely different or unresolvable folder, a repository, or a recipe; refuses before approval if the
  session's folder drifted from `shown.canonical_cwd`.
- `CONTRACT/sessions-lifecycle.md` `R-JCMPE`, `R-8885F`: Desktop app's **Replace with…** and **Restart with…** retain
  literal folder comparison (unchanged by this plan).
- `CONTRACT/launcher-flow.md` `R-FEC0R`, `R-A9P49`: Target host resolves `~` (against supervisor `HOME`, refusing
  `~user` and missing `HOME`) and symlinks to the canonical launch directory; Replace pins the verified canonical folder
  before approval.
- `CONTRACT/global.md` `R-GKP1N`, `R-0GZCQ`, `R-BN9KY`: Canonical symlink comparison (bind mounts and hard links
  unsupported); preserve concrete actionable host reasons when refusing unresolvable folders; treat supervisor replies
  as untrusted without moving the launch off the verified `cwd`.
- `INTERNALS.md` `R-R73TB`, `R-SMCM7`, `R-4DGJ9`: Record case-by-case rationale inline wherever error codes cross
  abstraction levels (both supervisor-reply `InvalidRequest`/`NotFound` → template refusal and helm-origin read-bound
  `Timeout` in `ReadOnlyPhase` → `Unavailable`), and record the dated `2027-01-01 (R-NSDWM)` maintainer confirmation in
  `spec-lore/HISTORY.md`.
- `crates/farhelm-helm/src/agent_requests/CONTRACT.md` `R-V6QWK`, `R-P0J9P`, `R-24Q9F`, `R-1QASV`: Confinement and
  outside-environment refusals run before any host lookup or approval card; read-only phase failures use retry-safe
  listing error vocabulary; CLI refusals stay in command-line terms without falsely advising custom permission flags as
  CLI flags.
- `crates/SHARED/agent-relay.md` `R-8K281`, `R-56C4C`, `R-87DJZ`, `R-AWNXH`, `R-6DFVM`, `R-9972H`: Read-only phase
  transport drops (`NotSent`/`SentUnanswered`) and read-bound timeouts report `ErrorKind::Unavailable` (without
  `AGENT_MUTATION_UNKNOWN_REMEDY`), protocol errors (`SentWrongReply`/`SentInvalidReply`) report `Internal`, and all
  lookups share one 20 s `HOST_REPLY_BOUND` deadline inside the relay's 30 s budget.
- `crates/farhelm-helm/src/sessions/CONTRACT.md` `R-06PFW`, `R-A280D`, `R-VG5KV`: Share one `HOST_REPLY_BOUND` deadline
  via `within_host_read_bound_until` using `BrowseDirectory { membership_only: true }`; leave REST `Replace with`
  unchanged.
- `CONTRACT/host-operation-waits.md` `R-V1P6N`: Preserve supervisor busy (`Unavailable`) refusals unchanged rather than
  collapsing them into `InvalidRequest`.

### Must change

- `CONTRACT/agent-cli-launch.md` (`R-NSDWM` summary, detail, and `enforced_by`, follows directly from the settled
  maintainer decision on 2027-01-01):
  - Current summary sentence:
    `A template may repeat the folder and, outside a session-owned sandbox or container, the host. One that names another, or any repository or recipe, is refused, because those ask for a new checkout or environment.`
  - Planned summary sentence:
    `A template may repeat the folder (as written ignoring trailing slashes, or resolving to the session's verified canonical folder on the host) and, outside a session-owned sandbox or container, the host. One that names another or unresolvable folder, or any repository or recipe, is refused.`
  - Current detail sentence: `A template's folder is compared as written, ignoring trailing slashes (R-JCMPE).`
  - Planned detail sentence: A template's folder is accepted when it matches the session's folder as written (ignoring
    trailing slashes, excluding an empty path) or when the target host resolves it to the session's verified canonical
    folder (expanding `~` and symlinks within the same host read bound); genuinely different or unresolvable template
    folders are refused, preserving the host's reason on an unresolvable path (R-FEC0R, R-A9P49). The desktop app's
    Replace with… and Restart with… forms keep R-JCMPE's literal comparison.
  - Step: updated in PR 1 alongside `crates/farhelm-helm/src/agent_requests.rs`, `enforced_by` test references, and a
    `2027-01-01 (R-NSDWM)` confirmation entry under `## Replacing another session from the agent CLI` in
    `spec-lore/HISTORY.md`.
- `crates/farhelm-helm/src/agent_requests/CONTRACT.md` (manifest honesty, follows directly from leaving `R-JCMPE` to the
  desktop app and pinning `R-V1P6N` for supervisor busy refusals):
  - Current: `implements_rules` includes `"R-JCMPE"` and omits `"R-V1P6N"`.
  - Planned: remove `"R-JCMPE"` from `implements_rules`, add `"R-V1P6N"` to `implements_rules`, and update the stale
    `R-JCMPE` comment in `crates/farhelm-helm/src/agent_requests.rs` to cite `R-NSDWM` / `R-FEC0R` / `R-A9P49`.
  - Step: updated in PR 1.

### Planning checklist of concerns

- `R-3BX7G` (helm–supervisor wire): No — reuses existing `ControlMsg::BrowseDirectory { membership_only: true }` via
  `client.canonical_launch_directory`.
- `R-6D400` (terminal/agent host protocol & checkpoints): No.
- `R-RDJKN` (release site / feedback endpoint): No.
- `R-ZM4W8` (persisted state / restarts): No.
- `R-QMPWJ` (older sessions / resumed conversations): Yes (`SHARED/running-sessions.md` opened) — older sessions without
  `canonical_cwd` continue using what `shown.cwd` resolves to now, and template resolution compares against that exact
  resolved `cwd`; no existing accepted spelling is retired (`R-ZD671`, `R-V6CP2`).
- `R-C5698` (installer / updater / release bundle): No.
- Path-independent concerns:
  - CLI surface agents are taught: Yes (`crates/farhelm/src/agent/CONTRACT.md` opened) — only widens accepted template
    folders (`~` and symlinks pointing to the same canonical folder) and corrects inaccurate refusal wording; no flags,
    output formats, or `agent_instructions.rs` prose change.
  - Outbound connections / credentials / trust / destructive actions: Yes (`CONTRACT/agent-cli-launch.md`,
    `CONTRACT/destructive-consent.md`, `crates/farhelm-helm/src/agent_requests/CONTRACT.md` opened) — approval card and
    deletion/confinement guards are unchanged; accepting a matching template folder never moves the replacement out of
    the session's verified `cwd` and never bypasses workspace-trust or YOLO checks.
  - Per-harness/per-provider dispatch outside mapped places: No.
  - Short UI operations: Not applicable (no desktop UI changes).

Execution-time spec-compliance review runs once for the whole stack at `plans/.agents/executing.md` step 11, governed by
`.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed above that needs the maintainer
(`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a block. Verified local text and spec
corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
