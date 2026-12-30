+++
kind = "area"
scope = "Experimental rootless Podman container sessions: host requirements and claims, per-recipe images, launch, Delete flows, Suspend via pause, auto-start, proxies, Rebuild and leftovers, retired bind-mount containers"
+++

# Container sessions

NOTE: Container sessions are experimental.

This part is what a container session is and how it behaves: the container hosts that can run one, the images built for
it, its launch, Clone, Restart, Replace and Delete, Suspend and the container's own stops and starts, the leftovers list
in Settings, and the retired containerized sessions of the earlier model. Container sessions reuse most of the sandbox
session contract (the environments-sandbox-sessions part); recipes are in the environments-recipes part and recipe
credentials in the environments-credentials part.

## Summary

**What a container session is**

- R-2XF7D: Container sessions are experimental: each launch creates a rootless Podman container, booting systemd with
  its own supervisor, on a registered local or SSH Linux host.
- R-ADKGZ: Container sessions follow the sandbox sessions' ownership, launch cleanup, Clone, Restart, Replace, Delete
  and visibility contracts, with the container details of this part.
- R-GMYWK: A container's managed checkout is cloned inside it (default checkout folder, else home); folder destinations
  use its home without Browse or recents.
- R-R6CE3: The launcher says that deleting a container's last session removes the container and its files.
- R-CEJ97: Inside a container, credentials, tunnels, updates, hooks, capture, attachments, tabs, links and downloads use
  the ordinary supervisor paths (list in detail).
- R-0Y8GN: Container sessions' tabs, file links and downloads use the ordinary supervisor rules, applied inside their
  container.
- R-GCBXV: For localhost tunnels a container is remote even on the helm's machine, and loopback means the container's
  loopback.
- R-EAJQB: No host checkout, Farhelm socket or host account home is bind-mounted into a container.
- R-CFVNN: Rootless Podman is the containment; containers reach internet, LAN, tailnet and cloud metadata, with no
  network policy or CPU/memory limits.
- R-JB4S7: Agents in containers follow the sandbox agents' rules, including Delete requests and Clone from other hosts.
- R-G5AX6: Container session metadata reads "<recipe> container on <host>" with a container mark distinct from the
  sandbox cube; the launch action's accessible name names the new container and its host.
- R-YKTFS: There is no Add host → Podman, no Docker support and no macOS container host support.

**Container hosts**

- R-8A4M7: A usable container host has rootless Podman 4.9.3 or later, cgroup v2, the systemd cgroup manager and a
  working `systemd-run --user`. New work also needs `sha256sum` and `tr`. Lingering is optional. Farhelm warns when a
  check finds it off and keeps that warning while later checks can't read the setting (limits in detail). The container
  check never turns it on. The user's button does, only for the machine and account whose warning was shown. On a
  mismatch, show the fresh result and keep the refusal until another check finishes, even without a warning. Host setup
  and Update may turn lingering on too (R-JHYJ3). If a host update or a refused check removes **Keep sessions running**
  while it has focus or would get focus back when a covering dialog or menu closes, focus goes to **More options** on
  the launcher's Agent tab, **Save as template** on its Command tab or **Refresh** in Settings → Containers (R-DNXMR).
  Focus the user has moved elsewhere stays there.
- R-CNTV1: A background probe records each container host's Linux, architecture, version, machine and account, and each
  requirement, with a timestamp; opening the launcher refreshes it.
- R-KKFCJ: Container hosting needs no per-host opt-in, and an environment host cannot itself host containers.
- R-CWJ7Q: The launcher and Settings → Containers show why a host is unusable for containers; a host refused for new
  work still serves its existing containers.
- R-31EF2: Container hosts identify the machine and account owning their Podman storage; new containers and image builds
  use one host entry per machine and account.
- R-EC0HD: New container work is refused through a duplicate entry for the same machine and account, a host now reaching
  another machine or account while it holds container resources, or a refused Farhelm connection; existing containers
  keep using the host.
- R-H69T6: Podman claims that still hold containers, images or helpers stay in place for cleanup until a confirmed
  **Forget this host** drops them (R-S6JK2).
- R-S6JK2: While environment rows or recipe images or helpers reference a container host, it cannot be removed, Farhelm
  cannot be uninstalled from it and its Tailscale setting cannot change; the refusal names what to clean up. Its address
  can change only to one confirmed to reach the recorded machine and account. When a fresh check gets no answer from the
  host, is refused the sign-in, or cannot confirm the machine and account recorded for it, Remove offers **Forget this
  host**. The question points to **Host settings** for a move only when Farhelm has the recorded machine and account to
  check a new address against (confirmation and recheck in detail).
- R-45WQF: A container's session-owned host appears in Hosts, update eligibility (once its launch has recorded the
  installation) and the attention area, but has no rail icon and is no launch, template or agent destination.
- R-A4AXM: If an SSH alias changes outside Farhelm, cleanup of a container with a recorded machine and account still
  requires that identity.

**Images**

- R-6ECXQ: Container software and prepared images are kept per recipe and container host; the first launch builds what
  is missing and ensures a fresh prepared image. When a build or preparation step fails, the failure names the step
  (exceptions in detail).
- R-CNX5B: A prepared container image goes stale after 24 hours, a Farhelm version change, or a rebuilt source, as for
  Tensorlake.
- R-Y88XN: Launches during a Rebuild at that host wait for its outcome (a failed Rebuild's error reaches them); later
  launches reuse the previous images if still fresh.
- R-0YRVA: Rebuild replaces both images only when the new ones are ready. On failure the previous images stay recorded.
  A place that can still use them says new sessions use the previous image.
- R-YQE0R: Farhelm may pull a recipe's image when it is missing, and the pinned managed Ubuntu base.
- R-APDPJ: Unused superseded Farhelm-built images are removed; recipe deletion removes owned images, except on a
  forgotten host (R-S6JK2); user-owned bases stay; an image Farhelm built, or one built from it, cannot be a recipe
  base.
- R-XJNJ2: A container inherits proxy variables from its host's systemd user manager at creation, for its user manager
  and every session; later host changes affect only new containers.
- R-W0PQ8: Recipe images Farhelm builds do not keep the building host's proxy settings (exception for images an earlier
  release built, in detail).

**Launching a container session**

- R-778KG: Container launch progress names the preparing, creating and starting steps with fixed wording (strings in
  detail).
- R-0QNVS: Closing the client does not cancel a container launch task.
- R-A0W0N: The helm records the session-owned row and a reserved-prefix container name before creating a container.
- R-VJVZW: The helm records the container host's machine and account before the create and verifies both on the
  connection that runs it.
- R-0H1RR: The helm reaches a container's supervisor directly through `podman exec -i`, locally or over the container
  host's SSH connection.
- R-RQ73C: An ordinary failed initial container launch may discard its new container, including after a lost
  session-create reply.
- R-S1AE1: Failed cleanup and interrupted container launches stay discoverable for explicit deletion. Nothing resumes an
  interrupted launch at helm startup. If a container creation request went unanswered and no container is found, Farhelm
  waits at least 15 minutes from that request before repeating it or deleting its entry.
