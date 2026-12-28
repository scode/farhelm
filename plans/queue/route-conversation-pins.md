# Expose conversation pin rules to the supervisor store

## Settled request

- **Expose conversation pin rules to the supervisor store.** Move R-9KS5Z, R-DAA2M, R-ARM0G and R-7YANS intact into the
  store contract. Keep the migration, atomic update and aborted Restart guarantees visible to both owners. From plan
  `rules-reach-their-code`.

## Implementation and acceptance

Under `crates/farhelm-supervisor/src/`, move the four rules below from core internals to the store contract. The store
implements the write while core decides admission. Leave R-NNE7T and R-PHNHV in core. Keep existing dependency edges.
Keep existing store pins. Add R-9V221, R-SHFRY, R-DJSKB, R-KG3RV, R-BT2N4, R-37YHE and R-YQAYC to `implements_rules` for
relaunch, correction, migration and ownership-version writes. Update the introductions in `service/core/INTERNALS.md`
and `service/core/vendor/INTERNALS.md` to point to the store contract for pins, atomic writes and Muse pin clearing.
Keep the shared claim and Grok setup pointers in core, and preserve the current admission-step reference independently.
No migration, runtime change, allowance increase or dependency on any other rule move.

Compare the rules with `SessionStore::admit_pinned_conversation`, schema 31, launch generation opening and abort. Check
each route separately with `scripts/spec-for` using the prefix above. Require the four summaries for `store.rs` and all
four IDs under the store contract with `--index` for `service/core.rs` and `service/core/vendor/positional.rs`. Check
all seven added product pins on the store route too. Compare moved blocks to the base allowing only the summary
correction below, inspect history and live citations, confirm one summary and detail per ID without retirement, and run
`python3 -B scripts/spec-for check`.

## Execution

First verify that the nearest Git worktree or jj workspace containing this session (including a Git worktree file) is
Farhelm, with root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. If wrong, stop without writing anything or trying
a parent checkout. Report the checkout mismatch. All project paths are relative to the checkout the executing session
runs in.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, "Executing one plan". After claiming, resolve
`plan/route-conversation-pins` with `cargo xtask records path plan/route-conversation-pins` and invoke
`agent-resumeable` on the resulting absolute path to `log.md`. Start fresh only if absent. Otherwise read it all and
reconcile with the current Decisions, VCS and open PRs per steps 5–7. Keep handoff material in the record's `notes/`.
Follow `plans/.agents/outside-files.md`, "When records are pushed".

Immediately after resume setup and before delegating, start your own resource watchdog. Follow `scode-build-goal`, "What
the goal file must contain", Resource watchdog, in full. Resolve the skill's `scripts/watchdog` with `realpath`. Keep
`farhelm-plan-route-conversation-pins-watchdog.json` in the parent directory of the executing checkout, outside the
record. Reconcile prior monitors from the log. Verify alert, exit and stale delivery on throwaway files at five seconds.
Arm the observer before the sampler (Codex wake-on-exit or Claude Code Monitors, logged background fallback for
unavailable or failed delivery). Sample every 60 seconds at default thresholds. Watch checkout, home, system temporary
directory, status directory, session scratch and additional worktree or build filesystems. Log paths, handles and
delivery method and carry them through handoffs. Run `check` before every launch and at boundaries. Pause launches on
shortages or failed monitoring until recovered and checked, reclaiming only owned resources. Log persistent blockers.
Stop owned monitors at close.

No-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate work to a weaker model or lower effort. Consider bounded same-model, same-effort
help if faster at equal quality, using separate workspaces for writers. Integrate their work yourself. Delegates leave
new mechanisms outside the outline unbuilt and report dependencies, checks and unfinished work. Reviews retain their
required models. Exempt the resume check, question and report cold reads, spec-compliance and applicable user-facing
text reviews under `plans/AGENTS.md`, "Sub-agents this file requires". Use native agents or `scode-harness-shellout`
when the required model is unavailable natively.

### Scope reassessment

Before a substantial departure or another round of repeated repairs, have a fresh reader at your own model and effort
reassess necessity. Reuse a suitable checkpoint. Supply the request, decisions, constraints, existing paths, outline,
diff, proposed departure, why it is needed and simpler alternative ruled out. Give this charter.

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

Never ask the maintainer in conversation, even to offer extra work. Decide routine forks, including in-scope reuse
choices after reassessment, and log consequential choices and alternatives as DECISION. Drop needless machinery. For
scope expansion, weaker guarantees or omitted requirements without a settled fallback, continue independent work and
block under step 10. Neither review nor logging grants permission. Apply later scope reductions to code and checks. Put
caveats and follow-ups in the report.

### Draft PR and review

Aim for one small PR. Own a linear `jjstack` stack on `main@origin` or resume only this plan's open PRs per step 6. Stay
on that base through delivery. Use `plan/route-conversation-pins/<nn>-<short-name>`. Restructure even earlier runs' PRs
to fold corrections into their owners. Verify the claim with `queue status` and push records before every bookmark push
per step 9. Keep PRs drafts. Never mark ready or merge.

Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" and "Tests and validation", and step 8. Supply
`.agents/test-authoring.md` verbatim to the reviewer for test changes. Leave `plans/`, `website/src/content/docs/` and
`scripts/docs-shots/` alone. Use the queue script for state. Remove the covered `TODO.md` entry in the last code PR. For
any open feedback item fixed, follow `review_feedback_queue/AGENTS.md` and remove its file and index entry in the fixing
PR.

Require one fresh-context **Opus high** review per PR before finishing it. Give the reviewer no author conversation.
Supply the executing checkout root, range or bookmark, goal and a private findings file. Review for correctness, bugs,
unhandled cases, broken invariants, acceptance criteria, design fit, simpler solutions and idiomatic code. Write
findings only to that file, most severe first, with file, quoted code, problem and smallest fix. Change no source or VCS
state. Resolve findings before moving on.

