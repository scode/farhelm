+++
kind = "area"
scope = "Transports and network detail: loopback window-helm edge and credential, helm-supervisor transports, spawn IPC credential, SSH policy and outbound tunnels, per-item network fetch rules, reserved names, display escaping, file permissions, copyable commands, client hardening"
+++

# Security

This part covers connection safeguards, request contents, display escaping and hygiene for files and copyable commands.
The global part defines the trust boundaries (the Unix account, a supervisor trusting its owning helm, hostile hosts)
and lists outbound connections. The session-creation part covers trust in local shell setup, custom command flags and
agent settings files (R-H0FBP).

## Summary

**The window and its embedded helm**

- R-0RTR8: The window reaches its embedded helm over loopback only: a fresh port per launch, bound only to `127.0.0.1`,
  accepting only that launch's in-memory credentials.
- R-G4T33: Helm credentials never reach the database and no request can obtain one, so the window has no credential to
  lose or renew.
- R-HPHZ9: Establishing the desktop app as a client relies only on the credential the app's own process holds, the one
  credential the helm accepts; there is no browser sign-in.
- R-8EG9Z: The desktop app never involves a user-visible credential: its credentials are minted for each launch, so it
  never signs in.
- R-PDQWA: The helm refuses browser-sent requests: any request with an `Origin` header, or a `Sec-Fetch-Site` of
  `cross-site` or `same-site`, has no authority.
- R-W6BCG: The window cannot tell its helm from another local user's process that binds the same port while the helm is
  down; accepted for the desktop app.
- R-5XZ9E: TLS serving and non-loopback binding are post-v1 (with any remote helm); the helm serves no browser UI and no
  token exchange.
- R-1X954: The desktop app is held to a high bar: proportionate hardening that limits a hypothetical flaw's reach or
  stops other software passing for it is wanted.

**Helm to supervisor, and sessions to their supervisor**

- R-AN2WP: Remote supervisors are reached through the user's SSH access, containers through a Podman exec pipe, and the
  helm's own machine through local IPC, all carrying one supervisor protocol.
- R-Q11V7: SSH to supervisors authenticates with the user's own configuration and can ask for sign-in in the desktop
  app; Tensorlake sandboxes use Farhelm's separate key.
- R-MX8V1: Supervisors listen on no network port except IPv4 loopback ports claimed for configured outbound tunnels. The
  helm claims recipe tunnels on environment hosts and per-host tunnels on ordinary SSH hosts, never on the local host or
  an unrecognized host kind. Any account on the listening host can use them.
- R-PHRDP: A supervisor does not know its provider or host kind, and there is no supervisor token to manage.
- R-RXWXY: The spawn CLI inside a session reaches its own supervisor over local IPC only, never the network.
- R-QH4C2: The per-session spawn credential identifies the asking session and dies with it; it neither limits operations
  to that session nor contains same-account processes.

**SSH**

- R-6DKB4: Provisioning rides the user's existing SSH access (keys, agent, config), with the Tensorlake identity policy
  as the exception.
- R-XJC7V: Farhelm stores no SSH credentials except one ed25519 key pair for Tensorlake. Only Settings’ Create SSH key
  or an explicit Tensorlake Add or setup rerun probe can generate a missing key. Before either probe, tell the user it
  can create the key, even when creation confirmation is skipped. Never replace an existing key or offer it to other
  hosts.
- R-R70J7: SSH config governs reaching and authenticating to a host only; Farhelm's ssh connections always disable
  agent, X11 and port forwarding and override remote and local commands.
- R-X13TX: A helm started within a minute of the old one stopping can reuse its shared SSH connection. Of the
  connections Farhelm opened, only those from before v0.22.0 could have inherited port forwards from the user's SSH
  config. Those forwards last until the connection closes (accepted).
- R-ZRGPV: Explicit localhost tunnels are a separate, consented raw-TCP relay inside Farhelm's protocol, from the Mac to
  the session host's loopback only, not SSH forwarding.

