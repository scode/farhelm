+++
summary = "Recording a voice prompt for one live agent surface, from the trigger through its upload to the prompt. Keeps what was recorded, whatever interrupts it, until it is delivered or the user discards it. Owns the recording indicator, the kept recording's bar and window notice, and the microphone menu shared by the pill and session details bar."
depends = ["crates/farhelm-common","crates/farhelm-helm-client","crates/farhelm-proto","crates/farhelm-proto/src/gui_api","crates/gui/farhelm-gui/src/components","crates/gui/farhelm-gui/src/direct_agent","crates/gui/farhelm-gui/src/session_list","crates/gui/farhelm-gui/src/session_pane","crates/gui/farhelm-gui/src/store","crates/gui/farhelm-gui/src/terminal","crates/farhelm-proto/src/launch","crates/gui/farhelm-gui/src/layers","crates/gui/farhelm-gui/src/focus","crates/gui/farhelm-gui/src/settings","vendor"]
wire_depends = ["crates/farhelm-helm","crates/farhelm-helm/src/preferences"]
implements = ["attachments","desktop-chrome-and-ui","voice-dictation"]
implements_rules = ["R-YC4WY","R-07RYQ","R-8XZ82","R-46MDH","R-AM9XZ","R-GP73S","R-MX3GK","R-ZAXXN","R-9VCZC","R-R6TZG","R-AMCX3","R-DK175","R-Y35VV","R-6V6DF","R-613A0","R-E29QB","R-F7DP1","R-W4PPP","R-N40W8","R-Q52B9","R-MQKCY","R-TQH4R","R-2CQ24","R-B37QE","R-G9KB0","R-CAC7H","R-5H8MK","R-EYM56","R-2N7QS","R-DEXZZ","R-D7J94","R-KYVNC","R-8E0C9"]
+++

# Voice prompts

The desktop app supplies `VoiceRecorder`. The GUI can exercise the same contract with a fake recorder, including when
permission takes longer than the user holds the key.

The UI session owns the controller, which owns the microphone and never the audio. The app-wide holder in
`recordings.rs` has every buffer as it arrives (R-37E83), so a microphone that fails or opens too late costs none of it.
Keep an open recording tied to the surface that started it, even while waiting for the final buffer. A kept one belongs
to its session, whichever surface shows that. Switching inputs preserves samples already recorded and counts them
against the same limit. Each new stream starts at Opening and has to supply its own first buffer.

The holder also owns a sent recording's upload and what comes of it (R-MC1DX), so that leaving a view loses nothing. The
surface's attachment queue gives it its place while the view that sent it is mounted, and counts it. Once the host has
the file, that view decides whether the prompt can go in, and tells the holder. Until it does, the holder keeps the
recording. That queue can outlive the view for ordinary files (R-6YTCT), but a recording leaves it as soon as the view
goes. If its turn hadn't come, the holder then uploads it without a queue, except when Farhelm is closing or the
connection was reset. The host's path is remembered with it, so that the next Send to that session needs no second
upload unless more audio was kept on the recording.

`notice.rs` decides which kept recordings need a window notice because no bar shows them (R-3J7J9). It works the whole
set out again whenever the recordings, the session list, what the pane draws, the recording indicator or the open chat's
Replace lock (R-DEXZZ) change. The notice center posts it (R-48FS7).

`overlay.rs` draws the recording indicator and the kept recording's bar, and owns the microphone menu they share with
the session details bar. The menu saves the choice through the helm's preferences. A live recording switches inputs only
after the helm confirms the save. The menu closes before the reply arrives, so failures appear in a window notice
(R-GP73S).

Report activity to the helm from the start of the recording until cancellation or handoff. The recording keeps its host
awake even while waiting for microphone permission. Stop after ten minutes opening a microphone, including a live switch
(R-22S1P). A kept recording keeps nothing awake. If the host suspends anyway, stop and keep the recording. The stream
can disconnect before the helm reports the suspension. In that case give that reason immediately and name suspension
once confirmed (R-2P4J5).

## Summary

- R-WJQ5D: List inputs on demand and at start, marking any known default. When opening it, report its name or that it's
  unknown (R-07RYQ). Honor pins by UID. Report loss or absence without switching.
