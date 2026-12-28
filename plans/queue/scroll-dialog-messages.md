# Make dialog messages scrollable by keyboard by default

## Settled request

- **Make dialog messages scrollable by keyboard by default.** Include the recipe, credential and custom agent editors in
  Settings, Add host's recipe editor and Checkout Trash refusals. Keep ordinary focused button activation unchanged.
  From plan `screen-readers-reach-controls`.

## Implementation and acceptance

In `crates/gui/farhelm-gui/src/components/dialog.rs`, make every populated `DialogFrame::notices` use the existing
keyboard path. Keep `notices_stop` as an accessible label override with a meaningful default. Reuse `region_with_stop`
and `scroll_from_controls`. Text alone needs a named stop. Controls inside the region already provide a way in. Keep
focus on a focused stop until it leaves. Leave prompt bodies, initial focus and empty footers alone.

Replace the negative opt-in test in `crates/gui/farhelm-gui/src/components/tests/dialog.rs` with positive default
coverage. Check Page Up/Down, Home and End, field-owned keys, nearest-region scrolling, focus retention, explicit names
and no empty stop. In Settings exercise recipe, credential and custom agent outcomes, in Add host the recipe outcome
with its buttons kept visible, and in Checkout Trash the local refusal in a constrained viewport. On Mac with ordinary
keyboard settings and Linux, verify both Tab directions and scrolling to the last line. Preserve Enter and Space on
ordinary focused buttons when visible after scrolling, and existing confirmation visibility guards. Check centered
prompt refusals retain their label. Use Option-Tab in either direction for ordinary Mac buttons when required. Keep
plain Tab reach for named stops and destructive answers.

In `crates/gui/farhelm-gui/src/hosts/add.rs`, put only the recipe outcome in notices. Expose the existing
`footer(editor, false, cx)` pair from `crates/gui/farhelm-gui/src/settings/recipes/editor.rs` and put the buttons in
`footer_actions` with their existing styling and handlers. Otherwise Home can scroll a focused Save out of view while
leaving it active. Verify Home and End scroll the long message without hiding the buttons.

## Running this goal

First verify that the checkout the executing session runs in is Farhelm (root commit
`a6e4045564edd1c7174d838fede7f3e9c718f2bf`). Check only the nearest Git worktree or jj workspace, including a Git file.
On mismatch stop before writing anything, including a log, and report the wrong checkout. Paths are relative to that
root.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, “Executing one plan”. After claiming, resolve the
`plan/scroll-dialog-messages` record with `cargo xtask records path plan/scroll-dialog-messages`. Invoke
`agent-resumeable` with the resolved absolute path of its `log.md`. Start fresh if absent. Otherwise read it all,
reconcile the checkout, open PRs and latest decisions under steps 5–7 and resume. Keep handoff material in the record's
`notes/` per `plans/.agents/outside-files.md`, “Files outside the repository”.

Immediately after the resume protocol, before delegating, run the mandatory `scode-build-goal` resource watchdog.
Resolve the skill's `scripts/watchdog` with realpath. Keep `farhelm-plan-scroll-dialog-messages-watchdog.json` in the
parent directory of the executing checkout, outside the record. Follow the skill's “Resource watchdog” instructions in
full, including verification, callbacks, fallback and shutdown. Reconcile prior handles, start your own observer before
the sampler and log handles and paths. Sample memory and disk every 60 seconds at default thresholds, covering checkout,
home, system temporary directory, status directory, private work area and any additional build or worktree filesystem.
Check before each launch and at boundaries. Pause launches on shortage or monitoring failure, reclaim only owned
resources or restore monitoring and require a passing check before resuming. Log unresolved blockers. Stop owned
monitors on close.

Use explicit no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate work to weaker models or lower effort. Consider same-model, same-effort help for
bounded independent work in separate workspaces when useful. You own integration and PRs. Required reviews are exempt,
including the resume check, Blocked question and report cold reads, spec-compliance and user-facing text reviews in
`plans/AGENTS.md`, “Sub-agents this file requires”. Use `scode-harness-shellout` for unavailable native reviewer models.

Before a substantial departure or repeated repairs, get a fresh scope review at your model and effort. Supply the
request, decisions, outline, diff, proposed departure, why it is needed and the simpler alternative ruled out. Have the
reviewer identify excess scope and duplication, trace each substantial mechanism to a requirement, compare reuse, narrow
generalization and separate implementations including costs and contract differences, and propose the smallest coherent
design. Challenge planner assumptions, flag close calls and simplifications that would break requirements. Report
concrete alternatives or no issues to a private file without editing code or VCS state. Delegates leave unapproved
extensions undone and report checks and gaps. Drop needless machinery.

