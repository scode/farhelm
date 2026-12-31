+++
kind = "area"
scope = "Voice prompts on macOS, hold or tap to talk, microphone choice and readiness, cancellation, kept recordings, WAV upload and safe submission"
+++

# Voice dictation

Farhelm gives the agent the recording so a model that understands audio can interpret it in the context of the session.
Whether the agent can do that depends on the agent and model. Farhelm does no transcription and makes no new network
connection for dictation.

## Summary

- R-6VHWT: On macOS hold Right Option by default to talk or tap to toggle in the focused live agent terminal or prompt
  editor outside IME composition. Refuse visibly for Claude (Farhelm) (R-27FD6). Ignore repeats. A chord or terminal
  grid press cancels the lone modifier gesture and clears any refusal or microphone error it left. Consume the key that
  cancels an active hold and its repeats in Farhelm. This takes precedence over ordinary Farhelm shortcuts and editing,
  after armed capture and Escape’s existing priorities (R-2P4J5). Mouse presses pass through. See detail for system and
  input method limits. Leave a prompt already being sent alone. Keep typing live in hands-free mode. Refuse visibly in
  shell tabs and in a prompt editor held read-only by Replace (R-DEXZZ). At the audio limit, keep the recording locally
  even if the shortcut is still held. On Mac activation, a modifier macOS reports already down cannot start or finish
  dictation as a lone shortcut. Release all modifiers and press anew. With none held the first deliberate press works
  immediately.
- R-AM5N4: Rebind in Settings to a side-specific modifier, modifier chord or F5–F12, excluding fixed shortcuts. Escape
  cancels rebinding without closing Settings. Keyboard shortcuts shows the current binding on macOS.
- R-PPJJJ: Choose the system default or pin a microphone from the recording pill, session bar or Settings. The menu and
  Settings name the current default when known. The pill names the input it opened (R-EF4P7). Switching works live.
  Report a missing input without falling back, and offer the other microphones there for as long as the message stays
  (R-EF4P7). When a microphone fails, disconnects or can't be replaced, keep what was recorded (R-3J7J9). Choosing a
  microphone from the kept recording's bar then continues it hands-free. Settings and the session bar only save the
  choice and switch an already-live recording. An attempt to open one ends after ten minutes with an error and keeps
  earlier audio (R-2P4J5).
- R-CTAZT: You can edit or reset the preamble. The configuration bundle carries the shortcut and preamble and leaves the
  microphone choice local. Apply the same validation on import, including the 2,000-character ASCII allowlist.
- R-EF4P7: Only the first real audio buffer turns amber Opening microphone into green Listening. Show elapsed time
  without resizing the terminal, and the live level only while the window is active and motion isn't reduced, without
  moving the controls. In the final minute, turn the timer amber without announcing it or moving the controls. Show the
  ten-minute limit beside the time. On the compact row shared with a permission request and a save warning, give the
  limit in hover help and the accessible name instead. Keep a microphone failure before any audio arrives until the user
  dismisses it, chooses a microphone, dictates again or leaves (detail). Earlier refusals and “no audio recorded” go by
  themselves. Expose both states, and an error or note shown in their place, to assistive technology and announce each
  as it appears, without the elapsed time or the level. Only while a lone modifier is held to record, show, expose to
  assistive technology and announce once that another key cancels the recording. Follow the placement, controls, motion
  and reduced-motion limits below. If saving audio to disk fails while recording, warn and announce it once without
  disturbing readiness.
- R-2P4J5: An open recording prevents idle auto-suspend. Only Cancel, plain Escape while recording (after keyboard
  capture, focus-taking layers and the half-second guard; also cancel any sidebar drag or Shift sweep), Discard and a
  held modifier's cancel gesture (R-6VHWT) throw speech away. While continuing a kept recording, Cancel and plain Escape
  drop only the newly added audio and return to the kept recording. Everything else that ends a recording closes the
  microphone, releases the hold (R-AM9XZ) and keeps what was recorded (R-3J7J9): a failed microphone (also one sending
  no audio within five seconds of macOS starting the recording), a suspended host, a lost target, a UI reset,
  displacement, quit, window deactivation during a hold, and ten minutes opening any microphone (including a live
  switch), which also shows a persistent, actionable error even in an inactive window. Warn if macOS cannot confirm the
  mic stopped.
- R-3J7J9: A recording kept after it stopped stays, across switching, quitting and crashes, until it is delivered (the
  host has the file, and it is in the agent's terminal or the session's active chat draft, not prompt history) or the
  user discards it. Its session shows why it was kept, its length, Send, Continue and Discard, and warns plainly if it
  was recovered and audio may be missing. With several, the one shown stays until the user deals with it, and later ones
  wait behind it. While that isn't shown, a window notice names it and gives the same warning. Hide notice lasts until
  the recording stops again (including a cancelled continuation), saving it first fails or Farhelm restarts, unless the
  session is gone. Hide notice requires a press begun on the same recording with its current save status already shown.
  If saving fails before release, even before the next redraw, require a fresh press after the warning appears. Keep
  keyboard focus on Hide notice if it was there. If the session is gone, the notice still warns and offers to send it to
  the open session if its agent accepts dictation. A kept recording is never sent unasked. Later clicks of a
  double-click cannot operate kept Discard, Continue or Send, or live Send or Cancel while opening the microphone or
  listening. A continued recording also stays local at ten minutes of audio, with no further continuation (R-MC1DX). If
  saving fails, say that quitting loses the recording, on the bar also for one it isn't showing. Farhelm saves it
  privately on this computer until delivery or discard.
