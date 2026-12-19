# Plan: Check `~/Applications` for `Tailscale.app` on macOS

## Goal

Extend Farhelm's macOS Tailscale executable discovery so that when `tailscale` is not found on `PATH`, the helm falls
back to the user's `~/Applications/Tailscale.app/Contents/MacOS/Tailscale` before
`/Applications/Tailscale.app/Contents/MacOS/Tailscale`, following Apple's standard macOS application directory search
precedence (`NSUserDomainMask` before `NSLocalDomainMask`).

### Acceptance criteria

1. In `crates/farhelm-helm/src/ssh/tailscale.rs`, macOS app-bundle fallback discovery checks
   `~/Applications/Tailscale.app/Contents/MacOS/Tailscale` first (when `HOME` is set to a non-empty absolute path) and
   then `/Applications/Tailscale.app/Contents/MacOS/Tailscale`, after checking `PATH` for `tailscale`.
   - `PATH` still wins over both app-bundle locations.
   - When `tailscale` is not executable on `PATH`, an executable `~/Applications/Tailscale.app/Contents/MacOS/Tailscale`
     wins over `/Applications/Tailscale.app/Contents/MacOS/Tailscale`.
   - When `~/Applications/Tailscale.app/Contents/MacOS/Tailscale` is absent or not executable — or when `HOME` is unset,
     empty, or relative — discovery falls through cleanly to `/Applications/Tailscale.app/Contents/MacOS/Tailscale`.
   - Non-macOS targets keep zero app-bundle fallbacks (`PATH` only).
   - `HOME` is preserved as an `OsStr` / `PathBuf` without lossy UTF-8 conversion (`R-039HR`; any non-UTF-8 path
     reaching `proxy_option` continues to be refused clearly).
2. Both `status --json` (`status_command`) and userspace `tailscale nc` (`proxy_option`) continue using the resolved
   executable path with `TAILSCALE_BE_CLI=1` unconditionally set (`R-4B4CD`).
3. Update `CONTRACT/hosts-connection.md` (`R-8NGCK`) and `crates/farhelm-helm/src/client/CONTRACT.md` (`R-4B4CD`) per
   `## Spec compliance` → `### Must change`, updating `enforced_by:` to include the new/updated discovery unit tests
   (keeping the leading `/` on `test:/crates/...` in `crates/farhelm-helm/src/client/CONTRACT.md`).
4. Add deterministic unit-test coverage in `crates/farhelm-helm/src/ssh/tailscale.rs` without modifying the test
   process's environment variables, without depending on any real `/Applications/Tailscale.app` on the test machine, and
   preserving macOS case-insensitive volume isolation:
   - Extend `discovers_executable_cli` to cover multi-fallback precedence (`PATH` wins over both user and system
     fallbacks; user fallback wins over system fallback when both exist; missing or non-executable user fallback falls
     through to system fallback; non-executable `PATH` entry falls through to the first executable fallback; error
     returned when none exist or are executable).
   - Add a unit test for the macOS candidate-list helper (`macos_app_fallbacks`) covering: absolute `HOME` returns
     `[<home>/Applications/Tailscale.app/Contents/MacOS/Tailscale, /Applications/Tailscale.app/Contents/MacOS/Tailscale]`;
     unset (`None`), empty (`""`), and relative (`"relative/home"`) `HOME` return only
     `["/Applications/Tailscale.app/Contents/MacOS/Tailscale"]`; and a non-UTF-8 Unix `HOME` (`OsStrExt::from_bytes`)
     preserves raw bytes without lossy conversion.
