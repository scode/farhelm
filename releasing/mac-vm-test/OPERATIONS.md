# Operate the private Tart test pair

For the standard **`brick test release vX.Y.Z`** request, start with [BRICK-TEST.md](BRICK-TEST.md). Its coordinator
discovers private machine bindings and supplies the handles used below. These lower-level helpers also remain useful for
bring-up and reconciliation; they do not by themselves produce a release verdict.

By default follow [Supervised Skydive](BRICK-TEST.md#supervised-skydive). The operator binds the exact Tart window
throughout. Use the staged commands and import the stopped reply with the coordinator. Explicit visual observations
replace native captures only for Skydive. Keep independent guest measurements. Native preflight, native receipt, native
retry and CUA instructions below apply only to the explicit guest-native runner.

Safe harness problems are repaired under BRICK-TEST.md's "Repair and continue" rather than ending the whole task. An
early read-only terminal-host sample returns `status: not-ready`, with no acceptance receipt; establish the named
prerequisite and sample again. Three deferrals are allowed per attempt. Real command/native failures still close the
action gate. For an older attempt stopped solely by the early new-agent sample guard, `brick_test.py retry-readiness`
verifies retained no-action evidence and stopped execution before authorizing a fresh checkpoint attempt. It retains the
original failure and hashes in `readiness_retries`; never edit the manifest to clear a failure.

An unavailable fixture checkpoint can use `brick_test.py retry-unavailable` after a verified repair and event review,
with `--reason` recording why replay is safe. The original observation stays in `checkpoint_retries`. This cannot retry
feedback or clear a product fail. If peer SSH times out, compare both guests' current routes with the saved binding. A
missing Linux return route was observed on a long-lived fixture. On a Mac/Linux pair, `network.py --route-via-gateway`
can reapply the owned peers' routes and pinned SSH configuration, then prove SSH again. It leaves host forwarding alone.
On a two-Mac pair, use the coordinator's guest setup and retain the failed attempt under BRICK-TEST.md's repair rules.
Record the missing route and actual restored connectivity.

These stdlib Python helpers run on the macOS host and operate only the fresh clones recorded in one private manifest.
The coordinator judges retained evidence for the chosen runner. Use Python 3.13+ for the guest tester and Python 3.11+
for these host helpers, installed Tart with guest execution support, two stopped private bases and an append-only
external journal. Bring-up exercised Tart 2.32.1, Python 3.14 on macOS and Python 3.12 inside Linux. Install guest
prerequisites inside the guests; host installation or network changes require the maintainer's authorization.

## Prepare the bases

Use a recent compatible Cirrus macOS image and ARM64 Ubuntu. Bring-up exercised Tahoe 26.6.2 and Ubuntu 24.04.5 LTS.
Record the exact OCI digests and provisioning privately. The Mac base needs a logged-in desktop, genuine selected agent
CLIs on its login-shell PATH, and Python and minisign for verification. Neither base needs tmux: every release from the
upgrade floor on runs without it. The Linux base needs key-based SSH, a working systemd user manager, lingering and
guest privileges for persistent user services.

Install Codex in Linux too. For guest-native prepare the official Mac CUA helper and guest permissions, then prove
native use and genuine agents in disposable validation clones. Keep both bases credential-free; authorized injection
happens before each test in its working clones. Never collect authentication stores as evidence. Prove Linux's user
manager through both the command channel and an SSH login. Stop the bases with guest shutdown; verify stopped Tart state
and absence of Farhelm binaries/state. Once frozen, create new clones for all tests. Do not start or provision the bases
again to prepare a pass.

When the configured model fails on an older guest CLI, test the current complete official CLI package in owned clones.
The provider can reject the requested model on an older client even when the same login works on a newer one. Check both
model inference and native tool use, including the package's companion executables. Adopt replacement bases after
fresh-clone validation and retain the earlier profile and stopped bases for historical runs.

Before freezing the Mac image, quit setup apps and disable reopening windows at login. Boot a disposable clone to check
the desktop after login. In particular, a restored ChatGPT sign-in window can obscure Terminal even though Skydive needs
only the Codex CLI. Skydive setup requests that app's exit in the disposable primary Mac. Leave any remaining unrelated
windows to the operator under BRICK-TEST's focus rules.

## Create and supervise a pass

Run from the source checkout. Set `test_run` to a **new** private directory outside repositories, `journal` to the
operator's external log, and `mac_base`/`linux_base` to the stopped prepared VM names. Keep these inputs out of commits.
Store large VM files in Tart's usual home and measure volume free space before/after cloning: APFS clone sizes overlap.

Define the command helper:

```sh
control() {
  python3 -B releasing/mac-vm-test/control.py --run-dir "$test_run" --journal "$journal" "$@"
}
```

- `control init` creates the directory with mode 0700 and a fresh UUID manifest. Existing directories are refused.
- `control clone mac "$mac_base"` and `control clone linux "$linux_base"` create UUID-named clones with automatic
  pruning disabled. Names and MAC addresses are recorded; collisions and interrupted clone records are refused.
- In a separately supervised foreground terminal/tool session, run `control run mac`. In another, run
  `control run linux --headless`. Keep both sessions alive. The controller records their PIDs and observed running state
  before waiting for their eventual exit. Do not background an untracked process and assume it survived. Each spawned
  handle is retained before startup saves, state probes or result logging; failures in those steps keep the foreground
  owner waiting so another invocation can inspect or cleanly shut down the owned guest.
- `control ready mac` and `control ready linux` use bounded guest probes. An address alone is insufficient. Mac
  readiness requires a virtualized guest and logged-in console user; Linux requires SSH and the systemd user context.
- `control status mac`, `control status linux` and `control ip linux` inspect the recorded guests. Reinspect after any
  interrupted operation before deciding whether to retry.

For `p1-remote-mac`, the coordinator creates a primary `mac` and one `remote-mac` peer. The primary runs the desktop app
and native tester. The peer starts headless and needs Remote Login and a responding launchd user domain. Use the roles
and `control_prefix` in `brick_test.py status` when inspecting either owned clone.

Read each result before the next mutation. The manifest serializes operations but grants no authority to arbitrary guest
commands: the operator still owns their scope. Journal failure prevents mutation; failed commands remain in the record.
A replaced VM with the same name but a different MAC is refused. This is an operational ownership fence, not protection
against a malicious editor forging both the manifest and VM configuration.

For coordinator progress, parse `brick_test.py status` as JSON. Lifecycle commands can mix shutdown diagnostics with
their final report, so preserve their stdout without treating the whole stream as JSON. After successful deletion, the
status entry keeps its verdict and evidence but no longer exposes live guest handles. A reporting error after cleanup
does not invalidate completed product checks; inspect the authoritative status before starting another pair.

## Guest SSH

For a Mac/Linux pair, run:

```sh
python3 -B releasing/mac-vm-test/network.py --run-dir "$test_run" --journal "$journal" --linux-user "$linux_user"
```

The helper obtains the Linux host public key through the direct guest channel, creates/reuses a private key only in the
Mac guest, authorizes its public key inside Linux and writes a run-specific SSH alias with strict host-key verification.
It discovers the current clone address and verifies SSH plus the login's systemd user manager. No host SSH configuration
is changed. Read the printed alias or manifest `ssh.alias`; add that destination through Farhelm's ordinary GUI.

For the two-Mac pair, the coordinator reads the peer's Ed25519 host key through Tart. When the two clones inherited the
same key, it uses noninteractive sudo inside the headless clone to replace that clone's key and reads it again through
Tart. The `fh-mac-<uuid>` alias pins the resulting key and proves authenticated SSH and the peer's launchd user domain.
Add the alias from the current manifest in Farhelm.

On the exercised host, default shared-network peer isolation blocked direct guest-to-guest traffic. The explicitly
selected `--route-via-gateway` option added reciprocal guest-only /32 routes through their existing shared gateway. It
checks that host IPv4 forwarding is already enabled and refuses if it is not; it never enables host forwarding. Derive
routes from the current pair, not saved DHCP addresses. If the current host lacks a usable approved route, resolve that
with the maintainer before continuing. Do not enable bridging or forwarding as an implicit fallback. For the two-Mac
pair, reciprocal routes and neighbor cleanup use the macOS commands on both peers.

Direct Linux `tart exec` does not necessarily inherit an SSH login's runtime environment. For service diagnostics, run
over guest SSH, or set guest `XDG_RUNTIME_DIR=/run/user/$(id -u)` and
`DBUS_SESSION_BUS_ADDRESS=unix:path=$XDG_RUNTIME_DIR/bus` for that command. A missing bus in the direct channel is not
proof that the provisioned service failed.

## Guest commands and app launch

An RC or dev build plans no updater pair, so discovery stays unavailable. Its installer pair still runs native relaunch,
both supervisor upgrades, agent execution, old-session survival, remote menu checks and approved feedback. Every
runnable P0 check must pass before feedback or bonus work, and cleanup rechecks that evidence. P0's reported verdict
remains incomplete. An observed failure, missing prerequisite or damaged receipt still stops dependent checks. A stable
release requires discovery.

Guest-native release checks use `brick_test.py test`, which stages an independent guest executor and checkpoint envelope
through this journaled channel. Signature verification, fixture cleanliness and fresh installation use fixed
command-only children, retaining operation receipts and explicit fixed-execution events without model or native-provider
calls. GUI checkpoints start a fresh Codex process with shell tools disabled and explicit approval for the guest test
server's fixed operations and native CUA tools. Both paths retain the same owned process-group deadline, cancellation
and cleanup. The disposable guest is the isolation boundary; Codex uses `danger-full-access` with
`approval_policy=never` there because its read-only sandbox generates nested native approval requests that cannot be
answered unattended. The bridge forwards approvals unchanged, never accepting them itself. Its owned process group is
terminated on timeout or completion, including surviving MCP children; Python `waitid`/`WNOWAIT` preserves identity
through teardown. Export includes only bounded executor diagnostics and validated evidence references. A permission
block is retained as automation failure; no host UI rescue or manual approval is allowed during actual testing.

Updater discovery retains the completed native Restart to update offer, updater logs and installed-version receipts. The
installed record, bundle and CLI must all name the candidate, while the old process can remain running until the
separate restart checkpoint. An image of the brief installing state is optional: a fast update can finish between native
observations, so missing that progress image does not invalidate completed installation evidence.

The candidate may finish updating the remote host before the remote checkpoint starts. Observe the connected candidate
host, retain independent service and version evidence, and run the checkpoint's own check: the supervisor upgrade on its
own in P0's `remote-supervisor-upgrade`, or continuity in a bonus upgrade's `remote-update`. Leave the manual Update
actions untouched so the result establishes the automatic path.

The Linux P1 menu checks run after the old-session checks on the installer pair and before feedback.
`remote_host_before` and `remote_host_after` are fixed read-only probes over the pinned SSH connection, independent of
Farhelm's registration. They establish user-manager readiness, service state/PID, binary and unit hashes, lib/unit
presence, retained data and database presence, and the pids of every process running Farhelm's private binary (found
from each process's `exe` link, so a terminal host whose binary was already deleted still counts, and matched against
the resolved lib path too; links the SSH user cannot read are skipped, since Farhelm's own processes run as that user),
plus the session ids in the kept database, read read-only. The probe records the PIDs of SSH stdio proxies separately
without exporting their command lines. Remove closes that connection, so its proxy may exit. All other snapshot
resources must match before the host is re-added through native UI. Uninstall must remove the service/unit and lib and
leave no Farhelm process running, including proxies, while retaining the data with the same session ids, after the
remote session is stopped through Farhelm. A probe never uninstalls, stops a service or repairs state. Native captures
still establish the actual menu, disappearance, recovered session, uninstall plan and kept-data completion notice.

The same operation names on `p1-remote-mac` inspect the SSH user's `io.farhelm.supervisor` launchd job and plist, the
private lib directory, the processes running its binaries, and the database's session IDs. The starting sample must show
a running supervisor and a nonempty set of session IDs before the test can proceed to Uninstall. Afterward, a successful
user-domain probe and launchd's specific missing-job response establish that the job is unloaded. The final sample also
checks that the plist, binaries and processes are gone and the database still holds the same IDs.

After an override update, the candidate's own native update control must name the exact public latest release after a
fresh Check for updates. Its accessibility text is sufficient when the provider cannot expose the tooltip in an image;
retain that native observation alongside the endpoint receipt and candidate image. Generic Up to date text is
insufficient, and an endpoint that now names the candidate cannot distinguish override removal.

Provider HTTP 429 refusal can recover only when both event and protocol traces prove that no test command, native action
or approval was attempted, no product observation was made, and stopped cleanup was acknowledged. The coordinator keeps
the owner lease, retains each failed attempt with hashes, and backs off before a new attempt, at most three times within
the original checkpoint deadline. Any uncertain action stops instead. P2 feedback is never automatically retried. Status
reports recovered provider interruptions separately rather than calling the run uninterrupted.

The executor persists native image bytes directly from the private tool event stream, retaining up to ten recent
distinct captures that fit its evidence budget. Window-drag retains ten separate occurrences, including identical
cropped pixels, because a moved window can look unchanged in an app-only image. The tester requests screenshots at
acceptance states; the managed operation helper writes command receipts and the executor serializes the final
observation. The model neither writes scripts nor chooses evidence paths. `final.txt` retains the original structured UI
observation, while `model-result.json` and enriched `result.json` retain the bound task identity, command references and
native captures. Failures of the tester's tools or evidence preparation use `automation-failure`, not a product `fail`.

`guest_operations.py` exposes only named operations for signed inputs, installation, app launch, version/service
inspection, session rows, terminal hosts, continuity and earlier receipts. It forwards genuine native CUA through the
same serial tool server. A failed command or native tool closes the action gate before another request can run, even
when the model did not inspect the failure. An unexpected bridge restart is refused rather than replaying an uncertain
action. The shell tool is disabled and ambient user configuration is not loaded; explicit guest-only tool approval
cannot authorize an arbitrary shell command. This is an accidental-failure boundary, not a sandbox against a malicious
native tester.

Launch logs and digest-bound receipt references live in the private pass directory. A later checkpoint requests
`prior_receipts`, which hands over the receipts of the checkpoints it depends on, by the same tier rule the coordinator
sequences with (P0 and P2 read earlier P0 receipts, P1 earlier P0 and P1 ones, bonus checks everything earlier); it
never infers a previous model working directory or recreates a missing observation. Repeated observations retain their
files while the handoff contains the latest receipt for each checkpoint/operation pair. The fixed operations check each
subprocess result before another action. Expected absence, such as a launch log that has not appeared, is returned
explicitly; unexpected command or transport failures close the gate and retain diagnostics.

The old-session Restart follows the product's status-dependent confirmation rule: a working agent asks, while an idle
agent restarts directly. Handle a confirmation when offered; its absence after a completed answer is expected. Never
repeat a completed Restart to manufacture a dialog. The fixed survival and final samples still require the original host
to survive the upgrade and the restarted conversation to run in a replacement host.

`checkpoint_contract.py` binds the host-selected update path to both the offered operations and the required evidence.
The model receives only that path's instructions: a manual installer test cannot acquire override-removal obligations.
Installers and app launches run at most once per attempt; repeated observations can poll for actual readiness. Fresh
candidate and old-fixture installations use the ordinary version-pinned installer after verifying its signed inputs.
Only a manual upgrade supplies `FARHELM_INSTALL_SUMS_FILE`: newer installers also interpret that input as update-only,
so using it on a clean fixture refuses instead of installing. An unrelated updater's checksum-file or
installation-generation inputs are removed from the child environment before choosing the intended entrypoint.

The version observation counts the app's own supervisor: its direct child, or, while the app runs, the process its
supervisor record (`desktop-supervisor.json` in the state directory) names, when the live process matches the record's
pid, program path and start second. An app that starts its supervisor detached reuses it on a later launch, when it is
no longer the app's child; terminal hosts and session reporters running a versioned `farhelm` are never counted.

P1's old sessions use read-only observations and two samples that only the old-session checks may take. `inspect_state`
and `remote_inspect_state` read only the session identity columns of each side's `supervisor.db` (`remote_` runs over
the pinned SSH alias). `terminal_hosts` and `remote_terminal_hosts` list the terminal hosts, recognized by their last
two arguments, `--socket` and a socket directly inside the state directory's `hosts/`, with each host's children;
identities are pid plus start identity (`ps` `lstart` under the C locale on the Mac, kernel start ticks and boot ID on
Linux). Only a host's socket path is kept: no child's or other process's command line reaches a receipt, and a failed
process scan keeps its exit status, byte count and bounded stderr, never its output. A process-table line that does not
parse is skipped and counted. At the installer pair's `old-sessions` the sample is refused until that attempt has
observed the side's one captured session, and requires exactly one host with one live child; anything else closes the
gate. Elsewhere the sample is a plain diagnostic. A comparison that depends on a receipt (the old-session checks'
baseline, a bonus continuity milestone) refuses a missing or changed one, so it cannot pass. `host_survival` and
`remote_host_survival` run once per attempt, before the old session is touched, and take their own samples: they report
whether the session, its host and that host's child survived. `old_session_after` and `remote_old_session_after` take
the final sample and are refused until the comparison ran. The tester's import refuses an old-session pass that
contradicts them; see BRICK-TEST.md, "Perform the product checks".