**Outbound tunnels**

- R-DP4DG: Outbound tunnels relay raw TCP from configured IPv4 loopback ports on environment and ordinary SSH hosts over
  the supervisor connection to destinations in the helm's own snapshot for that connection only.
- R-D2FPQ: Outbound tunnels stop on disconnect, suspend, adoption or removal. Changing an ordinary SSH host's tunnels
  reconnects it immediately if connected and leaves it alone otherwise. Recipe edits wait for the next connection. A
  failed bind retries with backoff while connected. Hosts shows each mapping and its status, with an amber dot on
  failure unless a blocking red phase takes precedence (R-X5SGW).
- R-RXATZ: Tunnel listeners close within seconds if the helm process dies and within about two minutes if its machine
  goes silent; disconnecting leaves no separate tunnel connection that could keep a sandbox awake.

**What each network request sends**

- R-8YYQY: An installed stable Mac app starting on a newer release with upgrade highlights on fetches whats-new.json
  after its startup dialogs, as a plain HTTPS GET with no redirects, sending no credentials, cookies, release versions
  or helm state.
- R-VYXY7: Fresh installs, apps that already showed or skipped this release, and apps with highlights off never fetch
  whats-new.json; the automatic-update toggle does not control it.
- R-5RV5D: A screenshot link from whats-new.json can only open an entry on the HTTPS Release notes page on farhelm.io.
- R-1E8H3: The announcement check fetches the announcement feed and its `.minisig` with plain HTTPS GETs, following no
  redirects and sending no credentials, cookies, or user, machine or release metadata.
- R-H7RX5: The helm verifies the feed's signature and its exact announcement purpose with the compiled-in release keys
  before parsing the body.
- R-QTSYK: Announcement targeting is evaluated locally, with local information only.
- R-BGQ6A: An announcement link opens only if it is HTTPS on `farhelm.io` without user information or a custom port.
- R-TJ3KT: With ntfy configured, the helm posts waiting, blocked and test alerts to the saved server and topic,
  following no redirects; they carry session titles and host names, and a blocked alert also the agent-written reason,
  which Farhelm's disclosures name.
- R-NBT3T: Settings accept any plain-HTTP ntfy server URL without restricting it to private addresses or warning, so any
  HTTP server configured there receives titles, host names, blocked alerts' agent-written reasons and any token without
  TLS (known gap).
- R-QC2AG: The helm uses the saved Tensorlake API key, or one the user is saving, as a bearer token only for user
  actions (detail) and, on registered sandboxes, status checks before dialing, while suspended or suspending, or while
  setup has not yet recorded where Farhelm is installed (limit in detail), and idle auto-suspend when enabled (R-AM9XZ).
- R-XYM7C: Tensorlake API requests follow no redirects and are not retried, and the key appears in no ordinary reply,
  error message or log (only an explicit opt-in configuration export with credentials included returns it).
- R-75P3H: Tensorlake sandbox SSH goes through Tensorlake's gateway offering Farhelm's registered ed25519 key first; the
  user's proxy and jump configuration still apply.
- R-2RE4K: The Tensorlake gateway's host key is recorded on first use in a known_hosts file in the helm's state
  directory, never in the user's own.

**Reserved names**

- R-8HR8Y: A resource matching Farhelm's reserved names or carrying its ownership labels is treated as Farhelm's under
  the cleanup rules, even if made outside Farhelm.

**Showing host-supplied text**

- R-07RYQ: Host-supplied text the GUI shows outside a terminal is escaped so invisible and direction-changing characters
  are visible (the emoji selector inside a real emoji excepted), accessible names included; raw terminal output is
  exempt; a directly integrated agent's transcript is not, though its host first removes terminal color and cursor codes
  and overwritten progress text from the agent's stderr and from command output (R-TVR0D).
- R-ZTSHZ: Identity labels the user compares, such as installation ids in the adopt prompt, also show spaces visibly, so
  two different identities never look alike.