5. Remove the `Check the user's ~/Applications folder for Tailscale.app on macOS.` entry from `TODO.md`.
6. Changelog fragment (per `AGENTS.md`, "Changelog fragments", and the maintainer's decision below):
   - If `releasing/changelog.d/tailscale-app-only-mac.md` still exists on `main` (not yet consumed by a stable release),
     edit that existing fragment in place rather than adding a second fragment, so this follow-up and the earlier
     `force-tailscale-cli-mode` change remain a single combined changelog entry for the release (mention in the context
     paragraph that this follow-up PR added `~/Applications/Tailscale.app` before `/Applications/Tailscale.app` so
     curation cites both PRs together).
   - Only if a stable release has already shipped `force-tailscale-cli-mode` and consumed that fragment, add a new
     `releasing/changelog.d/` fragment with `kind: fixed` describing `~/Applications/Tailscale.app` support on macOS.
7. Validation passes: `python3 -B scripts/spec-for check`, `dprint check` on touched Markdown files,
   `python3 releasing/check-changelog.py format`, `python -B scripts/check-test-sleeps.py` (with the isolated
   interpreter per `docs/test-sleep-check.md`), `cargo fmt --all -- --check`,
   `cargo clippy -p farhelm-helm --all-targets -- -D warnings` (or workspace clippy per `R-WKWRY`), and the
   `farhelm-helm` Tailscale unit tests (`cargo nextest run -p farhelm-helm --lib -E 'test(ssh::tailscale::tests::)'`)
   run through `python3 scripts/record-test-run.py` per `.agents/test-evidence.md`.

### Explicitly out of scope

- Searching `/Network/Applications` or `/System/Applications` (Tailscale is a third-party app and cannot live in
  `/System/Applications`, and `/Network/Applications` is obsolete legacy NetInfo/OpenDirectory).
- Calling macOS Objective-C / CoreFoundation APIs (`NSSearchPathForDirectoriesInDomains` / LaunchServices) or adding new
  crate dependencies.
- Changing `PATH`-before-app-bundle precedence, `TAILSCALE_BE_CLI=1` handling, `proxy_option` quoting, login-shell
  `PATH` recovery, or GUI failure diagnostics.
- Editing user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`,
  "Regular changes do not edit docs pages").

## Decisions already made

- **Precedence:** Check `~/Applications/Tailscale.app/Contents/MacOS/Tailscale` before
  `/Applications/Tailscale.app/Contents/MacOS/Tailscale` (after `PATH`), matching Apple Foundation's standard
  application directory search order (`NSUserDomainMask` before `NSLocalDomainMask`).
- **Execution mode:** Explicit no-workhorse mode (`plans/.agents/planning.md`).
- **PR shaping:** Single PR (`plan/tailscale-user-applications/01-tailscale-user-applications`).
- **Review gate:** Single fresh-context agent on **`gpt-6.3-astra` at `medium` reasoning effort** with the general
  review charter (chosen by the maintainer on the planning questions page).
- **Release note & changelog fragment:** `No release note needed.` (recorded in `## Release note`); combine this PR into
  the existing unreleased `releasing/changelog.d/tailscale-app-only-mac.md` fragment so both fixes form one changelog
  entry for the eventual release.

## Implementation outline and requirement sources

### Requirement sources

1. **Source TODO entry (verbatim):**
   > - **Check the user's `~/Applications` folder for `Tailscale.app` on macOS.**
   >   `crates/farhelm-helm/src/ssh/tailscale.rs` currently falls back only to
   >   `/Applications/Tailscale.app/Contents/MacOS/Tailscale` when `tailscale` is not on `PATH` (see `R-8NGCK` and
   >   `R-4B4CD`), so a Mac with `Tailscale.app` installed only in `~/Applications` still cannot connect to Tailscale
   >   hosts. Extend the macOS fallback to check the user's `~/Applications` folder as well as `/Applications`,
   >   following Apple's standard macOS application search precedence (verify the standard domain hierarchy — typically
   >   `~/Applications` / `NSUserDomainMask` before `/Applications` / `NSLocalDomainMask` — during planning and
   >   implementation). Update `R-8NGCK`, `R-4B4CD`, and `releasing/changelog.d/tailscale-app-only-mac.md` if still
   >   unreleased, and add unit-test coverage for precedence and missing/unset home-directory handling. (From
   >   `force-tailscale-cli-mode` review, 2026-12-18.)