- R-MC1DX: Send closes the microphone and uploads a WAV as a temporary prompt attachment. Until delivery, keep the local
  recording under R-3J7J9. If a listening microphone doesn't close within ten seconds of Send, send nothing, keep the
  recording and say so (R-3J7J9). If the upload fails, keep the recording with the reason, Send to retry and Discard. If
  the upload may have arrived, warn of a possible second copy even after later failures until audio is added and kept or
  the recording goes to another session. At ten minutes of audio stop and keep the recording locally for Send or
  Discard, even in the background. Never upload empty audio.
- R-D30DP: Type nothing for a reported Waiting or ended status at delivery or after a switch, detach or inert state. An
  upload goes on after a switch. Keep the recording at its session, where a new Send inserts the uploaded path without
  uploading again unless audio was added to the recording since. Otherwise paste the preamble and shell-safe path into
  the live terminal it was sent to. Skip Enter for unknown status, or if from Send through upload any terminal input but
  buttonless pointer motion arrives, a focus-taking layer is ever open, or marked text is present at either end or when
  the audio is handed over for upload. When Enter is skipped, say where the upload appeared that the prompt was pasted
  but not sent, until dismissed or cleared by terminal input, a shortcut press to start dictation or leaving. For
  unknown status, tell the user to check the terminal before pressing Enter. A missed permission prompt can still get
  Enter.
- R-27FD6: Claude (Farhelm) takes no dictation, including kept audio. Explain before recording. For other directly
  integrated agents, check the attachment limit before recording. Preserve drafts and IME composition. Adding audio
  leaves the caret and selections in place, including when the draft is set aside during a history walk. Attach the WAV
  as a removable chip, or keep the recording if the agent has ended, the chat isn't shown or is inert, its owning draft
  is in prompt history when the upload finishes, or no slot is left (R-3J7J9). Insert the preamble literally even for a
  later Enter, except during composition (explain the omission). Auto-send only into an otherwise empty draft on the
  same visible live surface with no history walk, other upload, permission request, blocking form (open or put away) or
  focus-taking layer, and no `/clear` or Replace lock since Send. If the prompt stays in the active draft instead, say
  above the editor that it wasn't sent and what to do next. Announce the advice and keep it current as questions or
  permission requests change. Follow the history, composition and clearing rules below. Bypass slash-command dispatch.
  For steerable agents, require confirmed audio support before recording and again for immediate send, and withhold
  auto-send if the turn changed (R-P8XKC). When Replace locks the editor (R-DEXZZ), stop an open recording, even one
  closing after Send, and keep it locally without uploading. Let an upload in progress finish. If still locked then,
  leave the draft alone and keep the recording with the reason.

## Rules

### R-6VHWT: Hold or tap

Only a local user can start recording. The shortcut works in the focused live agent terminal or directly integrated
agent's prompt editor except for Claude (Farhelm) (R-27FD6). It starts nothing in a direct agent's open form (R-YC4WY),
whose text field takes no dictation. Leave marked text to the input method (R-DKAHM, R-M0DN7). Refuse visibly in a plain
shell tab (R-K1MAG). Auto-submitting there could run a shell command. While Replace holds the prompt editor read-only
(R-DEXZZ), explain why dictation can't start and leave the microphone closed. On Linux Farhelm cannot recognize a lone
modifier, including the default Right Option. Only a configured key or chord shows the message that dictation requires
macOS (R-VZAZZ).

Start opening the microphone on the press. Hold for about 300 ms or longer and release to stop and send. Release sooner
to keep recording hands-free until the next stop-and-send gesture or Send. For a lone modifier, wait for its release
before sending, so a chord leaves the recording running. At the audio limit stop and keep the recording locally
(R-MC1DX). A later release of the original hold cannot send it. Ignore held repeats. The default distinguishes Right
Option from Left Option.

When the Mac window becomes active, including when it first opens, wait for all modifiers to come up before accepting a
lone modifier press. This relies on macOS reporting current flags at activation. If the user released the key in another
app and no modifier is down, the first press works immediately.

If another key or a press on the terminal grid joins a lone modifier before release, immediately discard any recording
started by that press. When that key cancels an active hold, consume the cancelling press and its repeats in Farhelm,
even if the modifier comes up first. This takes precedence over ordinary Farhelm shortcuts and editing, after armed
capture and Escape’s existing priorities (R-2P4J5). Do not run a shortcut, send terminal input, edit a draft, or answer
a permission request or a form with that press. Fresh presses follow the usual rules, including the Escape guard
(R-REG31). Leave mouse input alone. This applies to keys Farhelm handles. It cannot prevent actions macOS or an input
method already took.

If that press was refused, or its microphone failed before any audio, clear the message as soon as the other key or
press joins, since the user probably meant to type. Nothing was cancelled, so don't consume the key. A modifier pressed
and released alone leaves the message up as R-EF4P7 says.

A fresh modifier gesture cannot cancel a prompt already draining its last buffer for sending. Ordinary typing stays live
in hands-free mode. A chord there cancels only the pending stop. A lone modifier stops hands-free recording on release,
once it is clear that it wasn't a chord.

