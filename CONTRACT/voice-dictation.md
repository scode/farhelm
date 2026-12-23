+++
kind = "area"
scope = "Voice prompts on macOS, hold or tap to talk, microphone choice and readiness, cancellation, WAV upload and safe submission"
+++

# Voice dictation

Farhelm gives the agent the recording so a model that understands audio can interpret it in the context of the session.
Whether the agent can do that depends on the agent and model. Farhelm does no transcription and makes no new network
connection for dictation.

## Summary

- R-6VHWT: On macOS hold Right Option by default to talk or tap to toggle in the focused live agent terminal or prompt
  editor outside IME composition. Ignore repeats. A chord or terminal grid press cancels the lone modifier gesture.
  Consume the key that cancels an active hold and its repeats in Farhelm. This takes precedence over ordinary Farhelm
  shortcuts and editing, after armed capture and Escape’s existing priorities (R-2P4J5). Mouse presses pass through. See
  detail for system and input method limits. Leave a prompt already being sent alone. Keep typing live in hands-free
  mode. Refuse shell tabs.
- R-AM5N4: Rebind in Settings to a side-specific modifier, modifier chord or F5–F12, excluding fixed shortcuts. Escape
  cancels rebinding without closing Settings. Keyboard shortcuts shows the current binding on macOS.
- R-PPJJJ: Choose the system default or pin a microphone from the recording pill, session bar or Settings. Switching
  works live. Report a missing input without falling back. After a failed switch keep earlier segments for an explicit
  hands-free retry until cancellation, including loss of window activation. If a pause or an attempt to open a
  replacement lasts ten minutes, discard the saved audio with an error (R-2P4J5).
- R-CTAZT: You can edit or reset the preamble. The configuration bundle carries the shortcut and preamble and leaves the
  microphone choice local. Apply the same validation on import, including the 2,000-character ASCII allowlist.
- R-EF4P7: Only the first real audio buffer turns amber Opening microphone into green Listening. Show the live level and
  elapsed time without resizing the terminal. Expose both states to assistive technology. While a lone modifier is held
  to record, show and expose to assistive technology that pressing another key cancels the recording. Show this hint
  only during that hold. Follow the placement, controls and motion limits below, including reduced motion.
- R-2P4J5: An open recording prevents idle auto-suspend. If the host suspends, discard the recording and say why. Cancel
  discards it too, as does plain Escape after keyboard capture, focus-taking layers and the half-second guard (also
  cancel any sidebar drag or Shift sweep). Losing the target, UI reset, displacement and quit discard it, as does window
  deactivation during a hold or while waiting to retry an input. After ten minutes opening any microphone (including a
  live switch) or paused waiting for a replacement, discard all segments, release the hold (R-AM9XZ) and show a
  persistent, actionable error even in an inactive window. Warn if macOS cannot confirm the mic stopped.
- R-MC1DX: Send closes the microphone and uploads an in-memory WAV as a session attachment. At ten minutes of audio send
  automatically and tell the user. Never upload empty audio.
- R-D30DP: Type nothing for a reported Waiting status at delivery or after a switch, detach or inert state. Show the
  uploaded path or report the interruption. Otherwise paste the preamble and shell-safe path into the original live
  terminal. Skip Enter for unknown status, or if from when Send stops capture (or automatic send hands off) through
  upload any terminal input arrives, a focus-taking layer is open at any point, or marked text is present at either end
  or when the audio is handed over for upload. A missed permission prompt can still receive Enter.
- R-27FD6: For a directly integrated agent, check the attachment limit before recording. Preserve drafts and IME
  composition. Attach the WAV as a removable chip. Insert the preamble literally even for a later Enter, except during
  composition (explain the omission). Auto-send only into an otherwise empty draft on the same visible live surface with
  no history walk, other upload, permission request, waiting form (open or put away) or focus-taking layer. Bypass
  slash-command dispatch.

## Rules

### R-6VHWT: Hold or tap

Only a local user can start recording. The shortcut works in the focused live agent terminal or directly integrated
agent's prompt editor. It starts nothing in a direct agent's open form (R-YC4WY), whose text field takes no dictation.
Leave marked text to the input method (R-DKAHM, R-M0DN7). Refuse visibly in a plain shell tab (R-K1MAG). Auto-submitting
there could run a shell command. On Linux Farhelm cannot recognize a lone modifier, including the default Right Option.
Only a configured key or chord shows the message that dictation requires macOS (R-VZAZZ).

