# Keep refused checkout settings editable

## Settled request

- **Keep refused checkout settings editable.** Keep the folder and post-clone command for correction. Show any newer
  saved value alongside the draft and prevent a silent overwrite. Align R-8YPQ2, R-V8TGG and R-C4076. Cover
  refused-checkout-save-erases-typed-text.md. From plan `settings-pages-keep-edits`.

## Implementation and acceptance

A mistyped folder or an overlong post-clone script should cost the user a correction, not a rewrite. Fix the shared
`CheckoutField` in `crates/gui/farhelm-gui/src/settings/checkout_field.rs` for Settings, Host settings and the
launcher's first-time folder setup. Keep the change in one PR.

- `DraftInput` in `drafts.rs` already keeps touched text on refusal. Remove the eager discard in `save_answered` and
  preserve the touched draft when `read_answered` refreshes its raw nullable base. Extend the binding narrowly so this
  works even for an unset value. Keep ordinary initial and successful loads, and untouched Use default, following the
  saved value. A refused Use default must preserve any real draft without turning the clear into a pending edit.
- Keep the reason and exact typed text through a pending or failed reload, with both errors and Retry available on
  failure. Retry reads only. Until a successful read, lock editing and prevent writes through every path. Keep
  differences unsaved for close and Discard. Distinguish a busy press that sent nothing from a helm refusal.
- Compare the raw field on **every** refusal reload. Validation can fail before the helm checks the base. If changed,
  show the new saved value beside the editable draft with a clear label, preserving multiline content and distinguishing
  unset, disabled and inherited values. Make the comparison and remedy accessible. Where the draft still differs,
  require an explicit choice at that comparison before replacing the saved value. For example, a field-local Keep my
  edit acknowledges that base without writing, and the existing Save then applies it. Discard adopts the refreshed value
  without writing. Keep Use default an explicit guarded clear. A stale press, a queued action or closing Save from
  another page cannot acknowledge the change. Bind actions to the presented read and edit revisions, invalidate old
  offers on resolution and repeat the guard if the saved value changes again.
- Keep the existing page and close sequence in `settings/editing.rs`. Stop at the refusal. A dirty field retains its dot
  and participates in the unsaved-changes question. If the reload leaves no difference, preserve the clean form's unseen
  refusal handling even when the page was left before the reply. Keep the refusal distinct from success. Preserve
  unrelated drafts and the existing navigation policy.
- In `launcher/view/checkout.rs`, keep the existing field accessible for correction in the refusal area if a new default
  ends setup. Distinguish editing that default from the effective checkout path. Retain the normal setup eligibility
  rules, including after changing hosts. Refresh history and preview from saved configuration only. Never launch or
  resubmit from a refusal. Keep the ordinary setup field gone when no longer needed.

Use the in-process GUI tests under `crates/gui/farhelm-gui/src/`. In `settings/tests.rs` replace the discard
expectation, cover correction of a relative folder, exact multiline text, write failure, changed and unchanged reloads,
failed read then Retry, raw null versus empty comparisons, and a second concurrent change. Assert the actual requests,
including no write from a stale press or an unacknowledged page or close Save. Exercise section switches, Discard, and a
two-field save stopping before the command. Adapt clean-refusal fixtures shared with `settings/transfer_tests.rs` to
exercise a real clean case (a reload matching the draft), preserving unseen-error, search, export and import coverage.
In `hosts/settings/tests.rs` cover refusal with a typed override and with Use default. In `launcher/checkout_tests.rs`
extend the stale inline save case through a successful setup recheck, preview and correction, including no setup on a
host with an override. Run affected tests and refresh stale comments and test citations. Remove the covered TODO and
`review_feedback_queue/refused-checkout-save-erases-typed-text.md` in this PR. Leave the separate scrolling and
closing-navigation work alone.

## Execution

First verify that the checkout the executing session runs in is Farhelm. Check the nearest Git worktree (including a
.git file) or jj workspace for root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. On mismatch stop before writing
anything, including a log, and report that the goal needs a Farhelm checkout. Never fall back to an enclosing checkout.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, "Executing one plan". After claiming, resolve
`plan/retain-refused-checkout-edits` with `cargo xtask records path plan/retain-refused-checkout-edits` and invoke
`agent-resumeable` on the absolute path of its `log.md`. Start fresh only if absent. Otherwise read it all, reconcile
against VCS, open PRs and Decisions per step 7 and resume. Keep handoff material in the record per
`plans/.agents/outside-files.md`, "Files outside the repository".