- R-9E7MH: Recent setups keep the recipe, container host, explicit agent and repository-or-home intent after Delete,
  until a new identity is adopted for that host (R-505C2) or a check finds another machine or user account at its saved
  address, in the case R-43XN2 describes; applying one creates a fresh environment. Only a successful listing
  establishes a missing recipe or container host. Disable that setup, explain why on hover and to assistive technology,
  and refuse it without changing the draft. Put usable setups first in the side column. Keep search order and skip
  unavailable defaults.

**Clone, Restart and Replace**

- R-AZ03K: Container Clone creates a new container from the recipe at its selected place, carrying repository intent,
  never copying the disk.
- R-ZKWC6: Container Restart and Replace stay in the existing container. Replace creates first and removes only its
  source. A failed or ambiguous Replace keeps the container and its files, identifies the container and reports what is
  known.

**Delete**

- R-313KE: Container session Delete asks the container's Farhelm to delete the session and seal the container if none
  remain; its confirmation states both outcomes and is never skipped.
- R-HKQQ0: If the container's Farhelm cannot be asked or does not answer, the helm offers whole-container Delete with a
  destruction warning (a late answer loses the immediate offer, R-19PR4). It works paused or disconnected. If the
  container reconnects while deciding, withdraw this session-driven offer and ask afresh about deleting the chosen
  sessions (R-313KE).
- R-KWVGX: A container's row and cached sessions are forgotten only after confirmed absence, checked on a connection
  that verifies the recorded machine and account, or by a confirmed **Forget this host** (R-S6JK2).
- R-8HYVR: Container status checks leave the state unanswered when the machine or account cannot be verified.
- R-S51VJ: Containers created before Farhelm recorded host identity use the previous absence check on the current route.
- R-HH78C: A failed container Delete keeps the resource and reason visible for retry; a sealed container whose
  destruction failed stays listed with the reason and Retry, and its session rows say **Delete failed** (late
  whole-container exceptions in detail).
- R-19PR4: Container Deletes and Retry answer within 20 seconds; a late answer loses the count and the whole-container
  offer (consequences in detail).
- R-0RC7R: Host-level Delete container always destroys the whole container after its confirmation, which names up to
  five known sessions, counts the rest (or says more when truncated) and warns that every session goes.
- R-TCVAF: Whole-container deletion moves no checkout to the trash.
- R-217GB: Removing a container, recipe-based or retired, asks Podman to clean up its unused anonymous volumes.

**Suspend, Stop and the container's own stops**

- R-GHMEC: Farhelm never auto-suspends an idle Podman container. It records the time and cause of a confirmed pause.
- R-DJ308: Container Suspend uses Podman pause, preserving processes and memory, with the exec connection closed first;
  Resume unpauses a suspended container or starts a stopped one.
- R-BNK7N: Container suspend controls, card, rows and Stop and suspend outcomes follow the sandbox pattern, saying
  freezing frees CPU while memory stays in use on the host. Containers keep plain Stop alongside Stop and suspend in
  bulk too (R-D683N).
- R-D683N: Plain Stop ends the selected agent and tabs and leaves the container running; Stop and suspend finishes every
  selected Stop cleanly before pausing the whole container.
- R-H5CYA: Container Suspend and Resume affect any leftover sessions in the container too.
- R-3B3G0: When a container host's Podman reports a container Stopped (reboot, external stop, OOM kill), the helm
  attempts one automatic start, whether or not Farhelm is connected on that host, unless the helm knows that the
  container is sealed for deletion (R-GF2WF). A start refused because the host is busy does not count.
- R-0H0EZ: Stopped is a container state of its own and is never labelled Suspended.
- R-ESEV3: A launch on a stopped container starts it and says **Starting**, except one whose setup never finished, which
  is refused. Failures speak of starting, never resuming, and restore the draft with **Starting the host failed:**.
- R-27AG8: While a stopped container starts, the unavailable card says Farhelm is starting it again; a failed start
  shows the reason and offers Resume.
- R-XNR62: After a container start, sessions get ordinary classification: a host reboot interrupts sessions last known
  live, and known exits keep their outcome.
- R-7SH56: After a container comes back, captured resumable conversations offer Restart, and agents never restart
  automatically.
- R-MJRF6: A helm restart reconnects running containers and leaves paused containers paused.

**Settings → Containers and leftovers**

- R-DNXMR: Settings → Containers shows probe status per host and a refreshable **Containers not on this helm** list with
  confirmed Delete and retryable failure. Each listed container shows its container host, recipe, purpose, last known
  state and creation time where known. Its Delete question repeats them and starts on Cancel. For an image build or
  preparation helper without a host row and with Farhelm's reserved helper name, the question describes a temporary
  helper instead of warning about sessions and unpushed changes. An error reading the list names a container host that
  failed. The list names the container hosts it did not ask. A failed Delete's reason stays until a successful listing
  sent after it no longer has the container and does not name the container's host as not asked (other ends in detail).
  When a refresh or a finished Delete drops the container whose Delete has focus, or a host's **Keep sessions running**
  button disappears while holding focus (or either would get focus back when a dialog or Delete question closes), focus
  goes to the Refresh beside **Container hosts**. Each read of the leftover list shows Checking…. If every host was
  asked and the list is empty, it shows "None found · checked HH:MM" in the viewer's local time. The small Refresh
  beside the list heading does the same as the one beside **Container hosts**. While a confirmed Delete is out, its
  row's busy button shows Deleting….
- R-TV9YX: The leftovers list asks at once every container host whose latest Podman check since Farhelm started found it
  working, or that a container, recipe image or helper on record refers to (R-DNXMR covers the rest); a listing waiting
  over 20 seconds names the hosts that did not answer, and a Delete waiting that long says its host did not answer and
  carries on.
- R-0Z07M: Deleting a container's own host answers within the same 20-second bound; failures after the reply show by
  whether the container was known sealed (in detail).
- R-DBW0W: Podman leftover cleanup asks to delete a container only if it carries this helm's `farhelm.helm=<tag>` label
  and a `farhelm.role` of session, build or prepare.
- R-3C1FE: The legacy container name `farhelm-<session-id>` is reserved to Farhelm; Delete of a retired Podman session
  uses it.

**Retired containerized sessions**

- R-6BR2C: Retired containerized sessions support Delete only; opening terminals or tabs, exec, Stop, Restart, Clone,
  Replace and Replace with are refused.
- R-SKATX: A retired (supervisor-outside) session refuses every lifecycle, terminal and exec path except Delete, plain
  Replace included.
- R-BNSTJ: Retired containerized sessions offer no terminal or tab access.
- R-YMZW6: Switching to a retired containerized session still clears a blocked mark its agent left.
- R-1ZSRD: Deleting a retired containerized session uses the legacy container-removal path and confirms absence; missing
  Podman counts as nothing left to remove.
- R-TS670: Stored retired container configurations (including `image_file`) still decode and their templates, setups and
  history load, but using them drops or refuses the retired choice.
