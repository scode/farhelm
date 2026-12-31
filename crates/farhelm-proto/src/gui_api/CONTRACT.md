+++
summary = "The helm-GUI API surface: UI channel envelopes, lanes and pushed collections; the ApiPath trust boundary; terminal-socket control vocabulary; UI-branching HTTP tokens; REST and channel body types (transfers, launch requests, notices, announcements, provisioning progress, approvals, settings read shapes)."
depends = ["crates/farhelm-proto/src/direct_agent","crates/farhelm-proto/src/launch"]
wire_depends = ["website","crates/farhelm-helm/src/environment","crates/farhelm-helm/src/tensorlake"]
implements = ["helm-connection","hosts-connection","hosts-provisioning","tensorlake-hosts","agent-cli-approvals","agent-cli-core","notifications-alerts","notifications-notices","environments-credentials","environments-recipes","hosts-ui","file-links","attachments","destructive-consent","settings-and-preferences","feedback-announcements-help","session-identity","agent-cli-environments","agent-cli-launch","agent-integration","desktop-chrome-and-ui","launch-agent-options","launcher-flow","session-creation","session-list","sessions-lifecycle","sessions-restart","direct-agents","session-status-row","session-view","terminal-core","environments-containers","environments-sandbox-sessions","checkouts","open-url-and-tunnels"]
implements_rules = ["R-GTD84","R-ZTSHZ","R-CC2S1","R-6VHWT","R-2P4J5","R-AM5N4","R-CTAZT","R-PPJJJ","R-BBMQG","R-4QCZA","R-AHFM9","R-1QVQG","R-H4WEE","R-W9PAV","R-Z6GFB","R-D5TWK","R-VMD4Q","R-83Q6H"]

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "R-1Z8ZE keeps the host tunnel save precondition and bundle defaults visible alongside credentials and the shared bundle shape"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "16.2 KB including the session query's own order (R-RQCY2) and Delete confirmations (R-R013M). The file covers the channel and the REST bodies, and splitting them needs a submodule, left for spec maintenance"

[[owns]]
path = "crates/farhelm-proto/src/announcements.rs"
tag = "move"
reason = "announcement queue shape served to the GUI"

[[owns]]
path = "crates/farhelm-proto/src/approvals.rs"
tag = "move"
reason = "pending-approval REST contract between helm and GUI"

[[owns]]
path = "crates/farhelm-proto/src/credentials.rs"
tag = "move"
reason = "write-only credential catalog shapes"

[[owns]]
path = "crates/farhelm-proto/src/feedback.rs"
tag = "move"
reason = "feedback submission type and caps (see SHARED feedback-submission)"

[[owns]]
path = "crates/farhelm-proto/src/file_transfers.rs"
tag = "move"
reason = "stat/download/upload bodies of the helm file routes"

[[owns]]
path = "crates/farhelm-proto/src/host_appearance.rs"
tag = "move"
reason = "stable host identity words shared by storage, validation and rendering"

[[owns]]
path = "crates/farhelm-proto/src/host_name.rs"
tag = "move"
reason = "host display-name policy shared with clients"

[[owns]]
path = "crates/farhelm-proto/src/http.rs"
tag = "move"
reason = "machine-read tokens the GUI branches on"

[[owns]]
path = "crates/farhelm-proto/src/notices.rs"
tag = "move"
reason = "notice shape served and pushed to the GUI"

[[owns]]
path = "crates/farhelm-proto/src/open_extensions.rs"
tag = "move"
reason = "download-opening allowlist shared by helm and settings UI"

[[owns]]
path = "crates/farhelm-proto/src/provisioning.rs"
tag = "move"
reason = "provisioning progress and probe shapes served to the GUI"

[[owns]]
path = "crates/farhelm-proto/src/session_requests.rs"
tag = "move"
reason = "session request and reply bodies the helm and GUI share: launch routes, session group edits and grouped Stop and suspend"

[[owns]]
path = "crates/farhelm-proto/src/tensorlake.rs"
tag = "move"
reason = "Tensorlake account settings shapes"

[[owns]]
path = "crates/farhelm-proto/src/terminal_socket.rs"
tag = "move"
reason = "terminal socket control frames between helm and desktop"

[[owns]]
path = "crates/farhelm-proto/src/ui_channel.rs"
tag = "move"
reason = "UI channel wire types; belongs at src/gui_api/ui_channel.rs"