enforced_by: test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_error_survives_modifier_release,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_hold_waits_for_pcm_then_hands_off_one_wav,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_replace_refuses_new_and_kept_recordings,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_already_active_at_attachment,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_held_command_on_return_cannot_start,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_held_command_on_return_cannot_send,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_command_released_away_allows_start,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_command_released_away_allows_send,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_option_chords_cancel_only_a_live_hold,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_cancel_repeats_cannot_affect_the_next_hold,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_cancel_precedes_command_shortcuts,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_option_drag_disarms_only_the_lone_press,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_failed_hold_leaves_the_key_to_the_terminal,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_refusal_goes_when_a_key_or_press_joins,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_refusal_stays_after_a_lone_press,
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

System Default follows the current macOS input. The menu and Settings show the name from their last query beside System
Default, or just System Default if the name is unknown. Choosing a particular microphone pins its CoreAudio UID. Query
inputs afresh on opening Voice in Settings, opening a picker and starting capture. Escape device names for display
(R-07RYQ). The recording pill's device chip, the compact button in the session details bar and Settings share the
choice. A change during capture switches microphones without restarting the app. Omit the resting button on Linux.

If the pinned device is missing or disconnects, report it in the recording pill and offer System Default and the other
connected microphones right there. A microphone list opened there never closes because its message timed out. R-EF4P7
says how long the message stays. Never substitute another input silently. If the microphone fails while recording, or
opening a replacement fails, keep everything recorded until then and show it as a kept recording (R-3J7J9). Only
choosing a microphone from the kept recording's bar or pressing Continue resumes it, hands-free. Settings and the
session details bar only save the choice and switch an already-live recording. Each attempt to open a microphone has a
ten-minute limit. If it expires, keep the earlier audio and report the error (R-2P4J5).

enforced_by: test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_error_outlasts_the_picker,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_menu_refreshes_the_default_without_relabelling_the_recording,
test:crates/gui/farhelm-gui/src/settings/voice_tests.rs::system_default_follows_the_last_input_query,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_switch_keeps_the_audio_and_the_limit,
test:crates/gui/farhelm-gui/src/settings/voice_tests.rs::opening_the_list_refreshes_inputs_and_a_refusal_restores_the_pin,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_pill_switches_the_live_microphone_after_save,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_settings_switches_the_live_microphone_after_save,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_session_bar_switches_only_a_live_microphone,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_pill_choice_does_not_reopen_a_lost_input,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_kept_mic_continues_after_save,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_a_choice_continues_only_the_recording_it_was_made_for,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_failed_switch_waits_for_a_device_before_resuming,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_lost_microphone_keeps_the_audio_to_send,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_live_switch_opening_times_out,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_continue_adds_to_a_kept_recording, review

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

Expose both states as an accessible status (`Role::Status`) and announce each politely when it appears, without the
elapsed time or the level. A microphone error or a note shown in its place is exposed and announced the same way, and so
is the reason a kept recording's bar gives there (R-3J7J9). Once the user has pressed the shortcut to dictate there
again, even if nothing was recorded, that reason stays readable but is not announced again until the recording stops
anew (a failed Send included) or Farhelm restarts. Continue is not such a press. The cancel hint is announced once, when
it appears. While a lone modifier is held to record, show and expose to assistive technology that pressing another key
cancels the recording. Show this hint only during that hold. In both states, center “Keep holding and press any other
key to cancel.” below the microphone row without taking focus. Wrap the hint when needed.

If the microphone can't be opened or closed before any audio arrives, keep the error with a Dismiss button until the
user dismisses it, chooses a microphone, dictates again, leaves the tab or session, loses the connection or the agent
ends. This includes the message that dictation requires macOS. The ten-minute opening limit leaves a window notice
instead (R-2P4J5). Later clicks in the same sequence on Dismiss reach nothing it uncovered (R-6V6DF). Another key
joining a lone modifier still clears it at once (R-6VHWT). Refusals from before the microphone opens, and "no audio
recorded", go by themselves. R-D30DP covers the note about an unsent prompt, which shares the Dismiss button.

If the recording can't be saved to disk while it goes on, show an amber warning in the indicator that quitting loses it,
without resizing the terminal. Expose it as a status of its own (`Role::Status`) and announce it once, without
announcing readiness again.

In a terminal, pulse an inset amber glow inside any host frame, then show steady green. Float the interactive pill at
bottom center inside the pane, below dialogs, menus and link disclosures. Neither the grid nor the PTY changes size. In
a directly integrated agent show the status above the composer in normal flow. Show the input and elapsed seconds, plus
Send and Cancel in hands-free mode. For System Default, show the name of the input the recording opened ahead of “System
Default” on the chip. Keep that name even if the Mac's default changes later. The chip can cut a long name short. Show
it in full in hover help and the accessible name. If the input name is unknown, show just System Default. Show the RMS
level only while the window is active and motion isn't reduced. Leave out the track and fill otherwise without moving
the controls, since an empty bar looks like a dead microphone. A kept recording takes the same place with its own
controls (R-3J7J9), without taking focus. Use the shared one-second clock for elapsed time.

