# Uninstalling a host that still has containers removes Farhelm first and only then fails

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A host that Farhelm runs containers on cannot be removed from the list until those containers are deleted. Uninstall
does not check this first. It stops the supervisor, deletes the service and the program, and then fails at "Remove the
host from the list". The host is left listed without Farhelm, and choosing Uninstall again fails the same way until the
containers are gone.

## Details

Bucket: `high`. An ordinary confirmed action takes Farhelm off a host in use and then fails at a step already known to
fail. Nothing is lost and it can be repaired, so not `highest`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-provisioning-2/l12`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-S6JK2` forbids removing such a host and `R-790N1` puts uninstall's last step under
Remove's rules; neither says uninstall may start.

Location: `crates/farhelm-helm/src/provisioning/service.rs:2446`

`store.remove_host_row` calls `podman::refuse_referenced_place`, which refuses while any environment row has this host
as its place, or a recipe still records images or helpers there (`crates/farhelm-helm/src/store.rs:9946`,
`crates/farhelm-helm/src/store/podman.rs:331-376`). `delete_registered_host` reaches it only from `ForgetHost`, the last
action of the plan. Nothing earlier asks: `uninstall_plan` checks the host's own supervisor sessions, connection,
identity and paths (`service.rs:2446-2760`), `plan_uninstall` checks paths
(`crates/farhelm-helm/src/provisioning/plan.rs:914-1108`), `plan_uninstall_owned` checks the host's kind, the route adds
nothing (`crates/farhelm-helm/src/provisioning/http.rs`), and `crates/gui/farhelm-gui/src/hosts/uninstall.rs` and
`crates/gui/farhelm-gui/src/hosts/offers.rs` in the GUI do not consider containers. Containers are separate host
entries, so their sessions do not show up in the place's own session list. The plan the user confirms therefore contains
a step already known to fail. Remove is refused before anything changes, since for an SSH host it does nothing before
the same call. Effect on the containers: running ones stay reachable through the place's command route (R-CWJ7Q), but a
stopped container is started only while its place is connected (R-3B3G0), so they stay stopped after a reboot until
Farhelm is set up there again.

Route: Uninstall in the menu of an SSH host with at least one container, no unended session or tab of its own, then
confirm.

Way out: Update reinstalls Farhelm, or delete the containers and uninstall again.

Fix: ask the store the same question in `uninstall_plan` (`check_ssh_tailscale_edit` at `store.rs:9479` already does
this before a Tailscale edit), which covers planning and confirmation.

Verify: the uninstall fixture with an environment row placed on the host must refuse before any host action.

Confidence: confirmed from source, not observed running.

Possible cover: none. R-S6JK2 forbids removing such a host, and R-790N1 says uninstall forgets the host under Remove's
rules; neither says uninstall may start.
