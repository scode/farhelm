# Goal: Remove OAuth credential shipping (`remove-oauth-credential-shipping`)

## Source and intent

Original `TODO.md` entry (`## Immediate`):

> **Remove support for shipping OAuth credentials onto hosts.** Remove any support for shipping OAuth credentials onto
> hosts. For TOS reasons. For now, the only kind of support for automatic authentication setup we provide is the port
> forwarding when the user uses an API.

Additional instruction from the maintainer when selecting this entry:

> This must also include an explicit spec statement that we cannot ship OAuth credentials on behalf of the user for
> terms of service reasons without the explicit Decision being made with a human in the loop.

### Goal and acceptance criteria

Remove all support for storing and shipping vendor OAuth / consumer subscription credentials (`ClaudeLogin` /
`claude setup-token` and `CodexLogin` / `~/.codex/auth.json`, and recipe `Subscription` mode) across the desktop GUI,
protocol types, helm store, credential catalog, recipe validation, and host credential delivery, while keeping API
endpoint mode, recipe outbound port forwarding, GitHub tokens, and the Tensorlake API key intact.

Done when:

1. Users can no longer add, store, edit, select, or deliver Claude Code or Codex subscription logins anywhere in the
   GUI, REST API, recipes, or host provisioning.
2. Upgrading an existing helm database (schema 106 → 107) transactionally deletes stored `claude_login` and
   `codex_login` catalog rows, strips `claude_login_credential` and `codex_login_credential` from saved recipe JSON
   (switching affected agents to `None` without changing snapshots), clears `$.codex_auth` and `$.claude_environment`
   `Subscription` delivery stamps so connected hosts remove `CLAUDE_CODE_OAUTH_TOKEN` from Farhelm's private
   `agent-credentials` file on next connect, preserves one-time legacy `~/.claude/settings.json` cleanup by converting
   `$.claude` `Subscription` stamps to `Absent`, and leaves any previously delivered `~/.codex/auth.json` untouched on
   existing hosts.
3. The module spec tree carries the approved prohibition on storing or shipping vendor OAuth / consumer subscription
   credentials without an explicit human-in-the-loop maintainer decision (authoritative in `CONTRACT/global.md` and
   cross-referenced in `CONTRACT/environments-credentials.md`, `CONTRACT/harness-claude.md`, and
   `CONTRACT/harness-codex.md`), the approved upgrade promise, and every approved product/shared/module contract edit
   and retirement in the PR whose code changes that behavior.
4. `website/src/content/docs/docs/using/tensorlake-sandboxes.md`, `website/src/content/docs/docs/using/settings.md`, and
   `website/src/content/docs/docs/agents/containerized-sessions.md` no longer describe agent subscription logins or
   Subscription mode.
5. `settings-credential-editor` visual golden is retargeted to the API endpoint / GitHub token editor, and all
   `enforced_by` test citations resolve cleanly under `python3 -B scripts/spec-for check`.
6. The covered `## Immediate` TODO entry is removed, and the overlapping `## Tensorlake` → `### v1` → `#### Wave 5` TODO
   entry is rewritten to focus on API forwarding / tunnel setup instead of Codex Subscription.

## Requirement sources and settled decisions

Keep these three sources distinct while executing:

1. **Maintainer request and settled decisions** (do not silently reverse):
   - **Scope:** Remove only OAuth/subscription shipping (`ClaudeLogin`, `CodexLogin`, `AgentMode::Subscription`). Keep
     API endpoint mode (`AgentMode::Endpoint`, `CredentialKind::EndpointToken` — Claude `ANTHROPIC_BASE_URL` /
     `ANTHROPIC_AUTH_TOKEN`, Codex `farhelm` provider + optional `FARHELM_CODEX_ENDPOINT_TOKEN`), recipe outbound port
     forwarding (`Recipe::tunnels`), GitHub tokens (`CredentialKind::GithubToken`), Tensorlake API key, Claude first-run
     onboarding and disposable home-trust seeding (`~/.claude.json`), and one-time legacy `~/.claude/settings.json`
     cleanup (still clearing `CLAUDE_CODE_OAUTH_TOKEN` on previously stamped hosts).
   - **Schema 106 → 107 upgrade behavior:** Approved destructive migration deleting `claude_login` and `codex_login`
     rows, stripping login fields from `tensorlake_recipes.spec_json` (leaving `state_json`, endpoints, GitHub tokens,
     and tunnels intact), resetting `$.claude_environment` `Subscription` → `null` and `$.claude` `Subscription` →
     `Absent` (and defensively scrubbing any `Subscription` in `$.codex` / `$.codex_environment`), dropping
     `$.codex_auth`, and leaving previously delivered `~/.codex/auth.json` untouched on existing hosts until signed out
     in Codex.
   - **New TOS / human-in-the-loop product rule:** Approved wording placed authoritatively in `CONTRACT/global.md` and
     cross-referenced in `CONTRACT/environments-credentials.md` (plus pointers in `CONTRACT/harness-claude.md` and
     `CONTRACT/harness-codex.md`). Exact approved text is in `## Spec compliance`.
   - **New upgrade promise and `R-AMAJ9`:** Add the approved schema 107 upgrade rule in
     `CONTRACT/environments-credentials.md` and retire `R-AMAJ9` in `spec-lore/HISTORY.md`.
   - **Product rule edits and retirements:** Approved across `CONTRACT/environments-credentials.md`,
     `CONTRACT/environments-recipes.md`, `CONTRACT/tensorlake-hosts.md`, `CONTRACT/harness-codex.md`,
     `CONTRACT/harness-claude.md` (`R-BEPWX`, maintainer-confirmed 2026-12-08), and
     `CONTRACT/environments-containers.md` (`R-CEJ97`, maintainer-confirmed 2026-09-07). Exact approved wording is in
     `## Spec compliance`.
   - **Wave 5 TODO entry:** Rewrite the `#### Wave 5 — Credentials (completes v1)` entry in `TODO.md` to focus on API
     forwarding / tunnel setup (confirmed not covered by Waves 0–4).
   - **Visual golden:** Retarget `settings-credential-editor` to the API endpoint / GitHub token editor.
   - **Review gate:** Fresh-context Opus 5.5 agent at high effort with the general review charter below.
