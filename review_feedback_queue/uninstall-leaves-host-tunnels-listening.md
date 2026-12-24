# Uninstalling a host leaves its sessions' localhost tunnels listening on the user's Mac

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If a session on a host has an open localhost tunnel and the user uninstalls Farhelm from that host, the port stays open
on the user's Mac. The session is gone from the list, so its tunnel list and Close buttons are gone too. The port leads
nowhere, and stays until tunnels are turned off in Settings, a configuration is imported or the app quits.

## Details

Bucket: `other`. A leftover local port that leads nowhere; new connections are refused, so no traffic reaches another
host.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-provisioning-2/f2`, `helm-hosts-1/f2`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: `R-790N1` says uninstall's last step forgets the host 'under the same rules as Remove',
which supports the finding, but its detail lists `R-09A25`, `R-RKE1Q` and `R-R1GH5`, none about tunnels. `R-CH45P` is
about files left behind, not listeners.

Location: `crates/farhelm-helm/src/provisioning/service.rs:4063`

Remove goes through `forget_host_locked`, which after `delete_registered_host` takes state.tunnels.mutation and calls
`close_removed_host_locked` (`crates/farhelm-helm/src/hosts.rs:1794-1797`, 1816-1819), the only caller of
`close_host_locked`. Uninstall's last action calls `delete_registered_host` directly (`service.rs:4056-4071`); neither
it nor `forget_deleted_host_locked` (`service.rs:2959-3044`) touches the tunnel manager, `ProvisioningService` holds no
handle to it, and the route adds nothing (`crates/farhelm-helm/src/provisioning/http.rs:302-333`). An accept loop ends
only on cancel, and prune drops only finished loops (`crates/farhelm-helm/src/tunnels.rs`). `close_tunnel` first
resolves the session reference and `list_tunnels` needs the host row, so neither reaches the entry afterwards.
`close_all_locked` runs only on consent revocation (`crates/farhelm-helm/src/preferences.rs:338`), configuration import
(`crates/farhelm-helm/src/config_routes.rs:447`) and shutdown. Reachable: uninstall refuses only unended sessions and
live tabs, and R-C5RDQ says stopping the agent keeps its tunnel. Each accepted connection re-resolves the session and is
refused, so no traffic reaches another host. R-790N1 (`CONTRACT/hosts-connection.md:164`) says Uninstall's final step
"forgets the host under the same rules as Remove". The test `a_confirmed_uninstall_runs_in_order_and_forgets_the_host`
(`crates/farhelm-helm/src/provisioning.rs:8082-8117`) checks the action order, the connection actor, progress, busy
marker and plans, and nothing about tunnels, so it passes with this defect.

Fix: give both paths one shared teardown that includes the tunnels.

Verify: open a tunnel on a session, end the session, uninstall, and check the port is free.

Confidence: confirmed from source, not observed running.

Route in full: open a tunnel by link in a remote session on an ordinary SSH host; stop the session, which keeps the
tunnel (`R-C5RDQ`); uninstall, which refuses only unended sessions and live tabs (`R-K8PV2`, `R-SJSYW`) and so proceeds.
The row and cached sessions go, and the accept loop keeps its listener. A fix could close the host's tunnels under the
mutation gate after the forget step, or move that into a shared teardown that has a handle to the tunnel manager. Not
traced: whether the desktop offers any other route to a tunnel of a removed session.