[[owns]]
path = "crates/farhelm-proto/src/ui_channel/path.rs"
tag = "move"
reason = "ApiPath trust boundary; belongs at src/gui_api/ui_channel/path.rs"

[[owns]]
path = "crates/farhelm-proto/src/voice.rs"
tag = "move"
reason = "voice preference grammar shared by the helm and GUI"
+++

# The helm-GUI API surface

See `crates/farhelm-proto/src/ui_channel.rs` and its `path` module for the channel envelopes and command paths.

## Summary

**The UI channel**

- R-59V36: One WebSocket per UI (`GET /api/ui`) carries commands, replies, recording activity and pushed collections
  (full snapshot on open, then changes per collection). Terminals stream separately and transfers use plain HTTP.
  Recording reports bypass both command lanes without a reply and replace or clear the channel's one hold, which ends on
  disconnect.
- R-17MA0: Commands are ordered by default: each ordered command starts only after the preceding ordered command
  replies, so a launch cannot overtake its template save. The session query is outside this order (R-RQCY2).
- R-YYTPX: The GUI may mark independent commands Unordered; those start on arrival and may answer in any order,
  alongside ordered work.
- R-RQCY2: The session query waits only for the session query before it, never for another command, whatever lane the
  GUI names; Suspend's host activity read uses the unordered lane.
- R-24ZQS: Queued ordered and in-flight unordered commands share one backlog limit; the channel serializes replies and
  pushes; heartbeats bypass both lanes.

**Paths are a trust boundary**

- R-D243J: GUI commands are built only through one path builder that percent-encodes each segment; the path type has no
  public constructor from a string.
- R-NK265: A supervisor-supplied id (e.g. a tab id such as ../../victim) must never be able to retarget a UI-channel
  request.
- R-6QE7B: The helm refuses non-canonical command paths by failing to decode them: they never reach the router and the
  channel is closed as for any unreadable message.

**Other shared shapes**

- R-ER9V6: The environment host view reports confirmed absence only on current, conclusive provider evidence about that
  environment. A change of binding or a result that fails to establish absence clears it even within one phase. A
  missing or false flag establishes nothing. Omit false and default to false on receipt. The flag grants no deletion
  authority.
- R-N2MWH: The host view reports a user's Retry of an unreachable host separately from the connection phase. It says
  whether the attempt is running or the last one failed. Automatic probes and internal retries never set it. The running
  state ends however the attempt ends. Superseding the attempt or leaving Unreachable clears the report. Omit it when
  unset and default to absent on receipt. Absence establishes nothing.
- R-TDJDG: Only the helm supplies `duplicate_identity` on a reply, failed Uninstall recheck, grouped Stop failure,
  container check, recipe place or creation proposal. Keep the reported Farhelm ID and display names raw for the GUI.
  Name only a confirmed current holder. Omit the field when absent and default to absent on receipt. Absence establishes
  nothing. Keep the plain reason and identify the refusal surface. Only the helm handler's in-process extension supplies
  the field on a reply. A 500 replacing an oversized response drops it and all markers. Reply Debug omits the field and
  body.
- R-R013M: Two helm-only response headers (R-K9Q1A), `x-farhelm-delete-confirm-unconditional` and
  `x-farhelm-delete-confirm-force`, each its own `HelmMarker`, mark a refused single-session Delete that the user can
  override.
- R-RTG00: Grouped Stop and suspend sends one unordered command per host. Strict shared bodies carry each session's full
  ID and Stop guards, then each Stop result and one Suspend outcome for the host. A duplicate ID after preflight belongs
  only to the affected Stop (R-TDJDG).
- R-2VD3M: Only an initial shell-tab attach refused as Unavailable earns `tab_unavailable: true` (code `other`) on the
  helm's `detached` notice; a desktop that recognizes it waits for Reconnect, and an older helm may omit it.
- R-W8BNX: For every initial terminal or chat `Unavailable` attach refusal the helm forwards only that supervisor
  reply's `lasting_refusal` with its reason on the existing `other` notice. Missing or false is unclassified. The bit
  changes presentation only, including on shell tabs (R-2VD3M). Omit false and default to false on receipt.
- R-X1SRH: File-transfer JSON bodies and a save's streamed events are `farhelm_proto::file_transfers` types shared by
  helm and helm client.
- R-P7EN8: Helm and UI share stable lowercase appearance words via `farhelm_proto::host_appearance`; reordering never
  reinterprets saved values and unknown words are refused at HTTP.