2. **Binding repository constraints:**
   - `AGENTS.md` ("The live install is off-limits", "Code rules", "Conventional Commits", "Changelog fragments",
     "TODO.md and FLAKES.md", "Tests and validation"), `plans/AGENTS.md` ("Unattended means no questions", "Public-repo
     hygiene", "Editing rules"), `plans/.agents/executing.md` ("Executing one plan"),
     `.agents/spec-compliance-review.md`, `.agents/validation.md`, `.agents/test-evidence.md`,
     `.agents/test-authoring.md` (apply to all test/fixture changes and pass verbatim to the reviewer),
     `website/AGENTS.md` (incidental docs edits in an unattended run start no preview server and name the changed
     pages), and `R-48XTJ` / `R-RVEBF` / `R-7NVTN` / `R-AHMF8` / `R-W79B6`.
3. **Planner-proposed implementation choices** (changeable with logged `DECISION` if a simpler equivalent preserves all
   requirements and constraints):
   - Consumer-first **2-PR stack** (PR 1 GUI + goldens + UI/settings specs; PR 2 proto + schema 107 + helm delivery +
     remaining specs + website docs + TODO) so every commit in the stack compiles and passes tests independently and
     Schema 107 lands atomically with removing `EndpointStamp::Subscription` and
     `CredentialKind::{ClaudeLogin, CodexLogin}`.
   - Inline SQLite JSON rewrite (`json_remove` / `json_set` with `json_valid` guards, matching schema 75 → 76 and 77 →
     78 in `crates/farhelm-helm/src/store.rs`) rather than a Rust JSON-deserialization migration helper.
   - Keeping `AgentMode` (`None | Endpoint`) as an enum, `EndpointStamp::Absent` (required by `R-Q15H7` and Schema 107),
     `check_secret(kind, secret)`'s exhaustive `match kind`, and `BODY_LIMIT = 512 * 1024` (updating its stale comment).
   - Leaving historical `docs/gpui/parity/settings-and-hosts.md` untouched (parity record against a reference commit).

## Implementation outline

Existing mechanisms reused:

- `crates/farhelm-helm/src/store.rs` `migrate()` transaction and inline SQLite `json_remove`/`json_set`/`json_valid`
  migration pattern (schema 75 → 76 and 77 → 78) plus `PRAGMA user_version = 106` rewind test helper.
- `crates/farhelm-helm/src/provisioning/credential_delivery.rs` connect-time reconciliation (`R-3TB7V`, `R-Q15H7`,
  empty-snapshot unlink in `R-EWAC4`) and `Fixture::with_store` in `credential_delivery_tests.rs`.
- Existing credential and delivery tests (`recreated_endpoint_names_do_not_match_a_previous_delivery`,
  `credentials_tests.rs`, `credential_delivery_tests.rs`) retargeted in place for updated `enforced_by` citations rather
  than building parallel fixtures.

### PR 1 — `plan/remove-oauth-credential-shipping/01-gui-remove-oauth`

Remove OAuth / subscription UI from Settings and Recipes, retarget goldens, and update UI/settings specs and manifests
so PR 1 compiles and passes all tests against the still-present proto fields/variants:

- `crates/gui/farhelm-gui/src/settings/credentials.rs` & `credentials/editor.rs`:
  - Remove the Agent subscription logins list (`LISTS` becomes 2 lists: GitHub tokens, API endpoint tokens; consider
    collapsing vestigial `Group(usize)` into `CredentialKind` if clean).
  - Remove the agent login editor (`Choose file…`, `Clear`, `auth.json` textarea, Claude/Codex radio group, Claude
    setup-token and Codex rotating-token copy), plus dead file-picker helpers (`read_login()`, `ChosenLogin`,
    `choosing: Option<Task<()>>`, `PathPromptOptions` import).
  - Shrink `EditVersion::Credential` / `Editor::edit_revision` (`settings/editing.rs` and `credentials/editor.rs`) from
    the 5-tuple to `(u64, String)` (`(self.secret.edit_revision(), self.name(cx))`) and drop the unused `CredentialKind`
    import from `settings/editing.rs`.
  - Keep ~5 lines of temporary compatibility in PR 1 while `farhelm-proto` still carries the old variants/fields
    (ignoring `ClaudeLogin | CodexLogin` in `credentials.rs`/`editor.rs`, sending `None` for the recipe login fields in
    `recipes/draft.rs`); PR 2 removes those lines.
- `crates/gui/farhelm-gui/src/settings/recipes/{draft.rs,editor.rs,editor/credentials.rs}`:
  - Remove `AgentMode::Subscription`, `Pick::Login`, `login`/`login_id`/`login_kind`/`login_missing` from `AgentWords`,
    `login: String` from `AgentChoice` and `AgentDraft`; simplify `Agent::of` to `(&EndpointDraft, AgentMode)` and
    `draft.rs::mode()` to `bool -> AgentMode`; strip Subscription / `claude setup-token` / `auth.json` prose from
    `AgentWords.help`. Leave `None | API endpoint`.
- Delete `crates/gui/farhelm-gui/tests/fixtures/credentials/example-auth.json`.
- Update goldens and scene metadata: retarget `settings-credential-editor` in
  `crates/gui/farhelm-gui/src/goldens/settings.rs` (renaming `open_agent_editor_for_golden` /
  `open_agent_credential_for_opened`) and update any affected recipe goldens and `docs/gpui/screenshot-scenes.json` (at
  both the `app-settings-credentials` entry and the `settings-credential-editor` entry).
- Manifest & spec edits in PR 1 (co-change with the UI changes):
  - `crates/gui/farhelm-gui/CONTRACT.md`: remove dead `"crates/gui/farhelm-gui/tests/fixtures/credentials"` from
    `mixed`.
  - `crates/gui/farhelm-gui/src/settings/CONTRACT.md`: remove `example-auth.json` `[[owns]]` entry; add
    `"harness-codex"` to `implements` (for `R-83YSA`/`R-C8CGS` in `agent_trust.rs`).
  - `crates/gui/farhelm-gui/src/settings/INTERNALS.md` & `spec-lore/crates/gui/farhelm-gui/src/settings/HISTORY.md`:
    remove `R-EDHH3` and record `retired: R-EDHH3`.
  - Product rules made stale by PR 1's UI removal (`R-8C32M`, `R-N95H3`, `R-4GJDX`, `R-R7KJH`, `R-RK2HF`, `R-FWND6`,
    `R-BEPWX`), with `retired: R-FWND6` and the `R-BEPWX` decision update in `spec-lore/HISTORY.md`.