In the last minute before the ten-minute limit (R-MC1DX), turn the timer amber and show the limit beside the time (for
example, 9:12 / 10:00). Never show a time past 10:00. When a permission request and a save warning share the compact
layout, turn the time amber without widening it. Give the full limit in hover help and the accessible name so the row
still fits at the minimum width. Keep the timer a silent label. The warning must never move Cancel or Send. Animate only
in active windows, at most ten times a second, and stay static under reduced motion.

enforced_by: test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_meter_leaves_the_buttons_in_place,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_final_minute_keeps_the_buttons_in_place,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::voice_final_minute_fits_above_the_draft,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_pill_names_the_bound_default,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_pill_forgets_an_unconfirmed_default,
test:crates/gui/farhelm-gui/src/terminal/attached/tests.rs::voice_dismiss_does_not_follow_a_replacement,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_dismiss_spares_the_terminal,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_error_outlasts_the_picker,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_no_audio_expires_without_a_picker,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::voice_error_leaves_room_for_answers,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::voice_error_allows_a_blocking_question,
check:scripts/test-install-sh.sh,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_a_failed_append_warns_now_and_after_recovery,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_recording_save_warning_leaves_room_for_answers,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::the_recording_save_warning_fits_before_and_during_a_request,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_cancel_hint_follows_the_hold,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_pill_waits_for_ready_and_keeps_the_mic_after_refusal,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_hold_waits_for_pcm_then_hands_off_one_wav,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_errors_above_a_composer_are_announced,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_lost_microphone_keeps_the_audio_to_send,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_cancel_announces_the_restored_reason,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_new_dictation_leaves_a_kept_recording_alone, review

### R-2P4J5: Stopping, keeping and discarding

Cancel, or plain Escape while recording, closes the microphone without uploading. It discards the whole recording unless
this is a continuation of a kept one (by Continue or the microphone choice on its bar). Then it drops only the audio
added since, also across a live microphone switch, and the kept recording is back as it was, with its reason and what is
known about a copy on the host. Quit doesn't bring dropped audio back, within the limits R-3J7J9 gives for a deletion.
Discard throws away a kept recording whole (R-3J7J9), and the cancel gesture of a held modifier an open one (R-6VHWT).
Armed keyboard capture, open focus-taking layers and the half-second Escape guard take precedence (R-ZTWH0, R-Y35VV,
R-REG31). When Escape discards a recording, it also cancels any sidebar drag or Shift sweep.

Anything else that ends an open recording closes the microphone at once and keeps what was recorded: a failed
microphone, switching sessions or tabs, an agent that ends, a chat prompt box locked by Replace (R-DEXZZ, R-27FD6), a
lost connection, UI-session reset, displacement and Quit. So does losing window activation during a hold, since the
release might go to another window. A hands-free recording continues then. An interruption after Send, while the
recorder still delivers its last audio, stops the microphone the same way. If the user left or the agent ended, what was
heard still uploads without another Send, but nothing is typed (R-D30DP). A lost connection, a suspended host or a chat
prompt box locked by Replace keeps it locally for a new Send. Stopping a working microphone this way can cost about the
last tenth of a second. R-3J7J9 says what a quit can cost. If nothing was heard yet, there is nothing to keep. None of
these touches a recording that is already kept.

Late permission or audio callbacks cannot revive a stopped capture or affect a later one. If macOS cannot confirm that
the microphone stopped, warn the user even after cancellation.

Each attempt to open a microphone, including a live switch, has ten minutes to get the first nonempty buffer. Time spent
waiting for macOS permission counts. Within those ten minutes, a microphone that delivers no first buffer within five
seconds after macOS starts the recording counts as failed, and the user is told to reconnect it or choose another input.
Earlier segments are then treated as after any failed switch (R-PPJJJ). That is accepted, also for a microphone that is
slow to wake: no speech is lost, and trying again is easy. If the ten minutes run out, stop immediately, keep the
earlier audio and release the hold (R-AM9XZ). Leave a window notice explaining what timed out and how to try again, even
if the window was inactive. The wait uses up none of the ten minutes of audio (R-MC1DX).

The desktop app tells the helm to keep the target's sandbox awake while opening the microphone or listening. Ending,
keeping or cancelling the recording, disconnecting from the helm or quitting releases the hold and restarts the full
idle interval (R-AM9XZ). This only prevents idle auto-suspend. If the target host suspends during recording, including
by the user's own Suspend or outside Farhelm, stop immediately, keep the recording and give the suspension as its
reason. The connection can break before the helm reports the suspension. Say at once that the session disconnected, and
correct the reason if the suspension is confirmed during that outage while the session is still open and the window
hasn't been rebuilt. If nothing was heard yet, show a window notice with the reason instead.

enforced_by: test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_escape_after_the_open_menu,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_replace_stops_recording_before_and_after_send,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_discarding_deletes_the_recording_from_disk,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_cancelling_a_continuation_restores_the_kept_recording,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_kept_mic_continues_after_save,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_cancel_restores_the_uploaded_copy,
test:crates/gui/farhelm-gui/src/voice/tests.rs::quit_restores_the_previous_take_and_upload_warning,
test:crates/farhelm-helm/src/ui_channel_tests.rs::voice_recording_blocks_idle_until_stop_or_disconnect,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_escape_cancels_a_sidebar_sweep_and_recording,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_cancellation_drops_pending_streams,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_opening_times_out_in_an_inactive_window,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_lost_microphone_keeps_the_audio_to_send,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_agent_exit_keeps_the_speech_for_a_restart,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_chat_agent_exit_keeps_the_speech_for_a_restart,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_suspension_keeps_recording,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_a_late_suspension_corrects_the_kept_reason,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_switching_sessions_keeps_the_speech_where_it_belongs,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_switching_tabs_keeps_the_speech,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_leaving_the_window_during_a_hold_keeps_the_speech,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_recording_survives_a_rebuilt_window,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_live_switch_opening_times_out,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_listening_outlasts_the_opening_deadline,
test:crates/gui/farhelm-gui/src/voice/tests.rs::shutdown_warning_outlives_cancelled_capture,
test:crates/gui/farhelm-gui/src/bootstrap.rs::quit_stops_recording_before_host_cleanup, review