Immediately after the resume protocol, before delegating, start your own memory and disk watchdog. Resolve
`scripts/watchdog` beside the installed `scode-build-goal` skill with `realpath`. Follow its “Resource watchdog”
instructions in full, including session verification, reconciling old handles, observer before sampler, fallback, alerts
and cleanup. Put `farhelm-plan-retain-refused-checkout-edits-watchdog.json` in the parent directory of the executing
checkout, outside the record. Sample every 60 seconds with default thresholds on the checkout, home, system temporary
directory, status directory, session scratch and any additional worktree or build filesystem. Log handles, paths and
delivery state through handoffs. Check before each launch and at boundaries. Pause launches on shortage or monitoring
failure until remedied and checked. Stop owned monitors at close.

Use no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`, or delegate any work to a weaker model or lower effort than your own. Consider bounded parallel
work at your own model and effort when useful, with separate worktrees or jj workspaces for writers. You own integration
and the PRs. The PR gate and the checks in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt (resume check,
Blocked and report cold reads, spec compliance, user-facing text and landing checks). Use native agents or
`scode-harness-shellout` for unavailable models where allowed.

### Scope and decisions

Treat the TODO above and subsequent Decisions as requirements. The outline is a proposed way to meet them. Before a
substantial departure or another round of repeated repairs, get a fresh-context scope review at your model and effort.
Reuse a suitable checkpoint. Supply the request, decisions, outline, current diff, proposed departure, why it is needed
and the simpler option ruled out. Use this charter.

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

Have delegates leave unapproved mechanisms unbuilt and report the dependency, checks and incomplete work. Drop
unnecessary machinery. Decide routine forks, including close reuse calls within scope after review, and log
consequential choices and alternatives as DECISION when made. Never ask conversational questions or make offers. Put
information and possible follow-ups in the report. A scope expansion, weakened guarantee or omission without an agreed
fallback needs a decision. Continue independent work, then block under step 10 with the concrete tradeoff. Neither
review nor logging grants approval. Remove excluded work and its gates when a Decision narrows scope.

### Delivery

Aim for one small PR. Use `jjstack` for a linear stack on `main@origin` or this plan's own resumed PRs only. Keep the
step 6 base through delivery. Use `plan/retain-refused-checkout-edits/<nn>-<short-name>`. Restructure corrections into
the owning PR, including resumed PRs. Check the claim and push records before every bookmark push per step 9. Keep all
PRs drafts. Never mark ready or merge.

Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments" and "Tests and validation", and step 8. Leave `plans/`
to the queue script and leave user docs and `scripts/docs-shots/` alone. Remove the covered `TODO.md` entry in the last
code PR. In the PR fixing an open `review_feedback_queue/` item, remove the file and index entry for complete coverage
or narrow both to the remainder per `review_feedback_queue/AGENTS.md`.

Before finishing each PR require one fresh-context **Opus high** reviewer with no author conversation. Supply the
executing checkout root, range or bookmark, acceptance criteria, a private findings filename and, for tests or fixtures,
the full `.agents/test-authoring.md` verbatim. Give this charter. Review correctness, bugs, missed cases, broken
invariants, behavior against acceptance criteria, design fit, simpler options and language idioms. Write findings only
to the named file, most severe first, each with path, quoted code, failure and smallest fix. Make no other edits or VCS
changes. Resolve findings before proceeding.

The goal is met when the open draft PRs collectively satisfy the request and latest `## Decisions`, if any, and each has
passed its gate. Finish under steps 11 and 12, including the applicable wording review. Delivery of the report is a
closing step.

## Spec compliance

### Must honor

