"""Run fixed P0 observations in the owned Mac between operator handoffs.

The host supplies the assignment, the guest runs the existing probes and the
host retains their answers. Nothing here can record a native checkpoint. In
particular, returning an installer command does not execute it.
"""

import hashlib
import json
from pathlib import Path
import shlex
import uuid

from guest_operations import Operations, installer_environment, write_json


ACTIONS = ('stage', 'installed', 'launch', 'old-remote', 'override', 'upgrade', 'pending',
           'restarted', 'local', 'remote', 'local-agent', 'remote-agent', 'inspect')
FRESH = 'p0-fresh'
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


def observe(ops, action, facts):
    """Record observations before checking them so mismatches survive a failed handoff.

Use the existing fixed operations without their native tool protocol. The
coordinator owns ordering and assigns a fresh evidence file to each observation.
"""
    from fixture_probe import require_clean_pair

    ctx = ops.context
    candidate, previous = ctx['candidate'], ctx['previous']
    pair = ops.task['pass_id']
    fresh = pair == FRESH
    initial = candidate if fresh else previous
    state = ops.home / '.local/state/farhelm'
    settings = state / 'desktop-client.json'
    signed = Path(ctx['signed_inputs'])
    first = signed if fresh else ops.pass_dir / 'old-signed-inputs'
    if action == 'stage':
        # Only the installer pair receives agent logins. The Linux check in
        # prerequisites requires an injected login, even before agent launch.
        if pair == INSTALLER:
            facts['prerequisites'] = ops.perform('prerequisites')
        ops.perform('fixture_clean')
        facts['clean'] = json.loads((ops.work / 'fixture-clean.json').read_text())
        require_clean_pair(facts['clean'])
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
    if action == 'inspect':
        facts['logs'] = ops.perform('update_logs')
        if ctx['update_path'] == 'override':
            facts['latest'] = ops.perform('public_latest')
        return

    if action == 'installed' or (action == 'pending' and pair == INSTALLER):
        log = (first if action == 'installed' else signed) / 'install.log'
        if log.is_symlink() or log.stat().st_size > 131072:
            raise RuntimeError('installer output redirected or too large')
        facts['installer_output'] = log.read_text(errors='replace')

    if action == 'installed':
        require_versions(versions, initial)
        if pids:
            raise RuntimeError('app started before installation was checked')
        if not fresh:
            # Starting the old app first can silently install the public default.
            # An existing state directory means the clean premise is already lost.
            state.mkdir(mode=0o700, parents=True, exist_ok=False)
            write_json(settings, {'install_updates_automatically': False})

    if not fresh and action in ('installed', 'launch', 'old-remote', 'override', 'upgrade', 'pending'):
        facts['automatic_updates'] = json.loads(settings.read_text()).get('install_updates_automatically')
        if facts['automatic_updates'] is not False:
            raise RuntimeError('old app must have automatic updates disabled')
    if action == 'installed':
        return

    if action in ('launch', 'override'):
        require_versions(versions, initial)
        if action == 'override' and (pair != UPDATER or ctx['update_path'] != 'override'):
            raise RuntimeError('only staged stable discovery can launch the override')
        facts['launch'] = ops.perform('launch_override' if action == 'override' else 'launch')
        running = facts['launch']['running']
        require_versions(running, initial, initial)
        if len(running['desktop_pids']) != 1:
            raise RuntimeError('ambiguous desktop instance')
        if action == 'override':
            facts['logs'] = ops.perform('update_logs')
            if not any('FARHELM_DESKTOP_UPDATE_LATEST override is active' in line
                       for line in facts['logs'].get('lines', [])):
                raise RuntimeError('missing override startup announcement')
        return

    if len(pids) != 1:
        raise RuntimeError('need a single running desktop')
    if action in ('old-remote', 'upgrade'):
        require_versions(versions, previous, previous)
        facts['remote'] = ops.perform('remote_version')
        if action == 'upgrade':
            if pair != INSTALLER or ctx['update_path'] != 'manual':
                raise RuntimeError('manual installation cannot substitute for discovery')
            return install_command(signed, candidate, True, ctx['digest'])
        return

    if action == 'pending':
        require_versions(versions, candidate, previous)
        facts['logs'] = ops.perform('update_logs')
        if pair == UPDATER and not facts['logs'].get('lines'):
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
        rows = facts['sessions'] = ops.sample_sessions(side)
        if action.endswith('-agent'):
            if len(rows) != 1 or not rows[0].get('id'):
                raise RuntimeError('expected one new session on the selected host')
        elif rows:
            raise RuntimeError('unexpected session before the first agent launch')


