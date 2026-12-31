+++
kind = "area"
scope = "How the helm reaches hosts (IPC/SSH/Podman exec), registry and host identity, one owning helm and Take over, Tailscale verification, short names, host settings, SSH baseline and sign-in questions, connection state, accepted host-clutter/abuse gaps"
+++

# Reaching hosts

This part covers how the helm reaches each host and what a host entry is: the registry, host identity and the one owning
helm, Tailscale hosts, short names, the host settings dialog, connection state, the SSH client Farhelm relies on and the
sign-in questions it shows, and what a misbehaving host may and may not do. Setting a host up, updating and uninstalling
it are in part `hosts-provisioning`; which setups are supported is in part `hosts-supported-setup`; the rail and Hosts
panel's layout is in part `hosts-ui`; Tensorlake sandboxes add their own rules in part `tensorlake-hosts`.

## Summary

**Reaching hosts**

- R-N7N6P: The helm connects to each registered supervisor itself, through local IPC, the user's own SSH, or a Podman
  exec pipe (over SSH to the container host for a remote container).
- R-H6T42: The helm's machine must be able to reach every registered supervisor over the user's network fabric (for
  example Tailscale or an SSH tunnel).
- R-FN54D: There is no supervisor-to-supervisor connection or transitive aggregation; a container host's supervisor does
  not relay the container's protocol.
- R-QMF7T: The supervisor's protocol is transport-independent and does not know the provider or host kind it runs on.
- R-V1HRE: Supervisors listen on no network port except IPv4 loopback ports a helm claims for configured outbound
  tunnels on an environment host (from its recipe) or an ordinary SSH host, never on the local host. The ports belong to
  the claiming connection and close with it.
- R-2CT9W: The helm's own machine is a host without registration, reached locally (no SSH to self) and managed through
  discovery; the panel never touches the unit file that runs its supervisor.
- R-8E43S: The panel never installs a supervisor on the helm's own machine (and remote host Update never installs one
  there when none answers; the installed desktop app's local row keeps its app Update action under R-TSR6T); with no
  supervisor answering, the local row tells the user to quit Farhelm and open it again.
- R-V0EFW: When an ordinary SSH host asks for sign-in, the desktop app shows its question.

**The registry**

- R-ER0B2: The host registry belongs to the helm; an SSH entry carries its destination, an environment entry its
  provider binding and place.
- R-JHRV0: The helm sees exactly the hosts in its registry, session-owned hosts included, which take part in host
  management and aggregation with their rail icons hidden.
- R-SD8RV: A host's optional alias replaces its destination as the host's name everywhere; the destination still shows
  in host details, where a rule shows it on purpose, and in what SSH or Tailscale reports (list in detail). Aliases are
  unique among host display names, and the local host may have one.
- R-F3FBJ: The add host dialog takes an optional alias beside the destination, and the host is added with it.
- R-0JSSM: Adding a destination that is already a host entry (exactly as typed) is refused, naming that entry, before
  anything contacts it.
- R-ZXKT0: An SSH entry's destination can be corrected without touching the host's identity or sessions (not for
  Tensorlake sandboxes; a container host in use only to the same machine and account, R-S6JK2).
- R-NJ35R: Removing a host from the registry merely forgets it, leaving its supervisor and sessions untouched; removing
  an environment host destroys its resource instead, except a sandbox the user chooses to forget because no saved key
  can confirm its deletion (R-ZSN74), and containers dropped by forgetting their container host (R-S6JK2).
- R-5P8XB: The last-known sessions of a permanently gone host are disposed of by removing the host from the registry.
- R-JM5AR: Pins, group membership, seen stamps, mutes and notification marks belong to the session on its host entry;
  they survive edits to the entry, and re-adding a removed host starts them fresh (known gap in detail). Import replaces
  remote entries even for the same machines, so their session organization starts fresh too.

**Short names**

- R-0380F: A host's short name comes from that host alone: its alias exactly as stored, else `Local` for the local host,
  else the first label of its SSH hostname.
- R-SB75R: Short-name parsing of an SSH destination strips the scheme, user, brackets and some ports, and keeps IP
  addresses and dot-less names whole (rules in detail).
- R-G048R: Short names may coincide and are display only: never a key for finding a host, and deriving one never stores
  an alias or changes the helm's display name.
- R-Z97BQ: If the derived short name is empty, the UI shows the full display name, including for a host kind with no
  destination.

**Tailscale hosts**

- R-KAS2T: An SSH entry can opt into **Tailscale host** in Add host, Host settings → Connection, `--ensure-hosts` or the
  host registration API; an agent can ask for it with `farhelm agent host add --tailscale`.
- R-8NGCK: The helm resolves a Tailscale host's node through Tailscale on its own machine (including a macOS
  `Tailscale.app` install in `~/Applications` before `/Applications`, with no CLI wrapper on PATH); the destination is a
  short node name in the user's own tailnet (the one Tailscale assigned, failing closed if the local tailnet cannot be
  determined, and never a machine shared from another tailnet or a hostname a machine reports for itself; detail for
  networks without assigned names and refusal guidance), a full Tailscale DNS name, or a Tailscale IP, with an optional
  SSH login.
- R-FQ3VN: A Tailscale host's SSH host key is checked against the keys Tailscale advertises, without touching
  known-hosts files; a host Tailscale cannot verify gets an actionable error (known gap in detail).
- R-J6JCW: Changing the Tailscale setting reconnects the host, keeping its identity and sessions; it dismisses a sign-in
  opened only for an automatic update but not one a user's Update or Uninstall awaits.
- R-G12EN: A host that still owns Podman resources has its SSH route protected from edits, except an address change
  confirmed to reach the same machine and account (R-S6JK2).

**Host identity**

- R-VDHBP: A host's supervisor generates its identity at install time. The identity survives address changes. Wiping and
  reinstalling gives the host a new identity without the old sessions. A different identity at the same address can also
  mean the address now reaches another machine.
- R-NEN0F: If a destination presents a different identity than recorded, the helm says so and asks whether to adopt the
  new host or fix the destination (which only an ordinary SSH host has; other kinds in detail). On another protocol
  version it asks only once the versions match (see detail). It never silently merges. Wherever the user chooses
  **Adopt** or **Accept identity**, show the same confirmation of the displayed identity change, starting on Cancel.
  Explain that the old session listings disappear here, jobs may still run on the old machine and settings reset
  (R-NQMYN). For an ordinary SSH host only, explain how to cancel and correct the address. When a user-started Update
  finds a changed identity, Farhelm refreshes the connection so Hosts can offer Adopt without a Retry if the connection
  confirms the mismatch. It keeps sign-in waits and existing Adopt or Take over offers.
- R-JWFRY: Farhelm refuses any additional connection under an installation ID another entry holds and never resolves the
  conflict on its own. Explain the matching ID without assuming the machines are the same or only two entries can match.
  Name only a confirmed current holder. Hosts, the unavailable session card, setup and Update suggest only Retry when
  unconfirmed. When both entries are ordinary SSH entries, suggest correcting the address or removing whichever entry
  the user doesn’t want. Keep the local and disposable host limits in the detail. Uninstall, session and checkout cache
  refusals and container checks show the escaped ID (R-ZTSHZ) and point to Hosts in the main window. Plain file transfer
  and Checkout Trash errors, refused terminal and chat connections, late action notices and background environment job
  messages may leave the ID comparison to Hosts. Never advise uninstalling or deleting another entry or using another
  host for new containers. Uninstall keeps its Remove offer.
- R-NQMYN: The adoption question explains that all five host permissions reset to asking. On an ordinary SSH host it
  also explains that the host loses its credential choices and outbound tunnels. Adoption makes those changes and clears
  any persisted setup or Update warning. On an ordinary SSH host it sets the credential choices to None and clears the
  old installation's credential delivery state, delivery warnings and any failed-uninstall automatic-update pause.
- R-MXNY1: A host entry is one logical host: approvals, settings changes and confirmed operations follow the entry when
  its destination or identity changes, with no installation check (exceptions in detail).
- R-N4JZD: An agent's host edit or removal is refused if the destination changed while its approval card waited.
- R-T9NMW: A destination change that does not adopt a new identity keeps the host's settings, even on a host never
  contacted.
- R-505C2: The New session dialog's default host and recent setups stay tied to the install the user saw; they do not
  follow the entry to a new identity, except that New, once open, keeps its host entry (accepted, in detail). An unused
  SSH container host with no recorded Farhelm identity also loses its recent container setups, and its place as the last
  container host used, when a check finds another machine or account than the one recorded at its saved address.
- R-HG9BC: Setup, Update and Uninstall of a Tailscale host with an unchanged destination verify at confirmation that
  Tailscale still identifies the same peer, and use that peer for every step except the sessions connection that ends a
  Setup or Update, which is checked afterwards.

**One owning helm**

- R-JBJRM: Exactly one helm can own each supervisor and all of its sessions.
- R-231E4: A host with no owner records the first helm that connects to manage it, including after an upgrade from a
  version without ownership.
- R-D4WDY: A helm keeps its ownership identity across updates, restarts and reconnects.
- R-FS03P: The supervisor refuses a helm other than its owner and reports who owns it and when that helm last connected,
  also when it refuses the helm for its protocol version.
- R-T95MM: Take over always asks before moving the host and its sessions to this Farhelm and disconnecting the previous
  helm. Explain that this installation replaces the credentials the previous one delivered. Choosing None removes the
  corresponding copies, possibly the last ones. On this machine removal of both files is best effort (R-QXX9C).