- R-KJ5VF applies the same save behavior across surfaces.
- R-0GZCQ keeps the failure actionable and the dialog open on refusal.
- R-EJJ1R protects concurrent command-line changes.
- R-ZAXXN already allows editors to keep drafts for correction. Keep the default for other saves.
- R-9VCZC forbids automatic replay.
- R-ZHDR3 keeps the shared binding and exact last shown base.
- R-1WJR2 sends expected when comparison is advertised, even for null.
- R-84YGE preserves existing compatibility for peers without the comparison.
- R-T3Q5M keeps the helm's atomic comparison and write.
- R-A4ATZ compares only the field being saved.
- R-TA02J distinguishes disabled from unset.
- R-GG4C8 preserves explicit saves, whitespace clears, command spacing, empty display and refusal reasons.
- R-CNYS2 keeps per-host command overrides CLI-only.
- R-MQYRV preserves folder inheritance and Use default.
- R-48RSY keeps Host settings drafts and outcomes across sections.
- R-VJ0D4 preserves host-key saves, footer guards and dismissal checks.
- R-QDXYX uses the bound text field, with its existing undo limitation.
- R-68T9A never treats refusal as success.
- R-XMES4 keeps saves in the operation store.
- R-J76YW drops transient drafts on UI reset.
- R-EV4ZQ preserves edits, markers and outcomes across sections.
- R-2743Q saves the folder before the command.
- R-2JC9M scopes footer actions to the presented page and versions.
- R-NR1D5 preserves waiting-close behavior.
- R-NS0X3 protects unsaved changes and unseen clean-form failures.
- R-MBG7X stops closing saves on the first failure.
- R-7HPJ6 prevents a previous answer from spending a changed draft.
- R-4ZHP5 retains sequential saves and keeps Settings open on failure.
- R-FCTN5 reveals the failed checkout field when a waiting close calls for it.
- R-G9KB0 guards actions by the presented frame.
- R-R6TZG exposes warnings, status and unavailable controls to assistive technology.
- R-RBT5F preserves text, caret and focus on refresh.
- R-V4P1S keeps late results from interrupting the user.
- R-HMS9P keeps the inline field an explicit save of the default.
- R-HFWQP never offers setup for a host with its own folder.
- R-S17GV rechecks setup and preview in place and keeps refusals visible.
- R-28N2Z preserves history refresh and preview revision ordering.
- R-3MP7K keeps the effective checkout path read-only.
- R-4EZSC waits for form follow-up updates before resuming a waiting close.
- R-YBFYG drops Settings drafts on a possibly committed import.
- R-V4FJX keeps outcomes local to Settings.
- R-32JTB allows round-trip waits.
- R-9BKQW retains the conditional Settings-close recheck.
- R-5NQ1W keeps saved values helm-owned.
- R-6ZYVA preserves cleared override inheritance.
- R-8AK1X excludes per-host commands from GUI reads.
- R-QRFJF keeps the multiline command below the folder.
- R-JVGRK runs only configured commands.
- R-M0BRM preserves accepted attempts.
- R-395MX keeps setup across repository selection.
- R-KBF6F shows only the effective path or pending/error state.
- R-QHP63 explains a dropped pending launch.
- R-ZN25R invalidates old previews on observed configuration changes.
- R-67WK1 protects touched text.
- R-P63VN preserves route semantics.
- R-7P3DR keeps saving buttons focusable and busy.
- R-51HMW confines unsaved choices to their control.
- R-RY5HT keeps single-key exclusion.
- R-B756T uses the common read helper.
- R-4NHYT forbids parsing failure words.
- R-NFHE1 keeps busy wording.
- R-SFGWP leaves route construction in feature code.
- R-6HJWY retains operation task ownership.
- R-0M22M uses events for child-to-parent updates.
- R-B403W excludes lost-reply recovery.
- R-17MA0 preserves ordered commands.
- R-KD04V drops unsaved work on reset.
- R-YT23K preserves named guards against early input.
- R-DT3YT binds requests to displayed preconditions.
- R-TS3VJ requires actual presentation.
- R-WNTDZ keeps focus on invalidated input.
- R-8E0C9 counts input since initiating work.
- R-51X61 checks for intervening input before moving focus.
- R-J71VR routes focus through the coordinator.
- R-895Y0 respects intervening focus changes.
- R-RW94D honors later focus moves.
- R-NJES0 requires labelled, helped controls with roles.
- R-4J7VJ requires hover help.
- R-07RYQ escapes host-supplied text.
- R-3K9DF keeps display escaping out of writes.
- R-1CA9Z preserves shared GUI mechanisms.
- R-T2TN6 requires automated GUI verification.
- R-N05K3 uses seeded scheduling.
- R-T7BJX flushes outside window updates and renders before queries.
- R-9CBSD uses activated test windows for focus.
- R-HSMRA uses ordered in-process fakes.
- R-RQX27 preserves production render behavior in tests.
- R-SAMRN uses domain-based element IDs.
- R-NR1D5, R-NS0X3, R-MBG7X, R-7HPJ6, R-56SP9 — wait, honor the approved drafts, surface unseen clean errors and stop on
  failure or intervening work.
