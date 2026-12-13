# Launcher dispatch and wake: internals

Rules for changing launcher confirmation questions, permission escalation notices, waking a host, Restart with, and
refused creates.

## Summary

**Questions**

- R-ZZS4P: The hook-setup answer continues the launch only if the answered launch was available and its destination
  still matches; otherwise a successful save asks for a fresh press beside the launch button.
- R-ZS29Q: The hook-setup question's "Launch without" makes no settings write.
- R-0Y1C2: The launcher's Set up and launch confirmation uses the prompt's inline fallible answer to wait for the
  setting to save before starting the session.
- R-MN60Z: Settings and the launcher's first-pick question write the setting through the same route, and the launcher
  sends a launch that accepted setup only after a successful write.
- R-SK9D8: A launch answer can act only once its source warning has been shown; the YOLO answer carries that permission
  through a setting write or a preview wait, the hook-setup answer through its setting write.
- R-NGHY8: A hook-setup answer that continues while the checkout preview is still loading is refused until a fresh press
  after the preview is ready; the YOLO answer waits for the preview instead.

**Permission escalation notice**

- R-TBNWK: The escalation check runs on completed agent-switch transactions, including cross-agent model picks and
  search, and a template is compared after its full replay.
- R-T7TEN: Between harnesses the check compares effective permissions; before the first harness only an explicit
  permission choice can trigger it.
- R-T0FGA: Switching to or from a shell makes no escalation comparison.
- R-VBMRS: The one escalation notice keeps the complete pre-switch draft and raw editor ownership, never retry intent,
  connection evidence or cache contents.
- R-VWK8B: Undo invalidates browse and preview work in flight and retires the draft's ordinary create or replace
  authority.
- R-188T6: Notice generations fence queued Undo, dismiss and expiry; a new launcher opening or prefill clears the
  notice, so no other source's draft is restored.
- R-V6FWR: The banner shows for eight seconds counted only while neither hovered nor focused, and keeps counting while
  the window is inactive.
- R-HQQK0: When the notice's controls go away, focus returns through the launcher's existing focus helper.

**Restart with**

- R-AVXBQ: Restart with offers a directly integrated agent's launch, which has no resume command, by the launch's stream
  kind, and words its required conversation field by stream kind so it holds in every capture state the app cannot tell
  apart: no claim of a resume command or of a capture either way, a call for a launch whose agent can continue the
  conversation, and a pointer to the error of a start or Restart that could not continue a conversation for the ID.

**Waking a host**

- R-0MWZD: Each window's launcher owns its wake: it sends the ordinary Resume under a deterministic request tag of its
  own, one per wake, and waits for pushed host state on the same installation before it sends the create.
- R-NADRT: A failed outcome under the launcher's own tag ends the wake at once with the helm's reason unless the host
  already connected; other tags' outcomes, and a ready one under its own, change nothing.
- R-4EK5D: The launcher retries only the busy marker, once a second within a shared 60-second budget that the accepted
  request and the provider's Resuming phase pause.

**Refused creates**

- R-QH0VN: Launchers drop a create identity on the definitely-unaccepted marker, so fixing a missing folder and pressing
  Launch again starts a fresh attempt; an uncertain or partly successful attempt is never treated as settled.

## Rules

### R-ZZS4P: When the hook-setup answer continues

enforced_by: test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::hook_setup_success_continues_the_launch_once,
test:crates/gui/farhelm-gui/src/launcher/folder_default_tests.rs::hook_setup_reports_the_save_after_the_user_edits_the_destination

### R-ZS29Q: Launch without writes nothing

enforced_by: review

### R-0Y1C2: Set up and launch waits for the save

The fallible answer is the prompt's inline contract for an answer whose own write can fail.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::hook_setup_launch_waits_for_consent_and_keeps_the_one_off_answer,
review

### R-MN60Z: One setting route, written before launching

Beyond R-MDAXG (Set up and launch saves the setting before launching), the launcher and Settings use the same route, and
only a successful write lets the launch go.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::hook_setup_success_continues_the_launch_once,
review

### R-SK9D8: Answers act after their source warning