- R-22S1P: Only the first nonempty PCM buffer signals readiness, even if silent. Publish RMS atomically without
  per-buffer redraws. Report input loss, also when no buffer arrives within five seconds after macOS starts the
  recording (R-2P4J5). Bound each opening (including live switches) with a ten-minute `ticker::Deadline` that survives
  Send during opening. On expiry stop, keep earlier audio, release `RecordingActivity` immediately and post a
  persistent, actionable `Notice::VoiceInputFailed` even in an inactive window. Bound a Send from Listening with a
  ten-second one, whose expiry counts as input loss. After cancellation or interruption, late events cannot start or
  affect capture. Apart from what a quit or a crash can cost (R-3J7J9), only cancellation discards audio: all of a first
  recording, or only new audio on a continuation, restoring the kept one. Preserve shutdown warnings (R-2P4J5).
- R-EX0PX: Frame mono 16 kHz signed 16-bit little-endian PCM in memory with a 44-byte WAV header. Keep the first
  9,600,000 samples and signal when the ten-minute cap is reached.
- R-37E83: One app-wide holder owns undelivered recordings, their files and their uploads, and outlives views and
  connection resets. The host supplies the folder. Files are 0600 in a 0700 folder: a versioned description, written
  first and deleted last, and raw samples, appended off the main thread about every 100 ms. A queued write never brings
  back audio that was thrown away or delivered. On cancelling a continuation, shorten the samples if needed, never
  lengthen them, then restore the earlier description. Quit saves nothing extra. It only finishes removing such audio,
  as far as GPUI's 200 ms allow and without waiting for uploads. Start reads the files, deletes nothing and sends
  nothing. On the first failed write, redraw to warn, stop appending and mark later descriptions incomplete. At start
  treat a missing stop reason as incomplete too. Preserve that warning across continuations (R-3J7J9).
- R-QSGV2: Track the configured physical side through release. Any intervening key immediately cancels the gesture and
  leaves the chord to its usual recipient unless R-6VHWT consumes the cancelling key and its repeats. On Mac activation
  clear pending lone presses and wait for all live macOS modifier flags to be up.

## Rules

### R-WJQ5D: Input selection

System Default resolves to the current default input. Mark it in the list when known. A failed default lookup must still
leave the connected inputs available. After permission is granted, report the name of the input opened for System
Default or that its name is unknown. The default may have changed during the permission prompt.

A specific choice follows the device UID across enumeration changes. Two devices can have the same name. A missing
device or disconnect during capture must never silently switch the recording to a different input. Treat device names as
external text when displaying them (R-07RYQ).

enforced_by: review

### R-22S1P: When the user can speak

A successful permission request or queue start says nothing about whether samples are arriving. A buffer of silence
counts. Publish the latest RMS level through an atomic slot so the GUI can sample it without a redraw per buffer. Report
failure if the input goes away, or if it delivers no first buffer within five seconds after macOS starts the recording.
That limit runs inside the ten minutes below.

Each entry into Opening (including a live switch) gets a fresh ten-minute `ticker::Deadline` on the capture. Clear it
when the current stream enters Listening. Send during opening keeps the original deadline until completion or
cancellation. Send from Listening starts a ten-second deadline for the recorder's final report, and a second Send
doesn't restart it. On expiry, handle it as a failed input: keep what was heard with the reason and send nothing
(R-MC1DX). An opening's deadline must run even in an inactive window. When it expires, stop, keep the earlier audio,
release `RecordingActivity` immediately and post a persistent `Notice::VoiceInputFailed` with a next step (R-2P4J5).
After any cancellation or interruption, a late grant, stream callback or chunk of audio must never start capture, revive
it or affect a later recording. Apart from what a quit or a crash can cost (R-3J7J9), only cancellation discards audio
already received: all of it on a first recording, or only the newly added audio while continuing a kept one (by Continue
or the microphone choice on its bar), which it returns to (R-2P4J5, R-37E83). Still report a warning if macOS cannot
confirm shutdown.

enforced_by: test:tests.rs::level_tracks_only_latest_buffer,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_interruption_collects_queued_audio,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_discarding_deletes_the_recording_from_disk,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_cancelling_a_continuation_restores_the_kept_recording,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_kept_mic_continues_after_save,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_switching_sessions_keeps_the_speech_where_it_belongs,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_send_cannot_extend_a_stalled_opening,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_send_gives_up_on_a_microphone_that_never_closes,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_retry_gets_a_full_opening_wait,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_opening_times_out_in_an_inactive_window,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_listening_outlasts_the_opening_deadline, review

### R-EX0PX: One format and one duration limit