`guest_ui.py` exposes single structured app actions through the official native provider; executable JavaScript is not
offered to the model. Restart is a separate lifecycle action: one native click, independent observation of the running
candidate process, then native rebinding. It never combines the click with a read of the disappearing old app, retries
the click, or binds Farhelm while its process is absent. Returned UI state and images are unchanged provider output.

Exact text uses the native provider's `paste`, which restores the guest clipboard afterward. Native `typeText` dropped
characters in the feedback message during validation, so the structured tool does not offer it. Verify the complete
reactive field value before submitting; successful input delivery is not inferred from the tool's exit. Host clipboard
sharing stays disabled.

The GPUI launcher's AX tree can include Initial prompt while that field is below its visible viewport. One RC test
clicked that AX index and the provider refused with `cannotClickOffscreenElement`, ending the attempt after the remote
supervisor had already upgraded. Inspect a native screenshot and scroll controls into view before clicking. For the
remote-agent check, leave Initial prompt blank, launch the agent, then type its test prompt in the visible terminal.
Retain the failed attempt and use a new run; never replay its completed remote update to recover the failed click.

P0 native readiness uses a normal Finder file window and its Search field. Inspect AX first, create a file window when
only Desktop exists, and dismiss any menu with its actual Cancel secondary action before requesting images. Escape alone
left Help open in one retained readiness failure, and opening Go to Folder over that menu made the native provider
refuse its screenshot. This is a fixture failure before Farhelm installation, not a product result.

