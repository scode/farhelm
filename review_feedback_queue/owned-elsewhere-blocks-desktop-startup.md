# Farhelm won't open once another Farhelm has taken over its machine, so Take over can't be reached

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

After a user takes over this Mac or Linux desktop machine from Farhelm on another machine, every new launch here waits
up to 30 seconds and then refuses to open. The message does not say that another Farhelm manages the machine. The remedy
is Take over on the host's row, inside the window that never opens, and nothing outside it helps. The same happens when
the app's own database is lost and a new one is made.

## Details

Bucket: `high`. The whole app is lost on that machine at every launch, through shipped controls. It is not `highest`
because no loss of data, credentials or processes was established: the supervisor and its sessions keep running and the
new owner reaches them.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `desktop-1/f6`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-X4HJ6 and R-QPEP8 require the opposite of this behavior.

Location: `crates/farhelm-desktop/src/lib.rs:1670`

- Startup opens the window only once the local host is Connected: `crates/farhelm-desktop/src/lib.rs:1701-1766`, called
  from `DesktopBootstrap::start` before it returns; `run()` turns the error into `refuse_and_exit` (`lib.rs:213-227`).
- `local_supervisor_refusal` (`lib.rs:1608-1672`) names VersionSkew, IdentityMismatch and IdentityUnverified;
  OwnedElsewhere falls to `_ => return None` (`lib.rs:1670`), so the poll runs to its deadline and returns
  `not_connected_in_time` (`lib.rs:1558`).
- The local dial sends this helm's identity and no takeover approval unless the user gave one
  (`crates/farhelm-helm/src/manager.rs:6201-6247`). On an ownership refusal it returns OwnedElsewhere, and the actor
  waits without a timer for a user nudge (`manager.rs`, `AttemptOutcome::OwnedElsewhere` arm, about 5211-5235). There is
  no special case for the local host, so waiting longer cannot help.
- The helm identity is derived from its database's namespace (`crates/farhelm-helm/src/store.rs:6773-6787`), so a new
  helm.db is a different owner. The owner record is in the supervisor's database
  (`crates/farhelm-supervisor/src/store.rs:6868-6907`).
- Route 1, shipped controls: on machine B, Add host with machine A's address. Discovery runs before the desktop-app
  refusal and adopts the app's running supervisor once the user confirms Take over (R-5SQ6A detail: 'a supervisor
  already running there, the app's included, is adopted without restarting or replacing it, once the user confirms Take
  over if another helm owns it'; `crates/farhelm-helm/src/provisioning/service.rs:1250-1332`, 1458-1487;
  `crates/gui/farhelm-gui/src/hosts/add.rs:595-646`). Then quit and reopen Farhelm on A.
- Route 2: helm.db is missing or replaced while supervisor.db stays. The spec names this case itself: R-X4HJ6 detail,
  'If the app's registry is lost, the host row offers the same Take over action.'
- Contradicts R-X4HJ6 (`CONTRACT/hosts-supported-setup.md`: 'the Mac app's host row shows when another Farhelm manages
  it', and the sentence above) and R-QPEP8 (a listed host owned by another helm shows Take over in Hosts). The test
  R-X4HJ6 cites, `takeover_recovers_the_local_host_after_a_failed_dial`, drives the connection manager directly and
  never goes through desktop startup, so it passes while the app cannot reach that state.
  `a_refusing_local_supervisor_ends_startup_with_its_state_and_remedy` (`lib.rs:2490`) checks only a Connecting host for
  'keeps waiting' and has no OwnedElsewhere case.
- Effect: the user loses the whole app on that machine, including its other hosts. No session or data loss was
  established: the supervisor and its sessions keep running and the new owner reaches them. There is no way back outside
  the window.
- Ways back, checked: the owner record is written in one place, `Supervisor::admit_helm`
  (`crates/farhelm-supervisor/src/service/agent_relay.rs:565-612`, through `store.rs` `record_helm_connection`), and
  nothing clears it. Another helm is admitted only with a hello carrying `take_over`, and the only shipped sender of one
  is the helm's connection manager (`crates/farhelm-helm/src/manager.rs:6243`), armed by the Hosts row or by Add host.
  The CLI has no such command: `farhelm helm` has only checkout-config (`crates/farhelm/src/main.rs:1329`),
  `farhelm supervisor` only run (1406), and `farhelm agent host add` is refused for an owned host (R-D625E).
  `scripts/install.sh` and `uninstall.rs` never touch the owner, and uninstall keeps the state directory's data, so
  reinstalling does not help.
- The window can already work in this state, from source: the same state arises live when another Farhelm takes over
  while this app is open, and nothing but the startup gate requires the local host to be Connected. The Hosts row opens
  by itself for it (`crates/gui/farhelm-gui/src/hosts.rs`, `disclosed`), the menu offers Take over for every kind of
  host (`hosts/menu.rs`, `take_over`), the route takes any host id (`crates/farhelm-helm/src/hosts.rs:1896`), and
  sessions there read 'Host managed by another Farhelm' (`session_list/status.rs:527`). A takeover of the Local row is
  covered by `takeover_recovers_the_local_host_after_a_failed_dial`. Not observed running.
- Startup does reach the refusal: discovery counts an owned supervisor as answering
  (`crates/farhelm-helm/src/provisioning/backend.rs:199-201`), so the launch reuses it and goes on to the 30-second
  wait.
- Verify: a startup test whose local host view is OwnedElsewhere.
- Fix: treat OwnedElsewhere on the local host as ready to open, so the window shows the row with Take over. A refusal
  message alone would explain the failure but leave no way to recover.

Confidence: confirmed by source for the startup refusal and both ownership routes; not observed running.