**Files and copyable commands**

- R-2CQ24: Farhelm follows good permission practice for files and directories it creates, such as restricting a file
  right after creating it, whether or not the spec names the file.
- R-Y02XN: Farhelm spends no significant complexity defending against a broad umask, such as closing the gap between
  creating a file and restricting it.
- R-4MRGE: In copyable commands Farhelm trusts the user's own host names, SSH destinations and state directory path not
  to hold characters a shell or terminal interprets; remote-supplied text gets no such trust.

**Configuration export and import**

- R-GTD84: Configuration export and import run only through the desktop UI over loopback, never through supervisors or
  the agent CLI. Export excludes installation identity, includes saved secrets only behind an unencrypted opt-in
  (warning and mode 0600) and ordinary SSH host outbound tunnels only behind a separate opt-in (explaining local service
  access). Import validates and migrates untrusted bundles, including checking host tunnels, in a bounded, defensive
  private temporary directory before touching live state.

## Rules

### R-0RTR8: Loopback only

The helm chooses a fresh, kernel-selected loopback port at each launch, binds only the IPv4 literal `127.0.0.1` and
refuses to bind any other address, and accepts only the credentials minted in memory for that launch and handed to the
window directly. It serves no web page.

enforced_by: test:crates/farhelm-helm/src/middleware.rs::hosts_other_than_this_helms_ipv4_loopback_literal_are_refused,
test:crates/farhelm-helm/src/auth.rs::credentials_are_scoped_to_the_minting_process, review

### R-G4T33: No credential to lose

enforced_by: review

### R-HPHZ9: The app's own credential is the only one

Nothing that establishes the desktop app as a client may rely on anything but the credential the app's own process
holds; any hardening that keeps other software from passing for the app goes through that credential. No HTTP route
mints a credential. The credential dies with the helm process, so nothing persists or accumulates across launches, and
the desktop app keeps none on disk.

enforced_by: test:crates/farhelm-helm/src/auth.rs::credentials_are_scoped_to_the_minting_process, review

### R-8EG9Z: No user-visible credential

enforced_by: review

### R-PDQWA: Browser requests have no authority

A page in the user's browser on the same machine therefore cannot reach the helm.

Why: Farhelm's own clients never send `Origin`, so a request that carries one came from a web page and is refused
whatever its value.

enforced_by: test:crates/farhelm-helm/src/middleware.rs::any_origin_is_refused,
test:crates/farhelm-helm/src/middleware.rs::cross_site_and_same_site_fetches_are_refused

### R-W6BCG: A port taken over while the helm is down

The credential keeps other local processes and users out, but it does not let the window tell the helm apart from
another local user's process that binds the same port while the helm is down. `docs/security.md` records the reasoning.

Why: the gap barely exists for the desktop app: its embedded helm holds the port for the app's whole life, and the app
exits when its helm ends, so no window is left talking to a port the helm gave up.

enforced_by: review

### R-5XZ9E: No TLS, remote binding or browser UI in v1

enforced_by: review

### R-1X954: Client hardening is wanted

Hardening that narrows what a hypothetical flaw in the desktop app could reach, or that keeps other software from
passing for it, is wanted as long as it stays proportionate.

enforced_by: review

### R-AN2WP: Three transports, one protocol

Containers on a remote container host are reached through SSH to that host, then the Podman exec pipe.

enforced_by: review

### R-Q11V7: SSH authentication

The Tensorlake key is R-XJC7V's.

enforced_by: review

### R-MX8V1: Supervisors listen on no network port

The claiming full-authority helm connection owns the listener (R-DP4DG). On shared SSH hosts any local account can
connect.

enforced_by: review

### R-PHRDP: Supervisors are host-kind blind

enforced_by: review

### R-RXWXY: The spawn CLI uses local IPC

enforced_by: review

### R-QH4C2: The spawn credential is an interface credential

Fleet operations follow the agent CLI's contract and the confirmed trust boundaries, not a per-session scope. The
credential is not containment against processes with the same Unix account authority.

