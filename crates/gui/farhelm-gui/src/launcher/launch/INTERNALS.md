# Launcher dispatch and wake: internals

Rules for changing launcher confirmation questions, permission escalation notices, waking a host and refused creates.
When escalation is checked and what it compares, the source warning a launch answer waits for, and Restart with are in
the parent's `INTERNALS.md`.

## Summary

**Questions**

- R-0N5E1: Goal inspection holds the launch slot and operation key. Recheck the submission and source warnings before
  dispatch, including when the user answers from a returned form.
- R-WG0N3: The launcher observes the launch slot as well as the store. When another launch stops being busy, an open
  YOLO or sandbox confirmation waits for a presented frame before its launch answers count (R-45WFZ, R-G9KB0).
- R-ZZS4P: Hook-setup continues the launch only if available and the destination still matches; otherwise a successful
  save asks for a fresh press.
- R-ZS29Q: Hook-setup "Launch without" ("Replace without" in Replace with) makes no settings write.
- R-0Y1C2: Set up and launch (Set up and replace in Replace with) uses the prompt's inline fallible answer to wait for
  the setting save before starting.
- R-MN60Z: Settings and the launcher write the setting via the same route; accepted setup launches only after a
  successful write.
- R-NGHY8: Hook-setup while checkout preview loads is refused until a fresh press after ready; YOLO waits for the
  preview instead.

**Permission escalation notice**

- R-VBMRS: The escalation notice keeps the draft from before the agent switch or template batch and raw editor
  ownership, never retry intent, connection evidence, or caches.
- R-VWK8B: Undo invalidates in-flight browse/preview work and retires the draft's create/replace authority.
- R-188T6: Notice generations fence queued Undo, dismiss, and expiry; a new opening or prefill clears the notice.
- R-V6FWR: The banner shows for 8 s, pausing while hovered, focused or held by either Restart setup save (R-5BEXS).
  Window inactivity alone never pauses it.
- R-HQQK0: When the notice's controls go away, focus returns through the launcher's existing focus helper.

**Waking a host**

- R-0MWZD: Each window's launcher owns its wake, sending Resume under a per-wake deterministic tag and waiting for
  pushed host state on the same installation before creating.
- R-NADRT: A failed outcome under the launcher's tag ends the wake unless already connected; other tags and ready
  outcomes change nothing.
- R-4EK5D: Retry only the busy marker once per second within a shared 60 s budget paused during accepted requests and
  Resuming.

**Refused creates**

- R-QH0VN: Drop create identity on definitely-unaccepted markers so fixing a folder starts a fresh attempt; never treat
  uncertain/partial attempts as settled.

## Rules

### R-0N5E1: Keep the submission through goal inspection

Keep the draft hidden during inspection (R-81NH1). Reserve the operation key without telling the outbox the run is being
replaced. A reset drops the wait. A failed check brings the form back with the refusal. A question brings it back with
Cancel focused above the editable draft. If the user moved on, offer the form through the usual notice instead of moving
focus (R-G2CDR).

Check the host, connection, installation, stored launch, draft's request and source consent when the inspection arrives
and again on confirmation. A new local draft on a session about to be replaced can change what the user would lose even
when the helm would accept exactly the same request. On a mismatch require a fresh press. An inactive goal can proceed
while hidden, keeping the original press as the point from which to judge later input.

enforced_by: review

### R-WG0N3: A waiting confirmation becoming available

Only confirmations a launcher owns follow this. Plain Replace's does not.

Why: An accepted environment create and a hidden quick-launch preparation can end without an operation-store change.
Without a new frame the user could still see disabled buttons when a press would start a session.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_hidden_preparation_ending_releases_the_yolo_question,
test:crates/gui/farhelm-gui/src/launcher/sandbox_view_tests.rs::the_waiting_sandbox_answer_needs_a_frame_after_a_run_ends

### R-ZZS4P: When the hook-setup answer continues

enforced_by: test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::hook_setup_success_continues_the_launch_once,
test:crates/gui/farhelm-gui/src/launcher/folder_default_tests.rs::hook_setup_does_not_launch_into_a_folder_that_arrived_during_the_save