Count samples so time spent opening the microphone costs no recording time. Keep up to 9,600,000 samples, including the
prefix of the last buffer that fits, and signal the limit. The GUI frames the samples in a WAV with a 44-byte header and
little-endian sample data. The kept copy on disk is the same samples without a header (R-37E83).

enforced_by: test:tests.rs::wav_preserves_signed_samples, test:tests.rs::ten_minute_limit

### R-37E83: The holder and its files

The recorder passes on what it heard about every 100 ms from its worker, never from the audio callback, and whatever is
left before it reports the end or an error. The holder keeps the samples in memory for as long as the recording exists
and queues the same change for the disk. One writer applies the queue in order. It runs off the main thread, because
GPUI blocks that thread while it waits for quit handlers. Neither a chunk nor a successful write redraws anything. The
first failed write does, so that the indicator and the bar can warn.

The description names the session by its full key (R-B37QE), with its title as last listed, the preamble in force, when
the recording began, why it stopped and whether the session was proven gone (R-3J7J9). Once a host has the file, it also
names that session and the path there, until more audio is added and kept. If an upload may have put the file there
without confirming it, it says that instead, so that a later attempt can't make the warning about a second copy
disappear. Sending writes the reason a start would have to give if Farhelm went away right then, first that nothing was
sent and, once the request is out, that it may have arrived. One without a reason was cut off by a quit or a crash. Raw
samples have no header that a crash could leave wrong. A start offers every readable description that has samples, drops
an odd last byte, and logs and leaves anything else, including a description of a newer version. An older version must
stay readable.

After a failed write, stop appending to that recording's file, so that a gap can't pass for continuous speech, and
report the recording as not saved. Descriptions written after that say that the recording is incomplete, and so does a
start for one without a reason. Nothing clears that, so that a later start can warn (R-3J7J9). The field is optional: an
older app ignores it. Nothing retries it (R-DCCV6). Without a folder, recordings are in memory only and reported the
same way. If a deletion fails, a window notice says that the recording will be offered again at the next start. During
Quit only the failure is logged, because the window is closing.

Cancelling a continuation (R-2P4J5) cuts the samples back to their earlier length before it writes the earlier
description back. In the other order, a crash could leave a host copy named for audio it doesn't have. Never lengthen a
file that is already shorter: a failed write left it so. Quit finishes this like a deletion.

enforced_by: test:tests.rs::private_files_round_trip, test:tests.rs::version_one_descriptions_stay_readable,
test:tests.rs::quit_restores_the_previous_take_and_upload_warning,
test:tests.rs::quit_skips_a_revert_superseded_by_discard,
test:tests.rs::cancelling_after_a_failed_append_never_lengthens_the_file,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_cancel_restores_the_uploaded_copy,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_cancel_brings_back_a_hidden_notice,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_a_late_read_puts_the_bar_on_screen,
test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_a_failed_append_warns_now_and_after_recovery,
test:tests.rs::a_start_leaves_what_it_cannot_offer, test:tests.rs::half_a_sample_is_dropped,
test:tests.rs::deleting_removes_the_samples_first, test:tests.rs::a_refused_write_keeps_the_recording_in_memory,
test:tests.rs::without_a_folder_nothing_is_saved, test:tests.rs::a_failed_deletion_is_reported,
test:crates/gui/farhelm-gui/src/bootstrap.rs::quit_stops_recording_before_host_cleanup,
test:tests.rs::quit_finishes_discard_in_order, test:tests.rs::quit_skips_writes_for_a_deleted_recording,
test:tests.rs::quit_finishes_even_when_deletion_fails, test:tests.rs::quit_without_a_folder_is_ready_immediately,
test:tests.rs::quit_waits_for_neither_writes_nor_uploads_without_a_removal,
test:crates/farhelm-desktop/src/voice.rs::a_failure_delivers_the_last_audio_first, review

### R-QSGV2: A modifier used in a chord

Track the physical modifier from press to release. The aggregate Option flag alone cannot distinguish Left Option from
Right Option. A second key disqualifies the press immediately, even if that key is released before the modifier. The
tracker leaves the chord to its usual recipient unless R-6VHWT consumes the cancelling key and its repeats.

On Mac activation start from the live logical modifiers with no lone press pending. Until all are up, even a repeated
report carrying physical side information cannot begin a gesture.

enforced_by: test:tests.rs::modifier_edges_require_a_clean_pair, test:tests.rs::modifier_activation_waits_for_all_up,
test:tests.rs::modifier_overlap_disarms_until_all_released