enforced_by: review

### R-6DKB4: Provisioning uses the user's SSH access

The Tensorlake exceptions are R-75P3H and R-XJC7V.

enforced_by: review

### R-XJC7V: Farhelm's one SSH key

Farhelm stores no SSH credentials of its own, with one exception for Tensorlake sandboxes. For those hosts alone the
helm keeps an ed25519 key pair of its own in its state directory (private key mode 0600, no passphrase), generated with
`ssh-keygen` and never replaced while it exists; Settings then shows the command that registers it. Farhelm never offers
this key to any other host.

The key is generated only when the user asks for it. Settings' **Create SSH key** asks for it. An explicit Tensorlake
setup probe (pressing **Continue** in **Add host**, or running setup again on a sandbox host; R-E9DEE) may also create a
missing key, provided the UI says before the user starts the probe that it can create a missing key, even if setup
confirmation is skipped. Nothing else generates it: starting a sandbox session without the key is refused.

Why: Tensorlake's SSH gateway admits only keys registered with the user's Tensorlake account, and only a user login, not
an API key, can register one.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/tests.rs::the_ssh_key_is_created_only_on_request_with_private_permissions,
test:crates/farhelm-helm/src/tensorlake/tests.rs::a_damaged_key_is_reported_not_replaced,
test:crates/farhelm-helm/src/tensorlake/ssh.rs::options_name_farhelms_key_and_known_hosts_and_never_share

### R-R70J7: What the user's SSH config governs

The user's SSH config governs reaching and authenticating to the host (keys, the ssh agent for authentication,
ProxyJump, Match blocks), not what rides Farhelm's connections. Whatever the config says, Farhelm's own ssh connections
(the supervisor connection and every provisioning step alike) disable SSH agent, X11 and port forwarding, and override
the settings that would replace, wrap or cut off Farhelm's own remote command: a `RemoteCommand`, a forced terminal, a
`LocalCommand`, and `SessionType`, `StdinNull` and `ForkAfterAuthentication`. A remote host therefore cannot reach the
helm machine's ssh agent, display or local ports through SSH forwarding on a connection that stays up around the clock.

enforced_by: test:crates/farhelm-helm/src/ssh.rs::every_connection_overrides_forwarding_and_the_remote_command

### R-X13TX: Port forwards on a reused shared connection

On a Mac, quitting the app, installing an update and reopening it can all happen within the 60 seconds SSH keeps a
shared connection open after its last client leaves. The new helm's SSH options don't cancel existing port forwards.
Reusing the connection can keep them alive much longer than a minute. They end when the connection sits unused for over
a minute, the link to the host drops or someone runs `ssh -O exit` on its socket.

Farhelm has disabled forwarding on new connections since v0.22.0 (R-R70J7), before the upgrade floor (R-Q1FGJ). Farhelm
kept the socket name because adding a prefix to prevent reuse would permanently cost one character of the socket path
budget. A connection whose socket no longer fits loses sharing and interactive sign-in (R-VE1SC).

enforced_by: review

### R-ZRGPV: Localhost tunnels are not SSH forwarding

enforced_by: test:crates/farhelm/tests/e2e/tcp_relays.rs::supervisor_refuses_non_loopback_zero_port_and_missing_session,
review

### R-DP4DG: Outbound tunnels

Unlike desktop localhost tunnels, these start on the remote host. Agents and other users can reach `127.0.0.1` there.
The helm looks up the port in its snapshot and dials from its own machine. The supervisor never supplies a destination.
Containers use their recipe even when the SSH host running them has tunnels of its own.

enforced_by: review

### R-D2FPQ: Outbound tunnel lifecycle

Host details show each mapping and any failure reason. Claims last until disconnect. Recipe edits wait for the next
connection. Changing or clearing a connected ordinary SSH host's list immediately replaces its supervisor connection,
preserving shared SSH and running sessions. Disconnected hosts use the list on their next connection. Unchanged saves
leave connections alone.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/tunnels.rs::retries_recover_with_the_original_recipe_until_the_next_connection,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::failed_forwards_paint_the_rows_status_amber,
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::failed_forwards_paint_the_rail_dot_amber, review

