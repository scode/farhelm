+++
summary = "Launch templates in the GUI: one dispatcher for every origin, row search shared by the switcher and launcher, sequences and armed capture, batch application to the launcher's draft, save as template, the Templates dialog editor."
depends = ["crates/farhelm-helm-client","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/gui/farhelm-gui/src/approvals","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/desktop","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/harness","crates/gui/farhelm-gui/src/hosts","crates/gui/farhelm-gui/src/launcher","crates/gui/farhelm-gui/src/launcher/launch","crates/gui/farhelm-gui/src/launcher/model","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/prompt","crates/gui/farhelm-gui/src/session_list","crates/gui/farhelm-gui/src/session_pane","crates/gui/farhelm-gui/src/settings","crates/gui/farhelm-gui/src/store","crates/gui/farhelm-input-mapping"]
wire_depends = ["crates/farhelm-helm/src/environment","crates/farhelm-helm/src/launches","crates/farhelm-helm/src/manager","crates/farhelm-helm/src/preferences","crates/farhelm-helm/src/ui_channel"]
implements = ["templates","templates-quick-launch","launcher-composer","keyboard-focus","desktop-chrome-and-ui","session-creation","settings-and-preferences","harness-shells","harness-cursor","harness-grok","launch-agent-options","helm-connection","hosts-ui","checkouts","environments-sandbox-sessions","environments-containers","launcher-flow","sessions-lifecycle","destructive-consent","harness-custom","security"]
implements_rules = ["R-3PHWN","R-5BEXS","R-P8CTX","R-SD8RV"]

[[owns]]
path = "crates/gui/farhelm-gui/src/templates.rs"
tag = "permanent"
reason = "module file beside its directory"

[[allowance]]
file = "INTERNALS.md"
kind = "size"
reason = "one rule per ledger obligation (about 55 rules from the launch-template chapter); fitting needs submodules (dispatch and sequences, application and save, the editor), a redesign left to the maintainer; rules are not folded to fit"

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "The template editor and dispatch rules together exceed the 3.0 KB summary cap for a module INTERNALS."

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "The dispatcher, row search and template application rules together exceed the 2.5 KB summary cap for a module CONTRACT."

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "The shortcut focus rule (R-VYHXV) takes this file past 15 KB. It belongs here because the launcher applies the batch and owns focus recovery."
+++

# Templates in the GUI: contract

What the launcher, the sidebar's quick switcher and the main view may rely on, and must do, when they hand template work
to this module. The eligibility fold `stacked_quick_launch_eligible` is the protocol crate's
(`crates/farhelm-proto/src/launcher.rs`), as is `apply_template`; this module calls both.

## Summary

**Calling the dispatcher and the row search**

- R-9H90D: Every template shortcut ends in the one dispatcher (`dispatch.rs`), given an origin and an ordered list of
  references (the ⚡ mark, a number key, or an exact name).
- R-VYHXV: Applying a batch by shortcut leaves focus where it is; when the batch's edits remove the focused control,
  focus goes to the launcher's search unless the user moved on (R-8E0C9).
- R-ZXYFC: One row search (`rows.rs`) serves the quick switcher's templates section, the launcher's `tl:` search and the
  Cmd+J list.
- R-N5DJ6: The launcher draws `tl:` template rows in a Templates group between Agents and Models; the quick switcher
  draws the other two, the Cmd+J list being its templates-only mode, not a dialog of its own.
- R-T3Z7X: A caller of the row search strips the `tl:` label itself: the trimmed query up to its first colon, `tl` in
  any case.
- R-GZH60: The UI channel keeps a launch from overtaking a template save sent before it; a quick launch's templates are
  still read at the press (R-P2NN2).

**Templates dialog**

- R-TY8RF: Accepted gap: `PUT` template writes stay last-write-wins and the editor's name checks take no atomic
  cross-client reservation. The helm refuses to overwrite an existing destination on `POST /api/template-rename`.
