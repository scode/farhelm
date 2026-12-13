# Remove 23 discarded review feedback items from the queue

- Repository: `scode/farhelm` (the checkout the executing session runs in; every repository path below is
  repo-relative).
- Plan slug: `discard-triaged-review-items`
- Dependencies: none.

## The goal

Execute all 23 triaged `discard` review-feedback outcomes listed below as **one single grouped cleanup draft PR**
(`plan/discard-triaged-review-items/01-discard-triaged-review-items`), per the maintainer's explicit 2026-12-13 planning
approval overriding the default one-PR-per-outcome rule in `review_feedback_queue/.agents/execute-outcomes.md`, "Execute
triage outcomes".

That single PR does pure Markdown queue/ledger bookkeeping with zero code, test, spec, or changelog-fragment edits:

- Delete each of the 23 `review_feedback_queue/<file>` files listed below.
- Remove each matching entry from `review_feedback_queue/INDEX.md`.
- Move each matching entry from `TRIAGE_OUTCOMES.md` to the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final
  `Execution:` field recording the commit's jj change ID, bookmark
  `plan/discard-triaged-review-items/01-discard-triaged-review-items`, and (backfilled into the same commit after PR
  creation) the draft PR URL.
- Do not edit existing historical entries in `TRIAGE_OUTCOMES_ARCHIVE.md` (`AGENTS.md`, "Frozen material").

Covered `TRIAGE_OUTCOMES.md` entries (23 items):

1. `## trailing-antigravity-initial-prompt-after-custom-double-dash.md`
   (`review_feedback_queue/trailing-antigravity-initial-prompt-after-custom-double-dash.md`)
2. `## trailing-agent-clone-log-comment-cites-removed-note.md`
   (`review_feedback_queue/trailing-agent-clone-log-comment-cites-removed-note.md`)
3. `## trailing-records-sync-kill-hides-recreated-log.md`
   (`review_feedback_queue/trailing-records-sync-kill-hides-recreated-log.md`)
4. `## trailing-two-tensorlake-keys-close-save-replaces.md`
   (`review_feedback_queue/trailing-two-tensorlake-keys-close-save-replaces.md`)
5. `## trailing-second-close-inherits-first-refusal.md`
   (`review_feedback_queue/trailing-second-close-inherits-first-refusal.md`)
6. `## trailing-experimental-template-layout.md` (`review_feedback_queue/trailing-experimental-template-layout.md`)
7. `## trailing-claude-wait-prefix.md` (`review_feedback_queue/trailing-claude-wait-prefix.md`)
8. `## trailing-cursor-clone-template-approvals.md`
   (`review_feedback_queue/trailing-cursor-clone-template-approvals.md`)
9. `## trailing-cursor-adoption-tests.md` (`review_feedback_queue/trailing-cursor-adoption-tests.md`)
10. `## trailing-clear-stale-viewer.md` (`review_feedback_queue/trailing-clear-stale-viewer.md`)
11. `## trailing-clear-settings-display.md` (`review_feedback_queue/trailing-clear-settings-display.md`)
12. `## trailing-clear-setting-assumption.md` (`review_feedback_queue/trailing-clear-setting-assumption.md`)
13. `## trailing-clear-overlong-line.md` (`review_feedback_queue/trailing-clear-overlong-line.md`)
14. `## trailing-cancelled-command-status.md` (`review_feedback_queue/trailing-cancelled-command-status.md`)
15. `## trailing-legacy-mid-turn-wait.md` (`review_feedback_queue/trailing-legacy-mid-turn-wait.md`)
16. `## trailing-slash-setting-identity.md` (`review_feedback_queue/trailing-slash-setting-identity.md`)
17. `## trailing-slash-unseen-file.md` (`review_feedback_queue/trailing-slash-unseen-file.md`)
18. `## trailing-clear-checkpoint-incomplete.md` (`review_feedback_queue/trailing-clear-checkpoint-incomplete.md`)
19. `## trailing-clear-setting-list.md` (`review_feedback_queue/trailing-clear-setting-list.md`)
20. `## trailing-gap-final-message.md` (`review_feedback_queue/trailing-gap-final-message.md`)
21. `## trailing-replay-marker-comment.md` (`review_feedback_queue/trailing-replay-marker-comment.md`)
22. `## trailing-clear-mode-comment.md` (`review_feedback_queue/trailing-clear-mode-comment.md`)
23. `## trailing-slash-caret-scroll.md` (`review_feedback_queue/trailing-slash-caret-scroll.md`)

## Decisions already made

### Global planning decisions (maintainer submission, 2026-12-13)

- **Execution mode:** Explicit No-workhorse mode (no `scode-galaxy-brain` or `scode-model-routing`).
- **Per-PR review gate:** Single fresh-context Opus 5.5 agent at high effort with the general review charter (no swarm).
- **Single grouped discard PR:** Maintainer explicitly approved collapsing all 23 discarded items into 1 grouped
  bookkeeping PR instead of 23 separate PRs.

### Settled triage outcomes (verbatim from `TRIAGE_OUTCOMES.md`)

The entries below preserve the maintainer's triage decisions and completion criteria verbatim so the executor and
independent reviewers can check every implementation choice against the original record.

#### Item 01: `trailing-antigravity-initial-prompt-after-custom-double-dash.md`

- Outcome: `discard`.
- Assessment: Confirmed in source on main (04a8d5a6) for argv placement and absence of refusal; agy's runtime handling
  of `--prompt-interactive=` after `--` is inferred from CLI convention and Farhelm's own custom_positional_tail_len
  premise rather than executed here. In crates/farhelm-helm/src/launches.rs:624-649 and 976-984, compile inserts
  workspace_trust_arguments and resume_arguments before custom_positional_tail_len for LaunchHarness::Antigravity (TUI),
  leaving FARHELM_ARGS_PLACEHOLDER at the end. In crates/farhelm-supervisor/src/service/core.rs:15391-15397, the
  supervisor appends harness.initial_prompt_arguments(text) after placeholder expansion;
  crates/farhelm-proto/src/launch.rs:392 returns vec![format!("--prompt-interactive={prompt}")] for
  LaunchHarness::Antigravity. Nothing refuses the combination in SessionLaunch::validate_initial_prompt
  (crates/farhelm-proto/src/session_launch.rs:290-310). Note: Antigravity (ACP) is unaffected because it does not
  support Custom permission flags and sends its initial prompt over the protocol (R-X38P6, R-JE2Q9). Spec tension:
  CONTRACT/harness-antigravity.md R-Q3RE3 promises "Antigravity (TUI) initial prompts work for both fresh and named
  starts", while R-DN4FH says "the supervisor appends one attached `--prompt-interactive=<prompt>` argument". Not
  covered by FILTER.md "Rare edge cases in harnesses without first-class support" because losing/misdelivering the
  user's initial prompt is outside that filter's enumerated consequence list (and FILTER.md requires not matching when
  unclear).