- R-QPEP8: A listed host owned by another helm shows Take over in Hosts and refuses Setup, Update and uninstall until it
  is taken over. Exceptions, in detail: on another protocol version, where taking over is impossible, ownership alone
  doesn't block Setup and Update; and where nothing answers, Setup and Update are refused only while Hosts still shows
  Take over. When a user-started Setup or Update finds another owner, Farhelm refreshes the connection so Hosts can
  offer Take over without a Retry if the connection confirms it. It keeps sign-in waits and existing Adopt or Take over
  offers.
- R-D625E: An agent's request to add a host cannot take it over; when the supervisor reports an install identity, the
  refusal directs the user to Add host.
- R-X43PM: Adding a host owned by another helm whose supervisor reports no install identity is refused, for users and
  agents alike, explaining why takeover is unavailable.
- R-QEC6R: Ownership guards against connecting two helms by accident and is not a security boundary: local tools running
  as the same user still reach the supervisor socket (accepted).

**Host settings**

- R-G8CKR: Every host, the local one included, has a settings dialog holding its destination, alias, icon and color,
  checkout folder and five permissions, and on an ordinary SSH host its credentials and outbound tunnels (list in
  detail).
- R-FDMZZ: In the host settings dialog the header, footer, section sidebar and shown section's heading stay put at a
  height capped by the window while the section's body (and an overflowing sidebar) scrolls, or the whole card scrolls
  when the window is too short. Checkouts, Credentials and Tunnels mark unsaved changes and offer Discard and Save in
  the footer; Connection marks an unsaved field but saves it in place (detail).
- R-48RSY: Switching sections in host settings keeps unsaved drafts, saves in flight and their outcome lines, except
  that an idle open Connection field is cancelled when the user switches away; the footer stays visible and section
  buttons follow the platform's normal Tab rules.
- R-MQYRV: The host settings' Checkouts section sits between Appearance and Permissions, needs an explicit Save, checks
  only the path's shape, and affects only new checkouts.
- R-35CEX: Only ordinary SSH hosts offer Tunnels after Credentials. Saving replaces that host's outbound mappings,
  separate from recipe tunnels and desktop localhost links. Warn prominently that any process on the remote host,
  including other users' processes, can reach those services while connected (fields and status in detail). Keep the
  direction and field labels visible on filled rows. Add tunnel focuses the new Remote port. When Save finds an invalid
  field, name its row and field and bring it into view.
- R-2W26P: Hosts offer sixteen icons and seven identity colors, kept by the helm; the color tints the icon and
  optionally terminal frames, never a status or the host name.
- R-DF4WV: New Tensorlake and container hosts allow YOLO launches without asking; every other permission, and YOLO on
  other hosts, starts off until the user turns it on.

**Connection state and Hosts**

- R-8E8QE: Each host's connection state is always visible on its rail avatar, with its name and connection phase on
  hover and to screen readers.
- R-HJNNB: Reconnecting to a host uses bounded retries, then periodic low-frequency re-probing, so a host that comes
  back resurfaces by itself.
- R-FNM4N: For a failed host connection, Hosts identifies the failed step and whether SSH started for that step. An
  environment status result, a timeout without command evidence or the loss of a live connection says nothing about SSH.
  Within the running helm the last failure stays available separately from current progress through backoff and
  automatic or manual retries. It ends when the connection succeeds, except that the reason a live connection was lost
  stays until a session list refresh succeeds. It also ends when the host settles in another state (a new failure, a
  refusal, version skew, Suspended or Stopped), or the target or connection changes (an edit, an adoption, or a Suspend,
  Resume or removal hold).
- R-H3RQE: When a local command prevents a host connection, Hosts shows which step failed, whether SSH started for that
  step, the executable and arguments, the exit status when available and the command’s actual error text. Include
  unexpected text on standard output even on exit 0. Show unfamiliar errors too. Bound the excerpt, mark truncation and
  escape control characters. Copy gives the user the same diagnostic. Omit credential values Farhelm supplies. Do not
  append the process environment, dump Tailscale status or SSH configuration, or quote protocol data as an error. Show
  SSH’s actual error even after a sign-in question. Preserve the other protections for secrets. A user’s own script can
  print sensitive text in its errors. Farhelm does not try to infer every secret in arbitrary text. Keep the new command
  details out of agent replies and logs. The existing SSH log relay is unchanged.
- R-XTWEW: Farhelm ignores ordinary text a remote shell's startup files print, up to a fixed limit, during setup,
  updates, uninstall, container checks and session connections. When that text still breaks communication the error
  explains it and advises silencing startup output for commands run over SSH, except that setup, Update, uninstall and
  container commands that time out keep their ordinary timeout error. Farhelm never quotes its own marker or status
  lines as host output or calls a supported operating system unsupported because of a greeting. Hosts, setup, Update and
  uninstall of ordinary SSH hosts, and container host checks except reads of the user manager's environment also quote a
  short excerpt. When checking for a supervisor during Setup, Update or Uninstall on an ordinary SSH host, including
  Tailscale, report startup text before command start even on an otherwise unexplained SSH exit 255. Specific SSH
  failures take precedence. Other failures explain without quoting. Secret-bearing uploads keep their fixed error. Logs
  and agent replies never contain the excerpt (R-H3RQE). A login forced to run a fixed command cannot connect (accepted
  gap in detail).
- R-72Z0W: Hosts replaces the session content with the complete host management surface; each host row and its rail
  avatar share one actions menu.
- R-Q9DND: Leaving or hiding Hosts never stops a running host operation or hides its confirmation dialog.
- R-RKE1Q: Remove works while a registered SSH host's Setup, Update, Uninstall or address-change check waits for a
  sign-in answer; removing closes the question and ends the check.
- R-R1GH5: A discovery result or setup confirmation that arrives later still belongs to the host entry it started from.
- R-790N1: The final step of a successful Uninstall forgets the host under the same rules as Remove.

**The SSH client**

- R-8VFFN: Farhelm supports an OpenSSH client at least as new as the one Ubuntu 24.04 LTS or the previous major macOS
  version ships.
- R-S63TE: Farhelm uses two shared connections per SSH host, one for sessions and one for setup and updates, and reuses
  an existing shared connection, even one the user started by hand.
- R-VE1SC: Farhelm never uses a shared-connection socket path longer than the operating system allows; where a
  connection's socket cannot fit, as for the longest supported macOS usernames, that connection runs unshared, without
  interactive sign-in.
- R-GX5EV: Two host aliases reaching the same host, user and port through different `ProxyCommand` routes are
  unsupported and may share one connection; Farhelm does not look for this (accepted).

**SSH sign-in**

- R-REZPK: Sign-in for sessions or setup can ask for a verification code, password, key passphrase or unknown host key's
  confirmation through OpenSSH's askpass, and show a security-key notice or the link when Tailscale wants a browser
  check; Tensorlake never prompts.
- R-K0SBY: After a sign-in question is cancelled, expires after two minutes, or sign-in fails, the host waits for an
  explicit retry, even across a helm restart, while a failure before any question still retries automatically. Expiry
  ends the attempt and rejects late answers. If the answer field is open, clear the answer and keep the expired question
  visible and inert until explicitly dismissed. Typing there never reaches the terminal. While a host reads **Sign-in
  needed** and the running helm knows that its last sign-in was refused, cancelled or expired, Hosts, the attention list
  and the unavailable session card say so. They say it was refused only when SSH reported an authentication refusal
  after a password, passphrase or code was sent. A repeated question alone is no such proof, and an authentication
  refusal does not establish which answer was wrong. After any other ending, or in a wait restored after a helm restart,
  their own words say only that sign-in is needed or did not finish. SSH's error text still shows where R-H3RQE requires
  it. The outcome is kept in memory only and never contains an answer or SSH text.
- R-9AFPY: Farhelm sends answers to SSH without saving, logging or adding them to diagnostics. If SSH itself prints an
  answer in its error text, that text can appear in the local GUI and in what the user copies, but never in logs,
  persistent state or agent replies. Farhelm does not keep answers to search for them in command output.
- R-1DB87: A sign-in question can open beside a visible **Answer** or **Sign in** control in the attention row, Hosts or
  the unavailable session card; pressing one opens the pending question there.
- R-D1FSJ: The sign-in popover shows the purpose and the host's question with line breaks kept and control characters
  escaped. The answer is masked until **Show**. While the question is pending, **Send** or Enter answers and **Cancel**
  stops the attempt. After expiry the question accepts no answer and waits for dismissal (R-K0SBY). When SSH asks the
  same question again within one attempt, a notice above it says so and says that another server on the way may need the
  same answer or the previous one may not have been accepted. When the user retries a host's saved address after its
  last sessions sign-in was refused (R-K0SBY), a notice above the first question that takes an answer says that the last
  sign-in was not accepted. Later questions of the same attempt, and setup questions (including Add host and new-address
  checks), don't show that retry notice. For a saved address the purpose line explains that Farhelm signs in separately
  for sessions and for setup and updates. For a new-address check it names only the address (R-17698).
- R-CVWH9: A security-key notice gives the touch instruction and **Cancel**, and closes when SSH stops waiting for the
  touch.
- R-GN80N: A host's rail avatar carries an amber key while sign-in is waiting or needed.
- R-KX694: An open sign-in question can play a chime, controlled by **Settings → Notifications → SSH sign-in**, on by
  default.