- R-2KR14, R-X1F3D, R-5YFKT, R-818J3 — preserve search, export and import behavior.
- R-G8CKR, R-FDMZZ, R-48RSY, R-MQYRV — retain the host override, inheritance, footer and draft lifetime.
- R-8MTQZ, R-HE1RY, R-4DY22, R-TA02J, R-EHXBD, R-XVKZ7, R-CJ6D3 — preserve raw stored scopes, validation, command
  semantics and inheritance.
- R-XQDY3, R-0BE97, R-G5A4N — derive preview and setup from saved configuration for the destination.
- R-67WK1, R-P63VN, R-68T9A, R-XMES4, R-X11XS, R-QDXYX, R-7P3DR — preserve draft binding, busy controls, save outcomes
  and operation keys.
- R-J76YW, R-B403W, R-0M22M, R-JXQ38, R-B756T, R-NFHE1, R-51X61 — retain reset, event, read and refusal handling.
- R-DT3YT, R-TS3VJ, R-2TZ5M, R-2JEE1, R-CYFE7 — use shown state and existing prompt for questions.
- R-DBKX9, R-895Y0 — keep dismissal and late focus guards.
- R-04S18 keeps environment launches free of setup.
- R-78J8P resolves the default at launch.
- R-H68JG forbids changing destination kind by typing.
- R-2FHV4 keeps the exact preview requirement and exceptions.
- R-YW714 preserves folder and command help.
- R-XWXS5 permits visible descriptions as help.
- R-CEG08 uses the shared click handler.
- R-BN6N3 preserves Kit boundaries.
- R-ZXHK1 keeps theme and component coverage.
- R-D4YBF keeps typing reveal tied to user edits.
- R-7KPFS preserves typed host text.
- R-BHA03 escapes host text on display.
- R-V21EK isolates host text direction.
- R-N9C6S uses HostSentence when combining host and app words.
- R-S6GA7, R-R73TB — retain accepted work and avoid assuming what status proves.
- R-XQDY3, R-0BE97, R-5CHCC, R-0ME9H, R-Q87WE, R-2AWF0 — keep saved, revisioned configuration authoritative and accepted
  preparations unchanged.
- R-JDYE1, R-6XCCZ, R-898GY — preserve retry semantics, collection ordering and local drafts.
- R-G8CKR, R-FDMZZ, R-48RSY, R-MQYRV, R-505C2 — keep the host dialog's explicit saves, sections, draft lifetime and
  launcher target.
- R-HMS9P, R-S17GV, R-395MX, R-HFWQP, R-04S18, R-PDMY7 — preserve setup eligibility and refusal visibility.
- R-M0BRM, R-JVGRK, R-1NYXP, R-7WKAX, R-WX9YP — no launch effects from corrections or previews.

### Must change

Make these edits with the fix. All follow directly from the settled TODO. Keep the existing compare-on-save protection
recorded in `spec-lore/HISTORY.md` and the unseen-failure decision in
`spec-lore/crates/gui/farhelm-gui/src/settings/HISTORY.md`.

- R-C4076 in `CONTRACT/settings-and-preferences.md`. Replace “Saving a checkout folder or post-clone command (Use
  default included) sends the loaded value; the helm refuses if it changed, and the editor reports and reloads.” with
  “Saving a checkout folder or post-clone command (Use default included) sends the loaded value. The helm refuses a
  changed base. On any refusal, show the reason, retain typed text for correction and reload before editing or saving.
  Show a changed saved value alongside the draft and require an explicit choice before overwriting it.” In the detail
  replace “The helm refuses the save if that field has changed, and the editor reports the refusal and reloads the
  stored value before another save.” with “The helm refuses the save if that field has changed. On any refusal, keep the
  typed draft and reason through the reload and any read failure. Editing and saving resume only after a successful
  read. Show any changed stored value beside the draft. A general Save cannot authorize replacing that value until the
  user has explicitly chosen to keep the edit against it.”