### R-RXATZ: Outbound tunnels die with the helm

The two-minute stdin watchdog covers environments and ordinary SSH hosts (R-GFD8X, R-6E396). Held connections close with
the listeners.

enforced_by: review

### R-8YYQY: The upgrade highlights request

The app reads `https://farhelm.io/whats-new.json`.

enforced_by: test:crates/farhelm-desktop/src/whats_new.rs::only_an_enabled_upgrade_needs_the_website, review

### R-VYXY7: When the highlights request is not made

enforced_by: test:crates/farhelm-desktop/src/whats_new.rs::only_an_enabled_upgrade_needs_the_website

### R-5RV5D: Screenshot links

Any other destination is not opened.

enforced_by: test:crates/farhelm-desktop/src/whats_new.rs::screenshots_open_only_the_official_release_notes_page

### R-1E8H3: The announcement request

The feed is `https://get.farhelm.io/announcements.json`. The request sends no credentials, cookies, or user, machine or
release metadata.

enforced_by:
test:crates/farhelm-helm/src/network_announcements.rs::transport_distinguishes_absence_redirects_and_oversized_bodies,
review

### R-H7RX5: Announcements are verified before parsing

enforced_by: test:crates/farhelm-helm/src/network_announcements.rs::unauthenticated_and_unsupported_feeds_are_refused

### R-QTSYK: Local targeting

Version bounds, OS and expiry are evaluated locally; nothing about the installation is sent to decide them.

enforced_by:
test:crates/farhelm-helm/src/network_announcements.rs::an_active_feed_filters_locally_and_retains_text_from_unsafe_links

### R-BGQ6A: Announcement links

enforced_by:
test:crates/farhelm-helm/src/network_announcements.rs::an_active_feed_filters_locally_and_retains_text_from_unsafe_links

### R-TJ3KT: ntfy alerts

The post carries the optional access token (the notifications part). This connection sends session titles and host
display names. With **Agent is blocked** on, it also sends each blocked alert's reason (R-0880Z): text the agent wrote,
which may include file paths, commands, error output or anything else the agent chose to say. Every description Farhelm
gives of what alerts contain (this rule, the Notifications section of Settings, the website's security page and its
session-list page) says that blocked alerts carry agent-written text.

enforced_by: test:crates/farhelm-helm/src/ntfy_tests.rs::refusal_and_redirect_do_not_leak_or_retry, review

### R-NBT3T: Plain-HTTP ntfy

Plain HTTP is allowed so users can point alerts at a private ntfy server, but Settings do not restrict HTTP URLs to
private addresses or warn when a public HTTP server is saved. Any server saved with `http://` receives session titles,
host names, blocked alerts' agent-written reasons and any saved access token without TLS.

enforced_by: review

### R-QC2AG: Tensorlake API calls

At `https://api.tensorlake.ai`, user actions cover Test (list sandboxes), Save (checking which recorded sandboxes and
snapshots the new key and the saved key can see), Add host/setup, Delete sandbox (R-ZSN74), recipe build, preparation
and deletion (R-G6YCY, R-YT976), session launch/Delete, Suspend/Resume and listing/deleting leftovers, including
completion checks and cleanup on failure. An unfinished sandbox is checked only if the host has a saved sandbox ID or an
outstanding create (R-W601X).

enforced_by: test:crates/farhelm-helm/src/tensorlake/tests.rs::test_lists_sandboxes_with_the_saved_key,
test:crates/farhelm-helm/src/manager.rs::an_unfinished_sandbox_is_asked_about_only_with_a_record_of_it,
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::the_key_check_asks_nothing_without_a_need, review

### R-XYM7C: Tensorlake requests stay quiet