### R-3J7J9: Keeping a recording

Whatever ends a recording other than Send or the user throwing it away leaves a kept one if anything was heard before
(R-PPJJJ, R-2P4J5). After quitting or a crash the next start offers it and sends nothing by itself.

Delivered means that the host has the file and the prompt is in the agent's terminal (R-D30DP) or in the chat view's
active draft — either shown in the prompt box or set aside during an active history walk, never an entry in prompt
history (R-27FD6; during composition, only the file). Then delete the copy on this computer. Quit still finishes
deleting what was discarded or delivered, in the short time it has and without waiting for uploads (R-WP6AH). A deletion
that fails or takes longer goes unmentioned because the window is closing. The next start offers the recording again if
its description and audio are still readable (R-37E83). After delivery the draft's own rules apply, so quitting can lose
a draft (R-F8PMQ), while the file stays on the host (R-A24HN). Before delivery a failed, refused or cut-off upload
brings the recording back with the reason. A recording sent to another session belongs to that one from then on, so it
comes back there. While it uploads, its session says so and offers no buttons, or mentions it with a recording that
waits there. No window notice shows it.

Show it on its session's main surface where the recording status goes (R-EF4P7), without taking focus. Say why it was
kept, how long it is and that it is saved on this computer. Offer Discard, a microphone choice, Continue and Send. Only
Discard deletes it. Escape leaves it alone, since the user is not dictating (R-Y35VV). A session can have several. Show
one at a time, with how many there are. The one shown stays until the user sends, continues or discards it, so that
another can't slide under a press on Discard. One that starts waiting meanwhile, for example because its upload failed
or a start has just found it, waits behind it. A continued one that stops without a Send keeps its place. A start offers
the oldest first. A new dictation starts another one.

Send and Continue need a running agent that accepts dictation on a connected host. Until then disable them and say what
to do. While Replace holds the target chat's prompt box read-only (R-DEXZZ), disable both and say why. This includes
Send to the open session in the notice for a session that is gone. Choosing a microphone can't continue a recording
while Continue is unavailable. Continue adds to the same recording within its ten minutes. Choosing a microphone on its
bar continues it too, but only if a microphone problem stopped it (R-PPJJJ). Otherwise only Continue opens a microphone.
At the limit there is nothing left to add, so offer neither Continue nor the microphone choice. Reaching the limit
during Continue keeps the combined recording here too.

While another session or tab is open, a card stands in for the agent, or the recording indicator (R-EF4P7) or a message
about recording has its place, that status isn't shown. A window notice then names the session and gives the length and
the reason, with Open session, Discard and, set apart from it, Hide notice. Open session shows the session's main tab.
Leave it out when that is already open, as behind an unavailable card. Hide notice discards nothing. It hides the notice
until the recording stops again, saving it first fails or Farhelm restarts. Cancelling a continuation counts as stopping
again. After that first failure the notice returns with the warning that quitting loses the recording, and can be hidden
again. Hide notice requires a press begun on the same recording with its current save status already shown. If saving
fails before release, even before the next redraw, require a fresh press after the warning appears. Keep keyboard focus
on Hide notice if it was there.

If the session is gone, nothing else can show the recording. The notice says so, comes back even after Hide notice, and
can't be hidden. It offers Discard and to send the recording to the open session, by its title if any. With no running
agent open that accepts dictation, disable that and say what to do. Send only to the session the button was drawn for. A
session is gone only when a complete, unfiltered list lacks it (R-YAEY1, R-CTQCG). Remember that: a list that is
filtered later proves nothing, but it doesn't bring the session back.

Discard acts at once. The later clicks of a double-click press no Discard, Continue or Send on the bar or in a notice
(R-6V6DF). While opening the microphone or listening, live Send and Cancel ignore later clicks of a double-click,
including after Continue. A fresh first click acts immediately.

Keep the copy private to the user, without an expiry or a total limit. An automatic limit would throw speech away.
Quitting or a crash may lose about the last second, or more if Farhelm has fallen behind on incoming audio, and a power
loss more (accepted). If the disk can't take the recording, go on in memory and say that quitting loses it. The bar says
so for any recording of its session. When that isn't the one shown, it says that another recording is meant.

A later start has only what was saved. If Farhelm closed before the recording stopped, or a part couldn't be saved, the
bar and the window notice (also the one for a session that is gone) say plainly that the end or a part may be missing. A
normal stop afterwards, or Continue, doesn't take that warning away. A disk that takes nothing more can't record that a
part is missing, so then the warning may be absent (accepted, R-DCCV6).

Uninstall keeps recordings with other user data (R-S2GM6). A settings export never includes them (R-GTD84).