Each task includes its complete acceptance contract, including P2's literal feedback message and the selected bonus
stage. The tester does not browse staged recipes or evidence directories through Finder to discover its instructions.
Bonus conversation passes require an independently recorded captured conversation identity as well as the actual reply.

Window-drag also uses `window_geometry.swift`, a read-only query of the guest's public window-server API. The installed
guest Swift toolchain runs it for explicit owned process IDs; it exports frame, window identity and display geometry
without titles, images or input. `window_geometry.py` pins the owned window/process and calibrates coordinates against
the actual native image dimensions. A display's pixel counts alone are not that calibration. `window_frame` records each
measurement and its checked command in one bounded aggregate receipt. The acceptance gate requires the ten image states,
both same-size moves, both zoom/restores and unchanged geometry throughout the control interactions. Optional
`finder_frame` supplies the same read-only measurement for the native gesture-delivery oracle. Ambiguous windows,
replacement identity or unavailable geometry stop the attempt; no gesture requirement is waived.

A successful AX-plus-screenshot request can return only a menu's accessibility text. Preserve that observation and clear
its image association; it is neither a capture nor a tool failure. The tester dismisses the menu normally before
requesting an acceptance image. Frame-only measurements still count for stationary-control checks, so a missing image
cannot hide transient window movement or borrow an earlier screenshot's calibration.

