"""Stage one operator assignment and collect its independently observed evidence.

The host owns guest identity and transfer. Only the staged sequence can
run an installer. Each run keeps its own acceptance and retention rules.
"""

import hashlib
import json
from pathlib import Path
import shlex
import time
import uuid

from guest_operations import installer_environment, write_json


ACTIONS = ('stage', 'inspect', 'export')
STAGED_FILES = ('trial_guest.py', 'guest_operations.py', 'guest_inference.py', 'guest_ui.py', 'checkpoint_contract.py',
                'window_geometry.py', 'fixture_probe.py', 'verify_release.py',
                'trial_commands.py', 'trial_monitor.py', 'update_path.py')
FORMAL_FILES = STAGED_FILES + ('skydive_commands.py', 'skydive_control.py', 'skydive_control.swift',
                               'continuity.py', 'window_geometry.swift')
FRESH = 'p0-fresh'
FRESH_PAIRS = (FRESH, 'fresh', 'p1-remote-mac')
INSTALLER = 'p0-installer-upgrade'
UPDATER = 'p0-updater-upgrade'


def install_command(directory, version, update, planned):
    """Bind the exact guest Terminal invocation to the verified files.

Only manual upgrades opt into the update-only path. Work inside a subshell
so changing directory for the short filenames doesn't affect the next task.
"""
    report = json.loads((directory / 'verification.json').read_text())
    if report['version'] != version or report['sha256sums_sha256'] != planned:
        raise RuntimeError('installer inputs differ from the verified release')
    for name, field in [('install.sh', 'installer_sha256'), ('SHA256SUMS', 'sha256sums_sha256')]:
        if hashlib.sha256((directory / name).read_bytes()).hexdigest() != report[field]:
            raise RuntimeError('verified installation inputs changed')
    env = installer_environment({}, version, directory / 'SHA256SUMS', update=update)
    argv = ['/usr/bin/env', '-u', 'FARHELM_INSTALL_EXPECT', '-u', 'FARHELM_INSTALL_SUMS_FILE']
    argv.extend(f'{key}={value}' for key, value in env.items())
    argv.extend(['/bin/sh', 'install.sh'])
    return f'(cd {shlex.quote(str(directory))} && {shlex.join(argv)} > install.log 2>&1 && echo installed)'


def require_versions(value, installed, supervisor=None):
    """Installed bytes, the currently running app and its supervisor can all differ."""
    expected = installed.removeprefix('v')
    if (value['installed'] != expected or value['bundle'] != expected
            or value.get('cli', {}).get('stdout', '').strip() != 'farhelm ' + expected):
        raise RuntimeError('installed marker, bundle and CLI must agree with the requested release')
    if supervisor and value['running_versions'] != [supervisor.removeprefix('v')]:
        raise RuntimeError('unexpected local supervisor version')


def wait_for_override(ops, facts, clock, pause):
    """Give the launched app time to say that the update override reached it.

The app counts as running as soon as its process and its supervisor are up,
but it looks up the login environment (up to 30 seconds) before it starts the
updater that writes this line. The log file itself can appear late too. Only
the log is read again, never the launch repeated. A timeout reports only that
the line is missing, because log text stays on the guest.
"""
    start = clock()
    while True:
        facts['logs'] = ops.perform('update_logs')
        found = any('FARHELM_DESKTOP_UPDATE_LATEST override is active' in line
                    for line in facts['logs'].get('lines', []))
        elapsed = clock() - start
        if found or elapsed >= 60:
            facts['wait_seconds'] = facts.get('wait_seconds', 0) + elapsed
            if not found:
                raise RuntimeError('missing override startup announcement')
            return
        pause(1)


