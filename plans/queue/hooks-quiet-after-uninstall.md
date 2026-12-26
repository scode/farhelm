# Keep installed Grok and Antigravity hooks quiet after uninstall

## Request and settled scope

From `TODO.md`, “Plan follow-ups”.

> - **Keep installed Grok and Antigravity hooks quiet after uninstall.** The agent keeps running the hook command even
>   after the program it calls has gone (R-VH2PB,
>   `review_feedback_queue/uninstall-leaves-grok-and-antigravity-hooks.md`).
>   - Check for the executable in the installed commands, including custom Grok locations. When absent, exit quietly
>     with the empty response Antigravity expects. Keep naming leftover files at uninstall for users who can remove
>     them.
>   - Verify how each agent runs the command with a non-POSIX login shell. Fall back to correcting the consent text only
>     for an agent that doesn't use a shell to run hooks.
>
>   From plan `host-uninstall-is-complete`.

The maintainer adopted Q1 of `product-council/decisions/2026-12-26-host-uninstall-is-complete-review.md`. A second
installation may share these files. Keep them in place. Existing commands gain the guard on the next successful opted-in
refresh by an updated supervisor on that host. Updating the desktop alone leaves remote hooks unchanged (R-0776A).

## Implementation and acceptance

1. Before choosing syntax, follow `.agents/real-agent-tui.md` and establish separately how Grok Build and Antigravity
   TUI invoke commands, including a non-POSIX login shell. Record evidence and versions. Use supported documentation and
   existing fixtures or isolated permitted checks. Don't spend real agent turns or touch live configuration. Unknown
   behavior is no proof of direct execution. If evidence is unavailable, follow the blocking procedure for the affected
   work.
2. Read the harness map in `crates/farhelm-supervisor/src/agent_kind/mod.rs`. Extend the existing vendor command
   builders in grok.rs and antigravity.rs, reusing persistent_hooks.rs and current quoting. Test the exact quoted
   absolute session program path the supervisor supplies (the forwarder in the Mac versioned layout, the supervisor's
   own program elsewhere). When executable, have the guard `exec` that same path with the existing internal hook
   arguments. Preserve the environment subject to R-YMYVG, stdin, stdout, stderr, exit status, emitter attribution and
   outer timeout. Keep the existing hook and trampoline recognition unchanged. Never fall back to PATH. When absent or
   non-executable succeed without diagnostics, with no output for Grok and exactly `{}` plus newline for Antigravity.
   Never suppress a real invocation failure wholesale.
3. Only for a proven direct-exec agent leave that command alone and correct its own consent in
   `crates/gui/farhelm-gui/src/hook_setup.rs` to explain that after uninstall the hook can fail until the named files
   are removed. Keep shared wording truthful for the other agent. No migration, uninstall deletion, new consent, startup
   scan or persistent helper.
4. For each proven direct runner test unchanged command bytes and corrected consent instead of guard behavior. For shell
   runners replace the Grok five-word assertion in service/core/tests/persistent_hooks.rs where applicable and prove a
   recording forwarder receives the arguments with the versioned program absent, update the vendor JSON expectations and
   run the generated commands against temporary executables, including spaces and quotes, custom Grok home, present,
   removed and non-executable cases. Assert exact streams, status, arguments and payload. Check opt-out, refresh of
   older bytes, manual hook preservation, existing hook identity and local and remote uninstall disclosures. Remove or
   narrow `review_feedback_queue/uninstall-leaves-grok-and-antigravity-hooks.md` with the fixing PR.

## Execution

First verify that the nearest Git worktree (including a .git file) or jj workspace containing the session directory has
a remote for `scode/farhelm`. On mismatch stop, write nothing, including the log, and report that execution needs a
Farhelm checkout. Never try an enclosing checkout. All project paths are relative to the checkout the executing session
runs in.

Follow `plans/.agents/executing.md`, “Executing one plan”. After claiming, resolve the record
`plan/hooks-quiet-after-uninstall` with `cargo xtask records path plan/hooks-quiet-after-uninstall` and immediately
invoke `agent-resumeable` with the resolved absolute path to its `log.md`. Start fresh only if absent. Otherwise read it
all, reconcile with GitHub, local state and current Decisions and resume per steps 5–7. Follow
`plans/.agents/outside-files.md`, “Files outside the repository”, “The maintainer's settings” and “When records are
pushed”.

### Resource watchdog

Right after the resume protocol, before delegating anything, resolve the installed `scode-build-goal` skill's
`scripts/watchdog` with `realpath`. Start your own Deno watchdog each session. Keep
`farhelm-plan-hooks-quiet-after-uninstall-watchdog.json` in the executing checkout's parent directory, outside the
record. Reconcile a fresh earlier heartbeat first. Stop the previous owned monitors by recorded handles or their sampler
by the recorded pid before replacing it. Log handles, directories, delivery method, status and watched paths, and
include running state in handoffs. Ignore callbacks you didn't arm. Stop owned monitors at close.

