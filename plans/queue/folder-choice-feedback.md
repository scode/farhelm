# Keep Folder clicks on the intended choice and explain missing folders

## What the maintainer settled

On review of [#7164](https://github.com/scode/farhelm/pull/7164/changes), the maintainer chose “Go with the council's
opinion where they are confident” and continued the effort. See the
[decision](../../product-council/decisions/2026-12-28-browse-launch-folders-review.md). Cover both Plan follow-ups from
`browse-launch-folders` in New and Clone.

- Explain why Browse omitted folders whose names aren't valid UTF-8. Show a count, examples and rename advice without
  hiding usable folders. Stop for reassessment if this needs more than a compatible addition to the listing and a
  warning. From plan `browse-launch-folders`. Effort: `efforts/user-experience-tweaks.md`.
- Ignore a click if a different folder, host or home choice replaces the pressed row in the Folder dropdown. Test a
  refresh during the click. From plan `browse-launch-folders`. Effort: `efforts/user-experience-tweaks.md`.

Leave completion while typing, large directory coverage and session navigation to separate work. Keep the existing link
and Parent behavior, launch and permission checks, history and user data intact. Never rename anything. The maintainer
chose Opus High for each implementation PR.

## Proposed stack and acceptance criteria

### 1. Ignore a click that ends on another choice

Press Local home on a remote host. If one recent folder becomes two before release, Home can take that spot. Both put
`~` in Folder and only one switches to the local machine. The wrong pick is a risk identified in review. Don't claim a
reproduction without seeing it.

In `crates/gui/farhelm-gui/src/launcher/view/folder_list.rs` replace positional element IDs with stable choice IDs
following the recent setup precedent. Distinguish recent, Home and Local home even when they would fill the same text.
Carry both display_cwd and canonical_cwd through filtering for the ID. Two launches through a repointed symlink may have
the same display spelling on the same installation. Test that pair. Keep selecting the original display spelling.
Include the full unescaped paths and the relevant machine and installation identity so a replacement can't inherit a
press.

Follow search_option_id in view/search.rs for length-prefixed text so even a tooltip suffix cannot collide. Keep raw
text out of rendered labels and accessible names. Check hover and click state. Keep the existing option control and
presentation rules for mouse, keyboard and screen readers. Use host sentences for any changed host help. Keep the
captured installation and existing stale pick refusal even when a click from an old frame is dispatched. Preserve
filtering, ordering, keyboard selection, focus and default seeding.

The first applicable reply can seed a waiting untouched default. Later history refreshes on that installation never
reseed it.

Exercise real pointer down, refresh, repaint and release at the same location using the existing GUI test harness. Check
that release chooses nothing and leaves host and folder as they were after refresh. Cover Local home becoming Home, a
replaced recent and identical paths on different installations. A fresh click must still work. Adapt positional
selectors in folder_list_tests.rs and folder_default_tests.rs and check other callers. Keep the old frame retarget test
meaningful.

### 2. Explain omissions in the existing Browse result

In `crates/farhelm-supervisor/src/service/core.rs` count immediate child directories rejected for invalid UTF-8 in the
existing bounded scan, after directory classification including links. Never count files, unreadable types or unexamined
entries. Preserve the separate policy for valid names with controls and refusal of unusable targets. Keep a few short
display-only examples of the offending names. Make undecodable bytes recognizable as best possible. Never interpret an
example as a path or use it for a filesystem operation.

Carry one optional diagnostic (count and bounded examples) with the listing through the service handler,
`farhelm-proto`'s DirectoryListing, helm client and sessions handler and BrowseDirectoryReply in session_requests.rs.
Use the existing tolerant encoding with absence as the old behavior, omitting the field when empty. Check both
directions on both boundaries within the same protocol version. Update test constructors including the three membership
replies in crates/farhelm-helm/src/agent_requests.rs with None. Older hosts can't supply the warning. No component
relies on it to authorize, choose or resolve anything. Verify compatibility against the actual decoders and protocol
rules. If this takes more than a compatible reply extension and warning, block for reassessment. Never contort the
protocol to avoid a bump.

Keep the limits of 1,024 scanned entries, 200 children, 4,096 bytes per path and 64 KiB per reply. Account for the
diagnostic in the existing encoded size calculation, including escaping, conservative request ID and flags and frame
overhead, even with no children. Keep the sample small enough to fit with maximum legal fixed fields and leave room for
usable siblings. Preserve ordinary before hidden sorting. Report genuine cuts separately via truncated, including cuts
for encoded size. Invalid names alone don't mean the scan hit a limit. Keep membership_only free of enumeration,
diagnostics and history refinement. No second request, persistence, new worker or extra filesystem pass.

In launcher/view/browse.rs attach the warning to the successful listing. Show it beside the children in the existing
status area, including when every folder was skipped. For example, “Skipped 2 folders with names that aren't valid
UTF-8. Examples include ‘old�’ and ‘src�’. Rename them on this host to use them in Farhelm.” Scope the count to folders
actually checked. Replace a misleading empty message, keep separate partial-list guidance when applicable and never
suggest typing an unsupported path. Bound host data on receipt, decode each example as HostText and use the existing
HostText and HostSentence escaping for visual and accessible text.

Keep the warning readable and noninteractive. Keep valid siblings, Parent and Use available. Preserve the last readable
level and its warning alongside a navigation error. Replace both on success and discard both on dismissal or
invalidation. Ignore stale replies. Keep the existing pending guards on Browse, Launch, Save and listing actions,
intentional cancellation on edits and Cancel, and focus return. Only Use commits a browsed folder.

In this PR add the feature rule under `CONTRACT/launcher-flow.md` beside R-BMT37, with enforcement references to the new
tests. Pin its new ID in implements_rules in the CONTRACTs for crates/farhelm-proto,
crates/farhelm-supervisor/src/service and crates/farhelm-helm/src/client. Each can drop the warning. Check the other
affected module mappings and co-change contracts as needed.

Exercise actual invalid names on Linux, mixed and all-skipped directories, valid control names, links and files, scan
and encoded limits with escape-heavy input, absent and present diagnostics between builds sharing one protocol version,
helm forwarding and membership checks. Extend browse_tests.rs for warning lifecycle, hostile examples, empty and partial
lists, continued navigation and Use. Run focused tests for both PRs per repository instructions and inspect changed
rendered scenes.

## Execution

First confirm the nearest enclosing Git worktree or jj workspace (including a .git file) has a remote for scode/farhelm.
Otherwise stop without writing even a log, report the wrong checkout and require starting in that project. Never fall
back to an enclosing checkout. Resolve project paths from this root.

Immediately use agent-resumeable with the absolute log.md path in the directory from
`cargo xtask records path plan/folder-choice-feedback` after claim. A missing log means start fresh. Otherwise read it
all and resume after checking the actual VCS state, PRs and Decisions. Follow plans/.agents/executing.md, "Executing one
plan", including its independent resume check, claim and records checks before every push, and no rebase after step 6.
Log consequential choices and alternatives as DECISION when made.

Use no-workhorse mode. Never load, invoke or follow scode-galaxy-brain or scode-model-routing. Stop galaxy-brain if
already active. Never give your own work to a weaker model or lower effort. Consider same-model, same-effort delegates
for speed where quality holds, in separate worktrees or jj workspaces if needed. You own integration and all PRs. The
checks in plans/AGENTS.md, "Sub-agents this file requires", including resume, cold reads, spec compliance and wording
review, and the reviews below are exempt and retain their assigned models. Launch natively where available, otherwise
through scode-harness-shellout.

### Resources

Immediately after resume setup, before delegating, use the Deno scripts/watchdog beside scode-build-goal's SKILL.md
(resolve with realpath). Watch memory including cgroups and disk through close. Keep
`farhelm-plan-folder-choice-feedback-watchdog.json` in the executing checkout's parent. Pass sample one --path each for
checkout root, home, system temporary directory, status directory and own scratch. Restart to add worktrees or build
directories on other filesystems. Sample every 60 seconds. Use defaults (disk below 5 GiB or a quarter on volumes below
20 GiB, or below both 10% and 20 GiB. Memory below both 10% and 4 GiB. Alerts repeat per further quarter lost and on
recovery).

Log handles, run directories and IDs, paths and delivery method, carrying state through handoffs. Reconcile previous
monitors on resume. Stop a fresh prior sampler via recorded handles or its verified pid before replacing it. Ignore
foreign callbacks. Each session first verify the same mechanism in scratch on separate throwaway status files at
--interval 5. Prove --synthetic-alert delivers ALERT, killing the sampler via its recorded pid reports exit and
--stall-after 2 with observer first gives STALE within two intervals of a missed sample. Stop those runs.

Use --status with the chosen file on observe, sample and check. In Claude Code use separate 30-minute Monitors, observer
first. Treat output lines as notifications, exit as failure. On expiry or restart stop the pair, rearm both and check.
In interactive Codex use skillette-codex-wake-on-exit, first observe --exit-on-event then sample as separate runs. Check
and continue working. Callbacks arrive at turn end. Acknowledge owned callbacks. Observer exit 10 reports an event or
stale heartbeat. Rearm the observer, stop a stale sampler through the helper, handle any stdout alerts and replace it.
Check again. Sampler exit is failure. Without either mechanism, including one-shot Codex or failed verification, log
that and use a background sampler with boundary checks. Never poll on a timer or lengthen the interval.

Run check before each workload launch, including on resume, and on returns, PR boundaries and handoffs. ALERT, WORSE or
shortage pauses launches. Reclaim owned finished worktrees and caches, wait for or stop the responsible owned delegate.
Log a blocker if insufficient. STALE, ERROR, unexpected exit, stale or unreadable check or missing Deno pauses launches
until restored. Stop a hung sampler before replacing it. Log repeated failure before first sample or persistent read
failure and retry only at the next natural boundary. Resume only on passing check, also check on RECOVERED or FRESH.
Stop owned monitors at close with TaskStop or wake-on-exit stop.

### Stack and review

Use jjstack for a linear stack of small draft PRs on main@origin or your own resumed stack per step 6, bookmarks
`plan/folder-choice-feedback/<nn>-<short-name>`. Restructure any of your own PRs, including resumed ones, instead of
stacking corrections or temporary code. Never mark ready, merge or edit plans/. Follow AGENTS.md, "Conventional
Commits", "Changelog fragments" and "Tests and validation". Leave website docs and screenshot scenarios alone.

Before finishing each PR require one fresh independent Opus High reviewer. Supply runtime repo root, range or bookmark,
request, acceptance criteria, the full test-authoring checklist for tests and a private findings path. Give this
charter. Review the PR for correctness, bugs, unhandled cases, invariant failures and wrong behavior against acceptance
criteria, design fit and simpler designs, and idiomatic code. Write findings to the named file most severe first with
file, quoted code, problem and smallest fix. Change nothing else and touch no VCS state. Address findings before moving
on.

Before a substantial departure or another repair round after repeated corrections to one component, reassess necessity
with a fresh reader at your model and effort. Reuse a suitable review checkpoint. Supply request, decisions, outline,
current diff, proposed departure, need, rejected simpler alternative and private findings file. Give this charter.

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost. Never propose generalizing beyond the uses the plan actually has. Weigh the two against each other. A plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements. Identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file. Change no
> product files or VCS state.

Bound delegates to the outline. Have them report dependencies, checks and incomplete work without implementing
unapproved mechanisms. Decide routine forks including in-scope reuse choices after reassessment and log them. Drop
unnecessary proposals and remove obsolete code and gates after authorized scope reductions. Never ask anything in
conversation, even optional questions. If a material departure, weaker guarantee, omission or required authorization
lacks a settled fallback, pause dependent work, finish independent work and block under step 10. Review and logging
grant no authority. Put caveats and possible follow-ups in the report.

Remove both covered TODOs in the final code PR. Leave the brief, status, direction, decisions, review section and new
TODOs to plan review. Reassess in the report what remains worth doing and how far to plan, including whether these
changes affect the separate completion question. Done when the open draft stack meets the acceptance criteria and latest
Decisions and every PR has passed its gate. Then follow steps 11 and 12 for final reviews, delivery and close.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

Run the whole-stack review in `plans/.agents/executing.md`, "Executing one plan", step 11. Apply
`.agents/spec-compliance-review.md`, "Repeating a review". Block for any unlisted rule change that needs the maintainer.
Verified local text and spec corrections don't restart ordinary code review, scope reassessment or unaffected runtime
checks.

### Must honor

- R-039HR Refuse non-UTF-8 paths by name as well as possible. Replacements are for display only.
- R-0GZCQ Keep failures actionable and the dialog open.
- R-2N1JJ Keep a slow scan confined to its host.
- R-KJ5VF Use the same Browse behavior for the same destination.
- R-KT45S Give a supervisor no authority outside its host.
- R-BN9KY Treat the diagnostic as untrusted.
- R-569FE Protect against accidental retargeting.
- R-Y8JWQ Choose the proper wire shape and stop for reassessment if compatibility fails.
- R-8F135 Keep supervisor traffic on the proto wire.
- R-07KG1 Keep GUI access on the helm API.
- R-TPVZ8 Keep wire compatibility testable with framing cases.
- R-PHRDP Keep the supervisor independent of host kind.
- R-07RYQ Escape hostile text visually and accessibly.
- R-7KPFS Decode host examples into HostText immediately.
- R-BHA03 Use the shared escaping element.
- R-V21EK Isolate each host value within a sentence.
- R-N9C6S Combine host values with app words only through HostSentence.
- R-95RYK Use host sentences for hover help naming host values.
- R-3K9DF Keep raw values for operations and escape for display.
- R-YQCPT Keep untouched loaded folder spelling literal until edited.
- R-JH3ZF Keep target-host absolute or home-relative paths.
- R-A9P49 Resolve home on the target supervisor.
- R-YAFBF Browse the selected host.
- R-46T81 Keep progress, prior level on failure, dot folders last, Use, Cancel and focus return.
- R-BMT37 Bound search to history and Browse to one level.
- R-6S59J Keep the automatic check separate from Browse.
- R-WEB5Y Keep automatic warnings advisory.
- R-X1DWV Discard stale and inconclusive checks.
- R-ZW3TV Preserve the eight recent entries, filtering, labels and both resets.
- R-0XVZ2 Only arrows highlight. A choice fills without launching and Local home pins local.
- R-NE0C2 Keep the dropdown dismissal and reopening rules.
- R-N11FS No dropdown for managed checkouts.
- R-5QZ93 Scope history to the target installation.
- R-EJQPF Keep history picks bound and Browse picks unbound.
- R-DVF7R Keep the row fallback for identity-less hosts.
- R-FB2G4 Preserve New's default precedence.
- R-QNDMB Preserve untouched seeding and never overwrite the draft on refresh.
- R-GRJYD Keep Browse beside Folder.
- R-E3V4R Keep the launcher Tab order.
- R-9XP79 Enter picks a highlight or launches with none.
- R-9RDJC Never launch on held Enter.
- R-1AA63 A warning never takes focus.
- R-R6TZG Make the whole warning accessible.
- R-RBT5F Protect typing, caret and focus during refresh.
- R-RPNXY Close one layer per fresh Escape.
- R-6V6DF A fresh click works and a double Close dismisses only one part.
- R-W4PPP Keep the listing keyboard-scrollable.
- R-G9KB0 A replacement target cannot inherit a press.
- R-P2EH0 Keep arrow selections usable after scrolling.
- R-QH32R Refuse stale highlights.
- R-XRNS6 Preserve existing guards for input ahead of updates.
- R-NX2GG Keep the old-frame refusal path.
- R-E830M No GUI per-request timeout.
- R-T2TN6 Verify behavior in the GUI harness.
- R-SAMRN Key rows by domain identity, never position.
- R-N05K3 Use the seeded scheduler for async GUI tests.
- R-T7BJX Settle outside window updates and render before querying.
- R-HSMRA Use the fake ordered channel and executor timers.
- R-RQX27 Exercise the production render path.
- R-392EN Keep automatic checks serial.
- R-K306Y Share the two existing browse workers.
- R-V3TH6 Keep the dropdown on its non-focusing popover.
- R-4KRJE Start with no highlighted folder.
- R-GTHSB Bind the folder suggestion to its offering installation.
- R-0ASCM Keep 36-character escaped labels and full escaped names and help.
- R-6F4V1 Seed once from the first applicable reply.
- R-CK99T Capture the installation at offer time.
- R-VWK8B Undo retires pending Browse authority.
- R-NJES0 Keep option labels, roles and help.
- R-1A6DV Keep field-driven OptionRow controls.
- R-EC8PY Leave focus on the field.
- R-XY93X Preserve destructive focus-return marking for Use that discards writing.
- R-X7RG1 Escape dismisses the popover first.
- R-RWZ0K No focus or Tab trap in the popover.
- R-X9JFN Use the launcher's existing never-focus layer.
- R-V4D20 Return focus through the coordinator.
- R-8X47Y Keep Browse on the store's keyless send.
- R-1ZM6T Local cancellation leaves accepted helm work alone.
- R-KEJ14 Reset drops the waiter.
- R-EF62Q Keep one authenticated, incarnation-guarded, bounded one-level listing from the selected supervisor.
- R-A280D Membership checks only return canonical cwd, without listing, warning or history refinement.
- R-9K7JW Both modes check incarnation before dispatch and preserve supervisor refusal words.
- R-06PFW Drop the launcher read at the 20-second host bound.
- R-TPNGF Keep Browse cancellable.
- R-JC44E Keep a bounded direct reply.
- R-YFS7C Never derive helm-only signals from host diagnostics.
- R-G39MG Keep the existing authenticated router path.
- R-K9Q1A Carry diagnostics only in the reply body.
- R-CS7NM Browse remains an ordinary POST command.
- R-VDBMV Use one coherent host state and client snapshot.
- R-505C2 Preserve install-bound defaults and the open dialog's host-entry behavior.
- R-HHDYN Host data cannot change other hosts or corrupt helm state.
- R-G5A4N Keep Folder fixed without Browse or recents in a new sandbox.
- R-1QVQG Keep status and session listing independent of slow operations.
- R-AHFM9 Keep other hosts independent of the browse wait.
- R-3ACJG Retain the canonical destination accepted by the host in history.
- R-GKP1N Preserve canonical path distinctions through symlinks.
- R-5CS5T Keep the same Browse behavior on local and remote hosts.
- R-0776A Allow older builds of the same protocol to omit the diagnostic.
- R-7H7DZ Keep incompatible-version errors actionable.
- R-HECB1 Keep protocol mismatches disconnected.
- R-JS9B1 Preserve both directions of same-version interoperability.
- R-5V0X2 Keep compatibility tests within one protocol version.
- R-QRM58 Skip enumeration and printable-label checks for membership only and keep the required managed_checkout reply.
- R-79819 Derive membership only from matching allocated canonical registry ancestors.
- R-66QX4 Keep membership advisory and validate at launch.
- R-RASGT Retain working-directory search permission checks at admission.
- R-7DQPY Retain host launch errors if permissions change after admission.
- R-AF6SM Keep compatible mixed builds working and reject protocol mismatch at hello.
- R-KMQPJ Preserve the clear connection error for incompatible protocols.
- R-GHG95 Use an optional defaulted reply field on a tolerant decoder.
- R-BHMV9 Keep omission harmless for every decision.
- R-62WE3 Preserve the shipped protocol’s existing fields and tags.
- R-YNFPR Use the same JSON control framing on local and remote hosts.
- R-0V1J5 Count the complete frame in the listing budget.
- R-069ZK Preserve the protocol decode ceiling.
- R-5MTN3 Keep the shared wire vocabulary in farhelm-proto.
- R-59V36 Use the existing UI command channel.
- R-17MA0 Preserve default command ordering.
- R-YYTPX Keep independent commands on their existing lane.
- R-D243J Use the shared API path builder.
- R-NK265 Keep supervisor data from retargeting requests.
- R-EF0DR Explain refusals of unsupported configurations.
- R-765KA Keep the bounded listing qualification local to Browse.
- R-F64VS Preserve the confirmed decision to refuse unusable paths.
- R-AXJCJ Keep supported folder operations usable from the client.
- R-DCCV6 Keep remote filesystem problems isolated.
- R-CZJE4 Contain ordinary remote failures.
- R-S4PS3 Keep the hostile-host availability allowance separate from data integrity.
- R-3BX7G Review the supervisor wire and same-version compatibility.
- R-E2B4V Skip automatic checks for disconnected hosts and managed checkouts.
- R-QXVGM Keep request errors yellow and loading text ordinary.
- R-AQDRR Keep the installation claim and retarget refusal after applying a saved folder.
- R-28N2Z Preserve history refresh and invalidation.
- R-CEG08 Retain the shared click adapter.
- R-4QMTF Preserve keyboard scrolling from controls.
- R-ZXHK1 Use theme tokens and maintain frame goldens.
- R-8EQFY Preserve Browse help edges and the suggestions popover.
- R-KYSGE Refresh hover help lazily.
- R-PFA82 Reject retired UI callbacks.
- R-5NHH8 Preserve the existing early-input allowance without relying on it to retarget clicks.
- R-YT23K Keep named guards effective against early input.
- R-MBRDM Keep host timeouts ordinary replies.
- R-E2H8W Keep command ordering and prompt replies.
- R-97RYH Show outcomes or rely on the generic reset notice.
- R-KD04V Discard launcher state on reset.
- R-J76YW Do not persist temporary launch state across reset.
- R-B403W Add no lost-reply retry or reconciliation machinery.

### Must change

PR 2 adds one rule to `CONTRACT/launcher-flow.md` beside R-BMT37. No current rule for the diagnostic. The following text
follows directly from the accepted follow-up. Use it in the summary and detail and add the pins above when assigning the
ID.

> When a bounded scan skips child folders because their names aren't valid UTF-8, the supervisor reports the count
> encountered and a few bounded display-only examples with the listing. Browse shows them beside that level with advice
> to rename those folders. Other usable folders remain available within the listing limits. Older hosts may omit this
> diagnostic.

### Concerns

- R-3BX7G — Yes. The supervisor and GUI replies gain optional information. Check the contracts for farhelm-proto, grid,
  direct-agent and launch, the shared agent-relay and agent-credentials contracts and
  `CONTRACT/durability-and-upgrades.md`. No pinned Browse snapshot found. Preserve existing defaults and the protocol
  handshake.
- R-6D400 — No terminal or agent host wire change.
- R-RDJKN — No release site or web surface change.
- R-ZM4W8 — No persisted state or restart change.
- R-QMPWJ — No change to what running sessions need across updates.
- R-C5698 — No installer, updater or bundle layout change.
- No CLI or agent terminal change, new connection, credential flow, trust decision, destructive action or branch by
  provider or harness. The examples remain untrusted host text under `CONTRACT/security.md`.
- A folder pick is synchronous. Browse keeps the pending guards and deliberate cancellation in PR 2, with failures shown
  in the form. No new overlap.

## Release note

No release note needed.