Start opening the microphone on the press. Hold for about 300 ms or longer and release to stop and send. Release sooner
to keep recording hands-free until the next press or a click on Send. Ignore held repeats. The default distinguishes
Right Option from Left Option.

If another key or a press on the terminal grid joins a lone modifier before release, immediately discard any recording
started by that press. When that key cancels an active hold, consume the cancelling press and its repeats in Farhelm,
even if the modifier comes up first. This takes precedence over ordinary Farhelm shortcuts and editing, after armed
capture and Escape’s existing priorities (R-2P4J5). Do not run a shortcut, send terminal input, edit a draft, or answer
a permission request or a form with that press. Fresh presses follow the usual rules, including the Escape guard
(R-REG31). Leave mouse input alone. This applies to keys Farhelm handles. It cannot prevent actions macOS or an input
method already took.

A fresh modifier gesture cannot cancel a prompt already draining its last buffer for sending. Ordinary typing stays live
in hands-free mode. A chord there cancels only the pending stop. A lone modifier stops hands-free recording on release,
once it is clear that it wasn't a chord.

enforced_by: test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_hold_waits_for_pcm_then_hands_off_one_wav,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_option_chords_cancel_only_a_live_hold,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_cancel_repeats_cannot_affect_the_next_hold,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_cancel_precedes_command_shortcuts,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_option_drag_disarms_only_the_lone_press,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_chord_ends_once_on_key_or_modifier_release,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_switch_keeps_the_audio_and_the_limit, review

### R-AM5N4: Changing the shortcut

Settings → General → Voice is searchable. Click to capture a press. A lone Option, Command, Control or Shift counts only
on release, with its side and no other key pressed. Also accept a modifier with a key, or F5 through F12. Reject bare
typing keys and collisions with fixed Farhelm shortcuts. Escape cancels capture and leaves Settings open. The macOS
Keyboard shortcuts dialog reflects the saved preference.

enforced_by: test:crates/gui/farhelm-gui/src/settings/voice_tests.rs::escape_cancels_rebinding_without_closing_settings,
test:crates/gui/farhelm-gui/src/settings/search/tests.rs::voice_search_targets_each_control,
test:crates/gui/farhelm-gui/src/shortcuts/tests.rs::voice_shows_the_configured_shortcut_only_on_the_mac,
test:crates/gui/farhelm-gui/src/actions_tests.rs::voice_reservations_cover_fixed_shortcuts_on_both_platforms, review

### R-PPJJJ: Choosing an input

System Default follows the current macOS input. Choosing a particular microphone pins its CoreAudio UID. Query inputs
afresh on opening Voice in Settings, opening a picker and starting capture. Escape device names for display (R-07RYQ).
The recording pill's device chip, the compact button in the session details bar and Settings share the choice. A change
during capture switches microphones without restarting the app. Omit the resting button on Linux.

If the pinned device is missing or disconnects, report it in the recording pill and offer System Default and the other
connected microphones right there. Never substitute another input silently. If opening a replacement device fails, keep
the earlier completed segments and show that recording is paused. Only an explicit input choice can resume that prompt
hands-free. Escape, losing window activation or losing the target discards the saved segments while paused. The pause
and each attempt to open a replacement have separate ten-minute limits. If either expires, discard the saved segments
and report the error (R-2P4J5). A switch that times out never starts another pause.

enforced_by: test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_switch_keeps_the_audio_and_the_limit,
test:crates/gui/farhelm-gui/src/settings/voice_tests.rs::opening_the_list_refreshes_inputs_and_a_refusal_restores_the_pin,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_pill_switches_the_live_microphone_after_save,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_settings_switches_the_live_microphone_after_save,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_failed_switch_waits_for_a_device_before_resuming,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_paused_retry_times_out,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_live_switch_opening_times_out,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_paused_audio_is_discarded_on_escape_blur_or_switch, review

### R-CTAZT: What goes with the audio

Settings → General → Voice lets the user edit the preamble and reset it to this default.