- R-KRECB: Only ordinary SSH hosts carry named credential choices. Save replaces all if the required opened identity
  matches at commit. Report delivery separately. Distinguish a host offline when the helm publishes the saved choices
  from unconfirmed delivery. Promise later delivery only while identity is unchanged. Only confirmation counts as sent.
  Failures give a reason and never undo saves. `used_by_hosts` is untrusted and any host may carry a delivery warning
  (detail).
- R-1Z8ZE: Only ordinary SSH hosts carry their own outbound tunnel list and separate live status. Save requires the
  identity seen at open and the whole list, rejecting unknown fields. Export defaults off independently of credentials.
  Inspection and import count only the tunnels an import installs and their hosts, excluding a host whose identity
  matches this machine's (wire defaults in detail).
- R-TQJ0F: Preferences carry optional voice shortcut, preamble and input device UID strings. The helm and GUI share
  their validators, independent of the platform and which devices are connected.
- R-X423Y: `farhelm_proto::gui_api::config_bundle` is the single shared home for the non-secret configuration-bundle
  JSON bodies; the manifest is decoded strictly, and a layout change bumps `FORMAT_VERSION`, which a reader refuses
  unless it equals its own (detail).

## Rules

### R-59V36: One UI channel per UI

On `farhelm_proto::ui_channel::UI_CHANNEL_PATH`, `voice_recording` bypasses both command lanes without a reply. Its
numeric `host` replaces this channel's one idle suspension hold (R-AM9XZ, R-2P4J5). Null or disconnect releases it.
Separate streams and transfers follow R-GTBE3 and R-EKDXV.

enforced_by: test:crates/farhelm-proto/src/ui_channel.rs::voice_recording_reports_only_the_host_or_null,
test:crates/farhelm-helm-client/tests/real_helm.rs::a_command_s_changes_are_applied_before_its_reply_resolves,
test:crates/farhelm-helm/src/ui_channel_tests.rs::the_snapshot_on_open_holds_every_collection_as_served, review

### R-17MA0: Ordered by default