enforced_by:
test:crates/gui/farhelm-gui/src/direct_agent/tests/undelivered.rs::a_displaced_recording_survives_quit_and_can_move_to_another_session,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_lost_microphone_keeps_the_audio_to_send,
test:crates/gui/farhelm-gui/src/voice/files.rs::replace_reasons_never_resume_the_microphone,
test:crates/gui/farhelm-gui/src/voice/notice.rs::a_locked_destination_explains_why_send_is_unavailable,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_replace_refuses_new_and_kept_recordings,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_replace_disables_send_from_a_gone_session,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_settings_switches_the_live_microphone_after_save,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_session_bar_switches_only_a_live_microphone,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_pill_choice_does_not_reopen_a_lost_input,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_kept_mic_continues_after_save,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_a_choice_continues_only_the_recording_it_was_made_for,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_continue_adds_to_a_kept_recording,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_cancel_brings_back_a_hidden_notice,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_a_failed_save_brings_back_a_hidden_notice_once,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_hide_checks_for_failure_before_redraw,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_hide_requires_a_new_press_after_redraw,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_discarding_deletes_the_recording_from_disk,
test:crates/gui/farhelm-gui/src/bootstrap.rs::quit_stops_recording_before_host_cleanup,
test:crates/gui/farhelm-gui/src/voice/tests.rs::quit_finishes_discard_in_order,
test:crates/gui/farhelm-gui/src/voice/tests.rs::quit_skips_writes_for_a_deleted_recording,
test:crates/gui/farhelm-gui/src/voice/tests.rs::quit_finishes_even_when_deletion_fails,
test:crates/gui/farhelm-gui/src/voice/tests.rs::quit_without_a_folder_is_ready_immediately,
test:crates/gui/farhelm-gui/src/voice/tests.rs::quit_waits_for_neither_writes_nor_uploads_without_a_removal,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_cancel_announces_the_restored_reason,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_new_dictation_leaves_a_kept_recording_alone,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_a_press_on_one_recordings_bar_spares_the_next,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_a_failed_close_after_continue_leaves_the_next_recording_on_screen,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_a_late_read_leaves_the_recording_on_screen,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_refused_voice_upload_waits_behind_the_recording_on_screen,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_double_click_on_the_kept_bar_acts_once,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_double_click_on_continue_leaves_the_microphone_open,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_double_click_on_a_notice_spares_the_next_recording,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_kept_audio_waits_without_a_limit,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_kept_buttons_wait_for_the_connection,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_start_offers_what_a_crash_cut_off,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_a_late_read_puts_the_bar_on_screen,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_a_failed_append_warns_now_and_after_recovery,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_a_saved_recording_warns_about_an_unsaved_one,
test:crates/gui/farhelm-gui/src/voice/notice.rs::a_gone_session_still_warns_about_missing_audio,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_switching_sessions_keeps_the_speech_where_it_belongs,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_recovery_card_leaves_a_notice,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_parked_set_returns_on_the_main_tab_once_its_choice_is_forgotten,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_recording_of_a_deleted_session_goes_to_the_open_one,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_recording_is_not_offered_to_direct_claude,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_recording_without_any_session_waits_for_one,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_recording_of_a_hidden_session_still_belongs_to_it,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_form_opens_beside_a_kept_recording,
test:crates/gui/farhelm-gui/src/voice/tests.rs::a_refused_write_keeps_the_recording_in_memory,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_recording_waits_its_turn_and_outlives_the_terminal,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_running_voice_upload_finishes_without_its_terminal,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::quitting_starts_no_upload_for_a_queued_recording,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_later_send_leaves_an_interrupted_recordings_reason_alone,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_waiting_recording_mentions_one_that_uploads,
test:crates/gui/farhelm-gui/src/voice/notice.rs::a_hosts_error_stays_isolated_from_our_words,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_recording_for_an_ended_chat_agent_waits_for_the_restart, review

### R-MC1DX: From microphone to attachment

On send, stop capture and remove the recording indicator immediately. If macOS hasn't closed a listening microphone ten
seconds after Send, treat it as a microphone that failed: nothing is sent, anything heard is kept, and the user can
record again. The last moment of speech may be missing (accepted). The automatic stop at ten minutes of audio has no
such limit (known gap). Its controls stay, and Send there starts the ten seconds. Send during opening keeps the
opening's limit (R-2P4J5). Hand the audio to the ordinary attachment queue as `voice-<n>.wav` (16 kHz mono 16-bit PCM,
encoded in memory). At ten minutes of audio stop recording and keep it locally for Send or Discard (R-3J7J9), even in
the background. Reaching the limit never initiates an upload or submission. If the user already chose Send, finish that
Send even if the last buffer fills the recording. Never upload an empty recording. The uploaded WAV is a temporary
prompt attachment (R-80P3Q) with the usual host lifetime (R-3N6VC, R-A24HN, R-FGZ0Q). Until delivery the local recording
keeps its separate recovery guarantee (R-3J7J9). A failed or interrupted upload keeps the recording instead of leaving a
notice. Nothing retries it but the user's own Send. Give the host's own reason if there is one. When the outcome is
unknown, say that sending again may add a second copy. Keep saying so if a later attempt fails too, until audio is added
and kept (R-2P4J5) or the recording goes to another session.