- R-Q2R2Z: Add host shows the setup connection's sign-in question in the dialog below the destination; cancelling it
  stops the check and keeps the destination and alias.
- R-17698: Setup, Update and Uninstall can ask for the setup connection through the attention row; a container host's
  address change (R-S6JK2) asks there and under its Destination field, naming the new address; an expired setup
  connection can need another sign-in after confirming.
- R-1664T: A sign-in question opened by a manual action takes focus only while the user still waits on that action; an
  automatic Update's Setup question waits in the attention row.
- R-RRYM6: The sign-in popover opens on **Answer**, on a manual action needing the same connection, or on an answer that
  hands focus to it under the focus rules (handoff targets in detail).

**Misbehaving hosts**

- R-RZ399: A host that crowds or clutters the helm's and GUI's views is remedied by removing it; Farhelm need not defend
  against that (accepted).
- R-HHDYN: A host must still never compromise the helm, corrupt the helm's own state, or affect other hosts' security or
  data.
- R-NE2D6: A terminal made slow, or a viewer whose memory is exhausted, by hostile escape sequences through the bundled
  terminal library is accepted; the remedy is upgrading the library, never a Farhelm workaround.
- R-JY959: A supervisor can fill the helm's log with large unexpected messages; Farhelm need not limit that (accepted).

## Rules

### R-N7N6P: How the helm reaches each supervisor

Beyond R-AN2WP (which transport reaches which supervisor, all carrying one protocol): the helm holds a connection of its
own to every registered supervisor, which is why R-H6T42 asks the network to reach each of them.

enforced_by: review

### R-H6T42: The helm's machine reaches every supervisor

The helm connects directly to each supervisor; how the network carries that is the user's (R-9TEP1).

enforced_by: review

### R-FN54D: No relaying between supervisors

The helm reaches a container's own supervisor directly.

enforced_by: review

### R-QMF7T: A transport-independent protocol

Local IPC, SSH and Podman exec carry the same protocol, and nothing in it depends on which one, or on what kind of host
or provider the supervisor runs on.

enforced_by: review

### R-V1HRE: No network listeners but outbound tunnels

Only a full-authority helm connection can claim those ports. The supervisor accepts protocol connections only on its
Unix socket. It knows neither the environment provider nor the tunnel destinations.

enforced_by:
test:crates/farhelm-supervisor/src/service/tcp_relays.rs::dropping_claims_closes_pending_sockets_and_releases_listeners,
test:crates/farhelm/tests/e2e/tcp_relays.rs::supervisor_refuses_non_loopback_zero_port_and_missing_session,
test:crates/farhelm-helm/src/hosts.rs::only_ordinary_ssh_hosts_take_tunnels, review

### R-2CT9W: The helm's own machine

Its supervisor is the one the desktop app starts or reuses. The helm manages it through the same discovery-first flow as
remote hosts, minus SSH: a supervisor that answers is discovered and registered like any other.

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::a_running_local_supervisor_is_still_discovered, review

### R-8E43S: No install on the helm's own machine

The desktop app starts that machine's supervisor itself whenever it opens and none answers, so the panel never builds a
second installation beside the app's. Until a supervisor exists, the local host appears with that instruction, not as a
phantom unreachable host. The local row's unreachable state tells "no supervisor is running on this machine" apart from
a generic transport failure, and any detail the helm gives is shown as evidence, never as the instruction. Remote host
Update never installs a supervisor on the local machine; the installed desktop app's local row still offers Update for
the desktop app itself (R-TSR6T).

Why: that is the one case whose remedy is something the user does on the machine they are already sitting at.

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::an_absent_local_supervisor_is_answered_with_reopen_the_app,
test:crates/farhelm-helm/src/provisioning.rs::an_absent_local_supervisor_cannot_be_installed_through_update,
test:crates/farhelm-helm/src/manager.rs::the_local_row_with_no_supervisor_says_so,
test:crates/gui/farhelm-gui/src/hosts/identity/phase/tests.rs::the_local_remedy_stays_out_of_the_plain_evidence_line,
test:crates/gui/farhelm-gui/src/hosts/offers/tests.rs::the_local_host_without_a_supervisor_offers_no_install

### R-V0EFW: SSH sign-in questions are shown

The sign-in question is an interactive authentication prompt; R-REZPK and the rules after it say which and how.

enforced_by:
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::startup_opens_the_question_and_send_can_focus_the_next_one

### R-ER0B2: The registry belongs to the helm

enforced_by: review

### R-JHRV0: Exactly the registry's hosts

Session-owned hosts are the sandbox and container session hosts of parts `environments-sandbox-sessions` and
`environments-containers`.

enforced_by: test:crates/farhelm-helm/src/manager.rs::sync_registry_starts_and_stops_actors_to_match_the_registry,
test:crates/farhelm-helm/src/hosts.rs::session_owned_hosts_stay_listed_with_offline_manager_metadata, review

### R-SD8RV: Aliases

The host details view keeps the real destination visible. So do the failed command that Hosts shows and copies
(R-H3RQE), the rail avatar's hover (R-TNNA4), the expanded rail's rows (R-S9E1X), the header of a host's actions menu,
the plan shown before setup, Update or Uninstall, the host removal and refusal dialogs (R-E05H7), and the approval card
for an agent's host edit or removal (R-N4JZD).

Accepted gap: what SSH itself prints can name the address. That covers its sign-in questions and its error text, also on
the card over a session and in a refusal an agent gets. When a Tailscale name cannot be resolved unambiguously—because
it matches several machines, matches only a machine shared from another tailnet, cannot confirm which tailnet is local,
or matches no assigned name while local-tailnet machines report the old name—Farhelm's error names bounded candidates in
the same places, because the user has to pick or verify one. The limits on that text stay: it is bounded and escaped
(R-SGMFC, R-07RYQ), and text printed after a sign-in question never reaches an agent (R-9AFPY). Farhelm's
version-mismatch sentence and its sentences about the host a container runs on use the alias. Text from an earlier
attempt keeps the name the host had then, until the next attempt.

enforced_by:
test:crates/farhelm-helm/src/hosts.rs::setting_an_alias_renames_the_listing_without_touching_the_destination,
test:crates/farhelm-helm/src/hosts.rs::aliasing_onto_another_hosts_name_is_a_conflict,
test:crates/farhelm-helm/src/hosts.rs::the_local_host_accepts_an_alias,
test:crates/gui/farhelm-gui/src/hosts/identity/phase/tests.rs::the_destination_shows_only_behind_an_alias,
test:crates/farhelm-helm/src/access.rs::an_alias_names_the_place_but_does_not_change_its_route,
test:crates/farhelm-helm/src/manager.rs::a_skew_remedy_names_the_side_that_is_behind,
test:crates/farhelm-helm/src/manager.rs::nested_container_channel_refusal_names_the_place_host,
test:crates/farhelm-helm/src/ssh/tailscale.rs::candidates_remain_in_the_public_refusal,
test:crates/farhelm-helm/src/agent_requests.rs::a_refusal_about_an_aliased_host_keeps_its_address_and_sign_in_output_back

### R-F3FBJ: An alias when adding

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::a_setup_confirmation_registers_the_dialogs_alias,
test:crates/gui/farhelm-gui/src/hosts/add/tests.rs::a_blank_alias_is_sent_as_none_and_a_malformed_one_is_refused_before_contact

### R-0JSSM: Adding an existing destination is refused

An existing entry is set up again from its own row instead. Farhelm checks the exact destination before contact. R-JWFRY
separately covers a reported Farhelm ID another entry holds.

Why: it is almost certainly a mistake.

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::an_add_of_an_existing_destination_is_refused_before_ssh,
test:crates/gui/farhelm-gui/src/hosts/add/tests.rs::a_destination_already_added_is_refused_naming_it_without_a_probe

### R-ZXKT0: Correcting a destination

Exception: a Tensorlake sandbox Farhelm created cannot have its destination corrected (part `tensorlake-hosts`). While
containers, leftovers or recipe images refer to a container host, a new destination is accepted only once it is
confirmed to reach the recorded machine and account (R-S6JK2).

enforced_by: test:crates/farhelm-helm/src/store.rs::update_ssh_destination_preserves_everything_else,
test:crates/farhelm-helm/src/hosts.rs::retargeting_a_host_reconnects_it_to_the_new_destination,
test:crates/farhelm-helm/src/provisioning/tests/new_address.rs::a_new_address_of_the_same_machine_is_saved_after_its_question

### R-NJ35R: Removing forgets

The supervisor and its sessions reappear on re-registration. Environment hosts (Tensorlake sandboxes and containers) are
the exception: removing one destroys its resource, as parts `tensorlake-hosts` and `environments-containers` describe.
Forgetting a sandbox that no saved key can confirm removes its entry without proof that the sandbox is gone (R-ZSN74).
Forgetting a container host removes its containers' entries without destroying anything on the machine (R-S6JK2). Adding
the host again does not bring those sessions back; its containers can then only be deleted, from Settings → Containers.

enforced_by: test:crates/farhelm-helm/src/hosts.rs::removing_a_host_forgets_it_and_its_cached_sessions, review

### R-5P8XB: Disposing of a gone host's sessions

enforced_by: test:crates/farhelm-helm/src/hosts.rs::removing_a_host_forgets_it_and_its_cached_sessions

### R-JM5AR: Viewer state belongs to the host entry