> Here is my next prompt. Please consume it multimodally, without external transcription, if possible. Echo back your
> interpretation of what was said, and then act upon it:

Accept up to 2,000 ASCII characters, at least one other than space. Only letters, digits, ordinary spaces and
`. , : ; ! ? ' " - _ ( ) /` are allowed. Validate the shortcut and preamble on every platform, including on import.
Import keeps the receiving helm's microphone choice. A pinned device UID never goes into an export (R-YDKKK).

enforced_by: test:crates/farhelm-proto/src/voice.rs::preamble_is_one_bounded_line_of_prose,
test:crates/gui/farhelm-gui/src/settings/voice_tests.rs::a_failed_preamble_save_keeps_the_draft,
test:crates/farhelm-helm/src/preferences.rs::voice_preferences_validate_and_clear_independently, review

### R-EF4P7: When to speak

Fresh installs and updates include the microphone permission explanation macOS requires. Report permission and capture
failures with a concrete next step. Keep the status at amber **Opening microphone…** until the first nonempty PCM buffer
arrives. Permission, a successful start request and elapsed time are all insufficient. Switch immediately to green
**Listening — speak now** on that first buffer, even if silent.

Expose both states as an accessible status (`Role::Status`). While a lone modifier is held to record, show and expose to
assistive technology that pressing another key cancels the recording. Show this hint only during that hold. In both
states, center “Keep holding and press any other key to cancel.” below the microphone row without taking focus. Wrap the
hint when needed.

In a terminal, pulse an inset amber glow inside any host frame, then show steady green. Float the interactive pill at
bottom center inside the pane, below dialogs, menus and link disclosures. Neither the grid nor the PTY changes size. In
a directly integrated agent show the status above the composer in normal flow. Show the input, elapsed seconds and RMS
level, plus Send and Cancel in hands-free mode. Use the shared one-second clock for elapsed time. Animate only in active
windows, at most ten times a second, and stay static under reduced motion.

enforced_by: check:scripts/test-install-sh.sh,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_cancel_hint_follows_the_hold,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_pill_waits_for_ready_and_keeps_the_mic_after_refusal,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_hold_waits_for_pcm_then_hands_off_one_wav, review

### R-2P4J5: Discarding a recording

Cancel or plain Escape discards the recording without uploading. This includes waiting for a replacement input after a
failed switch (R-PPJJJ). Close the microphone if open. Armed keyboard capture, open focus-taking layers and the
half-second Escape guard take precedence (R-ZTWH0, R-Y35VV, R-REG31). When Escape discards a recording, it also cancels
any sidebar drag or Shift sweep. Switching sessions or tabs, closing the target tab, UI-session reset, displacement and
Quit all cancel immediately. Losing window activation during a hold cancels too, since the release might go to another
window. Late permission or audio callbacks cannot revive a cancelled capture or affect a later one. If macOS cannot
confirm that the microphone stopped, warn the user even after cancellation.

Each attempt to open a microphone, including a live switch, has ten minutes to get the first nonempty buffer. Time spent
waiting for macOS permission counts. Each pause waiting for a replacement input after a microphone error gets its own
ten minutes. If either wait times out, cancel immediately, discard all earlier segments and release the hold (R-AM9XZ).
Leave a window notice explaining what timed out and how to try again, even if the window was inactive. Neither wait uses
up any of the ten minutes of audio (R-MC1DX).

The desktop app tells the helm to keep the target's sandbox awake while opening the microphone, listening or waiting for
a replacement input. Ending or cancelling the recording, disconnecting from the helm or quitting releases the hold and
restarts the full idle interval (R-AM9XZ). This only prevents idle auto-suspend. If the target host suspends during
recording, including by the user's own Suspend or outside Farhelm, stop immediately and show a notice saying the
recording was discarded because the host was suspended.

enforced_by: test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_escape_after_the_open_menu,
test:crates/farhelm-helm/src/ui_channel_tests.rs::voice_recording_blocks_idle_until_stop_or_disconnect,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_escape_cancels_a_sidebar_sweep_and_recording,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_cancellation_drops_pending_streams,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_opening_times_out_in_an_inactive_window,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_paused_retry_times_out,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_live_switch_opening_times_out,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_listening_outlasts_the_opening_deadline,
test:crates/gui/farhelm-gui/src/voice/tests.rs::shutdown_warning_outlives_cancelled_capture,
test:crates/gui/farhelm-gui/src/bootstrap.rs::quit_stops_recording_before_host_cleanup, review