enforced_by: test:crates/gui/farhelm-gui/src/voice/tests.rs::ten_minute_limit,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_cap_ends_the_hold_without_sending,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_cap_keeps_a_continued_recording_in_the_background,
test:crates/gui/farhelm-gui/src/voice/tests.rs::quit_restores_the_previous_take_and_upload_warning,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_hold_waits_for_pcm_then_hands_off_one_wav,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_send_gives_up_on_a_microphone_that_never_closes,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_send_waits_for_a_slow_close,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_send_that_heard_nothing_still_explains_a_stuck_microphone,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_reset_during_an_upload_keeps_the_recording,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_quit_during_an_upload_offers_the_recording_again,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_delivery_deletes_the_saved_copy,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_refused_voice_upload_can_be_sent_again,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_voice_upload_with_an_unknown_outcome_warns_of_a_second_copy,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_host_error_gives_its_reason_and_the_second_copy_warning,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_later_failure_keeps_the_second_copy_warning,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_reset_takes_back_a_queued_recording, review

### R-D30DP: A terminal prompt

When the upload succeeds, check the status the session row carries at delivery, ignoring the blocked mark (R-3N5WK). If
the status reads Waiting or ended (exited, failed or interrupted), type nothing and keep the recording with the reason
(R-3J7J9). Do the same if the terminal detached, became inert or the user switched tabs or sessions during upload.
Switching back does not restore permission to type. Only a new Send does. If the session's host already has the file,
that Send inserts its path without uploading again. If the user has added audio since, the host's copy lacks the new
part, so that Send uploads the whole recording again. Audio dropped by Cancel or Escape doesn't count (R-2P4J5). Sending
to another session uploads the recording there. An ended status alone refuses neither a new recording nor Send on a kept
one, since the row can lag after a Restart.

A sent recording still uploads after its terminal is gone, even if other uploads were ahead of it. Quitting (R-W5BYY)
and a window reset (R-EYM56) end the upload instead.

Otherwise paste the preamble, a space, the shell-safe host path and a trailing space in one ordinary terminal paste,
bracketed when enabled. If the status is unknown, stop there. Follow the paste with Enter (`\r`) only if the status is
known, and from when Send stops capture (including draining the final audio buffer) through upload completion, no
terminal input arrived, no focus-taking layer was open or opened and no marked text was present at either end or when
the audio was handed over for upload. Send on a kept recording (R-3J7J9) starts the same checks, which last until the
path is inserted, also when nothing has to upload again. If the microphone fails after Send, nothing is sent and the
recording is kept. Only the next Send counts.

Whenever the prompt is pasted without Enter, show a dismissible note where the upload appeared (R-EF4P7). Tell the user
to press Enter to send it; for unknown status, tell them to check the terminal first, since Enter could answer a
question. Announce it like any other note there. It takes the bar's place like any message about recording, while a kept
recording has its window notice (R-3J7J9). If another recording or a message about the microphone has that place, it
appears once that goes. Cancelling the other recording doesn't clear it. The next terminal input (buttonless pointer
motion excepted, including while the note is hidden), the next shortcut press to start dictation, a lost connection, the
agent ending or leaving the terminal clears it. Choosing a microphone doesn't.

Pointer motion with no button held does not count as terminal input, also when the program asked to hear about it. The
pointer can cross a terminal that the user is not using (R-KAMR0).

Status detection is heuristic (R-4MQ7F). After a supervisor restart the helm keeps the last known status, if any, while
the supervisor doesn't know the status yet (R-PR742). An agent last seen idle can still get Enter during that interval.
If Farhelm misses a permission question, the automatic Enter can approve an action the user never meant to authorize.

enforced_by: test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_late_prompt_survives_capture,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_switch_retires_paste,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_disconnect_retires_paste,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_exit_retires_paste,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_late_prompt_survives_blur,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_late_prompt_outlasts_no_audio,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_late_prompt_waits_for_the_picker,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_input_retires_a_hidden_note,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_voice_upload_pastes_the_prompt_and_then_submits,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::overlapping_terminals_deliver_each_upload_to_its_owner,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_voice_upload_waits_instead_of_answering_a_waiting_agent,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_voice_upload_types_nothing_for_an_ended_agent,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_records_while_the_row_still_says_exited,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_voice_upload_leaves_enter_to_the_user_for_unknown_status,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::typing_during_a_voice_upload_keeps_the_paste_but_suppresses_enter,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::pointer_motion_during_a_voice_upload_still_submits,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_dialog_opened_and_closed_during_a_voice_upload_suppresses_enter,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_typing_while_the_last_audio_drains_suppresses_enter,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_dialog_while_the_last_audio_drains_suppresses_enter,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_composition_at_send_suppresses_enter,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_composition_at_the_handover_suppresses_enter,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_cap_watches_for_input_from_the_later_send,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_retry_after_a_failed_send_watches_from_the_new_send,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_voice_upload_never_types_through_a_reconnect,
test:crates/gui/farhelm-gui/src/terminal/attachments/tests.rs::a_continued_recording_uploads_again,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_cancel_restores_the_uploaded_copy,
test:crates/gui/farhelm-gui/src/terminal/set/tests.rs::a_tab_switch_disarms_pending_voice_uploads,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_leaving_right_after_send_still_uploads,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_leaving_during_the_upload_finishes_it,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_agent_exit_right_after_send_still_uploads, review

