# Fix launcher recent setups, YOLO confirmations, and template editor

- Repository: `scode/farhelm` (the checkout the executing session runs in; every repository path below is
  repo-relative).
- Plan slug: `launcher-and-template-fixes`
- Dependencies: none.

## The goal

Execute the 10 triaged review-feedback outcome(s) listed below from `TRIAGE_OUTCOMES.md` in accordance with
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

1. PR 01 (`plan/launcher-and-template-fixes/01-recent-setup-wrapper-prefix`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-recent-setup-wrapper-prefix-elided.md`
   (`review_feedback_queue/trailing-recent-setup-wrapper-prefix-elided.md`)
2. PR 02 (`plan/launcher-and-template-fixes/02-custom-agents-same-name`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-custom-agents-same-name-recents-indistinguishable.md`
   (`review_feedback_queue/trailing-custom-agents-same-name-recents-indistinguishable.md`)
3. PR 03 (`plan/launcher-and-template-fixes/03-withdrawn-start-row-enter`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-withdrawn-start-row-enter-silent.md`
   (`review_feedback_queue/trailing-withdrawn-start-row-enter-silent.md`)
4. PR 04 (`plan/launcher-and-template-fixes/04-permanent-yolo-saved-setting`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-permanent-yolo-saved-setting-unreported-after-close.md`
   (`review_feedback_queue/trailing-permanent-yolo-saved-setting-unreported-after-close.md`)
5. PR 05 (`plan/launcher-and-template-fixes/05-stale-yolo-answer-freezes`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-stale-yolo-answer-freezes-template-refusal.md`
   (`review_feedback_queue/trailing-stale-yolo-answer-freezes-template-refusal.md`)
6. PR 06 (`plan/launcher-and-template-fixes/06-permanent-yolo-answer-suspended`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-permanent-yolo-answer-suspended-host-silent-close.md`
   (`review_feedback_queue/trailing-permanent-yolo-answer-suspended-host-silent-close.md`)
7. PR 07 (`plan/launcher-and-template-fixes/07-template-editor-controls-edit`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-template-editor-controls-edit-live-editor.md`
   (`review_feedback_queue/trailing-template-editor-controls-edit-live-editor.md`)
8. PR 08 (`plan/launcher-and-template-fixes/08-acp-command-template-allows`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-acp-command-template-allows-direct-agent.md`
   (`review_feedback_queue/trailing-acp-command-template-allows-direct-agent.md`)
9. PR 09 (`plan/launcher-and-template-fixes/09-acp-tooltip-empty-flags`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-acp-tooltip-empty-flags-line.md` (`review_feedback_queue/trailing-acp-tooltip-empty-flags-line.md`)
10. PR 10 (`plan/launcher-and-template-fixes/10-template-switch-custom-flags`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-template-switch-custom-flags.md` (`review_feedback_queue/trailing-template-switch-custom-flags.md`)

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
- **Approved product-rule and approval-gated rule edits:** Maintainer approved all 3 proposed rule edit(s) recorded in
  `## Spec compliance` verbatim as shown on the planning questions page.

### Plan-specific settled design and scope decisions (maintainer submission, 2026-12-13)

- **Should rejecting Antigravity (ACP) in Command templates also update the helm's launch-template module rule?**
  Settled choice: Update the helm's launch-template module rule in the same PR so specs stay in sync Context: The triage
  outcome recorded fixing the validation so Command templates cannot declare a directly integrated agent (which can
  never be applied), and left updating the module rule conditional.

### Settled triage outcomes (verbatim from `TRIAGE_OUTCOMES.md`)

The entries below preserve the maintainer's triage decisions and completion criteria verbatim so the executor and
independent reviewers can check every implementation choice against the original record.

#### PR 01: `trailing-recent-setup-wrapper-prefix-elided.md`

- Outcome: `fix spec+code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/launcher/view/recents.rs:134-141, wrapper_tail
  caps narrow search-result wrapper text at .max_w(px(144.)).truncate().text_ellipsis_middle(), called from recent_lines
  in crates/gui/farhelm-gui/src/launcher/view/search.rs:1389-1396. In the wide command pane (empty list and inline typed
  results), recent_choice in crates/gui/farhelm-gui/src/launcher/view/search/start.rs:510-555 prepends
  wrapper_summary(selection) to a single .truncate() details line inside the 250 px PANE_WIDTH column (end-truncated).
  Meanwhile, recent_permission_footer in crates/gui/farhelm-gui/src/launcher/view/search.rs:1162-1216 displays only
  selection.permission_flags when permissions == Some(LaunchPermission::Custom), never wrapper_prefix. setup_key in
  crates/gui/farhelm-gui/src/launcher/recents.rs:112-128 keeps distinct wrapper prefixes as separate rows, and Enter on
  a highlighted empty-pane recent setup launches it immediately (start.rs:152-160, R-Q6GC6). No spec rule accepts the
  wrapper cap; R-BW6CV (CONTRACT/launcher-composer.md:62-63, 279-287) covers only Custom approval flags. Hover help and
  accessible names still carry the full text. Unverified premise: how often real users maintain two recent setups whose
  wrapper prefixes differ only in the clipped portion.
- Decision: Accepted Q1 per-item recommendation (`fix spec+code`: The scrollable detail strip and its Page Up/Page Down
  paging already exist for Custom approval flags for this exact reason. Showing the wrapper prefix there too closes the
  same keyboard blind spot with very little extra code.) on the 2026-12-12 triage page (submission 1). The maintainer
  requires an actual-complexity gate.
- Completion criteria: Extend the launcher's pinned recent-setup detail footer
  (crates/gui/farhelm-gui/src/launcher/view/search.rs recent_permission_footer) to display the full wrapper prefix (in
  monospace, using the existing Page Up/Page Down scrolling viewport) whenever the highlighted Recent row carries a
  wrapper prefix, alongside any Custom approval flags. Update CONTRACT/launcher-composer.md R-BW6CV to cover wrapper
  prefixes as well as Custom approval flags, and add wide and narrow GUI tests covering keyboard selection of recent
  setups with long wrapper prefixes. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

#### PR 02: `trailing-custom-agents-same-name-recents-indistinguishable.md`

- Outcome: `fix code`.
- Assessment: Confirmed from source at 04a8d5a6. CustomAgent::validate and validate_saved
  (crates/farhelm-proto/src/custom_agents.rs:29-49) check only non-empty and presentation-safe characters for
  display_name, with no uniqueness check. recent_agent_words
  (crates/gui/farhelm-gui/src/launcher/view/search.rs:1245-1266) renders only the display name unless !term.is_empty()
  && id.contains(&term) && !name.raw().to_lowercase().contains(&term), so empty-field recent setups and name-matching
  search rows never show the registration ID visually. Meanwhile summary_without_wrapper
  (crates/gui/farhelm-gui/src/launcher/recents.rs:389-396) already appends " ({id})" whenever name.raw() != id, but only
  for hover help and screen-reader accessible names. Under R-Q6GC6 (CONTRACT/launcher-flow.md:272-277), pressing Enter
  on a highlighted recent row in the empty command field launches it immediately through the ordinary Launch path. No
  spec rule mandates or explicitly accepts omitting the ID on duplicate display names.
- Decision: Accepted Q3 per-item recommendation (`fix code`: Appending the ID only when two custom agents share a
  display name is a tiny change, keeps unique names uncluttered, and prevents keyboard users from launching the wrong
  custom agent from the recent list.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: In recent_agent_words (crates/gui/farhelm-gui/src/launcher/view/search.rs), display the custom
  agent ID beside the display name in visible recent-setup rows whenever another registered custom agent (or displayed
  recent setup) shares the same display name. Add a launcher test verifying two custom agents with the same display name
  are visually distinguishable in the empty-field recent column and search results. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 03: `trailing-withdrawn-start-row-enter-silent.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/launcher/view/search.rs:693-715
  (reflow_search), narrowing below command_pane_fits clears search_box.start_highlight = None and recaptures
  start_enter_frame with None (unshown). In search_enter (search.rs:326-345), when the shown frame does not match the
  current empty-field row (None), line 337 returns silently without calling refuse_stale_choice(None, window, cx) or
  notifying. This silent drop is pinned by assert_narrowing_drops_enter in
  crates/gui/farhelm-gui/src/launcher/search_view_tests.rs:1333-1349, which also confirms a second Enter then submits
  the draft without the template. Note: unlanded plans/queue/visible-control-actions.md PR 03
  (trailing-restart-template-enter.md) only extends this same silent check to Restart with and does not add the
  vanished-choice message, so it does not cover this finding. Spec tension: CONTRACT/launcher-composer.md R-WHFSN states
  "If an explicitly highlighted choice disappears before Enter, or a clicked row has already disappeared, the field
  shows 'That choice is no longer available; choose a current result', keeps the query and clears the highlight. That
  Enter applies no choice and launches nothing. The same rule applies to the empty field's recent setups and templates."
  Meanwhile crates/gui/farhelm-gui/src/prompt/CONTRACT.md R-TS3VJ permits refusing an Enter aimed at an unpresented
  frame without mentioning a notice. Not clearly_settled because commit 0198cd145 deliberately implemented and tested
  the silent drop via when_shown, and R-WHFSN's fixed wording ("choose a current result") fits awkwardly when the side
  column is hidden in narrow mode.
- Decision: Accepted Q3 per-item recommendation (`fix code`: Showing the existing vanished-choice notice matches the
  product rule as written and prevents a user from reflexively hitting Enter a second time thinking the key was
  missed—especially in Replace with, where a second Enter deletes the source session.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/launcher/view/search.rs (search_enter), when the previously shown
  empty-field frame had a highlighted start row (Some(_)) and narrowing or another update cleared it to None before
  Enter, call refuse_stale_choice(None, window, cx) to show R-WHFSN's vanished-choice notice instead of returning
  silently, while keeping the silent drop for plain unpresented frames with no withdrawn highlight. Update
  assert_narrowing_drops_enter in crates/gui/farhelm-gui/src/launcher/search_view_tests.rs to assert the refusal notice
  after the first Enter (and ensure Restart with gets the same behavior if combined with visible-control-actions PR 03).
  If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the
  cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 04: `trailing-permanent-yolo-saved-setting-unreported-after-close.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/launcher/view.rs:1043-1059, changed() clears
  self.yolo = None and self.yolo_setting_saved = None on any draft edit. yolo_in_flight
  (crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs:285-288) checks only
  self.yolo_inline(cx).is_some_and(|inline| inline.in_flight(cx)), so it returns false once changed() cleared self.yolo
  even while the host-setting write started by stop_asking_then_launch (yolo_question.rs:531-619) is still in flight.
  Consequently on_dismiss (view.rs:236-241) no longer returns Dismissal::Stay, so Escape or Close closes and drops the
  launcher entity. When the host-setting write completes with Outcome::Done/Accepted (yolo_question.rs:576-594), current
  is false and stale_permanent_answer(&answered, true, cx) (yolo_question.rs:356-387) calls launcher.update(...) on the
  dropped WeakEntity, silently doing nothing. Spec context: CONTRACT/launch-agent-options.md R-Y0FQK promises that once
  the host has saved the setting, the launcher says that the host now starts YOLO sessions without asking;
  crates/gui/farhelm-gui/src/prompt/CONTRACT.md R-JGR7C says an inline question's owner keeps itself open while the
  attempt is unsettled so it cannot close under the running action. Not clearly_settled because there are two distinct
  valid designs (keep the launcher open until its host-setting write settles even after an edit, or allow closing and
  surface a window-level notice if the write succeeds).
- Decision: Accepted Q3 per-item recommendation (`fix code`: Tracking the in-flight write separately from the retired
  question is a tiny fix that stays consistent with how the launcher already holds still during setting writes and
  guarantees the user always sees that the host setting changed.) on the 2026-12-12 triage page (submission 1). The
  maintainer requires an actual-complexity gate.
- Completion criteria: Track an in-flight permanent YOLO host-setting write on Launcher independently of self.yolo
  (e.g., an in-flight counter/flag cleared in the operations callback in
  crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs) so yolo_in_flight stays true until the write settles even
  after an edit clears self.yolo, keeping on_dismiss returning Dismissal::Stay per R-JGR7C so R-Y0FQK's saved-setting
  notice is always shown. Add a regression test extending the_launcher_holds_still_while_stop_asking_is_out in
  crates/gui/farhelm-gui/src/launcher/yolo_tests.rs to edit a field during the write, press Escape/Close (verifying the
  launcher stays open), then settle the write and assert the saved-setting notice appears. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 05: `trailing-stale-yolo-answer-freezes-template-refusal.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs:377-383,
  Owner::stale_permanent_answer (when setting_saved is false) reads launcher.refusal(cx) once and freezes the string in
  launcher.note = Some(Note::WakeRefusal(reason)). In render (crates/gui/farhelm-gui/src/launcher/view.rs:3028-3034),
  Some(Note::WakeRefusal) unconditionally overrides the live refusal alert (which otherwise recomputes from
  self.refusal(cx) every frame). close_save_panel in crates/gui/farhelm-gui/src/launcher/view/save.rs:95-104 clears
  self.save_panel without clearing self.note, and launcher.note is only cleared by changed() (view.rs:1054) or submit()
  (view.rs:1549). The same freezing affects all transient refusals in Launcher::refusal (view.rs:1294-1303:
  HOST_CHANGE_IN_FLIGHT, SOURCE_BUSY, TEMPLATE_PANEL_OPEN). Not covered by FILTER.md "Rare, self-correcting glitches"
  because the Save-as-template -> permanent answer -> Cancel sequence is fully deterministic via shipped controls (no
  narrow timing window). Not clearly_settled because R-Y0FQK does not specify live clearing vs frozen text and two fix
  shapes exist (reuse the live refusal alert via pressed/dedicated flag vs clear Note::WakeRefusal when transient
  blockers end).
- Decision: Accepted Q3 per-item recommendation (`fix code`: It is a tiny, low-risk fix that stops the UI from telling
  the user to cancel a template panel they just cancelled.) on the 2026-12-12 triage page (submission 1). The maintainer
  requires an actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs (Owner::stale_permanent_answer),
  when launcher.refusal(cx) is Some, display the refusal through the launcher's live refusal path (e.g., setting
  launcher.pressed = true with no frozen Note::WakeRefusal) or clear the stored note when transient refusal conditions
  end, so closing Save as template or finishing a host/source operation immediately clears the stale refusal. Add a GUI
  test extending a_permanent_answer_with_save_as_template_open_shows_the_launch_refusal to click save-template-cancel
  and assert launcher-refusal disappears. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

#### PR 06: `trailing-permanent-yolo-answer-suspended-host-silent-close.md`

- Outcome: `fix spec+code`.
- Assessment: Confirmed on main (04a8d5a6). When a resumable sandbox or container host suspends while the YOLO
  confirmation is open, the question stays open. Clicking "Start, and don't ask again on this host" runs
  stop_asking_then_launch (crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs:531-543), which first calls
  (owner.current)(&ask, &attempt, cx). In launcher_owner (yolo_question.rs:427-445), current requires
  ask.request.is_some() && launcher.request(false, source, cx).as_ref() == ask.request.as_deref(). Launcher::request
  builds bodies via LaunchDraft::create_body/restart_body/replace_body, which call connected_host
  (crates/gui/farhelm-gui/src/launcher/request.rs:491-495, 675), requiring HostStateView::Connected. While the host is
  Suspended, connected_host returns None, so ask.request is None and current returns false. stop_asking_then_launch then
  calls attempt.succeeded(cx) (closing the YOLO question) and owner.stale_permanent_answer(&ask, false, cx). In
  stale_permanent_answer (yolo_question.rs:371-383), matches_yolo_target is true and launcher.refusal(cx) is None
  because host_refusal (request.rs:465-488) allows a host where can_wake(host) is true. It therefore falls through to
  the else branch and shows "Not launched. The launch changed. Review the current setup and launch again." without
  writing the host setting or waking the host. Meanwhile, the one-time answer ("Start YOLO session anyway") skips
  owner.current and wakes the host and launches. Spec context: CONTRACT/launch-agent-options.md R-M95NG only explicitly
  grants wake carry-over to the one-time answer ("A verified installation can keep it through a wake or reconnect to
  that same installation"), R-W3WBW describes "Stop asking" saving the setting and retrying, and R-Y0FQK requires giving
  the reason the launch cannot go ahead—not falsely claiming the launch changed.
- Decision: Accepted Q3 per-item recommendation (`fix spec+code`: Because the "start YOLO without asking" setting is
  stored on the helm and does not need the host to be connected, letting the permanent answer save the setting and wake
  the host—just like the one-time answer beside it—is the most natural behavior for users and eliminates the false error
  message.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Decide whether "Start, and don't ask again on this host" should work across a suspended verified
  host (write the helm-side host setting, then wake and launch via the same path as the one-time answer, updating
  CONTRACT/launch-agent-options.md R-M95NG) OR stay unavailable while suspended with an accurate explanation (keeping
  the confirmation open or disabling/explaining that the host is suspended instead of closing with "The launch
  changed"). Add a GUI test alongside wake_tests.rs::answer_yolo_during_suspension covering the permanent answer while
  suspended. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 07: `trailing-template-editor-controls-edit-live-editor.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/templates/editor.rs:1575-1596, on_editor and
  with_editor apply their mutation closure directly to dialog.editor.as_mut() without checking whether dialog.editor is
  still the editor instance whose frame drew the control. By contrast, footer() (editor.rs:1278-1329) captures
  name_focus = self.name_focus(cx) and checks dialog.is_open_editor(name, cx) on Save and Duplicate. Every non-footer
  editor control still routes through on_editor/with_editor: Replace name (editor.rs:1079), + Add field toggle
  (editor.rs:1193), add-field items (editor.rs:1219), and all row controls in
  crates/gui/farhelm-gui/src/templates/editor/rows.rs (launch-kind switch, field remove, agent select, radio/select
  choices including permissions, model suggestions, placement/host/destination/session-name controls). Not covered by
  plans/queue/visible-control-actions.md PR 04 (trailing-template-delete-after-save.md), which only guards Delete after
  Save. Not covered by FILTER.md "Races a person would have to win inside a sub-second window" because the stray draft
  edit is not automatically replaced on refresh/prompt—it remains in the newly opened template's unsaved draft until
  discarded or saved. Not clearly_settled because R-DT3YT literally scopes to controls that ask a question or send a
  request, whereas these controls edit a local unsaved draft.
- Decision: Accepted Q3 per-item recommendation (`fix code`: All field controls already go through two small shared
  helpers in the same file as Save and Duplicate, so adding the exact same editor-identity check there fixes every
  control in one tiny, low-risk change.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Capture the drawn editor's identity (the name field's focus handle, matching footer()'s
  TemplatesDialog::is_open_editor check) in on_editor and with_editor in crates/gui/farhelm-gui/src/templates/editor.rs
  so every non-footer editor control ignores clicks once another editor has replaced it. Add regression coverage in
  crates/gui/farhelm-gui/src/templates/leave_tests.rs using click_before_redraw on a list row followed by a press on a
  field control (add/remove/radio) to verify the newly opened template's draft is unchanged. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 08: `trailing-acp-command-template-allows-direct-agent.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) across all three layers cited: 1. GUI Templates editor:
  crates/gui/farhelm-gui/src/templates/editor/rows.rs:303 filters Command template built-in agents via
  declarable_by_command() (excluding AntigravityAcp per R-GFBK1), but
  crates/gui/farhelm-gui/src/templates/fields.rs:245-250 (Field::refusal) checks only LaunchHarness::is_shell on Command
  templates, not !agent.declarable_by_command(). Switching an Antigravity (ACP) Agent template to Command renders
  "Antigravity (ACP) (not offered)" yet allows saving, contradicting CONTRACT/templates.md R-BKGDB ("Incompatible
  template fields stay visible and prevent saving until corrected or removed") and
  crates/gui/farhelm-gui/src/templates/INTERNALS.md R-72V1B / R-GFBK1. 2. Shared save validator:
  crates/farhelm-proto/src/launcher.rs:598-715 (check_template_shape) — called by PUT /api/templates/{name}
  (crates/farhelm-helm/src/templates.rs:104) and write_template_for_agent
  (crates/farhelm-helm/src/agent_requests.rs:3530) — never rejects kind == Some(LauncherKind::Command) or
  sets_command_fields() paired with !agent.declarable_by_command() (AntigravityAcp, Bash, Zsh). 3. Agent CLI / helm
  template writes: TemplateFields::sets_agent_only_fields (launcher.rs:499-507) excludes self.agent unconditionally, so
  mixes_launch_kinds (agent_requests.rs:3954-3959) admits Command templates declaring AntigravityAcp (or shells), shows
  an approval card, and persists a template that apply_template (launcher.rs:959) always refuses under R-YHNGN /
  R-8TXJ4. Note on spec tension: crates/farhelm-helm/src/launches/CONTRACT.md R-MDN9D currently describes the shared
  save check as validating name, field size, and placeholder placement while leaving field compatibility to application,
  and crates/gui/farhelm-gui/src/templates/CONTRACT.md R-95N90 makes stored templates that fail check_template_shape
  "Delete permanently" with no Undo. Because tightening check_template_shape affects both rules and also covers
  pre-existing Command+shell templates, this requires a maintainer decision rather than clearly-settled automation.
- Decision: Accepted Q2 per-item recommendation (`fix code`: Refusing impossible Command-plus-direct-agent (and shell)
  combinations in both the desktop editor and the shared helm save check closes an obvious gap where an agent can
  trigger an approval card and save a permanently broken template, with very little code.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Update Field::refusal in crates/gui/farhelm-gui/src/templates/fields.rs to refuse any
  !agent.declarable_by_command() agent on a Command template (keeping the shell-specific wording for shells and matching
  apply_template's wording for direct agents). In crates/farhelm-proto/src/launcher.rs, reject (kind ==
  Some(LauncherKind::Command) || sets_command_fields()) paired with agent.is_some_and(|a| !a.declarable_by_command()) in
  check_template_shape (and reconcile sets_agent_only_fields / mixes_launch_kinds if desired), updating R-MDN9D if the
  maintainer chooses fix spec+code. Add unit/editor/helm tests covering GUI tab switch, PUT /api/templates, and agent
  template create/edit. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on
  that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 09: `trailing-acp-tooltip-empty-flags-line.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6): - crates/farhelm-proto/src/launch.rs:713-739
  LaunchHarness::AntigravityAcp.guarded_flags() intentionally returns &[] (per
  crates/farhelm-proto/src/launch/CONTRACT.md R-50PZM, because Guarded is set over ACP rather than via CLI flags). -
  crates/gui/farhelm-gui/src/permission/words.rs:110-113 unconditionally appends "\n\nFlags: " followed by
  harness.guarded_flags().join(" ") whenever permission == Some(LaunchPermission::Guarded). - Consequently,
  permission_help(LaunchHarness::AntigravityAcp, Some(LaunchPermission::Guarded)) returns "...\n\nFlags: \n\nFarhelm
  starts the agent...", affecting launcher Guarded hover/help/search and session-row permission shield hover and
  accessible descriptions. Not covered by plans/queue/agent-launch-and-mode.md (PR 05 covers observed YOLO escalation,
  not this empty Flags line). No spec rule literally states "omit Flags: when empty", so not strictly clearly_settled.
- Decision: Accepted Q2 per-item recommendation (`fix code`: It is a tiny, unambiguous polish fix that removes a visibly
  broken line from every Guarded Antigravity (ACP) tooltip and screen-reader description.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Guard the "\n\nFlags: " paragraph in permission_help
  (crates/gui/farhelm-gui/src/permission/words.rs) on !harness.guarded_flags().is_empty(), and add a unit test
  confirming Antigravity (ACP) Guarded help omits "Flags:" while flag-based harnesses still include it. If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 10: `trailing-template-switch-custom-flags.md`

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/templates/editor/rows.rs:440-446, changing the
  Agent type in the Templates editor updates only fields.agent and fields.custom_agent, leaving fields.permissions and
  fields.permission_flags untouched. When switching from one Custom-capable agent to another (including repairing a
  retired Cursor or Old Grok template to Codex, Claude, Grok Build 2.x, Antigravity TUI, Muse, or OMP),
  Field::Permissions::refusal (crates/gui/farhelm-gui/src/templates/fields.rs:301-310) accepts the unchanged Custom mode
  because the new agent also offers Custom, rows.rs:634-655 redraws the Custom flags editor with the new agent's label
  and the old agent's flags still intact, and Save stores them verbatim. Applying that saved template in the launcher
  (crates/farhelm-proto/src/launcher.rs:1153-1164) applies the new agent first and then sets the old Custom flags on top
  of it. By contrast, changing agent type inside the launcher itself clears Custom and its flags. Spec tension:
  CONTRACT/launch-agent-options.md R-P2C21 states without qualification "Changing agent type clears Custom and its
  words, even when the new agent type also offers Custom... Why: the words belong to the previous agent type's command
  line." Meanwhile CONTRACT/templates.md R-BKGDB and crates/gui/farhelm-gui/src/templates/INTERNALS.md R-72V1B embody
  the template editor's general policy of keeping existing fields intact when switching agent type (blocking Save only
  if incompatible) rather than auto-clearing them. Not clearly_settled because resolving the tension between R-P2C21 and
  R-BKGDB/R-72V1B in the template editor is a product choice.
- Decision: Accepted Q3 per-item recommendation (`fix spec`: The Templates editor deliberately preserves every other
  field (model, effort, permissions) when you switch the agent dropdown so an accidental pick never wipes your template,
  and the Custom flags box stays visible right in the editor before you click Save. Scoping the auto-clear rule in the
  spec to the launcher matches that design with zero code risk—though clearing Custom flags on switch is also a small,
  clean option if you prefer preventing cross-agent flag carryover automatically.) on the 2026-12-12 triage page
  (submission 1).
- Completion criteria: Clarify CONTRACT/launch-agent-options.md R-P2C21 to state explicitly whether auto-clearing Custom
  and its words on an agent-type change applies only in the launcher (while the Templates editor preserves fields for
  explicit review before Save per R-BKGDB), OR update crates/gui/farhelm-gui/src/templates/editor/rows.rs to clear
  Custom and its flags (or require re-selection/edit before Save) when changing agent type in the Templates editor, with
  regression tests covering a Custom-to-Custom agent switch (including retired Cursor/old Grok repair). Remove the
  feedback file and its index entry.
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

The 10-PR stack is well-scoped, needs no substantial new subsystems, and properly depends on
`visible-control-actions.md`. Five concrete reuse/simplification findings were identified: (1) PR 04 must keep
`Launcher::apply_batch` gated on the active inline YOLO question rather than the write-lifetime counter, or it will
break existing test `the_launcher_holds_still_while_stop_asking_is_out` (`yolo_tests.rs:365-395`), while keeping
dismiss/cancel/launch/save-panel held until the host write settles (and not generalizing into `hook_question.rs`); (2)
PR 03 should track withdrawn start highlights with a local `bool` on `SearchBox` rather than generalizing
`prompt::ActionFrame`; (3) PR 05 should reuse `launcher.pressed = true` instead of adding scattered `Note::WakeRefusal`
clearing hooks; (4) PR 06 should reuse the existing `begin_host_wake` pipeline and replace `YoloAsk::request` with a
2-variant `ShownYoloLaunch` kept separate from `hook_question::ShownHookLaunch` so connected `expected_incarnation`
checks stay intact; (5) PR 08 should enforce the Command+non-declarable-agent rule via a tiny shared
`command_agent_refusal` helper in `farhelm_proto::launcher` used by `apply_template`, `check_template_shape`, and GUI
`Field::refusal` without modifying `sets_agent_only_fields`/`mixes_launch_kinds`. One unresolved question remains:
whether PR 08 is authorized to amend `R-MDN9D` in `crates/farhelm-helm/src/launches/CONTRACT.md` (promoting PR 08 from
`fix code` to `fix spec+code`) so execution does not block at spec-compliance review.

- PR 01 (`trailing-recent-setup-wrapper-prefix-elided.md`): Extend `Launcher::recent_permission_footer`
  (`crates/gui/farhelm-gui/src/launcher/view/search.rs`) and its existing `SearchBox::recent_detail` / `ScrollHandle` /
  `scroll_detail_page` wiring (already shared by `draw_start_rows` and `draw_search_rows`) to render
  `crate::launcher::draft::joined(selection.wrapper_prefix.as_deref())` as a sibling monospace block inside
  `launcher-recent-flags-scroll` while keeping `launcher-recent-permission-flags` intact for existing tests/goldens;
  update the search tooltip at `search.rs:760` and `CONTRACT/launcher-composer.md` R-BW6CV; add wide/narrow tests in
  `recents_view_tests.rs`.
- PR 02 (`trailing-custom-agents-same-name-recents-indistinguishable.md`): Extend `recent_agent_words`
  (`crates/gui/farhelm-gui/src/launcher/view/search.rs`, already shared by wide `recent_choice` and narrow
  `recent_lines`) to append ` ({id})` when `name.raw() != id` and `collections.ordered::<CustomAgent>()` contains
  another registration with the same `display_name`; no signature plumbing needed; add wide/narrow tests in
  `recents_view_tests.rs`.
- PR 03 (`trailing-withdrawn-start-row-enter-silent.md`): Keep `prompt::ActionFrame` untouched. Add a local `bool` on
  `SearchBox` (`crates/gui/farhelm-gui/src/launcher/view/search.rs`) set in `reflow_search` when `!wide` clears a
  presented `Some(_)` `start_highlight`, and in `search_enter` call existing `refuse_stale_choice(None, window, cx)`
  when `row.is_none()` and either that flag or
  `start_enter_frame.current().and_then(|f| f.shown().cloned()).flatten().is_some()` is set (clearing the flag on
  typing/dismiss/step/presented `None`). Update `assert_narrowing_drops_enter` in `search_view_tests.rs` (after
  `visible-control-actions` PR 03, Restart with is covered automatically).
- PR 04 (`trailing-permanent-yolo-saved-setting-unreported-after-close.md`): Add an independent
  `yolo_writes_in_flight: usize` counter on `Launcher` (incremented on `operations.start` Ok in
  `crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs::stop_asking_then_launch`, decremented on every settlement
  branch). Have `yolo_in_flight` cover `yolo_writes_in_flight > 0 || yolo_question_in_flight` so `on_dismiss`, `cancel`,
  `press_at`, `open_save_panel`, and `holding`/`closing_held` hold until the write settles, while
  `Launcher::apply_batch` (`view.rs:1099`) checks only `yolo_question_in_flight` so
  `the_launcher_holds_still_while_stop_asking_is_out` (`yolo_tests.rs:335`) continues to pass. Do not generalize into
  `hook_question.rs`.
- PR 05 (`trailing-stale-yolo-answer-freezes-template-refusal.md`): In `Owner::stale_permanent_answer`
  (`crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs`), when `launcher.refusal(cx).is_some()`, reuse the live
  refusal path by setting `launcher.pressed = true` and `launcher.note = None` (rendered live by `view.rs:3003-3034`)
  instead of freezing `Note::WakeRefusal`; extend
  `a_permanent_answer_with_save_as_template_open_shows_the_launch_refusal` in `yolo_tests.rs`.
- PR 06 (`trailing-permanent-yolo-answer-suspended-host-silent-close.md`): Reuse `launcher_owner.launch` ->
  `submit_or_wait_for_preview` -> `submit` -> `begin_host_wake` -> `continue_after_wake` as-is. Replace
  `YoloAsk::request: Option<Rc<Request>>` (`crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs`) with a 2-variant
  `ShownYoloLaunch` (`Connected(Rc<Request>)` preserving `expected_incarnation` equality vs
  `Wake { install, source, folder, checkout_wake, live_launch }` when `refusal(cx).is_none()` and `draft.can_wake(host)`
  on a verified `YoloTarget::Installation`); keep separate from `hook_question::ShownHookLaunch`. Update
  `CONTRACT/launch-agent-options.md` R-M95NG and add tests beside `wake_tests.rs::answer_yolo_during_suspension`.
- PR 07 (`trailing-template-editor-controls-edit-live-editor.md`): Reuse `Editor::name_focus` and
  `TemplatesDialog::is_open_editor` (already used by `Editor::footer`). Capture `editor_id = self.name_focus(cx)` once
  in `Editor::render` (`crates/gui/farhelm-gui/src/templates/editor.rs`), carry it on `Rows<'a>` (`editor/rows.rs`), and
  guard `on_editor` / `with_editor` with `dialog.is_open_editor`; add `click_before_redraw` coverage in
  `templates/leave_tests.rs`.
- PR 08 (`trailing-acp-command-template-allows-direct-agent.md`): Extract a small
  `command_agent_refusal(agent: LaunchHarness) -> Option<String>` helper in `crates/farhelm-proto/src/launcher.rs`
  (using `is_shell` / `declarable_by_command`), call it from `apply_template`, `check_template_shape` (for
  `kind == Some(LauncherKind::Command) || sets_command_fields()`), and GUI `Field::refusal`
  (`crates/gui/farhelm-gui/src/templates/fields.rs`). Leave `sets_agent_only_fields` and `mixes_launch_kinds` untouched
  (`write_template_for_agent` already runs `check_template_shape` before approval cards). Update `R-MDN9D` in
  `crates/farhelm-helm/src/launches/CONTRACT.md` if authorized; add proto, GUI editor, PUT `/api/templates`, and agent
  template create/edit tests.
- PR 09 (`trailing-acp-tooltip-empty-flags-line.md`): Guard the `"\n\nFlags: "` append in `permission_help`
  (`crates/gui/farhelm-gui/src/permission/words.rs:110-113`) on `!harness.guarded_flags().is_empty()` and add a unit
  test in `permission/words.rs`.
- PR 10 (`trailing-template-switch-custom-flags.md`): Spec-only edit to `CONTRACT/launch-agent-options.md` R-P2C21
  (summary and detail) clarifying that auto-clearing Custom and its words on agent-type change applies in the launcher
  while the Templates editor preserves fields for review before Save per R-BKGDB; clarify `draft.md` PR 10 wording so no
  code is changed.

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
`cargo xtask records path plan/launcher-and-template-fixes` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is this plan's working log — never create a log file beside the checkout. Invoke the
`agent-resumeable` skill on that `log.md` path. If `log.md` already exists or open `plan/launcher-and-template-fixes/*`
PRs exist on GitHub, read the entire log, all open `plan/launcher-and-template-fixes/*` PRs, and any `## Decisions`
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
  on `main@origin` (or on this plan's own open `plan/launcher-and-template-fixes/*` PRs when resuming, after a careful
  rebase onto `main@origin` per `.agents/careful-rebase.md`); never base on another plan's PRs.
- Name bookmarks `plan/launcher-and-template-fixes/<nn>-<short-name>` (for example
  `plan/launcher-and-template-fixes/01-...`).
- Every PR stays a **draft**. Never mark a PR ready, enable auto-merge, or merge.
- Restructure an earlier PR in this plan's stack rather than stacking a correction commit on top (including open PRs
  created by an earlier run of this plan). Do not create cross-PR churn within the stack.
- Never edit anything under `plans/` in any code or bookkeeping PR of this stack.
- Before every push of a `plan/launcher-and-template-fixes/*` bookmark, run
  `scripts/plans-queue.py --repo scode/farhelm status` and confirm this plan's line still carries your claim ID, then
  push records (`cargo xtask records push plan/launcher-and-template-fixes executor -m 'push <bookmark>'`), then push
  the bookmark, and log the pushed commit ID in `plan/launcher-and-template-fixes`'s `log.md`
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

- **Status file:** `farhelm-plan-launcher-and-template-fixes-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files"), never inside the `plan/launcher-and-template-fixes`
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

Log major design and implementation decisions in `plan/launcher-and-template-fixes`'s `log.md` as they happen with a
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

This goal is done when the linear stack of open draft `plan/launcher-and-template-fixes/*` PRs (open, not ready, not
merged) covers every outcome listed in `## The goal`, every PR has passed its Opus 5.5 high review gate and required
spec-compliance reviews, all `review_feedback_queue/` removals and `TRIAGE_OUTCOMES.md` -> `TRIAGE_OUTCOMES_ARCHIVE.md`
graduations are in place, and the latest `## Decisions` entry on `main@origin` (if any) is satisfied. Delivering the
closing report (`plans/.agents/executing.md`, step 11) is the executor's closing step after the goal is done.

## Spec compliance

### Planning routing commands

```bash
python3 -B scripts/spec-for CONTRACT/launch-agent-options.md CONTRACT/launcher-composer.md CONTRACT/launcher-flow.md CONTRACT/templates.md crates/farhelm-helm/src/agent_requests.rs crates/farhelm-helm/src/launches/CONTRACT.md crates/farhelm-helm/src/templates.rs crates/farhelm-proto/src/custom_agents.rs crates/farhelm-proto/src/launch.rs crates/farhelm-proto/src/launch/CONTRACT.md crates/farhelm-proto/src/launcher.rs crates/gui/farhelm-gui/src/launcher/recents.rs crates/gui/farhelm-gui/src/launcher/request.rs crates/gui/farhelm-gui/src/launcher/search_view_tests.rs crates/gui/farhelm-gui/src/launcher/view.rs crates/gui/farhelm-gui/src/launcher/view/recents.rs crates/gui/farhelm-gui/src/launcher/view/save.rs crates/gui/farhelm-gui/src/launcher/view/search.rs crates/gui/farhelm-gui/src/launcher/view/search/start.rs crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs crates/gui/farhelm-gui/src/launcher/yolo_tests.rs crates/gui/farhelm-gui/src/permission/words.rs crates/gui/farhelm-gui/src/prompt/CONTRACT.md crates/gui/farhelm-gui/src/templates/CONTRACT.md crates/gui/farhelm-gui/src/templates/INTERNALS.md crates/gui/farhelm-gui/src/templates/editor.rs crates/gui/farhelm-gui/src/templates/editor/rows.rs crates/gui/farhelm-gui/src/templates/fields.rs crates/gui/farhelm-gui/src/templates/leave_tests.rs
python3 -B scripts/spec-for --part launcher-composer
python3 -B scripts/spec-for --part launcher-flow
python3 -B scripts/spec-for --part templates
python3 -B scripts/spec-for --part templates-quick-launch
python3 -B scripts/spec-for --part launch-agent-options
python3 -B scripts/spec-for --part harness-custom
```

### Must honor

- R-48XTJ (INTERNALS.md): decide per-harness behavior via exhaustive dispatch, never branching on individual harnesses
  in shared code.
- R-S6GA7 (INTERNALS.md): keep accepted helm mutations (YOLO host-setting writes) owned by the server.
- R-0GZCQ (CONTRACT/global.md): surface concrete actionable errors and never silently close a dialog as though an
  in-flight setting save backed out.
- R-KJ5VF (CONTRACT/global.md): keep equivalent operations consistent across permanent vs. one-time YOLO answers and
  shared Guarded help wording.
- R-VZZNA (crates/farhelm-helm/INTERNALS.md): verify shared template-shape validation across both REST PUT
  /api/templates and the agent relay path.
- R-R06S3 (crates/farhelm-helm/src/agent_requests/CONTRACT.md): keep valid agent template writes behind the approval
  card.
- R-V36Z3 (crates/farhelm-helm/src/agent_requests/CONTRACT.md): merge agent template edits with the stored template and
  validate before showing any card.
- R-CRWGR (crates/farhelm-helm/src/agent_requests/INTERNALS.md): refuse invalid or kind-mixing agent template writes
  before any approval card.
- R-H63QD (crates/farhelm-helm/src/environment/CONTRACT.md): publish tagged launcher Resume outcomes on the host entry.
- R-MQN38 (crates/farhelm-helm/src/environment/CONTRACT.md): keep the desktop launcher as the sole sender and reader of
  tagged Resume outcomes.
- R-BN33Z (crates/farhelm-helm/src/environment/CONTRACT.md): preserve the 20-second host reply bound on environment
  Resume.
- R-128QJ (crates/farhelm-helm/src/launches/CONTRACT.md): read custom agent display names and registrations from pushed
  Collection::CustomAgents.
- R-H36J6 (crates/farhelm-helm/src/launches/CONTRACT.md): carry custom agent registration IDs on launch selections and
  templates.
- R-HQ281 (crates/farhelm-helm/src/launches/CONTRACT.md): keep GUI template saves last-write-wins on PUT
  /api/templates/{name}.
- R-QWZHF (crates/farhelm-helm/src/launches/CONTRACT.md): require every agent template write (including shortcut-only
  edits) to pass the shared save check before approval.
- R-BRQ2H (crates/farhelm-helm/src/launches/INTERNALS.md): preserve never-reused registration_seq identity on custom
  agent registrations.
- R-SDCQG (crates/farhelm-helm/src/launches/INTERNALS.md): keep recent setups grouped by destination kind, canonical
  repository, and complete agent selection (wrapper prefix and custom agent ID included).
- R-7D4YH (crates/farhelm-helm/src/store/CONTRACT.md): keep YOLO host-setting writes committed at FULL sync.
- R-GHG95 (crates/farhelm-proto/CONTRACT.md): make no incompatible wire or protocol changes without a bump.
- R-BHMV9 (crates/farhelm-proto/CONTRACT.md): keep template-shape validation changes free of wire-format regressions.
- R-62WE3 (crates/farhelm-proto/CONTRACT.md): preserve shipped protocol compatibility across all ten PRs.
- R-50PZM (crates/farhelm-proto/src/launch/CONTRACT.md): keep LaunchHarness::guarded_flags as the single source for
  compiled Guarded argv and help text.
- R-NQHRB (crates/farhelm-proto/src/launch/CONTRACT.md): preserve raw shell words in LaunchSelection.wrapper_prefix.
- R-2NW45 (crates/farhelm-proto/src/launch/CONTRACT.md): keep permission_flags paired strictly with Custom permission
  mode.
- R-XTVNJ (crates/farhelm-proto/src/launch/CONTRACT.md): clear custom permission words in templates only when editing
  permission away from Custom.
- R-53JY9 (crates/farhelm-proto/src/launch/CONTRACT.md): keep launcher agent-type changes running through shared
  reconcile_harness_selection.
- R-Q9RWS (crates/farhelm-proto/src/launch/CONTRACT.md): keep apply_template refusing undeclarable command agents with
  the launcher unchanged.
- R-M72RW (crates/farhelm-proto/src/launch/CONTRACT.md): keep quick-launch eligibility fold semantics intact.
- R-ZZXEG (crates/farhelm/src/agent/CONTRACT.md): preserve the taught agent CLI grammar, flags, and output formats.
- R-YHNGN (CONTRACT/agent-cli-launch.md): refuse directly integrated agent types as declared agents on command launches
  and command templates.
- R-4BFBR (CONTRACT/agent-cli-launch.md): refuse agent template edits that mix or switch launch kinds.
- R-Z7K9Q (CONTRACT/agent-cli-approvals.md): show complete valid resulting templates on template approval cards and
  refuse invalid command templates before carding.
- R-2SP52 (CONTRACT/agent-cli-approvals.md): preserve template approval card permission display rules.
- R-MSEN9 (CONTRACT/destructive-consent.md): authorize only what was shown on screen (no silent Enter drop causing
  accidental Replace-with submission).
- R-2SRFP (CONTRACT/destructive-consent.md): keep destructive and launch preconditions current at click/dispatch.
- R-HXPNJ (CONTRACT/destructive-consent.md): never skip YOLO confirmations.
- R-4TF9J (CONTRACT/environments-sandbox-sessions.md): never auto-resume a suspended sandbox without explicit user
  action.
- R-505C2 (CONTRACT/hosts-connection.md): keep launcher default host and recent setups tied to the verified host
  installation.
- R-NQMYN (CONTRACT/hosts-connection.md): preserve permission resets on host identity adoption.
- R-MXNY1 (CONTRACT/hosts-connection.md): preserve logical-host behavior and its verified-installation exceptions.
- R-DSP39 (CONTRACT/templates.md): preserve template application order (launch kind, agent type, rest).
- R-94924 (CONTRACT/templates.md): refuse inapplicable template fields without modifying the launcher.
- R-MRGZF (CONTRACT/templates.md): keep Save as template working cleanly in New, Clone, and Restart with.
- R-TPMHP (CONTRACT/templates.md): keep template editor controls bound to the drawn template editor.
- R-2AMC4 (CONTRACT/templates.md): keep template editor field choices following agent type without wiping unrelated
  fields.
- R-BKGDB (CONTRACT/templates.md): keep incompatible template fields visible and blocking Save until corrected or
  removed (including Antigravity (ACP) on Command templates).
- R-1RSBF (CONTRACT/templates.md): keep template saving explicit with no stray cross-template draft edits.
- R-W310D (CONTRACT/templates.md): keep unsaved-changes leave prompts accurate without stray edits from a previous
  template.
- R-NNAQK (CONTRACT/templates.md): show 'Delete permanently' with no undo for any stored template failing current save
  rules.
- R-1EEKC (CONTRACT/templates.md): keep setup-dependent placeholder rules at launch while checking unconditional shape
  rules at save.
- R-ESEV3 (CONTRACT/environments-containers.md): use 'Starting' / 'Starting the host failed:' wording when PR 06 wakes a
  stopped container host.
- R-DJ308 (CONTRACT/environments-containers.md): preserve container Resume semantics (unpause paused, start stopped).
- R-BNK7N (CONTRACT/environments-containers.md): preserve container suspend/resume UI patterns.
- R-6XCCZ (crates/farhelm-helm/src/ui_channel/CONTRACT.md): rely on pushed collection changes arriving before command
  replies.
- R-6J06Y (CONTRACT/tensorlake-hosts.md): wake suspended hosts and wait up to one minute for a fresh connection after
  permanent YOLO consent.
- R-EZK2T (CONTRACT/tensorlake-hosts.md): show launcher Resuming preparation through provider Resume and reconnection.
- R-TFC91 (CONTRACT/tensorlake-hosts.md): use 'Restart error.' / 'Not launched.' on failed launch preparation.
- R-HPPWE (CONTRACT/tensorlake-hosts.md): restore the draft with 'Resuming the host failed:' if the launcher's Resume
  fails.
- R-B4C16 (CONTRACT/tensorlake-hosts.md): read only the launcher's own tagged Resume outcome and keep hosts changing
  elsewhere unavailable.
- R-JGN2F (CONTRACT/tensorlake-hosts.md): never resume a suspended sandbox automatically.
- R-48XTJ: Use exhaustive per-harness methods (declarable_by_command, guarded_flags, is_shell) in PRs 08-09; never
  branch on harness names in shared code.
- R-0GZCQ: Clear independent YOLO host-write in-flight state on refusal and NotStarted as well as completion (PR 04),
  and keep all failure notices actionable (PRs 04-06).
- R-EK891: Show recent-setup wrapper prefixes in the footer as raw words joined with spaces (PR 01).
- R-07RYQ: Escape and direction-isolate wrapper prefixes and custom-agent names/IDs through HostText/HostSentence (PRs
  01-02; also R-7KPFS, R-BHA03, R-N9C6S).
- R-E3V4R: Keep the extended recent-setup detail footer out of launcher Tab order (PR 01).
- R-Q6GC6: Keep Enter on a highlighted empty-field recent setup launching immediately and query-result recents filling
  only (PRs 01-02).
- R-0S0W2: Keep saved custom-agent recents rendering safely when registrations are loading, failed, or missing (PR 02).
- R-WHFSN: Show the exact vanished-choice message and launch nothing when Enter hits a withdrawn empty-field start row
  (PR 03; also R-KSDXN, R-ZVB57).
- R-TS3VJ: Keep the silent drop for plain unpresented frames with no withdrawn highlight (PR 03).
- R-8885F: Give Replace with and Restart with (when combined with visible-control-actions.md) the same vanished-choice
  refusal (PR 03; also R-THAT6).
- R-JGR7C: Keep the launcher open via its dismissal hook while a permanent YOLO host write is unsettled even after a
  draft edit clears self.yolo, while still allowing UI-session reset to close it (PR 04; also R-DBKX9, R-KB711, R-PT006,
  R-J76YW).
- R-MC5FK: Keep template shortcuts inert during the entire in-flight permanent YOLO host write, even after a draft edit
  (PR 04).
- R-Y0FQK: Always show the saved-setting notice whenever the YOLO host write succeeds and launch does not proceed,
  including if a checkout wake is refused after the save (PRs 04-06).
- R-W3WBW: Save the host YOLO setting first, then wake/launch; on save failure start nothing and keep the question up
  with the reason (PR 06).
- R-0AXBD: On a verified installation, allow the permanent YOLO answer to wake a suspended host and follow the resulting
  connection through a checkout preview (PR 06).
- R-M542Q: On an identity-less host, never allow a permanent or one-time YOLO answer to wake or follow a reconnect (PR
  06).
- R-WEMXD: Never allow a stale YOLO answer to write the setting or wake a replacement installation (PR 06).
- R-JKVMN: Carry checkout-wake visibility (shown_checkout_wake/YoloCheckout) on permanent YOLO answers so a frame that
  did not offer allocation after wake cannot wake and allocate a different checkout directory (PR 06).
- R-397JH: Carry Replace with and Restart with source warnings and folder guards through permanent-answer wakes (PR 06;
  also R-SK9D8, R-6DWQA).
- R-MQ2SJ: Route permanent-answer wakes through the launcher's existing hidden wake and 60-second budget (PR 06; also
  R-VQZWW, R-H7CQF, R-ETMN8).
- R-G9KB0: Ignore clicks on non-footer template editor controls once another template editor has replaced the drawn
  editor (PR 07; also R-DT3YT).
- R-MFVYP: Keep template editor writes serialized and edits ignored while saving (PR 07; also R-1V9GY, R-1AB5B).
- R-72V1B: Keep non-declarable agents on Command templates visible as 'not offered' and blocking Save until corrected or
  removed (PR 08; also R-GFBK1, R-E3M68).
- R-95N90: Keep stored templates failing check_template_shape (including pre-existing Command+shell/direct-agent
  templates) offering 'Delete permanently' with no Undo (PR 08).
- R-BJAP4: Keep Agent-tab and unspecified-kind shell templates (agent: bash/zsh without command fields) valid and
  saveable (PR 08; also R-8TXJ4).
- R-WQSFF: Keep retired Cursor templates readable and repairable in the Templates editor (PRs 08, 10).
- R-ANTM3: Omit 'Flags:' in Guarded permission help only when guarded_flags() is empty, keeping flags shown for
  flag-based Guarded harnesses (PR 09; also R-X38P6, R-4J7VJ, R-DQXPF, R-01W00, R-R6TZG, R-XK5ZE).
- R-STXSN (INTERNALS.md): Product parts govern observable behavior; settle tensions through approved product-rule
  updates.
- R-48XTJ (INTERNALS.md): Keep per-harness logic in PR 02, PR 08 (`declarable_by_command`, `is_shell`), and PR 09
  (`guarded_flags().is_empty()`) on exhaustive capability dispatch.
- R-S6GA7 (INTERNALS.md): Keep accepted host-setting and template writes server-owned across client disconnects.
- R-KJ5VF (CONTRACT/global.md): Keep wide/narrow recent footers (PR 01), one-time/permanent YOLO suspended-host wake (PR
  06), and footer/non-footer template editor guards (PR 07) consistent.
- R-0GZCQ (CONTRACT/global.md): Surface vanished-choice refusals (PR 03), keep launcher open during in-flight permanent
  YOLO writes (PR 04), clear resolved transient refusals (PR 05), and drop false suspended-host refusals (PR 06).
- R-C3KTG (crates/INTERNALS.md): Keep GUI crates free of direct or transitive dependencies on `farhelm-helm`.
- R-07KG1 (crates/INTERNALS.md): Keep GUI-to-helm communication strictly over wire/HTTP APIs.
- R-PYF94 (crates/INTERNALS.md): Keep GUI/desktop/helm-client production code free of `unwrap_used` and `expect_used`.
- R-WKWRY (crates/INTERNALS.md): Keep `cargo clippy --all-targets -- -D warnings` green.
- R-1R3C6 (CONTRACT/session-creation.md): Keep wrapper-prefix launch composition unchanged while exposing full wrapper
  text in PR 01's recent-setup detail footer.
- R-Z9SJZ (CONTRACT/session-creation.md): Keep Custom permission flags replacing Farhelm's permission flags and always
  counting as YOLO in PR 10.
- R-TG9PR (CONTRACT/session-creation.md): Refuse shells and directly integrated agent types (`!declarable_by_command()`)
  as declared Command-template agents in GUI and helm save checks (PR 08).
- R-Q8HQG (CONTRACT/session-creation.md): Keep refused-launch bordered warning alerts (`Not launched.` /
  `Restart error.`) accurate and live-clearing in PR 05 and PR 06.
- R-PE5YE (CONTRACT/session-status-row.md): Preserve launch permission mode descriptions on hover and screen-reader text
  in PR 09.
- R-X68AF (CONTRACT/session-status-row.md): Preserve Guarded mode heading, explanation, loosen caveats, `Launched with`
  command, and direct-agent protocol-applied details when omitting empty `Flags: ` in PR 09.
- R-5TBDD (CONTRACT/session-status-row.md): Keep the launcher's permission `?` help consistent with session-row
  permission help in PR 09.
- R-2FHV4 (CONTRACT/checkouts.md): In PR 06, enforce exact managed-checkout path confirmation on `AnswerKind::Permanent`
  via `YoloCheckout` when a host suspends/reconnects.
- R-Q2JT9 (CONTRACT/checkouts.md): In PR 06, allow permanent YOLO wake on a verified resumable host's managed checkout
  only when the clicked frame showed the wake notice (`shown_checkout_wake`).
- R-QHP63 (CONTRACT/checkouts.md): In PR 06, reopen the launcher with a refusal alert if wake preview fails after
  permanent YOLO wake.
- R-3AJV4 (CONTRACT/checkouts.md): In PR 06, report destination conflicts and re-preview without auto-submitting on a
  lost checkout race.
- R-FZ8NX (CONTRACT/durability-and-upgrades.md): Keep per-feature compatibility explicit when PR 08 tightens
  `check_template_shape`.
- R-7J8AC (CONTRACT/durability-and-upgrades.md): Keep pre-existing stored templates in `helm.db` readable via
  `GET /api/templates` when PR 08 tightens `check_template_shape`.
- R-W79B6 (CONTRACT/durability-and-upgrades.md): Keep no silent data loss on stored templates (pre-existing invalid ones
  remain editable and become Delete permanently, already approved in triage).
- R-SN1KA (CONTRACT/harness-grok.md): Keep old Grok templates refused for saving/applying until changed or removed in
  PR 10.

### Must change

Every spec edit below is an explicit step in this plan and MUST land in the PR whose code changes that behavior (never
deferred to a separate PR). Every product-rule (`CONTRACT/<part>.md`) and approval-gated rule (`R-7NVTN`) edit marked as
maintainer-approved below was approved verbatim by the maintainer on 2026-12-13.

#### 1. `R-MDN9D` in `crates/farhelm-helm/src/launches/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary:
  >
  > - R-MDN9D: Every template save checks a non-empty name of at most 128 bytes without surrounding spaces or control
  >   characters, fields within 64 KiB, and standalone unquoted placeholders. A field selecting or declaring Cursor or
  >   old Grok fails the save check (R-WQSFF and R-SN1KA).
  >
  > Detail: Beyond R-1EEKC, the shared save check validates name, field size and placeholder placement. It refuses
  > quoted placeholders or placeholders joined to other text. Whether the remaining fields fit the assembled launch is
  > decided on application. Placeholder counts and requirements that depend on the assembled launch belong to launch
  > admission.

- **Approved / planned new text:**

  > Summary:
  >
  > - R-MDN9D: Every template save checks a non-empty name of at most 128 bytes without surrounding spaces or control
  >   characters, fields within 64 KiB, and standalone unquoted placeholders. A field selecting or declaring Cursor or
  >   old Grok (R-WQSFF, R-SN1KA), or a command template declaring an undeclarable agent (a shell per R-8TXJ4 or a
  >   directly integrated agent per R-YHNGN), fails the save check.
  >
  > Detail: Beyond R-1EEKC, the shared save check validates name, field size and placeholder placement (refusing quoted
  > placeholders or placeholders joined to other text), refuses any field selecting or declaring a retired agent
  > (Cursor, R-WQSFF; old Grok, R-SN1KA), and refuses a command template (explicit Command kind or any command field
  > set) declaring an agent type that cannot be declared on a command launch (shells per R-8TXJ4 and directly integrated
  > agents such as Antigravity (ACP) per R-YHNGN). Whether the remaining fields fit the assembled launch is decided on
  > application. Placeholder counts and requirements that depend on the assembled launch belong to launch admission.

#### 2. `R-BW6CV` in `CONTRACT/launcher-composer.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: - R-BW6CV: A highlighted recent setup's Custom approval flags wrap below the results, with no Tab stop;
  > Page Up and Page Down in the command field scroll overflowing flags without moving the highlight.
  >
  > Detail: ### R-BW6CV: A recent setup's Custom flags
  >
  > The flag words wrap below the scrolling results in either layout. When the flags exceed that space, Page Up and Page
  > Down in the command field scroll the flags without moving the highlight.

- **Approved / planned new text:**

  > Summary: - R-BW6CV: A highlighted recent setup's Custom approval flags and wrapper prefix wrap below the results in
  > the terminal font, with no Tab stop; Page Up and Page Down in the command field scroll overflowing details without
  > moving the highlight.
  >
  > Detail: ### R-BW6CV: A recent setup's Custom flags and wrapper prefix
  >
  > When a highlighted recent setup carries Custom approval flags, a wrapper prefix, or both, those words wrap below the
  > scrolling results in either layout, with no Tab stop. When they exceed that space, Page Up and Page Down in the
  > command field scroll them without moving the highlight.

#### 3. `R-M95NG` in `CONTRACT/launch-agent-options.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: - R-M95NG: A one-time YOLO answer applies to the refusing connection for identity-less hosts; a verified
  > installation can keep it through a wake or reconnect to that same installation.
  >
  > Detail: ### R-M95NG: Which connection a one-time answer covers
  >
  > This applies to New, Clone, Replace with and Restart with. On a host that reports no installation identity, after a
  > wake or reconnect the user launches again to answer for the new connection. A verified installation can keep the
  > one-time answer through a wake or reconnect to that same installation.

- **Approved / planned new text:**

  > Summary: - R-M95NG: On an identity-less host a YOLO answer applies only to the refusing connection; on a verified
  > installation, both the one-time answer and Stop asking can survive a wake or a seen reconnect to that same
  > installation.
  >
  > Detail: ### R-M95NG: Which connection a YOLO answer covers
  >
  > This applies to New, Clone, Replace with and Restart with. On a host that reports no installation identity, after a
  > wake or reconnect the user launches again to answer for the new connection. On a verified installation, both the
  > one-time answer and Stop asking can carry through a wake of a suspended host or a reconnect to that same
  > installation once the launcher has shown it; Stop asking saves the host setting on the helm first, then wakes and
  > launches (R-W3WBW).

#### 4. `R-P2C21` in `CONTRACT/launch-agent-options.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: - R-P2C21: Custom words persist in templates and recent setups, are editable in Clone/Replace with/Restart
  > with, reused by plain Restart/Replace, and cleared on agent-type change (details in detail).
  >
  > Detail: ### R-P2C21: Where Custom words go
  >
  > Templates and recent setups keep the Custom words; Clone, Replace with and Restart with allow editing them; plain
  > Restart or Replace reuses the stored command. Changing agent type clears Custom and its words, even when the new
  > agent type also offers Custom; a later template setting another permission clears them. Custom never becomes the
  > remembered default permission.
  >
  > Why: the words belong to the previous agent type's command line.

- **Approved / planned new text:**

  > Summary: - R-P2C21: Custom words persist in templates and recent setups, are editable in Clone/Replace with/Restart
  > with, reused by plain Restart/Replace, and cleared on agent-type change in the launcher (the Templates editor keeps
  > them visible for review; details in detail).
  >
  > Detail: ### R-P2C21: Where Custom words go
  >
  > Templates and recent setups keep the Custom words; Clone, Replace with and Restart with allow editing them; plain
  > Restart or Replace reuses the stored command. In the launcher, changing agent type clears Custom and its words, even
  > when the new agent type also offers Custom; a later template setting another permission clears them. In the
  > Templates editor, changing agent type keeps Custom and its words visible for explicit review before Save (blocking
  > Save if the new agent type does not offer Custom, R-BKGDB), matching how the editor preserves other fields across an
  > agent switch. Custom never becomes the remembered default permission.
  >
  > Why: in the launcher the words belong to the previous agent type's command line and would be easy to launch by
  > mistake; in the Templates editor preserving fields prevents an accidental dropdown pick from wiping a template
  > before Save.

### Planning spec-compliance findings carried into execution

- PR 08 (trailing-acp-command-template-allows-direct-agent.md): update module rule R-MDN9D in
  crates/farhelm-helm/src/launches/CONTRACT.md (both summary and detail) to record that the shared template save check
  also refuses command templates declaring an undeclarable agent (shells per R-8TXJ4 and directly integrated agents such
  as Antigravity (ACP) per R-YHNGN), and reconcile R-MDN9D's detail with its summary on retired Cursor and old Grok
  (R-WQSFF, R-SN1KA).
- Manifest honesty: add "destructive-consent" to `implements` in `crates/gui/farhelm-gui/src/launcher/CONTRACT.md` so
  PRs 03–06 route `CONTRACT/destructive-consent.md` when run standalone (currently routed only via PR 08's
  `agent_requests.rs`).
- Co-change (PR 08): add an explicit step in PR 08 to update `crates/farhelm-helm/src/launches/CONTRACT.md` `R-MDN9D`
  (Shard 1 owns wording) to reflect that `check_template_shape` in `crates/farhelm-proto/src/launcher.rs` now refuses
  Command templates declaring non-command-declarable agents (Antigravity (ACP), Bash, Zsh).
- Plan constraint (PR 06): preserve `YoloCheckout { path, shown_wake }` checks (`view.rs:1576`, `view.rs:1624`) and
  suspended draft-identity verification on `AnswerKind::Permanent` when relaxing `owner.current` for suspended verified
  hosts, so PR 06 continues to honor `CONTRACT/checkouts.md` `R-2FHV4`, `R-Q2JT9`, `R-QHP63`, and `R-3AJV4`, and add a
  regression test in `wake_tests.rs`.

### Concern checklist answers

- **R-3BX7G: supervisor wire:** no — None of the 10 PRs alter helm-supervisor protocol messages, framing, hello, grid
  stream, direct-agent stream, or stored launches.
- **R-6D400: terminal and agent host wire:** no — None of the 10 PRs touch terminal-host, agent-host, client tags, hello
  negotiation, adoption/replay, snapshots, or checkpoints.
- **R-RDJKN: release site and web:** no — None of the 10 PRs touch get.farhelm.io, farhelm.io, or the feedback endpoint.
- **R-ZM4W8: persisted state:** yes — No schema, file format, or layout changes, and GET /api/templates still reads all
  stored templates from helm.db without calling check_template_shape. PR 08 tightens check_template_shape to reject
  Command templates declaring non-command-declarable agents (Antigravity (ACP), Bash, Zsh), which blocks saving those
  shapes and makes pre-existing stored broken templates of that shape show 'Delete permanently' (no Undo) per
  R-NNAQK/R-95N90 (already un-applicable under R-YHNGN/R-8TXJ4; surfaced to and accepted by the maintainer in
  outcomes.md). Caught by the persisted-state trigger.
- **R-QMPWJ: running sessions:** no — None of the 10 PRs alter hooks, reporter env/assets, CLI flags/output for running
  sessions, or session-held paths.
- **R-C5698: installer and updater layout:** no — None of the 10 PRs touch installer, updater, Mac bundle, or release
  publishing.
- **Older or newer component wire, protocol, persisted format, default, or snapshot fixture:** yes — No wire message,
  protocol version, persisted schema, or snapshot fixture changes; PR 08 tightens check_template_shape for stored
  Command+Antigravity (ACP)/shell templates in helm.db as detailed under R-ZM4W8 (caught by persisted-state trigger).
- **Survival across helm/supervisor/desktop restart or running session after update:** no — No change to what survives a
  restart of the helm, supervisor, or desktop app, or what a running session needs after an update.
- **Installer/updater layout, Mac bundle, or release site:** no — Installer/updater layout, Mac bundle, and release site
  are untouched.
- **CLI surface agents are taught, or what an agent sees in its terminal:** yes — PR 08 rejects Command templates
  declaring Antigravity (ACP), Bash, or Zsh earlier in check_template_shape / write_template_for_agent so invalid
  `farhelm agent template create`/`edit` requests fail before showing an approval card. Command names, flags, and output
  schemas are unchanged; caught by agent_requests and farhelm-proto/src/launch module edges.
- **Outbound connection, credential flow, trust decision, or destructive action:** yes — PRs 04, 05, and 06 modify the
  launcher YOLO confirmation flow ('Start, and don't ask again on this host' writes the host trust setting and
  wakes/launches), and PR 03 modifies Enter handling on withdrawn start rows including Replace with (which deletes the
  source session). Not caught on launcher's own manifest edge because crates/gui/farhelm-gui/src/launcher/CONTRACT.md
  omits destructive-consent (flagged under Manifest honesty as fix in this work).
- **Per-harness or per-provider branch outside AGENTS.md Code rules:** no — PR 02 (custom_agent), PR 08
  (declarable_by_command(), is_shell()), and PR 09 (guarded_flags().is_empty() in permission/words.rs) all use
  exhaustive capability methods in their mapped homes, complying with R-48XTJ.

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