Use Finder to diagnose a gesture that has no effect during the window check. Ordinary fixture readiness checks
screenshots, clicks and exact text. With the native provider bundled in desktop build `26.1013.31256` (`@oai/sky`
0.7.8), held drags returned success but moved neither Farhelm nor an ordinary Finder window, including after Bring All
to Front. Folder double-click navigation did work. The independent frame query distinguishes that missing delivery from
a Farhelm drag failure. Revalidate a different runtime rather than assuming these gestures work because clicks and text
do; do not substitute direct OS input or host Tart gestures for acceptance.

On a macOS 27.3 guest the preflight search window was still open. Opening Recents left two ordinary Finder
windows, so `finder_frame` refused to choose one. After closing Recents the drag returned `noWindowsAvailable`.
Reuse the search window and bind Finder again after closing any redundant test window. In a separate diagnostic
with a fresh binding and one Finder window, a drag 150 pixels right and 100 down returned success. The measured
frame stayed at (500, 152), 920 × 436. Rebinding alone did not establish gesture delivery. This leaves the
Farhelm drag check unresolved.

Separate fixture diagnostics also reproduced the stationary Finder window with desktop `26.1111.21308`, `@oai/sky`
0.7.21 and native helper `26.1111.1001923`, after verifying the official app's strict signature, normally quitting the
old app, observing its helper exit, and launching the replacement. Merely opening another copy first reused the old
running app and helper; that was not a runtime replacement. Halving the image coordinates did not restore window motion
either. Do not repeat either change as a known fix: retain independent frame measurements and establish a new reason for
expecting a different outcome. The native backend's cause remains unproved.