- R-Y3VFW: A rename sends both names and the draft in one atomic helm request. Editor and helm both check the new name
  is free. A readable disappearance permanently detaches the draft unless a pending editor write succeeds. After a
  successful save, check the saved name again before leaving. A detached draft saves by PUT under a free name (R-TY8RF).
  Once detached, Save never renames a replacement or moves its shortcuts, and a pending Delete never removes it.
- R-TZWDV: The editor checks a new or changed name against the pushed templates collection; while it is unavailable or
  not yet received, a new name cannot be proven free and save is refused.
- R-95N90: Delete acts only after the enabled button and its label appeared together for the same editor and stored
  name. The dialog must have no write of its own in flight at the press. The shown label decides Undo even across
  same-name edits. For a stored template that fails the shape checks, Delete permanently asks first, names the template,
  explains there is no Undo and starts on Cancel. Only confirmation deletes the named template. Otherwise Undo lasts
  about ten seconds and refuses a taken name.
- R-DP1WE: The delete-undo notice and its timer belong to the mounted Templates dialog, with a generation so an earlier
  timer cannot expire a later deletion.

**Refusals and banners**

- R-RTA1T: While the helm reports templates unavailable, every press is refused: "Couldn't load templates:" in the open
  launcher, "Couldn't prepare quick launch:" on New from the page, each followed by the helm's words.
- R-FW585: On the page, a ⚡ or number key with no usable template opens Templates with its hint; a missing exact name
  opens New with the refusal.
- R-X712X: Dispatch carries an explicit origin; an incomplete bolt, Cmd+J or quick-switcher choice says the template
  needs more choices, an incomplete sequence says its combined setup is incomplete.
- R-XENXN: New shows the banner, or a quick launch's refusal, until the draft is next edited; the refusal is one plain
  warning line below the command field starting "Not launched.".
- R-REJTJ: Every origin's banner also goes about six seconds after its batch finished applying, timed from the end of
  application (also while waiting behind the launch notice).
- R-XEKMZ: An incomplete switcher-picked template gets the needs-more-choices banner; its refusals use the switcher
  pick's own refusal sentences, shown in New without "Not launched.".
- R-TD05W: The switcher's Quick launch row dispatches the ⚡ chord while the mark is as drawn; if it has changed or been
  cleared, the row starts the template it named, or opens Templates if it named none. A Cmd+J pick dispatches the picked
  name afresh, so a template deleted meanwhile opens New with "Template … is no longer available".
- R-QR5S8: A refused batch applies none of its edits and shows its own alert below the command field until the next
  Launch press or edit; inside the launcher a missing mark or unbound key refuses there without opening Templates.

**Save as template**

- R-E3M68: The panel stays anchored to the host identity and folder captured when it opened, validates like the
  Templates editor, refuses saving a captured host/folder installation mismatch while both remain checked (R-EJQPF), and
  checks the name against the pushed templates collection before the last-write-wins PUT; a concurrent write after the
  check is not caught.
- R-QYKWR: A successful Save as template closes the launcher and, unless the user moved on, opens Templates on the new
  template.

## Rules

### R-VYHXV: Applying a batch leaves focus where it is

Beyond R-ESBSE: a batch applied by shortcut leaves focus where it is. When the batch's edits remove the focused control,
focus goes to the launcher's search. A key or click between the press that asked for the batch and the frame that draws
its edits, including while the batch waits for the catalog, means the user moved on (R-8E0C9), and focus then stays
where the general recovery puts it, the closest remaining control (R-KR9GC).

enforced_by: test:dispatch_tests.rs::a_shortcut_clearing_the_yolo_question_keeps_focus_and_selection,
test:dispatch_tests.rs::a_shortcut_removing_the_focused_control_moves_focus_to_the_search, review

### R-9H90D: Every template shortcut ends in one dispatcher

In the GPUI app every template shortcut ends in one dispatcher (`dispatch.rs`), given an origin (the ⚡ chord, a number
key, a sequence, the Cmd+J list or the quick switcher) and an ordered list of references (the ⚡ mark, a number key, or
an exact name). The origin decides the banner an incomplete template gets (R-X712X).

enforced_by: test:dispatch_tests.rs::references_resolve_in_order_and_unusable_ones_choose_the_fallback, review