Never ask questions or offer more work in conversation. Decide routine forks and log consequential choices and
alternatives as DECISION. Continue independent work. For an uncovered scope change, weakened guarantee, omission or
required decision, follow step 10 to block. A review or log cannot grant approval. Put things to know and possible
follow-ups in the report.

## Delivery

Aim for one small draft PR. Use `jjstack` for a linear stack on `main@origin` or resume only this plan's open PRs per
step 6. Stay on that base through delivery. Use `plan/scroll-dialog-messages/<nn>-<short-name>` bookmarks. Restructure
the owning PR, including resumed work, for corrections. Check the claim and push records before each bookmark push per
step 9. Never mark ready or merge. Only the queue script moves state. Leave `plans/`, website docs pages and screenshot
specs alone.

Follow `AGENTS.md`, “Conventional Commits”, “Changelog fragments” and “Tests and validation”. Route actual paths before
edits and check the resulting specs. Remove the covered `TODO.md` entry in the last code PR. In the fixing PR remove any
open `review_feedback_queue/` item explicitly fixed, narrowing partial items to outstanding cases under its AGENTS.md.

Before finishing each PR require one fresh-context **Opus high** reviewer with no author conversation. Give the checkout
root, range or bookmark, goal, private findings path and, for tests, the full test-authoring checklist verbatim. Check
correctness against acceptance criteria, missed cases and invariants, design fit, simpler options and idiomatic code.
Report most severe first with file, quoted code, problem and smallest fix. Change nothing else, including VCS state.
Resolve findings before moving on.

Done when all PRs exist as open drafts, pass their gates and together satisfy the goal and latest `## Decisions`, if
any. Decisions override conflicting plan text. Report delivery is the executor's closing step.

## Spec compliance

### Must honor

- R-W4PPP, R-A06TZ, R-FSJA7, R-HHRNV and R-KR9GC require keyboard reach and modal containment.
- R-KNSJK, R-2ZY9Q, R-PQ114, R-N004A, R-8AQQD and R-GN61V preserve shared stop behavior, key ownership and footer
  layout.
- R-930QX, R-A0269 and R-4YYYY preserve confirmation and ordinary activation distinctions.
- R-VZESP, R-Y7AMH, R-XRPMG, R-NFSX3, R-KVEEM, R-WWGDW, R-WC0GZ, R-SD38R and R-DK175 preserve editor outcomes and Trash
  actions.
- R-R6TZG and R-AMCX3 preserve accessible names and notices.

- R-8AQQD, R-CEG08, R-9K1CK, R-6V6DF, R-2J825 — leave arrows and Space to controls, scroll nearest only and keep single
  activation.
- R-FSJA7, R-KR9GC, R-1AA63, R-DK175, R-K8WN2, R-JM7S7 — preserve containment, recovery, initial and return focus, empty
  clicks and container Enter.
- R-J71VR, R-XBPQ5, R-GTEKC, R-4XB1H, R-8GH0R, R-PCB77, R-KB711, R-6E7NY, R-EN4P4 — keep coordinator tracking, nearest
  reveal, one drawn focus, layer and dismissal rules.
- R-G9KB0, R-MSEN9, R-930QX, R-45WFZ, R-VMEW7 — preserve frame, consent, answer visibility and retry checks.
- R-GN61V, R-ZXHK1, R-A0269, R-4YYYY, R-VZESP, R-Y7AMH, R-XRPMG, R-NFSX3, R-45V35 — keep frame, theme, pinned actions,
  traversal and fallback.
- R-FCTN5, R-2JC9M, R-6EQWQ, R-80DKA, R-PEX44, R-7P3DR — no new automatic scroll or focus, draft or busy-state change.
- R-D4W55, R-Y8BEK, R-169ME, R-KRDZQ — preserve refusal behavior, close access and existing opted-in surfaces.
- R-1CA9Z, R-F8C4B, R-SAMRN, R-6A4K7 — keep the shared owners, stable element identities and redraw path.
- R-T2TN6, R-T7BJX, R-VE9DD, R-RQX27 — use production behavior, settled frames and real text for wrapping-dependent
  assertions.