Beyond R-E2H8W (the helm receives the window's commands in the order the user gave them): the channel starts each
ordered command after the preceding ordered command replies, whether done, refused or accepted. The session query has
its own order (R-RQCY2), whatever lane the GUI asks for.

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::a_command_waits_for_the_one_before_it_while_heartbeats_are_answered,
test:crates/farhelm-helm/src/ui_channel_tests.rs::unordered_work_answers_with_its_changes_while_ordered_commands_stay_fifo

### R-YYTPX: The unordered lane

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::unordered_work_answers_with_its_changes_while_ordered_commands_stay_fifo,
test:crates/farhelm-helm-client/src/channel/tests.rs::unordered_replies_can_overtake_both_lanes

### R-RQCY2: Which lane two commands take

The session query changes only the channel's own projection, and no other command reads that, so its one order is
against other session queries: the helm answers each as it arrives, and their replies come in the order they were sent.
The GUI relies on that order to tell which choice a reply serves. Suspend's activity read reads the helm's session cache
for that host.

enforced_by: test:crates/farhelm-helm/src/ui_channel_tests.rs::a_session_query_waits_only_for_the_query_before_it,
review

### R-24ZQS: One backlog limit

enforced_by:
test:crates/farhelm-helm/src/ui_channel_tests.rs::a_mixed_backlog_shares_the_cap_and_cancels_held_unordered_work_on_exit,
test:crates/farhelm-helm/src/ui_channel_tests.rs::a_command_waits_for_the_one_before_it_while_heartbeats_are_answered,
review

### R-D243J: One path builder

The path type is the envelope's path field, so feature code cannot format a path by hand, and the builder and the
decoding check sit in one place so they cannot drift apart.

enforced_by: test:crates/farhelm-proto/src/ui_channel/path.rs::every_built_path_parses_back_to_itself, review

### R-NK265: Supervisor ids cannot retarget a request

Ids that come from a supervisor (tab ids, for example) get no check on the helm side.

enforced_by: test:crates/farhelm-proto/src/ui_channel/path.rs::host_supplied_ids_cannot_change_the_path_structure,
test:crates/farhelm-proto/src/ui_channel/path.rs::an_encoded_separator_in_a_segment_is_detected

### R-6QE7B: Non-canonical paths do not decode

Non-canonical means dot segments (plain or percent-encoded), empty segments, fragments, and characters no URI carries. A
correct GUI never meets this, because its builder cannot produce such a path.

enforced_by: test:crates/farhelm-proto/src/ui_channel/path.rs::non_canonical_paths_are_refused_and_canonical_ones_pass,
test:crates/farhelm-proto/src/ui_channel/path.rs::paths_serialize_as_strings_and_decode_only_when_canonical,
test:crates/farhelm-helm/src/ui_channel_tests.rs::a_command_whose_path_is_not_canonical_ends_the_channel_unrouted

### R-ER9V6: A missing sandbox or container

`EnvironmentHostView.confirmed_missing` defaults to false and is omitted when false. It carries the provider evidence
for R-08DR0 independently of the connection phase. A stopped container, for example, also reads as `NotRunning`
(R-JKZVP), but it still exists.

enforced_by:
test:crates/farhelm-proto/src/environment.rs::confirmed_missing_is_optional_and_independent_of_running_state,
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::a_sandbox_out_of_sight_stays_uncertain,
test:crates/farhelm-helm/src/environment/podman/tests.rs::only_a_verified_missing_container_is_reported_gone,
test:crates/farhelm-helm/src/manager.rs::a_deleted_sandbox_is_unreachable_with_the_remedy, review

### R-N2MWH: A user's Retry of an unreachable host

Each new user retry moves `HostView.retry_probe` from absent or `Failed` to `Running`. Only a completed attempt that
leaves the host unreachable moves it to `Failed`. The transition through `Running` distinguishes repeated failures even
when the diagnostics are identical. Reporting the attempt changes neither the phase nor the retry cadence (R-AGKEP).
Leaving Unreachable ends the report, even if the connection pauses for SSH sign-in and later fails.

enforced_by: test:crates/farhelm-helm/src/http_contract_tests.rs::host_list_serializes_to_the_shared_fixture,
test:crates/farhelm-helm/src/manager.rs::user_retry_reports_running_then_failed,
test:crates/farhelm-helm/src/manager.rs::a_hold_clears_a_running_user_retry,
test:crates/farhelm-helm/src/manager.rs::a_replacement_actor_does_not_inherit_a_user_retry, review

### R-TDJDG: Duplicate Farhelm ID refusals

`Reply`, `ProvisioningView` for a failed Uninstall recheck, the affected `HostStopResult::Failed`, `ContainerCheckView`,
`RecipePlaceView` and `CreationProposal` carry an optional `DuplicateIdentityRefusal` alongside the plain reason. Its
`surface` identifies Uninstall, a host action (with the refused host's display name) or a container check. The reported
`identity` and optional `holder_name` travel unescaped so the GUI can show spaces in the ID (R-ZTSHZ) without treating
an escape as literal host text. An absent holder means the helm could not confirm one.

Only an in-process response extension set by a helm handler can supply the field on a reply (R-K9Q1A). Never infer it
from peer output or HTTP headers. A 500 replacing an oversized response drops it along with the markers. Debug output
for a reply omits both the field and the body.

enforced_by:
test:crates/farhelm-proto/src/ui_channel.rs::a_replys_markers_are_left_out_when_empty_and_round_trip_when_present,
test:crates/farhelm-proto/src/ui_channel.rs::a_duplicate_refusal_survives_the_channel_but_stays_out_of_debug,
test:crates/farhelm-proto/src/ui_channel.rs::container_views_omit_absent_duplicates_and_keep_unconfirmed_ones, review

### R-R013M: Delete confirmations

Each has the value `confirmation-required`. When the helm sends them is the helm's sessions contract (R-HHW48).

enforced_by:
test:crates/farhelm-proto/src/ui_channel.rs::each_marker_is_one_helm_header_and_value_with_its_own_wire_word,
test:crates/farhelm-helm/src/ui_channel_tests.rs::each_helm_marker_header_reaches_the_reply_and_nothing_else_does

### R-RTG00: Grouped Stop and suspend on the UI channel

The desktop builds `POST /api/hosts/{id}/stop-and-suspend` with `ApiPath` on `Lane::Unordered` so one host can finish
while another is still stopping sessions. The shared bodies in `crates/farhelm-proto/src/session_requests.rs` reject
unknown fields (`#[serde(deny_unknown_fields)]`).

`HostStopAndSuspendRequest.sessions` lists `HostStopSessionTarget` objects, each with the full session `id` and its own
`request` (`SessionStopRequest`, R-B2QVC). In a 200 reply, `HostStopAndSuspendOutcome.sessions` lists one
`HostStopSessionResult` per target in request order, with the same `id` and a `result` tagged by `state` (`stopped` with
an optional `notice` or `failed` with an `error` string and optional `duplicate_identity` for that Stop only). The
host's `suspend` field is a `HostSuspendOutcome` tagged by `state` (`suspended`, `skipped_stop_failed`,
`skipped_cleanup_incomplete` or `failed` with an `error` string). R-H0WDZ decides which. Error strings are for display
only (R-4NHYT).

enforced_by: test:crates/farhelm-proto/src/session_requests.rs::grouped_stop_request_is_strict,
test:crates/farhelm-proto/src/session_requests.rs::grouped_stop_outcomes_round_trip, review

### R-2VD3M: An unavailable tab waits for Reconnect

Unreachable hosts and lost connections omit the field, so the desktop keeps retrying. A marked detach shows the
supervisor's reason. An older helm can omit the field and an older desktop ignores it; it does not change the supervisor
protocol.

enforced_by: test:crates/farhelm-helm/src/terminal.rs::only_an_explicit_unavailable_tab_reply_is_marked,
test:crates/farhelm-proto/src/terminal_socket.rs::unknown_and_codeless_notices_still_parse, review

### R-W8BNX: Lasting refusals on the detached notice

Forward R-JARWN's indication on `TerminalServerMessage::Detached` with code `other`. Never infer it from the words of a
refusal. Omit false and default to false on receipt. It changes no retry decision, including the independent
`tab_unavailable` exception (R-2VD3M).

enforced_by: test:crates/farhelm-proto/src/terminal_socket.rs::lasting_refusal_is_additive,
test:crates/farhelm-helm/src/terminal.rs::only_unavailable_attach_forwards_lasting_refusal, review

### R-X1SRH: Shared transfer bodies

The request and stat bodies, the events of a save into Downloads and the attachment upload's answer are these types, so
neither side restates the other's.

enforced_by: test:crates/farhelm-proto/src/file_transfers.rs::every_body_decodes_from_and_encodes_to_its_literal_json,
review

### R-P7EN8: Stable appearance words

Icon and color choices are stored and exchanged as these words. An unknown word is refused, never mapped to another
identity.

Why: reordering the picker must never reinterpret saved values.

enforced_by: test:crates/farhelm-proto/src/host_appearance.rs::icon_words_round_trip_through_storage_and_json,
test:crates/farhelm-proto/src/host_appearance.rs::color_words_round_trip_through_storage_and_json,
test:crates/farhelm-helm/src/hosts.rs::appearance_route_validates_stores_and_announces_only_changes

### R-KRECB: Host credential shapes

`HostView.credentials` is present for every ordinary SSH host, all-`None` choices included, and absent for the local
host and environment hosts, whose credentials come from their recipe. `SaveHostCredentials` requires
`expected_identity`, the registry's `HostView.identity` when the user made the choices. Adoption can keep the same host
entry, so the helm refuses a different identity at commit (R-M6FBY). Explicit `null` matches only an identity still
unknown. Omitting the field is an error.

The selection is complete. An absent or `null` choice means None, never "keep". Unknown fields are refused so a field a
newer client sets is not silently dropped. The helm validates the choices with `check_credential_selections`, as it does
for a recipe. `Credential.used_by_hosts` holds host display names, which are untrusted text a client renders as such
(R-BHA03), and defaults to empty. `HostView.credential_warning` is the single delivery warning for ordinary SSH hosts
and environment hosts alike. Neither the environment view nor a provider-specific view duplicates it.

`SavedHostCredentials` reports delivery separately from the committed selection. Only confirmed delivery of that
selection counts as sent. Report a failed attempt with its reason. Report separately when the host had no live
connection when the helm published the saved choices for delivery (R-M6FBY). This save sent nothing. The next connection
delivers the stored choices (R-HK5RP). The GUI promises that later delivery only while the host's identity is unchanged.
Distinguish unconfirmed delivery, including a skipped, interrupted or superseded attempt. A later connection state or
warning proves nothing about this delivery. The reason can say that delivery is still in progress at the reply bound
(R-MBSGY). A failure never undoes the save.

enforced_by:
test:crates/farhelm-proto/src/ui_channel.rs::host_credential_saves_require_an_explicit_identity_even_when_unknown,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::a_done_save_says_whether_the_host_received_it,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::first_contact_before_an_offline_save_reply_keeps_the_confirmation,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::a_credential_draft_cannot_follow_a_host_to_a_new_installation,
test:crates/farhelm-helm/src/hosts.rs::an_ssh_hosts_credential_choices_save_and_block_deleting_what_they_name,
test:crates/farhelm-helm/src/hosts.rs::saving_a_disconnected_ssh_hosts_credentials_commits_them_with_no_delivery_failure,
test:crates/farhelm-helm/src/hosts.rs::saving_a_connected_ssh_hosts_credentials_delivers_them_before_the_reply,
test:crates/farhelm-helm/src/hosts.rs::a_failed_reconnect_does_not_confirm_an_interrupted_credential_save,
test:crates/farhelm-helm/src/hosts.rs::host_credential_saves_refuse_names_the_catalog_does_not_hold_with_that_kind,
test:crates/farhelm-helm/src/hosts.rs::only_ordinary_ssh_hosts_take_credential_choices,
test:crates/farhelm-helm/src/hosts.rs::environment_hosts_list_no_credential_choices,
test:crates/farhelm-helm/src/credentials_tests.rs::routes_never_return_secrets_and_refuse_identity_changes, review

### R-1Z8ZE: Ordinary SSH host outbound tunnels

`HostView.outbound_tunnels` carries the saved list, including an empty list. The optional top-level `HostView.tunnels`
reports live status for the connection, so a successful save alone says nothing about which ports are listening.
Environment hosts keep their recipe tunnels and nested status.

`SaveHostTunnels` requires the complete list (`[]` clears it) and `expected_identity`, the `HostView.identity` the user
opened. Explicit `null` matches only a still unknown identity at commit (R-MXNY1). Unknown fields in the request or a
mapping are errors. The same checks apply as for recipe tunnels (R-MV2BV).

`ExportConfigRequest.include_ssh_host_tunnels` defaults to false independently of credentials. In `ConfigBundleCounts`,
`ssh_host_tunnels` counts the mappings an import installs (none on a host with this machine's identity, R-YQD2C) and
`ssh_hosts_with_tunnels` the ordinary SSH hosts with at least one. Both default to zero on decode. Inspection and import
derive them from the validated bundle and this machine's identity, so neither the manifest nor its layout version
changes (R-X423Y).

enforced_by: test:crates/farhelm-proto/src/ui_channel.rs::host_tunnel_saves_require_identity_and_a_complete_strict_list,
test:crates/farhelm-proto/src/gui_api/config_bundle.rs::omitted_tunnel_fields_grant_no_access, review

### R-X423Y: Configuration bundle shapes

`ConfigBundleInspection` and `ConfigImportResult` are defined here once. The inspection carries no per-host post-clone
override (R-8AK1X). The bundle manifest is decoded strictly: an unknown field is refused, and a layout change an older
build would misread bumps `FORMAT_VERSION`, which a reader refuses unless it equals its own.

enforced_by: review

### R-TQJ0F: Voice preferences

`ui_channel::Preferences` omits unset strings on output and reads missing or null strings as unset.
`farhelm_proto::voice` defines the checks for the three fields.

- `voice_shortcut` (`VoiceShortcut`) defaults to Right Option. A lone modifier names the side (`left-` or `right-`) and
  one of `option`, `command`, `control`, `shift`. A chord names its modifiers once each in `ctrl-alt-cmd-shift` order,
  then the key, e.g. `ctrl-alt-k`. F5 through F12 also work alone. Bare printable keys, Shift alone with a printable key
  and fixed shortcuts on either platform are reserved. An explicit Option or Control chord can take precedence over
  typing a character or a terminal control sequence.
- `voice_preamble` (`VoicePreamble`) defaults to `DEFAULT_VOICE_PREAMBLE`. It allows at most 2,000 ASCII letters,
  digits, spaces and punctuation from `. , : ; ! ? ' " - _ ( ) /` in total and must contain at least one non-space. The
  check includes leading and trailing bytes.
- `voice_input_device_uid` (`VoiceInputDeviceUid`) is a nonempty CoreAudio UID of at most 512 bytes without control
  characters. Unset follows the system default. A disconnected device keeps its UID.

These fields belong to the embedded helm's GUI channel. They change neither the supervisor protocol nor the
configuration bundle layout (R-X423Y).

enforced_by: test:crates/farhelm-proto/src/voice.rs::voice_preferences_are_optional_strings,
test:crates/farhelm-proto/src/voice.rs::shortcuts_preserve_typing_and_fixed_bindings,
test:crates/farhelm-proto/src/voice.rs::preamble_is_one_bounded_line_of_prose,
test:crates/farhelm-proto/src/voice.rs::device_uids_are_bounded_and_opaque, review