- R-TWC9W: Retired container selections in a stored setup are dropped or refused, with an explanation.
- R-J31KR: No path creates another old-style (supervisor-outside) Podman session.

## Rules

### R-2XF7D: Container sessions

Container sessions are experimental disposable environments built from the shared recipe catalog. Each launch creates a
rootless Podman container on a registered local or ordinary SSH Linux host. The container boots systemd and runs its own
Farhelm supervisor under a login user's systemd user manager.

enforced_by:
test:crates/farhelm/tests/e2e/podman_environments.rs::real_local_environment_lifecycle_and_owned_image_cleanup,
test:crates/farhelm/tests/e2e/podman_environments.rs::real_ssh_environment_managed_checkout_and_ordinary_features

### R-ADKGZ: The sandbox contract applies

Both providers, Tensorlake and Podman, use the sandbox-session contract of the environments-sandbox-sessions part
(R-NE49M, R-CGF1W, R-NNPK9 and the rest), with the container-specific details of this part.

enforced_by: review

### R-GMYWK: Checkout and folder inside a container

The managed checkout is cloned inside the container, using the default checkout folder when set and the container's home
otherwise. Folder destinations use the container's home, without Browse or recent folders. Agent and command launches
use the ordinary launch rules.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/environment_tests.rs::entering_a_container_sets_the_home_folder,
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::new_container_refuses_folder_rows_and_takes_recent_setups_back_to_their_host,
test:crates/farhelm/tests/e2e/podman_environments.rs::real_ssh_environment_managed_checkout_and_ordinary_features

### R-R6CE3: The launcher's deletion note

enforced_by: review

### R-CEJ97: Ordinary supervisor paths inside the container

Credentials, recipe tunnels, updates, hooks, conversation capture, attachments, terminal tabs, file links and downloads
use the ordinary supervisor paths inside the container. Readable files anywhere in that account's container filesystem
are available under the ordinary file-read rules, against the in-container supervisor.

enforced_by:
test:crates/farhelm-helm/src/provisioning/credential_delivery_tests.rs::container_connections_resolve_shared_recipe_selections_and_delivery_records,
test:crates/farhelm/tests/e2e/podman_environments.rs::real_ssh_environment_managed_checkout_and_ordinary_features,
review

### R-0Y8GN: Tabs, links and downloads in a container

enforced_by:
test:crates/farhelm/tests/e2e/podman_environments.rs::real_ssh_environment_managed_checkout_and_ordinary_features,
review

### R-GCBXV: Localhost tunnels treat a container as remote

enforced_by: review

### R-EAJQB: No bind mounts

enforced_by: review

### R-CFVNN: Containment and network

Rootless Podman supplies the containment. Internet, LAN, tailnet and cloud metadata remain reachable from containers,
and there is no network policy or CPU/memory limit. The container host's Podman configuration still applies.

enforced_by: review

### R-JB4S7: Agents in containers

Agents in container sessions follow the same rules as sandbox agents (the agent-cli-environments part, R-53E06),
including the rules for Delete requests and Clone from other hosts.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::ordinary_agents_cannot_delete_or_target_other_environments,
review

### R-G5AX6: How a container session is named

The hover summary card uses this label too. Where the unavailable-host card's own explanation names the host, it uses
this label. The helm's version-mismatch advice (R-SD8RV) and the troubleshooting line keep the exact resource name or
alias where they name the host.

enforced_by: test:crates/gui/farhelm-gui/src/session_list/summary_tests.rs::environment_summary_matches_the_sidebar,
test:crates/gui/farhelm-gui/src/session_pane/environment_tests.rs::unavailable_environment_names_the_recipe_and_troubleshoots_the_exact_host,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::a_machines_mark_is_named_by_its_provider, review

### R-YKTFS: What is not supported

Container hosts are not added through a dedicated Add host → Podman flow; Docker is not supported, and macOS container
hosts are not supported.

enforced_by: review

### R-8A4M7: Container host requirements

`sha256sum` and `tr` are needed for place verification.

When the check finds a usable host whose account does not linger, the launcher and **Settings → Containers** say that
sessions there may end when the account's last login ends (R-X1JQC), and offer a button that turns lingering on for the
account. The check only reads the setting. If the host refuses the button's request, the warning stays with the command
an administrator can run (its account as in R-QS055). Lingering never decides whether a host is usable.

A setting that can't be read shows no warning unless an earlier check since Farhelm started found it off for the same
route, machine and account and no check since then found it on or reached another machine or account. In that case the
warning, button and command stay, and say that Farhelm couldn't check whether the setting changed. While the host is
unusable only its reason shows (R-CWJ7Q). The warning returns with the host. Accepted gap: Farhelm forgets this when it
restarts and when the host's check is reset, for example by a changed address or an adopted identity.

**Keep sessions running** is bound to the machine and account whose warning was shown. If the host now reaches another,
it changes nothing, says so, and shows what the fresh check found, including that account's own warning if it has one.
That answer stays visible until a later check of the host finishes, even when there is no warning left to show.

When a host update or a refused check removes the focused button, the nearest control (R-KR9GC) could launch a session,
discard the draft, change another host's setting or ask to delete a container on the next Enter. Focus goes to the safe
control named above instead. If the user has already moved focus, it stays where they put it. If a template itself
removes the button, R-ESBSE applies.

enforced_by:
test:crates/farhelm-helm/src/environment/podman_probe/lingering_tests.rs::only_a_clear_off_warns_and_no_reading_makes_a_host_unusable,
test:crates/farhelm-helm/src/environment/podman_probe/lingering_tests.rs::an_unusable_host_shows_its_reason_and_no_lingering_warning,
test:crates/farhelm-helm/src/environment/podman_probe/lingering_tests.rs::a_press_changes_nothing_on_another_machine,
test:crates/farhelm-helm/src/environment/podman_probe/lingering_tests.rs::an_unreadable_check_after_a_timeout_keeps_the_last_confirmed_warning,
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::both_surfaces_keep_a_lingering_mismatch_until_the_next_check_finishes,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::a_held_lingering_press_cannot_authorize_a_replacement_account,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::a_lingering_button_that_moved_under_the_pointer_waits_for_presentation,
test:crates/farhelm-helm/src/environment/podman_probe/lingering_tests.rs::a_refusal_gives_its_reason_and_keeps_the_warning,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::a_host_that_may_end_sessions_at_logout_says_so_and_offers_to_prevent_it,
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::the_launcher_warns_about_a_host_that_may_end_sessions_and_still_launches,
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::the_launcher_and_settings_share_one_lingering_button,
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::the_lingering_button_leaves_focus_in_the_launcher_when_it_goes,
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::a_lingering_button_on_command_returns_to_save_as_template,
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::a_template_keeping_the_lingering_host_keeps_enter_off_search,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::a_lingering_button_that_goes_returns_focus_to_refresh,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::a_hidden_warning_cannot_replace_another_pages_refresh,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::a_hidden_sandbox_read_cannot_replace_containers_refresh,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::lingering_updates_leave_a_surviving_button_focused,
test:crates/farhelm-helm/src/environment/podman_probe.rs::podman_info_requires_version_rootless_and_systemd_cgroup_v2,
review