- R-0GZCQ surface concrete failures and keep failed dialogs open.
- R-KJ5VF preserve equivalent controls and shared state.
- R-BN9KY keep untrusted messages isolated and secrets redacted.
- R-RDTK2 keep Trash dismissible during deletion.
- R-1BFZ9 keep the overlap guard.
- R-4D4AN preserve the existing notice retirement conditions.
- R-ADFJ2 retain frozen bulk disclosure and eligibility.
- R-HVZFM retain row confirmation starting on Cancel.
- R-3Q9K1 retain accepted bulk versus individual dispatch and close behavior.
- R-RW2E7 retain credential controls and in-place Delete starting on Cancel.
- R-87W6Z retain the refused credential draft and reason.
- R-4G1V6 keep secrets write-only.
- R-CQFT2 keep reference guards and draft through refresh.
- R-JTP60 keep delivery failures on the overview after a successful save.
- R-Y8MF7 keep the full recipe editor in Add host.
- R-1FQYB preserve keyboard access to the sandbox warning from Cancel.
- R-FDMZZ keep the host settings frame and short-window fallback.
- R-48RSY preserve section outcomes and platform navigation.
- R-QDBET stay within the Rust workspace.
- R-5HAG9 keep GPUI runtime Rust-only.
- R-48XTJ keep shared behavior independent of harness and provider.

- R-YNKQ8 — Keep bulk Trash confirmation initial focus.
- R-4PAGG — Single-checkout Delete and Retry start on Cancel.
- R-HJR7J — Respect intervening input on centered failure.
- R-TTVXZ, R-NJES0 — Keep embedded recipe editor's pinned actions.

- R-8E0C9 — Preserve the existing moved-on test.
- R-TS3VJ — Shown frames admit action snapshots.
- R-GYPW2, R-53Q3V, R-4F46F, R-KB8RG — Keep failed answers open and re-arm on the existing schedule.
- R-TJJMT — Keep the confirmed checkout and host frozen.
- R-ERKQK — Keep bulk versus individual close behavior.
- R-3N7MJ — Retain the settle pause for row movement.
- R-07RYQ — Escape host values in accessible names too.
- R-BHA03 — Keep the single host-text renderer.
- R-V21EK — Preserve direction isolation and reading order.

- R-FSJA7, R-KR9GC, R-1Q5TH — keep Tab and recovery inside the modal, preserving approval exceptions.
- R-J71VR, R-XBPQ5, R-GTEKC, R-4XB1H, R-8GH0R, R-QA2VK, R-RW94D — coordinator tracking, nearest reveal, drawn focus and
  keyboard ring.
- R-V4D20, R-895Y0, R-FZ5CF — preserve in-dialog focus moves and their existing timing.

### Must change

Make these edits with the code, directly from the request. In `crates/gui/farhelm-gui/src/components/CONTRACT.md` update
the following summaries and corresponding details.

- R-73S9R currently says “A dialog's notices region can take the body's stop (`DialogFrame::notices_stop`).” Replace the
  opt-in description with “A dialog's notices region supports keyboard scrolling by default. With no focusable content
  it gets the body's kind of named stop. `DialogFrame::notices_stop` overrides its name.” Keep the ring geometry.
- R-4QMTF currently says “An opted-in scrolling region scrolls with Page Up/Down, Home and End from a control inside it
  (exceptions in detail).” The detail says “notices without the stop take none of the keys.” Use “Page Up/Down, Home and
  End scroll an enabled region from a control inside it unless the control uses the key. Dialog bodies and notices
  enable this by default.” Remove the quoted exception, keep anchored questions and control examples and replace the
  obsolete `notices_without_the_opt_in_take_no_keys_from_their_answers` enforcement reference.
- In `CONTRACT/checkouts-trash.md` R-D9SQ8 replace “Trash's initial focus is footer Close; Tab goes header close,
  archive body, then footer actions.” with “Trash starts on footer Close. Tab visits header close, archive body, the
  global confirmation or refusal when present, then footer actions.”

In the same PR add R-D9SQ8, R-SD38R and R-WWGDW to `implements_rules` in
`crates/gui/farhelm-gui/src/components/CONTRACT.md`. The shared frame controls Trash focus order, confirmation scrolling
and pinned placement. Verify routing for the component alone.

### Concern checks

This changes desktop interaction only. No taught CLI or agent terminal output changes. Credential editors change only
how to read messages.

R-3BX7G and R-6D400 are no because wire formats, host negotiation, replay and fixtures stay unchanged. R-ZM4W8 and
R-QMPWJ are no because nothing persisted, read across restarts or required by older sessions changes. R-RDJKN and
R-C5698 are no because release sites, feedback, bundle and install or update layouts stay unchanged. No new connection,
credential flow, trust choice, destructive action or per-harness or provider branch.

Run the whole-stack spec review once under `plans/.agents/executing.md`, “Executing one plan”, step 11. Apply
`.agents/spec-compliance-review.md`, “Repeating a review”. Block under step 10 for any unlisted change needing
maintainer approval unless a decision covers it. Verified local text and spec corrections do not restart ordinary code
review, scope reassessment or unaffected runtime checks. Follow step 11 for the final wording review where applicable.

## Release note

No release note now; ask during the release.