Use `observe --status <file>` first, then `sample --status <file>` every 60 seconds with a separate `--path` for
checkout, home, system temporary directory, status directory and session scratch. Restart with any new worktree or build
on another filesystem included. Keep default alerts (disk below 5 GiB or a quarter on volumes smaller than 20 GiB, or
below both 10% and 20 GiB, memory including cgroup below both 10% and 4 GiB). Expect repeats after another quarter lost
and a recovery notice.

In Claude Code use paired 30-minute Monitors. Treat every line as a notification, rearm both on expiry or restart,
observer first, then check. An unexpected exit is a failure. In connected interactive Codex use separate
`skillette-codex-wake-on-exit` runs via `skillette`, observer with `--exit-on-event`. Acknowledge exit 10 at turn end,
rearm the observer and check. On STALE stop the hung sampler through its handle, inspect its stdout log for missed
alerts and replace it. Sampler exit is a failure. Stop via TaskStop or wake-on-exit stop as appropriate.

Prove delivery each session before real monitoring on separate scratch statuses with `--interval 5`. Verify ALERT from
`--synthetic-alert`, exit from killing the throwaway sampler by its status pid, and STALE within two intervals of a
missed sample with observer first and `--stall-after 2`. Stop the probes. For noninteractive Codex, unavailable
callbacks or failed verification log why and sample in the background. Never poll on a timer or rely on exits for live
alerts.

Run `check --status <file>` after arming, on events, before every workload launch including the first on resume and at
returns, PR boundaries and handoffs. Pause launches on shortage, stale or unreadable monitoring, errors, death or
missing Deno. Free only owned gated worktrees and caches, wait for or stop the responsible owned worker, restore
monitoring and require a passing check even after recovery. Log an unrelieved shortage or repeated pre-sample death or
read failure as a blocker. Retry the latter only at a natural boundary.

### Scope and review

Explicit no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate your work to weaker models or lower effort. Consider same-model, same-effort help
for speed without sacrificing quality, isolating concurrent writers in separate worktrees or jj workspaces. Own
integration and all PRs. Use native agents or `scode-harness-shellout` when the required model isn't native. Exempt the
demanded PR reviewer and all checks in `plans/AGENTS.md`, “Sub-agents this file requires”, including resume check,
Blocked and report cold reads, spec review and user-facing text review.

Before a substantial departure or another round of repeated repairs to one component, reassess with a fresh reviewer at
your model and effort. Reuse an adequate checkpoint. Give the request, decisions, outline, constraints, diff, proposed
departure, need, rejected simpler option and a private output path. Use this charter.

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

Keep delegates within the outline. At handoff have them identify unapproved dependencies, checks and unfinished work,
leaving those mechanisms unbuilt. Under `plans/AGENTS.md`, “Unattended means no questions”, ask nothing in conversation,
even optional questions or offers. Decide routine forks, remove needless machinery and log consequential choices and
alternatives immediately as DECISION. Reviews and logs grant no authority. For uncovered scope expansion, weakened
guarantees or omissions continue independent work then block under step 10. Apply later scope reductions to code and
gates. Put observations and possible follow-ups in the report.

### Delivery

Use `jjstack` for small linear draft PRs on step 6's `main@origin` base or this plan's own resumed stack only. Use
`plan/hooks-quiet-after-uninstall/<nn>-<short-name>`. Keep that base through delivery. Restructure corrections into
their owning PRs, including earlier runs. Check claim and push records per step 9 before every bookmark push. Never mark
ready or merge. Follow `AGENTS.md`, “Conventional Commits”, “Changelog fragments” and “Tests and validation”. Leave
`plans/` to the queue script. Never edit `website/src/content/docs/` or `scripts/docs-shots/`. Remove the quoted TODO in
the last code PR. Remove or narrow covered feedback in the fixing PR per `review_feedback_queue/AGENTS.md`.

Before finishing each PR require one fresh-context **Opus high** agent with no author conversation. Give the execution
root, range or bookmark, acceptance criteria, private findings file and applicable test checklist verbatim. Review
correctness, bugs, missed cases, invariants, design fit, simpler alternatives and language idioms. Write findings by
descending severity with file, quoted code, problem and smallest fix. Change nothing else or any VCS state. Resolve
findings before moving on.

Done means every draft PR exists, passes its gate and together they meet acceptance and the latest `## Decisions`, which
override this text. Report delivery and close follow separately under steps 11–12.

## Spec compliance

