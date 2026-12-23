"""Host-side wiring for an independent, unattended guest-native test driver.

The host owns credentials, Tart lifecycle and retained evidence; the guest owns
product commands and UI. No function here drives a host window or grants a
guest permission. Setup readiness is explicit, and a permission pause after
that boundary fails the automation rather than asking an operator to continue.
"""

import json
import os
from pathlib import Path
import re
import stat
import subprocess
import uuid
from urllib.parse import urlparse

from control import Refused
from guest_tester import request
from checkpoint_contract import (announcements_instructions, remote_host_instructions,
                                 update_instructions, window_instructions)


HERE = Path(__file__).resolve().parent


class Unavailable(Refused):
    """A declared product check cannot run on this release path or substrate."""


class CheckStopped(Refused):
    """A valid guest observation stopped the sequence and was already recorded."""


class CleanupPending(Refused):
    """Guest termination was not acknowledged; retain the active cleanup fence."""


def private_json(path):
    """Read a small operator-owned record without admitting public or redirected files."""
    path = Path(path)
    if path.is_symlink() or not path.is_file() or path.stat().st_mode & 0o077 or path.stat().st_size > 65536:
        raise Refused('setup record must be a private regular file <=64 KiB')
    return json.loads(path.read_text())


def require_setup(profile, feedback=False, *, native=True):
    """Check shared fixture consent even when the operator supplies the GUI.

These records are operator attestations, not cryptographic certificates. Their
base identities must match the profile, and runtime preflight still exercises
the actual clone. Credential-copy consent does not authorize P2's live feedback
send; that separate consent is required before any in-scope run starts.
Historical profiles remain usable for status and cleanup.
"""
    config = profile.values.get('guest_tester')
    if config is None:
        raise Refused('guest-native fixture setup required: configure profile format 2')
    authorization = private_json(config['authorization'])
    if (authorization.get('format') != 1 or authorization.get('approved') is not True
            or authorization.get('scope') != 'disposable-test-clones'
            or authorization.get('destinations') != ['mac', 'linux']
            or authorization.get('auth_source') != config['auth_source']):
        raise Refused('fixture setup lacks standing consent for this credential and both disposable roles')
    if feedback and authorization.get('feedback_send_approved') is not True:
        raise Unavailable('fixture setup lacks explicit consent for the fixed live P2 feedback send')
    receipt = private_json(config['fixture_receipt'])
    expected = {role: profile.values[role + '_base'] for role in ('mac', 'linux')}
    obligations = {'auth-not-in-bases', 'farhelm-clean', 'linux-codex-ready'}
    runtime_keys = {'codex', 'python'}
    # An external operator never invokes the guest's desktop automation
    # runtime. Model and effort are run settings in either mode.
    if native:
        obligations.update(('native-screenshot-click-type', 'native-after-reopen', 'clone-permission-carryover'))
        runtime_keys.add('desktop_app')
    attested_settings = receipt.get('settings')
    if (receipt.get('format') != 1 or receipt.get('bases') != expected
            or not isinstance(receipt.get('checks'), dict)
            or any(receipt['checks'].get(key) is not True for key in obligations)
            or not isinstance(attested_settings, dict)
            or any(attested_settings.get(key) != config['settings'][key] for key in runtime_keys)):
        raise Refused('fixture receipt is incomplete or names different bases/runtime')
    return config


def copy_credentials(control, config, roles=('mac', 'linux')):
    """Inject only the explicitly authorized file through stdin into owned working clones.

Prepared images must have no refreshed login. Therefore initial injection is a
prerequisite, not a reactive permission workaround. Neither argv nor journal
contains the bytes; a single immutable read feeds the requested approved roles.
The remote Mac executes a plain command and is outside this authorization.
"""
    if roles not in (('mac',), ('mac', 'linux')):
        raise Refused('credential copy is limited to the authorized Mac and Linux roles')
    source = Path(config['auth_source'])
    descriptor = os.open(source, os.O_RDONLY | os.O_NOFOLLOW)
    try:
        info = os.fstat(descriptor)
        if not stat.S_ISREG(info.st_mode) or info.st_mode & 0o077 or not 0 < info.st_size <= 1024 * 1024:
            raise Refused('authorized authentication source must be a bounded private regular file')
        with os.fdopen(descriptor, 'rb', closefd=False) as stream:
            content = stream.read(1024 * 1024 + 1)
        if len(content) > 1024 * 1024:
            raise Refused('authorized authentication source grew past its bound')
    finally:
        os.close(descriptor)
    script = ('from pathlib import Path; import os,sys; '
              'd=Path.home()/".codex"; '
              'assert not d.is_symlink(), "redirected auth directory"; '
              'd.mkdir(mode=0o700,exist_ok=True); '
              'p=d/"auth.json"; assert not p.exists() and not p.is_symlink(), "fixture contains authentication"; '
              'fd=os.open(p,os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600); '
              's=os.fdopen(fd,"wb"); s.write(sys.stdin.buffer.read()); s.flush(); os.fsync(s.fileno()); s.close(); '
              'assert p.stat().st_mode & 0o777 == 0o600')
    for role in roles:
        python = config['settings']['python'] if role == 'mac' else '/usr/bin/python3'
        control.mutate(['exec', '-i', control.owned(role), python, '-c', script],
                       'Inject authorized Codex authentication into this disposable guest only; stdin excluded.',
                       input=content, capture_output=True)