### R-ZXYFC: One row search for three surfaces

One row search (`rows.rs`) is what the quick switcher's templates section, the launcher's `tl:` search and the Cmd+J
list call.

enforced_by: test:rows_tests.rs::rows_match_a_lowercased_substring_in_order_with_summaries_and_shortcuts, review

### R-N5DJ6: Who draws the template rows

The launcher's search draws its rows (`launcher::search` filters them by `rows::matches`, only under `tl:`, in a
Templates group between Agents and Models, each "Template: " and the name), and the sidebar's quick switcher draws the
other two, the Cmd+J list being the switcher in a templates-only mode (`session_list::quick_switcher::Mode::Templates`)
rather than a dialog of its own.

enforced_by: review

### R-T3Z7X: The caller strips the `tl:` label

enforced_by: test:rows_tests.rs::a_leading_tl_label_makes_a_template_query

### R-GZH60: A launch never overtakes an earlier template save

The UI channel's command ordering is what keeps this. The dispatcher keeps no snapshot of the keyboard context or of the
modal epoch (`dispatch.rs` docs): GPUI handles presses in order on one thread, and a shown launcher's moved-on rule
decides whether a prepared launch opens anything. A change to the channel's queues must keep the ordering.

enforced_by: review

### R-TY8RF: Template saves stay last-write-wins

Beyond R-TSDZ2: `PUT` template writes (create, in-place edit, Save as template, Delete Undo) keep last-write-wins
semantics, and the editor's name checks (R-TZWDV, R-E3M68) do not acquire an atomic cross-client reservation. Atomic
renames (`POST /api/template-rename`) still overwrite field edits made to the old template while the editor was open,
but the helm refuses to overwrite another existing template (409).

enforced_by: review

### R-Y3VFW: A rename is one atomic helm write

Renaming a stored template sends one atomic helm rename (`POST /api/template-rename`) carrying the old name, new name
and draft fields (R-HQ281). On failure the helm leaves templates and shortcuts unchanged and the editor keeps the draft
against the old name for retry unless the editor saw the original disappear. The editor refuses a name another template
already has (R-TZWDV) and the helm checks again on rename.

Once a readable catalog update shows the open template has disappeared, the editor keeps the draft as a new template. An
unavailable catalog or disconnect does not count. During a write, remember the disappearance until the reply. Detach on
refusal. A successful rename or deletion retires the old name itself. After a successful save, check the saved name
against the current catalog before acting on a pending departure.

Reusing the old name never reconnects the draft. Both the footer and leave question save it with `PUT` once the catalog
shows its name is free. Neither can rename a replacement or move its shortcuts. An outstanding deletion confirmation
cannot delete the replacement.

enforced_by: test:editor_tests.rs::a_rename_with_both_shortcuts_sends_one_save,
test:fields_tests.rs::the_open_name_always_saves_and_a_rename_must_be_free,
test:editor_tests.rs::a_refused_rename_keeps_the_draft_and_the_list_refusal,
test:editor_tests.rs::a_rename_succeeds_without_readable_preferences,
test:editor_tests.rs::a_missing_source_before_save_creates_the_new_template,
test:editor_tests.rs::footer_save_leaves_a_recreated_template_alone,
test:editor_tests.rs::detached_clean_draft_cannot_overwrite_its_replacement,
test:editor_tests.rs::failed_read_keeps_the_rename_source,
test:editor_tests.rs::refused_rename_remembers_an_intervening_deletion,
test:leave_tests.rs::leave_save_observes_a_deletion_between_frames,
test:leave_tests.rs::deleted_rename_target_detaches_before_departure,
test:leave_tests.rs::permanent_delete_cannot_follow_a_reused_name,
test:leave_tests.rs::stale_duplicate_keeps_edited_draft,
test:leave_tests.rs::discard_cannot_duplicate_a_missing_original,
test:leave_tests.rs::detaching_a_focused_footer_requires_a_fresh_delete

### R-TZWDV: The editor checks names against the pushed collection