- Add the initial changelog fragment under `releasing/changelog.d/`.

### PR 2 — `plan/remove-oauth-credential-shipping/02-backend-proto-migration-docs`

Remove OAuth protocol variants/fields, add Schema 106 → 107 atomically with removing `EndpointStamp::Subscription`,
delete OAuth delivery, remove PR 1's temporary GUI compat lines, finish all spec/doc edits, and update `TODO.md`:

- `crates/farhelm-proto/src/{credentials.rs,recipes.rs}` & `crates/farhelm-proto/src/tensorlake/recipes_tests.rs`:
  - Remove `CredentialKind::{ClaudeLogin, CodexLogin}`, `CODEX_LOGIN_CAP`, and `claude_login_credential` /
    `codex_login_credential` from `RecipeSave`, `strict::RecipeSave`, and `RecipeView`.
  - Keep `check_secret(kind, secret)` with exhaustive `match kind` over `GithubToken | EndpointToken`.
  - Pin in unit tests that decoding `"claude_login"`, `"codex_login"`, `claude_login_credential`, and
    `codex_login_credential` fails cleanly (`R-T1DS6`).
- Remove PR 1's ~5 temporary compatibility lines in `crates/gui/farhelm-gui/src/settings/` and remove null login fields
  from JSON fixtures in `crates/farhelm/tests/e2e/podman_environments.rs`,
  `crates/gui/farhelm-gui/src/hosts/add/tensorlake_tests.rs`,
  `crates/gui/farhelm-gui/src/launcher/environment_tests.rs`, `crates/gui/farhelm-gui/src/templates/editor_tests.rs`,
  and `crates/gui/farhelm-gui/src/goldens/{hosts,settings}.rs`.
- `crates/farhelm-helm/src/store.rs`:
  - Add transactional Schema 106 → 107 migration using inline SQLite JSON functions with `json_valid` guards:
    1. `DELETE FROM credentials WHERE kind IN ('"claude_login"', '"codex_login"')`.
    2. Strip `$.claude_login_credential` and `$.codex_login_credential` from `tensorlake_recipes.spec_json` (leaving
       `state_json` untouched).
    3. Rewrite `hosts.tensorlake_credential_delivery`: drop `$.codex_auth`; reset `$.claude_environment` `Subscription`
       → `null`; rewrite `$.claude` `Subscription` → `"Absent"`; defensively scrub any `Subscription` in `$.codex` or
       `$.codex_environment`.
  - Add a `PRAGMA user_version = 106` rewind migration test covering all rows and preserved fields.
- `crates/farhelm-helm/src/{credentials.rs,environment/recipes.rs,tensorlake/recipes.rs,provisioning/agent_endpoints.rs,provisioning/credential_delivery.rs}`
  and `crates/farhelm-common/src/recipe_credentials.rs`:
  - Remove `StoredRecipe` login fields, login kind validation, `apply_codex_login`, `Record::codex_auth`,
    `EndpointStamp::Subscription`, `UnfinishedFrom::CodexLogin`, `DeliveryWarnings::codex_login_lookup_failed`, and
    Claude subscription `CLAUDE_CODE_OAUTH_TOKEN` injection in `claude_environment()`.
  - Flatten the single-call `later_result` `async` block in `credential_delivery.rs::apply()`.
  - Keep `clear_claude()` removing `CLAUDE_CODE_OAUTH_TOKEN` from `~/.claude/settings.json` on previously stamped hosts,
    and update the sample key in `crates/farhelm-common/src/recipe_credentials.rs`'s unit test.
  - Add an end-to-end Schema 107 post-upgrade connect test using `Fixture::with_store` verifying `agent-credentials`
    clears `CLAUDE_CODE_OAUTH_TOKEN`, legacy `~/.claude/settings.json` cleanup runs, and existing `~/.codex/auth.json`
    is untouched. Retarget existing tests in `credentials_tests.rs` and `credential_delivery_tests.rs` in place for all
    `enforced_by` citations.
- Spec edits in PR 2 (every rule in `## Spec compliance` not already updated in PR 1):
  - Add the single authoritative TOS / human-in-the-loop rule in `CONTRACT/global.md` and add a referencing rule/pointer
    in `CONTRACT/environments-credentials.md` (plus brief pointers in `CONTRACT/harness-claude.md` and
    `CONTRACT/harness-codex.md`) citing the `CONTRACT/global.md` rule ID rather than copy-pasting duplicate policy
    prose.
  - Add the Schema 107 upgrade rule in `CONTRACT/environments-credentials.md`.
  - Update and retire all remaining product, shared, and module rules (`R-C0211`, `R-CZ971`, `R-JGYNP`, `R-AMAJ9`,
    `R-52Y2H`, `R-8SJ0X`, `R-JABXZ`, `R-XT92Q`, `R-64NN4`, `R-BZABV`, `R-CEJ97`, `R-B45ZG`, `R-ZTN67`, `R-THQ98`,
    `R-EPPK8`, `R-ZCNA5`, `R-T1DS6`, `R-FPK9Y`, `R-3W8WF`, `R-2V369`, `R-NKVFJ`, `R-D8H7Z`, `R-RACCN`, `R-45Z5G`,
    `R-GHMD9`, `R-EPBZ0`, `R-Q15H7`, `R-Q6YPE`, `R-FXK33`, `R-Z6EBN`, plus `enforced_by` refs on `R-M952Y`, `R-T15QW`,
    `R-AY2M8`, `R-CN0ND`, `R-0FYHC`, `R-XM628` if renamed), recording all retirements and schema 107 history entries in
    `spec-lore/HISTORY.md`, `spec-lore/crates/HISTORY.md`, `spec-lore/crates/farhelm-proto/HISTORY.md`, and
    `spec-lore/crates/farhelm-helm/src/credentials/HISTORY.md`. Update `CONTRACT/environments-credentials.md`
    frontmatter `scope` and intro paragraph.