def source_url(source):
    """Use a public HTTPS checkout without passing host Git credentials into the guest."""
    value = source.git('remote', 'get-url', 'origin').strip()
    match = re.fullmatch(r'git@github\.com:([A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+)', value)
    if match:
        value = 'https://github.com/' + match[1]
    parsed = urlparse(value)
    if (parsed.scheme != 'https' or parsed.username or parsed.password or parsed.query or parsed.fragment
            or parsed.hostname != 'github.com' or not re.fullmatch(r'/[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+', parsed.path)):
        raise Refused('guest source checkout needs a credential-free public GitHub HTTPS origin')
    return value


# P1's old sessions show that an upgrading user's running agent sessions keep
# running across the upgrade and resume after Restart. The remembered word is
# asked for only after Restart, so a reply naming it shows the resumed
# conversation, not just any response.
def old_sessions_instructions(managed=True):
    """Have the installer pair's `old-sessions` start, on the previous release, the sessions P1 compares against.

Everything here runs before any candidate code, so a failure is an unavailable
P1 prerequisite rather than a product failure, and it never touches P0.
"""
    capture = ('''Call inspect_state and remote_inspect_state until each shows
exactly one session with a captured conversation (the old app offers Restart
only after capture). Then call terminal_hosts and remote_terminal_hosts: they
record each session's terminal host and child process identities. If either
returns status unavailable, report could-not-run with its detail.''' if managed else '''Require each conversation captured in Farhelm (the old app
offers Restart only after capture). Record both session and captured
conversation identities, and each session's terminal host and child process
identities (pid and start identity), in shared_state.json.''')
    versions = ('Call versions first and require the previous release still running. '
                if managed else 'First independently confirm the previous release still runs. ')
    return '''P1 carries one old agent session per host across the upgrade. ''' + versions + '''If it
does not, report could-not-run before starting any session. Still on the
previous release, through the old app's normal GUI launch ONE genuine Codex
session on local and ONE on the remote host, using the configured model at low effort, YOLO and
per-run trust where offered. In each send exactly: Remember the word bluebird.
What is 17 + 25? Answer in one short sentence. Require a separate actual answer
42 and completion. ''' + capture + '''
This runs on the previous release, before any candidate code: if a session
cannot be started or captured, report could-not-run, never fail.
Leave both sessions running: do not restart, stop or delete them; later
checkpoints use them. Do not update yet. No feedback yet.'''


def old_session_instructions(side, managed=True):
    """Give one host's old-session checkpoint its steps, with survival settled by the fixed samples rather than reading.

Whether the old session and its terminal host survived comes from the
`host_survival` comparison, which takes its own samples and must run before
the session is touched: after its Restart the terminal host is legitimately
replaced. The steps end with the final sample, so no path can stop short of
what the import requires. The post-upgrade question's answer (48) differs from
the one `old-sessions` asked for (42), so a frozen screen still showing the earlier answer
cannot read as a response.
"""
    survival = 'remote_host_survival' if side == 'remote' else 'host_survival'
    final = 'remote_old_session_after' if side == 'remote' else 'old_session_after'
    if managed:
        compare = f'''Call prior_receipts for the old-sessions facts. Before selecting the old
{side} session, call {survival} exactly once. It samples on its own and
reports survived: the same session and launch generation, still captured, in
the same terminal host with the same child. If survived is false, report fail
and stop, unless you already restarted or otherwise touched the old session
before this call: then report automation-failure, since the comparison no
longer describes the upgrade.'''
        last = f'''Finish by calling {final} after the resumed answer; it takes the final
sample the import checks.'''
        clicks = ', never brick_ui method restart'
    else:
        compare = f'''Read the old-sessions {side} session, conversation and terminal facts from
shared_state.json. Before touching the old session, independently compare its
launch generation and its terminal host's and child's process identities (pid
and start identity) with the old-sessions ones: any change is a fail (but
automation-failure if you touched the old session before comparing).'''
        last = '''Finish by retaining the old session's launch generation and the terminal
hosts present now, independently, after the resumed answer.'''
        clicks = ''
    return compare + f'''
Select the old {side} session from old-sessions. Any step below not working is
a fail. The rediscovered terminal must still show the earlier 17 + 25
answer. Send: What is 6 times 8? Answer with the number only. Require the old
agent's separate new answer 48.
Then the session must offer Restart (offering only Clone or Replace for this
captured conversation is a fail); use the session's ordinary Restart.
Handle an ordinary Restart confirmation only if offered. An idle agent
restarts directly; confirmation is required only while it is working. A direct
restart after the completed answer is expected, not a failure. Do not change
confirmation preferences or repeat a completed Restart to obtain a dialog.
It is the session's own action, not the app updater: use ordinary native clicks{clicks}.
The final sample checks that the session moved to one new terminal host with
the old one gone. Ask: Which word did I ask you to remember in my first
message? Answer with the word only. Require a separate actual reply naming
bluebird; never supply it.
''' + last + '''
Capture native images of the session after the restart and of the answers.'''


