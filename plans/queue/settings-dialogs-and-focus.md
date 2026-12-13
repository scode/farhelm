# Fix Settings closing, dialogs, Wayland paste spec, and focus-return loose ends

- Repository: `scode/farhelm` (the checkout the executing session runs in; every repository path below is
  repo-relative).
- Plan slug: `settings-dialogs-and-focus`
- Dependencies: none.

## The goal

Execute the 11 triaged review-feedback outcome(s) listed below from `TRIAGE_OUTCOMES.md` in accordance with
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

1. PR 01 (`plan/settings-dialogs-and-focus/01-custom-agent-footer-press`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-custom-agent-footer-press-across-pages.md`
   (`review_feedback_queue/trailing-custom-agent-footer-press-across-pages.md`)
2. PR 02 (`plan/settings-dialogs-and-focus/02-close-wait-reason-scrolled`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-close-wait-reason-scrolled-off.md` (`review_feedback_queue/trailing-close-wait-reason-scrolled-off.md`)
3. PR 03 (`plan/settings-dialogs-and-focus/03-settings-search-selection-reset`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-settings-search-selection-reset-on-registration-push.md`
   (`review_feedback_queue/trailing-settings-search-selection-reset-on-registration-push.md`)
4. PR 04 (`plan/settings-dialogs-and-focus/04-close-question-discard-silent`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-close-question-discard-silent-noop.md`
   (`review_feedback_queue/trailing-close-question-discard-silent-noop.md`)
5. PR 05 (`plan/settings-dialogs-and-focus/05-close-save-closes-over`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-close-save-closes-over-inline-delete-question.md`
   (`review_feedback_queue/trailing-close-save-closes-over-inline-delete-question.md`)
6. PR 06 (`plan/settings-dialogs-and-focus/06-quick-switcher-hint-strip`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-quick-switcher-hint-strip-screen-reader-fragments.md`
   (`review_feedback_queue/trailing-quick-switcher-hint-strip-screen-reader-fragments.md`)
7. PR 07 (`plan/settings-dialogs-and-focus/07-rename-dialog-no-escaped`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-rename-dialog-no-escaped-title-view.md`
   (`review_feedback_queue/trailing-rename-dialog-no-escaped-title-view.md`)
8. PR 08 (`plan/settings-dialogs-and-focus/08-welcome-dialog-advertises-inert`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-welcome-dialog-advertises-inert-cmd-n.md`
   (`review_feedback_queue/trailing-welcome-dialog-advertises-inert-cmd-n.md`)
9. PR 09 (`plan/settings-dialogs-and-focus/09-wayland-submit-overtakes-field`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-wayland-submit-overtakes-field-paste.md`
   (`review_feedback_queue/trailing-wayland-submit-overtakes-field-paste.md`)
10. PR 10 (`plan/settings-dialogs-and-focus/10-quiet-hours-search-result`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-quiet-hours-search-result-lands-at-top.md`
    (`review_feedback_queue/trailing-quiet-hours-search-result-lands-at-top.md`)
11. PR 11 (`plan/settings-dialogs-and-focus/11-focus-return-change-loose`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-focus-return-change-loose-ends.md` (`review_feedback_queue/trailing-focus-return-change-loose-ends.md`)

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
- **Approved product-rule and approval-gated rule edits:** Maintainer approved all 11 proposed rule edit(s) recorded in
  `## Spec compliance` verbatim as shown on the planning questions page.

### Plan-specific settled design and scope decisions (maintainer submission, 2026-12-13)

- **Where should keyboard focus go when you cancel a bulk Stop or Delete prompt from the marked-sessions bar?** Settled
  choice: Follow the general focus-return rule (return focus to where it was before opening) Context: Farhelm's general
  focus rule says closing any prompt returns focus to wherever it was before opening. Today, cancelling a bulk Stop or
  Delete confirmation from the marked-sessions bar always jumps focus to the bar's overflow menu button.
- **Where should keyboard focus go when you choose Keep editing or press Escape on the Templates unsaved-changes
  prompt?** Settled choice: Return focus to the editor field you were in, falling back to the Name field only if focus
  had left the editor Context: Today this always sends focus to the template's Name field, even if you were editing
  another field. If both this prompt and the bulk prompt above follow the general focus-return rule unconditionally,
  Farhelm can also delete its special-case focus-override machinery.

### Settled triage outcomes (verbatim from `TRIAGE_OUTCOMES.md`)

The entries below preserve the maintainer's triage decisions and completion criteria verbatim so the executor and
independent reviewers can check every implementation choice against the original record.

#### PR 01: `trailing-custom-agent-footer-press-across-pages.md`

- Outcome: `fix code`.
- Assessment: Confirmed from source at 04a8d5a6 (not runtime-executed). SettingsDialog::render
  (crates/gui/farhelm-gui/src/settings.rs:1894-1896) routes custom agent pages and Add custom agent to
  custom_agents::Editor::footer instead of page_answers. custom_agents::Editor::footer
  (crates/gui/farhelm-gui/src/settings/custom_agents.rs:720-791) assigns fixed element IDs "custom-agent-delete" (:744),
  "custom-agent-discard" (:757), and "custom-agent-save" (:769) across every custom agent page, with no
  ActionFrame/prompt::when_shown check, and renders them into DialogFrame::footer_actions
  (crates/gui/farhelm-gui/src/components/dialog.rs:571-577), whose ancestors use only dialog-level IDs ("settings").
  Regular Settings pages avoid this via section-keyed IDs ("settings-footer-save-{key}" /
  "settings-footer-discard-{key}") and self.page_frame.capture(...) in
  crates/gui/farhelm-gui/src/settings/editing.rs:606-645 (verified by a_press_held_across_a_page_change_saves_nothing in
  settings/tests.rs:935-971). Runtime GPUI global element-ID collision for custom agent footers is strongly supported by
  identical DialogFrame ancestry but not executed. Relevant rules: R-G9KB0 (CONTRACT/helm-connection.md), R-DT3YT and
  R-TS3VJ (crates/gui/farhelm-gui/src/prompt/CONTRACT.md), and R-2JC9M
  (crates/gui/farhelm-gui/src/settings/INTERNALS.md).
- Decision: Accepted Q1 per-item recommendation (`fix code`: The same protection is already built and tested for every
  other Settings page footer, and extending it to custom agent footers is a small, clean consistency fix.) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Scope custom agent editor footer button IDs (Delete, Discard, Save) by section/registration key
  so a pointer press started on one custom agent page cannot complete on another, and bind Save and Discard to a
  presented action snapshot (matching editing.rs::page_answers and R-2JC9M/R-TS3VJ). Update R-2JC9M if needed to cover
  custom agent footers, and add a regression test mirroring a_press_held_across_a_page_change_saves_nothing across two
  custom agent pages. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that
  plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 02: `trailing-close-wait-reason-scrolled-off.md`

- Outcome: `fix code`.
- Assessment: Confirmed from source at 04a8d5a6 across all three bundled routes. (1) Switch refusal below the fold
  (g03/f4): close_settled (crates/gui/farhelm-gui/src/settings/editing.rs:1078-1086) calls reveal_save_failure -> show
  (crates/gui/farhelm-gui/src/settings.rs:1002-1007), which resets page_scroll to (0, 0), and then
  scroll_to_close_refusal (editing.rs:837-846), which acts only for Section::Notifications ntfy errors. On Checkouts,
  checkouts.rs:110-119 draws SPARE_ERROR_ID below SPARE_DOCS_ID, which
  the_tallest_sections_last_line_clears_the_footer_scrolled_to_the_end (settings/tests.rs:5375-5384) already confirms
  starts below the visible body at 720x560. (2) Notifications wrong-scroll (g02/f2): when a Sounds switch near the top
  of Notifications is refused during a waiting close, switch_settled records CloseRefusal::page(Section::Notifications)
  (settings.rs:1292-1295), and scroll_to_close_refusal checks alerts.save_refused() || alerts.test_failed()
  (ntfy.rs:789-797) without checking which refusal stopped the close; if an older failed Send test or ntfy refusal is
  still present, render (settings.rs:1851-1853) scrolls to the bottom, moving the Sounds switch error out of view. (3)
  Credentials Close & Save with missed hosts (g01/f3): show_delivery_reports (editing.rs:856-863) resets page_scroll to
  (0, 0), and overview (credentials.rs:608-620) draws credentials-undelivered-0 at the top, but
  Credentials::close_editor (credentials.rs:442-459) calls focus::focus_after_editor_close(&self.add[group.0], ...) with
  the Save dispatch mark; when the window is too short for both the top report and the Add button, revealing the focused
  Add button overrides the scroll reset (explicitly admitted in settings/credential_tests.rs:282-284). Not fully covered
  by FILTER.md "Dialog explanations out of view but reachable by scrolling" because route (2) actively scrolls away to
  an unrelated error and routes (1)/(3) hide the entire close-stop reason at an ordinary 560px height rather than only
  part of an unusually large explanation. Relevant rules: R-NR1D5, R-MBG7X (CONTRACT/settings-and-preferences.md),
  R-FCTN5 (crates/gui/farhelm-gui/src/settings/INTERNALS.md).
- Decision: Accepted Q1 per-item recommendation (`fix code`: When Settings refuses to close, hiding the reason
  off-screen—or actively scrolling away from it to an unrelated older error—makes Escape or Close appear broken, and all
  three routes share one clean fix in Settings' close-reveal handling.) on the 2026-12-12 triage page (submission 1).
  The maintainer requires an actual-complexity gate.
- Completion criteria: Record the specific refused control/form in CloseRefusal so scroll_to_close_refusal scrolls to
  the actual refusal that stopped the close (covering switches below the fold like Checkouts' spare switch and avoiding
  scrolling away from Notifications' Sounds switches when an older ntfy error exists). When a closing save shows
  Credentials delivery reports, prevent close_editor's focus move to the Add button from scrolling the top missed-host
  report out of view. Add short-window (e.g. 720x560) regression tests asserting shows_whole for each route. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 03: `trailing-settings-search-selection-reset-on-registration-push.md`

- Outcome: `fix code`.
- Assessment: Confirmed from source at 04a8d5a6. SettingsDialog::render (crates/gui/farhelm-gui/src/settings.rs:1843)
  calls self.search.refresh_custom_catalog(cx) every frame. Search::refresh_custom_catalog
  (crates/gui/farhelm-gui/src/settings/search.rs:653-657) calls self.match_current_query(cx) whenever
  self.update_custom_entries(cx) (:660-694) reports any change in custom agent entries (comparing full Entry structs
  including display name, ID, and command) or when current_store is temporarily None. match_current_query (:709-727)
  unconditionally resets self.selected = 0 and self.scroll.scroll_to_item(0). Consequently, an external custom agent
  change resets the highlighted search result and scroll position even when the query matches no custom agents at all,
  and Enter (open_search_result, settings.rs:1206-1212) opens result 0. Not covered by FILTER.md "Rare, self-correcting
  glitches" because the lost selection does not self-correct on refresh. Relevant rules: R-2KR14
  (CONTRACT/settings-and-preferences.md), R-5NHH8 (CONTRACT/helm-connection.md).
- Decision: Accepted Q3 per-item recommendation (`fix code`: Preserving the selected result by identity when the catalog
  refreshes is roughly ten lines of code and matches the existing intent of keeping open searches stable across
  redraws.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In Search::refresh_custom_catalog (crates/gui/farhelm-gui/src/settings/search.rs), preserve the
  selected entry's identity (section and id) across catalog updates when that entry still appears in the recomputed
  matches, avoiding an unnecessary scroll reset, and fall back to index 0 only if the selected entry disappeared. Add a
  regression test verifying an unrelated custom-agent update preserves the highlighted search result. If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 04: `trailing-close-question-discard-silent-noop.md`

- Outcome: `fix code`.
- Assessment: Partly correct at 04a8d5a6. The silent-Discard behavior is still present in
  crates/gui/farhelm-gui/src/settings/editing.rs:967-977: the Discard alternative closes Settings only when every live
  edit is Dirty and permitted by an approval captured when the close question opened; otherwise it returns silently
  without closing Settings, showing a message, or switching to the changed page. By contrast, Save's advance_loop
  (editing.rs:693-698) calls reveal_save_failure(next.section()) for unpermitted drafts. However, one of the three
  example async triggers in the report—the Codex auth.json native file picker—was removed in commit 38a6c2c35 (#5218,
  noted in settings/credentials/editor.rs:5-6). The other two async triggers still exist on main: a custom agent catalog
  push removing a dirty custom agent flips removed in custom_agents.rs:216-218, changing Editor::edit_revision
  (:383-385); and an in-flight ntfy read answering can change stored.token_set, flipping token_will_clear() in
  NtfyAlerts::edit_revision (ntfy.rs:779-781). Relevant rule: R-7HPJ6 (CONTRACT/settings-and-preferences.md:376-381)
  requires changed drafts to stay in Settings for a fresh action, but does not specify silence.
- Decision: Accepted Q3 per-item recommendation (`fix code`: Revealing the changed page on a declined Discard is a tiny
  change that makes Discard consistent with Save and removes a confusing silent no-op.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In the Settings close question's Discard handler
  (crates/gui/farhelm-gui/src/settings/editing.rs), when an edit is no longer permitted by the captured approvals,
  reveal the first unpermitted draft's section (matching Save's advance_loop behavior) so the user sees which page
  changed instead of a silent no-op; optionally show a brief notice if appropriate. Add a regression test using one of
  the still-live async routes (e.g. a custom agent deleted externally while the close question is open). If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 05: `trailing-close-save-closes-over-inline-delete-question.md`

- Outcome: `fix spec+code`.
- Assessment: Partly correct at 04a8d5a6. The primary defect is confirmed: finish_close
  (crates/gui/farhelm-gui/src/settings/editing.rs:866-872) checks only !layers::has_interactive_child(layer, window,
  cx), and layers::has_interactive_child (crates/gui/farhelm-gui/src/layers.rs:1825-1833) inspects only LayerStack
  children. The leftover Tensorlake sandbox Delete question (settings/tensorlake_sandboxes.rs:345) and leftover Podman
  container Delete question (settings/containers.rs:312) both use prompt::ask_inline, which is explicitly not a layer
  (R-4F46F, prompt/CONTRACT.md:270-279), and neither checks save_loop while Settings remains interactive during a
  pending close-Save. Thus when the close-Save completes, finish_close dismisses an open inline leftover Delete question
  unanswered (and if Delete was already confirmed and is in flight, closing Settings drops its in-dialog error line;
  reopening reloads leftovers). Two secondary items in the report do not hold on main: (1) the Codex login editor's
  native file chooser was removed in 38a6c2c35 (#5218), and (2) the recipe editor's inline Delete confirmation
  (settings/recipes/editor/leaving.rs:245) is explicitly excluded from holding Settings open by R-T2QB1
  (CONTRACT/settings-and-preferences.md:391-399). R-56SP9 (:383-389) currently names only "a dialog or menu opened from
  Settings", so extending it to inline leftover questions requires a spec+code update.
- Decision: Accepted Q3 per-item recommendation (`fix spec+code`: The existing rule was added specifically so a newer
  confirmation is not swept away by an older closing save, and checking the two leftover lists' inline confirmations is
  a small extension that keeps the behavior consistent.) on the 2026-12-12 triage page (submission 1). The maintainer
  requires an actual-complexity gate.
- Completion criteria: Update R-56SP9 in CONTRACT/settings-and-preferences.md to state that an open inline Delete
  confirmation (or pending leftover delete) in the Tensorlake or Containers leftover lists also keeps Settings open when
  a closing save finishes, while preserving R-T2QB1's exclusion for a form's own footer Delete confirmation. Update
  SettingsDialog::finish_close (crates/gui/farhelm-gui/src/settings/editing.rs) to check those inline questions/deletes
  and add a regression test. If execution reveals significant complexity the plan didn’t anticipate, use `queue block`
  on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index
  entry.
- Execution: pending.

#### PR 06: `trailing-quick-switcher-hint-strip-screen-reader-fragments.md`

- Outcome: `fix code`.
- Assessment: Confirmed from source at 04a8d5a6. header_hints
  (crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:1295-1337) builds div().id("quick-switcher-hints") with no
  Role and no aria_label; its children are separate key_chip/div fragments plus an unnamed
  command_glyph(Icon::BoltFilled, ...) SVG in Mode::Templates. Immediately below, footer_hints
  (quick_switcher.rs:1340-1367) uses .role(Role::Label).aria_label(format!("Up and Down to move, Enter to {enter},
  Escape to close")). Grep of crates/gui/farhelm-gui/src/session_list/ confirms no test asserts the role or accessible
  label of either quick-switcher-hints or quick-switcher-footer-keys (tests only check absence of quick-switcher-hints
  when a query is non-empty). Relevant rule: R-R6TZG (CONTRACT/keyboard-focus.md:161-169, covering consent, warning, and
  status text). Actual screen-reader voicing was not observed.
- Decision: Accepted Q3 per-item recommendation (`fix code`: The footer hint strip in the very same dialog already uses
  this exact pattern, and applying it to the header hint strip—which teaches the hidden template-search and new-session
  commands—takes only a few lines plus a test.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Add Role::Label and a clear single-sentence aria_label for each mode (Sessions and Templates) to
  header_hints (quick-switcher-hints) in crates/gui/farhelm-gui/src/session_list/quick_switcher.rs, matching
  footer_hints, and add regression assertions checking the accessible labels of both quick-switcher-hints and
  quick-switcher-footer-keys. If execution reveals significant complexity the plan didn’t anticipate, use `queue block`
  on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index
  entry.
- Execution: pending.

#### PR 07: `trailing-rename-dialog-no-escaped-title-view.md`

- Outcome: `fix spec+code`.
- Assessment: Confirmed from source at 04a8d5a6. crates/gui/farhelm-gui/src/session_list/rename.rs:540-650 renders only
  the raw-seeded TextInput ("rename-title"), session_context (agent, host, directory, status—no title), and
  unavailability/refusal notices; no escaped rendering of the current title appears anywhere in the dialog. Neither
  Farhelm nor GPUI Kit's text input escapes invisible/bidi characters in the editing field. Spec tension: R-07RYQ
  (CONTRACT/security.md:380-395) requires host-supplied text to be escaped "wherever the text appears" (with raw PTY
  output as the only listed exception, and R-C4JRZ in CONTRACT/session-creation.md showing comparable protection for
  invisible characters in template prompts), while R-3K9DF (crates/gui/farhelm-gui/src/components/CONTRACT.md:160-179)
  states host text yields its raw value for editing and operations (with only the direct-agent composer slash-command
  exception), and R-HT9A2 (CONTRACT/sessions-lifecycle.md:234-240) describes the current Rename layout without a
  separate current-title line. Platform font shaping of specific invisible/bidi code points was not observed live.
- Decision: Accepted Q3 per-item recommendation (`fix spec+code`: Showing an escaped current-title line only when the
  title actually contains invisible or directional characters preserves the clean layout for ordinary titles while
  honoring the rule that hidden host-supplied characters never go unseen.) on the 2026-12-12 triage page (submission 1).
  The maintainer requires an actual-complexity gate.
- Completion criteria: Restore an escaped view of the current title in the Rename dialog
  (crates/gui/farhelm-gui/src/session_list/rename.rs) whenever escaping changes it (so ordinary titles stay uncluttered
  while titles carrying invisible or direction-changing characters stay visibly disclosed), update R-HT9A2
  (CONTRACT/sessions-lifecycle.md) to reflect that conditional escaped line, and add a regression test with a title
  containing U+200B / U+202E. If execution reveals significant complexity the plan didn’t anticipate, use `queue block`
  on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index
  entry.
- Execution: pending.

#### PR 08: `trailing-welcome-dialog-advertises-inert-cmd-n.md`

- Outcome: `fix code`.
- Assessment: Confirmed from source at 04a8d5a6. WelcomeContent::render_at
  (crates/gui/farhelm-gui/src/welcome/content.rs:65-95) unconditionally draws NEW_SESSION_SHORTCUT_NAME ("⌘N" on macOS)
  as a key chip on the "Start a session" button for both the empty main pane (dialog == None) and the Welcome modal
  dialog (dialog == Some(...)). Pressing Cmd+N invokes NewSession -> session_list::open_new ->
  launcher::entry::open_with (crates/gui/farhelm-gui/src/launcher/entry.rs:139), which returns false whenever
  layers::focus_layer_open(window, cx) is true—always true while Welcome is open. R-Y8HCE
  (CONTRACT/feedback-announcements-help.md:166-175) explicitly states "Global chords stay inactive while it is open." It
  does not state whether the button's ⌘N chip should appear inside the dialog.
- Decision: Accepted Q3 per-item recommendation (`fix code`: Other dialogs in the app use key badges on buttons to show
  keys that actually activate that button inside the dialog; hiding the inert ⌘N badge when rendered as a modal is a
  trivial fix that avoids teaching a non-working shortcut.) on the 2026-12-12 triage page (submission 1). The maintainer
  requires an actual-complexity gate.
- Completion criteria: In WelcomeContent::render_at (crates/gui/farhelm-gui/src/welcome/content.rs), omit the ⌘N key
  chip when rendering inside the Welcome dialog (dialog.is_some())—or replace it with the Return key chip if
  preferred—so the dialog does not advertise an inactive global shortcut. Keep the ⌘N chip in the empty main pane and
  add a test verifying the Welcome dialog does not show the inactive shortcut chip. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 09: `trailing-wayland-submit-overtakes-field-paste.md`

- Outcome: `fix spec`.
- Assessment: Confirmed from source at 04a8d5a6 for the mechanism; real-world frequency with a responsive clipboard
  owner was not measured. Clipboard::read (vendor/gpui-pre-linux/src/linux/wayland/clipboard.rs:689-699) returns None
  for another application's clipboard selection, forcing GPUI Kit's text input onto its async read_async background-pipe
  path. TextInput (crates/gui/farhelm-gui/src/components/text_input.rs:592-596) emits TextInputEvent::Submitted
  immediately on InputEvent::PressEnter without checking for or awaiting an in-flight paste. SignInForm
  (crates/gui/farhelm-gui/src/sign_in_form.rs:43-49, 84-149) immediately reads field.text(cx), submits the pre-paste
  value, and marks the field read-only so the arriving paste is dropped. R-5W6NH (CONTRACT/terminal-links.md:34-35,
  177-182) states in summary "On Wayland, keys typed during a paste fetch may arrive before the pasted text, and a
  text-field paste is dropped if the field is edited or left first (accepted)" and in detail lists typing, cursor move,
  leaving, or pasting again, without explicitly naming Enter/submit overtaking a paste.
- Decision: Accepted Q3 per-item recommendation (`fix spec`: The async paste lives inside the third-party text-input
  library and exists specifically so slow Wayland clipboard owners cannot freeze the desktop app; spelling out submit
  alongside the already-accepted key-ordering rule is much simpler unless real-world password-manager pastes are
  observed failing.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Clarify R-5W6NH (CONTRACT/terminal-links.md) to state explicitly that pressing Enter or
  submitting a form while a Wayland text-field paste is still being fetched can overtake the paste and submit the prior
  text (dropping the late paste if the field becomes read-only or closes), matching the existing accepted key-ordering
  tradeoff for Wayland responsiveness (R-4YZ96). Remove the feedback file and its index entry.
- Execution: pending.

#### PR 10: `trailing-quiet-hours-search-result-lands-at-top.md`

- Outcome: `fix code`.
- Assessment: Confirmed from source at 04a8d5a6 and clearly settled by R-2KR14. CONTRACT/settings-and-preferences.md
  R-2KR14 states: "A click or Enter on a search result opens it and reveals its control, or the top of its section for a
  choice group or help entry" (no open-question). In crates/gui/farhelm-gui/src/settings/search.rs:511-524, the two
  quiet-hours hour entries (ntfy::QUIET_START_ID and ntfy::QUIET_END_ID) are given Target::Top.
  SettingsDialog::search_target (crates/gui/farhelm-gui/src/settings.rs:1144) maps Target::Top => None, so
  open_search_target (:1226-1231) resets page_scroll to (0, 0) and returns focus to the search field instead of
  revealing the Start/End dropdowns at the bottom of the ntfy card. Both controls are single focusable Select widgets
  with Role::ComboBox (settings/ntfy.rs:1055-1078), not choice groups, and components/select.rs:257 already provides
  Select::focus(&FocusHandle). SettingsDialog::show (settings.rs:1021) already observes self.ntfy for
  finish_handover(cx), so adding FocusHandles on NtfyAlerts and a Target variant (matching Target::NtfySwitch) directly
  fulfills R-2KR14 with no design choice or spec change. Basis: Clearly settled under R-2KR14
  (CONTRACT/settings-and-preferences.md:70-71): "A click or Enter on a search result opens it and reveals its control,
  or the top of its section for a choice group or help entry" (no open-question). Current code contradicts this by
  assigning Target::Top to the two focusable Select controls QUIET_START_ID and QUIET_END_ID (search.rs:511-524), and
  the fix follows directly using existing Select::focus (components/select.rs:257) and NtfyAlerts handover wiring
  (settings.rs:1021, 1231-1244) without changing any spec rule or overturning any deliberate code choice.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: Give the quiet-hours Start and End Select controls in NtfyAlerts
  (crates/gui/farhelm-gui/src/settings/ntfy.rs) their own FocusHandles via Select::focus, expose them through a search
  target in crates/gui/farhelm-gui/src/settings/search.rs and SettingsDialog::search_target/open_search_target
  (crates/gui/farhelm-gui/src/settings.rs, including handover while the ntfy form is loading/locked, matching
  Target::NtfySwitch), and add a search test verifying that opening "night" / "23:00" (Quiet hours start / end) focuses
  and reveals the corresponding Select control. Size gate: block and return to the maintainer if the total diff (code,
  tests, and docs, excluding TRIAGE_OUTCOMES.md, queue removal, and changelog fragment) exceeds about 100 lines. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 11: `trailing-focus-return-change-loose-ends.md`

- Outcome: `fix spec+code`.
- Assessment: Confirmed against main (04a8d5a6): all 9 reviewer findings (10 sections including the commissioner note on
  R-RDWSH) from trailing-focus-return-change-loose-ends.md (post-#5208 / commit 182bf603e2) still hold; 0 are fixed on
  main and 0 are covered by BUGS.md, FILTER.md, TODO.md Planned, or any plan in plans/queue/ (including
  visible-control-actions.md). Verified sub-items (9/9 + 1 commissioner note still hold): 1. [c19/f4, behavior+spec]
  Marked bar bulk Stop/Delete question: crates/gui/farhelm-gui/src/session_list/bulk.rs:936-961 (bar_question_return ->
  ask_bulk -> Question::returns_to -> prompt.rs:608-615 ReturnTo::Always) unconditionally returns focus to the bar's ⋯
  (or action button when no ⋯ is drawn) via focus.rs:1871-1879. Commit 182bf603e2 deliberately retained this ("The bulk
  question keeps returning to the marked bar's menu (R-0Q647)"), but CONTRACT/keyboard-focus.md R-DK175 (lines 90-91,
  458-470) allows no exception and R-ZQNZD (lines 15-16, 134-138) makes crates/gui/farhelm-gui/src/prompt/CONTRACT.md
  R-0Q647 (lines 80-81, 345-352) yield, and R-0Q647 states no rationale. 2. [c09/f4, behavior+spec] Templates editor
  save-before-leaving question: crates/gui/farhelm-gui/src/templates/dialog.rs:558-590 (ask_leave) calls
  Question::returns_to(name) -> ReturnTo::Always(name), so Keep editing / Escape always focuses the Name field even when
  departing from Model/Command via Escape or macOS click. Neither CONTRACT/templates.md R-W310D (lines 80-81, 363-373)
  nor crates/gui/farhelm-gui/src/templates/INTERNALS.md R-1AB5B (lines 129-130, 563-567) records this exception to
  R-DK175. Minor correction to reviewer's side claim: templates/leave_tests.rs:86-137
  (every_departure_from_an_unsaved_draft_asks_first) actually departs from non-name controls (row click, New, Duplicate,
  Close under Linux click rule, after clicking a model suggestion) before asserting name_focused(cx), so returning to
  Name from outside-editor clicks was deliberately tested, whereas departing via Escape from a non-name editor field is
  untested and unstated. 3. [p07/f4 + commissioner note m02/f2, spec] CONTRACT/keyboard-focus.md R-M8STH (lines 77-78,
  410-413) and CONTRACT/session-view.md R-RDWSH (lines 119-120, 493-496) state Escape on session-header questions
  returns focus to the terminal (implemented via ReturnTo::HomeOnEscape in session_pane/header.rs:967 and
  focus.rs:1823-1828), even when the header button held focus, without cross-referencing R-DK175 as an exception (and
  R-DK175 does not mention R-M8STH). 4. [c09/f1, spec] CONTRACT/session-view.md R-RGF7Y (lines 47-48, 251-254) still
  says Add a remote host and Send feedback "get focus back when the dialog closes", contradicting
  welcome/content.rs:106-126 -> hosts/add.rs:371 & feedback.rs:174 (ReturnTo::Control) + focus.rs:1864-1868 under macOS
  clicks (R-DK175, R-4DGJ9). 5. [c19/f2, spec+comments] CONTRACT/session-status-row.md R-HHT6W (lines 32-33, 249-258)
  and crates/gui/farhelm-gui/src/session_list/pins.rs:23-25, 367-369 still state an accepted Move keeps focus on the
  row's menu button, whereas close_menu uses ReturnTo::Control(button) (session_list/menu.rs:514), so macOS clicks and
  right-clicks return focus where it was before opening per R-DK175. 6. [c09/f2, test+comment]
  crates/gui/farhelm-gui/src/focus_tests.rs:3742-3780
  (a_dialog_naming_a_control_no_longer_drawn_returns_focus_to_its_opener) uses open_naming (ReturnTo::Control, line
  3438) with focus on `elsewhere` rather than `named`, so focus.rs:1864-1868 short-circuits before the drawn check at
  lines 1871-1879. No test exercises ReturnTo::Always when its named control stops drawing (prompt_tests.rs only calls
  returns_to at lines 1298 and 3446 with drawn/inline controls), contradicting prompt_tests.rs:1217-1218. 7. [c09/f3,
  comments] Four stale comments remain: rail_notices.rs:24-25 ("Escape, the bell and Close return focus to the bell"),
  rail_notices.rs:908-909 ("return focus to the bell when the feedback dialog closes"), welcome/content.rs:43 ("The host
  and feedback dialogs each return to the link that opened them"), and session_pane/header.rs:28-30, 35-36 (caret menu
  and launcher focus return). 8. [c19/f1, comments] Seven stale comments remain: hosts/menu.rs:126-128, 450, 537-538,
  565; session_list/menu.rs:200-205 (Opening::Button vs Context); session_list/rename.rs:96; and
  session_list/host_rail/avatar_menu_tests.rs:2 ("Escape returns focus to the avatar", contradicting lines 62-66,
  92-94). 9. [r08/f4, comments] Two comments retain R-TB8SP's old caret wording: session_pane/header_tests.rs:1958
  (shifted from 1903; quotes "Cancelling Restart with returns to that persistent caret") and
  session_pane/header.rs:28-29 (same site as c09/f3 item 4). 10. [c09/f5, comment citation]
  crates/gui/farhelm-gui/src/notices_bell.rs:27 still cites R-B3WX3 for the session row's notification bell list;
  R-B3WX3 (CONTRACT/notifications-notices.md:119-120, 463-467) governs rail-bell session ceiling notices' Send feedback
  dialog (rail_notices.rs:910), whereas R-0NJM3 (lines 68-69, 323-325) plus R-DK175 govern closing the session bell's
  list.
- Decision: Accepted Q3 per-item recommendation (`fix spec+code`: All nine findings are real leftovers from the
  focus-return change and are small to resolve together. A combined spec-and-code pass lets you settle the two
  behavioral exceptions explicitly (deciding whether the bulk prompt and Templates leave prompt should follow the
  general focus-return rule or be documented as exceptions), bring the stale spec rules and comments back in line, and
  restore test coverage for the disappeared-control fallback.) on the 2026-12-12 triage page (submission 1). The
  maintainer requires an actual-complexity gate.
- Completion criteria: 1. Settle the two ReturnTo::Always confirmation behaviors per the maintainer's decision: - Bulk
  Stop/Delete from the marked bar (session_list/bulk.rs, prompt/CONTRACT.md R-0Q647, CONTRACT/keyboard-focus.md
  R-DK175/R-ZQNZD): either change to return focus where it was before opening (rewording R-0Q647) or explicitly document
  R-0Q647 as a reasoned exception in CONTRACT/keyboard-focus.md and R-0Q647. - Templates editor leave question
  (templates/dialog.rs, CONTRACT/templates.md R-W310D, templates/INTERNALS.md R-1AB5B, CONTRACT/keyboard-focus.md
  R-DK175): either return focus to the opener when it is still inside the editor (falling back to the Name field only
  when the opener left the editor, e.g., another row or Close on Linux) and add regression coverage for Escape from a
  non-name field, or document the Name-field return as an explicit reasoned exception. 2. Cross-reference
  CONTRACT/keyboard-focus.md R-M8STH and CONTRACT/session-view.md R-RDWSH with R-DK175 so Escape-to-terminal on
  session-header questions is an explicit exception. 3. Reword CONTRACT/session-view.md R-RGF7Y and
  CONTRACT/session-status-row.md R-HHT6W (and session_list/pins.rs comments) to defer to R-DK175 (returning to the link
  / row menu button only if it held focus). 4. Repair
  crates/gui/farhelm-gui/src/focus_tests.rs::a_dialog_naming_a_control_no_longer_drawn_returns_focus_to_its_opener (or
  add a dedicated ReturnTo::Always test) so the undrawn-control fallback at focus.rs:1871-1879 is actually exercised,
  and keep prompt_tests.rs:1217-1218 accurate. 5. Update stale focus-return comments in rail_notices.rs (lines 24-25,
  908-909), welcome/content.rs (line 43), session_pane/header.rs (lines 28-30, 35-36), session_pane/header_tests.rs
  (line 1958), hosts/menu.rs (lines 126-128, 450, 537-538, 565), session_list/menu.rs (lines 200-205),
  session_list/rename.rs (line 96), and session_list/host_rail/avatar_menu_tests.rs (line 2). 6. Replace the wrong
  R-B3WX3 citation in notices_bell.rs:27 with R-0NJM3 (or R-DK175 alone), and optionally cite R-B3WX3 on
  rail_notices.rs::feedback_notice_entry. 7. Run `python3 -B scripts/spec-for check` and focused GUI
  focus/prompt/templates tests for any code or test edits. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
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

Reviewed all 11 PRs in `settings-dialogs-and-focus` against `outcomes.md` and the checkout. Both PR 11
(`trailing-focus-return-change-loose-ends.md`) focus-return choices are now settled (marked-bar bulk Stop/Delete drops
`Question::returns_to` to follow `R-DK175`, while Templates' unsaved-changes leave prompt returns to where focus was
inside the editor or falls back to Name via `ReturnTo::Always(name)` when focus was outside the editor, recorded as an
explicit second exception in `R-DK175`). Across the PRs, the review identifies concrete reuse and simplification
constraints—most notably hosting PR 01's `ActionFrame` on `SettingsDialog` rather than `Editor`, using `CloseRefusal` +
top/bottom `page_scroll` and gating `Credentials::close_editor` focus instead of new scroll/focus subsystems in PR 02,
checking leftover inline deletes in `finish_loop` rather than `finish_close` in PR 05 to avoid breaking Close->Discard,
reusing `RenameEditor::current`'s precomputed `HostText` presentation in PR 07, and omitting the shortcut chip without
adding a Return chip in PR 08.

PR 01: Keep custom_agents::Editor::footer separate from editing.rs::page_answers (different contracts: Delete, inline
Delete question, always-shown buttons, Register again), but reuse Section::key() (settings.rs:693) for scoped IDs
custom-agent-{delete,discard,save}-{key} and reuse prompt::ActionFrame + custom_agents::Editor::edit_revision(cx). Host
the ActionFrame on SettingsDialog (sibling to page_frame, cleared when not drawn or confirming) so A->B->A switches
cannot reuse a stale shown=true snapshot. Update R-2JC9M in settings/INTERNALS.md and section-scoped IDs + held-press
regression test in settings/tests.rs.

PR 02: Avoid a new element-bounds scroll registry; extend editing::CloseRefusal (settings/editing.rs:445) to record the
refused Edit or control ID (from toggle_configured, save_choice, turn_tunnels_off, tunnel Allow, and tensorlake_section)
and replace scroll_to_ntfy_refusal: bool with Option<CloseScroll> (Top/Bottom) over existing page_scroll (Bottom for
Edit::Alerts, checkouts::SPARE_ID, tensorlake::ASK_ID, Edit::FileTypes; explicit Top reset for top-of-page refusals like
Notifications Sounds even when self.shown == section). For Credentials missed hosts, skip
focus::focus_after_editor_close(&self.add[group.0], ...) in Credentials::close_editor (settings/credentials.rs:457) when
!undelivered.is_empty() instead of adding new focus.rs APIs. Add 720x560 shows_whole tests in settings/tests.rs and
credential_tests.rs.

PR 03: In Search::refresh_custom_catalog (settings/search.rs:653), snapshot the selected entry's (section, id) before
update_custom_entries, recompute matches, restore self.selected without calling scroll.scroll_to_item(0) if still
present, and fall back to 0 + scroll_to_item(0) only if removed; keep Search::edited resetting to 0. Add regression test
in settings/search/tests.rs.

PR 04: In ask_to_close's Discard alternative (settings/editing.rs:967-977), find the first non-Dirty or unpermitted edit
and call existing dialog.reveal_edit_failure(&edit, window, cx). Do not add a new transient notice banner (matching
Save's advance_loop). Add regression test in settings/tests.rs.

PR 05: Keep inline leftover questions out of LayerStack/prompt.rs (R-4F46F, R-T2QB1); expose read-only delete_active(cx)
(deleting || question.is_some_and(Inline::is_open)) on settings/tensorlake_sandboxes.rs (forwarded by
settings/tensorlake.rs) and settings/containers.rs. Check !self.leftover_delete_active(cx) in
SettingsDialog::finish_loop (settings/editing.rs:772), not inside finish_close, so Close -> Discard is not blocked by a
pre-existing inline Delete confirmation. Update R-56SP9 in CONTRACT/settings-and-preferences.md and add regression
coverage in settings/tensorlake_sandbox_tests.rs or credential_tests.rs.

PR 06: In session_list/quick_switcher.rs::header_hints (:1295-1337), mirror footer_hints (:1352-1357) with
.role(Role::Label).aria_label(...) for Mode::Sessions and Mode::Templates using QUICK_LAUNCH_SHORTCUT_NAME and
templates::number_key_name. Assert accessible labels for both strips in quick_switcher tests.

PR 07: Reuse RenameEditor::current: HostText (session_list/rename.rs:389) and HostText's precomputed presentation
(host_text.rs:88-101): add a 3-line HostText::is_escaped(&self) -> bool (presentation != raw) and render a conditional
HostSentence("rename-current-title") inside RenameEditor's existing body when is_escaped() is true, updating has_body so
ordinary titles keep frame.without_body(). Update R-HT9A2 in CONTRACT/sessions-lifecycle.md and add U+200B/U+202E +
ordinary-title tests in session_list/rename/tests.rs.

PR 08: In welcome/content.rs::render_at (:92-94), omit NEW_SESSION_SHORTCUT_NAME when dialog.is_some() (do not add a
Return chip because WelcomeDialog has main_action: None). Add test in welcome/tests.rs.

PR 09: Spec-only update to R-5W6NH (summary + detail) in CONTRACT/terminal-links.md; validate with scripts/spec-for
check and skip runtime tests.

PR 10: Add quiet_start_focus and quiet_end_focus FocusHandles to NtfyAlerts (settings/ntfy.rs) wired through existing
Select::focus (components/select.rs:257) and exposed via QuietHour::{Start, End} + quiet_hour_focus gated on
!self.locked() (matching search_focus). Wire Target::NtfyQuietHour in settings/search.rs and
settings.rs::search_target + open_search_target handover (already observing self.ntfy at :1021). Add tests in
settings/search/tests.rs.

PR 11: Implement the two settled PR 11 choices: in `session_list/bulk.rs`, drop `bar_question_return` /
`Question::returns_to` so dismissing bulk Stop/Delete follows `R-DK175` (while confirming still focuses the marked count
per `R-WDCMN`); in `templates/dialog.rs::ask_leave`, use `ReturnTo::Opener` when focus was inside the editor and keep
`Question::returns_to(name)` (`ReturnTo::Always(name)`) solely when focus was outside the editor (using a non-tab-stop
container `FocusHandle` on `templates/editor.rs` via `focus::track`, never `.track_focus` and never `.tab_stop(true)`).
Because `templates/dialog.rs` retains `ReturnTo::Always`, keep `ReturnTo::Always` and `Question::returns_to` in
`focus.rs`/`prompt.rs` and repair `focus_tests.rs:3742` (undrawn-control `ReturnTo::Always` fallback). Also:
cross-reference `R-M8STH`/`R-RDWSH` and `R-W310D` with `R-DK175`; update `R-0Q647`, `R-1AB5B`, `R-RGF7Y`, `R-HHT6W`, and
`session_list/pins.rs` comments; update the stale comments in `focus.rs:1805-1809`, `prompt.rs:594-603`,
`session_list/bulk.rs:31-41, 881-885, 937-954`, `session_list/context_menu_tests.rs:636`, `templates/dialog.rs:25`,
`rail_notices.rs`, `welcome/content.rs`, `session_pane/header.rs`, `header_tests.rs`, `hosts/menu.rs`,
`session_list/menu.rs`, `rename.rs`, `avatar_menu_tests.rs`; fix the `R-B3WX3` citation in `notices_bell.rs:27` to
`R-0NJM3`.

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
`cargo xtask records path plan/settings-dialogs-and-focus` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is this plan's working log — never create a log file beside the checkout. Invoke the
`agent-resumeable` skill on that `log.md` path. If `log.md` already exists or open `plan/settings-dialogs-and-focus/*`
PRs exist on GitHub, read the entire log, all open `plan/settings-dialogs-and-focus/*` PRs, and any `## Decisions`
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
  on `main@origin` (or on this plan's own open `plan/settings-dialogs-and-focus/*` PRs when resuming, after a careful
  rebase onto `main@origin` per `.agents/careful-rebase.md`); never base on another plan's PRs.
- Name bookmarks `plan/settings-dialogs-and-focus/<nn>-<short-name>` (for example
  `plan/settings-dialogs-and-focus/01-...`).
- Every PR stays a **draft**. Never mark a PR ready, enable auto-merge, or merge.
- Restructure an earlier PR in this plan's stack rather than stacking a correction commit on top (including open PRs
  created by an earlier run of this plan). Do not create cross-PR churn within the stack.
- Never edit anything under `plans/` in any code or bookkeeping PR of this stack.
- Before every push of a `plan/settings-dialogs-and-focus/*` bookmark, run
  `scripts/plans-queue.py --repo scode/farhelm status` and confirm this plan's line still carries your claim ID, then
  push records (`cargo xtask records push plan/settings-dialogs-and-focus executor -m 'push <bookmark>'`), then push the
  bookmark, and log the pushed commit ID in `plan/settings-dialogs-and-focus`'s `log.md` (`plans/.agents/executing.md`,
  step 9).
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

- **Status file:** `farhelm-plan-settings-dialogs-and-focus-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files"), never inside the `plan/settings-dialogs-and-focus`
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

Log major design and implementation decisions in `plan/settings-dialogs-and-focus`'s `log.md` as they happen with a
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

This goal is done when the linear stack of open draft `plan/settings-dialogs-and-focus/*` PRs (open, not ready, not
merged) covers every outcome listed in `## The goal`, every PR has passed its Opus 5.5 high review gate and required
spec-compliance reviews, all `review_feedback_queue/` removals and `TRIAGE_OUTCOMES.md` -> `TRIAGE_OUTCOMES_ARCHIVE.md`
graduations are in place, and the latest `## Decisions` entry on `main@origin` (if any) is satisfied. Delivering the
closing report (`plans/.agents/executing.md`, step 11) is the executor's closing step after the goal is done.

## Spec compliance

### Planning routing commands

```bash
python3 -B scripts/spec-for CONTRACT/destructive-consent.md CONTRACT/feedback-announcements-help.md CONTRACT/helm-connection.md CONTRACT/keyboard-focus.md CONTRACT/notifications-notices.md CONTRACT/security.md CONTRACT/session-creation.md CONTRACT/session-status-row.md CONTRACT/session-view.md CONTRACT/sessions-lifecycle.md CONTRACT/settings-and-preferences.md CONTRACT/templates.md CONTRACT/terminal-links.md crates/gui/farhelm-gui/src/components/CONTRACT.md crates/gui/farhelm-gui/src/components/dialog.rs crates/gui/farhelm-gui/src/components/text_input.rs crates/gui/farhelm-gui/src/focus.rs crates/gui/farhelm-gui/src/focus_tests.rs crates/gui/farhelm-gui/src/launcher/entry.rs crates/gui/farhelm-gui/src/layers.rs crates/gui/farhelm-gui/src/notices_bell.rs crates/gui/farhelm-gui/src/prompt.rs crates/gui/farhelm-gui/src/prompt/CONTRACT.md crates/gui/farhelm-gui/src/session_list/bulk.rs crates/gui/farhelm-gui/src/session_list/pins.rs crates/gui/farhelm-gui/src/session_list/quick_switcher.rs crates/gui/farhelm-gui/src/session_list/rename.rs crates/gui/farhelm-gui/src/session_pane/header.rs crates/gui/farhelm-gui/src/settings.rs crates/gui/farhelm-gui/src/settings/INTERNALS.md crates/gui/farhelm-gui/src/settings/custom_agents.rs crates/gui/farhelm-gui/src/settings/editing.rs crates/gui/farhelm-gui/src/settings/ntfy.rs crates/gui/farhelm-gui/src/settings/search.rs crates/gui/farhelm-gui/src/sign_in_form.rs crates/gui/farhelm-gui/src/templates/INTERNALS.md crates/gui/farhelm-gui/src/templates/dialog.rs crates/gui/farhelm-gui/src/templates/editor.rs crates/gui/farhelm-gui/src/welcome/content.rs scripts/spec-for
python3 -B scripts/spec-for --part settings-and-preferences
python3 -B scripts/spec-for --part keyboard-focus
python3 -B scripts/spec-for --part desktop-chrome-and-ui
python3 -B scripts/spec-for --part feedback-announcements-help
```

### Must honor

- R-STXSN (INTERNALS.md): surface spec-vs-code conflicts for decision instead of silently resolving them.
- R-4DGJ9 (INTERNALS.md): reconcile detailed contracts affected by the R-DK175 focus-return decision.
- R-0GZCQ (CONTRACT/global.md): every failed operation surfaces a concrete error and never closes a dialog as though it
  succeeded.
- R-KJ5VF (CONTRACT/global.md): equivalent controls share behavior and state (custom agent footers matching Settings
  page footers; close-question Discard matching Save).
- R-BN9KY (CONTRACT/global.md): treat host- and agent-supplied text as untrusted (escaped current-title disclosure in
  Rename).
- R-765KA (CONTRACT/global.md): narrow exceptions specified in their own rule do not require qualifying general rules
  everywhere.
- R-1PRZX (CONTRACT/destructive-consent.md): a refused save of Skip session confirmations keeps Settings open and
  reports beside the switch.
- R-WDCMN (CONTRACT/destructive-consent.md): Cancel, Close, and Escape dismiss the bulk question without clearing marks,
  and confirmation returns focus to the marked count.
- R-Y8HCE (CONTRACT/feedback-announcements-help.md): Welcome modal mirrors the empty main pane's introduction, marks,
  and actions, keeps global chords inactive, and returns focus per R-DK175.
- R-B54V2 (CONTRACT/feedback-announcements-help.md): Welcome's four actions keep their handoffs and focus return per
  R-DK175.
- R-F9QM7 (CONTRACT/feedback-announcements-help.md): Welcome opens as a dialog only from Help.
- R-H6N07 (CONTRACT/environments-recipes.md): closing Settings includes an open unsaved recipe draft in the
  unsaved-changes question.
- R-TCEW9 (CONTRACT/environments-recipes.md): recipe editor's pinned-footer Delete confirmation stays excluded from
  holding Settings open when a closing Save starts.
- R-AGMPB (CONTRACT/environments-recipes.md): deleting an unowned Tensorlake sandbox asks plainly and is not dismissed
  unanswered by a finishing close-save.
- R-JGA4K (CONTRACT/environments-recipes.md): unfinished Tensorlake leftover cleanup stays listed with its error and
  Retry cleanup.
- R-D3VYB (CONTRACT/tensorlake-hosts.md): deleting a leftover Tensorlake sandbox asks for confirmation.
- R-DNXMR (CONTRACT/environments-containers.md): Containers not on this helm keeps confirmed Delete and its in-dialog
  failure reason for the current Settings opening.
- R-87W6Z (CONTRACT/environments-credentials.md): failed credential saves keep the draft with its reason and closing
  Settings counts the draft as unsaved.
- R-JTP60 (CONTRACT/environments-credentials.md): a credential save with failed deliveries closes and clears the editor
  and displays the failures on the Credentials overview without scrolling them out of view.
- R-75NAZ (CONTRACT/notifications-alerts.md): a refused ntfy save while Settings is closing keeps Settings open on the
  form with its reason visible, without hijacking scroll for unrelated Sounds switch refusals.
- R-FN3SH (CONTRACT/notifications-alerts.md): ntfy server-change token-clear warning remains accurate and visible if a
  background read flips it while the close question is open.
- R-ZWP0Q (CONTRACT/notifications-alerts.md): quiet hours keeps its defaults, range, and validation while its Start and
  End pickers gain focus handles for Settings search.
- R-EQEC0 (CONTRACT/session-list.md): group create and rename dialogs keep reusing session rename's header field and
  footer with their own labels and no session context line.
- R-XG8HX (CONTRACT/session-list.md): pin Move up / Move down keep acting relative to displayed neighbors within their
  area.
- R-7W7CZ (CONTRACT/session-list.md): quick switcher keeps recently active ordering.
- R-VGB46 (CONTRACT/session-list.md): quick switcher keeps ignoring pins and groups.
- R-D1FSJ (CONTRACT/hosts-connection.md): sign-in popover keeps Send/Enter answering and Cancel stopping the attempt.
- R-SHJD9 (crates/farhelm-helm/src/ui_channel/CONTRACT.md): custom agent catalog remains a pushed collection.
- R-ZE775 (crates/farhelm-helm/src/ui_channel/CONTRACT.md): custom agent collection stays keyed by immutable launch IDs.
- R-128QJ (crates/farhelm-helm/src/launches/CONTRACT.md): custom agent CRUD keeps pushing Collection::CustomAgents
  updates.
- R-STXSN (INTERNALS.md): Product parts govern observable behavior over module specs; surface conflicts rather than
  silently resolving them.
- R-F64VS (INTERNALS.md): Raise conflicts with maintainer-confirmed decisions (R-DK175, R-M8STH, R-07RYQ) before
  changing them.
- R-4DGJ9 (INTERNALS.md): Reconcile detailed contracts and comments when a maintainer-confirmed decision changes.
- R-0GZCQ (CONTRACT/global.md): Surface concrete, actionable errors and never close a dialog as though a failed or
  refused operation succeeded.
- R-KJ5VF (CONTRACT/global.md): Controls performing the same operation behave identically (custom agent vs regular
  Settings page footers).
- R-G9KB0 (CONTRACT/helm-connection.md): Pointer and keyboard actions act only on the shown frame's target and
  preconditions.
- R-07RYQ (CONTRACT/security.md): Escape all host-supplied text shown outside a raw PTY terminal, accessible names
  included.
- R-4YZ96 (CONTRACT/terminal-links.md): Keep Farhelm responsive during clipboard operations on Wayland.
- R-VM3S6 (CONTRACT/desktop-chrome-and-ui.md): Keep Cmd+N opening New on macOS only when no modal is open.
- R-8CDKF (CONTRACT/desktop-chrome-and-ui.md): Advertise Cmd+N on macOS only (in the empty Welcome pane, never inside
  the Welcome modal or on Linux).
- R-ZRXNE (CONTRACT/desktop-chrome-and-ui.md): Keep empty-field search and naming examples and footer navigation keys in
  the quick switcher.
- R-3MAZA (CONTRACT/desktop-chrome-and-ui.md): Keep tl: in the quick switcher's empty-field hints and accessible label.
- R-42F0M (CONTRACT/templates-quick-launch.md): Keep quick-launch and number-key hints in the Templates-mode quick
  switcher's empty-field strip and accessible label.
- R-07QD0 (CONTRACT/session-view.md): Keep Welcome's Start a session wired to New and disabled whenever New is
  unavailable.
- R-W077Z (CONTRACT/sessions-lifecycle.md): Keep Rename list-owned so draft, caret, selection, composition, and source
  identity survive listing updates.
- R-SA17S (CONTRACT/sessions-lifecycle.md): Keep Rename Tab order Close, title, Cancel, Save, starting in the title
  field.
- R-ZQNZD (CONTRACT/keyboard-focus.md): Ensure focus details elsewhere apply the keyboard-focus rulebook and never
  override it.
- R-R6TZG (CONTRACT/keyboard-focus.md): Expose consent, warning, status, and hint text cleanly to assistive technology.
- R-2805S (CONTRACT/keyboard-focus.md): Never close an independent confirmation or dialog (save for R-T2QB1's footer
  Delete exception).
- R-ZQ9X6 (CONTRACT/keyboard-focus.md): Keep selection/focus attached to item identity rather than list index across
  refreshes.
- R-2KR14 (CONTRACT/settings-and-preferences.md): Opening a Settings search result for a focusable control (quiet-hours
  Start/End) reveals and focuses that control.
- R-NR1D5 (CONTRACT/settings-and-preferences.md): Ordinary Escape/Close in Settings waits for
  saves/Tests/Clears/Deletes, and still does NOT wait for leftover cleanup (keep leftover cleanup out of close_busy).
- R-MBG7X (CONTRACT/settings-and-preferences.md): A failed closing save or missed-host credential replacement keeps
  Settings open with its explanation visible on screen.
- R-7HPJ6 (CONTRACT/settings-and-preferences.md): Close answers (Save and Discard) apply only to the drafts present when
  the close question opened; changed drafts remain in Settings.
- R-T2QB1 (CONTRACT/settings-and-preferences.md): Preserve the exclusion that a form's own footer Delete confirmation
  does not hold Settings open after a closing save.
- R-SAMRN (crates/gui/farhelm-gui/INTERNALS.md): Derive element IDs from (component, domain id) pairs
  (section/registration key), never shared static IDs across pages.
- R-BHA03 (crates/gui/farhelm-gui/src/components/CONTRACT.md): Render all host-supplied text (including Rename's
  conditional escaped title) through the one escaping element.
- R-3K9DF (crates/gui/farhelm-gui/src/components/CONTRACT.md): Keep the editable Rename text field seeded and submitted
  with the raw title; never save an escaped spelling.
- R-V21EK (crates/gui/farhelm-gui/src/components/CONTRACT.md): Isolate host-supplied text direction via HostSentence
  when mixing host text with app words.
- R-N9C6S (crates/gui/farhelm-gui/src/components/CONTRACT.md): Never concatenate host text with app words outside
  HostSentence.
- R-GN61V (crates/gui/farhelm-gui/src/components/CONTRACT.md): Keep dialog answers pinned and body scrollable (including
  Rename's conditional escaped current-title body).
- R-J71VR (crates/gui/farhelm-gui/src/focus/CONTRACT.md): Move focus only through the focus coordinator.
- R-V4D20 (crates/gui/farhelm-gui/src/focus/CONTRACT.md): Move focus inside open dialogs (Settings search handover,
  Credentials close) through focus::focus_in_layer.
- R-895Y0 (crates/gui/farhelm-gui/src/focus/CONTRACT.md): Respect the user-moved-on check on late focus moves (such as
  quiet-hours search handover after ntfy loads).
- R-FZ5CF (crates/gui/farhelm-gui/src/focus/CONTRACT.md): Let the coordinator's single pending move wait for the frame
  that draws a newly revealed control.
- R-MGT79 (crates/gui/farhelm-gui/src/focus/CONTRACT.md): Never defer focus moves with window.defer.
- R-4XB1H (crates/gui/farhelm-gui/src/focus/CONTRACT.md): Preserve least-distance scroll-into-view on keyboard/app focus
  moves without hiding Credentials' top missed-host report.
- R-60DWB (crates/gui/farhelm-gui/src/focus/CONTRACT.md): Never focus an opening button first; return focus to where it
  was before the layer opened.
- R-8GH0R (crates/gui/farhelm-gui/src/focus/CONTRACT.md): Maintain exactly one drawn focused element inside the topmost
  modal after every step.
- R-7MSZ7 (crates/gui/farhelm-gui/src/focus/INTERNALS.md): Build new focus handles (quiet-hours Selects) with
  .tab_stop(true).
- R-CYFE7 (crates/gui/farhelm-gui/src/prompt/CONTRACT.md): Confirmation answers act only on the frozen values shown when
  opened.
- R-DT3YT (crates/gui/farhelm-gui/src/prompt/CONTRACT.md): Action controls act only on the drawn snapshot.
- R-TS3VJ (crates/gui/farhelm-gui/src/prompt/CONTRACT.md): Admit custom agent Save/Discard snapshots only once presented
  via prompt::when_shown.
- R-4F46F (crates/gui/farhelm-gui/src/prompt/CONTRACT.md): Inline questions are not layers (hence checked directly in
  SettingsDialog::finish_close).
- R-7P3DR (crates/gui/farhelm-gui/src/store/CONTRACT.md): Keep custom agent Save busy (not disabled) while a save is in
  flight so it retains focus and Tab position.
- R-XTJN0 (crates/gui/farhelm-gui/src/session_list/INTERNALS.md): Preserve Close-first keyboard traversal with Close
  drawn on the right in Rename.
- R-0GZCQ (CONTRACT/global.md): Failed operations surface a concrete, actionable error and never close a dialog as
  though they succeeded.
- R-KJ5VF (CONTRACT/global.md): Controls performing the same operation behave identically and share guards and state.
- R-BN9KY (CONTRACT/global.md): Remote supervisor messages and agent-controlled output (including session titles) are
  treated as untrusted.
- R-STXSN (INTERNALS.md): Conflicts between module specs (R-0Q647) and product parts (R-DK175) are surfaced to the
  maintainer, never silently resolved.
- R-4DGJ9 (INTERNALS.md): Reconciling the R-DK175 decision updates every detailed contract and comment across the tree.
- R-5HAG9 (INTERNALS.md): The GPUI desktop app keeps no non-Rust runtime code.
- R-48XTJ (INTERNALS.md): No per-harness or per-provider branching outside the exhaustive dispatch maps.
- R-7NVTN (INTERNALS.md): No startup sweeps or inter-process locking without maintainer approval.
- R-C3KTG (crates/INTERNALS.md): GUI crates keep no direct or transitive dependency on the helm crate.
- R-07KG1 (crates/INTERNALS.md): The GUI communicates with the helm only over the UI channel, terminal stream, or plain
  HTTP.
- R-WKWRY (crates/INTERNALS.md): cargo clippy --all-targets -- -D warnings stays green.
- R-GG4C8 (CONTRACT/checkouts.md): Checkout Settings show a refusal's reason and never rewrite stored values on open.
- R-QRFJF (CONTRACT/checkouts.md): Settings' Checkouts section keeps its folder, post-clone command, and ready-checkout
  switch controls.
- R-MB1V6 (CONTRACT/session-creation.md): Session titles stay optional and renameable.
- R-EGXWB (CONTRACT/session-creation.md): Control-character title validation stays unchanged while Rename discloses
  non-control invisible/bidi characters.
- R-34SJ0 (CONTRACT/session-creation.md): Rename keeps its 64 KiB title bound.
- R-0NJM3 (CONTRACT/notifications-notices.md): Closing the session notification list marks everything it showed read.
- R-K4XZ4 (CONTRACT/notifications-notices.md): Closing the rail notice panel marks unread items in its last drawn list
  read.
- R-J7ZH8 (CONTRACT/notifications-notices.md): Opening Trash from a rail notice returns focus as R-DK175 says when Trash
  closes.
- R-B3WX3 (CONTRACT/notifications-notices.md): Session ceiling notices' Send feedback returns focus as R-DK175 says when
  closed.

### Must change

Every spec edit below is an explicit step in this plan and MUST land in the PR whose code changes that behavior (never
deferred to a separate PR). Every product-rule (`CONTRACT/<part>.md`) and approval-gated rule (`R-7NVTN`) edit marked as
maintainer-approved below was approved verbatim by the maintainer on 2026-12-13.

#### 1. `R-W310D` in `CONTRACT/templates.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: Leaving the editor asks Keep editing, Discard or Save only when Save would store edits; focus starts on
  > Save (exceptions in detail).
  >
  > Detail: The answers read Keep editing, Discard, Save, in that order, and the question asks only when the draft has
  > edits since opening or saving that Save would store. It is centered over the dialog.
  >
  > Exceptions: an inferred launch-kind switch or a removed legacy workspace-trust field enables Save but never makes
  > leaving ask.

- **Approved / planned new text:**

  > Summary: Leaving the editor asks Keep editing, Discard or Save only when Save would store edits; focus starts on
  > Save, and Keep editing or Escape returns focus to where it was inside the editor, or to Name when focus was outside
  > the editor (exceptions in detail).
  >
  > Detail: The answers read Keep editing, Discard, Save, in that order, and the question asks only when the draft has
  > edits since opening or saving that Save would store. It is centered over the dialog. Choosing Keep editing or
  > pressing Escape returns focus to where it was before the question opened (R-DK175) when that control is inside the
  > editor, and otherwise moves focus to the Name field (for example, after clicking another template row, New,
  > Duplicate, or Close when that click moved focus outside the editor).
  >
  > Exceptions: an inferred launch-kind switch or a removed legacy workspace-trust field enables Save but never makes
  > leaving ask.

#### 2. `R-56SP9` in `CONTRACT/settings-and-preferences.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: If a dialog or menu opened from Settings still awaits input when the saves finish, both stay open (a form's
  > own footer Delete confirmation is not one: R-T2QB1). Detail: The user closes Settings again after finishing with the
  > newer action.

- **Approved / planned new text:**

  > Summary: If a dialog or menu opened from Settings, or an inline Delete confirmation or pending Delete in the
  > Tensorlake or Containers leftover lists, is active when closing saves finish, Settings stays open (a form's own
  > footer Delete confirmation is not one: R-T2QB1). Detail: An open inline Delete confirmation or pending leftover
  > Delete in the Tensorlake or Containers leftover lists keeps Settings open when a closing save finishes so the
  > confirmation is not dismissed unanswered and any in-dialog failure stays visible; ordinary Escape or Close still
  > does not wait for leftover cleanup (R-NR1D5). The user closes Settings again after finishing with the newer action.

#### 3. `R-HT9A2` in `CONTRACT/sessions-lifecycle.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: The rename editor's header has the title field with Close (×) on its right. When the row is available, a
  > line below the field shows the agent, host, directory and status with their marks. A body appears for unavailability
  > or a refusal. The footer shows "Rename session", Cancel and Save. Detail: The title field is in the header with
  > Close (×) on its right. When the session's row is available, a line below the field shows the session's agent, host,
  > directory and status with their marks. A body appears for unavailability or a refusal. The footer shows "Rename
  > session", Cancel and Save.

- **Approved / planned new text:**

  > Summary: The rename editor's header has the title field with Close (×) on its right. When the row is available, a
  > line below the field shows the agent, host, directory and status with their marks. A body appears for an escaped
  > view of the current title when escaping changes it, for unavailability, or for a refusal. The footer shows "Rename
  > session", Cancel and Save. Detail: The title field is in the header with Close (×) on its right. When the session's
  > row is available, a line below the field shows the session's agent, host, directory and status with their marks. A
  > body appears when escaping the current session title changes it (showing the current title with invisible and
  > direction-changing characters made visible, per R-07RYQ, so ordinary titles stay uncluttered), for unavailability,
  > or for a refusal. The footer shows "Rename session", Cancel and Save.

#### 4. `R-NNG26` in `crates/gui/farhelm-gui/src/session_list/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary: A naming dialog's body appears only for a refusal or unavailability, and it scrolls that message. Detail:
  > Refines R-HT9A2.

- **Approved / planned new text:**

  > Summary: A naming dialog's body appears only for an escaped current title (when escaping changes it),
  > unavailability, or a refusal, and scrolls that content. Detail: Refines R-HT9A2.

#### 5. `R-5W6NH` in `CONTRACT/terminal-links.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: On Wayland, keys typed during a paste fetch may arrive before the pasted text, and a text-field paste is
  > dropped if the field is edited or left first (accepted). Detail: A paste into a text field is dropped if the user
  > types in the field, moves its cursor, leaves it or pastes again before the text arrives.

- **Approved / planned new text:**

  > Summary: On Wayland, keys typed during a paste fetch—Enter to submit included—may arrive before the pasted text, and
  > a text-field paste is dropped if the field is edited, submitted into read-only or closed state, or left first
  > (accepted). Detail: A paste into a text field is dropped if the user types in the field, moves its cursor, leaves
  > it, pastes again, or presses Enter to submit the form (submitting the prior text and making the field read-only or
  > closing it) before the text arrives. This keeps the window responsive while a slow Wayland clipboard owner answers
  > (R-4YZ96).

#### 6. `R-2JC9M` in `crates/gui/farhelm-gui/src/settings/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary: A page's footer Save and Discard act only on that page and the draft versions they were drawn for, so a
  > press held across a page change cannot hit the next page's buttons. Detail: A page's own footer Save and Discard act
  > only on the page and the draft versions they were drawn offering, once the window has presented them (the shared
  > action frame), and their element ids name the page, so a pointer press held across a page change cannot finish on
  > the next page's buttons. The recipe's inline Delete question can replace that footer row.

- **Approved / planned new text:**

  > Summary: A page's footer Save and Discard (custom agent pages included) act only on that page and the draft versions
  > they were drawn for, with per-page element ids (Delete included) so a press held across a page change cannot hit the
  > next page's buttons. Detail: A page's own footer Save and Discard—including custom agent editor pages—act only on
  > the page and the draft versions they were drawn offering, once the window has presented them (the shared action
  > frame), and their element ids (including custom agent Delete) name the page or registration, so a pointer press held
  > across a page change cannot finish on the next page's buttons. A recipe's or custom agent's inline Delete question
  > can replace that footer row.

#### 7. `R-DK175` in `CONTRACT/keyboard-focus.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: Closing something the user opened returns focus to where it was before it opened, on every platform, also
  > when the button that opened it never held focus. Detail: Closing something the user opened returns focus to where it
  > was before it opened, on every platform, including those where clicking the button that opened it did not move focus
  > to the button. On macOS, closing a session row's menu opened with a click while typing in a terminal returns focus
  > to that terminal. Where focus was before it opened and the button that opened it are the same control, focus returns
  > there.

- **Approved / planned new text:**

  > Summary: Closing something the user opened returns focus to where it was before it opened, on every platform, also
  > when the button that opened it never held focus (exceptions in detail: R-M8STH, R-W310D).
  >
  > Detail: Closing something the user opened returns focus to where it was before it opened, on every platform,
  > including those where clicking the button that opened it did not move focus to the button. On macOS, closing a
  > session row's menu opened with a click while typing in a terminal returns focus to that terminal. Where focus was
  > before it opened and the button that opened it are the same control, focus returns there. Exceptions: Escape on a
  > session-header confirmation returns focus to the terminal even when the header button held focus (R-M8STH, R-RDWSH;
  > Cancel still follows this rule), and Keep editing or Escape on the Templates editor's unsaved-changes question moves
  > focus to the Name field when focus was outside the editor before the question opened (R-W310D; when focus was inside
  > the editor, it still follows this rule).

#### 8. `R-M8STH` in `CONTRACT/keyboard-focus.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: Escape cancels the session header's Stop, Restart, Replace or Delete question and returns focus to the
  > terminal. Detail: (none beyond enforced_by)

- **Approved / planned new text:**

  > Summary: Escape cancels the session header's Stop, Restart, Replace or Delete question and returns focus to the
  > terminal (an explicit exception to R-DK175; Cancel follows R-DK175). Detail: An explicit exception to R-DK175:
  > pressing Escape on a session-header confirmation returns focus to the terminal even when the header button held
  > focus. Clicking or activating Cancel returns focus where it was before the question opened (R-DK175).

#### 9. `R-RDWSH` in `CONTRACT/session-view.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: Restart's confirmation is anchored under its button; Escape cancels these top-row questions and returns
  > focus to the terminal. Detail: (none beyond enforced_by)

- **Approved / planned new text:**

  > Summary: Restart's confirmation is anchored under its button; Escape cancels these top-row questions and returns
  > focus to the terminal (an explicit exception to R-DK175; Cancel follows R-DK175). Detail: Escape returning focus to
  > the terminal is an explicit exception to R-DK175 (R-M8STH); activating Cancel returns focus where it was before the
  > question opened (R-DK175).

#### 10. `R-RGF7Y` in `CONTRACT/session-view.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: **Add a remote host** and **Send feedback** open their dialogs and get focus back when the dialog closes;
  > **Read Get started** opens the first-session guide. Detail: (none beyond enforced_by)

- **Approved / planned new text:**

  > Summary: **Add a remote host** and **Send feedback** open their dialogs and return focus per R-DK175 when the dialog
  > closes (to the link only if it held focus); **Read Get started** opens the first-session guide. Detail: When **Add a
  > remote host** or **Send feedback** closes, focus returns to where it was before the dialog opened (R-DK175)—to that
  > link only if it held focus then.

#### 11. `R-0Q647` in `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary: The bulk question returns focus to the marked bar's menu (not the button) when the bar's Stop or Delete
  > asked it, or to the pre-menu focus when the marked menu asked it. Detail: The bulk Stop and Delete question returns
  > focus on every close to a control its asker names when the bar's own Stop or Delete asked it (the marked bar's menu,
  > not the button), and to what held focus before the marked menu opened when that menu (a right press's or
  > Shift+F10's) asked it, since the menu closes and returns focus there before the question opens.

- **Approved / planned new text:**

  > Summary: Dismissing the bulk Stop and Delete question returns focus where it was before it opened (R-DK175), whether
  > asked from the marked bar or from the marked menu (confirming still moves focus to the marked count per R-WDCMN).
  > Detail: Dismissing the bulk Stop and Delete question returns focus to where it was before the question opened
  > (R-DK175), whether the marked bar's Stop/Delete button or the marked menu (which closes and returns focus to
  > pre-menu focus before opening the question) asked it; confirming still moves focus to the marked count (R-WDCMN).

#### 12. `R-1AB5B` in `crates/gui/farhelm-gui/src/templates/INTERNALS.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission; module/internal spec).
- **Current text:**

  > Summary: Opening another row, new, duplicate, close and Escape share one pending departure and the same centered
  > save/discard/keep-editing question. Detail: Refines R-W310D.

- **Approved / planned new text:**

  > Summary: Opening another row, new, duplicate, close and Escape share one pending departure and the same centered
  > save/discard/keep-editing question; Keep editing and Escape return focus to where it was before the question opened
  > when inside the editor, else to the Name field. Detail: Refines R-W310D. When the departure is cancelled (Keep
  > editing or Escape), focus returns to the control that held focus before the question opened if it is inside the
  > editor (for example, Model or Command after Escape or a macOS click), and falls back to the Name field only when an
  > outside-editor control (such as another template row or Close on Linux) held focus.

#### 13. `R-HHT6W` in `CONTRACT/session-status-row.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary (lines 32-33):
  >
  > - R-HHT6W: The row menu puts Pin to top or Unpin right after the read toggle, then Move up and Move down for
  >   eligible pins (unavailable direction hidden); an accepted move keeps focus on the row's menu button.
  >
  > Detail (lines 249-255): Directly after the Mark read toggle, in the menu's first metadata group, **Pin to top** /
  > **Unpin** toggles the shared pin. Directly after Unpin, **Move up** and **Move down** rearrange eligible pins
  > relative to the displayed neighbor; an unavailable direction is hidden, and unpinned rows offer neither action.
  > Accepting a move closes the menu and keeps keyboard focus on the moved row's menu button. Pins themselves are in the
  > session-list part.

- **Approved / planned new text:**

  > Summary:
  >
  > - R-HHT6W: The row menu puts Pin to top or Unpin right after the read toggle, then Move up and Move down for
  >   eligible pins (unavailable direction hidden); an accepted move closes the menu and returns focus as R-DK175 says
  >   (the moved row's menu button if it held focus).
  >
  > Detail: Directly after the Mark read toggle, in the menu's first metadata group, **Pin to top** / **Unpin** toggles
  > the shared pin. Directly after Unpin, **Move up** and **Move down** rearrange eligible pins relative to the
  > displayed neighbor; an unavailable direction is hidden, and unpinned rows offer neither action. Accepting a move
  > closes the menu and returns focus as R-DK175 says (keeping keyboard focus on the moved row's menu button if it held
  > focus before the menu opened). Pins themselves are in the session-list part.

### Planning spec-compliance findings carried into execution

- Update R-2JC9M (crates/gui/farhelm-gui/src/settings/INTERNALS.md) in PR 01 to explicitly cover custom agent editor
  footers (per-page/registration ID scoping for Delete, Discard, and Save; presented action snapshot for Save and
  Discard; inline Delete question replacing the footer row) and cite the new regression test.
- Update R-NNG26 (crates/gui/farhelm-gui/src/session_list/INTERNALS.md) in PR 07 alongside R-HT9A2 to reflect the
  conditional escaped current-title view in the Rename dialog body (or R-Q7T27 if placed in the header detail slot; the
  scrollable body is safer for long host titles under R-GN61V).
- In PR 05, check inline leftover Delete confirmations and pending leftover deletes only in SettingsDialog::finish_close
  (R-56SP9), NOT in close_busy (so ordinary Escape/Close continues not to wait for leftover cleanup per R-NR1D5), and
  preserve R-T2QB1's exclusion for a form's own footer Delete confirmation.
- In PR 02, ensure preventing Credentials close_editor from scrolling the top missed-host report out of view still
  leaves focus on a valid drawn control inside Settings (R-8GH0R, R-V4D20, R-4XB1H).
- In PR 11, `session_list/bulk.rs` drops `Question::returns_to` (following `R-DK175` on dismiss, `R-WDCMN` on confirm),
  while `templates/dialog.rs::ask_leave` keeps `ReturnTo::Always(name)` solely for outside-editor focus fallback
  (recorded as a second explicit exception in `R-DK175`). Therefore `ReturnTo::Always` and `Question::returns_to` stay,
  and `focus_tests.rs:3742` must be repaired to exercise the undrawn-control `ReturnTo::Always` fallback with focus
  starting on the named control.
- Record dated spec-lore/HISTORY.md entries (and module HISTORY.md entries for R-0Q647 / R-1AB5B) when landing the
  approved spec changes.
- Manifest honesty: add "helm-connection" to implements in crates/gui/farhelm-gui/src/settings/CONTRACT.md (in PR 01
  unless already landed by the queued spec-manifest-routing plan), because settings/editing.rs, settings/tests.rs,
  settings/custom_agents.rs (PR 01), and settings/search.rs (PR 03) implement R-G9KB0 and R-5NHH8, and routing PR 01 or
  PR 03 on its own currently misses CONTRACT/helm-connection.md (and triggers spec-for check warnings).
- Comment cleanup in PR 11: also update stale focus-return comments in `crates/gui/farhelm-gui/src/focus.rs:1805-1809`
  (`ReturnTo::Always`), `crates/gui/farhelm-gui/src/prompt.rs:594-603` (`Question::returns_to`),
  `crates/gui/farhelm-gui/src/session_list/bulk.rs:31-41, 881-885, 937-954`,
  `crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs:636`,
  `crates/gui/farhelm-gui/src/templates/dialog.rs:25`, and `crates/gui/farhelm-gui/src/rail_notices.rs:35-37` (carrying
  the `R-DK175` / `R-J7ZH8` qualifier).

### Concern checklist answers

- **R-3BX7G (supervisor wire):** no — all 11 PRs are desktop GUI fixes, tests, comments, and spec edits; no
  helm–supervisor wire messages, framing, hello, grid/direct-agent streams, or stored launches change.
- **R-6D400 (terminal and agent host wire):** no — no terminal host, agent host, client tag, adoption/replay, terminal
  snapshot, or agent checkpoint changes.
- **R-RDJKN (release site and web):** no — no changes to what the app or helm fetches from get.farhelm.io or farhelm.io
  or sends to the feedback endpoint (SHARED/release-site.md inspected via --part feedback-announcements-help;
  untouched).
- **R-ZM4W8 (persisted state):** no — no database schema, file format, state-directory layout, stored preference key, or
  default value changes.
- **R-QMPWJ (running sessions):** no — no change to what an older Farhelm session or resumed conversation hands this
  build, and no moved or deleted paths.
- **R-C5698 (installer and updater layout):** no — no change to installer/updater layout, Mac bundle, or release site.
- **Older/newer component wire message, protocol version, persisted row/file format, field meaning/default, or snapshot
  fixture:** no — GUI-local interaction, rendering, accessibility, test, comment, and spec updates only; no wire,
  persisted format, default, or snapshot fixture changes.
- **What survives a restart of helm, supervisor, or desktop app, or what a running session needs after an update:** no —
  no change to what survives a helm, supervisor, or desktop app restart or what a running session needs after an update.
- **Installer/updater layout, Mac bundle, or what the release site serves:** no — installer, updater, Mac bundle, and
  release site are untouched.
- **CLI surface agents are taught, or what an agent sees in its terminal:** no — no CLI commands, flags, agent output,
  or terminal environment/rendering changes.
- **Outbound connection, credential flow, trust decision, or destructive action:** no — no new outbound connection,
  credential flow, trust decision, or destructive action; PR 01, PR 02, PR 04, and PR 05 only tighten existing GUI
  confirmation, refusal-visibility, and close guards.
- **Per-harness or per-provider branch outside AGENTS.md Code rules:** no — PR 01 applies uniformly to custom-agent
  pages, and PR 05 checks Settings' existing Tensorlake and Containers section entities directly without adding a
  per-harness or per-provider branch in shared code.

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