- Website docs edits in PR 2 (incidental docs edits — do not start a preview server; name changed pages in the report):
  - `website/src/content/docs/docs/using/tensorlake-sandboxes.md`
  - `website/src/content/docs/docs/using/settings.md`
  - `website/src/content/docs/docs/agents/containerized-sessions.md`
- Update the PR 1 changelog fragment under `releasing/changelog.d/` so it covers the whole change cleanly (follow
  `AGENTS.md`, "Changelog fragments"), remove the `## Immediate` TODO entry from `TODO.md`, and rewrite `TODO.md`'s
  `#### Wave 5` entry under `## Tensorlake` → `### v1` to focus on API forwarding / tunnel setup instead of Codex
  Subscription.

## Scope reassessment

Before implementing a substantial departure from the outline above — such as adding a new parser, compatibility layer,
recovery protocol, a new mechanism that duplicates an existing one, or a generalization the outline did not plan, or
after repeated corrective reviews of the same component — run a fresh-context review at the executing session's own
model and effort with this exact charter:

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

Supply the original request, settled decisions, outline, current diff, and proposed departure (what changed, why it is
necessary, and which simpler alternative was ruled out). Apply the unattended decision boundary below. Give any
same-model sub-agent bounded units within the outline; unapproved new mechanisms are outside its task and must be
reported back unimplemented rather than built to satisfy completion.

## Checkout, resume protocol, execution mode, and watchdog

### Checkout check (first action)

This goal runs inside the checkout the executing session runs in — the nearest Git worktree or jj workspace containing
the session's working directory. Confirm that one of its remotes points at GitHub repository `scode/farhelm` (comparing
host, owner, and name, SSH or HTTPS, with or without `.git`). If not, stop before the resume protocol, write nothing
(the log included), and report the error. All repository paths in this file are relative to that checkout's root.

### Resume protocol

Right after the checkout check, resolve the plan's record directory with
`cargo xtask records path plan/remove-oauth-credential-shipping` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is the working log. Invoke the `agent-resumeable` skill with that resolved `log.md` path: if
`log.md` already exists, read all of it, cross-check against GitHub (`plan/remove-oauth-credential-shipping/*` PRs are
authoritative for what was pushed) and local jj state, and run the resume check (`plans/.agents/executing.md`,
"Executing one plan", step 7); if it does not exist, this is a fresh start.

### Execution mode

Explicit **no-workhorse mode** (if `scode-galaxy-brain` is active, this goal file is the express instruction to stop
it):

- Never send any unit of the executing agent's own decomposition to a weaker model or lower effort than its own, and
  never invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point.
- Same-model, same-effort sub-agents are allowed at the executing agent's judgment when likely to finish sooner without
  costing quality (concurrent writers may use separate worktrees or jj workspaces and merge back; the executing agent
  still owns the `jjstack` stack and every PR; launch via native sub-agent or `$scode-harness-shellout`).