The marks are notification read and cleared marks. They survive editing, retargeting or adopting the entry. Importing a
configuration replaces every ordinary SSH entry (R-YQD2C). Even if the same supervisor reports the same sessions again,
none of their viewer state carries over to the new entry.

Known gap: on upgrading to per-host-entry storage, viewer state the helm cannot attribute to one host starts fresh.

enforced_by: test:crates/farhelm-helm/src/store.rs::viewer_state_is_paired_and_follows_only_the_entry_lifetime, review

### R-0380F: Where a short name comes from

This holds whenever a surface uses a host's short name.

enforced_by: test:crates/farhelm-proto/src/host_name.rs::explicit_alias_is_preserved,
test:crates/gui/farhelm-gui/src/hosts/identity/tests.rs::only_the_local_hosts_own_name_reads_local

### R-SB75R: Parsing the first label

For the first-label case, parsing removes `ssh://`, a user prefix through the last `@`, brackets, and a port only in an
SSH URI or after a bracketed address. In SSH URIs the port can be a service name or empty, and a trailing slash is
removed. All-digit-and-dot destinations stay whole, including abbreviated IPv4 spellings. IPv6 addresses stay whole,
including any scope suffix. A dot-less name stays as it is. A leading dot keeps the whole remainder.

enforced_by: test:crates/farhelm-proto/src/host_name.rs::hostnames_use_the_first_label_after_destination_syntax,
test:crates/farhelm-proto/src/host_name.rs::addresses_remain_whole

### R-G048R: Short names are display only

enforced_by: review

### R-Z97BQ: An empty short name

enforced_by: test:crates/gui/farhelm-gui/src/session_list/tests.rs::a_host_without_a_short_name_shows_its_registry_name

### R-KAS2T: Opting into Tailscale

The configuration and API spelling is `tailscale: true`; the agent command is in part `agent-cli-launch`.

enforced_by: review

### R-8NGCK: Resolving a Tailscale node

After desktop startup (R-0Q0JE), the helm can use a GUI-only `Tailscale.app` on macOS without a terminal environment, a
`tailscale` binary or wrapper on PATH, or a login-shell lookup of its own. It checks `~/Applications` before
`/Applications`, matching Apple's user-before-local domain order.

A short node name is the first label of the DNS name Tailscale assigned to a node confirmed to belong to the user's own
tailnet, matched without regard to case. A machine shared from another tailnet never matches a short node name and must
be entered by its full Tailscale DNS name or Tailscale IP; when a short name matches only a shared machine, the refusal
explains that requirement and names the full Tailscale DNS name (or Tailscale IP, when unnamed) to enter where
available, with no opt-in or confirmation prompt. If Tailscale assigns DNS names to any node but the helm cannot
determine the local tailnet from Tailscale's status, short node names fail closed and require a full Tailscale DNS name
or Tailscale IP (showing bounded matching assigned full names where available to verify). A machine chooses the hostname
it reports, so that name neither matches nor makes a node name ambiguous, also for a node Tailscale lists without a DNS
name, which is reached by its Tailscale IP. Only when the control server lists no DNS name for any node does the
reported hostname serve as the node name, still excluding machines shared from another tailnet (which require their
Tailscale IP). A node name that fits more than one eligible node is refused.