def observe(ops, action, facts, *, clock=time.monotonic, pause=time.sleep):
    """Record observations before checking them so mismatches survive a failed handoff.

Use the existing fixed operations without their native tool protocol. The
guest sequence owns ordering and assigns a fresh evidence file to each observation.
Every action takes one reading, except that `override` waits for a log line.
"""
    from fixture_probe import require_clean_pair

    ctx = ops.context
    candidate, previous = ctx['candidate'], ctx['previous']
    pair = ops.task['pass_id']
    fresh = pair in FRESH_PAIRS
    historical = pair.startswith('upgrade-')
    manual = pair == INSTALLER or (historical and ctx['update_path'] == 'manual')
    initial = candidate if fresh else previous
    state = ops.home / '.local/state/farhelm'
    settings = state / 'desktop-client.json'
    signed = Path(ctx['signed_inputs'])
    first = signed if fresh else ops.pass_dir / 'old-signed-inputs'
    if action == 'stage':
        if pair == INSTALLER:
            ops.perform('prerequisites')
        ops.perform('fixture_clean')
        facts['clean'] = json.loads((ops.work / 'fixture-clean.json').read_text())
        peer = 'remote-mac' if pair == 'p1-remote-mac' else 'linux'
        require_clean_pair(facts['clean'], peer)
        # Even pairs without agent launches need the absolute path to the
        # wrappers. P2 reuses the installer pair's binding without a new clean probe.
        homes = {row['role']: row['home'] for row in facts['clean']['observations']}
        if homes['mac'] != str(ops.home) or not homes[peer].isprintable():
            raise RuntimeError('invalid guest home')
        facts['homes'] = {'local': homes['mac'], 'remote': homes[peer]}
        facts['candidate'] = ops.perform('verify_candidate')['verification']
        digest = facts['candidate']['sha256sums_sha256']
        if digest != ctx['digest']:
            raise RuntimeError('candidate checksums changed since planning')
        if not fresh:
            facts['previous'] = ops.perform('verify_previous')['verification']
            digest = facts['previous']['sha256sums_sha256']
        return install_command(first, initial, False, digest)

    versions = facts['versions'] = ops.version()
    pids = versions['desktop_pids']
    if action == 'installed' or (action == 'pending' and manual):
        log = (first if action == 'installed' else signed) / 'install.log'
        if log.is_symlink() or log.stat().st_size > 131072:
            raise RuntimeError('installer output redirected or too large')
        facts['installer_log_bytes'] = log.stat().st_size

    if action == 'installed':
        require_versions(versions, initial)
        if pids:
            raise RuntimeError('app started before installation was checked')
        if not fresh:
            # Starting the old app first can silently install the public default.
            # An existing state directory means the clean premise is already lost.
            state.mkdir(mode=0o700, parents=True, exist_ok=False)
            write_json(settings, {'install_updates_automatically': False})

    if not fresh and action in ('installed', 'launch', 'old-remote', 'override', 'upgrade', 'pending', 'select-update'):
        facts['automatic_updates'] = json.loads(settings.read_text()).get('install_updates_automatically')
        if facts['automatic_updates'] is not False:
            raise RuntimeError('old app must have automatic updates disabled')
    if action == 'installed':
        return

    if action in ('launch', 'override'):
        require_versions(versions, initial)
        if action == 'override' and ((pair != UPDATER and not historical) or ctx['update_path'] != 'override'):
            raise RuntimeError('only staged stable discovery can launch the override')
        facts['launch'] = ops.perform('launch_override' if action == 'override' else 'launch')
        running = facts['launch']['running']
        require_versions(running, initial, initial)
        if len(running['desktop_pids']) != 1:
            raise RuntimeError('ambiguous desktop instance')
        if action == 'override':
            wait_for_override(ops, facts, clock, pause)
        return

    if len(pids) != 1:
        raise RuntimeError('need a single running desktop')
    if action == 'select-update':
        from update_path import update_path

        require_versions(versions, previous, previous)
        latest = facts['latest'] = ops.perform('public_latest')['version']
        selected = update_path(candidate, latest, ctx['old_supports_override'])
        facts['update_path'] = 'manual' if pair == INSTALLER else selected
        return
    if action in ('old-remote', 'upgrade'):
        require_versions(versions, previous, previous)
        facts['remote'] = ops.perform('remote_version')
        if action == 'upgrade':
            if not manual or ctx['update_path'] != 'manual':
                raise RuntimeError('manual installation cannot substitute for discovery')
            return install_command(signed, candidate, True, ctx['digest'])
        return

    if action == 'pending':
        require_versions(versions, candidate, previous)
        facts['logs'] = ops.perform('update_logs')
        if pair == UPDATER or (historical and not manual):
            # A skipped update also logs "<version> is installed". Only the
            # completion line says who put the matching version on disk.
            targets = (candidate, candidate.removeprefix('v'))
            facts['updater_installed'] = any(
                line.endswith(f'updater: {tag} is installed; a restart finishes the update')
                for tag in targets for line in facts['logs'].get('lines', []))
            if not facts['updater_installed']:
                raise RuntimeError('missing evidence of updater activity')
        return
    # Restart and local supervisor upgrade are deliberately separate checks.
    require_versions(versions, candidate, None if action == 'restarted' else candidate)
    if action == 'restarted' and ctx['update_path'] == 'override':
        facts['latest'] = ops.perform('public_latest')
        if facts['latest']['version'] != ctx['latest_at_selection']:
            raise RuntimeError('public default changed since override selection')
    if action in ('remote', 'remote-agent'):
        facts['remote'] = ops.perform('remote_version')
    if action in ('local', 'remote', 'local-agent', 'remote-agent'):
        # The P0-only pair has no seeded conversations. Observe the empty
        # supervisor before launch so a stale session cannot count as a new
        # one. Capture and resume belong to the later continuity checks.
        side = action.split('-')[0]
        state = ops.perform('remote_inspect_state' if side == 'remote' else 'inspect_state')
        # sample_sessions treats an absent DB as empty. The baseline needs
        # a working database before it can establish absence of sessions.
        rows = facts['sessions'] = state['supervisor.db']['sessions']
        if 'old-sessions' in ctx.get('skydive', ()):
            # Even an unsuccessful P1 setup may have left a terminal.
            # Compare prelaunch and postlaunch identities in the formal gate.
            return
        if action.endswith('-agent'):
            if len(rows) != 1 or not rows[0].get('id'):
                raise RuntimeError('expected one new session on the selected host')
        elif rows:
            raise RuntimeError('unexpected session before the first agent launch')