Done when every PR exists as an open draft, passes its gate and together they meet the goal and latest `## Decisions`,
which override conflicting instructions here. Delivery and close follow under steps 11–12.

## Spec compliance

### Must honor

- R-Y06B7 and R-D81RN keep the supervisor authoritative for its sessions and the helm’s view non-authoritative.
- R-VVQ91, R-PWQWX, R-ST22X, R-BPV4V, R-K25S1, R-SNEXS, R-9KS5Z, R-DAA2M. Keep the supervisor’s private durable column,
  migration without backfill and refusal of newer schemas.
- R-NNE7T, R-PHNHV. Core keeps the capture claim and Grok setup.
- R-ARM0G, R-RVEBF, R-BT97N, R-WY4BR, R-QV0F7. Keep the independent prior fences and atomic replacement in one
  transaction.
- R-X4A5H, R-JCX4P, R-YQAYC, R-RAQ1G, R-56DNJ, R-XEC2N, R-F3C0Y, R-R4BC1. Keep the per-kind version (including 0 for
  Muse) and full locator.
- R-7YANS, R-CMP9H, R-C0AHZ, R-8G7M0, R-2VF7V, R-MK6MW, R-XV9Y4, R-7BV4B, R-7ST9B, R-K9YVJ. Relaunch clears the pin even
  on abort, regardless of capture restoration.
- R-SHFRY, R-37YHE, R-PEF8B, R-DJSKB, R-X97H8, R-5BT5N, R-9V221, R-BBZDZ, R-BPFYH, R-MCZ9D. Preserve the pin across
  supervisor restart. Existing Claude sessions start unpinned on upgrade.
- R-KG3RV, R-BT2N4, R-5JY58, R-8FZZA, R-TWJE2, R-X3NJF, R-CSH0B, R-JPCEW, R-VFKDN, R-7WX44, R-W6C2T, R-8XGJP. Keep
  corrections and their once-per-launch notice atomic.

### Must change

Move these rules intact from `crates/farhelm-supervisor/src/service/core/INTERNALS.md` to
`crates/farhelm-supervisor/src/store/CONTRACT.md` in this PR. The TODO settles the new homes. Current and proposed text
agree except for the mechanical R-ARM0G summary correction following the blocks. Each original is quoted once (summary
followed by detail and enforcement). Keep the original headings too.

#### R-9KS5Z

```text
The shared `ReportPin` lives in the nullable JSON column `codex_report_pin`, apart from the locator; its historical name and shape serve every pinned kind.

The column on the session row holds the launch authority separately from the conversation locator. The historical SQL
name and JSON shape are kept for the shared `ReportPin` used by Claude, Codex, Muse, Grok, Antigravity and custom
agents.

Why: a session has only one agent kind, so no migration or vendor tag is needed.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::report_pin_cas_reload_and_relaunch_share_the_launch_contract,
review
```

#### R-DAA2M

```text
Schema 31 adds the pin column with NULL for existing rows and no backfill.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::codex_pin_migration_preserves_old_capture_without_backfill
```

#### R-ARM0G

```text
Pinned admission writes pin and conversation in one CAS (`Store::admit_pinned_conversation`) fencing the prior binding, the prior pin and the prior version (details in detail).

Admission reads the pin under the capture claim and writes it in the same CAS as the conversation, fencing the complete
prior binding and the exact previous pin. The writer takes the replacement ownership version explicitly: Codex and Grok
pass 1, plain-ID positional integrations pass 0. The previous version remains an independent CAS precondition. No
in-memory pin mirror is needed.

enforced_by:
test:crates/farhelm-supervisor/src/store.rs::report_pin_replacement_version_is_independent_of_the_prior_cas_version,
test:crates/farhelm-supervisor/src/store.rs::report_pin_cas_reload_and_relaunch_share_the_launch_contract
```

#### R-7YANS

```text
Relaunch clears the Muse pin and an aborted relaunch does not restore it; no Muse-specific store column or pin migration exists.

Beyond R-9V221.

enforced_by: review
```

After moving R-ARM0G intact, correct only its summary in this PR. The existing detail and replacement-version test
settle this wording. Keep all guarantees, detail and enforcement unchanged. The current summary above names the wrong
type and could let a reader reuse the prior version as the replacement. Proposed summary

> Under the capture claim, admission reads the pin and `SessionStore::admit_pinned_conversation` writes pin,
> conversation and caller-supplied ownership version (1 for Codex and Grok, 0 for the other pinned kinds including
> Claude transcript locators) in one CAS fencing generation, complete prior binding, exact prior pin and prior version.

### Concern checks

R-ZM4W8 is no. No persisted format, default, snapshot, field meaning or restart behavior changes. R-3BX7G and R-6D400
are no. No component wire, stored launch or running host handoff changes. R-QMPWJ is no. Existing sessions and resumed
conversations need nothing new after upgrade. R-RDJKN and R-C5698 are no. Release site, feedback endpoint, installer,
updater and Mac bundle stay unchanged. No agent CLI or terminal output changes, new connections, credentials, trust
decisions, destructive actions or harness or provider branches.

Run the whole-stack spec-compliance review once under `plans/.agents/executing.md`, "Executing one plan", step 11, from
the step-6 base to tip. Apply `.agents/spec-compliance-review.md`, "Repeating a review", to all subsequent edits.
Verified local text and spec corrections do not restart ordinary review, scope reassessment or unaffected runtime
checks. An unlisted rule change needing the maintainer without a covering decision blocks at step 10. Follow step 11 for
any final wording review.

## Release note

No release note needed.