The staged `fixture_probe.py` performs read-only cleanliness inspection in the GUI Mac and its pinned Linux or Mac peer.
Use its recorded helper path and SSH alias from the task context; it writes one private receipt. Do not replace it with
guessed source paths or ad hoc service probes. An empty systemd listing can exit 1 on a clean guest; the helper accepts
only that exact no-output case after positive manager readiness, retaining other failures as unavailable evidence.

- `control exec mac -- /bin/sh -c '<guest command>'` runs a bounded command in the owned guest. Arguments are journaled;
  keep secrets out of them and save private output inside a named guest evidence directory.
- For stdin, put the option **before the role**: `control exec --stdin mac -- /opt/homebrew/bin/python3 - < script.py`.
  `exec` treats everything after the role as the guest command, so later controller options become command arguments.
- The default timeout is 300 seconds; `control exec --timeout 60 linux -- <command>` makes a narrower limit explicit.

Before the previous app's first launch, create its guest-local `~/.local/state/farhelm/desktop-client.json` only when no
Farhelm state exists. Set `install_updates_automatically` to `false`. Verify the setting and old installed version
before seeding state and again before selecting the update path. The installed record contains the previous version
without the tag's `v`. For an existing fixture, preserve the file's other fields; never overwrite real state to force a
test premise.