# The live feedback send is P2's own authorized checkpoint and cannot be
# recalled, yet the candidate's inline Welcome (like the older card) offers Send
# feedback while the main pane is empty. Both envelopes append this one sentence
# to the candidate's app-start and update-relaunch checkpoints, and the plain one
# to old-fixture too, so the guard cannot drift between them.
SEND_FEEDBACK_GUARD = 'Do not select Send feedback now or begin P2 early.'


def instructions(check_id, pass_id, update_path=None):
    """Keep the P0, P1 and P2 declared contracts distinct from bonus acceptance work.

Release metadata, source commits, paths and SSH alias are supplied separately.
The recipe remains authoritative for broader checks, and the guest retains its
small shared observation record so fresh tester turns need no huge transcript.
Bonus upgrades combine discovery and relaunch; P0 schedules them separately.
Most bonus checkpoints map onto RECIPE steps through the generic text below;
window-drag carries its own contract because its gestures, observation and
could-not-run boundary are too specific to leave to that mapping.
"""
    if check_id in ('remote-host-remove', 'remote-host-uninstall'):
        return remote_host_instructions(check_id, pass_id)
    if check_id == 'p2-announcements':
        return announcements_instructions()
    contracts = {
        'p2-feedback-send': '''This is the separately authorized P2 check after all runnable P0 checks passed.
Expected RC or dev updater discovery skips and P1 results do not block this check.
Require context feedback_authorized true before opening Send; otherwise report
could-not-run without sending. Read RECIPE.md's P2 contract. Through native CUA
send its exact two-paragraph brick-test message with this candidate tag to the
normal farhelm.io feedback service; leave contact blank. Verify the dialog names
the candidate version and desktop surface. Retain actual native images of the
filled dialog before Send and closed dialog after success (or failure state).
Pass only on observed successful closure; no command success receipt is needed.
Do not send another message or inspect the private inbox. A failed product send
is a P2 failure, independent from P0 and P1; finish this observation immediately.''',
        'artifact-verification': '''Clone the context source_url into source_checkout if absent, fetch the previous
tag, and require git rev-parse previous^{commit} equals previous_commit. From that
checkout run context verification_helper with previous, candidate and output
signed_inputs. Copy verification.json to this evidence directory and retain it.
Verify against the previous tag's compiled keys, never candidate/main keys. Do
not install Farhelm in this step.''',
        'fixture-clean': '''Run the supplied context fixture_probe with context guest_python:
--role mac --ssh-alias context.ssh.alias --output fixture-clean.json.
Use the absolute helper path and actual ssh.alias value from context, not the
field names as literal arguments.
It performs read-only Mac and pinned Linux inspection, including known product
paths, processes and service managers. Require exit0, clean true and exactly
one Mac and one Linux observation, both clean true; retain fixture-clean.json.
Do not write replacement probes or search source for cleanliness paths. The
helper handles systemd's expected empty no-match exit explicitly; an unknown
failure still stops. Dirty fixtures or helper/transport errors are could-not-run,
never a Farhelm product fail; an explicit OS/authentication refusal is
permission-block. Do not delete state to manufacture a clean premise.''',
        'install': '''Use signed_inputs/install.sh with FARHELM_VERSION=candidate and
FARHELM_INSTALL_SUMS_FILE=signed_inputs/SHA256SUMS. Retain exact installed CLI
version and installer output. Install only inside Mac; no services on host.''',
        'app-start': '''Launch the actual installed ~/Applications/Farhelm.app with guest open and named
stdout/stderr capture. Through native CUA require candidate app version, usable
session list and connected local supervisor at candidate. Retain native image
and independent installed/running version evidence. No remote provisioning,
conversation, templates, settings or other product checks in this fixture.''',
        # Guest-native CUA has proven screenshots, clicks and typing, but not
        # press-move-release drags or double-clicks. The Finder comparison keeps
        # an input gesture that never reaches the guest from reading as a
        # broken title bar; it can only downgrade a fail, never make a pass.
        'window-drag': '''Test the running candidate app window's title-bar band through native CUA.
Use the ordinary window; if it is fullscreen, report could-not-run. Select an
existing session if none is selected, so the main pane's top row of terminal
tabs and session actions exists; do not create one (none: could-not-run).
Read the window frame from native window bounds or from screenshots showing the
desktop around it; if neither shows it, report could-not-run.
Take exactly these ten native screenshots, S1 to S10, and no others, so the ten
most recent images the executor retains are all of them.
0. Start from an ordinary, unzoomed frame with room to move: if the window
fills the desktop, choose Window > Zoom in the menu bar once (it toggles
zoom); if it still fills the desktop, report could-not-run. Take S1.
1. Press on empty background of the sidebar's top bar (for example between the
wordmark and the version readout), move about 150 right and 100 down while
held, release. Require the window moved by that offset, size unchanged. Pick
other directions instead if those would push the window off the desktop. S2.
2. Repeat from empty background of the main pane's top row, away from tabs and
buttons, moving about 100 left and 50 up. Require the same. S3.
3. Double-click empty background of the sidebar's top bar. Require a zoomed,
clearly larger frame (S4). Then find empty top-band background again in the
zoomed window (its band may have moved) and double-click there; require the
frame from before this step (S5).
4. Repeat step 3 from empty background of the main pane's top row (S6 zoomed,
S7 restored).
5. Press on the agent tab, move about 120 right while held, release; then do
the same on the delete button. Require the frame unchanged both times:
a control never drags the window. Click the new-terminal button (+) after the tabs once to open a shell tab.
Click the agent tab and require it selected; click the shell tab and require it
selected (S8); click the agent tab and require it selected again. Then click
delete once and require its confirmation panel to open under the top row, with
the frame unchanged throughout (S9). Dismiss the panel with its own cancel
control without deleting anything, then close the shell tab with its own close
control, confirming that close if asked, so only the agent tab remains.
6. Press on the sidebar's settings gear, move about 120 right while held,
release; require the frame unchanged, since a control never drags the window.
Then click the gear once. Require the settings dialog to open with the frame
unchanged (S10), then close it with its own close control.
Use the native API's own drag and double-click as its documentation describes.
If it lacks either or refuses one, report could-not-run naming the operation.
Before reporting fail for a drag on band background that left the frame
unchanged, drag an ordinary
Finder window's title bar the same way; if Finder does not move either, the gesture is not reaching the guest:
could-not-run, not fail. Before reporting fail for a double-click that did not
zoom or restore, open a Finder window in icon view (View > as Icons) and
double-click an unselected folder icon (for example Documents in the home
folder); if the window does not navigate into it, the double-click is not
reaching the guest: could-not-run, not fail. (A Finder title bar is no oracle
for double-clicks: its action follows a user setting that may be off.) A frame that moved in step 5 or
6 is always a fail, and so is a control that did not open.
No command receipt is needed.''',
        'old-fixture': '''Install previous from its published version path, verifying its signature and
installer checksum with source-known keys. Disable automatic app updates in the
guest's desktop-client.json BEFORE first launch, only if no Farhelm state exists.
Launch the old installed app normally, verify previous app/local supervisor and
disabled auto updates. For every fixture except p0-updater-upgrade, provision
the pinned SSH Linux host through the old app's normal native Add host GUI and
require its old remote version. p0-updater-upgrade needs no remote product
setup. Start no session or conversation here. Retain native image and
command/version receipts.''',
        'update-discovery': '''Use the freshly selected context update_path. It must be ordinary or override;
manual cannot satisfy discovery. For override, normally quit the old app and
guest-open it with FARHELM_DESKTOP_UPDATE_LATEST=candidate, retaining the startup
announcement. Click the old app's actual Check for updates, then its offered
install action. Require discovery and installation of candidate, with actual
native evidence. Never run a manual installer to conceal failed discovery.''',
        'update-relaunch': '''For manual path only, run the verified candidate installer while the old app
runs, setting BOTH FARHELM_VERSION and FARHELM_INSTALL_SUMS_FILE. In all paths
wait on the old app's real Restart to update offer, click it and require the
candidate app to return usable. Do NOT open the candidate manually if its helper
fails. An old app that runs its supervisor detached leaves it running when it
quits; the candidate replaces it on first launch, so wait for the connected
candidate local supervisor. For override path prove startup forwarding and removal after relaunch
using the public latest observation and fresh native update-control text naming
the exact latest release (accessibility text or visible tooltip); report an
indistinguishable endpoint as a gap. Retain native image and version/command
receipts. Do not require the remote supervisor upgraded in this checkpoint.''',
        'old-sessions': old_sessions_instructions(managed=False),
        'local-supervisor-upgrade': '''Require the connected candidate local supervisor in the native
Farhelm UI; the candidate's relaunch normally upgrades it automatically. Use
local Update only if the product offers it. Retain a native image and
independent installed and running candidate version evidence. Launch no
session here and leave the old local session untouched.''',
        'remote-supervisor-upgrade': '''Observe the candidate's automatic remote update without clicking
Update; it may already have finished during relaunch. Require the formerly old
remote supervisor connected at candidate in the native UI, and independently
verify the candidate remote binary and its running systemd user service over
pinned SSH. Retain a native image plus remote version/service evidence. Launch
no session here and leave the old remote session untouched.''',
        'local-supervisor-agent': '''The candidate local supervisor's upgrade was established by
local-supervisor-upgrade; require it still connected. Through
native Farhelm GUI launch ONE genuine Codex session on local with the configured model,
low effort, yolo, per-run trust true. Send: What is 17 + 25? Explain in one short
sentence. Require separate actual answer 42 with sensible explanation, terminal
responsiveness and idle/completion. Retain native image and candidate running
version evidence. Leave the old session untouched. No settings/template
prerequisites.''',
        'remote-supervisor-agent': '''The candidate remote supervisor's upgrade was established by
remote-supervisor-upgrade; require it still connected at candidate and its
systemd user service running over pinned SSH. Launch ONE genuine Codex session through Farhelm on that remote
host with the configured model at low effort and yolo/trust true where supported. Send: What is 17 +
25? Explain in one short sentence. Require actual answer 42, explanation,
responsive terminal and completion. A plain command is insufficient. Retain
native image plus remote version/service evidence. Leave the old remote
session untouched. Leave this new session running: the remote host Remove and
Uninstall checks carry it.''',
        'local-old-session': old_session_instructions('local', managed=False),
        'remote-old-session': old_session_instructions('remote', managed=False),
        'native-preflight': '''Before any Farhelm installation or product testing, use real native CUA to
bind Finder, obtain actual native screenshot/AX, and perform an ordinary Finder
click and nonsecret text-entry operation. Require all native operations usable
with NO OS/CUA/login/setup prompts. Retain a real returned native image plus a
small command receipt proving virtualized Mac and runtime versions. Through
pinned SSH verify Linux Codex is executable and its injected auth file is mode
0600 without reading/printing it. Do not create product state or grant anything.
Any prerequisite refusal is permission-block/automation failure, never a pass.''',
    }
    if check_id in contracts:
        text = contracts[check_id]
        # Auto updates are off in every old fixture. Bonus has no separate
        # discovery checkpoint, so it must initiate the selected native update
        # before waiting for Restart; P0 already completed that action earlier.
        if check_id == 'update-relaunch' and pass_id.startswith('upgrade-') and update_path in ('ordinary', 'override'):
            text = contracts['update-discovery'] + '\nThen complete the relaunch:\n' + text
        # Only a previous release can open the startup Welcome card (dismissed
        # with Got it) over the session UI. Candidates show Welcome inline in
        # the empty main pane, with no Welcome card to dismiss, so their
        # startup checkpoints must not send the tester looking for one. Older
        # baselines predate the card and newer ones postdate it, hence "if it
        # appears". SEND_FEEDBACK_GUARD stays on every startup checkpoint.
        if check_id == 'old-fixture':
            text += ('\nIf the ordinary welcome card appears, dismiss it with got it before testing the session UI. '
                     + SEND_FEEDBACK_GUARD)
        elif check_id in ('app-start', 'update-relaunch'):
            text += '\n' + SEND_FEEDBACK_GUARD
        return text
    return (f'Perform RECIPE.md checkpoint {check_id} for {pass_id}, and read its matching '
            'acceptance contract and the staged filled addendum.md. The context check_contracts '
            'contains all declared obligations; extra checks use the addendum\'s corresponding '
            'action, expected result and evidence contract. Missing instructions are could-not-run. '
            'Keep shared_state.json current with only explicit session, '
            'conversation, template, setting and continuity observations needed by later '
            'checkpoints; never save credentials. Preserve the original Linux process for '
            'continuity and retain independent before/after receipts as local files. '
            'Do not replace skipped or unavailable bonus checks with a pass.')