### R-MC1DX: From microphone to attachment

On send, stop capture and remove the recording indicator immediately. Hand the audio to the ordinary attachment queue as
`voice-<n>.wav` (16 kHz mono 16-bit PCM, encoded in memory). At ten minutes of audio stop and send what was recorded
with a brief notice. Never upload an empty recording. The usual upload progress, failures, interruption notices and file
lifetime apply (R-3N6VC, R-A24HN, R-FGZ0Q).

enforced_by: test:crates/gui/farhelm-gui/src/voice/tests.rs::ten_minute_limit,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_hold_waits_for_pcm_then_hands_off_one_wav, review

### R-D30DP: A terminal prompt

When the upload succeeds, check the status the session row carries at delivery, ignoring the blocked mark (R-3N5WK). If
the status reads Waiting, type nothing and show the uploaded path in the attachment failure strip. Do the same if the
terminal detached, became inert or the user switched tabs or sessions during upload. Switching back does not restore
permission to type.

Otherwise paste the preamble, a space, the shell-safe host path and a trailing space in one ordinary terminal paste,
bracketed when enabled. If the status is unknown, stop there. Follow the paste with Enter (`\r`) only if the status is
known, and from when Send stops capture (including draining the final audio buffer, or from handoff on the ten-minute
automatic send) through upload completion, no terminal input arrived, no focus-taking layer was open or opened and no
marked text was present at either end or when the audio was handed over for upload. If the microphone fails after Send
and the user resumes the saved recording (R-PPJJJ), only the next Send counts, or the handoff if it reaches the
ten-minute limit.

Status detection is heuristic (R-4MQ7F). After a supervisor restart the helm keeps the last known status, if any, while
the supervisor reports unknown (R-PR742). An agent last seen idle can still get Enter during that interval. If Farhelm
misses a permission question, the automatic Enter can approve an action the user never meant to authorize.

enforced_by:
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_voice_upload_pastes_the_prompt_and_then_submits,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_voice_upload_shows_the_path_instead_of_answering_a_waiting_agent,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_voice_upload_leaves_enter_to_the_user_for_unknown_status,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::typing_during_a_voice_upload_keeps_the_paste_but_suppresses_enter,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_dialog_opened_and_closed_during_a_voice_upload_suppresses_enter,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_typing_while_the_last_audio_drains_suppresses_enter,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_dialog_while_the_last_audio_drains_suppresses_enter,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_composition_at_send_suppresses_enter,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_composition_at_the_handover_suppresses_enter,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_cap_watches_for_input_from_the_handoff,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_retry_after_a_failed_send_watches_from_the_new_send,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_voice_upload_never_types_through_a_reconnect,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_tab_switch_disarms_pending_voice_uploads, review

### R-27FD6: A directly integrated agent's prompt

Check for room under the 32-attachment limit (R-PRYFD) before opening the microphone. After upload, add the WAV as a
removable chip and insert the preamble without replacing draft text. Auto-send only if the editor was empty, no history
walk, other attachment or unfinished upload is present (R-F8PMQ), the same live surface is visible and ready to send and
no focus-taking layer, permission request (R-N40W8) or waiting form (R-YC4WY, open or put away) is present. Otherwise
keep the prompt as a draft. Respect parked and closed surface rules (R-CZFGC) and the usual prompt and attachment
bounds. If the user started composing marked text during upload, leave the composition intact and explain that only the
WAV was attached. Submit directly as a user prompt. Even a preamble of `/clear` must never dispatch a built-in command
(R-QHC43, R-P8XKC).

enforced_by:
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_dictated_prompt_stays_a_draft_while_a_form_waits,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::voice_checks_attachment_slots_before_capture,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::voice_sends_clear_as_a_prompt,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::voice_during_an_ask_only_prepares_the_draft,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::voice_appends_to_a_late_draft,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::voice_preserves_the_draft_set_aside_during_a_walk,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::voice_loses_auto_send_when_the_view_is_hidden, review