### R-CNTV1: The container host probe

Opening the launcher refreshes the probes in the background.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::opening_the_launcher_checks_the_container_hosts,
test:crates/farhelm-helm/src/environment/podman_probe.rs::refresh_is_background_deduplicated_and_route_bound

### R-KKFCJ: No opt-in, no nesting

An environment host is a sandbox or container host.

enforced_by: review

### R-CWJ7Q: Why a host is unusable

The launcher and **Settings → Containers** show why a host is unusable as a container host. Runtime use of existing
containers stays separate from admission of new work: a host refused for new work can still serve its existing
containers through the place's command route.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs::new_container_shows_its_rows_with_unusable_hosts_disabled,
test:crates/farhelm-helm/src/environment/podman_probe.rs::twin_admission_does_not_take_away_runtime_capabilities,
test:crates/farhelm-helm/src/environment/podman_probe.rs::unreadable_identity_only_refuses_new_work

### R-31EF2: One host entry per machine and account

Container hosts identify the machine and account that own their Podman storage, including on hosts without Farhelm
installed.

enforced_by: test:crates/farhelm-helm/src/store/podman.rs::podman_place_claim_follows_the_supervisor_only_when_unused,
review

### R-EC0HD: What refuses new container work

The checks refuse new container work through a second host entry for the same machine and account, or through a host
that reaches a different machine or account while it still has containers, images or helpers. A Farhelm connection
refusal for a duplicate, changed or unverified installation also prevents new work through that host. Such an admission
refusal still allows existing containers to use the place's command route (R-CWJ7Q).

enforced_by:
test:crates/farhelm-helm/src/environment/podman_probe.rs::ordinary_identity_mismatch_refuses_container_admission,
test:crates/farhelm-helm/src/environment/podman_probe.rs::twin_admission_does_not_take_away_runtime_capabilities, review

### R-H69T6: Claims that still hold resources

A Podman claim that still holds containers, images or helpers is never released or transferred, except that a confirmed
**Forget this host** drops it (R-S6JK2); it stays in place so those resources can be cleaned up.

enforced_by: test:crates/farhelm-helm/src/store/podman.rs::podman_place_claim_follows_the_supervisor_only_when_unused,
test:crates/farhelm-helm/src/environment/forget_host/tests.rs::a_confirmed_forget_leaves_nothing_of_the_host

### R-S6JK2: Removing or retargeting a container host

A container host cannot be removed, Farhelm cannot be uninstalled from it and its Tailscale setting cannot change, while
any environment row references it, including stopped environments and cleanup leftovers, or while recipe state records
images or helpers there. Its address can then change only to one confirmed to reach the recorded machine and account.
The refusal names the environments or recipes to clean up first. Uninstall asks this when it is planned and again at
confirmation, before anything on the host changes. An address change that is not confirmed is refused with the reason
and changes nothing. A host with no recorded machine and account cannot be confirmed, so its address change is refused.

The offer follows a fresh check that got no answer, was refused the sign-in or the host key, or could not confirm the
recorded machine and account, which may mean another machine or one whose identity cannot be read. The check asks for no
password, so a host that needs one counts as refusing the sign-in. A host with no recorded machine and account that does
answer is not offered it. The question says which, and that the machine may still exist. When Farhelm recorded the
host's machine and account from an earlier connection, and so can verify a new address, it also points to changing the
address in **Host settings** if the machine only moved. It names the containers and the recipes with images or helpers
there, starts on Cancel, and is asked even when **Remove hosts without asking** is on. The answer covers only what it
named: Farhelm checks the host again and refuses if the list changed or the recorded machine answers. Forgetting
contacts nothing for cleanup and drops all of Farhelm's records of the host, its containers and its images in one step,
or none of them. An agent's host removal never offers or performs it.

Why: it keeps the route available for confirmed resource cleanup. Forget is for a machine where that cleanup is no
longer possible.