- Decision: Accepted Q3 per-item recommendation (`discard`, not worth engineering time at this time; Passing both a bare
  double-dash inside Custom permission flags and a separate initial prompt on Antigravity (TUI) is a very narrow edge
  case on a non-first-class harness (and Antigravity (ACP) does not have this problem). Unless you expect users to rely
  on that combination, discarding saves cross-layer plumbing.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

#### Item 02: `trailing-agent-clone-log-comment-cites-removed-note.md`

- Outcome: `discard`.
- Assessment: Confirmed on 04a8d5a6. At crates/farhelm-helm/src/agent_requests.rs:4301-4308, the clone audit info! call
  still says ``// See \``create_for_agent\`'s own note on why both logged values are safe.``and logs``asking =
  asking_session``and``source =
  request.source_session_id.as_str()``directly, while commit 443eac14b0 (#5032, closing archived outcome``helm-agent-create-dispatch-logs-asking-session-unescaped.md``) removed that note from ``dispatch_agent_create``(now lines 3240-3247) and changed it to``escape_for_log(asking_session).as_str()``. All 8 other audit info! sites in ``agent_requests.rs`` (``:1579``, ``:2560``, ``:3242``, ``:3564``, ``:3636``, ``:3799``, ``:3885``, ``:4865``) use ``escape_for_log``. Both binaries (``crates/farhelm/src/main.rs:3002-3011``, ``crates/farhelm-desktop/src/lib.rs:479-487``) configure ``tracing_subscriber``0.3.23's default fmt formatter, whose``DefaultVisitor::record_str`` (``tracing-subscriber-0.3.23/src/fmt/format/mod.rs:1264-1274,
  1332-1338``) formats non-``message`` ``&str``fields via``Debug`` (``char::escape_debug``), escaping controls and Unicode format/separator characters. ``INTERNALS.md``R-RJVZX explicitly accepts safe escaping by the configured formatter and says not to add duplicate escaping where the logger already provides it. (Note: runtime equivalence between``char::escape_debug``and every entry in``farhelm_proto::text::is_presentation_unsafe``, such as ``Lo`
  Hangul fillers, was not checked by running code.)
- Decision: Accepted Q5 per-item recommendation (`discard`, not worth engineering time at this time; This has zero
  user-visible effect and no security risk. Fixing just the comment leaves the create-versus-clone style mismatch
  behind, while making all call sites consistent pulls in opposite directions between matching the local escaping helper
  and following the logging rule's preference against duplicate escaping. Dropping it avoids churn for a minor internal
  comment issue; if you prefer to stop future reviewers from tripping on the broken reference, a tiny comment-only or
  consistency fix is also straightforward.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

#### Item 03: `trailing-records-sync-kill-hides-recreated-log.md`

- Outcome: `discard`.
- Assessment: Verified on main (04a8d5a68) via source inspection. In xtask/src/records/clone.rs:271-281,
  `SlotClone::sync` collects `own` paths absent in the new remote tree but present in the working tree (a file the
  slot's own accepted-but-reported-failed push deleted and the agent then re-created), calls `hold` (clone.rs:315-344)
  to rename them to `.git/records-hold-<pid>/<i>`, runs `merge` (`read-tree -m -u` + `update-ref`, clone.rs:290-311),
  and then calls `release` (clone.rs:347-376) to move them back. Grep confirms `HOLD_DIR` ("records-hold") appears only
  at clone.rs:94 and clone.rs:323 (plus test assertion at xtask/tests/records.rs:1624); `SlotClone::open`
  (clone.rs:120-154) and `sync` never check for leftover `records-hold-*` directories. If killed between `hold` and
  `release`: `stage_remote_entry` (clone.rs:273, 742) already ran `update-index --force-remove`, so before `merge` the
  next run's `matches(new, path)` sees absent locally and remotely (treats as synced), and after `merge` `HEAD == new`
  so the path is not even changed. The file remains silently under `.git/records-hold-<pid>/<i>` (and PID reuse in the
  same rare scenario could rename over `<i>`). The clone.rs:47-55 doc claims interrupted operations heal via rule 2
  without covering this window. Checked specs: xtask/CONTRACT.md and xtask/INTERNALS.md have no rules yet; INTERNALS.md
  R-7NVTN ("No start-up sweeps") explicitly does not apply to maintainer tooling.
- Decision: Accepted Q6 per-item recommendation (`discard`, not worth engineering time at this time; Triggering this
  requires an accepted-but-reported-failed push that deleted a file, re-creating that exact file, and a hard kill inside
  a few-millisecond window in internal tooling — likely not worth extra crash-recovery code, though a small fix is
  straightforward if you want the clone's recovery story to be airtight.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

#### Item 04: `trailing-two-tensorlake-keys-close-save-replaces.md`

- Outcome: `discard`.
- Assessment: Confirmed on current main (04a8d5a6). `crates/gui/farhelm-gui/src/settings/tensorlake_tests.rs:297-353`
  (`closing_while_a_key_save_is_out_waits_and_asks_about_the_other_draft`) explicitly pins this exact flow: typing
  `fictional-first-key` on Tensorlake and `fictional-second-key` on Credentials, clicking Save on Tensorlake, and
  clicking Close while the save is in flight makes Close wait for the first save (`CONTRACT/settings-and-preferences.md`
  R-NR1D5); when it returns 200 and clears the Tensorlake field, only the Credentials draft remains unsaved, so the
  close question opens (R-NS0X3) showing `"Unsaved: Tensorlake API key in Credentials"` without
  `"You entered two different Tensorlake keys."` and with Save as the primary choice. This satisfies the letter of
  R-NR1D5, R-NS0X3, and R-MBG7X ("Two different unsaved Tensorlake keys leave Settings open on Credentials with a
  message to save the desired key first"), because only one draft is unsaved once the first save settles, and the test
  docstring explains the rationale ("the question then names only the other draft, which the person sees and answers
  afresh; nothing replaces the saved key without that answer"). However, no spec rule explicitly accepts or forbids this
  close-after-pending-save sequence, so it is a product judgment call rather than `covered_spec`. Not covered by
  `BUGS.md`, `review_feedback_queue/FILTER.md`, `TODO.md` Planned, or `plans/queue/`.
- Decision: Accepted Q3 per-item recommendation (`discard`, not worth engineering time at this time; This requires a
  very unusual sequence (typing two different Tensorlake keys on two pages, saving one, and clicking Close before it
  settles), and the resulting prompt explicitly names the remaining unsaved Tensorlake key before asking the user to
  click Save or Discard. Keeping the behavior simple avoids extra cross-wait state for an unlikely edge case.) on the
  2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

#### Item 05: `trailing-second-close-inherits-first-refusal.md`

- Outcome: `discard`.
- Assessment: Confirmed from source at 04a8d5a6. wait_to_close (crates/gui/farhelm-gui/src/settings/editing.rs:998-1012)
  retains an existing PendingClose on a repeated Close/Escape and only replaces pending.mark = mark, keeping the earlier
  pending.refused and pending.delivery_generation. If two operations were in flight, op 1 failed (recorded via
  PendingClose::refuse in close_settled at :1064 or close_settled_later at settings.rs:1309) while op 2 remained in
  flight, the user interacted and pressed Close again, then once op 2 finishes close_settled (:1075-1088) sees
  has_moved_on(&pending.mark) == false and jumps to op 1's refused page (or Credentials overview) instead of asking to
  close or closing. Important fix caveat verified in source: because pressing Close/Escape itself increments the input
  generation before Mark::take(cx) at editing.rs:999, checking has_moved_on(&old_mark) inside wait_to_close is ALREADY
  true on a plain double-Escape with no other input in between—so the reviewer's suggested fix would silently drop an
  unshown refusal from op 1 if the user pressed Escape twice while waiting! Fixing cleanly without breaking
  double-Escape requires tracking non-close input separately. Relevant rules: R-NR1D5
  (CONTRACT/settings-and-preferences.md:344-352), R-4EZSC and R-FCTN5 (settings/INTERNALS.md).
- Decision: Accepted Q3 per-item recommendation (`discard`, not worth engineering time at this time; The overlap
  requires two slow Settings operations running together while you react to one and close again before the other ends,
  the current behavior fails safe by never hiding a failure, and fixing it without breaking double-Escape adds extra
  input-tracking state for a minor one-extra-click annoyance.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

#### Item 06: `trailing-experimental-template-layout.md`

- Outcome: `discard`.
- Assessment: Confirmed as a spec-vs-code layout discrepancy on main 04a8d5a6; runtime performance impact is unmeasured.
  templates::rows (crates/gui/farhelm-gui/src/templates/rows.rs:118-142) returns all matching templates with no upper
  bound, as CONTRACT/launcher-composer.md R-7Y3X4 requires ("all templates"). Both wide typed search rows
  (launcher/view/search/start.rs:711-735) and start-column template rows (start.rs:775-789) pass text_width = None to
  components::command_row_content (components/command_surface.rs:97-106), selecting text.flex_1(), and the new
  experimental badge wrappers (start.rs:711-720, launcher/view/search.rs:1224-1241) also leave text flex-sized. This
  conflicts with components/CONTRACT.md:366-372 R-MH2DV ("A long list supplies a computed text width" to avoid shaping
  every label during layout probes) and crates/gui/farhelm-gui/INTERNALS.md:309-315 R-44AXK ("Repeated items with text
  get a computed width and flex_none(), not flex_1, wherever they are"). However, components/command_surface.rs:94-95
  deliberately treats launcher lists as "short lists", the outer flex behavior predated the experimental badge change,
  and no latency or frame-time regression was measured.
- Decision: Accepted Q3 per-item recommendation (`discard`, not worth engineering time at this time; Most users have far
  fewer launch templates than sessions, no slowdown has been measured, and maintaining manual pixel-width arithmetic
  across optional badges, icons, and shortcut chips adds fragility for an unproven benefit.) on the 2026-12-12 triage
  page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

#### Item 07: `trailing-claude-wait-prefix.md`

- Outcome: `discard`.
- Assessment: Confirmed as a source-level discrepancy between `is_claude_working_line`
  (`crates/farhelm-supervisor/src/agent_kind/screen_reader.rs:937-967`) and `R-SGKRV`
  (`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md:380-393`) on main (04a8d5a6). Lines 946-961 intercept any line
  starting with `<glyph> Waiting for ` and return `false` unless it sits directly above the input box
  (`rows_below == 0`) and matches `Waiting for <digits> background <word> to finish`, preventing a hypothetical timed
  spinner whose verb begins with `"Waiting for "` from reaching the timed-spinner check at lines 962-966. `R-SGKRV`
  specifies no reserved prefix on timed spinners. However, no live Claude Code screen or captured fixture is known to
  emit a timed spinner starting with `"Waiting for "`, and `R-X67KB` (`CONTRACT/agent-integration.md:199-203`) scopes
  definite gaps to screens Claude draws in ordinary use.
- Decision: Accepted Q3 per-item recommendation (`discard`, not worth engineering time at this time; No observed Claude
  Code screen triggers this path, so discarding avoids spending a PR cycle on a theoretical mismatch—though the code
  fallthrough fix is also tiny if you want the code and rule to match literally.) on the 2026-12-12 triage page
  (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

#### Item 08: `trailing-cursor-clone-template-approvals.md`

- Outcome: `discard`.
- Assessment: Confirmed on main (04a8d5a6). LaunchHarness::Cursor.offers_permission(LaunchPermission::Custom) is true
  (crates/farhelm-proto/src/launch.rs:854-857), so LauncherDraft::restore_selection
  (crates/gui/farhelm-gui/src/launcher/draft.rs:668-697) restores explicit Custom permissions and permission_flags on
  Clone. In crates/gui/farhelm-gui/src/templates/save.rs:79-88, Candidate::from_draft populates fields.permissions and
  fields.permission_flags, then strips both for any field where !field.offered(&fields) over [Field::Permissions,
  Field::Prompt]. Field::offered (crates/gui/farhelm-gui/src/templates/fields.rs:200-226) returns false whenever
  fields.agent.is_some_and(LaunchHarness::is_retired) (affecting Cursor and retired Grok (old)), and Field::remove
  (:174-177) clears both permissions and permission_flags before the Save as template checklist is built. Meanwhile,
  model, effort, and wrapper_prefix are not stripped there, and an agent-less template with Custom + valid flags is
  accepted by helm/proto validation (crates/farhelm-proto/src/launcher.rs:656-659,1153-1164). Relevant rules:
  CONTRACT/templates.md R-MRGZF, R-VB8K5, R-RP52A; CONTRACT/harness-cursor.md R-WQSFF; CONTRACT/launch-agent-options.md
  R-P2C21 (Custom flags belong to the previous agent's CLI); crates/gui/farhelm-gui/src/templates/INTERNALS.md R-GESSP.
  Not covered by plans/queue/visible-control-actions.md or FILTER.md.
- Decision: Accepted Q4 per-item recommendation (`discard`, not worth engineering time at this time; Custom permission
  flags belong to Cursor's command-line syntax and usually cannot be reused verbatim on another agent, the omission is
  visible in the checklist before saving, and this only affects cloning pre-retirement sessions into agent-less
  templates.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

#### Item 09: `trailing-cursor-adoption-tests.md`

- Outcome: `discard`.
- Assessment: Confirmed on main (04a8d5a6); both sub-items (2 of 2) remain unaddressed in
  crates/farhelm/tests/e2e/agent_listing_real_stack.rs and crates/farhelm/tests/e2e/structured_launches.rs. Sub-item 1
  (drift/d2): launch_saved_cursor (structured_launches.rs:860-868) seeds a Cursor agent launch without
  selection.permissions and omit_saved_permission (agent_listing_real_stack.rs:624-638) deletes the null key on disk,
  whereas pre-retirement helms compiled Cursor launches with explicit permissions: "yolo" and schema migration 39
  (R-78B0E) also wrote explicit "yolo"; real-stack adoption/relay never tests a persisted Cursor agent row carrying
  explicit permissions: "yolo" (isolated store.rs and fake-supervisor agent_requests.rs tests do cover it). Sub-item 2
  (drift/d7): in retired_cursor_sessions_survive_adoption_without_permitting_new_launches
  (agent_listing_real_stack.rs:682-896), after supervisor restart the test verifies Idle status and fresh screen_yolo
  sampling (proving post-restart sampling per R-30RW7, not interactive attach) and live.status.is_live() for the adopted
  Cursor command, then runs observed_argv_in_state only on the adopted Cursor agent (:869) and the replacement (:891),
  never attaching to the adopted Cursor command for a post-adoption live terminal exchange (its only
  assert_live_exchange is pre-restart at :606). Neither sub-item establishes a product bug.
- Decision: Accepted Q7 per-item recommendation (`discard`, not worth engineering time at this time; Cursor is retired,
  no product failure is indicated, unit tests already cover explicit-YOLO persistence, and the existing end-to-end test
  already exercises live adoption and terminal attachment on the same shared terminal machinery.) on the 2026-12-12
  triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

#### Item 10: `trailing-clear-stale-viewer.md`

- Outcome: `discard`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection. In
  crates/farhelm-supervisor/src/direct_agent/runtime.rs:1895-1906, sync_viewers replaces state.viewers with a new
  broadcast::channel on transcript replacement or nonempty discard, which causes DirectSender::stream
  (service/direct_stream.rs:149-155) to observe RecvError::Closed asynchronously after draining buffered events and
  after any park_while_paused wait (direct_stream.rs:180). Until DirectSender finishes and report_forwarder_end removes
  the attachment, route_input (direct_stream.rs:260-296) still delivers viewer inputs through DirectInput::send ->
  DirectAgentHandle::input (runtime.rs:1791-1805), which checks only Link::Connected and not the viewer broadcast
  generation. Thus a viewer still viewing the pre-clear transcript can send SetConfigOption, SetMode, or a second
  NewConversation that executes against the new conversation once ready. R-ZE9PQ (direct_agent/CONTRACT.md:582-588)
  requires detaching the viewer on replacement but does not specify synchronous input revocation; R-HCKBW covers
  takeover ownership only; R-QHC43 intentionally routes later prompts to whichever conversation the clear leaves, so a
  blanket rejection of all inputs on stale generation could break post-clear prompts (and refused prompts stick as
  sending... under R-A70GF until reattach). Not covered by plans/queue/clear-and-restart.md, BUGS.md, or FILTER.md.
  Runtime execution not run.
- Decision: Accepted Q2 per-item recommendation (`discard`, not worth engineering time at this time; In the single-UI
  desktop app this window is tiny (unless output is paused) and the worst effect is a redundant clear or a setting
  change you can switch back, whereas selectively gating inputs by attachment generation adds edge cases around prompts
  sent right after /clear.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

#### Item 11: `trailing-clear-settings-display.md`

- Outcome: `discard`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection. In
  crates/farhelm-supervisor/src/direct_agent/acp.rs:1387-1435 (new_conversation_opened), when the agent's session/new
  reply omits configOptions (result.config_options is None), self.state.meta.config_options retains the previous
  conversation's full option list including every option.current (even for ConfigCategory::Other options that clear
  never carries), and emits SessionMetaUpdated immediately (acp.rs:1413-1415). It schedules StartupStep::Carry {
  unknown: true }, but if session/set_config_option is refused (acp.rs:1867-1875) or cut short by an output gap
  (acp.rs:1495-1506), AcpDriver only emits a warning notice and leaves self.state.meta.config_options unchanged. Both
  the desktop status line (view.rs:3269-3270,3333-3346), the slash menu's "current" marker (slash.rs:299), and any
  subsequent /clear carry snapshot (acp.rs:1387-1396) then continue to show and treat the rejected/unconfirmed old
  values as current. Note architectural constraint: farhelm_proto::direct_agent::ConfigOption.current is a non-optional
  String (crates/farhelm-proto/src/direct_agent.rs:439-447), and AcpState's checkpoint format is frozen under
  R-AE47K/R-FTVTY, so keeping picker options available while marking current unknown requires either a stream/checkpoint
  change or dropping unconfirmed options from meta (which would hide /model and /effort choices until the agent sends
  config_option_update). R-A6JEC permits sending old choices when no new list is reported, but does not explicitly
  accept showing rejected settings as current. Not covered by queued plans, BUGS.md, or FILTER.md. Runtime execution not
  run.
- Decision: Accepted Q2 per-item recommendation (`discard`, not worth engineering time at this time; The transcript
  already warns when the setting is refused or interrupted by a gap, the trigger requires an agent omitting its option
  list on /clear plus a refusal or gap, and keeping the picker usable while hiding only the current value would require
  stream and checkpoint format changes out of proportion to the cosmetic impact.) on the 2026-12-12 triage page
  (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

#### Item 12: `trailing-clear-setting-assumption.md`

- Outcome: `discard`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection. In
  crates/farhelm-supervisor/src/direct_agent/acp.rs:2774-2808 (config_options), when an ACP config option includes
  choices but omits currentValue (or sets it to null), lines 2787-2789 silently substitute choices.first().id as
  option.current. On /clear, new_conversation_opened (acp.rs:1387-1396) reads that synthesized option.current as the
  value to carry, and carried_choice (acp.rs:2857-2875) compares option.current == value on the new conversation. Thus,
  with incomplete agent metadata lacking currentValue, /clear can either actively switch the new conversation to the
  first listed choice (which the old conversation never reported) or falsely conclude the new conversation already uses
  the carried choice and skip setting it. R-A6JEC (direct_agent/CONTRACT.md:429-430) states "A carried value is the
  choice ID the old conversation reported". Caveat: ACP specifies currentValue on config options, and no shipped agent
  is known to omit it. Not covered by queued plans, BUGS.md, or FILTER.md (Farhelm's own parser explicitly implements
  the fallback arm, so the code path is in shipped code, though vendor occurrence is unverified). Runtime execution not
  run.
- Decision: Accepted Q2 per-item recommendation (`discard`, not worth engineering time at this time; No shipped agent is
  known to omit the active value on its configuration options, and representing an unknown active value while keeping
  the option pickable would require wire/checkpoint changes (though simply ignoring options without an active value is a
  tiny fix if you prefer strict parsing).) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

#### Item 13: `trailing-clear-overlong-line.md`

- Outcome: `discard`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection. In
  crates/farhelm-supervisor/src/direct_agent/runtime.rs:186-269, Lines uses a single boolean skipping for both output
  gaps (Core::on_gap sets stdout.skipping = true at :629) and overlong lines (Lines::feed sets skipping = true and
  increments overlong at :256-259). Because Core::on_output passes whole_json = true for stdout (:557), after hitting
  MAX_PARTIAL (4 MiB) across 64 KiB Output chunks and emitting "ignored a message from the agent longer than 4 MiB"
  (:558-566), Lines::feed still accumulates the remaining suffix into self.partial (:263-264) and, upon newline
  (:230-241), accepts and dispatches it if is_whole_json_object(&line) is true (e.g., >4 MiB of leading whitespace
  before a valid JSON-RPC object, or a non-JSON overlong line ending in a JSON object—refuting the comment at :198-201
  that no proper suffix can be a JSON object). R-2G0T3 (direct_agent/CONTRACT.md:375-377) mandates salvaging a whole
  first line after an output gap, not after an overlong line. Architectural constraint: RuntimeV1Out/RuntimeV1In in
  checkpoint.rs:136,161 is frozen under R-AE47K and stores only a single stdout_skipping: bool, so preserving the
  gap-vs-overlong distinction across a checkpoint/reconnect would require checkpoint format 3 (with new golden
  fixtures), whereas fixing it in-memory only is tiny but falls back across checkpoints. Same agent already owns stdout,
  so no new trust boundary. Not covered by queued plans, BUGS.md, or FILTER.md. Runtime execution not run.
- Decision: Accepted Q2 per-item recommendation (`discard`, not worth engineering time at this time; No real agent is
  expected to send multi-megabyte messages whose trailing chunk parses as JSON, no trust boundary is crossed, and
  preserving the distinction across restarts would require bumping the permanent checkpoint format. (If you want the
  live code clean without touching checkpoints, an in-memory-only fix is tiny.)) on the 2026-12-12 triage page
  (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

#### Item 14: `trailing-cancelled-command-status.md`

- Outcome: `discard`.
- Assessment: Confirmed in crates/farhelm-supervisor/src/direct_agent/acp.rs:153,1654-1662,2131-2138 and
  crates/gui/farhelm-gui/src/direct_agent/transcript.rs:412-449,539-550 on main (04a8d5a6). MAX_OPEN_TOOLS is 256.
  Superseded mid-turn prompts carry open_tools across turns (R-S4ME6). On the 257th simultaneous uncompleted tool call,
  start_tool silently pops the oldest ID from open_tools. If the turn is later cancelled (or agent exits) without
  explicit agent tool_call_update finished events for that evicted call, end_turn emits synthetic
  ToolCallFinished(Cancelled) only for the remaining <=256 calls, leaving the evicted row shown as running in the
  retained transcript (bounded to 8,192 items / 2 MiB by R-9AFFA) across reconnects until trimmed or cleared. Not
  covered by permission-request-integrity.md PR 01 (carried-tool-identity disambiguates reused IDs, not the 256 cap) or
  FILTER.md (wrong state persists across reconnects).
- Decision: Accepted Q2 per-item recommendation (`discard`, not worth engineering time at this time; Reaching 257
  simultaneously unfinished tool calls while the agent also omits explicit completion updates on cancel is
  extraordinarily unlikely in real sessions, so it is not worth code complexity or spec churn.) on the 2026-12-12 triage
  page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

#### Item 15: `trailing-legacy-mid-turn-wait.md`

- Outcome: `discard`.
- Assessment: Confirmed in crates/farhelm-supervisor/src/direct_agent/acp.rs:905-910,1397-1415,
  crates/farhelm-supervisor/src/direct_agent/CONTRACT.md R-S4ME6:664-667, CONTRACT/harness-antigravity.md
  R-7SXR6:67-68,227-231, website/src/content/docs/docs/agents/antigravity.md:147-151, and
  website/src/content/docs/docs/using/work-in-a-session.mdx:234-239 on main (04a8d5a6). mid_turn_prompts is populated
  only in AcpDriver::opened() and preserved across /clear. Thus checkpoints saved after opening before the flag existed
  keep mid_turn_prompts=false until Restart (deliberately tested by
  a_session_restored_from_before_the_flag_keeps_queueing), whereas checkpoints still before opening set it to true on
  the opening reply. R-S4ME6 deliberately states the compatibility behavior but phrases it broadly as any pre-flag
  checkpoint, and R-7SXR6 plus user docs omit the pre-flag upgrade caveat. Does not fully match FILTER.md's
  upgrade+rare-condition filter because an already-open session hitting a background command needs no rare race/crash.
- Decision: Accepted Q5 per-item recommendation (`discard`, not worth engineering time at this time; Antigravity (ACP)
  is experimental, the compatibility behavior is already intentional and tested, and adding a temporary upgrade-boundary
  caveat to user-facing docs adds clutter for minimal lasting value.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

#### Item 16: `trailing-slash-setting-identity.md`

- Outcome: `discard`.
- Assessment: Bundled file with 6 sub-items; all 6 of 6 are confirmed on main (04a8d5a6) by source inspection (0 already
  fixed, 0 covered by plans/specs/bugs/filters); none observed from a real agent at runtime. (1) slash/l5: slash.rs:755
  row_id() formats Choice rows as "{MENU_ID}-choice-{id}", omitting option_id; if config_option_update
  (acp.rs:2074-2080, 2774-2807) replaces the category's first option with another option_id sharing the same choice id,
  view.rs:1949-1953 treats it as the same highlighted row and Enter sends the new option_id (slash.rs:445-448,
  acp.rs:2351-2365), contradicting R-51AQN ("the agent changing its rows never moves it to another") and R-SAMRN. (2)
  slash/l15: acp.rs:2822-2832 and transcript.rs:85-90 (wire_id) accept choice IDs with outer spaces; slash.rs:465
  completes verbatim, Escape drops highlighted (slash.rs:643-649), and closed-menu typed() (slash.rs:484-489, 502) trims
  whitespace before exact_choice(), so a padded choice ID can resolve to a different unpadded choice ID. (3) slash/l21:
  after Tab completes a choice (view.rs:2133-2136), if the agent withdraws that ID and another choice has that old ID as
  its display name or case-folded ID, view.rs:1949-1953 yields highlighted=None and submit() (view.rs:1508-1538, where
  the stale-pick guard only protects /clear) falls through to slash::typed() -> exact_choice() (slash.rs:343-373),
  selecting the substitute choice; note R-51AQN explicitly states the typed fallback on withdrawal while also saying
  "the choice Tab completed is the one sent" (and R-QH32R in scrolling context). (4) slash/l43: shares root cause with
  (1) — because row_id() omits option_id, a mouse press held across a config_option_update replacing option_id while
  keeping choice id reuses the same GPUI ElementId (option_row.rs:180) and invokes the new option's click closure on
  release. (5) slash/l61: acp.rs:2810-2833 flattens grouped choices without deduplicating choice.id; slash.rs:279-301
  deduplicates by first matching choice.id before default_highlight() (slash.rs:311-331) computes exact_rank(), so an
  exact match on a second alias label for an ID is dropped in the open menu (falling back to an active substring match),
  whereas closed-menu exact_choice() (slash.rs:364-373) scans all entries and selects the exact alias, contradicting
  R-51AQN's equal-precedence rule. (6) slash/l66: DirectAgentInput::SetConfigOption
  (crates/farhelm-proto/src/direct_agent.rs:712) carries only { option_id, value } with no category; acp.rs:2351-2365
  accepts any matching (option_id, value) regardless of ConfigCategory, so an in-transit config_option_update
  re-categorizing that pair to ConfigCategory::Other lets the supervisor forward a setting change the slash menu cannot
  undo; fixing (6) requires a wire/protocol change (R-BHMV9, R-62WE3, R-DRQ71).
- Decision: Accepted Q2 per-item recommendation (`discard`, not worth engineering time at this time; Every one of the
  six sub-items depends on contrived agent-supplied metadata (reusing value IDs across different settings, padding
  choice IDs with outer spaces, duplicating choice IDs under alias labels, or changing a setting's category in transit
  while keeping both IDs identical) that no real agent has been seen to emit, and the sixth requires a protocol change;
  discarding avoids disproportionate complexity, with fixing only the tiny desktop identity/ranking bugs as a light
  alternative.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

#### Item 17: `trailing-slash-unseen-file.md`

- Outcome: `discard`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection; no runtime execution. In
  crates/gui/farhelm-gui/src/direct_agent/view.rs:2152-2165, uploaded() appends a completed upload to self.chips
  immediately and notifies the view. A slash row click (slash.rs:823-826) captures only the Entry and calls
  run_slash_entry() -> send_prompt() (view.rs:1991-2004, 1548-1596), which reads live self.chips (view.rs:1555) and
  attaches every completed chip to the outgoing DirectAgentInput::SendPrompt — the same behavior ordinary Enter already
  has. If an upload finishes in the single-frame window before the click is processed and before the frame showing the
  chip is presented, that file rides the clicked agent command. Tension between R-DT3YT/R-2TZ5M
  (crates/gui/farhelm-gui/src/prompt/CONTRACT.md:154-180) and R-5NHH8/R-XRNS6
  (CONTRACT/helm-connection.md:83-90,321-341) + R-1S9PD (direct_agent/INTERNALS.md:395-396: "Submission takes the
  remaining chips' raw host paths as attachments and clears the chips, leaving outstanding uploads for the next draft").
  Not covered by any plan or FILTER.md (an already-sent prompt with attachment is not trivially self-correcting).
- Decision: Accepted Q2 per-item recommendation (`discard`, not worth engineering time at this time; The user already
  initiated the upload for this exact session, ordinary Enter already behaves the same way, and gating attachments on
  frame presentation would add extra state tracking for a rare sub-frame race with minimal user impact.) on the
  2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

#### Item 18: `trailing-clear-checkpoint-incomplete.md`

- Outcome: `discard`.
- Assessment: Confirmed in source on main (04a8d5a6) for 2/2 sub-items; neither has an established route in shipped
  writers. 1. clear/l24: crates/farhelm-supervisor/src/direct_agent/checkpoint.rs:311-318,344-425 and
  crates/farhelm-supervisor/src/direct_agent/acp.rs:621-715 (AcpDriver::restore) check list bounds, queued-prompt
  validation, and pending-permission validation, but do not check cross-field phase invariants. A format-2 blob with
  Phase::Clearing and empty requests/startup is accepted; phase() returns DriverPhase::Ready (acp.rs:2496),
  takes_prompt_now() returns false (acp.rs:1634) so prompts queue forever, new_conversation_refusal() rejects another
  clear as already in progress (acp.rs:1230), and on_response ignores replies (acp.rs:1708-1714). 2. clear/l34:
  AcpDriver::restore does not reject StartupStep::Prompt when state.phase == Phase::Clearing (normal clear only pushes
  SetMode and Carry at acp.rs:1417-1434). If a crafted format-2 blob has Phase::Clearing with a pending step followed by
  StartupStep::Prompt, next_startup_step (acp.rs:1080-1088) sets Phase::Ready and dispatches that prompt directly,
  bypassing the end-of-clear Guarded check at acp.rs:1061-1070. No ordinary Farhelm writer emits either state, and
  checkpoints live only in memory inside agent-host under the same Unix user account (CONTRACT/global.md R-0T985).
  R-HADPJ (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:304-310) treats restored blobs as untrusted (citing
  R-N3SAM, R-VTYRT, R-4QTDA), requiring malformed/hostile blobs to be refused without a panic, unbounded memory, or
  unbounded work; neither sub-item causes a panic or unbounded work, and R-HADPJ does not explicitly mandate cross-field
  state-machine invariant checks. Not covered_plan (plans/queue/clear-and-restart.md addresses live clear
  recovery/restart, not forged checkpoint invariants). Borderline under FILTER.md 'Harm whose route is not established
  in shipped code' because R-HADPJ explicitly defines untrusted checkpoint blobs as a defensive boundary, so per
  FILTER.md ('When it is unclear whether a finding matches, it does not match') it stays needs_decision.
- Decision: Accepted Q2 per-item recommendation (`discard`, not worth engineering time at this time; No normal Farhelm
  code path can produce either inconsistent checkpoint, checkpoints live only in memory within the user's own Unix
  account, and the restore path already prevents panics or unbounded work; spending a PR on synthetic cross-field
  invariant checks is low value unless you want strict defensive validation for hand-crafted checkpoints.) on the
  2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

#### Item 19: `trailing-clear-setting-list.md`

- Outcome: `discard`.
- Assessment: Confirmed in source on main (04a8d5a6) for 2/2 sub-items; vendor occurrence unverified for both. 1.
  clear/l25: crates/farhelm-supervisor/src/direct_agent/transcript.rs:55 defines `MAX_KEPT_LIST = 64`. `config_options`
  and `collect_choices` in crates/farhelm-supervisor/src/direct_agent/acp.rs:2774-2833 truncate advertised config
  options and their choices to 64 entries (while wire validation in crates/farhelm-proto/src/direct_agent.rs:72 allows
  up to 512). `new_conversation_opened` (acp.rs:1405-1408) and `on_response` for `Call::SetConfig` (acp.rs:1849) project
  through `config_options(&options)` before `carried_choice` (acp.rs:2857-2875) checks whether the previously selected
  model/effort ID is offered. If the new conversation still offers that ID past index 64 under a different default,
  `carried_choice` returns `CarriedChoice::NotOffered` and emits a spurious warning (acp.rs:1098-1107). 2. clear/l26:
  Both the desktop slash menu (`option_for` at crates/gui/farhelm-gui/src/direct_agent/slash.rs:232-238) and
  `new_conversation_opened` (acp.rs:1387-1396) pick the FIRST `ConfigOption` matching `category` (`Model` or `Effort`).
  However, `carried_choice` (acp.rs:2863-2874) checks `options.clone().any(|option| option.current == value)` across ALL
  options of that category, and falls back to `options.find(...)` across all of them. If an agent advertises two options
  sharing the same category (permitted by crates/farhelm-proto/src/direct_agent.rs:637-648), a secondary option already
  at `value` suppresses restoring the primary option without warning (or a secondary option offering `value` gets
  updated instead of the primary). Neither sub-item is covered by any plan in plans/queue/ or BUGS.md, nor explicitly
  accepted by R-A6JEC/R-BWGME/R-ZE9PQ (R-ZE9PQ only describes shedding choices to fit viewer snapshots). Not
  clearly_settled because MAX_KEPT_LIST=64 is a deliberate truncation bound (transcript.rs:51-55) and repeated-category
  behavior is unspecified in R-A6JEC. No evidence that Antigravity (ACP) currently advertises >64 choices or multiple
  options per category.
- Decision: Accepted Q2 per-item recommendation (`discard`, not worth engineering time at this time; Neither edge case
  has been seen from Antigravity (ACP), and the worst outcome is a wrong fallback model/effort after `/clear` (which the
  status line still shows). Discarding avoids spending a PR on speculative agent schemas, though fixing the
  repeated-category inconsistency alone is tiny if you prefer tidiness.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

#### Item 20: `trailing-gap-final-message.md`

- Outcome: `discard`.
- Assessment: Confirmed in source on main (04a8d5a6); vendor occurrence unverified. In
  crates/farhelm-supervisor/src/direct_agent/runtime.rs:620-635, `on_gap` resets `self.stdout` and `self.stderr` to
  `Lines { partial: Vec::new(), skipping: true }` regardless of which pipe lost bytes. `Lines::feed`
  (runtime.rs:228-268) checks `whole_json && line.len() + head.len() <= max` and `is_whole_json_object(&line)` when a
  newline arrives while `skipping` is true, and buffers bytes into `self.partial` while `skipping && whole_json`
  (runtime.rs:263-265). However, `Lines::finish` (runtime.rs:272-276), called by `on_stream_closed` on stdout EOF
  (runtime.rs:695-697), unconditionally returns `None` whenever `self.skipping` is true
  (`(!skipping && !line.is_empty()).then_some(line)`), whereas without a prior gap `finish()` forwards a final stdout
  message lacking a trailing newline. R-2G0T3 (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:375-377) says "A
  whole message that is the first line after lost output is still read", while ACP is newline-delimited JSON
  (acp.rs:1-2), so whether an EOF-terminated message without `\n` is required is not clearly settled by spec wording
  alone. No real vendor has been shown to emit a final ACP JSON-RPC reply without a trailing newline (so
  wrong-conversation resume on Restart is unestablished). Not covered_plan or covered_bug; because `Lines::finish`
  explicitly handles non-newline EOF messages on stdout outside gaps, FILTER.md 'Harm whose route is not established in
  shipped code' is unclear and does not apply per FILTER.md.
- Decision: Accepted Q2 per-item recommendation (`discard`, not worth engineering time at this time; Because ACP
  messages are newline-delimited, no real agent is known to send a final protocol reply without a newline right after an
  output gap, making this very unlikely to matter in practice—though fixing it is also tiny (~5 lines) if you want the
  two paths to stay consistent.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

#### Item 21: `trailing-replay-marker-comment.md`

- Outcome: `discard`.
- Assessment: Confirmed in source on main (04a8d5a6). crates/farhelm-proto/src/lib.rs:4714-4719
  (`ControlMsg::ReplayComplete`) states: "Consumers must not branch anything but PRESENTATION on this message: it drives
  exactly one transition — a terminal's catch-up phase ending — and no session, lifecycle, or other client behavior may
  key off it (PLAN_M5.md's scope explicitly rules this out)." That same marker is used by direct-agent streams
  (crates/farhelm-proto/src/direct_agent.rs:112), and the desktop direct-agent surface sets `self.live = true` on
  `StreamEvent::ReplayComplete` (crates/gui/farhelm-gui/src/direct_agent/view.rs:1089,1269) — with an idle fallback
  (R-48NJ4) — and gates prompt dispatch, permission answers, interrupts, and slash commands on `self.is_live()`
  (view.rs:1413,1643,1659,1708,2057,2181). `a_ready_reattach_sends_the_queue_once_its_replay_ends`
  (crates/gui/farhelm-gui/src/direct_agent/tests.rs:6888-6920), cited by R-89Q4W and R-A70GF, explicitly requires
  waiting for `replay_complete()` after a `Ready` snapshot before sending queued prompts. This is a stale code-comment
  discrepancy only (the comment predates direct-agent streams); production behavior matches R-89Q4W
  (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:12-15) and R-48NJ4
  (crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:131-138). Not clearly_settled (no behavioral violation, optional
  doc-comment cleanup) and not covered_plan or covered_filter.
- Decision: Accepted Q5 per-item recommendation (`discard`, not worth engineering time at this time; It is a pure
  internal doc-comment mismatch with no user-visible impact; discarding avoids a standalone comment-only PR, though
  updating the comment is also trivial if you want the protocol docs strictly accurate for future readers.) on the
  2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

#### Item 22: `trailing-clear-mode-comment.md`

- Outcome: `discard`.
- Assessment: Confirmed in source on main (04a8d5a6). In crates/farhelm-supervisor/src/direct_agent/acp.rs:2543-2546,
  the doc comment on `AcpDriver::after_supervisor_restart` still states: "A later switch latches it again only once the
  agent's modes are known: a dropped meta leaves none listed, and only a session/new, load or resume reply lists them,
  so that run cannot latch again." That last clause ("so that run cannot latch again") is now false because `/clear`
  sends `session/new` within the same running agent process, and `new_conversation_opened` (acp.rs:1402-1404) restores
  `self.state.meta.modes` from `result.modes`, allowing a subsequent `current_mode_update` (`acp.rs:2064-2072` ->
  `mode_changed`, `acp.rs:1203-1211`) to latch YOLO again. Note that R-3CZP5
  (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:478-480) already has the accurate wording ("a checkpoint whose
  meta this build cannot read leaves none until the agent's next session/new, load or resume reply lists them"). Pure
  stale code comment; production behavior already matches R-3CZP5, so not clearly_settled; not covered_plan or
  covered_filter.
- Decision: Accepted Q5 per-item recommendation (`discard`, not worth engineering time at this time; It is a pure
  two-line stale internal comment with no runtime bug and the module spec is already accurate; discarding avoids
  spending a PR on a trivial comment edit, though fixing it is also tiny.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
- Execution: pending.

#### Item 23: `trailing-slash-caret-scroll.md`

- Outcome: `discard`.
- Assessment: Confirmed in source on main (04a8d5a6) and pinned gpui-base 0.9.1. In
  crates/gui/farhelm-gui/src/direct_agent/view.rs:2124, complete_slash calls TextInputState::set_text_at_end
  (crates/gui/farhelm-gui/src/components/text_input.rs:448-464), which calls set_text -> TextareaState::set_value
  (gpui-base-0.9.1/src/input/base/state.rs:1297-1302,1412-1420), resetting scroll to (0, 0) while scroll_size and
  input_bounds still hold the previous short draft's layout. It then immediately calls set_selected_range(end..end)
  (state.rs:3613-3617) -> move_to -> scroll_to -> scroll_to_with_padding (state.rs:3076-3168), which clamps
  scroll_offset.y to (-self.scroll_size.height + self.input_bounds.size.height).min(0) == 0 and stores
  deferred_scroll_offset = Some((0, 0)). On the next prepaint
  (gpui-base-0.9.1/src/input/base/element.rs:981-1015,1057-1059,3737-3745), layout_cursors computes the correct offset
  to reveal the caret for the new wrapped layout, but element.rs:1057-1059 overwrites it with the stale
  deferred_scroll_offset ((0, 0)) and then saves last_selected_range = Some(selected_range) and clears
  deferred_scroll_offset, leaving subsequent frames with selection_changed == false and the caret scrolled out of view.
  Trigger requires the completed command/ID (up to 256 raw bytes per farhelm-proto/src/direct_agent.rs:822, longer when
  escaped) to wrap past the composer's row cap (up to 12 rows, or fewer in a short pane via fit_composer at
  view.rs:3171-3178). Relates to direct_agent/INTERNALS.md R-51AQN ("plain Tab completes the highlighted row with the
  caret after it"). No runtime execution was performed.
- Decision: Accepted Q2 per-item recommendation (`discard`, not worth engineering time at this time; Triggering this
  requires a single slash command name or choice ID long enough to wrap past all visible rows of the editor, the bug
  lives inside an unvendored third-party text input library whose deferred scroll field is private, and the very next
  keystroke reveals the caret anyway.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Remove the feedback file and its index entry without changing code or specification.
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

No code, test, spec, or new mechanism is introduced and no repository mechanism is duplicated, and all 23 items match
the pending `discard` entries in `TRIAGE_OUTCOMES.md` and exist on disk under `review_feedback_queue/` with no external
citations. However, drafting 23 separate stacked PRs (each with a URL-backfill rebase across shared ledger files, a
fresh-context Opus 5.5 high review gate, and a sequential landing merge) is disproportionate operational overhead for
identical Markdown deletions; collapsing to 1 grouped bookkeeping PR (matching the 2026-11-25 `triage-queue-discards` /
PR #5042 precedent) requires an explicit maintainer decision because it overrides
`review_feedback_queue/.agents/execute-outcomes.md`. Separately, the planner can directly drop the inapplicable
copy-pasted code-fix execution complexity gate, tighten spec-compliance wording/routing paths, and call out
frozen-archive dprint handling plus the Markdown-only validation set (`dprint check`, 1-to-1 index check,
`scripts/spec-for check`, `scripts/check-agents-md.py`).

Pure Markdown bookkeeping with zero code, test, spec, or changelog-fragment edits; reuses existing queue/ledger files
(`review_feedback_queue/<item>.md`, `review_feedback_queue/INDEX.md`, `TRIAGE_OUTCOMES.md`,
`TRIAGE_OUTCOMES_ARCHIVE.md`) and standard planning/stack plumbing (`jjstack`, `scripts/plans-queue.py`,
`cargo xtask records` for `plan/discard-triaged-review-items`, `plans/.agents/executing.md` steps 1–12 including
whole-stack spec-compliance review at step 11, and `plans/.agents/landing.md`). If the maintainer approves 1 grouped PR
(recommended, matching PR #5042 `triage-queue-discards`), one commit/bookmark
(`plan/discard-triaged-review-items/01-discard-triaged-review-items`) deletes all 23 feedback files under
`review_feedback_queue/`, removes their 23 lines from `review_feedback_queue/INDEX.md`, and moves their 23 sections from
`TRIAGE_OUTCOMES.md` to the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with updated `Execution:` lines (change ID, bookmark, PR
`/changes` URL) without modifying earlier frozen archive records. If 23 PRs are retained, each PR 01–23 performs that
exact 4-file bookkeeping update for its single outcome in `TRIAGE_OUTCOMES.md` ledger order. Validation reuses
`dprint check review_feedback_queue/INDEX.md TRIAGE_OUTCOMES.md` (formatting only newly appended entries in
`TRIAGE_OUTCOMES_ARCHIVE.md` since it has pre-existing frozen dprint diffs), a 1-to-1 `INDEX.md`-vs-disk check,
`python3 -B scripts/spec-for check` (required for deleted files), and `python3 scripts/check-agents-md.py`; all runtime
suites and `releasing/changelog.d/` fragments are skipped. Expand `spec-for` routing in the goal file to include
`TRIAGE_OUTCOMES.md` and `TRIAGE_OUTCOMES_ARCHIVE.md` alongside `review_feedback_queue/INDEX.md`, and drop the
inapplicable code-fix execution complexity gate.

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
with any `## Decisions`), obtain this plan's record directory with
`cargo xtask records path plan/discard-triaged-review-items` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is this plan's working log — never create a log file beside the checkout. Invoke the
`agent-resumeable` skill on that `log.md` path. If `log.md` already exists or open `plan/discard-triaged-review-items/*`
PRs exist on GitHub, read the entire log, all open `plan/discard-triaged-review-items/*` PRs, and any `## Decisions`
section on `main@origin`, cross-check against GitHub (GitHub is authoritative for what was pushed), and complete the
resume check per `plans/.agents/executing.md`, "Executing one plan", step 7 before doing new work. If neither exists,
this is a fresh start.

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
  on `main@origin` (or on this plan's own open `plan/discard-triaged-review-items/*` PRs when resuming, after a careful
  rebase onto `main@origin` per `.agents/careful-rebase.md`); never base on another plan's PRs.
- Name bookmarks `plan/discard-triaged-review-items/<nn>-<short-name>` (for example
  `plan/discard-triaged-review-items/01-...`).
- Every PR stays a **draft**. Never mark a PR ready, enable auto-merge, or merge.
- Restructure an earlier PR in this plan's stack rather than stacking a correction commit on top (including open PRs
  created by an earlier run of this plan). Do not create cross-PR churn within the stack.
- Never edit anything under `plans/` in any code or bookkeeping PR of this stack.
- Before every push of a `plan/discard-triaged-review-items/*` bookmark, run
  `scripts/plans-queue.py --repo scode/farhelm status` and confirm this plan's line still carries your claim ID, then
  push records (`cargo xtask records push plan/discard-triaged-review-items executor -m 'push <bookmark>'`), then push
  the bookmark, and log the pushed commit ID in `plan/discard-triaged-review-items`'s `log.md`
  (`plans/.agents/executing.md`, step 9).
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

- **Status file:** `farhelm-plan-discard-triaged-review-items-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files"), never inside the `plan/discard-triaged-review-items`
  record directory.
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

Log major design and implementation decisions in `plan/discard-triaged-review-items`'s `log.md` as they happen with a
scannable `DECISION` label and the alternatives considered, especially choices that could reasonably have gone another
way.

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

This goal is done when the linear stack of open draft `plan/discard-triaged-review-items/*` PRs (open, not ready, not
merged) covers every outcome listed in `## The goal`, every PR has passed its Opus 5.5 high review gate and required
spec-compliance reviews, all `review_feedback_queue/` removals and `TRIAGE_OUTCOMES.md` -> `TRIAGE_OUTCOMES_ARCHIVE.md`
graduations are in place, and the latest `## Decisions` entry on `main@origin` (if any) is satisfied. Delivering the
closing report (`plans/.agents/executing.md`, step 11) is the executor's closing step after the goal is done.

## Spec compliance

### Planning routing commands

```bash
python3 -B scripts/spec-for review_feedback_queue/INDEX.md
```

### Must honor

- R-STXSN (INTERNALS.md): keep every PR strictly to queue-file removal, review_feedback_queue/INDEX.md cleanup, and
  TRIAGE_OUTCOMES.md -> TRIAGE_OUTCOMES_ARCHIVE.md graduation with no code or spec edits.
- R-F64VS (INTERNALS.md): honor the maintainer's recorded 2026-12-12 discard decisions without introducing unapproved
  product or spec changes.

### Must change

None. No spec rule edits are planned for this plan.

### Concern checklist answers

- **R-3BX7G (supervisor wire):** no — queue and triage-ledger bookkeeping only; no wire messages, framing, hello,
  streams, or stored launches are touched.
- **R-6D400 (terminal and agent host wire):** no — queue and triage-ledger bookkeeping only; no terminal-host or
  agent-host protocol, client tags, adoption/replay, snapshots, or checkpoints are touched.
- **R-RDJKN (release site and web):** no — queue and triage-ledger bookkeeping only; nothing fetched from get.farhelm.io
  or farhelm.io and nothing in the feedback endpoint is touched.
- **R-ZM4W8 (persisted state):** no — queue and triage-ledger bookkeeping only; no database schemas, file formats,
  state-directory layouts, or stored defaults are touched.
- **R-QMPWJ (running sessions):** no — queue and triage-ledger bookkeeping only; no runtime paths, binaries, environment
  variables, or resumed-session inputs are moved, deleted, or changed.
- **R-C5698 (installer and updater layout):** no — queue and triage-ledger bookkeeping only; no installer, updater,
  uninstall, bundle, or release-publishing files are touched.
- **Cross-version component visibility (wire message, protocol version, persisted row/file format, field
  meaning/default, snapshot fixture):** no — only review_feedback_queue/, TRIAGE_OUTCOMES.md, and
  TRIAGE_OUTCOMES_ARCHIVE.md change.
- **Restart survival (helm, supervisor, desktop app) or running-session update needs:** no — no helm, supervisor,
  desktop app restart behavior, or running-session upgrade requirement changes.
- **Installer/updater layout, Mac bundle, or release site:** no — no packaging, installer, updater, bundle, or website
  files change.
- **CLI surface agents are taught or what an agent sees in its terminal:** no — no CLI, terminal, or agent-facing code
  or docs change.
- **Outbound connection, credential flow, trust decision, or destructive action:** no — no outbound network connection,
  credential flow, trust decision, or user-facing destructive product action changes (deletions are strictly 23
  maintainer-discarded markdown files under review_feedback_queue/).
- **Per-harness or per-provider branch outside AGENTS.md Code rules:** no — no Rust code changes.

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