def guest(payload):
    """Use the same bound task for every action, even across app restarts."""
    import trial_commands

    task = payload['task']
    root = Path.cwd()
    task['context'].update(pass_directory=str(root), signed_inputs=str(root / 'signed-inputs'),
                           source_checkout=str(root / 'source'))
    try:
        return trial_commands.transfer(task, payload['action'])
    except Exception as error:
        # Exceptions can include command output. Keep those details inside the guest.
        return dict(ok=False, error=type(error).__name__, action=payload['action'],
                    task_id=task['task_id'], run_id=task['run_id'], pass_id=task['pass_id'])


# The controller journals argv. Transfer source and private task data on stdin.
# Stage once per assignment. P2 must not overwrite the first batch's evidence.
BOOTSTRAP = """import base64, json, os, sys, zlib
from pathlib import Path
os.umask(0o077)
p = json.load(sys.stdin)
root = Path.home() / ('trial-' + p['task']['run_id'][:12])
if 'skydive' in p['task']['context']:
    root = Path.home() / ('skydive-' + p['task']['task_id'])
if (p['action'] in ('export', 'inspect') and not p['task'].get('issued', True)
        and not (root / 'sequence.lock').exists()):
    # Staging died before its first action, which takes this lock, and nobody
    # was given anything to run. There's no history to lose. Say so, or the
    # host could never close the assignment.
    record = {k: p['task'][k] for k in ('run_id', 'pass_id', 'task_id')}
    record.update(action=p['action'], ok=True, steps=[], monitor=dict(healthy=False, events=[], gaps=[]))
    print(json.dumps(record))
    sys.exit()
if p['action'] == 'stage':
    root.mkdir()
    files = json.loads(zlib.decompress(base64.b64decode(p['packed']))) if 'packed' in p else p['files']
    for name, source in files.items():
        (root / name).write_text(source)
    if p.get('inputs'):
        inputs = root / 'prefetched'
        inputs.mkdir()
        for name, value in p['inputs'].items():
            (inputs / name).write_bytes(base64.b64decode(value, validate=True))
os.chdir(root)
sys.path.insert(0, str(root))
from trial_guest import guest
print(json.dumps(guest(p)))
"""