- Exempt from any no-delegation rule: the per-PR review gate (demanded model/effort below), the scope reassessment
  review (executing session's own model and effort), and every fresh-context read-only native sub-agent required by
  `plans/AGENTS.md`, "Sub-agents this file requires" (the resume check, cold reads of Blocked questions and reports, and
  the mandatory spec-compliance reviews).

### Resource watchdog

Right after the resume protocol and before the first delegation, start the `scode-build-goal` resource watchdog (script
at `scripts/watchdog` inside the `scode-build-goal` skill directory, resolved with `realpath` at run time; requires
`deno` — without `deno`, launches pause as a dead monitor). Put its status file at
`farhelm-plan-remove-oauth-credential-shipping-watchdog.json` in the parent directory of the executing checkout (derived
per `scode-build-goal`, "Placing the files", never inside the `plan/remove-oauth-credential-shipping` record directory).
Watch the executing checkout root, the home directory, `/tmp`, the parent directory holding the status file, the
executing session's scratch directory, and any worktree or build directory on another filesystem, at a 60-second
interval with default alert levels (filesystem under 5 GiB free, or under a quarter when smaller than 20 GiB, or under
10% while under 20 GiB; memory including cgroup limit under 10% available while under 4 GiB).

- **Verification:** Before starting the real monitors in each session, prove the delivery mechanism on throwaway status
  files in the scratch directory with `--interval 5` (`--synthetic-alert` delivers `ALERT`, killing the sampler `pid`
  reports an exit, `--stall-after 2` with an observer armed first delivers `STALE`), then stop the throwaway runs.
- **Claude Code:** Run `watchdog observe --status <file>` and `watchdog sample --status <file> --path <dir>...` under
  two Monitors at 30-minute timeout, keeping them paired on re-arm (observer first, then `check`).
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first and then `watchdog sample ...` through
  `skillette-codex-wake-on-exit`, then run `check`.
- **Fallback:** If neither mechanism is available or verification fails, log it, run the sampler in the background, and
  run `watchdog check --status <file>` before every workload launch and at natural boundaries.
- **Acting & lifecycle:** On `ALERT`/`WORSE` or failed `check`, pause launches and reclaim run-owned build/worktree
  space until `check` passes (or record a blocker if nothing owned can free enough). On `STALE`/`ERROR`/dead sampler,
  pause launches until monitoring is restored and `check` passes. Reconcile any live earlier session's sampler on
  resume, log handles/paths/mechanism, and stop owned monitors when closing.

## PR discipline, validation, and review gate

- **Stack and bookmarks:** Base the stack on `main@origin` (or the plan's own open PRs on resume, per
  `plans/.agents/executing.md`, step 6), never on another plan's PRs. Use `jjstack` with bookmarks
  `plan/remove-oauth-credential-shipping/<nn>-<short-name>`. Keep all PRs as drafts; never mark ready and never merge.
  Restructure existing PR commits rather than stacking corrections on top. Never edit anything under `plans/`. Before
  every bookmark push, follow the `queue status` claim-id fence (`plans/.agents/executing.md`, step 9).
- **Conventions:** Follow `AGENTS.md` ("Conventional Commits", "Changelog fragments", "TODO.md and FLAKES.md", "Tests
  and validation"), `.agents/validation.md`, `.agents/test-evidence.md`, and `.agents/test-authoring.md` (supplying
  `.agents/test-authoring.md` verbatim to the reviewer for PRs changing tests or fixtures). Run
  `python3 -B scripts/spec-for check`, `python3 releasing/check-changelog.py format`, `dprint check`,
  `python -B scripts/check-test-sleeps.py` (when Rust tests change), and targeted cargo/GPUI golden tests through
  `python3 scripts/record-test-run.py`.
- **Review gate (explicit demand):** Before finishing each PR, launch a fresh-context **Opus 5.5** reviewer at **high**
  effort (natively or via `$scode-harness-shellout`; do not hardcode a launch command) with no other context besides the
  repo root, commit range/bookmark, private findings file in the executor's scratch directory,
  `.agents/test-authoring.md` verbatim when tests/fixtures change, and this charter:
  > Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against
  > the goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether
  > a simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most
  > severe first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS
  > state. Address what it finds before moving on.

## Decision logging, unattended fallback, and done criterion

- Log consequential implementation decisions in the working log with a scannable `DECISION` label and the alternatives
  considered.
- **Unattended means no questions (`plans/AGENTS.md`):** Never ask the maintainer anything in conversation — no direct
  questions, no harness question tool, no optional menus or offers. Decide routine implementation forks within agreed
  scope and log them as `DECISION`. Any material scope expansion, weakened guarantee, omitted required behavior, or
  unlisted rule change that needs the maintainer blocks per `plans/.agents/executing.md`, "Executing one plan", step 10.
  Things the maintainer should know and optional follow-ups go into the delivery report as statements.
- **Done criterion:** Every PR in the stack exists as a draft on `plan/remove-oauth-credential-shipping/*` and has
  passed its Opus 5.5 high review gate, the execution-time spec-compliance reviews pass with no unresolved findings, and
  the latest `## Decisions` entry (if any) is satisfied. Delivering the report is the executor's closing step
  (`plans/.agents/executing.md`, step 11), not part of this goal.

## Spec compliance

Run the execution-time spec-compliance review (`.agents/spec-compliance-review.md`) per `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11: before the push that first carries any spec edit (both PR 1 and PR 2 edit specs),
and on the whole stack from its base on `main@origin` to its tip before delivery. Any rule change not listed below that
needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a block (step 10).

### Must honor

- `INTERNALS.md`: `R-STXSN`, `R-SMCM7`, `R-F64VS`, `R-4DGJ9`, `R-48XTJ`, `R-S6GA7`, `R-CWTPV`, `R-RVEBF`, `R-7NVTN`.
- `CONTRACT/global.md`: `R-0GZCQ`, `R-BN9KY`, `R-7RVP9`, `R-X654M`.
- `CONTRACT/environments-credentials.md`: `R-P2BMH`, `R-RW2E7`, `R-4G1V6`, `R-87W6Z`, `R-JTP60`, `R-CQFT2`, `R-YX7JW`,
  `R-Y6DQK`, `R-1TKV9`, `R-15CW7`, `R-WFWGH`, `R-MQEMM`, `R-GGTZ5`, `R-D20J7`, `R-865TB`, `R-YR3Z7`, `R-GNY02`,
  `R-JEW0T`, `R-KD6JX`, `R-2DMB9`, `R-3241S`, `R-42X20`, `R-76Y51`, `R-F1MV9`, `R-4Z3DG`, `R-T0N58`, `R-DADGY`.
- `CONTRACT/environments-recipes.md`: `R-BDE4P`, `R-W34RE`, `R-BXNWF`, `R-M2496`, `R-CNNSD`, `R-Q5RRJ`, `R-NHFCJ`,
  `R-64NN4` (behavioral promise; update `enforced_by` ref), `R-JP9V3`, `R-GS2BM`, `R-T5PPV`.
- `CONTRACT/harness-claude.md`: `R-7GQP7`, `R-DJAXT`, `R-3TB7V`.
- `CONTRACT/harness-codex.md`: `R-V0VJX`, `R-QRTWV`, `R-0CBN3`, `R-XM628` (keep or update `enforced_by` test ref),
  `R-0ZXXC`.
- `CONTRACT/sessions-restart.md`: `R-AHMF8` (do not touch existing `~/.codex/auth.json` on hosts).
- `CONTRACT/tensorlake-hosts.md`: `R-CVCVV`, `R-RAVMJ`, `R-QAZZH`, `R-DHQA5`.
- `CONTRACT/environments-sandbox-sessions.md`: `R-QNERE`.
- `CONTRACT/hosts-connection.md`: `R-V1HRE`.
- `CONTRACT/security.md`: `R-XJC7V`, `R-DP4DG`, `R-D2FPQ`, `R-RXATZ`, `R-QC2AG`, `R-2CQ24`.
- `CONTRACT/open-url-and-tunnels.md`: `R-B3YMF`, `R-P137J`.
- `CONTRACT/durability-and-upgrades.md`: `R-W79B6`, `R-FZ8NX`, `R-7J8AC`, `R-14F9Q`, `R-5CAC5`, `R-HECB1`, `R-JS9B1`,
  `R-5V0X2`.
- `CONTRACT/settings-and-preferences.md`: `R-2743Q`, `R-NR1D5`, `R-NS0X3`, `R-MBG7X`, `R-AP3N5`, `R-JTDBW`.
- `crates/SHARED/agent-credentials.md`: `R-Q5FB2`, `R-WPGZ2`, `R-5XH5Y`, `R-EAJ19`, `R-EWAC4`, `R-7TQEK`, `R-X41BC`.
- `crates/farhelm-proto/CONTRACT.md`: `R-5MTN3`, `R-AF6SM`, `R-GHG95`, `R-BHMV9`, `R-62WE3`, `R-MV2BV`, `R-595EX`,
  `R-H8X3D`, `R-W991D`, `R-5S7YT`, `R-EAETN`.
- `crates/farhelm-common/INTERNALS.md`: `R-27A42`.
- `crates/farhelm-helm/CONTRACT.md` & `INTERNALS.md`: `R-97TAW`, `R-3FF5Q`.
- `crates/farhelm-helm/src/credentials/CONTRACT.md`: `R-7H2CQ`, `R-M952Y` (update `enforced_by`), `R-2SZX8`, `R-TG092`,
  `R-ZB1PF`, `R-TD045`, `R-K187S`, `R-KZ4DG`, `R-VGMBW`, `R-4TX2C`, `R-Y6F9Q`, `R-T15QW` (update `enforced_by`),
  `R-HK5RP`, `R-2VEEA`, `R-X6A8E`, `R-69MR9`, `R-AY2M8` (update `enforced_by`), `R-FZTH7`, `R-XVWGW`, `R-VWMFB`,
  `R-MWEF5`, `R-B4ZQZ`, `R-GNCXH`, `R-6X9Q3`, `R-B3HPR`, `R-JS8RW`, `R-GEKT5`, `R-AE7P0`, `R-CN0ND` (update
  `enforced_by`), `R-5QXB1`, `R-17FTZ`, `R-6ATJ8`, `R-9VSKP`, `R-DVCKE`, `R-3BGMC`, `R-QK8V7`, `R-VH8QE`, `R-2HNFA`.
- `crates/farhelm-helm/src/credentials/INTERNALS.md`: `R-FNKHG`, `R-FBY6W`, `R-0FYHC` (update `enforced_by`), `R-210AQ`,
  `R-HR7TV`, `R-MPQRS`, `R-7JGF0`, `R-PTR5G`, `R-WA32Z`, `R-D2WRD`, `R-C4P1G`, `R-RW2DS`, `R-XSVRY`, `R-390R6`.
- `crates/farhelm-helm/src/environment/CONTRACT.md`: `R-8HBF7`, `R-QCJBG`, `R-1FPMZ`, `R-5ZPB9`, `R-4NBG4`.
- `crates/farhelm-helm/src/store/CONTRACT.md` & `INTERNALS.md`: `R-WK3VG`, `R-R87KW`.
- `crates/farhelm-helm/src/provisioning/CONTRACT.md`, `crates/farhelm-helm/src/client/CONTRACT.md`,
  `crates/farhelm-helm/src/ui_channel/CONTRACT.md`: `R-RQ8NG`, `R-JSRGA`, `R-GWV9V`, `R-231M2`, `R-SHJD9`, `R-ZE775`.
- `crates/farhelm-supervisor/src/launch/CONTRACT.md`: `R-ZVWEX`, `R-SQYV8`, `R-FXQYA`.
- `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`: `R-EQYJ5`.
- `crates/gui/farhelm-gui/src/settings/CONTRACT.md` & `INTERNALS.md`: `R-C5M7F`, `R-TTVXZ`, `R-PEX44`, `R-0SXH8`,
  `R-FJKDA`, `R-FCTN5`, `R-A0269`, `R-6Z0H7`.

### Must change

#### Product-part rules (all explicitly approved by the maintainer on the planning questions page)

1. **New rule (`CONTRACT/global.md`, cross-referenced from `CONTRACT/environments-credentials.md`,
   `CONTRACT/harness-claude.md`, and `CONTRACT/harness-codex.md` — PR 2):**
   - Current: no current rule.
   - Approved summary:
     `Farhelm does not store or ship vendor OAuth or consumer subscription credentials onto hosts on the user's behalf, for terms-of-service reasons; introducing or reintroducing any such support requires an explicit decision made with a human in the loop (the maintainer's explicit approval).`
   - Approved detail:
     `Farhelm does not accept, store, or deliver vendor OAuth tokens, refresh tokens, or consumer subscription login files onto any host (ordinary SSH hosts, Tensorlake sandboxes, or containers) on the user's behalf, for any harness. Introducing or reintroducing any support for shipping OAuth or consumer subscription credentials onto hosts requires an explicit decision made with a human in the loop (the maintainer's explicit approval); an agent must never add such support or authorize it as a logged decision (AGENTS.md, "Unattended runs"). Why: shipping vendor OAuth credentials on a user's behalf risks violating provider terms of service.`
     (`enforced_by: review`)