When no node matches a Tailscale destination, the refusal explains where to find Tailscale's assigned name or IP and,
for an unmatched short name or qualified name in the user's own tailnet, surfaces bounded, escaped candidate addresses
of non-shared local-tailnet (and nameless non-shared) machines reporting the old hostname for the user to verify before
editing the address, without ever connecting automatically (if both a shared machine's assigned short name and a
local-tailnet machine's reported hostname match, the refusal names both).

enforced_by: test:crates/farhelm-helm/src/ssh/tailscale.rs::finds_peers_by_ip_and_name,
test:crates/farhelm-helm/src/ssh/tailscale.rs::short_names_use_the_first_available_local_suffix,
test:crates/farhelm-helm/src/ssh/tailscale.rs::outside_machines_require_an_explicit_address,
test:crates/farhelm-helm/src/ssh/tailscale.rs::an_unknown_tailnet_refuses_every_short_name,
test:crates/farhelm-helm/src/ssh/tailscale.rs::reported_names_only_suggest_local_addresses,
test:crates/farhelm-helm/src/ssh/tailscale.rs::a_shared_name_does_not_hide_a_local_hint,
test:crates/farhelm-helm/src/ssh/tailscale.rs::candidates_are_escaped_and_marked_when_cut,
test:crates/farhelm-helm/src/ssh/tailscale.rs::status_failure_limits_candidates_in_both_diagnostics,
test:crates/farhelm-helm/src/ssh/tailscale.rs::requires_one_node_with_a_key,
test:crates/farhelm-helm/src/ssh/tailscale.rs::a_self_reported_name_never_competes_with_an_assigned_one,
test:crates/farhelm-helm/src/ssh/tailscale.rs::a_reported_name_works_where_no_node_has_an_assigned_one,
test:crates/farhelm-helm/src/ssh/tailscale.rs::discovers_executable_cli,
test:crates/farhelm-helm/src/ssh/tailscale.rs::macos_app_fallbacks_try_the_users_applications_first,
test:crates/farhelm-helm/src/ssh/tailscale.rs::status_request_runs_the_app_executable_in_cli_mode,
test:crates/farhelm-helm/src/ssh/tailscale.rs::userspace_proxy_runs_the_cli_in_cli_mode_from_every_login_shell, review

### R-FQ3VN: Verifying a Tailscale host

The peer must advertise the host key its SSH server presents. The user's SSH credentials and interactive sign-in still
apply.

Known gap: a peer running only an ordinary SSH server may advertise no key, so it cannot be verified this way.

enforced_by: test:crates/farhelm-helm/src/ssh/tailscale.rs::requires_one_node_with_a_key, review

### R-J6JCW: Changing the Tailscale setting

The change answers busy if a question that an Update or Uninstall the user started is waiting on still holds the
connection after a few seconds.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tests/automatic_sign_in.rs::tailscale_route_edit_retires_automatic_only_checks_and_preserves_manual_questions,
test:crates/farhelm-helm/src/hosts.rs::tailscale_toggle_releases_the_old_route_before_writing

### R-G12EN: Podman resources protect the route

The resources are containers, images and helpers. The Tailscale setting stays protected.

enforced_by: review

### R-VDHBP: Identity is the supervisor's

Wiping the old installation loses its sessions. If the address now reaches another machine, jobs can still be running on
the old one.

enforced_by:
test:crates/farhelm-supervisor/src/service/connection.rs::supervisor_hello_carries_a_real_stable_host_identity, review

### R-NEN0F: A changed identity is asked about

Examples: a wiped and reinstalled host, a recycled address. Only an ordinary SSH host has a destination to fix, so the
advice under a host's row in Hosts and on the unavailable-session card words the choice by kind of host: for a sandbox
or container, to adopt the new host or delete it, and for the computer Farhelm runs on, only whether to adopt.

Accepting the displayed identity removes this entry's listings for the old installation, including any open session,
without stopping jobs on the old machine. The entry's viewer state survives (R-JM5AR). If an SSH address reaches the
wrong machine, the user can cancel and correct the destination in Host settings (R-ZXKT0) without losing those listings
or resetting the host's settings (R-T9NMW).

On another protocol version, a different reported identity only keeps automatic updates away (R-39HEM). The helm doesn't
ask yet, and the user's own Update goes ahead without an identity check (R-DMXPN, R-0AYHN). It asks at the first contact
on the same protocol version, before anything connects.

When a user-started Update's own check finds that the host's identity changed, Farhelm refreshes the host connection at
once, so Hosts can offer **Adopt** without waiting for a Retry when the connection confirms the mismatch. A duplicate
takes precedence (R-K156Q). The refresh leaves a sign-in wait alone (R-MX1T3). If Hosts already shows **Adopt** or
**Take over**, that offer stays and nothing is refreshed. Automatic updates don't refresh it, and Adopt still confirms
the new identity through the host connection (R-B3258, R-3XSY1).

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::update_planning_names_the_recorded_identity_as_the_hosts,
test:crates/farhelm-helm/src/provisioning.rs::confirmed_update_rechecks_identity_before_mutation,
test:crates/gui/farhelm-gui/src/hosts/remedies/tests.rs::adoption_explains_the_loss_and_starts_on_cancel,
test:crates/gui/farhelm-gui/src/hosts/identity/phase/tests.rs::identity_advice_names_only_what_the_kind_of_host_has,
test:crates/farhelm-helm/src/manager.rs::an_identity_mismatch_freezes_the_host_and_writes_nothing,
test:crates/farhelm-helm/src/manager.rs::adopting_a_mismatched_identity_purges_the_old_cache_and_reconnects,
test:crates/farhelm-helm/src/manager.rs::a_skewed_host_keeps_who_manages_it,
test:crates/farhelm-helm/src/provisioning/automatic.rs::eligibility_uses_age_and_protocol_without_downgrading

### R-JWFRY: Only one entry can connect per Farhelm ID

A refusal can outlive the other entry’s claim. It may have been removed or adopted a different ID. Check which other
entry currently has the reported ID on record before naming it or suggesting a fix. The following advice applies in
Hosts (including its connection progress), the unavailable session card, setup and Update. If the holder cannot be
confirmed there, suggest only Retry. A missing match alone doesn’t establish that an entry was removed.

When both the refused entry and the confirmed holder are ordinary SSH entries, suggest correcting the wrong address or
removing whichever entry the user doesn’t want. If only the refused entry is an SSH entry, suggest changing its address
or removing it. For a refused local or disposable entry, suggest removing the other entry only if it is an ordinary SSH
entry. A refused sandbox or container may also offer its own Delete. Never suggest deleting the other sandbox or
container or removing the local entry. Where no fix applies, name the confirmed holder without advice. Retry applies to
the refused entry if kept. Container host restrictions still apply (R-S6JK2).

Uninstall, failed session operations, clearing a managed checkout cache and duplicate-ID checks in Settings →
Containers, Settings → Recipes and the New container launcher direct the user to the Hosts panel in the main window for
remedies. Check the host store or the host list already read for this operation. Say “another entry” if the current
holder can’t be confirmed. Show the reported Farhelm ID with spaces visible (R-ZTSHZ). Carry raw values separately to
the GUI and render them in a HostSentence so the ID matches Hosts and the agent CLI, with each escape applied once.
Plain HTTP file transfer errors, Checkout Trash errors, refused terminal and chat connections, notices about late
session actions (R-W9SPS) and free-form background environment job messages may instead explain the conflict and direct
users to Hosts without quoting the ID or holder. Never advise uninstalling or deleting another entry or using another
host for new containers. Keep Uninstall’s Remove offer and the order of refusals in R-S6JK2 and R-RZVT2.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/identity/phase/tests.rs::identity_advice_names_only_what_the_kind_of_host_has,
test:crates/gui/farhelm-gui/src/hosts/identity/phase/tests.rs::a_removed_duplicate_needs_only_retry_in_hosts_and_progress,
test:crates/gui/farhelm-gui/src/hosts/identity/phase/tests.rs::a_duplicate_never_advises_removing_a_host_that_is_not_just_forgotten,
test:crates/gui/farhelm-gui/src/hosts/tests.rs::duplicate_details_follow_the_current_host_list,
test:crates/gui/farhelm-gui/src/hosts/progress/card/tests.rs::duplicate_guidance_follows_the_current_host_list,
test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::duplicate_remedy_follows_the_current_host_list,
test:crates/farhelm-helm/src/provisioning.rs::setup_discovery_explains_a_duplicate_on_an_existing_entry,
test:crates/farhelm-helm/src/provisioning.rs::update_probe_explains_a_duplicate_before_the_connection_sees_it,
test:crates/farhelm-helm/src/provisioning/service.rs::unreadable_duplicate_holder_only_advises_retry,
test:crates/farhelm-helm/src/provisioning.rs::a_shared_identity_never_advises_removing_a_host_that_is_not_just_forgotten,
test:crates/farhelm-helm/src/provisioning.rs::update_refuses_identity_freeze_states,
test:crates/farhelm-helm/src/provisioning.rs::a_refused_supervisor_fails_the_update_with_the_refusal,
test:crates/farhelm-helm/src/manager.rs::a_second_entry_reaching_a_known_identity_is_a_duplicate,
test:crates/farhelm-helm/src/hosts.rs::a_second_entry_for_one_install_is_marked_duplicate_and_serves_nothing,
test:crates/gui/farhelm-gui/src/host_text.rs::duplicate_refusals_spell_the_id_once_and_isolate_each_value,
test:crates/gui/farhelm-gui/src/hosts/uninstall/tests.rs::a_duplicate_id_matches_hosts_in_the_dialog_copy_and_row,
test:crates/gui/farhelm-gui/src/hosts/tests.rs::duplicate_uninstall_progress_copies_the_reported_id,
test:crates/gui/farhelm-gui/src/session_list/bulk_environment_tests.rs::duplicate_after_preflight_belongs_only_to_the_refused_stop,
test:crates/gui/farhelm-gui/src/settings/checkouts.rs::clear_cache_keeps_a_duplicate_id_and_isolates_both_names,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::a_container_check_distinguishes_a_space_from_a_literal_escape,
test:crates/gui/farhelm-gui/src/settings/recipe_place_tests.rs::a_duplicate_id_explains_the_place_and_its_disabled_rebuild,
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::duplicate_checks_use_the_raw_id_in_the_note_and_refusal,
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::a_duplicate_on_container_admission_reaches_the_open_launcher,
test:crates/farhelm-helm/src/hosts.rs::container_checks_follow_the_current_farhelm_id_holder,
test:crates/farhelm-helm/src/sessions_tests.rs::duplicate_session_refusal_names_only_the_current_holder,
test:crates/farhelm-helm/src/checkout_config.rs::cache_clear_keeps_a_duplicate_conflict_when_the_registry_is_unreadable,
test:crates/farhelm-helm/src/manager.rs::a_frozen_duplicate_never_dials_again_on_its_own

### R-NQMYN: A new identity is asked about again

The adoption question (R-NEN0F) describes the resets by kind of host. The five permissions are those in Host settings
(R-G8CKR). The credential choices are the GitHub token and per-agent API endpoint choices an ordinary SSH host holds
under the environments-credentials part. Resetting them leaves the named credentials in the catalog. Farhelm forgets
what it recorded as delivered to the old installation and any delivery warning about it. This clears no files on a
machine Farhelm cannot reach (R-S8F1D). These resets still apply under R-MXNY1.

Adoption also clears any persisted setup or Update warning in the same transaction (R-3Y1Y9), and any automatic-update
pause left by a failed uninstall of the replaced installation (R-39HEM).

Why: each permission is a judgment about the install the user knew, and a new identity, whether a reinstall or a
different machine, is one they have not judged. The credential choices said which tokens to hand that install, and the
new one has not been judged worthy of them. The same goes for the services the user let that install reach through
outbound tunnels.

enforced_by: test:crates/farhelm-helm/src/store.rs::adoption_resets_the_host_to_asking_before_yolo_launches,
test:crates/farhelm-helm/src/provisioning.rs::adopt_ends_only_the_failed_uninstall_pause,
test:crates/farhelm-helm/src/store.rs::provisioning_warnings_survive_reopen_and_clear_on_adoption,
test:crates/gui/farhelm-gui/src/hosts/remedies/tests.rs::adoption_explains_the_loss_and_starts_on_cancel,
test:crates/gui/farhelm-gui/src/hosts/menu/tests.rs::adopts_help_says_what_adopting_resets_on_this_kind_of_host,
test:crates/farhelm-helm/src/store.rs::adoption_resets_the_host_to_asking_before_farhelm_commands,
test:crates/farhelm-helm/src/store.rs::browser_permissions_are_identity_bound_and_reset_on_adoption,
test:crates/farhelm-helm/src/store.rs::adoption_clears_host_credential_choices_and_delivery_records,
test:crates/farhelm-helm/src/store.rs::host_tunnels_are_bound_to_the_recorded_identity,
test:crates/farhelm/tests/e2e/tcp_relays.rs::ssh_host_tunnels_follow_identity_and_the_live_connection,
test:crates/farhelm-helm/src/hosts.rs::adopting_a_new_identity_resets_the_hosts_credential_choices, review

### R-MXNY1: One logical host

Correcting an entry's destination, or adopting a new identity for it, changes the machine or installation behind the
entry, not which host it is to the user; a user who wants a different host replaces the entry instead. An operation
still in flight when the destination changes or a new identity is adopted (an approved stop, restart, rename, create or
clone, an "Always allow" answer, a change to the setting for running `farhelm` commands without asking, a confirmed
uninstall) may be carried out against the entry's new machine, and Farhelm adds no check of the installation identity to
prevent that.

Exceptions: agent host edits and removals (R-N4JZD), a Tailscale host's setup, Update and Uninstall (R-HG9BC), and an
ordinary SSH host's credential choices and outbound tunnels. Saving either checks the identity the user saw, and
adopting a new identity resets both (R-NQMYN). Forgetting a container host checks the recorded machine and account again
at confirmation (R-S6JK2). Turning lingering on for a container host (**Keep sessions running**) checks that the host
still reaches the machine and account whose warning was shown (R-8A4M7).

enforced_by: review

### R-N4JZD: Agent host edits pin the destination

The agent host requests are in part `agent-cli-launch`.

Why: their approval cards show the destination explicitly, so the user approved that destination.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::a_host_remove_racing_a_gui_retarget_is_refused

### R-T9NMW: A destination change keeps settings

enforced_by: review

### R-505C2: The New dialog stays with the install

Beyond R-5QZ93 (recent setups are kept per target install): the New session dialog's default host is tied to the install
the user saw too, and, unlike approvals and settings, neither follows the entry to a new identity.

An SSH container host with no recorded Farhelm identity has its recorded machine and account to go by instead. When a
check finds a different Linux machine or user account at its saved address, while no containers, recipe images or
helpers remain there, Farhelm clears its recent container setups and forgets it as the last container host used.
Changing the address or the Tailscale setting in Farhelm clears neither (R-T9NMW). R-43XN2 lists the accepted gaps.

Accepted: the default host is chosen when New opens. After that, and also when a refused launch is pressed again, New
keeps its host entry. If the entry has a new identity by then, Launch goes to the new machine, unless R-EJQPF refuses
the folder. New's own folder, while untouched, is first decided again for that machine (R-EJQPF).

enforced_by: test:crates/farhelm-helm/src/store.rs::adoption_parks_container_templates_and_forgets_container_setups,
test:crates/farhelm-helm/src/store.rs::moved_container_claims_disable_choices_at_full_sync,
test:crates/farhelm-helm/src/store.rs::container_choices_survive_protected_claims_and_route_edits, review

### R-HG9BC: Confirmed work on a Tailscale host checks its peer

The run keeps that peer's address, advertised SSH keys and connection policy for its checks, installation and removals.
An automatic Update makes the same check when its run starts. If any of these changed since the plan was made, the run
stops before it changes anything on the machine, and a new plan is needed; a host being added stays in the list. Setup
and Update end by waiting for the host's sessions connection, which finds the peer for itself. If that connection does
not match them, the run fails and says so. Accepted gap: the entry then stays connected to the machine it reached, and a
host set up for the first time has recorded that machine's identity. This narrows R-MXNY1.

Why: the same name can come to resolve to another machine.

enforced_by:
test:crates/farhelm-helm/src/provisioning.rs::tailscale_uninstall_pins_the_confirmed_peer_or_refuses_peer_drift,
test:crates/farhelm-helm/src/provisioning.rs::tailscale_setup_and_update_stay_on_the_checked_peer,
test:crates/farhelm-helm/src/provisioning.rs::a_tailscale_setup_that_finds_farhelm_running_checks_the_sessions_peer,
test:crates/farhelm-helm/src/provisioning.rs::a_new_host_whose_tailscale_peer_changed_stays_listed,
test:crates/farhelm-helm/src/provisioning.rs::uploads_reach_the_pinned_tailscale_peer

### R-JBJRM: One owning helm

enforced_by: test:crates/farhelm-supervisor/src/service/connection.rs::helm_owner_admission_probe_and_takeover

### R-231E4: The first helm becomes the owner

enforced_by: test:crates/farhelm-supervisor/src/service/connection.rs::helm_owner_admission_probe_and_takeover, review

### R-D4WDY: A helm's identity is stable

enforced_by: review

### R-FS03P: Refusing another helm

When it refuses for the protocol version, it reports the owner only if the helm identified itself in a form this version
can read. Supervisors from before this was added report no owner then.

enforced_by:
test:crates/farhelm-supervisor/src/service/connection.rs::supervisor_hello_reports_the_owners_identity_to_a_claimless_reader,
test:crates/farhelm-supervisor/src/service/connection.rs::helm_owner_admission_probe_and_takeover,
test:crates/farhelm-supervisor/src/service/connection.rs::a_helm_on_another_protocol_is_told_the_owner_and_changes_nothing

### R-T95MM: Take over

A new Farhelm can recover a host after the old registry is lost by adding the host again and confirming Take over.

Add host and the host menu ask the same question. Explain what this installation's choices replace or remove on the host
for Claude and Codex API endpoints and the GitHub token, without showing secrets. A newly added SSH host starts with
nothing selected, so Farhelm tries to remove both files. Taking over this machine's local host also calls for both
removals (R-QXX9C).

enforced_by: test:crates/farhelm-supervisor/src/service/connection.rs::helm_owner_admission_probe_and_takeover,
test:crates/farhelm-helm/src/provisioning.rs::takeover_discovery_waits_for_one_user_confirmation,
test:crates/gui/farhelm-gui/src/hosts/add/tests.rs::a_discovered_owner_requires_takeover_confirmation,
test:crates/gui/farhelm-gui/src/hosts/remedies/tests.rs::a_frozen_row_sends_the_owner_the_user_saw

### R-QPEP8: A host owned elsewhere

On another protocol version there is no way to take over, so ownership alone doesn't block the user's Setup and Update,
Update all included. After the update, the host can be taken over. A host with a newer Farhelm still gets no Update
(R-V0PFN); there, this Farhelm has to be updated first. When this helm knows that another one manages the host, Hosts
says so, and so does the Update button's hover where Update is offered, and automatic updates skip the host (R-39HEM).

For automatic updates, this helm remembers the other owner on the host entry, also across restarts, until it connects to
the host itself, or the user changes the entry's connection settings or adopts another identity.

When a user-started Update's or Setup's own check of a listed host finds that another Farhelm owns it, Farhelm refreshes
the host connection at once, so Hosts can offer **Take over** without waiting for a Retry when the connection confirms
the owner and installation. A changed identity needs **Adopt** first (R-NEN0F). The refresh leaves a sign-in wait alone
(R-MX1T3). If Hosts already shows **Adopt** or **Take over**, that offer stays and nothing is refreshed. Automatic
updates don't refresh it.

When nothing answers on the host, Setup and Update are refused only while Hosts still shows Take over from an earlier
answer. Otherwise they go ahead, even if the entry remembers another owner, for example after a restart or when that
owner was last seen on another protocol version, because Take over needs the host to answer (accepted gap, see also
R-V0PFN).

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::an_owned_elsewhere_host_refuses_setup_update_and_uninstall,
test:crates/farhelm-helm/src/provisioning.rs::setup_and_update_refresh_once_on_finding_another_owner,
test:crates/farhelm-helm/src/provisioning.rs::a_user_can_update_a_skewed_host_that_another_farhelm_manages,
test:crates/farhelm-helm/src/manager.rs::a_skewed_host_keeps_who_manages_it,
test:crates/farhelm-helm/src/manager.rs::a_skew_remedy_names_the_side_that_is_behind,
test:crates/gui/farhelm-gui/src/hosts/update/tests.rs::the_hover_names_both_builds_the_urgency_and_the_action

### R-D625E: Agents cannot take over

enforced_by: review

### R-X43PM: No install identity, no takeover

When Add discovers a supervisor owned by another helm that reports no install identity, the add is refused for users and
agents alike, explaining why takeover is unavailable. Unowned or protocol-skewed hosts without a reported install
identity still register under R-DMXPN and R-FG2Z5.

enforced_by:
test:crates/farhelm-helm/src/provisioning.rs::a_new_owned_host_without_install_identity_explains_the_refusal

### R-QEC6R: Ownership is not a security boundary

Accepted: local tools running as the same user keep access to the supervisor socket, because the local security boundary
is the Unix account (R-0T985).

enforced_by: review

### R-G8CKR: The host settings dialog

The dialog holds: the destination (SSH hosts); the alias; a chosen icon and color; the checkout folder; whether the host
starts YOLO sessions without asking; whether its sessions manage sessions on this same host without asking; whether it
runs `farhelm` commands from its sessions without asking; separate permissions to open public links and local-network
links without asking (what each allows is in the agent command-line and link parts); and, on an ordinary SSH host only,
a **Credentials** section after Permissions choosing the host's GitHub token and Claude Code and Codex credentials (what
it offers and delivers is in the environment credentials part), followed by **Tunnels** (R-35CEX).