The GPUI editor checks a new or changed name against the pushed templates collection, which already holds a save's
result when its reply arrives (the UI channel pushes a command's changes before its reply). While the helm reports that
collection unavailable, or before its first snapshot, a new name cannot be proven free and the save is refused.

enforced_by: test:editor_tests.rs::a_new_name_is_refused_while_the_templates_are_unavailable

### R-95N90: Delete judges the stored template

Beyond R-F116A and R-NNAQK: Delete checks the stored snapshot, not the unsaved draft, against the existing template
shape rules. If it fails, "Delete permanently" asks about the stored name with Cancel focused and warns that there is no
Undo. Cancelling or refusing permanent deletion leaves an earlier Undo on its original timer. Success ends it. Plain
Delete retains the stored template client-side for about ten seconds. Undo freshly reads the names before restoring and
refuses a taken name.

Delete acts only after the editor, stored name, deletion kind and enabled button were presented together. At the press
the same editor must still be open on that stored name and the dialog must have no write of its own in flight. A handler
drawn with a changed label ignores presses until that label appears (R-TS3VJ). After any required confirmation, Delete
removes the current revision under that name with the Undo promise of the label the user saw, even if another writer
changed the template in the meantime (R-NNAQK).

Why: The ordinary save path could not restore a snapshot that fails the shape rules.

enforced_by: test:leave_tests.rs::a_template_failing_save_rules_is_deleted_permanently,
test:leave_tests.rs::permanent_delete_returns_to_the_draft_on_mac_cancel,
test:leave_tests.rs::delete_waits_for_the_editor_opened_after_save,
test:leave_tests.rs::delete_waits_for_the_saved_name_after_rename,
test:leave_tests.rs::delete_waits_for_the_enabled_button_after_save,
test:leave_tests.rs::delete_waits_for_the_repaired_template_after_save,
test:leave_tests.rs::delete_waits_for_the_new_label_after_an_external_repair,
test:leave_tests.rs::delete_waits_for_the_reopened_editor_even_with_the_same_name,
test:leave_tests.rs::the_label_the_user_saw_decides_the_undo,
test:leave_tests.rs::undo_refuses_a_taken_name_and_keeps_a_spaced_one

### R-DP1WE: The undo notice belongs to the mounted dialog

Refines R-F116A.

enforced_by: test:leave_tests.rs::undo_lasts_ten_seconds_a_later_delete_replaces_it_and_closing_ends_it

### R-RTA1T: Unavailable templates refuse every press

enforced_by: test:dispatch_tests.rs::unavailable_templates_refuse_a_press_on_the_page,
test:dispatch_tests.rs::a_missing_mark_or_failed_read_refuses_in_the_launcher

### R-FW585: Where an unusable reference sends the user

Refines R-K4BPH.

enforced_by: test:dispatch_tests.rs::a_missing_or_unusable_mark_opens_templates_with_its_hint,
test:dispatch_tests.rs::an_unbound_number_key_opens_templates_with_its_hint

### R-X712X: Banners follow the origin

Beyond R-4FH5Z: Template dispatch carries an explicit origin: number key, bolt chord, template list, quick switcher, or
sequence. Incomplete bolt, list (Cmd+J) and quick-switcher choices say the template needs more choices; any incomplete
sequence says its combined setup is incomplete (`templates::dispatch::incomplete_banner`).

enforced_by: test:dispatch_tests.rs::the_incomplete_banner_follows_the_origin

### R-XENXN: A banner lasts until the draft is edited

Beyond R-S53ZM: New opens with the banner, or with a quick launch's refusal, as a field the launcher draws until the
draft is next edited (`launcher::view::Note`). The banner sits below the launcher actions and points back to the form
above it. The refusal ("Not launched." first) is shown below the command field as one plain line in the warning ink, as
every template refusal in the launcher is.

enforced_by: test:dispatch_tests.rs::a_click_on_the_banner_keeps_it_and_a_tab_choice_takes_it_away, review

### R-REJTJ: Every banner expires about six seconds after applying

Beyond R-S53ZM: A banner also goes on its own six seconds after its batch applied, whatever the origin (R-S53ZM and
R-KANNM name only the number-key and sequence banners and are silent on the others). It is one deadline the launcher
keeps beside the note, started only once application has finished. A prepared launcher that waits behind the launch
notice spends the interval there too.

Why: Started after application finishes so a slow catalog read cannot spend the viewing interval.

enforced_by: test:dispatch_tests.rs::a_partial_number_key_opens_new_with_the_prefix_banner_for_six_seconds, review

### R-XEKMZ: A switcher pick's banner and refusals

Beyond R-4FH5Z: "Not launched." is left out because nothing was launching.

enforced_by: test:rows_tests.rs::a_switcher_picks_refusals_are_the_old_switchers_words

### R-TD05W: Quick launch row and Cmd+J picks dispatch afresh

The Quick launch row is the ⚡ chord's dispatch with the switcher origin while the mark is the one the row drew. If the
mark has changed or been cleared since, the row dispatches the name it drew, and a row that offered "Mark a template"
opens Templates. A Cmd+J pick is the dispatch of the picked name with the list origin (`rows::launch_from_list`). A name
is resolved afresh, so a template deleted between a frame and the press opens New with "Template … is no longer
available".

enforced_by: test:rows_tests.rs::the_quick_launch_row_names_the_mark_and_launches_or_opens_templates,
test:rows_tests.rs::the_quick_launch_row_starts_the_template_it_named,
test:rows_tests.rs::the_quick_launch_row_starts_its_template_after_the_mark_is_cleared,
test:rows_tests.rs::a_quick_launch_row_that_named_no_template_opens_templates,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs::a_click_on_the_quick_launch_row_starts_the_template_it_shows,
test:crates/gui/farhelm-gui/src/session_list/quick_switcher/template_list_tests.rs::a_pick_uses_the_template_as_the_store_holds_it_now

### R-QR5S8: A refused batch applies nothing and says so in the launcher

Beyond R-Y78T9: A refusal applies nothing from the batch; model text typed before the press is still applied first
(R-BFTM7). It is shown as its own alert below the command field, beside the field's own refusal of a held field, until
the next press of Launch or the next edit. Inside the launcher, a missing ⚡ mark or an unbound number key refuses
there, without opening the Templates dialog.

enforced_by: test:dispatch_tests.rs::a_missing_mark_or_failed_read_refuses_in_the_launcher,
test:dispatch_tests.rs::a_press_after_a_shortcut_refusal_shows_its_own_reason

### R-E3M68: Save as template validates like the editor

Beyond R-7TM3J: The inline panel freezes its candidate (including host installation identity, folder, and any
installation mismatch from R-EJQPF) when it opens, so a host retarget while the panel is open neither rewrites nor
re-checks it. On Save it removes unchecked fields through the editor's field identities, refuses saving a captured
host/folder installation mismatch while both Host and a folder Destination remain checked (unticking either clears the
refusal), validates through the editor's compatibility rules and `check_template_shape`, and checks the name against the
templates collection the helm pushes before the existing last-write-wins PUT. That collection is the fresh read, since
the helm pushes every change, and one this window makes before its reply. This refuses ordinary collisions, not a
concurrent write after the check; there is no new endpoint or version check.

enforced_by: test:save_tests.rs::a_spaced_or_taken_name_is_refused_without_a_write,
test:save_tests.rs::a_moved_folder_saves_only_apart_from_its_host,
test:save_tests.rs::an_open_panel_keeps_the_installation_and_folder_it_offered,
test:save_tests.rs::reopening_after_a_host_or_folder_pick_allows_both_fields,
test:crates/gui/farhelm-gui/src/launcher/folder_default_tests.rs::picking_the_host_again_allows_saving_a_pending_default

### R-QYKWR: A saved template opens in Templates

Beyond R-THAAP: A successful save closes the launcher and, unless the user moved on while it was out, opens the
Templates dialog on the new template from the store, which already holds it when the reply arrives.

enforced_by: test:save_tests.rs::enter_saves_the_checked_fields_and_opens_the_new_template,
test:save_tests.rs::a_save_the_user_moved_on_from_opens_no_dialog