Inside the Mac guest, launch the ordinary installed bundle with:

```sh
open -n --stdout "$guest_evidence/launch.stdout" --stderr "$guest_evidence/launch.stderr" "$HOME/Applications/Farhelm.app"
```

Both releases exercised the real logged-in GUI session and retained the first launch's stderr, including old updater
activity. A release whose app starts its supervisor detached writes the supervisor's diagnostics to
`~/.local/state/farhelm/supervisor.log` instead of `launch.stderr`; collect that file as well. For ordinary updates, use
**? → check for updates**, then select the changed version readout and its **restart to update** item. Its helper's
candidate relaunch had stderr routed to `/dev/null` on the exercised guest; report that diagnostic gap. Do not manually
launch the candidate to conceal a failed helper. A later deliberate quit and reopen may use the verified launch command
with new evidence filenames.

Native override forwarding remains unverified until an installed stable release carries the override. Check its source
at the actual old tag and follow RECIPE.md's path selection. A successful ordinary updater run proves neither forwarding
nor removal of a staged-candidate override.

## Computer use and continuity

Use the Tart binding and focus checks for Skydive. The input workarounds below describe fixture setup and prior
diagnostics. Never add unassigned commands to a running sequence. Guest-native binds apps directly inside the guest.
Keep shared clipboard disabled in either mode.

For Skydive's floating panel, press the center without modifiers for about 200 ms and release in place. On
v0.48.0-rc.11, **upgrade** and **Use Terminal** gave no visible response after **seed**. The operator stopped.
The coordinator checked the saved sequence twice. Both times the last success was the seed and nothing was in
flight. In the assigned recovery a deliberate center press moved the panel to the opposite corner, then after
two seconds another such press on **Use Terminal** handed control back. This doesn't establish why the earlier
clicks went unanswered or which part of the recovery mattered.

An unchanged panel still means stop and report. Never assume a click was lost. Moving the panel proves only
that it moved. Switch to Terminal only on an assigned handover at a known idle boundary and require
`TERMINAL READY` with the expected next command before continuing. Never repeat a possibly accepted action.

Bind computer use to Tart's **specific Mac clone window**, checking its title before every interaction. Its
accessibility tree describes the host window, not guest controls. Use screenshots for guest controls and verify each
submission. Bring-up proved guest clicks, keyboard input and screenshot export. Permissions needed by the guest screen
agent and apps require the maintainer's approval; never transfer a guest approval to host permissions.