def managed_instructions(check_id, pass_id, update_path=None):
    """Assign commands to fixed operations and reserve product interactions for native CUA.

Explicit ordering matters at quit, install and relaunch boundaries. A stable
operation vocabulary replaces fresh model-written scripts without replacing
the GUI acceptance checks or weakening the historical upgrade obligations.
Product confirmations are conditional interactions: a direct Update now action
can complete without another dialog, while still requiring the same outcome.
Finder readiness establishes a normal file window before taking acceptance
images: a menu over the Desktop can leave screenshots unavailable even when
native input and ordinary window captures work.
"""
    # The candidate's startup checkpoints carry SEND_FEEDBACK_GUARD as in the
    # plain envelope: update-relaunch here, app-start after its contract below.
    # old-fixture keeps its own "No session or feedback yet".
    if check_id == 'update-relaunch':
        return update_instructions(check_id, pass_id, update_path) + '\n' + SEND_FEEDBACK_GUARD
    if check_id == 'update-discovery':
        return update_instructions(check_id, pass_id, update_path)
    if check_id in ('remote-host-remove', 'remote-host-uninstall'):
        return remote_host_instructions(check_id, pass_id)
    if check_id == 'p2-announcements':
        return announcements_instructions()
    contracts = {
        'native-preflight': '''Call brick_action prerequisites. Bind Finder and inspect fresh AX state before
requesting an image. Establish a normal file window using native File > New
Finder Window if only Desktop is present. If a menu is open, use its actual
Cancel secondary action and verify the standard file window returned before
requesting an image; Escape alone is not proof that the menu closed. Capture
the normal window, click its Search control and paste nonsecret text. Verify
the complete reactive field and capture the final native image. Do not open
Help or Go to Folder as input probes. No Farhelm product state, OS permissions
or authentication changes. This preflight does not require drag or double-click probes.''',
        'artifact-verification': 'Call brick_action verify_candidate. Require its verified release receipt.',
        'fixture-clean': 'Call brick_action fixture_clean. Require both roles clean; never repair residue.',
        'install': 'Call brick_action install_candidate. Require successful installer and exact candidate CLI version.',
        # Welcome follows the rule in instructions(): only old-fixture, the
        # previous release's first open, may meet a startup Welcome card, and
        # dismisses it only if present.
        'app-start': '''Call brick_action launch. Bind the installed Farhelm app through native CUA
and require candidate UI, usable session list and connected candidate local
supervisor. Call versions after observing that state.
No remote setup, conversations, templates or settings.''',
        'old-fixture': '''Call fixture_clean before installing anything; require both roles clean. Then call
verify_previous and install_previous; its helper disables automatic updates
before first launch. Call launch. Through native CUA dismiss welcome with got it
if present, verify previous app/local supervisor and automatic updates off.
Call versions.
For every fixture except p0-updater-upgrade, add context.ssh.alias through the
ordinary Add host GUI, accept its ordinary setup confirmation and require remote
connected at previous. Then call remote_version.''',
        'old-sessions': old_sessions_instructions(),
        'local-supervisor-upgrade': '''Require the connected candidate local supervisor through native UI; the
candidate's relaunch normally upgrades it automatically. Use local Update only
if offered. Call versions and require the candidate running. Launch no session
and leave the old local session from old-sessions untouched. Capture native
images.''',
        'remote-supervisor-upgrade': '''Observe the candidate's automatic remote update. It may already have finished
during relaunch or the local checks. Keep the settings as they are and leave
the manual Update actions untouched. Require the connected candidate remote
host through native UI, then call remote_version. Launch no session and leave
the old remote session from old-sessions untouched. Capture native images.''',
        'local-supervisor-agent': '''Call prior_receipts: local-supervisor-upgrade established the candidate local
supervisor. Require it still connected, using local Update only if offered.
Through Farhelm native GUI launch one genuine local Codex session with the configured
model at low effort, YOLO and per-run trust where offered. Send: What is 17 + 25? Explain
in one short sentence. Require a separate actual answer 42, sensible explanation,
responsive terminal and completion. Call versions. Leave the old session from
old-sessions untouched. Retain actual native images.''',
        'remote-supervisor-agent': '''Call prior_receipts: remote-supervisor-upgrade established the candidate remote
supervisor. Leave the manual Update actions untouched.
Require connected candidate remote, then call remote_version. Launch one genuine
remote Codex session with the configured model at low effort, YOLO and per-run trust where offered.
Leave the launcher's optional Initial prompt blank. Launch first, then enter the
prompt in the visible agent terminal; the initial-prompt field can be offscreen
even when present in AX. Scroll other launcher controls into view before clicking.
Send: What is 17 + 25? Explain in one short sentence. Require a separate actual
answer 42, explanation, responsive terminal and completion. Leave the old
remote session from old-sessions untouched. Leave this new session running: the
remote host Remove and Uninstall checks carry it. Capture native images.''',
        'local-old-session': old_session_instructions('local'),
        'remote-old-session': old_session_instructions('remote'),
        'remote-provision': '''Add context.ssh.alias through native Add host and its ordinary confirmation.
Require connected candidate remote and call remote_version. Capture native image.''',
        'codex-conversation': '''On the connected candidate local host, launch one genuine session for each
context.agents entry. For Codex use the configured model at low effort and per-launch YOLO
confirmation. Send a small prompt and require a separate meaningful answer,
responsive terminal and completion. Require a captured conversation in Farhelm,
not only terminal output. Call inspect_state until its session receipt records
the captured identity. Capture the actual conversation and host/session state.
Do not start the remote terminal or perform window gestures in this checkpoint.''',
        'remote-terminal': '''Call prior_receipts. Through Farhelm create a plain-command session on the pinned Linux host,
agent type none, running an interactive sh. Enter printf 'brick-remote-ready\\n';
uname -s in its terminal. Require separate command output brick-remote-ready
and Linux, followed by a responsive shell prompt. Capture native output and
the remote session/host identity. This is a terminal check, not an agent reply.''',
        'seed-state': '''Keep the previous app running with automatic updates off. Launch a genuine
local conversation for each context.agents entry. Ask it to remember the word
bluebird and explain 17 + 25; require an actual answer and captured conversation.
Save one launch template named brick-template using settings supported by this
previous release. Set the visible compact session-list checkbox on. Record the
session IDs, captured conversation IDs, template fields and compact setting
with inspect_state, plus native images of the conversation/template/setting.
Call versions and require the previous version still runs. Do not update yet.
The later resume check must recover bluebird from this captured conversation.''',
        'preserved-state': '''Call prior_receipts for the seed-state facts. Through native UI require the
original sessions, saved brick-template and compact setting remain accessible
after the app update. Compare inspect_state with the retained seed receipt:
same original session/captured identities, template present and compact on.
Inspect the template's meaningful fields through its ordinary UI. Honor only
the explicit per-feature loss accepted in context.addendum. Do not recreate
missing state, resume agents or update the remote host here. Capture evidence.''',
        'codex-resume': '''Call prior_receipts for the original session and captured conversation IDs.
Through the original Farhelm session's ordinary Restart action, resume that
captured conversation. This is an agent restart, not the app updater: use the
ordinary UI click, not brick_ui method restart. Ask which word you told it to
remember. Require a separate actual reply naming bluebird and a responsive
terminal. Do not start a fresh conversation or supply the answer in the prompt.
Call inspect_state to retain session, generation and captured-identity facts;
compare with the seed receipt. Capture the real resumed answer and session.''',
        'continuity-before': '''Call continuity_command and start its exact command as a Farhelm plain-command
session on the pinned Linux host, with agent type none. Call continuity_before
to establish original identity and advancing counters independently over SSH.''',
        'remote-update': '''Observe that the candidate's automatic remote update completed. It may have
finished during relaunch. Leave the manual Update actions untouched. Require
candidate remote connected and call remote_version. Call continuity_remote_after
to compare the live original process with the retained sample from before
candidate relaunch.''',
        'reopen': '''Call continuity_reopen_before, bind the running candidate, then call
brick_ui with target farhelm, method quit and args []. After the app exits,
call launch and bind the new candidate. Require usable candidate, both connected hosts, retained
sessions and responsiveness. Call versions, remote_version, inspect_state and
continuity_reopen_after. Capture final native image.''',
        'p2-feedback-send': '''Call prior_receipts. This is the separately approved P2 send after all runnable P0 checks passed.
Expected RC or dev updater discovery skips and P1 results do not block this check.
Require context.feedback_authorized true. Open the normal ? > send feedback
dialog. Use native paste for exactly this message, replacing vX.Y.Z only with
context.candidate:

[brick-test] vX.Y.Z

This is an automated release brick test checking that this release can send feedback; no action is needed.

Leave contact blank. Verify the entire reactive message, candidate version and
desktop app metadata. Capture a native image BEFORE Send. Press Send once;
require the dialog closes by itself without failure, and capture the closed
dialog/thanks state. Do not resend or inspect the private inbox. An actual send
failure is a P2 product failure, independent from P0 and P1. No recipe/file browsing.''',
        'addendum': '''Call prior_receipts and review this pass's observations against context.addendum.
Report actual coverage and any gaps for this pass only. Separately declared
extra-* checkpoints perform their own hands-on checks; do not claim a pending
one passed or perform it early here. Do not repeat P0, send feedback, or start
another upgrade. Capture final native state if this checkpoint declares GUI.''',
    }
    if check_id == 'old-fixture':
        # Old sessions get their own P1 checkpoint (`old-sessions`), so a
        # failed old-version agent turn cannot fail this P0 one; bonus upgrades
        # seed their own state later.
        return contracts[check_id] + ' No session or feedback yet.'
    if check_id == 'app-start':
        # The candidate's first open, with Welcome inline; see SEND_FEEDBACK_GUARD.
        return contracts[check_id] + '\n' + SEND_FEEDBACK_GUARD
    if check_id in contracts:
        return contracts[check_id]
    if check_id == 'window-drag':
        return window_instructions()
    if check_id.startswith('extra-'):
        return (f'Call prior_receipts. Perform only the extra check named {check_id} for {pass_id}, '
                'using its actions and expected result in context.addendum and context.check_contracts. '
                'Use native UI, inspect_state for applicable independent state facts, and actual native '
                'acceptance images. Do not repeat other recipe stages or send feedback.')
    raise ValueError('checkpoint has no explicit managed acceptance contract')