def execute(run, pass_id, action):
    """Called under the workflow lock after the coordinator checks action order.

The guest chooses no host filenames. Send only the runner's fixed modules and
require a matching task on return before accepting the observation.

The run is saved right before the command is sent. A refusal up to that point
leaves no trace of a trial assignment, so it can be asked for again. From then
on the guest may have started, and only collection can resolve the assignment.
"""
    from brick_test import Source, pass_roles
    from control import Refused
    from guest_workflow import source_url

    entry = run.selected(pass_id)
    formal = run.skydive
    if ((not formal and run.data.get('kind') != 'operator-trial')
            or entry['phase'] != 'ready' or action not in ACTIONS):
        raise Refused('guest action requires a prepared operator pair')
    plan = run.data['plan']
    settings = run.profile.values['guest_tester']['settings']
    attempt = str(uuid.uuid4())
    label = 'skydive' if formal else 'trial'
    name = Path(pass_id) / f'{label}-{action}-{attempt}.json'
    # Bonus fresh shares the trust anchor with P0 fresh but has no upgrade settings.
    anchor = run.selected(FRESH) if pass_id == 'fresh' else entry
    context = dict(candidate=plan['candidate'], previous=entry['previous'], previous_commit=anchor['previous_commit'],
                   old_supports_override=anchor['old_supports_override'], digest=plan['sha256sums_sha256'],
                   update_path=entry['update_path'],
                   latest_at_selection=entry.get('latest_at_selection'))
    if formal:
        pending = entry['pending_task']
        context['skydive'] = pending['checks']
        if 'p2-feedback-send' in pending['checks']:
            context['desktop'] = entry['trial_desktop']
        if 'addendum' in pending['checks']:
            context['addendum'] = pending['addendum']
    task = dict(context=context, settings=settings, pass_id=pass_id, run_id=run.data['run_id'],
                task_id=entry['pending_task']['id'], issued='assignment' in entry['pending_task'])
    payload = dict(task=task, action=action)
    if action == 'stage':
        context['source_url'] = source_url(Source())
        if formal:
            from skydive_inputs import staged_files
            payload.update(staged_files(run, pass_id, pending['checks']))
        else:
            payload['files'] = {file: Path(__file__).with_name(file).read_text() for file in STAGED_FILES}
    control = run.pair(pass_id)
    with control.locked():
        if any(control.state(role)['State'] != 'running' for role in pass_roles(pass_id)):
            raise Refused('both operator guests must still be running')
        context['ssh'] = control.data['ssh']
        if context['ssh'] != entry['ssh']:
            raise Refused('operator SSH binding changed')
        command = ['exec', '-i', control.owned('mac'), settings['python'], '-B', '-c', BOOTSTRAP]
        run.save()
        result = control.mutate(command, f'{label} guest action {action}.', timeout=900 if action == 'stage' else 180,
                                capture_output=True, input=json.dumps(payload).encode())
    if len(result.stdout) > 512 * 1024:
        raise Refused('oversized guest observation')
    record = json.loads(result.stdout)
    if any(record.get(field) != task[field] for field in ('run_id', 'pass_id', 'task_id')):
        raise Refused('guest evidence belongs to another task')
    write_json(run.directory / name, record)
    if record.get('action') != action or (action != 'stage' and record.get('ok') is not True):
        raise Refused(f'guest check failed, inspect {name}')
    if action == 'stage' and record.get('ok') and 'homes' in record['observations']:
        entry['homes'] = record['observations']['homes']
    return {'evidence': str(name)}


def track_desktop(entry, action, identity):
    """Each deliberate relaunch must replace the process the last step verified.

    Selecting the test update source requires quitting and reopening the
    old app. That instance must then survive installation until Restart
    to update, even though the bundle and CLI already show the new version.
    """
    def process(sample):
        """Only PID and start time identify a process. Require both on each side of a relaunch."""
        if not isinstance(sample, dict):
            raise RuntimeError('missing desktop identity')
        pid, start = sample.get('pid'), sample.get('start')
        if type(pid) is not int or pid <= 0 or not isinstance(start, str) or not start.strip():
            raise RuntimeError('missing desktop identity')
        return {'pid': pid, 'start': start}

    current = process(identity)
    if action != 'launch':
        changed = current != process(entry.get('trial_desktop'))
        if changed != (action in ('override', 'restarted')):
            raise RuntimeError('unexpected desktop identity across installation or restart')
    entry['trial_desktop'] = current