2. **Maintainer instructions (verbatim):**
   - From landed-plan review (2026-12-18):
     > Yes, let's do the follow-up to also look in the user's own Applications folder. I'm guessing we should first
     > check the user-specific one, but whatever is the standard mechanism in Apple (like in macOS), what is the typical
     > precedence hierarchy that is being used, we should follow it. Make an immediate to-do item to do that.
   - From planning questions page (2026-12-18):
     - Review gate: `GPT 6.3 Astra Medium`
     - Release note: `No release note needed` —
       > However, the PR that we're generating here should probably be referenced from the other changelog that we
       > already added for the original fix. But the entire fix, a combination of this fix and the previous fix, should
       > be a single changelog entry for the eventual release.
3. **Binding repository constraints:**
   - `CONTRACT/hosts-connection.md` (`R-8NGCK`, `R-FQ3VN`, `R-KAS2T`, `R-J6JCW`, `R-HG9BC`), `CONTRACT/global.md`
     (`R-039HR`, `R-0GZCQ`, `R-0T985`, `R-569FE`, `R-3EAYV`, `R-EF0DR`, `R-X654M`),
     `crates/farhelm-helm/src/client/CONTRACT.md` (`R-4B4CD`, `R-DZNEH`, `R-B9B3D`),
     `crates/farhelm-helm/src/client/INTERNALS.md` (`R-8MSQJ`, `R-NT5TW`, `R-725N9`), `crates/INTERNALS.md` (`R-WKWRY`),
     `AGENTS.md`, `plans/AGENTS.md`, `website/AGENTS.md`, and `.agents/test-authoring.md`.
   - Tests must never modify process-wide environment variables of the test process.
4. **Planner-proposed implementation choices (with rationale):**
   - Keep all production code edits inside `crates/farhelm-helm/src/ssh/tailscale.rs`, reusing the existing `prepare` →
     `find_program` → `prepare_with` pipeline rather than exporting `farhelm-common::usable_xdg_state_home` (a 1-line
     XDG predicate) or generalizing `farhelm-supervisor::scope::resolve_program_in` (different contract and crate
     boundary under `R-8F135`).
   - Add a pure helper `fn macos_app_fallbacks(home: Option<&OsStr>) -> Vec<PathBuf>` (not `#[cfg(target_os = "macos")]`
     gated, so Linux test runs exercise macOS candidate construction directly): when `home` is `Some(h)` and
     `Path::new(h).is_absolute()` (which is already `false` for `""` and relative paths on Unix), push
     `Path::new(h).join("Applications/Tailscale.app/Contents/MacOS/Tailscale")`; always push
     `PathBuf::from("/Applications/Tailscale.app/Contents/MacOS/Tailscale")`. Ignoring relative `HOME` avoids
     `std::path::absolute(&found)` resolving a relative `HOME` against an arbitrary working directory.
   - Change `find_program` from `(path: Option<&OsStr>, fallback: Option<&Path>)` to
     `(path: Option<&OsStr>, fallbacks: &[PathBuf])`, chaining `fallbacks.iter().cloned()` after the `PATH` entries.
   - In `TailscaleSshAccess::prepare`, compute `fallbacks` only when `cfg!(target_os = "macos")` from
     `std::env::var_os("HOME").as_deref()`, and pass `&fallbacks` to `find_program` (passing `&[]` on non-macOS).
   - Keep docstrings on `macos_app_fallbacks` and `find_program` focused on local rationale and cite `R-4B4CD` /
     `R-039HR` rather than restating cross-cutting rules.

### Outline of steps (PR 1)

1. Edit `crates/farhelm-helm/src/ssh/tailscale.rs`:
   - Add `macos_app_fallbacks(home: Option<&OsStr>) -> Vec<PathBuf>` and widen `find_program` to take `&[PathBuf]`.
   - Update `TailscaleSshAccess::prepare` to pass macOS fallbacks from `std::env::var_os("HOME").as_deref()` when
     `cfg!(target_os = "macos")`.
   - Extend `discovers_executable_cli` in place and add a unit test for `macos_app_fallbacks` per Acceptance criterion 4
     (following `.agents/test-authoring.md`).