def stage(control, task, source_files):
    """Install a single exclusive executor/task tree by journaled stdin transfer.

The input contains public scripts and private noncredential context. Credentials
use a different explicitly authorized operation and cannot enter this bundle.
"""
    request(task)
    payload = json.dumps({'task': task, 'files': source_files}).encode()
    script = ('import json,sys,os; from pathlib import Path; os.umask(0o077); '
              'v=json.load(sys.stdin); t=v["task"]; '
              'd=Path.home()/"farhelm-brick-test"/t["run_id"]/t["pass_id"]/t["attempt"]; '
              'd.mkdir(mode=0o700,parents=True,exist_ok=False); '
              '(d/"task.json").write_text(json.dumps(t)); '
              '[(d/k).write_text(s) for k,s in v["files"].items()]; print(d)')
    result = control.mutate(['exec', '-i', control.owned('mac'), task['settings']['python'], '-c', script],
                            'Stage independent guest-native tester and one fresh checkpoint task; no credentials.',
                            input=payload, capture_output=True)
    return result.stdout.decode().strip()


def execute(control, task, source_files):
    """Run and export one attempt, retaining model/tool failures as failed observations.

The guest owns its child group deadline. Host Tart timeout is longer so ordinary
deadline cleanup can finish and produce diagnostics. Export never means pass:
the coordinator separately validates the structured result and native stream.
"""
    directory = stage(control, task, source_files)
    try:
        control.mutate(['exec', control.owned('mac'), task['settings']['python'],
                        directory + '/guest_tester.py', '--task', directory + '/task.json',
                        '--output', directory + '/output'],
                       'Run the guest-only tester; OS/CUA approval blocks fail this attempt.',
                       timeout=task['timeout_seconds'] + 30, capture_output=True)
    except subprocess.TimeoutExpired:
        cancel(control, task, directory)
    except subprocess.SubprocessError:
        # A nonzero guest exit is evidence to import, not permission to retry or
        # discard it. Missing export/summary remains an explicit harness failure.
        pass
    except BaseException:
        cancel(control, task, directory)
        raise
    label = 'tester-' + task['attempt']
    probe = ('import json;from pathlib import Path; '
             'p=Path(' + repr(directory) + ')/"executor-state.json"; '
             'print(p.read_text() if p.is_file() else "null")')
    try:
        observed = json.loads(control.command('exec', control.owned('mac'), task['settings']['python'],
                                              '-c', probe, capture_output=True, timeout=10).stdout)
        if observed != {'attempt': task['attempt'], 'phase': 'stopped'}:
            raise CleanupPending('guest tester termination was not acknowledged')
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        raise CleanupPending('guest tester termination observation failed') from error
    control.collect('mac', directory + '/output/export', label)
    return label