Known gap: without a recorded machine and account, a Tailscale host whose registered name is not, or is no longer, the
one Tailscale assigned is not found by that name (R-8NGCK), and its address cannot be corrected either. Renaming the
machine in Tailscale to the registered name restores the route, once no other machine holds that name; the refusal says
so. When such an unrecorded host was saved under a short name for a machine shared from another tailnet (or when the
local tailnet cannot be determined from Tailscale's status), renaming cannot move the machine into the user's own
tailnet, leaving **Forget this host** as the recovery path.

enforced_by: test:crates/farhelm-helm/src/store/podman.rs::place_removal_names_all_referring_containers,
test:crates/farhelm-helm/src/hosts.rs::an_unrecorded_machine_keeps_its_address_and_names_the_tailscale_rename,
test:crates/farhelm-helm/src/store/podman.rs::a_referenced_place_moves_only_to_an_address_confirmed_for_its_claim,
test:crates/farhelm-helm/src/provisioning/tests/new_address.rs::a_new_address_of_the_same_machine_is_saved_after_its_question,
test:crates/farhelm-helm/src/provisioning/tests/new_address.rs::an_address_that_cannot_be_confirmed_is_refused_with_the_reason,
test:crates/farhelm-helm/src/provisioning/tests/new_address.rs::a_claim_that_changes_during_the_check_refuses_the_save,
test:crates/farhelm-helm/src/environment/podman/tests.rs::recipe_artifacts_keep_their_place_reachable_until_cleanup,
test:crates/farhelm-helm/src/provisioning.rs::uninstall_refuses_a_host_that_containers_refer_to,
test:crates/farhelm-helm/src/provisioning.rs::a_container_registered_after_planning_fails_the_run_before_any_change,
test:crates/farhelm-helm/src/environment/forget_host/tests.rs::removes_refusal_asks_the_machine_nothing_and_marks_the_way_on,
test:crates/farhelm-helm/src/environment/forget_host/tests.rs::an_offer_follows_only_from_a_machine_that_cannot_prove_itself,
test:crates/farhelm-helm/src/environment/forget_host/tests.rs::a_host_without_a_recorded_machine_is_offered_only_when_it_does_not_answer,
test:crates/farhelm-helm/src/environment/forget_host/tests.rs::a_confirmation_covers_only_what_the_question_showed,
test:crates/farhelm-helm/src/environment/forget_host/tests.rs::a_change_during_the_last_check_is_caught_by_the_write,
test:crates/farhelm-helm/src/environment/forget_host/tests.rs::a_confirmed_forget_leaves_nothing_of_the_host,
test:crates/farhelm-helm/src/environment/forget_host/tests.rs::a_failed_write_drops_nothing,
test:crates/gui/farhelm-gui/src/hosts/forget/tests.rs::the_question_names_everything_and_starts_on_cancel,
test:crates/gui/farhelm-gui/src/hosts/forget/tests.rs::the_question_says_only_what_the_check_found,
test:crates/gui/farhelm-gui/src/hosts/forget/tests.rs::forget_mentions_a_move_only_when_the_new_address_can_be_verified,
test:crates/farhelm-proto/src/environment.rs::a_forget_offer_without_address_evidence_gives_no_hint,
test:crates/gui/farhelm-gui/src/hosts/forget/tests.rs::removing_without_asking_still_asks_before_forgetting

### R-45WQF: Where a container's host appears

Host views keep the session-owned row in Hosts, update tracking and the ordinary attention area. Only the permanent rail
icons and the ordinary launch, template and agent host choices leave it out. Hosts and attention name the row as in
R-3YMM2. Hosts never offers a setup rerun for a container, and offers no Update until its launch has recorded where
Farhelm is installed in it.

enforced_by: test:crates/gui/farhelm-gui/src/hosts/offers/tests.rs::an_unfinished_setup_is_offered_again_without_a_run,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::an_unfinished_sandbox_is_set_up_again_without_a_retained_run,
review

### R-A4AXM: A changed SSH alias

enforced_by:
test:crates/farhelm-helm/src/environment/podman/tests.rs::leftover_cleanup_is_bound_to_the_claim_stored_before_the_route_moved,
test:crates/farhelm-helm/src/environment/podman/tests.rs::a_second_ssh_route_cannot_list_or_delete_a_recorded_container_as_an_orphan

### R-6ECXQ: Images per recipe and host

A Podman session launch builds a missing software image. A Tensorlake session launch, by contrast, never starts a
missing build, because builds bill (R-8N38Y). The recorded failure names the step that failed (for example downloading
the base image, checking its requirements, installing packages, Claude Code or Codex, saving the image, or preparing
Farhelm's installation) beside the error detail. A missing login user is reported as in R-XSY62. Refusals before work
starts and cancellation keep their own words without a step. An error about reaching or verifying the container host
(including an SSH session limit or remote shell startup output) keeps its own explanation and may appear with or without
a step.

enforced_by:
test:crates/farhelm-helm/src/environment/podman/failure_tests.rs::cold_provider_command_failures_cleanup_each_reachable_phase,
test:crates/farhelm-helm/src/environment/podman/failure_tests.rs::cold_provider_success_establishes_build_install_and_reuse_premise

### R-CNX5B: When a prepared image goes stale

enforced_by: review

### R-Y88XN: Launches during a Rebuild

Launches during a Rebuild at that host wait for its outcome, even when the previous images are still available. A launch
that joins a failed Rebuild receives its error.

enforced_by:
test:crates/farhelm-helm/src/environment/podman/failure_tests.rs::launch_joins_rebuild_and_only_success_replaces_the_working_pair

### R-0YRVA: Rebuild replaces images only when ready

Rebuild replaces both the software and the prepared image only when the new ones are ready. If it fails, the previous
images stay recorded, and a ready place explains that new sessions use the previous image.

enforced_by:
test:crates/farhelm-helm/src/environment/podman/failure_tests.rs::launch_joins_rebuild_and_only_success_replaces_the_working_pair

### R-YQE0R: Images Farhelm may pull

enforced_by: review

### R-APDPJ: Image cleanup and the bases it never touches

Superseded Farhelm-built images are removed once no container uses them. Recipe deletion cleans up the place's owned
images. A user's base image is never deleted. Any image carrying Farhelm's artifact label is refused as a recipe base,
including a user's image that inherited the label. Images on a host the user forgot stay on that machine.

enforced_by:
test:crates/farhelm-helm/src/environment/podman/tests.rs::retired_images_wait_for_users_and_never_force_user_storage,
test:crates/farhelm-helm/src/environment/podman/tests.rs::projected_image_inspection_keeps_the_checkpoint_base_refusal,
test:crates/farhelm/tests/e2e/podman_environments.rs::real_local_environment_lifecycle_and_owned_image_cleanup,
test:crates/farhelm-helm/src/environment/forget_host/tests.rs::a_confirmed_forget_leaves_nothing_of_the_host

### R-XJNJ2: Proxy variables come from the container host

The values come from the container host's systemd user manager environment at the container's creation.

enforced_by:
test:crates/farhelm-helm/src/environment/podman/failure_tests.rs::a_new_session_boots_with_only_the_current_proxies,
test:crates/farhelm-helm/src/environment/podman_probe.rs::probe_preserves_proxy_values_and_collects_its_owned_scope

### R-W0PQ8: Built images keep no proxy settings

Exception: an image an earlier release built, and any image prepared on top of it since, keeps the building host's proxy
settings until a Rebuild.

enforced_by:
test:crates/farhelm-helm/src/environment/podman/failure_tests.rs::image_builds_write_no_boot_proxy_file_and_scrub_before_each_capture,
test:crates/farhelm-helm/src/environment/podman/failure_tests.rs::a_prepared_image_built_on_an_older_software_image_drops_its_boot_proxy_file,
review

### R-778KG: Container launch progress

Progress shows **Preparing <recipe> on <host>…** (when needed with its first-launch, rebuild, 24-hour or update
explanation), **Creating a <recipe> container on <host>…**, **Starting Farhelm in the container…**, and then the
ordinary session launch progress.

enforced_by:
test:crates/farhelm-helm/src/provisioning/session_launch_failure_tests.rs::cold_container_launch_progress_names_its_steps_in_container_words

### R-0QNVS: The launch outlives the client

enforced_by: review

### R-A0W0N: Records before the create

enforced_by: test:crates/farhelm-helm/src/store/podman.rs::container_registration_roundtrips_pending_and_canonical_id,
review

### R-VJVZW: The container host's identity at creation

enforced_by:
test:crates/farhelm-helm/src/store/podman.rs::container_install_admission_is_bound_to_the_inspected_coordinates, review

### R-0H1RR: Reaching the container's supervisor

Beyond R-AN2WP (Podman exec carries the same framed supervisor protocol as local IPC and SSH): the helm connects to the
container's supervisor directly through `podman exec -i`, locally or through the container host's SSH connection.

enforced_by: test:crates/farhelm-helm/src/access.rs::container_access_joins_the_current_place_destination, review

### R-RQ73C: A failed initial launch

enforced_by:
test:crates/farhelm-helm/src/provisioning/session_launch_failure_tests.rs::an_early_container_exit_reports_state_without_resume,
test:crates/farhelm-helm/src/environment/podman/tests.rs::an_existing_exited_container_still_offers_resume,
test:crates/farhelm-helm/src/provisioning/session_launch_failure_tests.rs::normal_launch_removes_a_definitely_refused_absent_container_without_waiting,
test:crates/farhelm-helm/src/environment/podman/failure_tests.rs::cold_provider_command_failures_cleanup_each_reachable_phase

### R-S1AE1: Leftovers of failed launches

Containers left by failed cleanup and interrupted launches remain discoverable for explicit deletion through Hosts or
**Containers not on this helm**. Nothing automatically continues an interrupted launch at helm startup. An empty lookup
during those 15 minutes does not establish absence. A container found meanwhile can still be recovered. Expiry alone
schedules no retry.

enforced_by:
test:crates/farhelm-helm/src/environment/podman/tests.rs::delete_waits_fifteen_minutes_from_the_unanswered_create,
test:crates/farhelm-helm/src/environment/podman/tests.rs::incomplete_session_rows_are_listed_and_refuse_rowless_cleanup,
test:crates/farhelm-helm/src/environment/podman/tests.rs::lost_session_create_records_login_and_refuses_an_automatic_second_run

### R-9E7MH: Recent setups for containers

Recent setups retain the recipe, the container host when applicable, the explicit agent selection and the
repository-or-home intent after Delete removes the environment. Applying one creates a fresh environment. A missing
recipe or container host stays unavailable until the user changes that choice. Once the corresponding listing is
available, disable setups missing that choice and explain why on hover and to assistive technology. Refuse a pick
without changing the draft. Loading and failed reads do not establish absence. Show usable choices first in the side
column, ahead of unavailable and retired setups. Search keeps its order and skips unavailable setups when choosing a
default. Adopting a new identity for a container host removes its recent container setups and forgets it as the last
container host used (R-505C2). So does a check that disables its templates because the machine or user account changed
(R-43XN2). It can still be the default as the first usable host (R-2D97P). An open New session dialog stops offering the
forgotten setups when it gets the update. A setup already applied stays in the draft (R-505C2).

enforced_by: test:crates/farhelm-helm/src/store.rs::adoption_parks_container_templates_and_forgets_container_setups,
test:crates/farhelm-helm/src/store.rs::moved_container_claims_disable_choices_at_full_sync,
test:crates/farhelm-helm/src/store.rs::container_choices_survive_protected_claims_and_route_edits,
test:crates/gui/farhelm-gui/src/launcher/environment_recents_tests.rs::forgetting_a_container_setup_withdraws_the_choice_but_keeps_a_filled_draft,
test:crates/gui/farhelm-gui/src/launcher/environment_recents_tests.rs::missing_placement_keeps_the_draft_intact,
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::missing_targets_keep_search_order_without_winning_enter,
review

### R-AZ03K: Clone of a container session

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/environment_tests.rs::clone_describes_a_new_environment_for_an_environment_session,
review

### R-ZKWC6: Restart and Replace in a container

A failed or ambiguous Replace preserves the container and its files, reports what is known, and identifies the
container.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/entry_tests.rs::replace_with_of_an_environment_session_keeps_its_environment,
review

### R-313KE: Deleting a container session

User Delete of a container session follows the sandbox sessions' rule (R-NE49M, R-CGF1W): it asks the container's
Farhelm to delete the session and seal the container if no other session remains, removes the container together with
its last session, and otherwise reports that the container stays and how many other sessions are in it.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/environment_delete_tests.rs::a_containers_count_retires_when_it_is_deleted_and_its_notice_stays,
review

### R-HKQQ0: The whole-container Delete

When the helm cannot ask the container's Farhelm (the container is paused or unreachable, or its Farhelm is a version
this helm cannot talk to) or gets no answer, it offers the whole-container Delete. Its confirmation warns that the
container, every session and process in it, its checkouts, files and unpushed work are destroyed, including sessions
Farhelm does not list. That Delete works while the container is paused or while its supervisor is disconnected, when the
container host can be reached, without Resume. An answer that comes after the 20-second reply bound loses the immediate
offer of the whole-container Delete (R-19PR4). If the container reconnects while the question is open, replace the
whole-container offer with a fresh question about deleting the chosen sessions (R-313KE).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/environment_delete_tests.rs::reconnect_before_a_rows_answer_replaces_the_whole_container_offer,
test:crates/gui/farhelm-gui/src/session_list/environment_delete_tests.rs::a_paused_containers_row_asks_the_whole_container_delete,
test:crates/gui/farhelm-gui/src/session_list/environment_delete_tests.rs::a_whole_container_delete_says_what_the_row_showed_running

### R-KWVGX: Forgetting a container needs confirmed absence

For a container with a recorded machine and account, the connection that checks for absence must verify both. If the
container host's SSH destination now reaches another machine or account, the container and its sessions stay listed; the
user enters an address that reaches the recorded machine and account, and retries.

enforced_by: test:crates/farhelm-helm/src/environment/podman_probe.rs::absence_needs_a_same_shell_place_proof,
test:crates/farhelm-helm/src/environment/podman/tests.rs::moved_container_place_keeps_the_session_and_offers_delete_retry,
test:crates/farhelm-helm/src/environment/forget_host/tests.rs::a_confirmed_forget_leaves_nothing_of_the_host

### R-8HYVR: Unverified identity leaves status unanswered

enforced_by: review

### R-S51VJ: Containers from before identity was recorded

They use the previous absence check, on the current route, with no identity verification.

enforced_by: review

### R-HH78C: A failed Delete stays visible

Exception: a whole-container Delete that fails after its 20-second reply keeps the reason visible with Retry only if the
container was already known to be sealed when that Delete began. Otherwise the container returns to its ordinary state
and the notices bell gives the reason (R-19PR4, R-0Z07M).

The container's session rows say **Deleting…** while the deletion runs and **Delete failed** while a failed one waits
for Retry, compact rows included, as a sandbox's do (R-4S0RT).

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/compact_tests.rs::a_compact_row_says_its_containers_delete_failed,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::retry_on_a_failed_deletion_deletes_again_and_a_late_answer_carries_on,
review

### R-19PR4: Container Deletes answer within 20 seconds

These Deletes and Retry answer within 20 seconds, as the sandbox sessions' do (R-9DAVH). The answer to a session's slow
Delete stays on that session as a neutral notice, as for a sandbox (R-1CJK0). So a late answer loses the count of other
sessions and the immediate offer of the whole-container Delete. A late failure of the whole-container Delete is reported
in the notices bell, unless the container was already known to be sealed when that Delete began, in which case it shows
as being deleted with the reason and Retry.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/environment_delete_tests.rs::a_504_at_the_bound_is_not_a_failure_but_a_refusal_shows,
test:crates/gui/farhelm-gui/src/session_list/environment_delete_tests.rs::a_slow_delete_waits_for_proof_the_session_is_gone,
test:crates/gui/farhelm-gui/src/session_list/environment_delete_tests.rs::a_slow_delete_yields_to_host_deletion_in_either_order,
review

### R-0RC7R: Host-level Delete container

The dialog names the container and says its files and sessions will be gone. Whatever the sidebar's filter, the known
session names follow R-8ZHNE's limits: at most five and a count of the rest (or more when truncated), possibly
incomplete (R-QPZ8A), so the warning about every session stays, and left out when none are known or they can't be read.

enforced_by:
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::host_confirmations_name_sessions_outside_the_sidebar,
test:crates/gui/farhelm-gui/src/hosts/environment_tests.rs::a_containers_menu_offers_delete_container_in_its_own_words,
review

### R-TCVAF: No trash for a whole container

The checkouts are destroyed with the container.

enforced_by: review

### R-217GB: Anonymous volumes go with the container

enforced_by: review

### R-GHMEC: Container suspension history

The same attribution rules apply as for sandboxes (R-VX6TW). A pause can come from Suspend or Stop and suspend. An
externally observed pause stays unattributed.

enforced_by:
test:crates/farhelm-helm/src/environment/podman/tests.rs::podman_suspend_publishes_and_preserves_the_recorded_cause,
review

### R-DJ308: Suspend is Podman pause

The helm closes its `podman exec` connection to the container before pausing it. Resume unpauses a suspended container,
or starts a stopped one.

Why: a paused exec pipe can hang.

enforced_by:
test:crates/farhelm-helm/src/environment/podman/tests.rs::lifecycle_commands_distinguish_frozen_processes_from_stopped_filesystems,
review

### R-BNK7N: Suspend follows the sandbox pattern

Bulk Suspend, Resume and Stop and suspend group sessions by container, even when several containers run on one machine
(R-KS7NC). The grouped question explains that paused containers still use memory.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/environment_tests.rs::the_suspended_detail_and_the_names_are_the_providers,
test:crates/gui/farhelm-gui/src/session_pane/environment_tests.rs::the_cards_words_and_resume_follow_the_host

### R-D683N: Stop and Stop and suspend

The marked bar and menu offer both plain Stop and Stop and suspend for eligible containers. Both stop only the selected
sessions. Stop and suspend then pauses the whole container under the same conditions as a sandbox (R-CCZG5).

enforced_by: test:crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs::marked_containers_offer_both_stops,
test:crates/gui/farhelm-gui/src/session_list/environment_tests.rs::an_environment_sessions_stop_question_offers_stop_and_suspend,
test:crates/gui/farhelm-gui/src/session_list/environment_tests.rs::stop_and_suspend_asks_after_its_read_and_sends_the_clicked_guards,
review

### R-H5CYA: Suspend acts on the whole container

enforced_by: review

### R-3B3G0: One automatic start of a stopped container

A container host reboot stops the container while retaining its files. When a container host's Podman reports a
container Stopped, the helm attempts one automatic start, whether or not Farhelm is connected on that host. This also
covers an external `podman stop` or an out-of-memory kill. A start refused because another operation holds the host is
not that attempt; the next status check tries again.

A container the helm knows is sealed is not started automatically, whether its deletion is in progress or failed, and
also after a helm restart once the seal is saved (R-TDR5H). This is checked again under the host lock right before
starting, so a start that was already scheduled cannot slip through. Status checks and Retry go on as usual.

A container whose seal the helm has not read still starts, which lets the helm read it. Known gap: a failed Delete of a
whole container that was not known to be sealed returns it to its ordinary state (R-0Z07M), so if Podman had already
stopped it, it can be started once.

enforced_by: test:crates/farhelm-helm/src/manager.rs::sealed_containers_keep_checking_status_without_starting,
test:crates/farhelm-helm/src/manager.rs::a_scheduled_start_observes_a_later_seal,
test:crates/farhelm-helm/src/manager.rs::stopped_autostart_is_owned_once_and_retains_failure_across_unanswered_reads,
test:crates/farhelm-helm/src/manager.rs::stopped_container_starts_while_its_place_supervisor_is_disconnected,
test:crates/farhelm-helm/src/manager.rs::a_busy_host_does_not_use_up_the_automatic_start

### R-0H0EZ: Stopped is not Suspended

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/environment_tests.rs::a_suspended_row_has_its_badge_and_a_stopped_container_never_does

### R-ESEV3: Launching on a stopped container

A launch on a stopped container that offers Resume starts it and waits for a fresh connection. Its preparation pill says
**Starting**, and its failures speak of starting it and of it being stopped again, never of resuming or suspension: a
failed start brings the draft back with **Starting the host failed:** and the reason.

A container whose setup never finished is not started. If it is shown as stopped, New, Clone and Replace with refuse the
launch and point to Hosts to delete the container, because Hosts offers no setup rerun for one (R-45WQF).

enforced_by: test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_stopped_container_starts_before_creating,
test:crates/gui/farhelm-gui/src/launcher/request_tests.rs::an_unfinished_stopped_container_is_refused_with_the_delete_remedy,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_refused_container_start_says_start,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_late_container_failure_before_starting_returns_the_draft_with_its_reason

### R-27AG8: The card while a container starts

The card is the ordinary unavailable card.

enforced_by: review

### R-XNR62: Sessions after a container start

A successful start brings back the container's supervisor with ordinary session classification and no agent respawn. A
host reboot interrupts sessions last known live, while known exits keep their outcome. A container stopped and started
on the same host boot returns ended sessions through ordinary exit classification.

enforced_by: review

### R-7SH56: Restart after a container comes back

enforced_by: review

### R-MJRF6: A helm restart and containers

enforced_by: review

### R-DNXMR: Settings → Containers

**Settings → Containers** shows cached probe results per host and a refreshable **Containers not on this helm** list
with confirmed Delete and retryable failure, following the sandbox-leftovers pattern, also for where focus goes when a
refresh or a finished Delete drops a container (R-F17SX). That focus goes to the Refresh beside **Container hosts**, as
it does when a host's focused **Keep sessions running** button disappears (R-8A4M7). Each read of the leftover list
shows Checking…. If every host was asked and the list is empty, it shows "None found · checked HH:MM" in the viewer's
local time. The small Refresh beside the list heading does the same as the one beside **Container hosts**. While a
confirmed Delete is out, its row's busy button shows Deleting….

Each listed container shows the name of its container host, its recipe when labelled, what it was for in plain words
(session container, image build helper, image preparation helper, or container), its last known state and its creation
time when available. The Delete question repeats what the row showed and calls the state last known, since the container
can have changed since the listing. It starts on Cancel. A build or preparation helper without a host row and with
Farhelm's reserved helper name holds no sessions or checkouts, so its question says that instead of warning about
sessions and unpushed changes. Every other container keeps the full warning.

The list says that none were found only when it asked every container host. A host is not asked, and so is named, if no
Podman check has found it working since Farhelm started or its latest check failed, and no container, recipe image or
helper on record refers to it. When a container host cannot be listed, the error names it; when several cannot, it names
the first to fail (R-TV9YX covers hosts that do not answer in time). A failed or slow Delete's reason stays in this list
while the container is still listed, after a listing that failed, after one that names the container's host as not
asked, and after one that was already out when the Delete was answered. It goes once a later successful listing no
longer has the container and does not name its host as not asked (a host removed from Farhelm is not named), when the
next Delete is asked, or when Settings closes. Hosts keeps its own reason and Retry for a known sealed host (R-0Z07M).
The sandbox counterpart, in Settings → Tensorlake, is in the environments-recipes part.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::both_refresh_buttons_check_again_and_show_the_local_time,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::a_delete_marks_only_the_confirmed_container_on_its_host,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::a_leftover_delete_repeats_the_rows_escaped_details_and_keeps_them,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::only_rowless_helpers_with_matching_names_omit_the_unpushed_work_warning,
test:crates/farhelm-helm/src/environment/podman/tests.rs::a_leftover_keeps_its_inspected_recipe_state_and_creation_time,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::containers_lists_the_pushed_container_hosts_reads_the_leftovers_once_and_checks_each_host,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::a_leftover_delete_asks_sends_its_place_and_id_and_shows_a_refusal,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::a_failed_deletes_reason_stays_until_a_later_listing_shows_the_container_gone,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::a_failed_deletes_reason_ends_after_its_host_was_removed,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::focus_follows_a_container_and_goes_to_refresh_when_it_is_gone,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::a_lingering_button_that_goes_returns_focus_to_refresh,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::a_hidden_warning_cannot_replace_another_pages_refresh,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::a_hidden_sandbox_read_cannot_replace_containers_refresh,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::lingering_updates_leave_a_surviving_button_focused,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::the_lingering_button_is_busy_then_shows_a_refusal_or_goes,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::a_confirmed_delete_keeps_focus_on_its_row_until_the_container_is_gone,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::hosts_the_listing_did_not_ask_show_instead_of_none_found,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::a_host_the_listing_could_not_know_is_not_covered_by_none_found,
test:crates/farhelm-helm/src/environment/podman/tests.rs::a_leftover_listing_names_every_container_host_it_did_not_ask,
test:crates/farhelm-helm/src/environment/podman/tests.rs::a_failed_leftover_listing_names_the_host_that_failed

### R-TV9YX: Listing and deleting leftovers within the bound

The **Containers not on this helm** list asks at once every container host whose latest Podman check since Farhelm
started found it working, or that a container, recipe image or helper on record refers to (R-DNXMR covers the rest). A
listing that waits for more than 20 seconds names the container hosts that did not answer in time. A Delete that waits
that long says the host did not answer in time. Such a Delete carries on, and the list shows whether the container is
gone when it is read again.

enforced_by:
test:crates/farhelm-helm/src/environment/podman/tests.rs::a_leftover_listing_names_every_container_host_it_did_not_ask,
test:crates/farhelm-helm/src/environment/podman/tests.rs::the_listing_asks_its_container_hosts_concurrently,
test:crates/farhelm-helm/src/environment/podman/tests.rs::a_leftover_listing_answers_at_the_reply_bound_when_its_host_stalls,
test:crates/farhelm-helm/src/environment/podman/tests.rs::a_leftover_delete_answers_at_the_reply_bound_and_its_removal_finishes_after

### R-0Z07M: Deleting a container's own host

Deleting a container's own host (host-level **Delete container**, or Containers' Delete of a leftover that has a host
row) answers within the same 20-second bound. The host leaves Hosts once its container is deleted. If deletion fails
after the reply, a container already known to be sealed when Delete began stays listed as being deleted with the reason
and Retry. Any other container stays listed in its ordinary state, with the reason in the notices bell. Like every route
the GUI sends that waits on a host, these replies are bounded.