- R-V8TGG in `CONTRACT/checkouts.md`. Replace “A refused launcher folder save discards the edit and reloads the stored
  folder.” with “A refused launcher folder save keeps the edit for correction and reloads the stored folder under
  R-C4076. Keep the draft and any changed default available together even when setup ends.” No existing detail prose.
  Under “A refused launcher save” add “The retained edit is for the default. It does not determine the preview or make a
  host need setup.”
- R-8YPQ2 in `crates/gui/farhelm-gui/src/settings/INTERNALS.md`. Replace “When the helm refuses a checkout field save,
  the binding drops the edit and keeps the reason visible; checkout controls stay read-only until the setting loads
  again.” with “On refusal the checkout binding keeps the edit and reason, stays read-only until reload succeeds and
  guards replacement of a changed value as in R-C4076.” Retitle “A refused checkout save drops the edit” to “A refused
  checkout save keeps the edit”. Replace “Beyond R-C4076: When the helm refuses the save, for any reason, the binding
  drops the user's edit and keeps the helm's reason visible. Checkout controls stay read-only until the setting has been
  loaded again.” with “A refused save leaves the typed text in the field and the reason visible. A successful reload
  updates the raw comparison base without replacing a touched draft. Until then even a failed read leaves the field
  read-only and prevents another write (R-C4076).” Update the renamed folder regression's `enforced_by` references here
  and in R-GG4C8 in `CONTRACT/checkouts.md`. In each citation replace
  `a_refused_folder_discards_its_draft_and_keeps_the_reason_across_sections` with
  `a_refused_folder_keeps_its_draft_and_reason_across_sections`.
- R-6EQWQ in `crates/gui/farhelm-gui/src/settings/INTERNALS.md`. Keep the summary and clean-form policy. Replace only “A
  form that keeps its refused draft has its unsaved-changes dot; a refused checkout value is dropped (R-8YPQ2) and
  leaves none, so Settings could close with the failure unseen (R-0GZCQ).” with “A form with unsaved changes has its
  dot. A refusal can still leave no unsaved change, for example when the reloaded checkout value matches the typed text
  (R-8YPQ2). Without a mark, Settings could close with that failure unseen (R-0GZCQ).”

Pin R-C4076 in `implements_rules` in both `crates/gui/farhelm-gui/src/launcher/CONTRACT.md` and
`crates/farhelm-helm/src/launches/CONTRACT.md` in this PR. The launcher controls whether the draft remains reachable.
The helm owns the conditional write. Review either in isolation against the same rule.

Align the R-1WJR2 summary in `crates/farhelm-helm/src/launches/CONTRACT.md` with the existing detail and `put_setting`.
Replace “the helm returns 409 on a mismatch” with “the helm validates the proposal first and returns 409 if comparison
then fails”. A stale but invalid proposal can fail validation before the comparison. Keep the helm's behavior unchanged.

### Concerns

- R-3BX7G and R-6D400 — No wire, hello, stream, terminal or agent host changes. The existing checkout routes in
  `crates/farhelm-helm/src/launches/CONTRACT.md` suffice.
- R-ZM4W8 and R-QMPWJ — No persisted meaning, default, format, fixture, restart, running session or resume change. The
  draft lives only in the open UI under `crates/gui/farhelm-gui/src/store/CONTRACT.md`.
- R-RDJKN and R-C5698 — No release service, feedback, installer, updater, uninstall or Mac bundle change.
- No CLI, agent terminal, outbound connection, credential, trust, permission, destructive action, harness or provider
  change. Only the GUI's handling of refused writes changes. Existing launch authorization and command execution stay
  intact.

Run the whole-stack spec review once at step 11 of `plans/.agents/executing.md`, "Executing one plan", from the step 6
base through the tip. Follow `.agents/spec-compliance-review.md`, "Repeating a review". Verified local text and spec
corrections do not restart ordinary review, scope reassessment or unaffected runtime checks. Block under step 10 for an
unlisted change needing the maintainer unless a Decision covers it.

## Release note

No release note now; ask during the release.