Check leftover brick-test pairs before starting a new one, following BRICK-TEST.md's startup reconciliation procedure.
Separate Tart processes share the same application identity; binding by bundle ID or app path can select an earlier
guest even after the intended window is brought forward. This was resolved by cleanly shutting down the abandoned
earlier pair, preserving its disks and evidence, then resetting computer use and binding to the remaining Mac clone.
Verify the returned window title before product setup. Do not shut down another active operator's pair to obtain GUI
access, and do not treat foreground placement as proof that the tool selected that guest.

If computer use returns `noWindowsAvailable` or `cgWindowNotFound`, inspect the coordinator status and live Tart state
before doing anything to the guests. In one run, both owned guests were still running and command-ready even though
binding by bundle ID, installed app path and display name, and a clean computer-use reset, could not recover the Mac
window. Those errors alone do not prove a guest or Farhelm crash. Keep the foreground owner alive and ask the maintainer
to restore access to the visible Mac clone window; its cause and a reliable recovery were not established. Do not
restart guests, start duplicate Tart owners or substitute host Farhelm to get past the missing GUI prerequisite.

Text delivery was inconsistent: `typeText` could display text without committing a reactive guest form value. Physical
`pressKey` character events worked in the launcher, including its host search and command field. Verify complete text
before submission. Native destination-menu selection and modifier shortcuts were unreliable; supported host search
worked. Wheel scrolling did not move the guest dialog, while dragging its visible scrollbar did. These are measured
input limitations; their cause was not isolated as a product defect.

In a later release test, rapid physical key sequences also dropped characters. Per-character `pressKey` with
`durationMs: 100` delivered the complete SSH alias. For replacing a field, triple-click with `durationMs: 100`, inspect
the actual selection highlight in a separate screenshot, then type; a click attempt alone did not establish selection.
Modifier chords were received without their modifier: `super+a` inserted `a`, and both a `colon` key name and explicit
Shift-semicolon chords inserted `;`. Do not submit `tl;` as a template search or assume select-all worked. The tool
refuses standalone modifier presses, so trying to hold Shift in a separate call is not a supported fallback.

The verified workaround for exact text, including punctuation, is the guest's own clipboard and keyboard navigation of
its native Edit menu. Prepare the text through the journaled controller, for example:

```sh
control exec mac -- /bin/sh -c 'printf %s "tl:example" | /usr/bin/pbcopy'
```

Focus the intended guest field; for replacement, verify its selection highlight first. Click the **guest** Edit menu
through computer use, then use `Down` with `durationMs: 100` until **Paste** is visibly highlighted, and press Return
with the same duration. In the exercised Farhelm menu, five Down presses from the newly opened menu selected Paste;
inspect the actual menu rather than assuming that count applies elsewhere. Direct mouse clicks on native guest menu
items, including a continuous drag, dismissed the menu and reached the underlying window instead. Arrow navigation and
Return pasted the exact `tl:` query and produced the expected template match. `pbcopy` needed no sudo or bootstrap
context change; such a change did not solve the mouse-menu issue. Keep the coordinator's `--no-clipboard` isolation and
the host clipboard untouched. Verify the full text and reactive form result before submitting. Record newly verified
workarounds here and in `releasing/mac-vm-test/BRICK-TEST.md`, "Release brick tests", as they are found.

For terminal-file downloads, first clear any terminal selection with an explicit single click in blank terminal space.
Click the path with `clickCount: 1`, inspect the hover's ready metadata, then click the ready link with `clickCount: 1`
again (a different point within the same path worked). An earlier repeated click selected text instead; Farhelm
correctly refused to download that selection gesture. Require both the actual saved-file message and an independent
check of the resulting file's bytes, not just the hover tooltip.

A copied Codex login can become stale when shared refresh tokens rotate. File presence and `codex login status` do not
prove that a genuine conversation can run; a sign-in request or `refresh_token_reused` is a fixture-authentication
failure. Keep credential contents out of diagnostics and evidence. Reusable bases must remain credential-free. The named
authorized file enters working clones before testing; any later authentication failure stops the run as a harness
failure. Diagnose and repair setup separately, without mid-test refresh or session replacement. Never export
authentication stores or log out a clone to clean it up. Do not infer credential-copy permission from a brick-test
request alone. A dedicated test login is preferable when available. Standing consent authorizes the copy, not a
guarantee that the vendor accepts concurrent use.