2. **New rule (`CONTRACT/environments-credentials.md` — PR 2):**
   - Current: no current rule.
   - Approved summary:
     `Upgrading drops saved Claude and Codex login entries and strips them from recipes (switching those agents to None without changing snapshots); connected hosts clear Farhelm-managed Claude OAuth tokens on next connect, while any previously delivered Codex auth.json stays on the host until signed out in Codex.`
3. **`R-AMAJ9` (`CONTRACT/environments-credentials.md` — PR 2):**
   - Current:
     `Vendor-owned login files, including a delivered Codex login, follow the vendor's own sign-out rules, not Farhelm's removal (known gap).`
   - Approved: remove this promise (`retired: R-AMAJ9` in `spec-lore/HISTORY.md`).
4. **`R-8C32M` (`CONTRACT/environments-credentials.md` — PR 1):**
   - Current:
     `**Credentials** (lock icon) holds named GitHub tokens, agent subscription logins and API endpoint tokens in three lists showing name, recipe use and time.`
   - Approved:
     `**Credentials** (lock icon) holds named GitHub tokens and API endpoint tokens in two lists showing name, recipe use and time.`
     (Also update `CONTRACT/environments-credentials.md` frontmatter `scope` and intro prose in PR 2.)
5. **`R-N95H3` (`CONTRACT/environments-credentials.md` — PR 1):**
   - Current:
     `The credential editor keeps its fields in one card and shows the session marks beside the agent login choices.`
   - Approved: `The credential editor keeps its fields in one card.`