2. Update `CONTRACT/hosts-connection.md` (`R-8NGCK`) and `crates/farhelm-helm/src/client/CONTRACT.md` (`R-4B4CD`) per
   `## Spec compliance` → `### Must change`.
3. Remove the `Check the user's ~/Applications folder for Tailscale.app on macOS.` entry from `TODO.md`.
4. Update `releasing/changelog.d/tailscale-app-only-mac.md` in place if still unreleased on `main` (or add a new
   `kind: fixed` fragment if already consumed by a shipped stable release).

## Scope reassessment

Before implementing a substantial departure from the outline above, run a fresh-context review at the executing
session's own model and effort with the following charter verbatim. Supply the original request, decisions, outline,
current diff, and proposed departure (what changed, why it is necessary, and which simpler alternative was ruled out). A
new parser, installation registry, recovery protocol, or compatibility layer can signal such a departure, and so can a
new mechanism that does the job of an existing one or a generalization the outline did not plan; these are examples, not
a blacklist. A close reuse-versus-duplication call that planning did not foresee is a routine fork under the decision
boundary when every option stays within agreed scope: decide it after the reassessment and log it as `DECISION`.
Repeated corrective reviews of the same component also require reassessing its necessity before another repair round.
Reuse an existing review or checkpoint that can answer this question rather than scheduling periodic swarms or reviewing
every helper. Give any same-model sub-agents bounded units within the outline; unapproved new mechanisms are outside
their task, and if discovered mid-unit they leave that part unimplemented and report the dependency honestly at the
checkpoint.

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

This goal runs inside a checkout of `scode/farhelm` — the nearest Git worktree or jj workspace containing the executing
session's working directory (never an enclosing checkout). Before writing anything (including the working log), confirm
that the nearest checkout has a remote pointing at `scode/farhelm` (comparing host, owner, and name). If not, stop
immediately and tell the caller. Every repository path in this goal file is relative to the root of the checkout the
executing session runs in.

## Resume protocol

Right after confirming the checkout, resolve the plan's working log directory with
`cargo xtask records path plan/tailscale-user-applications` per `plans/.agents/outside-files.md`, "Files outside the
repository". The working log is `log.md` inside that directory. Invoke the `agent-resumeable` skill with that resolved
`log.md` path. If `log.md` already exists, read it in full and cross-check it against VCS state, open
`plan/tailscale-user-applications/*` PRs on GitHub, and any `## Decisions` appended to this file on `main@origin` per
`plans/.agents/executing.md`, "Executing one plan", step 7, rather than starting over. If `log.md` does not exist, this
is a fresh start.

## Execution mode

Explicit **no-workhorse** mode:

- Never send any unit of your own decomposition to a weaker model or lower effort than your own. (The per-PR review gate
  keeps its demanded model and effort below, while scope reassessment runs at your own model and effort.)
- Never invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when this run starts, this explicit no-workhorse choice is the maintainer's instruction to stop it.
- Same-model, same-effort sub-agents are allowed at your judgment when likely to finish sooner without costing quality
  (in separate worktrees or jj workspaces if concurrent writers might conflict), while you own the `jjstack` stack and
  every PR.
- The mandatory sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (the resume check, cold reads of
  Blocked questions and reports, the spec-compliance review, and the user-facing text review if triggered) are exempt
  from any delegation restriction and never routed through galaxy-brain.
- Launch any sub-agent whose demanded model is not available natively (including the `gpt-6.3-astra` medium review gate)
  through `scode-harness-shellout`.

## Resource watchdog