Install `continuity.py` inside Linux before freezing the base or copy it into the owned working clone. Launch this as
Farhelm's **plain command**, with agent type none:

```sh
python3 /path/to/continuity.py run /path/to/private-counter-directory
```

The workload exclusively creates its identity/counter files and never restarts itself. Observe through independent SSH:

```sh
python3 /path/to/continuity.py observe /path/to/private-counter-directory
python3 /path/to/continuity.py observe /path/to/private-counter-directory --before /path/to/earlier-observation.json
```

Save stdout as each observation receipt. `--before` requires unchanged PID, kernel start ticks and Linux boot ID plus a
larger counter. Compare the connected candidate remote supervisor's sample with the last sample before the app relaunch,
then take another pair across quit and reopen. A terminal replay alone is insufficient. Stopped and replaced process
tests exercise the oracle's refusal paths. Keep the guest and workload running throughout the check.

## Signed inputs, evidence and cleanup

Inside a Mac guest checkout with the previous tag available and minisign on PATH, run:

```sh
python3 -B releasing/mac-vm-test/verify_release.py --previous "$previous" --version "$candidate" --output "$verification_directory"
```

The fresh output directory retains bounded version-path downloads, signature, checksums, installer and a receipt. It
verifies against the previous tag's compiled key ring, exact trusted version comment and signed installer checksum. It
does not install anything or replace the old updater's own verification. Keep its source checkout and scratch evidence
out of the frozen clean base after exporting them.

- Save actual native CUA-returned PNG/JPEG evidence and command/service output in explicit guest evidence directories.
  Do not collect home directories, credentials or session-token database columns.
- `control collect mac "$mac_guest_evidence" mac-evidence` and the Linux equivalent stream private tar archives to the
  run directory, bounded to 128 MiB and 60 seconds. Existing labels are refused; failed partial exports are retained.
- Inspect archive contents and actual required evidence before teardown. macOS tar may include AppleDouble `._*`
  metadata; distinguish those from the actual PNGs. A completed copy alone is insufficient evidence of a passing check.
- `control shutdown mac` and `control shutdown linux` request clean guest shutdown and require live stopped Tart state.
  macOS can close the execution transport before replying; the failed command stays journaled, and only independent
  stopped state satisfies shutdown. A running guest is retained for diagnosis; there is no forced-stop fallback.
- After verified export, `control delete mac` and `control delete linux` require unchanged ownership and stopped state,
  then verify absence. They cannot delete bases, other runs or pre-existing VMs. For brick tests use the coordinator's
  cleanup command so it also records the pair's release. Delete failed and incomplete pairs after investigation per
  BRICK-TEST.md, "Record evidence and finish", even when the run ends early.

Keep the manifest, journal, archive hashes and explicit evidence directory for later cleanup. Working clones contain
real credentials; reusable bases must contain none. Never publish either or export raw evidence to GitHub. Set a
disk/free-space budget with the maintainer during setup.

## Harness validation

The stdlib unittest suite injects command runners for lifecycle fences and runs real disposable Linux processes for
continuity. It changes no test-process environment variables. Run it through the repository's recorder inside a guest
source checkout, including the `scripts/` dependencies:

```sh
python3 -B scripts/record-test-run.py --kind development --selection 'portable Tart harness' --concurrency 'one unittest process' --timeout 30 --output-root "$guest_test_evidence" -- python3 -B -m unittest discover -s releasing/mac-vm-test -p 'test_*.py' -v
```

The historical 27-test suite passed on real Linux during bring-up; profile/coordinator tests extend that suite. Linux
process tests skip on macOS, so a Mac-only run cannot claim those tests ran. BRICK-TEST documents a separate
command-only real-guest smoke for coordinator changes. Guest product checks still need the actual native bundle and GUI
flow described in RECIPE.md.

Geometry unit tests cover frame identity, image calibration and rejected gesture traces. Validate the native API
separately in an owned disposable guest with its installed SDK: type-check the staged Swift file, then execute a
read-only query for the actual app process. The full native window check remains necessary to prove gesture delivery and
product behavior; a successful metadata query alone proves neither.