Each launch answer can act once its source warning has been shown. The YOLO answer carries that permission through a
setting write or a wait for the checkout preview: it waits for a loading preview and then submits
(`Launcher::submit_or_wait_for_preview` in `crates/gui/farhelm-gui/src/launcher/view/checkout.rs`). The hook-setup
answer carries it through its setting write, and a loading preview refuses it (R-NGHY8).

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs::a_hook_setup_answer_keeps_the_replace_warning_it_showed,
review

### R-NGHY8: A loading preview refuses a continuation

A hook-setup answer that continues while a connected checkout's preview is still loading is refused, and the user must
press Launch again after the preview is ready (`continue_launch` in
`crates/gui/farhelm-gui/src/launcher/view/hook_question.rs`). The YOLO answer is not refused this way; it waits for the
preview (R-SK9D8).

enforced_by: review

### R-TBNWK: When escalation is checked

A template's explicit permission is a deliberate choice, not an automatic fallback, so the comparison runs after the
template's full replay, not after each inner edit.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/draft_tests.rs::a_cross_agent_model_pick_can_raise_the_banner,
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::a_cross_agent_model_pick_shows_the_escalation_banner,
review

### R-T7TEN: What the escalation check compares

Beyond R-2456G (the banner on an automatic move to a more dangerous permission), effective permissions include passive
memory seeds; before the first harness a passive memory seed or a displayed default cannot trigger the notice.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/draft_tests.rs::the_first_agent_escalates_only_a_deliberate_choice, review

### R-T0FGA: Shells skip escalation

Why: a shell has no permission mode.

enforced_by: review

### R-VBMRS: What the notice keeps

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::an_escalating_switch_shows_the_banner_and_undo_restores_the_draft,
review

### R-VWK8B: Undo retires in-flight authority

enforced_by: review

### R-188T6: Notice generations

Undo also checks the live launcher opening generation, so a mounted Clone or Replace reseed cannot receive another
source's saved draft.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::a_later_switch_clears_the_banner, review

### R-V6FWR: The banner's eight seconds

Beyond R-2456G (the banner, its timing and motion), the slide and the permission outline's fade are the component
layer's one-shot transitions keyed on the banner's generation, and the eight seconds are a ticker deadline
(`crates/gui/farhelm-gui/src/launcher/view/escalation.rs`).

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::the_banner_shows_eight_seconds_unless_hovered_or_focused,
review

### R-HQQK0: Focus after the notice

The controls are Undo and dismiss; focus is returned, not dropped.

enforced_by: review

### R-AVXBQ: Restart with for a directly integrated agent

This is how the launcher delivers R-0B625's directly integrated half. The editor's baseline (`RestartBaseline::of`) and
the menu's greyed reason (`entry::restart_with_reason`) both ask `SessionLaunch::has_resume`, which answers for a
directly integrated agent by `AgentKind::stream_kind`. They ask the same question so the menu never offers an entry that
opens nothing, and neither names a harness (R-48XTJ).

The conversation field is required while the session's offer is not `resume`, the only thing the app knows about the
capture. For a terminal agent that means nothing resumable is captured. For a directly integrated agent it can mean,
among other states the app cannot tell apart, that nothing is captured yet (the agent never answered its first session
request), that the current run's agent can continue no conversation and so captures none, or that the session keeps a
conversation an earlier run captured which its current run cannot continue, whose ID the failed Restart's error names
(the supervisor's `direct_agent` R-A6JEC). While the current run can continue no conversation, the supervisor refuses a
Restart with the same launch, named or not (R-A6JEC; `service/core` R-8J5JV). So the field's explanation is chosen by
stream kind in `crates/gui/farhelm-gui/src/launcher/view/more_options.rs`. The directly integrated one is worded to be
true in every state: Farhelm has no conversation it can resume, the conversation entered needs a launch whose agent can
continue it, and the error of a start or Restart that could not continue a conversation names the ID to enter.

What the editor offers such a launch is the launcher's ordinary per-harness answer (R-V600X), so a Restart with cannot
send a choice the launcher would refuse; Antigravity (ACP) has no Custom permission.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::a_direct_agents_restart_with_requires_a_conversation_while_none_can_be_resumed,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::a_direct_agents_restart_with_needs_no_conversation_once_it_can_resume,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::a_direct_agents_restart_with_offers_the_launchers_own_choices,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::restart_with_names_why_it_is_not_offered,
test:crates/gui/farhelm-gui/src/launcher/draft_tests.rs::restart_with_is_offered_for_a_directly_integrated_launch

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
