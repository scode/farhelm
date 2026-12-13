# Fix retired Cursor template launch, copy, and retirement spec rules

- Repository: `scode/farhelm` (the checkout the executing session runs in; every repository path below is
  repo-relative).
- Plan slug: `retired-cursor-polish`
- Dependencies: none.

## The goal

Execute the 8 triaged review-feedback outcome(s) listed below from `TRIAGE_OUTCOMES.md` in accordance with
`review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": **one reviewable commit, bookmark, and
draft PR per outcome** in a single linear stack.

Each PR carries:

- the agreed code, test, documentation, and/or specification changes for its outcome (never split `fix spec+code` across
  PRs);
- removal of its `review_feedback_queue/<file>` file and its line in `review_feedback_queue/INDEX.md`;
- graduation of its entry from `TRIAGE_OUTCOMES.md` to the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final
  `Execution:` field recording the jj change ID, bookmark, and backfilled draft PR URL;
- any required changelog fragment per `AGENTS.md`, "Changelog fragments";
- any spec rule edit from `## Spec compliance` that belongs to the behavior that PR changes.

Planned stack (one draft PR per outcome):

1. PR 01 (`plan/retired-cursor-polish/01-cursor-command-resume-rule`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-cursor-command-resume-rule.md` (`review_feedback_queue/trailing-cursor-command-resume-rule.md`)
2. PR 02 (`plan/retired-cursor-polish/02-cursor-recovery-rule`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-cursor-recovery-rule.md` (`review_feedback_queue/trailing-cursor-recovery-rule.md`)
3. PR 03 (`plan/retired-cursor-polish/03-cursor-custom-edit-rule`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-cursor-custom-edit-rule.md` (`review_feedback_queue/trailing-cursor-custom-edit-rule.md`)
4. PR 04 (`plan/retired-cursor-polish/04-cursor-clone-replacement`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-cursor-clone-replacement.md` (`review_feedback_queue/trailing-cursor-clone-replacement.md`)
5. PR 05 (`plan/retired-cursor-polish/05-cursor-repair-permissions`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-cursor-repair-permissions.md` (`review_feedback_queue/trailing-cursor-repair-permissions.md`)
6. PR 06 (`plan/retired-cursor-polish/06-cursor-standalone-repair`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-cursor-standalone-repair.md` (`review_feedback_queue/trailing-cursor-standalone-repair.md`)
7. PR 07 (`plan/retired-cursor-polish/07-cursor-bulk-refusal`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-cursor-bulk-refusal.md` (`review_feedback_queue/trailing-cursor-bulk-refusal.md`)
8. PR 08 (`plan/retired-cursor-polish/08-cursor-hidden-template-prompt`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-cursor-hidden-template-prompt.md` (`review_feedback_queue/trailing-cursor-hidden-template-prompt.md`)

### Acceptance criteria and execution complexity gate

Each PR must satisfy the verbatim **Completion criteria** recorded in its `TRIAGE_OUTCOMES.md` entry (quoted below under
`## Decisions already made`), the maintainer's 2026-12-13 planning answers below, and all applicable spec rules in
`## Spec compliance`.

**Execution complexity gate:** On every code-changing outcome, if implementing the fix reveals significant complexity
that this plan did not anticipate, stop before building complex unapproved machinery, push consistent earlier PRs, and
use `queue block` (`plans/.agents/executing.md`, "Executing one plan", step 10) to explain the cause so the maintainer
can decide whether to simplify, drop, or accept the complexity. This is a judgment gate on actual complexity, not a
line-count threshold.

## Decisions already made

### Global planning decisions (maintainer submission, 2026-12-13)

- **Execution mode:** Explicit No-workhorse mode (no `scode-galaxy-brain` or `scode-model-routing`).
- **Per-PR review gate:** Single fresh-context Opus 5.5 agent at high effort with the general review charter (no swarm).
- **Complexity gate:** Actual-complexity gate only (block via `queue block` on unexpected significant complexity; no
  line-count gate).
- **Approved product-rule and approval-gated rule edits:** Maintainer approved all 4 proposed rule edit(s) recorded in
  `## Spec compliance` verbatim as shown on the planning questions page.

### Settled triage outcomes (verbatim from `TRIAGE_OUTCOMES.md`)

The entries below preserve the maintainer's triage decisions and completion criteria verbatim so the executor and
independent reviewers can check every implementation choice against the original record.

#### PR 01: `trailing-cursor-command-resume-rule.md`

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6). CONTRACT/harness-cursor.md:8-10 defines scope as "sessions and templates
  that selected Cursor or declared it on a command", while R-K14V2 (:24-25, :52-54) states "Cursor and OpenCode launches
  have no stored resume command and get no Restart with". Under CONTRACT/session-creation.md R-FZ2CQ and R-2XND9, a
  command launch declaring Cursor could store an explicit user-written resume command;
  crates/farhelm-proto/src/session_launch.rs:231-243 (CommandLaunch::validate_stored) still accepts it,
  crates/gui/farhelm-gui/src/launcher/draft.rs:741-742 preserves it in Clone/Replace with, and
  crates/farhelm-supervisor/src/agent_kind/mod.rs:2295,2316-2318 explicitly documents that an explicit resume template
  on a session with no integration is stored but never run. Restart and Restart with are still refused independently
  (R-HPYP7, crates/farhelm-helm/src/sessions.rs:2368-2392). No code defect; pure spec wording inaccuracy.
- Decision: Accepted Q4 per-item recommendation (`fix spec`: A one-sentence spec edit eliminates an internal
  contradiction inside the Cursor retirement rules so future reviewers do not re-raise it or assume declared commands
  cannot hold a resume command.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: In CONTRACT/harness-cursor.md R-K14V2 (summary and detail), narrow the statement that Cursor and
  OpenCode launches have no stored resume command to built-in agent launches, and note that a saved command launch
  declaring Cursor may still retain a user-written resume command that stays editable in Clone and Replace with and is
  never run because Restart and Restart with stay refused under R-HPYP7. Run `python3 -B scripts/spec-for check`. Remove
  the feedback file and its index entry.
- Execution: pending.

#### PR 02: `trailing-cursor-recovery-rule.md`

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6). Even after commit 65877eaec (#5306) edited
  CONTRACT/durability-and-upgrades.md:304-305 (R-2DFP2) to add old Grok, R-2DFP2 still reads: "The card offers Restart
  when the session can resume its conversation (R-3XDE5), and Replace... For a legacy session that cannot restart
  (R-C6P0Z) or a session that selected or declared Cursor (R-HPYP7) or old Grok, the card offers Replace with in place
  of Replace. An old Grok session can still offer Restart if resumable." This limits legacy Replace-with substitution to
  "a legacy session that cannot restart", contradicting CONTRACT/sessions-lifecycle.md:115-116 R-2RVX3 ("Replace is
  offered wherever Clone is offered, except that a legacy session (R-EY4Z6) or one that selected or declared Cursor
  (R-HPYP7) or old Grok offers only Replace with") and R-EY4Z6. Implementation in
  crates/gui/farhelm-gui/src/session_pane/card.rs:266-268,453-485 and
  crates/gui/farhelm-gui/src/session_list/replace.rs:273-279, and test
  crates/gui/farhelm-gui/src/session_pane/card_tests.rs:1207-1221
  (a_resumable_legacy_session_offers_restart_but_only_edited_replacement) all correctly offer Restart + Replace with
  (and never plain Replace) for resumable legacy sessions. Pure spec inconsistency.
- Decision: Accepted Q4 per-item recommendation (`fix spec`: A one-sentence fix removes a direct contradiction between
  two product rules that remained even after the recent Grok Build 2.x update touched the same paragraph.) on the
  2026-12-12 triage page (submission 1).
- Completion criteria: Update CONTRACT/durability-and-upgrades.md R-2DFP2 (detail, and summary if needed) so that every
  legacy session—whether or not it can also offer Restart—substitutes Replace with for plain Replace on the interrupted
  card, matching R-2RVX3, R-EY4Z6, and card_tests.rs, while retaining R-C6P0Z's narrower guarantee for non-resumable
  legacy sessions. Run `python3 -B scripts/spec-for check`. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 03: `trailing-cursor-custom-edit-rule.md`

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6). CONTRACT/launch-agent-options.md:57-58,296-303 R-P2C21 states
  unconditionally that "Clone, Replace with and Restart with allow editing them" (Custom permission words), while
  CONTRACT/harness-cursor.md:20-23 R-HPYP7 says "Clone and Replace with keep the saved launch editable and require
  changing or clearing the Cursor choice." In crates/gui/farhelm-gui/src/launcher/view.rs:2098-2118, when the selected
  harness is retired (Cursor or Grok (old)), the launcher intentionally renders a read-only saved-launch summary
  (including Custom words) and returns early before line 2181 would render the editable Custom flags field; switching to
  an offered agent clears the Custom words as required (crates/gui/farhelm-gui/src/launcher/draft.rs:874-883). Code
  behavior is deliberate and sensible; only R-P2C21 lacks a retired-agent qualification.
- Decision: Accepted Q4 per-item recommendation (`fix spec`: A single-sentence spec clarification matches the
  intentional launcher design for both Cursor and old Grok and stops future reviews from flagging the read-only summary
  as a spec violation.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: In CONTRACT/launch-agent-options.md R-P2C21 (summary and detail), qualify the Clone/Replace with
  editing promise for retired agents: their saved Custom words are shown read-only in the saved-launch summary and
  cleared when switching to an offered agent, keeping the launch refusal and cross-agent clearing unchanged. Run
  `python3 -B scripts/spec-for check`. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 04: `trailing-cursor-clone-replacement.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/farhelm-helm/src/agent_requests.rs:4235-4238, ordinary
  `agent clone` calls crate::sessions::mode_from_source(&source, "the user can start a copy with Clone or Replace with,
  which choose a launch"), which crates/farhelm-helm/src/sessions.rs:2382-2392,2404-2417 formats into
  `"Cursor is no longer offered. Instead, the user can start a copy with Clone or Replace with, which choose a launch."`
  (and the same for legacy and old Grok sessions). Contrast this with environment clone right below at
  agent_requests.rs:4684-4687, which already passes `"the user can start a copy with Clone, which chooses a launch"`.
  CONTRACT/sessions-lifecycle.md R-33S1Z says Clone leaves the source untouched, whereas R-FZD2N says Replace with
  creates then deletes the source. No automatic deletion occurs because Replace with requires a separate user action and
  explicit source-deletion confirmation (R-2PHC8). Existing assertions in agent_requests.rs and
  agent_listing_real_stack.rs:786 expect "Replace with" in that refusal string and would need updating if changed.
- Decision: Accepted Q4 per-item recommendation (`fix code`: It is a one-line fix that removes an inaccuracy already
  fixed in the sibling environment-clone refusal right below it and avoids agents recommending a destructive action when
  asked to copy a session.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity
  gate.
- Completion criteria: In crates/farhelm-helm/src/agent_requests.rs:4235-4238, update the ordinary `agent clone` refusal
  remedy so it no longer describes Replace with as starting a copy—either recommend Clone alone (matching environment
  clone at :4684-4687) or explicitly state that Clone makes a copy while Replace with replaces and deletes the original.
  Update the matching refusal assertions in crates/farhelm-helm/src/agent_requests.rs and
  crates/farhelm/tests/e2e/agent_listing_real_stack.rs. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

#### PR 05: `trailing-cursor-repair-permissions.md`

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/templates/editor/rows.rs:439-445, switching a
  template's agent in the Templates editor updates only fields.agent and fields.custom_agent, leaving an explicit
  fields.permissions = Some(Some(LaunchPermission::Yolo)) intact because Codex/Claude offer YOLO
  (templates/fields.rs:301-310,389-402). Likewise, in crates/farhelm-helm/src/agent_requests.rs:3992-4010,
  `merge_template_fields` keeps existing.permissions when `--permissions` is omitted (required by
  CONTRACT/agent-cli-launch.md R-FVC4K and R-WVMVV, and shown on the approval card). Applying that repaired template
  later sets explicit YOLO (templates/apply.rs:618-629), which after a successful user launch becomes the helm-wide
  remembered permission under CONTRACT/launch-agent-options.md R-RMC2Y. The ambiguity is in
  CONTRACT/launch-agent-options.md:81,381-385 R-8RFZD ("Replacing a harness clears incompatible choices and a permission
  equal to the previous harness's default"), which does not explicitly limit itself to launcher drafts even though
  crates/farhelm-proto/src/launch/CONTRACT.md:278-285 R-05AM3 scopes that boundary to the launcher and
  CONTRACT/templates.md R-BKGDB / templates/INTERNALS.md R-1V9GY treat editor fields as explicit wire fields shown to
  the user before Save. Explicit YOLO stays visible in the editor and approval card, requires Save/approval, and still
  hits the host's YOLO confirmation gate (R-NDFEJ).
- Decision: Accepted Q4 per-item recommendation (`fix spec`: The Templates editor deliberately treats every row as an
  explicit stored setting that stays visible until you remove or change it (never silently mutating other rows on agent
  switch), and agent template edits must preserve omitted fields by design. Clarifying the rule as launcher-only matches
  how both surfaces actually work.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: If fixing spec: in CONTRACT/launch-agent-options.md R-8RFZD (summary and detail), clarify that
  clearing a permission equal to the previous harness's default applies to switching agents in a launcher draft
  (matching R-05AM3), whereas the Templates editor keeps explicit saved fields visible until the user changes or removes
  them and `agent template edit` preserves unspecified fields (R-FVC4K, R-WVMVV). Run
  `python3 -B scripts/spec-for check`. If fixing code instead: in crates/gui/farhelm-gui/src/templates/editor/rows.rs,
  clear or reset an explicit permission equal to the previous harness's default when switching agents in the Templates
  editor, and add a regression test. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 06: `trailing-cursor-standalone-repair.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/farhelm-helm/src/agent_requests.rs:3521-3529, refusing a retired
  agent in a template write says:
  `"{agent} is no longer offered. Choose another --agent for an Agent template. For a command, omit --agent on create or remove the saved agent type in the Templates dialog."`
  Removing only the agent type in the Templates dialog (crates/gui/farhelm-gui/src/templates/fields.rs:168-171) lets the
  template save because CONTRACT/templates.md R-1EEKC and crates/farhelm-helm/src/launches/CONTRACT.md R-MDN9D defer
  assembled-launch placeholder checks to launch (so partial stacked templates can still save). However, a formerly
  standalone Cursor or old Grok command template still carries `{farhelm_args}` (required by
  CONTRACT/session-creation.md R-4Y697) and possibly a resume command (R-2XND9), both of which
  crates/farhelm-proto/src/session_launch.rs:220-243 refuses at launch when no agent type is declared (with clear
  field-specific messages). Applies to retired old Grok command templates too. Not covered by FILTER.md (deterministic
  CLI refusal).
- Decision: Accepted Q4 per-item recommendation (`fix code`: Adding one short phrase to the refusal text saves a
  frustrating two-step repair loop for both Cursor and old Grok command templates at essentially zero cost.) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In crates/farhelm-helm/src/agent_requests.rs:3524-3528, extend the retired-agent template refusal
  hint to note that if a command template will run on its own without a declared agent type, you should also remove
  `{farhelm_args}` and any resume command (preserving partial templates meant for stacking). Update any affected
  refusal-text tests. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that
  plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 07: `trailing-cursor-bulk-refusal.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/session_list/bulk.rs:554-555,1215-1227, bulk
  Restart/Replace evaluates the environment state (`deleting_reason` or `ENVIRONMENT_FROZEN`: "not started, its
  environment is suspended, stopped or changing. Resume it, then try again.") before checking `target.how`. When a
  stopped Cursor, old Grok, or legacy session (`Err(CannotStart::NeedsEdit(reason))` from replace.rs:273-279) sits in a
  suspended/stopped/changing environment and is marked alongside an eligible row, the batch reports
  `ENVIRONMENT_FROZEN`, telling the user to resume and try again even though bulk Restart/Replace will still refuse that
  row with `NeedsEdit` after resuming (whereas Replace with is already available to prepare a new launch for a resumable
  environment). Not covered by plans/queue/safe-session-replacement.md PR 04 (`trailing-bulk-held-back-replace.md`),
  which keeps displayed environment exclusions across a reconnect rather than changing the wording when a `NeedsEdit`
  row is in a frozen environment. CONTRACT/session-list.md R-QJK5S requires noting the frozen environment state, and
  CONTRACT/harness-cursor.md R-HPYP7 requires Replace with for Cursor. Not covered by FILTER.md (deterministic UI
  state).
- Decision: Accepted Q4 per-item recommendation (`fix code`: A small, self-contained message tweak avoids sending users
  on a wasted resume-and-retry round trip for Cursor, old Grok, and legacy sessions in suspended environments.) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/session_list/bulk.rs:1215-1227, when a row in bulk Restart/Replace
  has both a frozen (suspended, stopped, or changing) environment and `CannotStart::NeedsEdit(reason)`, keep the
  environment-state explanation required by R-QJK5S and direct the user to Replace with instead of advising "Resume it,
  then try again." Leave deleting-environment precedence intact, and add a regression test in bulk_start_tests.rs
  covering a Cursor row in a suspended environment marked alongside an eligible row. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 08: `trailing-cursor-hidden-template-prompt.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6), affecting both Cursor and retired Grok (old). In
  crates/gui/farhelm-gui/src/launcher/view.rs:2098-2118, while a retired harness is selected (e.g., Clone or Replace
  with of a Cursor or old Grok session), the launcher renders a read-only summary and returns early before drawing the
  Initial prompt box, escaped invisible-formatting notice, or Clear button (:2133-2180). Applying a prompt-only template
  (sets fields.prompt without fields.agent) calls farhelm_proto::launcher::apply_template
  (crates/farhelm-proto/src/launcher.rs:1003-1021), which checks only `harness.supports_initial_prompt(false)`—still
  `true` for Cursor and Grok (crates/farhelm-proto/src/launch.rs:351-368)—and therefore accepts and installs the prompt
  into draft.prompt (crates/gui/farhelm-gui/src/templates/apply.rs:233-238), even though launcher/request.rs:542-549
  treats prompt as inactive for retired harnesses and templates/fields.rs:201-214 marks Field::Prompt unoffered for
  retired harnesses. Then focusing a supported replacement agent chip and pressing Enter runs `choose(index)` (retaining
  draft.prompt) and `on_enter` (`launcher.press`) synchronously in one key event
  (crates/gui/farhelm-gui/src/components/radio_group.rs:583-593, launcher/view/choices.rs:385-391,466-482), sending
  `active_prompt()` on the newly selected agent with no intervening frame ever showing the prompt or R-C4JRZ's escaped
  read-only warning for invisible formatting. Not covered by plans/queue/visible-control-actions.md PR 05
  (`trailing-replace-before-repair-shown.md`, which preserves deliberate Enter on a choice button under R-YPHS5) or
  FILTER.md. Could plausibly be raised to `highest` only if bypassing R-C4JRZ's invisible-formatting disclosure before
  sending a prompt to an agent is judged a security concern; left in `other` because the user must deliberately apply a
  saved template and press Enter on a replacement chip, and YOLO/Guarded gates still apply.
- Decision: Accepted Q4 per-item recommendation (`fix code`: Refusing an initial prompt when the resulting selected
  agent is retired is a small, clean fix that aligns template application with the launcher's own prompt-support checks,
  protects both Cursor and old Grok clones, and ensures an initial prompt (including invisible formatting) is never sent
  unseen.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In crates/farhelm-proto/src/launcher.rs (`apply_template`), refuse `fields.prompt` atomically
  naming "initial prompt" when the resulting selected harness is retired (`harness.is_retired()`), matching R-94924,
  `active_prompt()`, and `Field::Prompt.offered()` (while still allowing a template that switches to a live agent in the
  same template to set a prompt). Add regression tests in crates/farhelm-proto/src/launcher.rs and
  crates/gui/farhelm-gui/src/templates/apply_tests.rs covering prompt-only template application onto a retired
  Cursor/old-Grok Clone draft alongside a template that both replaces the retired agent and supplies a prompt. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

## Implementation outline and requirement sources

Keep the three requirement sources below distinct during execution and review:

1. **Maintainer requests and settled decisions:** The verbatim `TRIAGE_OUTCOMES.md` entries and 2026-12-13 planning
   decisions in `## Decisions already made`, plus the approved rule texts in `## Spec compliance`. Only the maintainer
   (or a `## Decisions` entry added later) may relax or reverse these.
2. **Binding repository constraints:** `AGENTS.md` (especially "The live install is off-limits", "Sharing the machine
   with other agents", "Code rules", "Conventional Commits", "Changelog fragments", and "Tests and validation"),
   `plans/AGENTS.md`, `plans/.agents/executing.md`, `plans/.agents/outside-files.md`,
   `review_feedback_queue/.agents/execute-outcomes.md`, `.agents/spec-compliance-review.md`, `.agents/validation.md`,
   `.agents/test-evidence.md`, `.agents/test-authoring.md` (whenever changing tests or fixtures), and every applicable
   module spec in `## Spec compliance`.
3. **Planner-proposed implementation outline (below):** Repository-grounded guidance from the fresh-context planning
   scope review, identifying existing mechanisms to reuse, traps to avoid, and stack ordering. The executor may replace
   or simplify planner-proposed mechanics when a smaller coherent design still satisfies all maintainer decisions and
   binding constraints (logging consequential choices as `DECISION`).

### Planner-proposed outline and reuse guidance

All 8 triaged outcomes are already minimal (4 one-sentence spec edits, 4 localized code edits introducing no new
subsystems), and keeping 8 PRs is required by review_feedback_queue/.agents/execute-outcomes.md. Concrete
simplifications found: (1) drop the unnecessary visible-control-actions.md dependency from draft.md (only
safe-session-replacement.md overlaps via bulk.rs); (2) narrow draft.md's 28-path spec-for list (which includes untouched
modules and scripts/spec-for itself, 910.3 KB) to the 9 edited paths (788.3 KB) and per-PR paths at execution time; (3)
reuse existing wording/mechanisms cleanly in PR 04 (sibling environment-clone remedy at agent_requests.rs:4686), PR 07
(compose CannotStart::NeedsEdit(reason) from replace::unavailable onto the frozen-environment prefix across displayed
and live checks after safe-session-replacement PR 04), and PR 08 (add harness.is_retired() directly in apply_template
without changing supports_initial_prompt or generalizing to other fields), and drop the leftover code-fix fallback
clause from PR 05. No unresolved user decisions remain.

PR 01 (fix spec): Edit CONTRACT/harness-cursor.md R-K14V2 (:24-25, :52-58) to scope the missing resume command to
built-in agent launches and note saved declared commands retain their editable user-written resume command
(session_launch.rs:231-243, launcher/draft.rs:741-742) while R-HPYP7 refuses Restart/Restart with. PR 02 (fix spec):
Edit CONTRACT/durability-and-upgrades.md R-2DFP2 detail (:304-305) so all legacy sessions substitute Replace with for
plain Replace regardless of resumability, matching R-2RVX3, R-EY4Z6, and session_pane/card.rs:266-268,453-485. PR 03
(fix spec): Edit CONTRACT/launch-agent-options.md R-P2C21 (:57-58, :296-303) to qualify that retired agents display
saved Custom words read-only in the saved-launch summary (launcher/view.rs:2098-2118) and clear them on switching to an
offered agent (launcher/draft.rs:874-883). PR 04 (fix code): In crates/farhelm-helm/src/agent_requests.rs:4235-4238,
pass the same Clone-only remedy already used by environment clone at :4684-4687 (optionally via a shared local const)
into sessions::mode_from_source, and update assertions in agent_requests.rs:11685 and
crates/farhelm/tests/e2e/agent_listing_real_stack.rs:786. PR 05 (fix spec): Edit CONTRACT/launch-agent-options.md
R-8RFZD (:81, :381-385) to scope default-permission clearing to launcher drafts (matching
crates/farhelm-proto/src/launch/CONTRACT.md R-05AM3), keeping Templates editor and agent template edit behavior
untouched; drop the leftover code-fix alternative from outcomes.md. PR 06 (fix code): In
crates/farhelm-helm/src/agent_requests.rs:3524-3528, extend the existing retired-agent template refusal string with one
phrase noting standalone command templates without a declared agent also need {farhelm_args} and any resume command
removed; update assertions in agent_requests.rs:11704-11730 without touching check_template_shape or
CommandLaunch::validate_stored. PR 07 (fix code): In crates/gui/farhelm-gui/src/session_list/bulk.rs (start_marked
around :1215-1227, building on safe-session-replacement.md PR 04's displayed+live frozen exclusion), combine the
frozen-environment note with CannotStart::NeedsEdit(reason) from session_list/replace.rs:264-280 instead of
ENVIRONMENT_FROZEN's resume-and-retry hint, keeping deleting_reason precedence intact; add regression coverage in
session_list/bulk_start_tests.rs. PR 08 (fix code): In crates/farhelm-proto/src/launcher.rs:1011-1019 (apply_template),
refuse fields.prompt when harness.is_retired() || !harness.supports_initial_prompt(false) (matching
launcher/request.rs:542-549 active_prompt and templates/fields.rs:201-214 Field::Prompt.offered), leaving
LaunchHarness::supports_initial_prompt, launcher/view.rs, and templates/apply.rs untouched; add tests in
crates/farhelm-proto/src/launcher.rs and crates/gui/farhelm-gui/src/templates/apply_tests.rs.

## Scope reassessment

Before implementing any substantial departure from the planner-proposed outline — for example a new parser, registry,
recovery protocol, compatibility layer, a new mechanism duplicating an existing one, or an unplanned generalization —
run a fresh-context review at your own model and effort with this exact charter:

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

Supply the maintainer's request and settled decisions, this outline, the current diff, and the proposed departure (what
changed, why it is necessary, and which simpler alternative was ruled out). A close reuse-versus-duplication call that
planning did not foresee is a routine fork when every option stays within agreed scope: decide it after reassessment and
log it as `DECISION`. Repeated corrective reviews of the same component also require reassessing its necessity before
another repair round. Reuse an existing review checkpoint where it can answer this question rather than adding extra
swarms. Give any same-model sub-agents bounded units within the outline; unapproved new mechanisms are outside their
task, and if discovered mid-unit they must leave that part unimplemented and report the dependency honestly.

## Checkout check

Your first action is to confirm that the nearest Git worktree or jj workspace containing your working directory (a
`.git` file counts as well as a `.git` directory; never walk past it to an enclosing checkout) has a remote pointing to
`scode/farhelm` on GitHub (SSH or HTTPS, with or without `.git`). If it does not, stop before the resume protocol, write
nothing (not even a log), and report the wrong checkout. Every project file path in this goal file is relative to the
root of the checkout you are running in.

## Resume protocol

Right after the checkout check (and after claiming the plan and reading the freshly fetched plan file from `main@origin`
with any `## Decisions`), obtain this plan's record directory with `cargo xtask records path plan/retired-cursor-polish`
(`plans/.agents/outside-files.md`, "Files outside the repository"). Its `log.md` is this plan's working log — never
create a log file beside the checkout. Invoke the `agent-resumeable` skill on that `log.md` path. If `log.md` already
exists or open `plan/retired-cursor-polish/*` PRs exist on GitHub, read the entire log, all open
`plan/retired-cursor-polish/*` PRs, and any `## Decisions` section on `main@origin`, cross-check against GitHub (GitHub
is authoritative for what was pushed), and complete the resume check per `plans/.agents/executing.md`, "Executing one
plan", step 7 before doing new work. If neither exists, this is a fresh start.

## Execution mode

**No-workhorse mode** (explicit maintainer choice on 2026-12-13). Do not send any unit of your own decomposition to a
weaker model or lower effort than your own. Invoking, loading, or following `scode-galaxy-brain` or
`scode-model-routing` is forbidden at any point; if `scode-galaxy-brain` is already active when this run starts, this
explicit choice is the maintainer's instruction to stop it.

Same-model, same-effort sub-agents are allowed whenever they are likely to finish the work sooner without costing
quality, at your judgment (running concurrent writers in separate worktrees or jj workspaces and merging results back if
needed; you still own the `jjstack` stack and every PR). The required sub-agents listed in `plans/AGENTS.md`,
"Sub-agents this file requires" — the resume check, the cold reads of Blocked questions and reports, and the mandatory
spec-compliance reviews — are exempt from any delegation restriction and run as fresh-context, read-only native
sub-agents at your own model. The per-PR review gate below runs at its demanded model and effort, and scope reassessment
runs at your own model and effort. When a demanded model is not available natively, launch it via
`scode-harness-shellout`.

## PR discipline

- Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan". Build a single linear stack based
  on `main@origin` (or on this plan's own open `plan/retired-cursor-polish/*` PRs when resuming, after a careful rebase
  onto `main@origin` per `.agents/careful-rebase.md`); never base on another plan's PRs.
- Name bookmarks `plan/retired-cursor-polish/<nn>-<short-name>` (for example `plan/retired-cursor-polish/01-...`).
- Every PR stays a **draft**. Never mark a PR ready, enable auto-merge, or merge.
- Restructure an earlier PR in this plan's stack rather than stacking a correction commit on top (including open PRs
  created by an earlier run of this plan). Do not create cross-PR churn within the stack.
- Never edit anything under `plans/` in any code or bookkeeping PR of this stack.
- Before every push of a `plan/retired-cursor-polish/*` bookmark, run
  `scripts/plans-queue.py --repo scode/farhelm status` and confirm this plan's line still carries your claim ID, then
  push records (`cargo xtask records push plan/retired-cursor-polish executor -m 'push <bookmark>'`), then push the
  bookmark, and log the pushed commit ID in `plan/retired-cursor-polish`'s `log.md` (`plans/.agents/executing.md`, step
  9).
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", and "Tests and validation" (plus
  `.agents/validation.md`, `.agents/test-evidence.md`, and `.agents/test-authoring.md` when touching tests or fixtures).
  Note that `## Release note` below is for release curation, not a substitute for per-PR changelog fragments
  (`plans/.agents/executing.md`, step 8).
- Record each PR's jj change ID and bookmark in its graduated `TRIAGE_OUTCOMES_ARCHIVE.md` entry before creating the PR,
  then backfill the draft PR URL into the same commit and re-push via `jjstack amend`.

## Review gate

Before finishing any PR in the stack, run an independent review as an explicit demand: a **single fresh-context Opus 5.5
agent at high effort** (no skill, no swarm) with this complete general charter: review the PR's changes for general
correctness (bugs, unhandled cases, broken invariants, wrong behavior against the goal's acceptance criteria), design
(whether the shape of the change fits the codebase and the goal, and whether a simpler shape would), and idiomatic code
for the languages involved; report findings to a named file in the executor's scratch directory, most severe first, with
the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Launch the reviewer natively if Opus 5.5 at high effort is available as a native sub-agent, otherwise through
`scode-harness-shellout` (never hardcode a CLI command here; follow that skill's harness files). Give the reviewer the
full charter above, the repo root resolved at run time, the commit range or bookmark to review, the relevant acceptance
criteria (and `.agents/test-authoring.md` verbatim when the PR changes tests or fixtures), and a private findings file
path in your scratch directory. Address what it finds before moving on.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog
(`scripts/watchdog` inside the `scode-build-goal` skill directory, resolved via `realpath` at run time; requires `deno`)
per `scode-build-goal`, "Resource watchdog" and `plans/.agents/outside-files.md`, "Files outside the repository".

- **Status file:** `farhelm-plan-retired-cursor-polish-watchdog.json` in the parent directory of the executing checkout
  (derived per `scode-build-goal`, "Placing the files"), never inside the `plan/retired-cursor-polish` record directory.
- **Watched paths (`--path`):** the executing checkout root, your home directory, the system temp directory (`/tmp`),
  the directory holding the status file, your session scratch directory, and any worktree or build directory later
  created on another filesystem (restart the sampler with it added). Sampling interval: 60 seconds; default alert
  thresholds.
- **Verification and operation:** Verify the mechanism first on throwaway status files in your scratch directory
  (`--interval 5`, `--synthetic-alert`, killed pid, `--stall-after 2`), then stop the throwaway runs. Arm observer
  first, then sampler (Claude Code Monitor tools at 30-minute timeout, Codex `skillette-codex-wake-on-exit`, or plain
  background fallback if neither mechanism is available or verification fails). Run `watchdog check --status <file>`
  before every new workload launch and at natural boundaries. On `ALERT`, `WORSE`, `STALE`, or `ERROR`, pause new
  launches immediately and reclaim owned worktrees/caches or restart a dead/hung sampler before resuming. Record monitor
  handles, watched paths, and delivery mode in `log.md`, reconcile any fresh earlier sampler on resume, and stop owned
  monitors when done.

## Decision logging

Log major design and implementation decisions in `plan/retired-cursor-polish`'s `log.md` as they happen with a scannable
`DECISION` label and the alternatives considered, especially choices that could reasonably have gone another way.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation: no direct questions, no harness question
tool prompts, no offers of extra work, and no turns left waiting for confirmation (`plans/AGENTS.md`, "Unattended means
no questions").

- **Routine implementation forks** within the agreed scope, settled decisions, and module specs are yours to decide:
  pick the simplest option that fits, log it as `DECISION`, and keep going. Remove unnecessary planner-invented
  machinery when the requested behavior and repository constraints still hold.
- **Decisions only the maintainer can make** — a material scope expansion, a weakened guarantee, an omitted required
  behavior, an unlisted product-rule or approval-gated rule change, a rebase conflict needing a design choice, or an
  unexpectedly complex fix that trips the execution complexity gate — must **block** per `plans/.agents/executing.md`,
  "Executing one plan", step 10: push consistent work, write a clear maintainer-facing question (cold-read by a
  sub-agent for completeness and public-repo hygiene), push records, run `queue block`, and close. Never log a required
  authorization as a `DECISION`.
- **Notes and possible follow-ups** are never questions or blocks: record them as statements in the closing report
  (`plans/.agents/executing.md`, step 11).

## Done criterion

This goal is done when the linear stack of open draft `plan/retired-cursor-polish/*` PRs (open, not ready, not merged)
covers every outcome listed in `## The goal`, every PR has passed its Opus 5.5 high review gate and required
spec-compliance reviews, all `review_feedback_queue/` removals and `TRIAGE_OUTCOMES.md` -> `TRIAGE_OUTCOMES_ARCHIVE.md`
graduations are in place, and the latest `## Decisions` entry on `main@origin` (if any) is satisfied. Delivering the
closing report (`plans/.agents/executing.md`, step 11) is the executor's closing step after the goal is done.

## Spec compliance

### Planning routing commands

```bash
python3 -B scripts/spec-for CONTRACT/agent-cli-launch.md CONTRACT/durability-and-upgrades.md CONTRACT/harness-cursor.md CONTRACT/launch-agent-options.md CONTRACT/session-creation.md CONTRACT/session-list.md CONTRACT/sessions-lifecycle.md CONTRACT/templates.md crates/farhelm-helm/src/agent_requests.rs crates/farhelm-helm/src/launches/CONTRACT.md crates/farhelm-helm/src/sessions.rs crates/farhelm-proto/src/launch.rs crates/farhelm-proto/src/launch/CONTRACT.md crates/farhelm-proto/src/launcher.rs crates/farhelm-proto/src/session_launch.rs crates/farhelm-supervisor/src/agent_kind/mod.rs crates/farhelm/tests/e2e/agent_listing_real_stack.rs crates/gui/farhelm-gui/src/components/radio_group.rs crates/gui/farhelm-gui/src/launcher/draft.rs crates/gui/farhelm-gui/src/launcher/view.rs crates/gui/farhelm-gui/src/session_list/bulk.rs crates/gui/farhelm-gui/src/session_list/replace.rs crates/gui/farhelm-gui/src/session_pane/card.rs crates/gui/farhelm-gui/src/session_pane/card_tests.rs crates/gui/farhelm-gui/src/templates/apply.rs crates/gui/farhelm-gui/src/templates/apply_tests.rs crates/gui/farhelm-gui/src/templates/editor/rows.rs crates/gui/farhelm-gui/src/templates/fields.rs scripts/spec-for
python3 -B scripts/spec-for --part harness-cursor
python3 -B scripts/spec-for --part launcher-flow
python3 -B scripts/spec-for --part sessions-lifecycle
python3 -B scripts/spec-for --part templates
```

### Must honor

- R-P3M2C (CONTRACT/agent-cli-launch.md): agent clone refuses legacy, Cursor, or old Grok sources with an accurate
  remedy.
- R-BA5NJ (CONTRACT/agent-cli-launch.md): Retired --agent cursor and --agent grok stay refused with a remedy.
- R-FVC4K (CONTRACT/agent-cli-launch.md): agent template edit sets only the given fields and preserves omitted fields.
- R-WVMVV (CONTRACT/agent-cli-launch.md): Agent template writes cannot unset a field.
- R-64YSH (CONTRACT/agent-cli-launch.md): CLI launches validate identically to GUI launches with field-naming refusals.
- R-HVVWM (CONTRACT/agent-cli-launch.md): Templates apply first in order, then flags act as further edits.
- R-26DT9 (CONTRACT/agent-cli-launch.md): Supported agents keep initial-prompt support and unsupported agents continue
  refusing it.
- R-RAFEN (CONTRACT/agent-cli-core.md): There is no farhelm agent replace.
- R-PQX7A (CONTRACT/agent-cli-environments.md): Environment clone keeps targeting the source's recipe/place and refusing
  retired/legacy sources with a Clone remedy.
- R-2SP52 (CONTRACT/agent-cli-approvals.md): Template approval cards keep showing explicit permission fields as stored.
- R-MSEN9 (CONTRACT/destructive-consent.md): Destructive confirmations authorize only what was on screen (Replace with
  keeps its own confirmation).
- R-QJK5S (CONTRACT/session-list.md): Bulk Restart/Replace leaves out frozen or deleting environment rows with a line
  naming the environment state, keeping deleting-environment precedence.
- R-CH7N8 (CONTRACT/session-list.md): Bulk Restart/Replace restarts resumable sessions and uses ordinary Replace only
  where available (never for Cursor, old Grok, or legacy).
- R-87FAP (CONTRACT/session-list.md): Bulk failures/refusals stay row-local without undoing siblings.
- R-4S0RT (CONTRACT/environments-sandbox-sessions.md): Deleting environments keep their deleting state and unavailable
  actions ahead of other refusals.
- R-HE14H (CONTRACT/environments-sandbox-sessions.md): Suspended environment toolbars keep Stop, Restart, and plain
  Replace disabled while Clone, Delete, and launcher-backed Replace with follow their contracts.
- R-6J06Y (CONTRACT/tensorlake-hosts.md): Launching (including Replace with) on a suspended host resumes it and waits
  for a fresh connection.
- R-Y79SG (CONTRACT/tensorlake-hosts.md): Hosts mid-suspend or mid-resume offer no competing lifecycle action.
- R-B4C16 (CONTRACT/tensorlake-hosts.md): A host another surface is suspending or resuming stays unavailable for a new
  launch.
- R-ESEV3 (CONTRACT/environments-containers.md): A launch on a stopped container starts it and speaks of starting rather
  than resuming.
- R-DSP39 (CONTRACT/templates.md): Applying a template applies launch kind, then agent type, then every other field, so
  a template switching off a retired agent can still set an initial prompt.
- R-94924 (CONTRACT/templates.md): A template with an inapplicable field is refused naming the field and applies
  nothing.
- R-TPMHP (CONTRACT/templates.md): The template editor shows only the fields the template sets, with explicit add and
  remove actions.
- R-BKGDB (CONTRACT/templates.md): Incompatible template fields stay visible and block saving until corrected or
  removed.
- R-1EEKC (CONTRACT/templates.md): Template save checks only standalone unquoted placeholders; assembled-launch
  placeholder requirements stay checked at launch so partial stacking templates still save.
- R-1QASV (crates/farhelm-helm/src/agent_requests/CONTRACT.md): Agent clone continues routing through the shared
  mode_from_source and do_create_session path.
- R-WKNSN (crates/farhelm-helm/src/agent_requests/INTERNALS.md): Helm agent create/spawn keeps using the shared
  apply_templates so CLI and launcher agree.
- R-CRWGR (crates/farhelm-helm/src/agent_requests/INTERNALS.md): Agent template write refusals still happen before any
  approval card.
- R-JB7V7 (crates/farhelm-helm/src/launches/CONTRACT.md): Command launches carry their own resume command; nothing
  derives one.
- R-MDN9D (crates/farhelm-helm/src/launches/CONTRACT.md): Template save checks refuse Cursor and old Grok
  choices/declarations while keeping assembled-launch placeholder checks at launch admission.
- R-QWZHF (crates/farhelm-helm/src/launches/CONTRACT.md): Agent template writes pass the merged template through the
  save check before approval and refuse retired Cursor/old Grok choices.
- R-S701A (crates/farhelm-helm/src/launches/INTERNALS.md): Saved Cursor launches retain Generic integration with no
  resume or capture, and new Cursor choices/declarations are refused before compilation.
- R-QT4W7 (crates/farhelm-helm/src/sessions/INTERNALS.md): Replace and clone_for_agent keep sharing
  sessions::mode_from_source over live source reads.
- R-89FMC (crates/farhelm-proto/src/launch/CONTRACT.md): CommandLaunch retains its optional declared agent type and
  user-written resume command as written.
- R-05AM3 (crates/farhelm-proto/src/launch/CONTRACT.md): Switching harnesses through a default-YOLO harness in the
  launcher drops earlier explicit-YOLO provenance.
- R-53JY9 (crates/farhelm-proto/src/launch/CONTRACT.md): Choosing a replacement agent runs reconcile_harness_selection
  (clearing incompatible Custom words).
- R-AZKKN (crates/farhelm-proto/src/launch/CONTRACT.md): farhelm_proto::launcher::apply_template stays the single pure
  template-application function shared by UI and helm, applying kind, agent type, then other fields.
- R-Q9RWS (crates/farhelm-proto/src/launch/CONTRACT.md): apply_template refuses inapplicable fields (including initial
  prompt on a retired harness) naming the field and leaving the launcher unchanged.
- R-C6P0Z (CONTRACT/durability-and-upgrades.md): Retain the narrower guarantee that an interrupted non-resumable legacy
  session offers Replace with in place of Replace.
- R-EY4Z6 (CONTRACT/durability-and-upgrades.md): Keep refusing plain Replace, agent clone, spawn --inherit-agent, and
  Restart with for legacy sessions with a clear remedy (PR 04's agent clone refusal and PR 07's frozen-environment bulk
  refusal).
- R-92RSQ (CONTRACT/durability-and-upgrades.md): Keep Clone and Replace with opening the launcher on the command tab
  with only the stored command filled in for legacy sessions.
- R-TXQH8 (CONTRACT/durability-and-upgrades.md): Keep Restart offered for resumable legacy sessions and unavailable for
  non-resumable ones.
- R-3XDE5 (CONTRACT/sessions-restart.md): Keep Restart offered only when the agent type is known, captured, and
  resumable (never for Cursor).
- R-9H18Q (CONTRACT/sessions-restart.md): Keep bulk Restart/Replace from starting any NeedsEdit session even when
  confirmations are skipped.
- R-SN1KA (CONTRACT/harness-grok.md): Keep old Grok sessions and templates readable without conversion and refused on
  new launches, saves, and applies until edited (PR 06 and PR 08).
- R-FYFY9 (CONTRACT/harness-grok.md): Keep old Grok barred from Restart with, plain Replace, agent clone, and spawn
  --inherit-agent, substituting Replace with (including PR 07's frozen-environment bulk refusal) and keeping retired
  containerized sessions Delete-only.
- R-RQBTB (CONTRACT/harness-grok.md): Keep plain Restart of old Grok gated on unified-Grok compatibility verification.
- R-EJHF8 (CONTRACT/session-creation.md): Keep the Initial prompt box and template prompt acceptance limited to
  supported live agents.
- R-0Z8G0 (CONTRACT/session-creation.md): Keep Goose, Pi, shells, and command launches refusing initial prompts and
  directly integrated agents accepting them.
- R-VR614 (CONTRACT/session-creation.md): Keep prompt drafts cleared on Clone/Replace with prefill and never installed
  unseen onto a retired-harness draft (PR 08).
- R-C4JRZ (CONTRACT/session-creation.md): Ensure a template prompt with invisible formatting is never accepted unseen
  onto a retired-harness draft without showing its escaped read-only warning (PR 08).
- R-4Y697 (CONTRACT/session-creation.md): Keep {farhelm_args} required only with a declared agent type, matching PR 06's
  standalone repair hint.
- R-FZ2CQ (CONTRACT/session-creation.md): Keep declared-agent command launches retaining their stored configuration
  while PR 01 aligns R-K14V2.
- R-2XND9 (CONTRACT/session-creation.md): Keep Resume on command launches requiring a declared agent type plus
  {conversation} and {farhelm_args}, matching PR 06's standalone repair hint.
- R-G0SAA (CONTRACT/session-creation.md): Keep command launches without a declared agent type or Resume opt-in
  unrestartable.
- R-6W088 (SHARED/running-sessions.md): Keep the explicit compatibility exception refusing new Cursor and old Grok
  launches, copies, and template writes.
- R-9FN1W (crates/farhelm/src/agent/CONTRACT.md): Keep agent template create/edit refusing retired agents with clear
  remedies (PR 06).
- R-2C6C4 (crates/farhelm/src/agent/CONTRACT.md): Keep agent template edit preserving omitted fields (PR 05).
- R-ZZXEG (crates/farhelm/src/agent/CONTRACT.md): Keep Cursor and old Grok CLI refusals carrying accurate remedies (PR
  04 and PR 06).
- R-F9K19 (crates/farhelm-supervisor/src/service/core/CONTRACT.md): Keep RestartOffer returning
  no_conversation_reporting for unintegrated sessions even with a stored user-written resume command (PR 01).
- R-8J5JV (crates/farhelm-supervisor/src/service/core/CONTRACT.md): Keep non-resume Restart offers refused before
  stopping anything.
- R-48XTJ (INTERNALS.md): Keep retired-harness checks dispatched exhaustively through LaunchHarness::is_retired() rather
  than matching individual harnesses in shared code.
- R-0GZCQ (CONTRACT/global.md): Keep every refusal in PR 04, PR 06, PR 07, and PR 08 concrete, actionable, and atomic.
- R-48XTJ: Dispatch retired-agent checks through exhaustive LaunchHarness methods, never per-harness branches in shared
  code.
- R-JF35D: Keep CLI commands, subcommands, and flags unchanged when refining agent-CLI refusal wording.
- R-0GZCQ: Keep every refused operation surfacing a concrete, actionable error.
- R-WQSFF: Keep Cursor unoffered, `cursor` reserved, saved choices readable without conversion, and Cursor templates
  unsaveable/unapplicable until repaired.
- R-9BQA6: Keep Cursor on generic activity with no conversation tracking or automatic Resume.
- R-HPYP7: Keep Restart, Restart with, plain Replace, `agent clone`, and `spawn --inherit-agent` refused for Cursor,
  directing users to Clone or Replace with appropriately.
- R-2RVX3: Keep legacy, Cursor, and old Grok sessions offering Replace with instead of plain Replace wherever Clone is
  offered.
- R-ZW3YM: Keep the recovery card offering Replace with in place of Replace for legacy, Cursor, and old Grok sessions.
- R-33S1Z: Keep Clone described and behaving as a non-destructive copy leaving the source untouched.
- R-FZD2N: Keep Replace with distinct from Clone as a create-then-delete replacement.
- R-5EYGS: Keep marked sessions acting through the session list's marked bar with clear per-row outcomes.
- R-MCT2Z: Keep retired containerized sessions supporting only Delete and excluded from bulk Restart/Replace.
- R-RMC2Y: Keep permission memory rules unchanged when clarifying R-8RFZD.
- R-NDFEJ: Keep host YOLO confirmation active for repaired templates that retain explicit YOLO.
- R-YPHS5: Preserve Enter-on-choice-button launch semantics by refusing hidden prompts at template application rather
  than altering choice controls.
- R-PPBCM: Keep component-layer choice-control Enter wiring unchanged.
- R-FD7CR: Keep segment/chip Enter-applies-first behavior unchanged.
- R-2KSKJ: Keep template prompt handling aligned with LaunchDraft::active_prompt().
- R-WZ9QD: Keep Clone and Replace-with prompt clearing and empty-prompt distinction intact.
- R-P14BV: Refuse a prompt-only template on a retired harness atomically before replaying any edit to the draft.
- R-2CBD0: Keep all-or-nothing unseen quick-launch template application intact.
- R-QR5S8: Show refused template-batch alerts below the command field without mutating the draft.
- R-04NHW: Preserve dormant omitted prompts across launch-kind switches when the template does not set fields.prompt.
- R-1V9GY: Keep Templates editor explicit wire fields visible until changed or removed.
- R-72V1B: Keep incompatible template fields visible and save-blocking while supporting partial stacked templates.
- R-GFBK1: Keep Command template agent-type options limited to declarable types while showing retired declarations as
  not offered.

### Must change

Every spec edit below is an explicit step in this plan and MUST land in the PR whose code changes that behavior (never
deferred to a separate PR). Every product-rule (`CONTRACT/<part>.md`) and approval-gated rule (`R-7NVTN`) edit marked as
maintainer-approved below was approved verbatim by the maintainer on 2026-12-13.

#### 1. `R-2DFP2` in `CONTRACT/durability-and-upgrades.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary:
  >
  > - R-2DFP2: An interrupted session shows a centered neutral card explaining that a reboot or update ended the agent,
  >   with no terminal. It offers Restart when resumable and Replace, otherwise only Replace with the reason (legacy,
  >   Cursor and old Grok exceptions in detail).
  >
  > Detail:
  >
  > ### R-2DFP2: The interrupted card
  >
  > Opening an interrupted session shows a centered neutral card in the empty terminal area explaining that a host
  > reboot or a Farhelm update ended the agent and that it needs an intentional restart. The terminal stays absent until
  > the user restarts the session or confirms replacement (Restart needs no confirmation there, R-W0R12). The card
  > offers Restart when the session can resume its conversation (R-3XDE5), and Replace, which starts a fresh session
  > under the same settings and keeps its inline destructive confirmation. A session that cannot resume offers only
  > Replace and says why. For a legacy session that cannot restart (R-C6P0Z) or a session that selected or declared
  > Cursor (R-HPYP7) or old Grok, the card offers Replace with in place of Replace. An old Grok session can still offer
  > Restart if resumable.

- **Approved / planned new text:**

  > Summary (unchanged):
  >
  > - R-2DFP2: An interrupted session shows a centered neutral card explaining that a reboot or update ended the agent,
  >   with no terminal. It offers Restart when resumable and Replace, otherwise only Replace with the reason (legacy,
  >   Cursor and old Grok exceptions in detail).
  >
  > Detail:
  >
  > ### R-2DFP2: The interrupted card
  >
  > Opening an interrupted session shows a centered neutral card in the empty terminal area explaining that a host
  > reboot or a Farhelm update ended the agent and that it needs an intentional restart. The terminal stays absent until
  > the user restarts the session or confirms replacement (Restart needs no confirmation there, R-W0R12). The card
  > offers Restart when the session can resume its conversation (R-3XDE5), and Replace, which starts a fresh session
  > under the same settings and keeps its inline destructive confirmation. A session that cannot resume offers only
  > Replace and says why. For any legacy session (R-EY4Z6, R-C6P0Z) or a session that selected or declared Cursor
  > (R-HPYP7) or old Grok (R-FYFY9), the card offers Replace with in place of Replace. A legacy or old Grok session can
  > still offer Restart if resumable (R-TXQH8, R-RQBTB).

#### 2. `R-K14V2` in `CONTRACT/harness-cursor.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary:
  >
  > - R-K14V2: Cursor and OpenCode launches have no stored resume command and get no Restart with; Muse launches created
  >   before conversation tracking lack one until recreated.
  >
  > Detail:
  >
  > ### R-K14V2: No stored resume command
  >
  > Without a stored resume command these launches do not gain Restart with through the stored-resume-command path.
  >
  > Accepted gap: Muse launches created before conversation tracking keep their missing resume command until recreated
  > (R-SWTV0).

- **Approved / planned new text:**

  > Summary:
  >
  > - R-K14V2: Built-in Cursor and OpenCode agent launches have no stored resume command and get no Restart with; a
  >   saved command launch declaring Cursor may still hold a user-written resume command that stays editable in Clone
  >   and Replace with and is never run (R-HPYP7). Muse launches created before conversation tracking lack a stored
  >   resume command until recreated.
  >
  > Detail:
  >
  > ### R-K14V2: No stored resume command
  >
  > Without a stored resume command these built-in agent launches do not gain Restart with through the
  > stored-resume-command path. A saved command launch declaring Cursor may still retain a user-written resume command
  > under the ordinary command storage rules (R-FZ2CQ, R-2XND9); Clone and Replace with keep it editable, and Farhelm
  > never runs it because Restart and Restart with remain refused for Cursor declarations under R-HPYP7.
  >
  > Accepted gap: Muse launches created before conversation tracking keep their missing resume command until recreated
  > (R-SWTV0).

#### 3. `R-P2C21` in `CONTRACT/launch-agent-options.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary:
  >
  > - R-P2C21: Custom words persist in templates and recent setups, are editable in Clone/Replace with/Restart with,
  >   reused by plain Restart/Replace, and cleared on agent-type change (details in detail).
  >
  > Detail:
  >
  > ### R-P2C21: Where Custom words go
  >
  > Templates and recent setups keep the Custom words; Clone, Replace with and Restart with allow editing them; plain
  > Restart or Replace reuses the stored command. Changing agent type clears Custom and its words, even when the new
  > agent type also offers Custom; a later template setting another permission clears them. Custom never becomes the
  > remembered default permission.
  >
  > Why: the words belong to the previous agent type's command line.

- **Approved / planned new text:**

  > Summary:
  >
  > - R-P2C21: Custom words persist in templates and recent setups, are editable in Clone/Replace with/Restart with
  >   (except retired agents, whose saved Custom words show read-only in the saved-launch summary until switched to an
  >   offered agent), reused by plain Restart/Replace, and cleared on agent-type change (details in detail).
  >
  > Detail:
  >
  > ### R-P2C21: Where Custom words go
  >
  > Templates and recent setups keep the Custom words; Clone, Replace with and Restart with allow editing them for
  > offered agents; plain Restart or Replace reuses the stored command. For retired agents (such as Cursor and old
  > Grok), Clone and Replace with show the saved Custom words read-only in the saved-launch summary and keep the launch
  > refused until the user switches to an offered agent or to Command; switching to an offered agent clears Custom and
  > its words. Changing agent type clears Custom and its words, even when the new agent type also offers Custom; a later
  > template setting another permission clears them. Custom never becomes the remembered default permission.
  >
  > Why: the words belong to the previous agent type's command line, and a retired agent cannot launch with edited
  > flags.

#### 4. `R-8RFZD` in `CONTRACT/launch-agent-options.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary:
  >
  > - R-8RFZD: Replacing a harness clears incompatible choices and a permission equal to the previous harness's default.
  >
  > Detail:
  >
  > ### R-8RFZD: A harness switch clears what does not fit
  >
  > enforced_by:
  > test:crates/gui/farhelm-gui/src/launcher/draft_tests.rs::a_switch_clears_what_the_new_agent_cannot_use_and_says_so,
  > test:crates/gui/farhelm-gui/src/launcher/draft_tests.rs::a_default_yolo_does_not_follow_to_the_next_agent

- **Approved / planned new text:**

  > Summary:
  >
  > - R-8RFZD: Switching agents in a launcher draft clears incompatible choices and a permission equal to the previous
  >   agent's default; the Templates editor keeps explicit saved fields visible until changed or removed, and
  >   `agent template edit` preserves unspecified fields.
  >
  > Detail:
  >
  > ### R-8RFZD: A harness switch clears what does not fit
  >
  > When switching agents in a launcher draft (including when applying a template to a launcher draft, R-05AM3), Farhelm
  > clears choices the new agent cannot use and clears a permission equal to the previous agent's default so a default
  > YOLO mode does not carry over to an agent whose default is Guarded. By contrast, the Templates editor treats each
  > saved row as an explicit field that stays visible until the user changes or removes it (R-BKGDB, R-1V9GY), and
  > `farhelm agent template edit` preserves unspecified fields (R-FVC4K, R-WVMVV).

### Planning spec-compliance findings carried into execution

- CONTRACT/harness-opencode.md:8 (blast radius of PR 01 R-K14V2): update non-rule intro prose 'OpenCode has no stored
  resume command (R-K14V2)' to 'Built-in OpenCode agent launches have no stored resume command (R-K14V2)' so it stays
  aligned with the narrowed R-K14V2.

### Concern checklist answers

- **R-3BX7G (supervisor wire):** no — No wire message, framing, hello negotiation, stream, or stored-launch format
  changes. PR 08 narrows an in-process template-application check (apply_template), not a wire or storage format.
- **R-6D400 (terminal and agent host wire):** no — No terminal host, agent host, emulator, snapshot, checkpoint, or
  replay behavior changes.
- **R-RDJKN (release site and web):** no — No release-site fetch, updater, announcements, what's-new, or feedback
  endpoint behavior changes.
- **R-ZM4W8 (persisted state):** no — No database schema, file format, state-directory layout, stored-data meaning, or
  default changes. Stored Cursor, old Grok, and legacy sessions and templates remain readable without conversion.
- **R-QMPWJ (running sessions):** no — Running and stopped sessions started by older builds stay adoptable and readable
  without change; PR 08 only refuses applying a prompt-only template onto a retired harness in Clone/Replace with, where
  active_prompt() already excluded retired harnesses.
- **R-C5698 (installer and updater layout):** no — No installer, updater, Mac bundle, uninstall, or release-publishing
  behavior changes.
- **Wire/protocol/persisted format, default, or snapshot fixture:** no — No wire message, protocol version, persisted
  row/file format, field meaning/default, or snapshot fixture changes.
- **Restart survival or running sessions after update:** no — Nothing surviving helm, supervisor, or desktop restarts or
  update handoffs changes.
- **Installer/updater layout, Mac bundle, or release site:** no — No installer, updater, Mac bundle, or release-site
  behavior is touched.
- **CLI surface agents are taught or terminal view:** yes — PR 04 and PR 06 refine refusal-message text returned to
  `farhelm agent clone` and `farhelm agent template create/edit` (no commands, subcommands, flags, or structured fields
  change; already routed via crates/farhelm-helm/src/agent_requests.rs).
- **Outbound connection, credential flow, trust decision, or destructive action:** no — No outbound connections,
  credential flows, trust policy changes, or new destructive actions; PR 04 reduces destructive-action confusion and PR
  08 prevents hidden prompts from bypassing R-C4JRZ's escape disclosure.
- **Per-harness or per-provider branch outside AGENTS.md Code rules:** no — All planned code changes use existing
  exhaustive capability methods (is_retired(), replace::unavailable, mode_from_source) with no per-harness branches in
  shared code (R-48XTJ).

### Execution-time spec-compliance review

Run the mandatory fresh-context spec-compliance review (`.agents/spec-compliance-review.md`, sharded when
`scripts/spec-for` warns) on every PR that edits any spec file (CONTRACT, INTERNALS, product part, `SHARED/` contract,
or manifest) before the push that first carries that edit, and on the whole stack from its base on `main@origin` to its
tip before delivery (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11). If execution uncovers a rule
change not listed under `### Must change` above that needs the maintainer (a root product part rule or an approval-gated
rule), do not edit the rule or work around it — **block** via `queue block` with the rule ID, current text, and proposed
text (`plans/.agents/executing.md`, step 10).

## Release note

No release note needed.