enforced_by: test:crates/farhelm-helm/src/tensorlake/tests.rs::an_echoed_key_is_redacted, review

### R-75P3H: Tensorlake SSH identity

Snapshot builds, preparation and sandbox-host connections reach the sandbox with `ssh` through Tensorlake's gateway.
Public-key authentication offers Farhelm's registered key first, excluding configured certificates and hardware-token
keys that could take priority. Other configured key files may follow it.

enforced_by: test:crates/farhelm-helm/src/tensorlake/ssh.rs::options_name_farhelms_key_and_known_hosts_and_never_share,
review

### R-2RE4K: The gateway's host key

enforced_by: test:crates/farhelm-helm/src/tensorlake/ssh.rs::options_name_farhelms_key_and_known_hosts_and_never_share

### R-8HR8Y: The reserved namespace is Farhelm's

That holds when a resource was created outside Farhelm, reuses a reserved name, or is a copy that kept Farhelm's labels.
The names and labels are R-B9R0S (Tensorlake sandbox prefixes), R-3C1FE (the legacy container name) and R-DBW0W (Podman
labels).

enforced_by: review

### R-07RYQ: Host text is escaped

This holds wherever the text appears and however it reached the helm (example: a model name saved into a template from a
cloned session).

Every character Unicode says to draw as nothing (`Default_Ignorable_Code_Point`) is spelled out, variation selectors
included. Exception: one emoji selector (U+FE0F) directly after a character that Unicode lists with an emoji variation
(a digit, `#` or `*` only as part of a keycap) is left alone, since it is part of an emoji the user sees. Two values
that differ only in such a selector can therefore look alike.

Exception: raw PTY terminal output is the remote program's own display and is not part of this rule. A directly
integrated agent's surface is Farhelm's own display of the agent's protocol, so all of it is escaped: its controls (the
permission request and its options, forms and what they show back (R-YC4WY), tool headers, plan entries, notices,
accessible names) and its transcript, the agent's prose and diffs included (R-TVR0D).

Before a directly integrated agent's stderr and command output reach the app, its host removes what R-TVR0D lists. The
app never relies on that: it escapes whatever arrives, so output the host left as sent, or that came from an older host,
still shows the codes.

enforced_by: test:crates/farhelm-supervisor/src/direct_agent/ansi.rs::leave_unrelated_controls_visible,
test:crates/farhelm-supervisor/src/direct_agent/acp/tests.rs::execute_drawers_keep_the_approval_raw,
test:crates/gui/farhelm-gui/src/host_text.rs::every_spoofing_string_is_shown_escaped_and_kept_raw_for_editing,
test:crates/gui/farhelm-gui/src/host_text.rs::a_sentence_is_named_with_its_host_parts_escaped,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::prompts_prose_and_diffs_are_drawn_escaped,
test:crates/gui/farhelm-gui/src/direct_agent/tests.rs::markdown_spans_are_drawn_without_markers_and_still_escaped,
test:crates/farhelm-desktop/src/local_host.rs::directional_and_invisible_characters_are_escaped_rather_than_rendered,
test:crates/farhelm-proto/src/text.rs::everything_unicode_draws_as_nothing_is_spelled_out,
test:crates/farhelm-proto/src/text.rs::only_the_selector_inside_a_real_emoji_stays_invisible,
test:crates/gui/farhelm-gui/src/approvals/card_tests.rs::hidden_selectors_on_the_card_are_spelled_out_and_emoji_are_not

### R-ZTSHZ: Compared identities show spaces