enforced_by: test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::each_permission_saves_its_own_route_and_field,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::credentials_follow_permissions_on_an_ssh_host_only, review

### R-FDMZZ: The settings dialog's fixed frame and section sidebar

Sections are chosen from a sidebar on the left, in R-G8CKR's order, and one is shown at a time. The header and footer
include the close controls and a note saying which settings need an explicit Save (the checkout folder and, on an
ordinary SSH host, credentials and tunnels). Other changes save as they are made. Each of those explicit-Save sections
has a dot in the sidebar while it has unsaved changes. Connection has the same dot while an open Destination or Alias
field holds unsaved typing or its save is out; those fields have their own Save, not the footer's. When shown, an edited
section replaces the footer note with its name and its own Discard and Save. The sidebar scrolls on its own when it
overflows, and a window too short for the frame scrolls the whole card (R-GN61V).

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::the_sidebar_lists_the_sections_in_order_and_shows_one_page_at_a_time,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::switching_pages_keeps_drafts_and_marks_unsaved_pages, review

### R-48RSY: Switching host settings sections

The checkout folder field and the Credentials and Tunnels sections live as long as the dialog, so returning to a section
shows its drafts, a save still out and its outcome or refusal lines as they were. Switching away from Connection while a
Destination or Alias field is open with no save out cancels that field, so Escape on another section never cancels a
field nobody can see; a field whose save is out stays open until the save settles, and if the save is refused it stays
open with what was typed and the refusal until the user corrects it on Connection. A Destination field waiting for its
sign-in question (R-17698) stays open too. When the dialog itself changes the section, to show why a switch or icon
choice was refused after a close (R-VJ0D4), an open Destination or Alias field stays open with its text. The section
buttons follow the platform's normal Tab rules, and the footer stays visible on every section.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::switching_pages_keeps_drafts_and_marks_unsaved_pages,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::switching_away_cancels_an_idle_connection_field,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::a_refused_field_survives_switches_between_other_pages,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::a_refused_switch_keeps_the_typing_in_an_open_destination,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::tab_walks_down_the_body_while_a_destination_save_is_held,
test:crates/gui/farhelm-gui/src/hosts/settings/tests/new_address.rs::switching_sections_keeps_the_question_and_the_save,
review

### R-MQYRV: The Checkouts section

This holds for every host kind. An empty folder uses the default from Settings → Checkouts, shown as a placeholder;
**Use default** clears a saved override. Saving checks the path's shape without contacting the host. Existing checkouts
stay where they are. Like Credentials and Tunnels on an ordinary SSH host, the folder needs an explicit Save (R-FDMZZ).

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::the_checkouts_section_sits_between_appearance_and_permissions_on_every_host,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::the_host_folder_saves_under_the_hosts_key_and_use_default_clears_it,
review

### R-35CEX: An ordinary SSH host's Tunnels section