6. **`R-C0211` (`CONTRACT/environments-credentials.md` — PR 2):**
   - Current: ``Agent logins are Claude Code (a \``claude setup-token\` token) or Codex (an auth.json, validated only as
     a JSON object of at most 64 KiB).`
   - Approved: remove this promise (`retired: R-C0211` in `spec-lore/HISTORY.md`).
7. **`R-4GJDX` (`CONTRACT/environments-credentials.md` — PR 1):**
   - Current:
     `Each agent's recipe credential choice is None, API endpoint (base URL plus optional named endpoint token) or Subscription (a named login for that agent).`
   - Approved:
     `Each agent's recipe credential choice is None or API endpoint (base URL plus optional named endpoint token).`
     (Update detail and `enforced_by`.)
8. **`R-R7KJH` (`CONTRACT/environments-credentials.md` — PR 1):**
   - Current (detail):
     `In the recipe editor, switching between None, API endpoint and Subscription retains each mode's draft (the endpoint and login drafts stay separate), but saving persists only the currently selected choice.`
   - Approved (detail):
     `In the recipe editor, switching between None and API endpoint retains the endpoint draft, but saving persists only the currently selected choice.`
9. **`R-CZ971` (`CONTRACT/environments-credentials.md` — PR 2):**
   - Current (detail):
     `Recipes select API endpoint tokens, GitHub tokens and Claude or Codex subscription logins by name; setup, connection and replacement delivery resolve the current saved values.`
   - Approved (detail):
     `Recipes select API endpoint tokens and GitHub tokens by name; setup, connection and replacement delivery resolve the current saved values.`
10. **`R-JGYNP` (`CONTRACT/environments-credentials.md` — PR 2):**
    - Current (detail): `...Separate Codex login and GitHub token updates can still reach the host.`
    - Approved (detail): `...Separate GitHub token updates can still reach the host.` (Update `enforced_by`.)
11. **`R-52Y2H` (`CONTRACT/environments-credentials.md` — PR 2):**
    - Current (detail):
      `The Settings credential catalog is an explicit exception to R-F1MV9: the helm stores logins and tokens the user enters there, unencrypted, and never returns their saved values. For environment recipes it sends selected values only to those hosts, into their usual configuration or Farhelm's own state there.`
    - Approved (detail):
      `The Settings credential catalog is an explicit exception to R-F1MV9: the helm stores tokens the user enters there, unencrypted, and never returns their saved values. For environment recipes it sends selected values only to those hosts, into Farhelm's own state there.`
12. **`R-8SJ0X` (`CONTRACT/environments-credentials.md` — PR 2):**
    - Current (detail):
      `For each agent, credentials belong either to Farhelm (API endpoint or Subscription) or to the base image and host (None)...`
    - Approved (detail):
      `For each agent, credentials belong either to Farhelm (API endpoint) or to the base image and host (None)...`
13. **`R-JABXZ` (`CONTRACT/environments-credentials.md` — PR 2):**
    - Current:
      `Farhelm delivers none of its agent logins, endpoint credentials, GitHub tokens, gh Git configuration or tunnels to the snapshot preparer; they are applied per host.`
    - Approved:
      `Farhelm delivers none of its endpoint credentials, GitHub tokens, gh Git configuration or tunnels to the snapshot preparer; they are applied per host.`
14. **`R-XT92Q` (`CONTRACT/environments-recipes.md` — PR 2):**
    - Current:
      `Replacing a named token or login pushes it to hosts already using it (including connections being acquired); others get it before their next connection is usable.`
      (Detail: `named endpoint token, agent login or GitHub token`.)
    - Approved:
      `Replacing a named token pushes it to hosts already using it (including connections being acquired); others get it before their next connection is usable.`
      (Detail: `named endpoint token or GitHub token`.)
15. **`R-RK2HF` (`CONTRACT/environments-recipes.md` — PR 1):**
    - Current (detail):
      `The software choices are a two-by-two grid. Each agent's mark precedes the mode and fields for its sign-in.`
    - Approved (detail):
      `The software choices are a two-by-two grid. Each agent's mark precedes the mode and fields for its credentials.`
16. **`R-BZABV` (`CONTRACT/tensorlake-hosts.md` — PR 2):**
    - Current:
      `Claude Code gets recipe authentication through Farhelm-launched processes; Codex gets the recipe API endpoint at launch and a Subscription login from its usual auth.json.`
    - Approved: `Claude Code and Codex get recipe API endpoint authentication through Farhelm-launched processes.`
      (Update `enforced_by`.)
17. **`R-B45ZG`, `R-ZTN67`, `R-THQ98`, `R-EPPK8` (`CONTRACT/harness-codex.md` — PR 2) and `R-FWND6`
    (`CONTRACT/harness-codex.md` — PR 1):**
    - Current: the five Codex Subscription `auth.json` delivery, ownership, remembered-stamp, switch-away, and
      login-editor rules.
    - Approved: remove all five promises (`retired: R-B45ZG`, `retired: R-ZTN67`, `retired: R-THQ98`,
      `retired: R-EPPK8`, `retired: R-FWND6` in `spec-lore/HISTORY.md`).
18. **`R-BEPWX` (`CONTRACT/harness-claude.md`, maintainer-confirmed 2026-12-08 — PR 1):**
    - Current:
      `On each host made from a recipe, Farhelm adds Claude Code's missing first-run setting to the default ~/.claude.json once, in all three credential modes; existing choices win; R-AHMF8 allows this edit.`
      (Detail: `The three credential modes are None, API endpoint and Subscription.`)
    - Approved:
      `On each host made from a recipe, Farhelm adds Claude Code's missing first-run setting to the default ~/.claude.json once, in both credential modes (None and API endpoint); existing choices win; R-AHMF8 allows this edit.`
      (Detail: `The two credential modes are None and API endpoint.`; record reconciliation in `spec-lore/HISTORY.md`
      per `R-4DGJ9`.)
19. **`R-CEJ97` (`CONTRACT/environments-containers.md`, maintainer-confirmed 2026-09-07 — PR 2):**
    - Current:
      `Inside a container, credentials, logins, tunnels, updates, hooks, capture, attachments, tabs, links and downloads use the ordinary supervisor paths (list in detail).`
      (Detail: `Credentials, subscription logins, recipe tunnels...`)
    - Approved:
      `Inside a container, credentials, tunnels, updates, hooks, capture, attachments, tabs, links and downloads use the ordinary supervisor paths (list in detail).`
      (Detail: `Credentials, recipe tunnels...`; record reconciliation in `spec-lore/HISTORY.md` per `R-4DGJ9`.)

#### Shared, module, and manifest changes (`fix in this work`)

- **`R-ZCNA5`** (`crates/SHARED/agent-credentials.md` — PR 2): narrow from Claude endpoint/subscription and Codex
  endpoint to Claude and Codex API endpoint selections only (remove the `CLAUDE_CODE_OAUTH_TOKEN` bullet; record in
  `spec-lore/crates/HISTORY.md`).
- **`R-EDHH3`** (`crates/gui/farhelm-gui/src/settings/INTERNALS.md` — PR 1): remove rule and record `retired: R-EDHH3`
  in `spec-lore/crates/gui/farhelm-gui/src/settings/HISTORY.md`.
- **`crates/gui/farhelm-gui/CONTRACT.md`** (PR 1): remove `"crates/gui/farhelm-gui/tests/fixtures/credentials"` from
  `mixed`.
- **`crates/gui/farhelm-gui/src/settings/CONTRACT.md`** (PR 1): remove `example-auth.json` `[[owns]]` claim; add
  `"harness-codex"` to `implements`.
- **`R-T1DS6`** (`crates/farhelm-proto/CONTRACT.md` — PR 2): extend to reject `claude_login_credential` and
  `codex_login_credential` alongside `claude.token` and `codex.token` (add unit test and schema 107 history note in
  `spec-lore/crates/farhelm-proto/HISTORY.md`).
- **`crates/farhelm-helm/src/credentials/CONTRACT.md`** (PR 2):
  - `R-FPK9Y`: drop Codex 64 KiB JSON object bound and `Beyond R-C0211`; keep 4096-byte token and 512 KiB request caps;
    update `enforced_by`.
  - `R-3W8WF`: remove `Claude-login, Codex-login` from detail.
  - `R-2V369`, `R-D8H7Z`, `R-45Z5G`, `R-GHMD9`, `R-EPBZ0`: remove all five and record `retired:` entries in
    `spec-lore/crates/farhelm-helm/src/credentials/HISTORY.md` (with schema 107 note).
  - `R-NKVFJ`: remove `Codex auth and` from summary and detail; update `enforced_by`.
  - `R-RACCN`: remove `Codex login or` from summary; update `enforced_by`.
  - `R-Q15H7` (wording defect fix): clarify that for Claude any non-`Cleared` legacy stamp (`Absent` or `Endpoint`,
    including stamps migrated from `Subscription` by schema 107) authorizes clearing Claude's legacy keys, whereas for
    Codex only an `Endpoint` stamp counts and an old Codex `Absent` stamp leaves Codex settings alone.
  - `R-M952Y`, `R-T15QW`, `R-AY2M8`, `R-CN0ND` (plus `R-64NN4` in `CONTRACT/environments-recipes.md`): update
    `enforced_by` test references.
- **`crates/farhelm-helm/src/credentials/INTERNALS.md`** (PR 2):
  - `R-Q6YPE`: remove Codex auth stamp and Claude subscription stamp; update `enforced_by`.
  - `R-FXK33`: slot order becomes combined launch environment, then GitHub.
  - `R-Z6EBN`: remove `and Subscription`.
  - `R-0FYHC`: update `enforced_by` test reference.

### Planning checklist of concerns

- **`R-3BX7G` (supervisor wire):** No — no helm–supervisor wire message, framing, protocol version, or on-disk
  `agent-credentials` file format change (`R-ZCNA5` narrows only the keys helm populates).
- **`R-6D400` (terminal host wire):** No.
- **`R-RDJKN` (release site and web):** No — only three static docs pages change.
- **`R-ZM4W8` (persisted state):** Yes — opened `CONTRACT/durability-and-upgrades.md`,
  `CONTRACT/settings-and-preferences.md`, `crates/farhelm-helm/src/store/CONTRACT.md`,
  `crates/farhelm-supervisor/src/store/CONTRACT.md`, and `crates/SHARED/agent-credentials.md`. Schema 106 → 107 deletes
  OAuth catalog rows, strips recipe login fields, and rewrites delivery stamps; destructive data loss is explicitly
  approved by the maintainer per `R-W79B6`.
- **`R-QMPWJ` (running sessions):** No — running sessions and existing `~/.codex/auth.json` are untouched (`R-AHMF8`);
  clearing `CLAUDE_CODE_OAUTH_TOKEN` from `agent-credentials` on next connect affects only future spawns.
- **`R-C5698` (installer and updater layout):** No.
- **Path-independent checklist:** Wire/persisted/snapshot: Yes (`helm.db` schema 106 → 107, REST
  `RecipeSave`/`CreateCredential`, `settings-credential-editor` golden; opened `CONTRACT/durability-and-upgrades.md` and
  `crates/farhelm-helm/src/store/CONTRACT.md`). Restart survival: No. Installer/updater/release site: No. Taught CLI /
  terminal view: No. Outbound connection / credential flow / trust / destructive action: Yes (removes two credential
  flows and runs approved destructive schema 107 cleanup; opened `CONTRACT/global.md`,
  `crates/SHARED/agent-credentials.md`, `CONTRACT/durability-and-upgrades.md`, `CONTRACT/harness-claude.md`,
  `CONTRACT/harness-codex.md`). Ad-hoc per-harness/per-provider branch: No (removes OAuth branches only; preserves
  `R-48XTJ`).

## Release note

**Farhelm no longer stores or sends Claude Code or Codex subscription logins to remote environments.** Saved
subscription logins are removed on upgrade and recipes using them switch to None; API endpoints, GitHub tokens, and
recipe port forwarding stay as before, and any Codex login file already on a host remains until you sign out in Codex.
The motivation for this change is to not take on any risk on behalf of the users with respect to the terms of service.
Automatic tunneling is still supported, so if you are using an API endpoint or a load balancer, you can continue to get
that set up automatically by Farhelm by configuring the appropriate ports.