Right after the resume protocol and before the first delegation, start the `scode-build-goal` skill's Deno watchdog
(`scripts/watchdog` next to `scode-build-goal`'s `SKILL.md`, resolved via `realpath` at run time) to watch memory and
disk for the rest of the run:

- Place the status file at `farhelm-plan-tailscale-user-applications-watchdog.json` in the parent directory of the
  executing checkout (derived per `scode-build-goal`, "Placing the files"), **never** inside the
  `plan/tailscale-user-applications` record directory.
- Watch the root of the executing checkout, `$HOME`, `/tmp`, the parent directory holding the status file, your scratch
  directory, and any worktree or build directory later created on another filesystem, at the 60-second default interval
  and default alert thresholds.
- Follow `scode-build-goal`, "Resource watchdog", for Claude Code Monitors, Codex `skillette-codex-wake-on-exit`,
  per-session throwaway verification (`--interval 5`), fallback, alert response, and stopping owned monitors at close.

## PR discipline

- Build as a single linear draft PR using `jjstack` on bookmark
  `plan/tailscale-user-applications/01-tailscale-user-applications`, based on `main@origin` (or the plan's own open PR
  on resume), never on another plan's PRs (`plans/.agents/executing.md`, "Executing one plan", step 6). Stay on the
  step-6 base without rebasing onto `main@origin` mid-run or before delivery.
- Keep the PR a draft; never mark it ready and never merge it. Restructure the PR in place rather than stacking fixup
  commits on top.
- Never edit anything under `plans/`, and never edit user-facing docs pages under `website/src/content/docs/` or
  `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs pages").
- Follow `AGENTS.md` for Conventional Commits, changelog fragments, test authoring (`.agents/test-authoring.md` and
  `scripts/check-test-sleeps.py`), and validation (`.agents/test-evidence.md` and `.agents/validation.md`).
- Before every push of a plan bookmark, follow `plans/.agents/executing.md`, "Executing one plan", step 9 (confirm
  `queue status` still carries your claim id, push records, then push the bookmark).

## Review gate

Before finishing the PR, commission one fresh-context code review as an **explicit demand** for:

- **Model:** `gpt-6.3-astra`
- **Effort:** `medium`
- **Launch:** native sub-agent if available in the executing harness, otherwise via `scode-harness-shellout` (do not
  hard-code a CLI command).

Give the reviewer no conversation context — only the root of the executing checkout, the commit range or bookmark to
review, the path to a private findings file in your scratch directory, the full verbatim text of
`.agents/test-authoring.md`, and this charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved, checking modified or added tests against the
> supplied `.agents/test-authoring.md` checklist; report findings to the named file, most severe first, with the file,
> the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address all valid findings in the PR before launching the spec-compliance review (`plans/.agents/executing.md`,
"Executing one plan", step 8).

## Decision logging

Log major implementation or design decisions in `log.md` as they happen with a scannable `DECISION` label and the
alternatives considered.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation — no direct questions, no harness
question-tool prompts, no offers of optional work, and no turns waiting for confirmation (`plans/AGENTS.md`, "Unattended
means no questions"). Resolve routine implementation forks within the agreed scope and log them as `DECISION`. If
remaining work requires a decision only the maintainer can make (a material scope expansion, weakened guarantee, omitted
required behavior, or an unlisted maintainer-gated rule change), push everything consistent and block per
`plans/.agents/executing.md`, "Executing one plan", step 10. Put things the maintainer should know and optional
follow-ups into the closing report as statements.

## Done criterion

The goal is achieved when `plan/tailscale-user-applications/01-tailscale-user-applications` exists as an open draft PR
on GitHub, satisfies every acceptance criterion above and the latest `## Decisions` entry (if any), and has passed its
`gpt-6.3-astra` medium review gate, the spec-compliance review, and the required validation checks. Delivering the
report (`plans/.agents/executing.md`, "Executing one plan", step 11) is the executor's closing step, not part of this
goal.

## Spec compliance

Reviewed at planning against `main@origin` (`e1a2c98b6ebe672fffd8221165d23aaf870b7ce9`) via
`scripts/spec-for crates/farhelm-helm/src/ssh/tailscale.rs` and `scripts/spec-for --part hosts-connection` (unsharded;
one local `R-8NGCK` summary tightening applied below). During execution, run the spec-compliance review per
`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11 (for this one-PR plan, one review commissioned for
both scopes satisfies both steps) and handle any follow-up strictly under `.agents/spec-compliance-review.md`,
"Repeating a review". Any rule change not listed under `### Must change` below that qualifies under
`.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block (step 10). Verified local text and
spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-FQ3VN` (`CONTRACT/hosts-connection.md`): Keep Tailscale SSH host-key verification pinned to Tailscale-advertised
  keys without touching user `known_hosts` files.
- `R-B9B3D` (`crates/farhelm-helm/src/client/CONTRACT.md`): Keep stopping before SSH runs when Tailscale cannot resolve
  a peer or advertised host key.
- `R-DZNEH` (`crates/farhelm-helm/src/client/CONTRACT.md`): Keep the host row's `tailscale` bit traveling unchanged
  through handshake, container place check, and plan confirmation.
- `R-8MSQJ`, `R-NT5TW`, `R-725N9` (`crates/farhelm-helm/src/client/INTERNALS.md`): Keep Tailscale ControlMaster naming
  incorporating the resolved network path (including the userspace proxy executable), private socket-directory
  recording, and retirement of older generations.
- `R-039HR` (`CONTRACT/global.md`): Keep `HOME` and discovered executable paths as `OsStr` / `PathBuf` without lossy
  UTF-8 conversion; non-UTF-8 paths reaching `proxy_option` continue to be refused clearly.
- `R-0GZCQ` (`CONTRACT/global.md`): Keep returning a concrete, actionable error when no Tailscale executable is found.
- `R-0T985`, `R-569FE` (`CONTRACT/global.md`): Keep discovery within the local Unix account boundary and ignore relative
  `HOME` so CWD cannot hijack fallback resolution.
- `R-3EAYV` (`CONTRACT/global.md`): Keep userspace `ProxyCommand` quoting compatible with `sh`, `bash`, and `zsh`.
- `R-EF0DR` (`CONTRACT/global.md`): Keep non-macOS targets `PATH`-only (zero app-bundle fallbacks) and fall through
  cleanly to `/Applications/Tailscale.app` when `HOME` is unset, empty, or relative.
- `R-WKWRY` (`crates/INTERNALS.md`): Keep `cargo clippy --all-targets -- -D warnings` green.

### Must change

Both edits below follow directly from the maintainer's settled behavior and require no separate maintainer confirmation
under `.agents/spec-compliance-review.md`, "Rules that need the maintainer". Both are carried in PR 1 alongside the code
and test changes.

1. **`R-8NGCK`** (`CONTRACT/hosts-connection.md`) — _follows directly from settled behavior_:
   - **Current summary:**
     `The helm resolves a Tailscale host's node through Tailscale on its own machine (including a macOS /Applications/Tailscale.app install with no CLI wrapper on PATH); the destination is a node name, Tailscale DNS name or Tailscale IP, with an optional SSH login.`
     (with backticks on `/Applications/Tailscale.app`)
   - **Planned summary:**
     `The helm resolves a Tailscale host's node through Tailscale on its own machine (including a macOS Tailscale.app install in ~/Applications before /Applications, with no CLI wrapper on PATH); the destination is a node name, Tailscale DNS name or Tailscale IP, with an optional SSH login.`
     (with backticks on `Tailscale.app`, `~/Applications`, `/Applications`)
   - **Current detail:**
     `On macOS, a GUI-only /Applications/Tailscale.app installation with no tailscale CLI binary or wrapper on PATH works without a terminal environment or login-shell PATH lookup.`
     (with backticks on `/Applications/Tailscale.app`, `tailscale`, `PATH`)
   - **Planned detail:**
     `On macOS, a GUI-only Tailscale.app installation in ~/Applications or /Applications (checking ~/Applications before /Applications, matching Apple's user-before-local domain order) with no tailscale CLI binary or wrapper on PATH works without a terminal environment or login-shell PATH lookup.`
     (with backticks on `Tailscale.app`, `~/Applications`, `/Applications`, `tailscale`, `PATH`), with `enforced_by:`
     updated to include the new/updated discovery unit tests alongside the existing entries and `review`.

2. **`R-4B4CD`** (`crates/farhelm-helm/src/client/CONTRACT.md`) — _follows directly from settled behavior_:
   - **Current summary:**
     `With Tailscale on, each SSH boundary resolves the peer with a bounded local tailscale status --json and reaches userspace peers via tailscale nc (falling back to /Applications/Tailscale.app/Contents/MacOS/Tailscale on macOS and unconditionally setting TAILSCALE_BE_CLI=1 on every Tailscale child), and OpenSSH verifies the host key against a private known-hosts snapshot under the helm's state directory.`
     (with backticks matching the file's style)
   - **Planned summary:**
     `With Tailscale on, each SSH boundary resolves the peer with a bounded local tailscale status --json and reaches userspace peers via tailscale nc (falling back to ~/Applications/Tailscale.app/Contents/MacOS/Tailscale then /Applications/Tailscale.app/Contents/MacOS/Tailscale on macOS and unconditionally setting TAILSCALE_BE_CLI=1 on every Tailscale child), and OpenSSH verifies the host key against a private known-hosts snapshot under the helm's state directory.`
     (with backticks matching the file's style)
   - **Current detail (Discovery sentence):**
     `Discovery checks PATH for tailscale and, on macOS, falls back to /Applications/Tailscale.app/Contents/MacOS/Tailscale.`
     (with backticks matching the file's style)
   - **Planned detail (Discovery sentence):**
     `Discovery checks PATH for tailscale and, on macOS, falls back to ~/Applications/Tailscale.app/Contents/MacOS/Tailscale (when HOME is set to a non-empty absolute path) and then /Applications/Tailscale.app/Contents/MacOS/Tailscale, matching Apple's standard user-before-local Applications domain precedence.`
     (with backticks matching the file's style), with `enforced_by:` updated (keeping the leading `/` on
     `test:/crates/...`) to include the new/updated discovery unit tests alongside the existing entries and `review`.

### Concern answers

- **`R-3BX7G` (supervisor wire):** no — changes only local macOS Tailscale binary discovery; no wire messages, framing,
  hello, streams, or stored launches change.
- **`R-6D400` (terminal/agent hosts & snapshots):** no — touches neither host crate.
- **`R-RDJKN` (release site & feedback):** no — no network endpoint changes.
- **`R-ZM4W8` (persisted state / restart survival):** no — no schema, file format, state-directory layout, or stored
  default changes; existing ControlMaster naming (`R-8MSQJ`) and retirement (`R-725N9`) handle a changed userspace proxy
  executable path automatically.
- **`R-QMPWJ` (older sessions / resumed conversations):** no — no session or conversation path changes.
- **`R-C5698` (installer / updater / release layout):** no — touches no Farhelm installer, updater, uninstall, or
  release artifact (only inspects third-party `~/Applications/Tailscale.app`).
- **Older/newer component wire/persisted format/default:** no.
- **Survives restart of helm/supervisor/desktop or running session after update:** no.
- **Installer/updater layout, Mac bundle, or release site:** no.
- **CLI surface agents are taught or what an agent sees in its terminal:** no.
- **Outbound connection, credential flow, trust decision, or destructive action:** no — local executable lookup stays
  within the user's Unix account (`R-0T985`), `PATH` already precedes app bundles, relative `HOME` is ignored, and
  Tailscale host-key verification (`R-FQ3VN`) is unchanged.
- **Per-harness or per-provider branch outside `AGENTS.md`, "Code rules":** no.

## Release note

No release note needed.