enforced_by: test:crates/gui/farhelm-gui/src/host_text.rs::an_identity_spells_everything_but_plain_ascii,
test:crates/gui/farhelm-gui/src/host_text.rs::duplicate_refusals_spell_the_id_once_and_isolate_each_value,
test:crates/gui/farhelm-gui/src/hosts/uninstall/tests.rs::a_duplicate_id_matches_hosts_in_the_dialog_copy_and_row,
test:crates/gui/farhelm-gui/src/settings/checkouts.rs::clear_cache_keeps_a_duplicate_id_and_isolates_both_names,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::a_container_check_distinguishes_a_space_from_a_literal_escape,
test:crates/gui/farhelm-gui/src/settings/recipe_place_tests.rs::a_duplicate_id_explains_the_place_and_its_disabled_rebuild,
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::duplicate_checks_use_the_raw_id_in_the_note_and_refusal,
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::a_duplicate_on_container_admission_reaches_the_open_launcher,
test:crates/farhelm-proto/src/text.rs::compared_identities_distinguish_spaces_escapes_and_empty_values,
test:crates/gui/farhelm-gui/src/host_text.rs::look_alike_values_are_different_values

### R-2CQ24: Permission practice

enforced_by: test:crates/farhelm-common/src/files.rs::write_private_file_is_0600_and_never_overwrites, review

### R-Y02XN: No defence in depth against a broad umask

enforced_by: review

### R-4MRGE: Trusted values in copyable commands

The trusted values include the working directory a relative state directory path resolves against. Farhelm need not
defend against such values in these commands, nor detect or refuse them.

Exception: text a remote host supplies is never trusted this way; R-07RYQ still applies.

enforced_by: review

### R-GTD84: Configuration bundles

Only the person at the desktop moves configurations. Export, inspection and import require the desktop device session
and browser-request guard (R-HPHZ9, R-PDQWA). No supervisor relays them and no agent verb exposes them.

Export leaves out what identifies this installation (its registry namespace, its own host's identity), its sessions and
their state, its launch, folder and environment history, and any file outside `helm.db`, such as Farhelm's Tensorlake
SSH key; recent GitHub repositories do travel. Saved secrets (catalog credentials, the Tensorlake API key, the ntfy
token and topic; without the topic, exported alerts are off) travel only when the user opts in. The bundle then holds
them unencrypted, the desktop app says so before exporting, and the file is written with mode `0600`. The exported
database is a copy made with `VACUUM INTO`, scrubbed under `secure_delete` and compacted with `VACUUM` again, so nothing
the scrub removed survives in a free page.

The separate outbound tunnel opt-in in **Settings → Export & import** starts off. It explains that once connected,
imported ordinary SSH hosts can reach the configured services on the new machine.

Inspection and import treat bundles as untrusted. Cap the body at 64 MiB, manifest at 256 KiB and unpacked database at
128 MiB. Accept only those two regular files under bare names, no links. Open and if needed migrate the database in a
private `0700` temporary directory with SQLite defensive mode on and schema trust off. Always remove the directory after
loading, even on failure. Refuse with fixed sentences omitting stored values and decoder or SQLite diagnostics
(R-TD045). Strictly decode ordinary SSH host tunnel lists and apply `check_tunnels` (R-MV2BV). Reject the whole bundle
for any invalid list or non-NULL tunnel data (even an empty list) on another host kind. Validate everything before
changing live state. Cap total decoded pushed-collection size at 32 MiB, SSH host destination and remote path strings at
4 KiB each, and wrapper prefixes at 16 KiB total UTF-8 bytes and 256 words. Enforce non-grandfathered launch-template
invariants while keeping grandfathered stored shapes loadable.

enforced_by:
test:crates/farhelm-helm/src/config_routes_tests.rs::the_configuration_routes_need_the_desktop_apps_session,
test:crates/farhelm-helm/src/store/config_bundle.rs::invalid_ssh_host_tunnels_refuse_the_bundle_without_echoing_values,
test:crates/farhelm-helm/src/store/config_bundle.rs::refusals_never_echo_bundle_values,
test:crates/farhelm-helm/src/store/config_bundle.rs::a_bundle_that_would_push_too_much_to_the_app_is_refused,
test:crates/farhelm-helm/src/store/config_bundle.rs::bundle_values_are_held_to_the_live_size_limits,
test:crates/farhelm-helm/src/store/config_bundle.rs::templates_no_release_could_save_are_refused, review