enforced_by:
test:crates/farhelm-helm/src/provisioning/session_launch_failure_tests.rs::a_container_host_removal_answers_at_the_reply_bound_and_finishes_after,
test:crates/gui/farhelm-gui/src/settings/containers_tests.rs::a_leftover_with_a_host_row_is_deleted_through_host_removal

### R-DBW0W: Farhelm's Podman ownership labels

In the place's Unix account, Farhelm's reserved Podman ownership labels are this helm's `farhelm.helm=<tag>` label
together with a `farhelm.role` of `session`, `build` or `prepare`. Podman leftover cleanup requires both labels before
it asks to delete a leftover.

enforced_by: review

### R-3C1FE: The legacy container name

The legacy `farhelm-<session-id>` container name is part of Farhelm's reserved namespace; Delete of a retired Podman
session uses that name to find the container.

enforced_by:
test:crates/farhelm-supervisor/src/container.rs::legacy_delete_removes_the_existing_container_before_confirming_absence

### R-6BR2C: Retired containerized sessions support Delete only

These are existing sessions of the retired model, whose supervisor stayed outside the container and bind-mounted a host
checkout.

enforced_by:
test:crates/farhelm/tests/e2e/containerized_sessions.rs::retired_session_refuses_terminal_and_lifecycle_use,
test:crates/farhelm-helm/src/agent_requests.rs::clone_of_a_retired_container_source_dispatches_nothing