### R-27FD6: A directly integrated agent's prompt

For Claude (Farhelm), explain that dictation is unavailable before opening the microphone. This also rules out
continuing a kept recording or sending one to Claude (Farhelm) from another session (R-3J7J9).

When Replace makes the prompt box read-only (R-DEXZZ), stop an open microphone even if it's still closing after Send.
Keep the recorded speech locally for a new Send without uploading (R-2P4J5, R-3J7J9). An upload already under way
continues. If the box is still read-only for Replace when it finishes, explain why the recording was kept and add
nothing to the draft. Keep the uploaded path for a new Send. Otherwise add it to the draft under the usual delivery
rules, but never auto-send it, even if Replace has already failed or been cancelled.

Check for room under the 32-attachment limit (R-PRYFD) before opening the microphone. After upload, add the WAV as a
removable chip and append the preamble without replacing draft text. Keep each caret and selection where it was just
before the append, including selection direction, whether the receiving active draft is shown or set aside during a
history walk. If the agent ended during the upload, the owning draft is in prompt history when the upload finishes (even
while being viewed in a history walk without returning to the active draft), or no slot is left, add nothing to the
draft or history and keep the recording with the reason on its bar (R-3J7J9). A new Send attaches the uploaded file, or
uploads the whole recording again if the user has added audio since (R-D30DP). Auto-send only if the editor was empty,
no history walk, other attachment or unfinished upload is present (R-F8PMQ), the same live surface is visible and ready
to send and no focus-taking layer, permission request (R-N40W8) or blocking form (R-YC4WY, open or put away) is present.
A nonblocking question arriving during recording or upload doesn't by itself prevent auto-send. Otherwise, while that
surface is still shown, keep the prompt as a draft. If it joined the active draft, shown or set aside, say above the
editor that it wasn't sent, and announce that politely when it appears and when its wording changes. Name a blocking
question (which the user has to answer first) or a permission request while it waits, updating once it clears. If a
history walk had set the draft aside, say how to return to it instead of offering Enter, since Enter would send the
entry shown. Clear the note on the next prompt send, slash command, draft edit, chip removal, clearing draft text with
Ctrl+C or a step through history, or when the agent ends. During composition the note about the missing preamble stands
instead. If it isn't shown or is inert when the upload ends, or the user left before the recorder had finished
(R-2P4J5), leave the draft alone and keep the recording for a new Send (R-3J7J9). A `/clear` that Farhelm runs between
Send and delivery counts too, including while the microphone delivers its last audio. The prompt then waits in the
draft, so that it doesn't open the new conversation by itself. A fresh conversation also makes the surface attach again.
That stops a recording whose microphone is still open or closing and keeps it for a new Send (R-3J7J9), while an upload
already under way still ends in the draft. A `/clear` that opens no new conversation leaves an open recording alone,
with its ordinary Send. The ten-minute cap initiates no handoff. A later Send starts the usual checks. Respect parked
and closed surface rules (R-CZFGC) and the usual prompt and attachment bounds. If the user started composing marked text
during upload, leave the composition intact and explain that only the WAV was attached. Submit directly as a user
prompt. Even a preamble of `/clear` must never dispatch a built-in command (R-QHC43, R-P8XKC). When the preamble
supplies the first word, the draft counts as a message until the user edits that word (R-51AQN).

enforced_by: test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::voice_held_advice_follows_permission,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::voice_advice_tracks_an_open_optional_form,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::voice_drop_on_recalled_prompt_retires_advice,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::voice_held_until_a_command_runs,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::voice_cleanup_spares_a_setting_refusal,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::voice_held_behind_a_dialog,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::voice_advice_follows_a_question,
test:crates/gui/farhelm-gui/src/direct_agent/tests/undelivered.rs::a_late_recording_stays_on_the_bar,
test:crates/gui/farhelm-gui/src/direct_agent/tests/undelivered.rs::recalled_recordings_follow_an_edit_or_a_submission,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::a_dictated_prompt_stays_a_draft_while_a_form_waits,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_replace_stops_recording_before_and_after_send,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_replace_keeps_an_upload_that_finishes_while_locked,
test:crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs::voice_still_sends_with_an_optional_question,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::voice_checks_attachment_slots_before_capture,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::claude_refuses_dictation_before_recording,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::overlapping_chat_views_share_files_but_not_recordings,
test:crates/gui/farhelm-gui/src/direct_agent/tests/draft_kind.rs::a_voice_preamble_after_spaces_is_a_message,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::voice_sends_clear_as_a_prompt,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::voice_during_an_ask_only_prepares_the_draft,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::voice_appends_to_a_late_draft,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::voice_preserves_the_selection_at_completion,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::voice_leaves_marked_text_alone,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::voice_preserves_the_draft_set_aside_during_a_walk,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::voice_loses_auto_send_when_the_view_was_hidden,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_clear_during_a_voice_upload_leaves_the_prompt_in_the_draft,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_clear_while_the_last_audio_drains_sends_nothing,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_clear_that_reattaches_keeps_the_recording,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_hidden_chat_view_keeps_the_recording,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::an_unavailable_chat_keeps_the_recording,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_leaving_a_chat_right_after_send_still_uploads,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_leaving_a_chat_for_another_session_uploads_once,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::a_recording_for_an_ended_chat_agent_waits_for_the_restart, review
