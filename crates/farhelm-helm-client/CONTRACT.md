+++
summary = "The desktop app's connection to its helm: UI channel client (heartbeat, watchdog, one reset path, reconnect), terminal streams with their reconnect ladder, plain-HTTP transfers, in-process fakes for GUI tests; the GUI's only async-runtime exemption."
depends = ["crates/farhelm-proto","crates/farhelm-proto/src/direct_agent","crates/farhelm-proto/src/grid","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch"]
wire_depends = ["crates/farhelm-helm","crates/farhelm-helm/src/sessions","crates/farhelm-helm/src/ui_channel"]
implements = ["helm-connection","terminal-core","attachments","file-links","direct-agents"]
implements_rules = ["R-GTD84","R-D49ES","R-CC2S1","R-2CQ24","R-5YFKT","R-2P4J5","R-AM9XZ","R-RSRBF","R-48MNQ","R-58N4A","R-9AFPY","R-K0SBY"]

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "14 rule summaries come to 2.7 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "The reconnect card's reason for a refused attempt came with the tests that check it, which takes the file just over 15 KB. It belongs to the rule on what the card is told."
+++

# The helm client

What the GUI may rely on from its connection to the helm: where network I/O lives, how the UI channel decides it is
broken, and how terminal streams and file transfers stay apart from it. The wire types are the proto crate's; the helm's
side of the UI channel is the helm's.

## Summary

**One home for network I/O**