**Add tunnel** adds a row mapping **Remote port** on the SSH host's `127.0.0.1` to **Host** and **Port** as reached from
the helm's machine. Explain the direction and show a prominent warning (R-R6TZG). Anything running on the SSH host,
including another local account on a shared machine, can connect to those ports while the host is connected. Loopback
limits where a connection can come from, without limiting it to Farhelm sessions.

The section distinguishes these mappings from desktop localhost links (R-Z0J91). On a Podman container host they apply
to the SSH host alone. Each container still gets its own recipe's tunnels.

Save replaces the whole list, including an empty list to remove all mappings. A changed list reconnects a connected host
immediately (R-D2FPQ). Host details show the live status and mappings, with the reason on failure. A successful save
alone does not mean the listeners are up.

enforced_by: test:crates/gui/farhelm-gui/src/hosts/offers/tests.rs::each_kind_decides_its_own_offers,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::tunnel_add_and_save_focus_the_field_in_the_current_draft,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::saving_tunnels_holds_close_and_waits_for_a_launch,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::tunnels_follow_pushes_until_edited_and_freeze_on_identity_change,
review

### R-2W26P: Host icons and colors

A remote host offers sixteen icons, with the cloud as the default, and the default foreground or one of seven identity
colors: lavender, orchid, teal, steel, sand, copper and red. The local host starts with the laptop in red but offers the
same choices. The choice is shared with every client. The terminal frames are tinted when **Color terminal frames by
host** is on. Red identifies a host and says nothing about its state.

enforced_by: test:crates/gui/farhelm-gui/src/hosts/identity/tests.rs::each_host_color_tints_with_its_palette_entry,
test:crates/gui/farhelm-gui/src/hosts/settings/tests.rs::an_appearance_choice_saves_icon_and_color_together,
test:crates/farhelm-helm/src/hosts.rs::appearance_route_validates_stores_and_announces_only_changes, review

### R-DF4WV: Permission defaults

New Tensorlake and container hosts start with **Start YOLO sessions without asking** on; other hosts ask first. Every
host asks before carrying out an acting `farhelm` command from one of its sessions. **Manage sessions on this host
without asking** and both link permissions start off on every host, Tensorlake sandboxes included, until the user
explicitly turns them on, including hosts that existed before the settings did.

enforced_by: test:crates/farhelm-helm/src/store.rs::hosts_start_asking_and_yolo_without_asking_is_set_per_host,
test:crates/farhelm-helm/src/store.rs::hosts_start_asking_and_commands_without_asking_is_set_per_host,
test:crates/farhelm-helm/src/store.rs::own_sessions_without_asking_is_independent_and_default_off,
test:crates/farhelm-helm/src/store.rs::browser_permissions_are_independent_and_default_off, review

### R-8E8QE: Connection state on the rail

R-CF9KE in the hosts-ui part states the same promise; a change to one is a change to both.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::each_avatar_draws_its_dot_and_names_its_phase,
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::an_avatars_hover_help_is_its_name, review

### R-HJNNB: Bounded retries, then re-probing

For example, a host that comes back overnight reappears without user action.

enforced_by: test:crates/farhelm-helm/src/manager.rs::active_retries_follow_the_ladder_then_settle_into_reprobing,
test:crates/farhelm-helm/src/manager.rs::a_returning_host_reconnects_on_the_reprobe_cadence

### R-FNM4N: The last failure during retries

SSH can run during sign-in before the helm opens the supervisor connection. Starting SSH alone establishes neither login
nor contact with a supervisor.

A settled state other than a new failure carries its own diagnosis and remedy, so it replaces the retained failure
rather than standing beside it.

A live connection is lost when the host stops answering its session list (R-F15QJ) or the connection closes while the
entry's settings and holds are unchanged. Its reason also shows while Farhelm reconnects. A disconnect for an edit, an
adoption, a hold or a Retry is not a loss and leaves no reason. A session list refresh that fails after reconnecting
keeps the reason.

A badly loaded host can reconnect within seconds and be lost again, so ending the reason on reconnecting would hide it
every time.

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_lost_connection_keeps_its_reason_until_a_refresh_succeeds,
test:crates/farhelm-helm/src/manager.rs::a_closed_connection_racing_a_nudge_does_not_report_a_loss, review

### R-H3RQE: Command errors in Hosts and Copy

When a local command prevents a host connection, Hosts shows which step failed, whether SSH started for that step, the
executable and arguments, the exit status when available and the command’s actual error text. Include unexpected text on
standard output even on exit 0. Show unfamiliar errors too. Bound the excerpt, mark truncation and escape control
characters. Copy gives the user the same diagnostic.

Omit credential values Farhelm supplies. Do not append the process environment, dump Tailscale status or SSH
configuration, or quote protocol data as an error. Show SSH’s actual error even after a sign-in question. Preserve the
other protections for secrets. A user’s own script can print sensitive text in its errors. Farhelm does not try to infer
every secret in arbitrary text. Keep the new command details out of agent replies and logs. The existing SSH log relay
is unchanged.

enforced_by: test:crates/farhelm-helm/src/transport.rs::ssh_configuration_errors_stay_out_of_agent_refusals, review

### R-XTWEW: Remote shell startup output

A specific connection or login failure and a container host's SSH session limit take precedence. During an ordinary SSH
or Tailscale provisioning probe, exit 255 alone after early text does not establish that login failed. Keep the status
and error text and show the short stdout excerpt only in the app. Text printed after Farhelm's command starts is
reported as unexpected text. Setup inside environments, container commands other than host checks (such as Delete, start
and the leftovers list) and session refusals leave out the excerpt because agents and logs can receive their errors. A
setup, Update, uninstall or container command that times out keeps its ordinary timeout error even after a greeting. A
session connection that times out reports the greeting instead (R-WAPH7). Settings and the launcher explain unexpected
text in a `uname -m` reply without quoting it.

Successfully skipped text never appears in a later failure's report. A cut excerpt is marked as cut. Hosts shows the
actual command, including its marker.

Accepted gap: an SSH server that forces a fixed command for this login never runs Farhelm's start marker. Farhelm cannot
connect even to a login set up by hand to run its proxy (R-HNJRC). On receiving such a proxy's binary reply, Farhelm
says the host didn't run its command (R-EF0DR) without advising changes to shell startup files.

enforced_by: test:crates/farhelm-helm/src/manager.rs::startup_output_without_a_marker_belongs_to_the_shell,
test:crates/farhelm-helm/src/provisioning.rs::tailscale_probe_quotes_only_startup_text_on_ssh_failure,
test:crates/farhelm-helm/src/manager.rs::a_forced_proxy_without_the_start_marker_cannot_connect,
test:crates/farhelm-helm/src/manager.rs::an_overlong_greeting_has_two_bounded_private_excerpts,
test:crates/farhelm-helm/src/transport.rs::direct_and_nested_ssh_skip_a_greeting_before_the_first_frame,
test:crates/farhelm-helm/src/provisioning/backend.rs::startup_output_is_private_on_upload_and_environment_failures,
test:crates/farhelm-helm/src/environment/podman_probe.rs::greetings_precede_both_the_place_check_and_its_proof, review

### R-72Z0W: The Hosts surface

The older-host update button is also available inline in Hosts. A global details switch shows the evidence and remedies
behind each host's phase.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::hosts_swaps_the_list_for_the_panel_and_back_keeping_focus,
test:crates/gui/farhelm-gui/src/hosts/tests.rs::details_open_and_close_every_row, review

### R-Q9DND: Hiding Hosts stops nothing

enforced_by: review

### R-RKE1Q: Remove during a sign-in

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/setup/tests.rs::remove_starts_during_host_setup_sign_in_and_defers_ready_replay,
test:crates/farhelm-helm/src/provisioning/tests/new_address.rs::removing_the_host_ends_the_sign_in_and_saves_nothing

### R-R1GH5: Late results keep their entry

This holds after a removal or any re-registration: a late result never belongs to a newer entry.

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::remove_host_rejects_stale_install_confirmations,
test:crates/farhelm-helm/src/provisioning.rs::stale_setup_confirmation_preserves_retargeted_host_paths

### R-790N1: Uninstall's last step is a Remove

The rules are R-09A25, R-RKE1Q and R-R1GH5. Like Remove, it closes the host's localhost tunnels (R-C5RDQ).

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::a_confirmed_uninstall_runs_in_order_and_forgets_the_host,
test:crates/farhelm-helm/src/provisioning.rs::a_confirmed_uninstall_closes_the_hosts_tunnels

### R-8VFFN: The supported OpenSSH client

enforced_by: review

### R-S63TE: Two shared connections

Existing shared connections are reused, including one the user started by hand.

Why: so the two can each work on a server that only allows one session per connection.

enforced_by: test:crates/farhelm-helm/src/ssh.rs::the_supervisor_connection_and_provisioning_use_different_sockets,
review

### R-VE1SC: The shared connection's socket

Farhelm never uses a shared-connection socket whose path exceeds the operating system's limit. Where a connection's
socket cannot fit, that connection runs unshared instead of failing (R-G3SZD). With the default state directory this
happens only for the longest macOS usernames R-6HYTC supports, and R-6HYTC accepts it: hosts that sign in with a key
still work, and a host that needs an answer typed at sign-in fails to connect with an error that names the cause
(R-Q7XMP).

Why: fitting the shared sockets for the longest macOS usernames would cost complexity out of proportion to how rare such
names are.