def cancel(control, task, directory):
    """Stop a remote attempt by its exclusive lease, never a remembered numeric PID.

The executor observes this marker while retaining its live Popen identity and
publishes stopped only after group cleanup. A missing acknowledgement leaves
the attempt failed and requires reconciliation; it cannot authorize a retry.
"""
    script = ('import json,time;from pathlib import Path; '
              'd=Path(' + repr(directory) + '); '
              '(d/"cancel.json").write_text(' + repr(json.dumps({'attempt': task['attempt']})) + '); '
              'deadline=time.monotonic()+20; p=d/"executor-state.json";\n'
              'while time.monotonic()<deadline:\n'
              ' if p.exists():\n'
              '  v=json.loads(p.read_text());\n'
              '  if v.get("attempt")==' + repr(task['attempt']) + ' and v.get("phase")=="stopped": break\n'
              ' time.sleep(0.1)\n'
              'else: raise RuntimeError("guest cancellation not acknowledged; reconcile before cleanup")')
    try:
        control.mutate(['exec', control.owned('mac'), task['settings']['python'], '-c', script],
                       'Cancel this exclusive guest attempt and await owned-child cleanup acknowledgement.',
                       capture_output=True, timeout=25)
    except (OSError, RuntimeError, subprocess.SubprocessError) as error:
        raise CleanupPending('guest cancellation was not acknowledged; retain cleanup fence') from error