### R-ZS29Q: Launch without writes nothing

enforced_by: review

### R-0Y1C2: Set up and launch waits for the save

The fallible answer is the prompt's inline contract for an answer whose own write can fail.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::hook_setup_launch_waits_for_consent_and_keeps_the_one_off_answer,
review

### R-MN60Z: One setting route, written before launching

Beyond R-MDAXG (the answer that turns setup on saves the setting before launching), the launcher and Settings use the
same route, and only a successful write lets the launch go.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::hook_setup_success_continues_the_launch_once,
review

### R-NGHY8: A loading preview refuses a continuation

A hook-setup answer that continues while a connected checkout's preview is still loading is refused, and the user must
press Launch again after the preview is ready (`continue_launch` in
`crates/gui/farhelm-gui/src/launcher/view/hook_question.rs`). The YOLO answer is not refused this way; it waits for the
preview (R-SK9D8).

enforced_by: review

### R-VBMRS: What the notice keeps

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::an_escalating_switch_shows_the_banner_and_undo_restores_the_draft,
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::a_template_reset_warns_and_undo_restores_the_original_tab,
review

### R-VWK8B: Undo retires in-flight authority

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/browse_tests.rs::undo_retires_a_pending_browse_even_for_the_same_folder,
test:crates/gui/farhelm-gui/src/launcher/browse_tests.rs::undo_keeps_a_completed_listing_for_the_same_folder, review

### R-188T6: Notice generations

A queued Undo belongs to the launcher opening that showed the notice. It cannot restore one source’s draft into another
Clone or Replace with form.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::a_later_switch_clears_the_banner,
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::old_banner_buttons_leave_a_newer_reset_alone, review

### R-V6FWR: The banner's eight seconds

Beyond R-2456G (the banner, its timing and motion), the slide and the permission outline's fade are the component
layer's one-shot transitions keyed on the banner's generation, and the eight seconds are a ticker deadline
(`crates/gui/farhelm-gui/src/launcher/view/escalation.rs`).

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::the_banner_shows_eight_seconds_unless_hovered_or_focused,
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::either_setup_save_pauses_undo_with_the_remaining_time,
review

### R-HQQK0: Focus after the notice

The controls are Undo and dismiss; focus is returned, not dropped.

enforced_by: review

### R-0MWZD: The launcher owns its wake

The tag is the process ID, the time the app minted its first tag and a counter, with no randomness.

Why: the helm keeps only the latest tagged outcome per host and grants nothing for a tag, so no randomness is needed.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::the_launchers_resume_carries_one_tag_per_wake,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_wake_uses_the_fresh_connection_and_the_unsuffixed_host_name,
review

### R-NADRT: Wake outcomes under the launcher's tag

Beyond R-HPPWE (a failed own Resume returns the draft at once with the reason), the outcome is read from the hosts list,
and only the launcher's own tag counts.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_late_resume_failure_keeps_the_provider_diagnosis,
review

### R-4EK5D: Retrying a busy host

Beyond R-6J06Y (the launch keeps retrying within one minute while another operation holds the host), only the busy
marker is retried, once a second.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_busy_wake_retries_then_fails_on_a_new_suspension,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_host_that_stays_busy_ends_the_launch_after_a_minute,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::waiting_on_an_accepted_resume_does_not_spend_the_busy_minute,
review

### R-QH0VN: A create the helm proves unaccepted is settled

The marker is the helm's `create_unaccepted` (`HelmMarker::CreateUnaccepted`). The GUI sends no request keys (R-8BYNK),
so the identity the launcher drops is the attempt itself: a refusal carrying the marker reads as not launched, and the
next press of Launch, once the missing folder is repaired, sends a fresh create with the same draft. A refusal without
the marker is not treated as settled, so recovery after an uncertain or partly successful attempt is unchanged.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::replace_with_can_retry_the_unchanged_draft_after_a_folder_refusal,
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::a_create_the_host_never_accepted_is_not_launched,
test:crates/gui/farhelm-gui/src/launcher/launch_tests.rs::a_timed_out_create_comes_back_without_not_launched