- R-APDH7: All GUI network I/O (the UI channel's socket, terminal streams, HTTP transfers) lives in the helm client, a
  framework-free crate outside `crates/gui/` that owns the async runtime and its threads and hands results over through
  GPUI's executor. Report recording activity without a reply only on the connection the GUI saw open. Never keep it
  alive or replay the hold on reconnect.
- R-VJ8GN: The GUI's channel, terminal and HTTP clients never send an `Origin` header; a client library that adds one by
  default is configured not to.

**The UI channel's liveness**

- R-5SWCC: One heartbeat plus one watchdog (any command unanswered for N seconds on its own clock breaks the channel; an
  ordered command queued behind another starts its clock at the preceding ordered reply) replaces every per-request
  deadline in the GUI.
- R-GG4FM: The heartbeat is the GUI's; the helm sends no keepalive and closes a channel silent for about a minute, so a
  vanished GUI gives up the seat.

**Terminal streams and transfers stay apart**

- R-GTBE3: Each terminal or agent surface has its own stream, reconnecting apart from the UI channel and writing input
  in order, only to the attachment it is for. Even a reconnect must match the listed agent before the view gets any
  replay or can send input.
- R-EKDXV: File uploads and downloads use plain HTTP; a failed transfer is its own visible outcome and the user retries
  it. For file uploads, downloads, and configuration export, inspection and import, the client follows no HTTP redirects
  and treats a redirect response as a failed transfer.
- R-V8FA7: A save into Downloads reports its progress as it runs, and only the helm's `saved` event completes it. A
  stream that ends early or can't be read is a failed transfer. Dropping the transfer cancels it unless the helm has
  begun to publish the file (R-ESSR9).
- R-NBRS5: Neither terminal streams nor file transfers use the UI channel's command path, so a large upload never delays
  a click.
- R-VBSZ0: A file copy reads into memory at most 10,000,000 bytes, refusing the chunk that would pass the cap; a body
  that ends early after a success status is reported as cut short, never as a short file.
- R-BX66A: Configuration export, inspection and import are plain-HTTP transfers that refuse a path that is not valid
  UTF-8; an export is written privately and atomically (mode 0600; its temporary file is removed on error, or emptied if
  it can't be removed, and removed when the app quits; rare leftovers in detail) and a cut-short body is never
  published.

**Terminal stream reconnects**

- R-FCWQN: Terminal and direct-agent stream reconnects wait 0.5, 1, 2, 4, 8 and 15 s, then probe every 30 s forever; the
  UI channel keeps its own 1-8 s doubling; an attach whose first message does not come in time is a failed attempt
  (exceptions in detail).
- R-GRV1B: The stream reports every wait and attempt to the terminal or chat reconnect card, with the attempt number,
  six-retry count, retry or probe phase and next delay. It distinguishes a live disconnect, an initial refusal and a
  failed retry and passes on any supplied reason. Keep a refusal reason and any explicit lasting indication through the
  wait and attempt. Each result replaces or clears both. An unmarked refusal clears the indication. Only a terminal
  stream reports an `input_failed` detach to its caller, once on the first reconnect event even if the card never
  appears.
- R-MSPRF: A 5xx answer to a terminal or direct-agent attach's upgrade is retried on the ladder; any other refusal stops
  and waits for the user.
- R-NVPBC: The desktop app reattaches after a `replaced`, `taken_over`, `input_failed` or `other` detach, except that an
  `other` marked `tab_unavailable` waits for Reconnect (R-2VD3M). It stops on a stall or a closed tab. Both stream
  codecs follow the same policy.
- R-6TMK4: An undecodable binary message on a terminal or direct-agent stream surfaces to the caller as a protocol fault
  and ends that stream rather than reconnecting as a dropped link, so callers bound repeated unreadable streams under
  R-13JEK.

## Rules

### R-APDH7: The helm client owns the GUI's network I/O

Network I/O (the UI channel's socket, terminal streams, HTTP transfers) lives in the helm client, a framework-free crate
outside `crates/gui/`. It is the one runtime owner, owning the async runtime and its threads, and it hands results to
the GUI through GPUI's executor. The GUI's side of this boundary is R-S6WTM and R-MMSW3.

The GUI reports the host of its one open recording and the end of that recording on the UI channel (R-AM9XZ, R-2P4J5).
These updates expect no reply. They go only to the connection the GUI saw open. A handle surviving a reset neither keeps
the old connection open nor replays a recording on reconnect.

enforced_by: lint:crates/gui/clippy.toml::tokio::task::spawn,
test:crates/farhelm-helm-client/src/channel/tests.rs::voice_activity_belongs_to_the_connection_the_gui_has_seen, review

### R-VJ8GN: No Origin header

Why: the helm refuses any request carrying `Origin`.

enforced_by:
test:crates/farhelm-helm-client/tests/real_helm.rs::a_command_s_changes_are_applied_before_its_reply_resolves,
test:crates/farhelm-helm-client/tests/real_helm.rs::transfers_reach_the_helms_routes_with_the_device_credential, review

### R-5SWCC: One heartbeat, one watchdog

A heartbeat, plus one watchdog that treats any command left unanswered for N seconds as a broken channel, replaces every
per-request deadline. Each command's clock is R-MGP5E's: an ordered command's starts when the preceding ordered reply
arrives, or at send when that lane is empty.

enforced_by: test:crates/farhelm-helm-client/src/channel/tests.rs::an_unanswered_ping_breaks_the_channel,
test:crates/farhelm-helm-client/src/channel/tests.rs::the_watchdog_counts_a_queued_command_from_its_admission,
test:crates/farhelm-helm-client/src/channel/tests.rs::an_idle_healthy_channel_stays_up, review

### R-GG4FM: The heartbeat is the GUI's

The helm sends no keepalive of its own, and closes a channel that has sent nothing for about a minute, so a GUI that
vanished without closing gives up the seat.

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::a_silent_gui_is_closed_after_a_minute_and_a_heartbeat_keeps_it_open

### R-GTBE3: One stream per terminal

Beyond R-HTCR3 (terminal streams travel on their own connections and a dropped one alone does not reset the window):
each terminal has its own stream with its own reconnect handling, independent of the UI channel. A directly integrated
agent's surface has one too, on the same attach route (R-HJEGZ): one state machine carries both, parameterized only by
the codec that decodes, encodes and names the stream in the attach and says how long its first message may take
(R-FCWQN; `terminal.rs`, "Two codecs, one state machine"). A stream's input messages are written in the order they are
given, each only on the attachment it was given for: input given for an attachment that has since ended is dropped,
never written on the next, so the desktop app's prompts and stops reach only the attachment whose state the user acted
on (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, R-A70GF).

The view keeps the agent instance it opened for across reconnects. Check it against the stream's `agent_instance`
control (R-4DZA6) before exposing any replay or giving the caller an attachment for input, even if the first thing to
deliver is `replay_complete`. No control means the first agent or a shell tab. A mismatch, including a missing expected
ID, counts as a failed attempt (R-FCWQN). An ID arriving after attachment is a protocol fault.

Why: the supervisor and host behind each terminal can fail independently of the helm.

enforced_by: test:crates/farhelm-helm-client/src/terminal/tests.rs::an_unanswered_ping_reconnects_the_stream,
test:crates/farhelm-helm-client/src/terminal/tests.rs::a_stream_only_attaches_to_the_listed_agent,
test:crates/farhelm-helm-client/src/terminal/tests/direct_agent.rs::a_direct_agent_attach_names_its_stream_and_relays_the_catch_up_in_order,
test:crates/farhelm-helm-client/src/terminal/tests/direct_agent.rs::a_prompt_reaches_only_the_attachment_it_was_stamped_for,
review

### R-EKDXV: Transfers are plain HTTP

Beyond R-HTCR3 (a failed upload or download is that transfer's own visible outcome): file uploads and downloads go over
plain HTTP, not the UI channel, and the user retries a failed transfer. For file uploads, downloads, and configuration
export, inspection and import, the client follows no HTTP redirects and treats a redirect response as a failed transfer.

enforced_by:
test:crates/farhelm-helm-client/src/transfers/tests.rs::a_dead_connection_fails_visibly_and_says_whether_an_upload_may_have_landed,
test:crates/farhelm-helm-client/src/transfers/tests.rs::a_refusal_carries_the_helms_status_and_words,
test:crates/farhelm-helm-client/src/transfers/tests.rs::a_redirect_is_refused_and_never_followed, review

### R-V8FA7: Progress and the outcome of a save into Downloads

The helm's stream is R-ESSR9's. Progress reaches the GUI through a type of this crate, so the GUI needs no async runtime
(R-APDH7, R-S6WTM). A save has no deadline (R-PRFPG), so a stalled one stays open until its transfer is dropped.

enforced_by:
test:crates/farhelm-helm-client/src/transfers/tests.rs::download_asks_for_the_native_save_and_reports_the_open_outcome,
test:crates/farhelm-helm-client/src/transfers/tests.rs::a_download_error_after_progress_is_a_refusal,
test:crates/farhelm-helm-client/src/transfers/tests.rs::a_download_needs_a_complete_outcome_line,
test:crates/farhelm-helm-client/src/transfers/tests.rs::a_download_caps_each_event_separately,
test:crates/farhelm-helm-client/src/transfers/tests.rs::dropping_a_download_during_progress_closes_the_stream

### R-NBRS5: Bulk data stays off the command path

enforced_by: review

### R-VBSZ0: A copy reads at most 10,000,000 bytes

Beyond R-S05N7: The copy reads through the helm client (`Transfers::download_bytes`) into memory up to the caller's cap,
10,000,000 bytes for a copy. The client refuses the first chunk that would pass the cap before copying it and drops the
connection, so the host stops sending. A file over the cap is `TransferError::TooLarge`. A body that ends early after a
success status is `TransferError::BodyCutShort`, never a short file, and a connection lost before the answer stays
`TransferError::Lost`.

enforced_by:
test:crates/farhelm-helm-client/src/transfers/tests.rs::download_bytes_reads_exactly_the_cap_and_refuses_one_byte_more,
test:crates/farhelm-helm-client/src/transfers/tests.rs::download_bytes_stops_reading_at_the_cap,
test:crates/farhelm-helm-client/src/transfers/tests.rs::download_bytes_reports_refusals_and_a_cut_short_body,
test:crates/gui/farhelm-gui/src/terminal/files/tests.rs::a_file_the_hover_measured_over_the_cap_is_refused_before_reading

### R-BX66A: Configuration bundles over HTTP

A configuration bundle is bulk data (up to 64 MiB), so its three transfers (`Transfers::export_config`,
`Transfers::inspect_config_import`, `Transfers::import_config`) are plain HTTP to the helm's `/api/config/*` routes like
the other transfers, never the UI channel (R-NBRS5). A local path that is not valid UTF-8 is refused before anything is
read, written or sent (R-039HR).

An export's bytes come through this process and are written to the path the user picked, because the bundle may hold
credentials unencrypted (R-GTD84): the client writes them to a new mode-0600 file beside the destination, syncs it and
renames it over the destination, and on any failure removes it and leaves the destination as it was, unless the rename
took effect although it reported an error. If the file can't be removed by name, for example because its folder was
renamed during the write, the client empties it through the handle it still holds. That leaves an empty hidden file
(accepted). It never empties a file it finds in place at the destination. If the rename took effect but reported an
error, and the folder was then renamed too, the client can't find the finished export and empties it; the export was
reported as failed (accepted). If the rename reported an error and the client can't tell whether the file is in place,
or if the file can't be emptied either, the full file can stay (accepted). Quitting the desktop app runs no destructors,
so its quit path removes the temporary file of an export still being written and lets no new one start (R-NVVVC). A
crash or a force-quit can still leave one behind. So can a quit after such a folder rename but before the failed export
has emptied the file (accepted). No start-up sweep looks for it (R-7NVTN). A body that ends early, an answer over 64 MiB
or a refusal writes nothing.

Inspection and import stream the chosen file with its size declared, refusing a file over 64 MiB before sending, so an
import abandoned before its body went out whole is never applied. The import sends back the digest its inspection
reported, with the user's version consent (R-D49ES).

enforced_by: test:crates/farhelm-helm-client/src/transfers/tests.rs::an_export_is_written_whole_and_private,
test:crates/farhelm-helm-client/src/transfers/tests.rs::a_failed_export_leaves_the_destination_alone,
test:crates/farhelm-helm-client/src/transfers/tests.rs::moving_the_export_folder_leaves_only_an_empty_partial,
test:crates/farhelm-helm-client/src/transfers/tests.rs::a_reported_rename_failure_preserves_the_published_export,
test:crates/farhelm-helm-client/src/transfers/tests.rs::an_unknown_export_destination_prevents_truncation,
test:crates/farhelm-helm-client/src/transfers/tests.rs::an_export_that_cannot_be_put_in_place_leaves_nothing_behind,
test:crates/farhelm-helm-client/src/transfers/tests.rs::paths_that_are_not_utf8_are_refused_before_any_request,
test:crates/farhelm-helm-client/src/transfers/tests.rs::a_bundle_over_the_cap_is_refused_before_sending,
test:crates/farhelm-helm-client/src/transfers/tests.rs::inspect_and_import_send_the_file_with_the_confirmed_digest,
test:crates/farhelm-helm-client/src/transfers/tests.rs::quitting_removes_a_partial_export_and_refuses_new_ones, review

### R-FCWQN: The terminal reconnect ladder

Beyond R-QX3VH (bounded retries, then periodic re-probing): a terminal stream's reconnects climb their own ladder, waits
of 0.5, 1, 2, 4, 8 and 15 s (six retries), then a probe every 30 s forever. The UI channel keeps its own doubling from 1
to 8 s. As on the UI channel, only a link that answered a heartbeat reconnects at once, and an attachment starts the
ladder over. An attach that brings no stream message within 30 s, the watchdog's period, or within 60 s for a directly
integrated agent, whose first message is its whole snapshot, never became an attachment: it is a failed attempt and
climbs the ladder. An agent ID, a pong or an unknown control message does not count. Recovery stops instead of climbing
the ladder for a non-5xx attach refusal (R-MSPRF) and for a stream that keeps sending unreadable messages (R-13JEK).

enforced_by:
test:crates/farhelm-helm-client/src/reconnect.rs::the_terminal_ladder_retries_six_times_then_probes_every_30_s,
test:crates/farhelm-helm-client/src/terminal/tests/ladder.rs::an_unreachable_terminal_climbs_the_ladder_then_probes_every_30_s,
test:crates/farhelm-helm-client/src/reconnect.rs::unproven_breaks_double_the_wait_up_to_the_cap,
test:crates/farhelm-helm-client/src/terminal/tests.rs::only_an_attachment_that_answered_a_ping_reconnects_at_once,
test:crates/farhelm-helm-client/src/terminal/tests.rs::a_successful_attachment_starts_the_ladder_over,
test:crates/farhelm-helm-client/src/terminal/tests/direct_agent.rs::an_unreachable_direct_agent_climbs_the_terminal_ladder,
test:crates/farhelm-helm-client/src/terminal/tests/catch_up.rs::a_reattach_that_sends_no_grid_message_climbs_the_ladder,
test:crates/farhelm-helm-client/src/terminal/tests/direct_agent.rs::a_snapshot_that_takes_long_to_arrive_still_attaches,
test:crates/farhelm-helm-client/src/terminal/tests/direct_agent.rs::an_attach_that_brings_no_snapshot_climbs_the_ladder_after_the_longer_wait

### R-GRV1B: The card sees every wait and attempt

Under R-X2Z4P the user can see the phase of recovery and retry immediately. Even if the card never appears, the first
reconnect event after a terminal `input_failed` detach reports that failure once. A chat stream never reports a terminal
input failure. Both streams tell the caller what ended (a live stream, the initial attach or a retry) and keep the
supplied reason through the wait and the following attempt, including probes. Keep any explicit indication that waiting
cannot help (R-W8BNX) with the refusal reason. The next result replaces both. An unmarked refusal clears any earlier
indication. Success or a result without a nonblank reason clears both.

enforced_by:
test:crates/farhelm-helm-client/src/terminal/tests.rs::a_refused_attach_gives_its_reason_until_the_next_attempt_ends,
test:crates/farhelm-helm-client/src/terminal/tests.rs::lasting_refusals_keep_probing_until_repair,
test:crates/farhelm-helm-client/src/terminal/tests.rs::an_input_failure_survives_a_fast_reattach_without_replaying_input,
test:crates/farhelm-helm-client/src/terminal/tests.rs::each_detach_code_stops_or_reattaches_as_the_policy_says,
test:crates/farhelm-helm-client/src/terminal/tests/direct_agent.rs::each_detach_code_stops_or_reattaches_a_direct_agent_stream_as_the_policy_says,
test:crates/farhelm-helm-client/src/terminal/tests/ladder.rs::an_unreachable_terminal_climbs_the_ladder_then_probes_every_30_s,
test:crates/farhelm-helm-client/src/fake/terminal.rs::the_fake_shows_each_wait_and_attempt_on_the_ladder,
test:crates/farhelm-helm-client/src/terminal/tests/direct_agent.rs::an_unreachable_direct_agent_climbs_the_terminal_ladder

### R-MSPRF: Which attach refusals are retried

Why: a helm restarting usually gives a 5xx for a moment.

enforced_by:
test:crates/farhelm-helm-client/src/terminal/tests/ladder.rs::a_5xx_upgrade_answer_is_retried_and_any_other_refusal_waits_for_the_user

### R-NVPBC: Detach codes decide reattach or stop

The code is R-PSX9S's `DetachCode`. The policy is the stream's, not the codec's, so a direct-agent stream follows it
too.

enforced_by:
test:crates/farhelm-helm-client/src/terminal/tests.rs::each_detach_code_stops_or_reattaches_as_the_policy_says,
test:crates/farhelm-helm-client/src/terminal/tests/direct_agent.rs::each_detach_code_stops_or_reattaches_a_direct_agent_stream_as_the_policy_says

### R-6TMK4: An undecodable message ends the stream as a protocol fault

This covers both codecs, the grid's and the direct agent's, in the one stream state machine, before an attachment's
first message and after it alike. The stream hands over what arrived before the bad message, then reports the fault and
closes, and never reconnects by itself. The fault carries no decoder text, which could quote the peer's bytes. Text
control frames keep their tolerance: an unknown or unreadable one is skipped, so a newer helm's notices never end a
stream.

Why: reconnecting replays the same broken message. Reconnecting inside the stream would hide every fault from the caller
that bounds them, and after an attachment's output would start the ladder over each time: a full replay every half
second forever.

enforced_by:
test:crates/farhelm-helm-client/src/terminal/tests.rs::an_undecodable_message_ends_the_stream_as_a_protocol_fault,
test:crates/farhelm-helm-client/src/terminal/tests/direct_agent.rs::an_undecodable_message_ends_the_stream_as_a_protocol_fault,
test:crates/farhelm-helm-client/src/terminal/tests/parity.rs::the_fake_terminal_and_the_real_stream_agree_on_one_script,
test:crates/farhelm-helm-client/src/fake/terminal.rs::a_protocol_fault_ends_the_stream,
test:crates/farhelm-helm-client/src/terminal/tests/catch_up.rs::a_reattach_that_sends_no_grid_message_climbs_the_ladder