### R-SKATX: Every other path is refused

Beyond the list of R-6BR2C, every other lifecycle, terminal and exec path of a retired (supervisor-outside) session is
refused, including plain Replace.

enforced_by:
test:crates/farhelm/tests/e2e/containerized_sessions.rs::retired_session_refuses_terminal_and_lifecycle_use,
test:crates/farhelm/tests/e2e/containerized_sessions.rs::retired_session_refuses_prompts_uploads_and_downloads,
test:crates/farhelm-helm/src/sessions_tests.rs::retired_container_plain_and_custom_replace_dispatch_no_create_or_delete

### R-BNSTJ: No terminal for a retired session

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/retired_tests.rs::a_retired_session_opens_on_its_card_with_no_terminal,
test:crates/farhelm/tests/e2e/containerized_sessions.rs::retired_session_refuses_terminal_and_lifecycle_use

### R-YMZW6: A retired session's blocked mark

Switching to the session clears the blocked mark as for any session (the session-status-row part).

Why: nothing else but Delete could clear it.

enforced_by: review

### R-1ZSRD: Deleting a retired session

Delete of a retired containerized session keeps the legacy container-removal path and confirms the container's absence.

enforced_by:
test:crates/farhelm/tests/e2e/containerized_sessions.rs::retired_session_delete_keeps_stored_compatibility_and_confirms_absence,
test:crates/farhelm-supervisor/src/container.rs::missing_podman_allows_deletion_and_revokes_creation