def guest(payload):
    """Run inside the Mac only. Each observation gets its own managed output tree."""
    task = payload['task']
    ctx = task['context']
    root = Path.cwd()
    ctx.update(pass_directory=str(root), signed_inputs=str(root / 'signed-inputs'),
               source_checkout=str(root / 'source'))
    output = root / payload['attempt'] / 'output'
    (output / 'work').mkdir(parents=True)
    facts = {}
    try:
        command = observe(Operations(task, output), payload['action'], facts)
        return dict(ok=True, observations=facts, command=command)
    except Exception as error:
        return dict(ok=False, observations=facts, error=str(error)[:2000])


# The controller journals argv. Transfer source and private task data on stdin.
# Stage exactly once in a new directory, then reuse that code for this pair.
BOOTSTRAP = """import json, os, sys
from pathlib import Path
os.umask(0o077)
p = json.load(sys.stdin)
root = Path.home() / ('trial-' + p['task']['run_id'][:12])
if p['action'] == 'stage':
    root.mkdir()
    for name, source in p['files'].items():
        (root / name).write_text(source)
os.chdir(root)
sys.path.insert(0, str(root))
from trial_guest import guest
print(json.dumps(guest(p)))
"""


def execute(run, pass_id, action):
    """Called under the trial lock after the coordinator checks action order.

Persist the desktop identity on the host. Reinstalling the bundle changes
the CLI immediately, even when Restart to update has done nothing.
"""
    from brick_test import Source
    from control import Refused
    from guest_workflow import source_url

    entry = run.selected(pass_id)
    if run.data.get('kind') != 'operator-trial' or entry['phase'] != 'ready' or action not in ACTIONS:
        raise Refused('guest action requires a prepared trial pair')
    check = {'stage': 'old-fixture', 'launch': 'app-start' if pass_id == FRESH else 'old-fixture',
             'old-remote': 'old-fixture', 'upgrade': 'old-fixture', 'override': 'update-discovery',
             'remote': 'remote-supervisor-upgrade', 'remote-agent': 'remote-supervisor-agent'}.get(action, action)
    plan = run.data['plan']
    settings = run.profile.values['guest_tester']['settings']
    attempt = str(uuid.uuid4())
    name = Path(pass_id) / f'trial-{action}-{attempt}.json'
    context = dict(candidate=plan['candidate'], previous=entry['previous'], previous_commit=entry['previous_commit'],
                   digest=plan['sha256sums_sha256'], update_path=entry['update_path'],
                   latest_at_selection=entry.get('latest_at_selection'))
    task = dict(context=context, settings=settings, check_id=check, pass_id=pass_id, run_id=run.data['run_id'])
    payload = dict(task=task, action=action, attempt=attempt)
    if action == 'stage':
        context['source_url'] = source_url(Source())
        payload['files'] = {file: Path(__file__).with_name(file).read_text() for file in
                            ('trial_guest.py', 'guest_operations.py', 'guest_ui.py', 'checkpoint_contract.py',
                             'window_geometry.py', 'fixture_probe.py', 'verify_release.py')}
    control = run.pair(pass_id)
    with control.locked():
        if any(control.state(role)['State'] != 'running' for role in ('mac', 'linux')):
            raise Refused('both trial guests must still be running')
        context['ssh'] = control.data['ssh']
        result = control.mutate(['exec', '-i', control.owned('mac'), settings['python'], '-B', '-c', BOOTSTRAP],
                                f'Trial guest action {action}.', timeout=900 if action == 'stage' else 180,
                                capture_output=True, input=json.dumps(payload).encode())
    if len(result.stdout) > 512 * 1024:
        raise Refused('oversized trial observation')
    record = dict(json.loads(result.stdout), run_id=task['run_id'], pass_id=pass_id, action=action)
    if record['ok']:
        track_desktop(entry, action, record)
        run.save()
    write_json(run.directory / name, record)
    if not record['ok']:
        raise Refused(f'guest check failed, inspect {name}')
    reply = {'evidence': str(name)}
    if record.get('command'):
        reply['command'] = record['command']
    return reply


def track_desktop(entry, action, record):
    """The same old desktop must span installation, then a new one must take over."""
    facts = record['observations']
    if action in ('stage', 'installed', 'inspect'):
        return
    if action in ('launch', 'override'):
        entry['trial_desktop'] = facts['launch']['running']['desktop_pids']
        return
    observed = facts['versions']['desktop_pids']
    same = observed == entry['trial_desktop']
    if same == (action == 'restarted'):
        record.update(ok=False, error='unexpected desktop identity across installation or restart')
    elif action == 'restarted':
        entry['trial_desktop'] = observed