def task_for(run, pass_id, check_id, context, timeout=1200):
    """Bind one checkpoint to a fresh model turn and a distinct retained attempt."""
    entry = run.selected(pass_id)
    gui = check_id == 'native-preflight' or entry['required'][check_id]['gui']
    attempt = str(uuid.uuid4())
    settings = run.profile.values['guest_tester']['settings']
    context = dict(context, verification_helper=context['pass_directory'] + '/' + attempt + '/verify_release.py',
                   fixture_probe=context['pass_directory'] + '/' + attempt + '/fixture_probe.py',
                   guest_python=settings['python'])
    build = managed_instructions if context.get('managed_operations') else instructions
    contract = build(check_id, pass_id, context.get('update_path'))
    if check_id == 'window-drag' and any(row['tester']['check_id'] == check_id
                                        for row in entry.get('readiness_retries', [])):
        contract += ('\nThe previous diagnostic opened Recents with super+n while the preflight '
                     'Searching “This Mac” window was still open. If the Finder comparison is needed '
                     'and these are still the only two Finder windows, close only the redundant '
                     'Recents window as directed above. Recheck the remaining Search window.')
    # Older releases may predate the model in their catalog. Their custom
    # model input lets the session still use the same explicit ID as the tester.
    if check_id in {'old-sessions', 'local-supervisor-agent', 'remote-supervisor-agent',
                    'codex-conversation', 'seed-state'}:
        contract += (f'\nWhen launching a genuine Codex session, select Codex and use the exact model '
                     f'{settings["model"]}. If it is absent from the catalog, enter and commit that '
                     'custom model ID in the model field. Verify the selected model before launch '
                     'and retain native evidence of the model reported by Codex. A fallback model '
                     'does not satisfy this check.')
    return request({'format': 1, 'attempt': attempt, 'run_id': run.data['run_id'],
                    'pass_id': pass_id, 'check_id': check_id, 'gui': gui, 'timeout_seconds': timeout,
                    'settings': settings, 'context': context, 'instructions': contract})