Run the whole-stack review under `plans/.agents/executing.md`, “Executing one plan”, step 11, then its applicable
wording review. Follow `.agents/spec-compliance-review.md`, “Repeating a review”. Block at step 10 on any unlisted
change needing maintainer approval. Verified local text and spec corrections do not restart ordinary review, scope
reassessment or unaffected runtime checks.

### Must honor

- R-KPPX6, R-VPWKV, R-3S0KP, R-0WHNW — Preserve optional setup, its explanation and its failure reporting.
- R-J5SR4, R-3EAYV, R-039HR, R-RKENV — Verify supported vendor versions and retain Farhelm's shell and path limits.
- R-WCS3E, R-HR0F4, R-4RW2Y, R-DZ94T — Keep the same agent generations, owned files, events, stable program, credential
  source and manual-hook boundary.
- R-QGPGP, R-EDK1T, R-64K90 — Refresh atomically under existing consent and host policy.
- R-8637G, R-ZQ2KZ, R-33B77, R-1MZQ5, R-7D4YH — Preserve authority, durable consent and accepted retry choices.
- R-AHMF8, R-TMZS8 — Keep vendor configuration edits within their existing scope.
- R-F9NYV, R-3ZGTQ, R-Z9T8Q, R-EM332, R-B7TTN, R-ANJE2 — Preserve silence, bounded behavior, Antigravity's single reply
  and absence of an announcement.
- R-V7BFG, R-YMYVG — Replace the guard process with the existing binary and preserve arguments, environment, streams and
  status.
- R-A2BX8, R-9GJ9F, R-KGEXY, R-ZD671, R-V6CP2, R-6TQQR — Keep old commands, paths and meanings usable across updates.
- R-ND8DR, R-DA984, R-5AK0E, R-CJJP4 — Use the existing session program in each installation layout.
- R-P6AC4, R-ESFX7, R-WH6NC, R-HP63B, R-EKKH5, R-1Q22S — Preserve hook grammar, timeout, recognition and vendor
  discrimination.
- R-T2GB1, R-ZWC3B, R-5JY58, R-J9N9H, R-H4XZZ, R-A01NM, R-4JAN2, R-JCVYT, R-JJ44G — Preserve attribution, process pins
  and report admission.
- R-NVQND, R-M5VE1, R-2XD34, R-B8WFP, R-8JX2B — Preserve the existing reporter's payload, identity and environment
  contracts.
- R-CB872, R-FYSQJ — Keep per-launch setup results and diagnostic eligibility.
- R-E9EEE, R-P7V02, R-GD5AH, R-C7RX7 — Preserve local retention, discovery limits and disclosures.
- R-D9RM5, R-8E8F5, R-XFTKT — Preserve remote inspection and confirmation disclosures and the brief completion notice.
- R-JTDBW, R-2743Q — Keep consent help searchable and switch behavior unchanged.
- R-C30Z4, R-48XTJ — Keep Antigravity (Farhelm) outside persistent setup and decisions in the mapped harness homes.
- R-FZ8NX, R-5CS5T — Preserve feature compatibility and local/remote parity.
- R-7NVTN keeps startup cleanup unchanged.
- R-19ZMS, R-9GWFY — Keep tracking working across Mac updates without requiring an uninstalled executable.
- R-EMBB6, R-FXNS8 — Preserve launch environment and credential semantics.
- R-PHNHV, R-T37C2, R-4Y697, R-XQKAZ — Keep the persistent reporter in vendor configuration and declared Grok commands
  unprobed.
- R-1A9YK, R-QCJ51 — Preserve verified setup diagnostics and persistent setup failure notifications.
- R-24QZG, R-S5SEF, R-RAMF6, R-86WE2 — Preserve positional attribution, process pins and child-report exclusion.
- R-K532M — Newly provisioned binaries keep accepting existing session commands.
- R-SRHNS, R-5B3DS and R-7340V protect integration placement and the forwarding path.
- R-TN3Y6, R-Q6EV7, R-J0AV3 and R-4TKCD keep attribution and reporter admission intact.
- R-JWRWJ and R-MN1BR preserve silent-hook diagnostics.
- R-STXSN, R-SMCM7, R-F64VS and R-4DGJ9 keep product rules authoritative and confirmed decisions consistent.
- R-V7NRR — Preserve declared-harness argument expansion and reporter environment scrubbing.
- R-7PZ55 — Do not introduce another reader of authored launch commands.
- R-9KS5Z — Keep the shared process pin independent of the conversation locator.
- R-ARM0G — Preserve atomic admission of the pin and conversation.
- R-6XA7Y — Preserve quiet hook refusal when version acquisition fails.
- R-C7QWK — Preserve the existing silent-hook notification conditions.
- R-RT1AZ — Keep the warning diagnostic only.