### R-TS670: Stored retired configurations still load

Stored sessions still decode their old container configuration, including `image_file`. Templates, recent setups and
history with that choice still load. Using them drops or refuses the retired choice with an explanation and cannot
create another old-style session.

enforced_by: test:crates/farhelm-proto/src/launch.rs::container_archive_settings_decode_as_an_empty_local_image,
test:crates/farhelm-supervisor/src/store.rs::container_archive_session_loads_with_an_empty_image,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::a_retired_container_template_is_refused_and_changes_nothing

### R-TWC9W: Retired selections in a stored setup

A stored setup is a template or a recent setup.

enforced_by: test:crates/farhelm-proto/src/launcher.rs::container_template_preserves_clears_and_refuses_retired_edits,
test:crates/gui/farhelm-gui/src/templates/fields_tests.rs::a_retired_container_field_refuses_until_removed,
test:crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs::a_retired_container_setup_is_refused

### R-J31KR: No new old-style sessions

enforced_by:
test:crates/farhelm/tests/e2e/containerized_sessions.rs::old_container_create_is_refused_without_registering_a_session,
test:crates/farhelm-helm/src/sessions_tests.rs::retired_container_create_refuses_before_target_routing,
test:crates/farhelm/src/main.rs::retired_container_helpers_have_no_cli_entry_point