enforced_by: test:crates/farhelm-helm/src/ssh.rs::sharing_is_used_where_the_socket_fits_and_turned_off_where_it_cannot,
review

### R-GX5EV: Aliases through different proxy routes

Such aliases may share one connection, and an operation meant for one can reach the other machine.

Why: the helm shares SSH connections by OpenSSH's connection hash, which does not include the proxy command.

enforced_by: review

### R-REZPK: What sign-in may ask

The security-key presence notice appears when OpenSSH can show it. Tensorlake uses Farhelm's key without prompting.

Tailscale's own SSH server can want the user to confirm a connection in the browser. It sends a link and waits. When SSH
prints an address starting with `https://login.tailscale.com/` during sign-in to an ordinary SSH host, Farhelm shows it
as a notice with the whole address, **Open link** and **Cancel**, and opens it only when the user presses **Open link**.
No other address is offered. The notice has a question's two minutes and counts as a question for R-K0SBY: if it is
cancelled or expires, or sign-in fails after it, the host waits for an explicit retry. It closes when SSH asks something
else or ends. A different link takes its place and gets only what is left of those two minutes, so a host that keeps
printing links cannot hold a sign-in open.

Accepted gaps: Farhelm cannot tell a connection check from another Tailscale link, such as one that adds a device to the
user's network, so the notice says that the host sent the link and asks the user to approve only a check of this SSH
connection. Links at other addresses, such as a self-hosted control server's, are not recognized.

enforced_by: test:crates/farhelm-helm/src/ssh_sign_in/tests.rs::a_browser_check_is_shown_and_waited_for,
test:crates/farhelm-helm/src/ssh_sign_in/tests.rs::whatever_ssh_does_next_replaces_a_browser_check,
test:crates/farhelm-helm/src/ssh_sign_in/tests.rs::only_a_plain_tailscale_login_address_is_a_browser_check,
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::a_browser_check_shows_its_whole_link_and_opens_it_only_on_a_press,
test:crates/farhelm-helm/src/ssh_sign_in/tests.rs::a_browser_check_link_is_read_whole_or_not_at_all, review

### R-K0SBY: After a failed sign-in

Beyond R-9ZQ3Y (the attention row's **Sign-in needed** with **Sign in**): after a cancelled, expired or failed sign-in
the host shows **Sign-in needed** and waits for an explicit retry. A restarted helm keeps waiting too: it does not try
the host, or ask again, until the user presses **Sign in** or edits the host's connection settings. A connection that
drops after a successful sign-in can ask again on reconnect. A host already waiting when the helm is first upgraded to a
release that keeps the wait is tried once more after that upgrade.

While a host reads **Sign-in needed** and the running helm knows that its last sign-in was refused, cancelled or
expired, Hosts, the attention list and the unavailable session card say so. They say it was refused only when SSH
reported an authentication refusal after a password, passphrase or code was sent. A repeated question alone is no such
proof, and an authentication refusal does not establish which answer was wrong. After any other ending, or in a wait
restored after a helm restart, their own words say only that sign-in is needed or did not finish. SSH's error text still
shows where R-H3RQE requires it. The outcome is kept in memory only and never contains an answer or SSH text.

The expired question stays in place both in the popover and where Farhelm asks inline (R-Q2R2Z, R-17698). The
security-key and Tailscale notices have no answer field and close as usual (R-CVWH9, R-REZPK).

Why: a host whose sign-in the user cancelled must not ask again at every launch. Closing an answer field on timeout
could send the rest of a password to a terminal (R-S0XCJ).

enforced_by:
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::an_expired_question_keeps_typing_out_of_the_terminal_until_dismissed,
test:crates/farhelm-helm/src/ssh_sign_in/tests.rs::cancellation_kills_the_owned_process_and_revokes_the_question,
test:crates/farhelm-helm/src/manager.rs::a_restarted_helm_keeps_a_frozen_sign_in_waiting_for_retry,
test:crates/farhelm-helm/src/manager.rs::an_edit_lifts_a_restored_sign_in_freeze,
test:crates/farhelm-helm/src/ssh_sign_in/tests.rs::a_browser_check_that_comes_to_nothing_waits_for_the_user,
test:crates/farhelm-helm/src/ssh_sign_in/tests.rs::a_refusal_needs_an_authentication_answer_and_an_ssh_failure,
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::sign_in_outcomes_reach_the_sidebar_hosts_and_session_card, review

### R-9AFPY: Sign-in answers and SSH error text

Farhelm sends answers to SSH without saving, logging or adding them to diagnostics. If SSH itself prints an answer in
its error text, that text can appear in the local GUI and in what the user copies. Farhelm does not keep answers to
search for them in command output.

This applies to interactive SSH sign-in for host connections, setup preflights (Add host, Setup, Update, and Uninstall)
and a container host's address change (R-S6JK2); post-question SSH error text stays in local GUI display (and Copy where
offered) only, never in logs, persistent state, or agent replies.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::a_refusal_about_an_aliased_host_keeps_its_address_and_sign_in_output_back,
test:crates/farhelm-helm/src/provisioning/tests/new_address.rs::a_failed_sign_in_shows_what_ssh_said_and_logs_none_of_it,
review

### R-1DB87: Where a sign-in question opens

The question meant here is one that opened automatically. Hosts and the unavailable session card each offer **Sign in**.

enforced_by: test:crates/gui/farhelm-gui/src/sign_in/tests.rs::explicit_sign_in_waits_for_the_requested_hosts_question,
review

### R-D1FSJ: The sign-in popover

When SSH asks the same question again within one attempt, a notice above it says so and says that another server on the
way may need the same answer or the previous one may not have been accepted. When the user retries a host's saved
address after its last sessions sign-in was refused (R-K0SBY), a notice above the first question that takes an answer
says that the last sign-in was not accepted. Later questions of the same attempt, and setup questions (including Add
host and new-address checks), don't show that retry notice.

For a saved address (`new_address` is `None`), the purpose line names the connection asking the question and explains
why the other connection can ask too. A sessions prompt says Farhelm signs in separately for setup and updates. A setup
prompt says Farhelm signs in separately for sessions. For a new-address check (R-17698), the line names only the
address.

enforced_by: test:crates/gui/farhelm-gui/src/sign_in/tests.rs::a_saved_address_explains_both_ssh_connections,
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::an_expired_question_keeps_typing_out_of_the_terminal_until_dismissed,
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::only_the_first_prompt_of_a_sessions_retry_explains_the_refusal,
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::setup_prompts_explain_repeats_without_blaming_an_earlier_sign_in,
review

### R-CVWH9: The security-key notice

enforced_by: review

### R-GN80N: The amber key

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::only_hosts_that_wait_for_or_need_a_sign_in_draw_the_key,
test:crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs::each_avatar_draws_its_dot_and_names_its_phase, review

### R-KX694: The sign-in chime

enforced_by: review

### R-Q2R2Z: Sign-in inside Add host

The sessions connection may ask again after the dialog closes.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/add/tests.rs::cancel_inline_ssh_sign_in_keeps_the_destination_and_alias

### R-17698: The setup connection's sign-in

A setup connection that expired while a confirmation was open can require another sign-in before work starts.

Cancelling or failing the address change's sign-in saves nothing, keeps the typed address and leaves the host's current
connection as it was.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tests/new_address.rs::giving_up_the_sign_in_leaves_the_address_as_it_was,
test:crates/gui/farhelm-gui/src/hosts/settings/tests/new_address.rs::a_new_address_asks_under_its_field_and_is_saved_after_the_answer,
test:crates/gui/farhelm-gui/src/hosts/settings/tests/new_address.rs::a_failed_sign_in_keeps_the_typed_address_and_says_why,
review

### R-1664T: When a sign-in question takes focus

enforced_by:
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::an_automatic_setup_question_keeps_focus_in_an_untouched_window,
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::add_run_focuses_the_sessions_question_while_setup_waits_for_it

### R-RRYM6: When the sign-in popover opens

The focus rules are part `keyboard-focus`'s. The handoff may open the next question of the same sign-in or an
already-waiting question from another sign-in.

enforced_by:
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::a_touch_and_answer_only_hand_focus_to_the_same_attempt_or_already_waiting_hosts,
test:crates/gui/farhelm-gui/src/sign_in/tests.rs::startup_opens_the_question_and_send_can_focus_the_next_one

### R-RZ399: Removing the host is the remedy for clutter

Confirmed by the maintainer on 2026-10-01.

The allowance covers a misbehaving host whose effect is limited to what the helm and the GUI show. For example, a host
may report enough sessions that sort first to push every other host's sessions out of the merged all-hosts list, which
is capped, and so out of agents' fleet listings, which have no per-host option. In the GUI, per-host views still show
the others, routing by session id still reaches them, and removing the host restores the list. R-HHDYN bounds this.

enforced_by: review

### R-HHDYN: What a host must never do

This bounds R-RZ399, R-NE2D6 and R-JY959, as R-S4PS3 does for denial of service.

enforced_by: review

### R-NE2D6: Terminal-library slowness is accepted

Escape sequences with huge repeat counts, link records or combining characters that pile up, and the library's own
caches, can do this. Upgrading the library applies when upstream fixes such a problem. This does not extend to a host
gaining execution, reading secrets, or changing what Farhelm does on other hosts.

enforced_by: review

### R-JY959: A host may fill the helm's log

This does not extend to a host gaining execution, reading secrets, or changing what Farhelm does on other hosts.

enforced_by: review