### Must change

In the PR changing each behavior, edit the following clauses in summary and detail together, retaining unrelated
qualifications. Check history, record lasting decisions in the owning HISTORY, update enforcement references and run
`python3 -B scripts/spec-for check`. These edits follow directly from the adopted behavior. The wording is proposed.

- R-VH2PB currently says “Installed hooks persist and run outside Farhelm, only answering the agent; turning setup off
  leaves them and names the path, and uninstalling leaves them too (detail); both agents launch without them.” Current
  detail “The hook change persists on the machine, and the hooks run in sessions outside Farhelm too, where they only
  answer the agent. Turning setup off leaves the files in place, and the setting names the path to remove. Uninstalling
  Farhelm leaves them too (R-S2GM6, R-D9RM5). The program they name is then gone, so they answer nothing until the user
  deletes them or a Farhelm installed later provides that program or sets them up again (R-KPPX6).” Replace that clause
  with “Outside Farhelm, installed hooks only answer the agent. Turning setup off leaves them and names the removal
  path. Uninstall leaves them too. Shell commands installed or refreshed by an updated supervisor check the named
  program and succeed quietly when it is missing or non-executable, with no output for Grok and an empty JSON object and
  newline for Antigravity (older commands and direct execution in detail). Both agents launch without hooks.” Proposed
  detail “The hooks stay on the machine and run in sessions outside Farhelm too, where they only answer the agent while
  Farhelm is installed. Turning setup off leaves the files in place, and the setting names the path to remove.
  Uninstalling Farhelm leaves them too (R-S2GM6, R-D9RM5). When the agent runs hook commands through a shell, a newly
  installed or refreshed command checks the program it names. If the program is missing or non-executable, the command
  exits successfully without diagnostics. Grok gets no output. Antigravity gets `{}` and a newline (R-F9NYV). Older
  commands can fail after uninstall until an opted-in start under an updated Farhelm successfully refreshes those files
  (R-KPPX6). If an agent runs its hook directly without a shell, its consent text warns that the hook can fail after
  uninstall until the user removes it.”
- R-DZ94T currently says “uses the stable `farhelm` forwarder” Replace that clause with “uses the session program (the
  forwarder in the Mac versioned layout, R-ND8DR, and the supervisor's own program elsewhere, R-CJJP4)”
- R-S2GM6 currently says “names the retained data folders it knows and the hook files it finds on completion” Replace
  that clause with “reports known retained data folders (including none, exclusions and preview wording in detail) and
  names discovered hook files with deletion instructions in both preview and completion”

### Concern checks

R-ZM4W8 yes for the command bytes written into persistent vendor configuration. Checked both store CONTRACTs and the
durability-and-upgrades and settings-and-preferences parts. R-QMPWJ yes for the commands existing sessions can still
invoke. Checked SHARED/running-sessions.md, the terminal-host and agent-host CONTRACTs, durability-and-upgrades and the
supervisor's direct_agent CONTRACT. The persistent hook changes apply only to terminal agents. Same JSON schema, events,
paths, CLI and token source. Update byte fixtures. Existing files remain accepted. R-C5698 no, uninstall reads the same
paths and installer layout stays fixed. Yes for agent-visible hook responses, routed through the harness parts. No
taught CLI, new trust, network, credentials or destructive action. The running-sessions trigger applies. The vendor
string change needs semantic review. In the R-VH2PB edit name the direct runner only if proven, otherwise omit all
references to direct execution from summary and detail. Keep review enforcement alongside new tests. Record why the
files stay, the refresh limit and any exercised fallback with evidence in spec-lore/HISTORY.md. R-DZ94T and R-S2GM6 are
summary alignments only. Keep their existing detail, history and discovery limits. In the hook PR add a narrow path
trigger in `CONTRACT/index.md` opening `crates/farhelm-supervisor/src/service/capture/INTERNALS.md` for grok.rs,
antigravity.rs and persistent_hooks.rs in agent_kind. The dependency reaches only the public contract. Verify the three
paths now route to R-1A9YK, R-24QZG, R-S5SEF and R-RAMF6, since the command must preserve both attribution and setup
diagnostics.

R-3BX7G and R-6D400 no. No supervisor wire, terminal or agent host protocol, stored launch, snapshot or negotiation
changes. R-RDJKN no. Release and feedback endpoints stay unchanged. No new per-harness or provider branch in shared
code.

Check ownership and implementation edges for each changed file, including narrow rule pins, dependencies, participants
and website mappings. Trace affected consumers against the changed clauses. Keep other public contracts stable. Cite
external guarantees by ID in comments and explain local reasoning. Inspect touched warnings and open questions and add
truthful missing routing in the owning PR.

## Release note

No release note now; ask during the release.
