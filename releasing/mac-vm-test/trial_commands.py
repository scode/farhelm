"""Execute one staged operator assignment without host round trips between commands.

The foreground helper and collection share the lock on the sequence.
The independent sampler never writes the sequence or any managed receipt.
An unfinished step stays failed even if a later sample looks OK.
"""

from contextlib import contextmanager
import fcntl
import json
import os
from pathlib import Path
import shlex
import sys
import time
import uuid

from checkpoint_contract import relaunch_checks_app_only
from guest_operations import Operations, write_json
from guest_ui import RunningTimeout, wait_running
from trial_guest import FRESH, FRESH_PAIRS, INSTALLER, UPDATER, install_command, observe, track_desktop
from trial_monitor import PS_ENV
from update_path import version


def groups(pair, path):
    """One guest command can establish several ordered facts before returning to the UI."""
    stages = {'stage': ['stage'], 'install': ['installed', 'launch']}
    if pair == INSTALLER:
        stages.update(upgrade=['old-remote', 'select-update', 'upgrade'], pending=['pending'],
                      check=['restarted', 'local', 'remote'], local=['local-agent'], remote=['remote-agent'])
    elif pair == UPDATER:
        stages['upgrade'] = ['select-update']
        if path == 'manual':
            return stages
        if path == 'override':
            stages['override'] = ['override']
        stages.update(pending=['pending'], check=['restarted'])
    elif pair != FRESH:
        raise RuntimeError('unsupported trial pair')
    return stages


def actions(pair, path):
    """The host can check any completed prefix against this same ordering."""
    return [step for steps in groups(pair, path).values() for step in steps]


def operations(task, action):
    """Use the native probe's check IDs so remote_version verifies the right release."""
    check = {'stage': 'old-fixture', 'launch': 'app-start' if task['pass_id'] in FRESH_PAIRS else 'old-fixture',
             'old-remote': 'old-fixture', 'upgrade': 'old-fixture', 'override': 'update-discovery',
             'remote': 'remote-supervisor-upgrade', 'remote-agent': 'remote-supervisor-agent'}.get(action, action)
    output = Path(task['context']['pass_directory']) / str(uuid.uuid4()) / 'output'
    (output / 'work').mkdir(parents=True)
    return Operations(dict(task, check_id=check), output)


def desktop(ops, value):
    """A PID alone isn't a persistent identity. Recheck its program when sampling the start.

    The environment and the full width match the monitor's own reading, which the host compares with this one.
    """
    pid, = value['desktop_pids']
    row = ops.command(['/bin/ps', '-ww', '-p', str(pid), '-o', 'lstart=,comm='],
                      env=PS_ENV)['stdout'].split(None, 5)
    if len(row) != 6 or row[5].strip() != str(ops.home / 'Applications/Farhelm.app/Contents/MacOS/farhelm-desktop'):
        raise RuntimeError('desktop changed during observation')
    return {'pid': pid, 'start': ' '.join(row[:5])}


class Settling(RuntimeError):
    """A successful SSH observation caught systemd between two versions."""


def service(ops, receipt):
    """The binary on disk can already be new while systemd still runs the old one."""
    binary, unit = json.loads(receipt['stdout'])
    fields = dict(line.split('=', 1) for line in unit['stdout'].splitlines() if '=' in line)
    pid = int(fields['MainPID'])
    if pid <= 0 or fields['ActiveState'] != 'active' or fields['SubState'] != 'running':
        raise Settling('no active supervisor service')
    # Comparing executable identities avoids executing an unchecked PID's program.
    script = f"""from pathlib import Path
import subprocess
p = Path('/proc/{pid}/exe')
try:
    matches = p.samefile(Path.home() / '.local/lib/farhelm/farhelm')
except FileNotFoundError:
    matches = False
if not matches:
    print('replacing')
    raise SystemExit(0)
print(subprocess.check_output(['systemctl','--user','show','farhelm-supervisor.service',
                               '--property=MainPID','--value'],timeout=10,text=True).strip())
"""
    if ops.ssh(script)['stdout'].strip() != str(pid):
        raise Settling('supervisor changed during observation')
    return dict(version=binary['stdout'].strip().removeprefix('farhelm '), pid=pid, active=True, running=True)


# Return only the launch identity. Even on failure never move a raw launch
# command, template, token or terminal transcript across the SSH boundary.
AGENT = """from pathlib import Path
import json, sqlite3
db = Path.home() / '.local/state/farhelm/supervisor.db'
with sqlite3.connect(db.as_uri() + '?mode=ro', uri=True) as conn:
    query = 'SELECT id, cwd, session_launch FROM sessions'
    (row,) = conn.execute(query + ' WHERE id=?', (selected,)) if selected else conn.execute(query + ' LIMIT 2')
    launch = json.loads(row[2])
    selection = launch.get('selection', {})
    print(json.dumps([row[0], row[1] == str(Path.home()), launch.get('kind'),
                      selection.get('harness'), selection.get('model')]))
"""


def agent(ops, side, facts):
    """Match the sole new session to a live terminal and its configured Codex launch."""
    row, = facts['sessions']
    script = 'selected = None\n' + AGENT
    result = (ops.ssh(script) if side == 'remote' else
              ops.command([sys.executable, '-B', '-'], data=script.encode()))
    model = ops.task['settings']['model']
    if (json.loads(result['stdout']) != [row['id'], True, 'agent', 'codex', model]
            or type(row.get('generation')) is not int):
        raise RuntimeError('unexpected agent launch')
    hosts, _ = ops.sample_hosts(side)
    if len(hosts) != 1 or len(hosts[0]['children']) != 1:
        raise RuntimeError('expected a single live terminal host and child')
    facts.update(hosts=hosts, agent='codex', model=model)


def release_number(value):
    """Allow only bounded release numbers from the guest's files and process paths."""
    if isinstance(value, str) and len(value) <= 64:
        try:
            version('v' + value)
        except ValueError:
            return None
        return value
    return None


def upgrade_timeout(expected, restarted, sample):
    """Keep the last observation separate from the evidence needed to pass a restart.

    Both the guest export and the host report use this projection. The CLI output
    and process list can contain arbitrary text. Leave a null for each
    unreadable version so it can't silently drop out of a comparison.
    """
    running = sample.get('running_versions')
    return dict(expected=release_number(expected), restarted=restarted if type(restarted) is bool else None,
                installed=release_number(sample.get('installed')), bundle=release_number(sample.get('bundle')),
                running_versions=[release_number(v) for v in running] if isinstance(running, list) and len(running) <= 8
                else None)


def timeout_reason(snapshot):
    """Describe the final sample. Disk versions give context but cannot identify the app still in memory."""
    expected = snapshot['expected']
    reasons = []
    if snapshot['restarted'] is False:
        reasons.append('no replacement app running at the deadline')
    elif snapshot['restarted'] is None:
        reasons.append('app restart unknown')
    disk = (snapshot['installed'], snapshot['bundle'])
    if expected and any(v and v != expected for v in disk):
        reasons.append('app installation differs from the expected version')
    elif None in disk or expected is None:
        reasons.append('app installation version unavailable')
    running = snapshot['running_versions']
    if expected and running and any(v and v != expected for v in running):
        reasons.append('local supervisor differs from the expected version')
    elif not running or None in running or expected is None:
        reasons.append('local supervisor version unavailable')
    return 'upgrade timed out' + (', ' + ', '.join(reasons) if reasons else '')


def retained(facts):
    """Keep the checked parts of receipts, also on failure. Logs have a separate filtered export."""
    result = {key: facts[key] for key in (
        'candidate', 'previous', 'homes', 'clean', 'automatic_updates', 'desktop', 'installer_log_bytes',
        'latest', 'update_path', 'updater_installed', 'hosts', 'model', 'agent', 'override_active',
        'upgrade_timeout') if key in facts}

    def versions(value):
        """The CLI receipt also contains stderr and argv. Neither belongs in this report."""
        return dict(installed=value['installed'], bundle=value['bundle'], desktop_pids=value['desktop_pids'],
                    running_versions=value['running_versions'],
                    cli={'stdout': value.get('cli', {}).get('stdout', '').strip()[:100]})

    if 'versions' in facts:
        result['versions'] = versions(facts['versions'])
    if 'launch' in facts:
        result['launch'] = {'running': versions(facts['launch']['running'])}
    if 'remote' in facts and 'pid' in facts['remote']:
        result['remote'] = facts['remote']
    if 'sessions' in facts:
        result['sessions'] = [{k: row.get(k) for k in ('id', 'generation', 'captured_conversation')}
                              for row in facts['sessions'][:2]]
    return result


def install(ops, state, update):
    """Recheck both inputs against the original verification immediately before execution."""
    candidate = update or ops.task['pass_id'] in FRESH_PAIRS
    report = state['steps'][0]['facts']['candidate' if candidate else 'previous']
    directory = ops.pass_dir / ('signed-inputs' if candidate else 'old-signed-inputs')
    if json.loads((directory / 'verification.json').read_text()) != report:
        raise RuntimeError('verification changed since staging')
    command = install_command(directory, report['version'], update, report['sha256sums_sha256'])
    ops.command(['/bin/sh', '-c', command], timeout=210)


def gate(ops, state, action, facts):
    """Never retry a mutation. Wait only on read-only readiness observations."""
    ctx = ops.context
    if action == 'installed':
        install(ops, state, False)
    if action in ('restarted', 'local'):
        old = [state['trial_desktop']['pid']] if action == 'restarted' else None
        # A bonus upgrade looks at the supervisor right after this. The P0
        # pairs judge the returned app alone and leave the supervisor to
        # `local`, which can need the Update action first.
        supervisor = action == 'local' or not relaunch_checks_app_only(ops.task)
        start = time.monotonic()
        try:
            expected = ctx['candidate'].removeprefix('v')
            wait_running(ops, expected, label=action,
                         previous_pids=old, supervisor=supervisor)
        except RunningTimeout as error:
            if action == 'restarted' and supervisor:
                # Only the historical upgrade waits for both here. P0 checks
                # the service separately, so the same diagnosis wouldn't apply.
                pids = error.observed.get('desktop_pids')
                restarted = None
                if pids == []:
                    restarted = False
                elif (isinstance(pids, list) and len(pids) == 1 and type(pids[0]) is int and pids[0] > 0
                      and error.observed.get('desktop_running') is True):
                    restarted = pids != old
                facts['upgrade_timeout'] = upgrade_timeout(expected, restarted, error.observed)
            raise
        finally:
            facts['wait_seconds'] = time.monotonic() - start
    deadline = time.monotonic() + 60
    while True:
        try:
            observe(ops, action, facts)
            if 'remote' in facts:
                facts['remote'] = service(ops, facts['remote'])
            break
        except RuntimeError as error:
            # The automatic remote upgrade can still be settling. An SSH
            # error, lost app or unexpected session is a hard stop.
            temporary = isinstance(error, Settling) or str(error) in (
                    'remote binary is not the expected release', 'remote supervisor is not active and running')
            if action != 'remote' or not temporary or time.monotonic() >= deadline:
                raise
            before = time.monotonic()
            time.sleep(1)
            facts['wait_seconds'] = facts.get('wait_seconds', 0) + time.monotonic() - before
    if action in ('stage', 'installed'):
        return
    live = facts['launch']['running'] if 'launch' in facts else facts['versions']
    facts['desktop'] = desktop(ops, live)
    track_desktop(state, action, facts['desktop'])
    if action == 'override':
        facts['override_active'] = True
    if action == 'select-update':
        ctx.update(update_path=facts['update_path'], latest_at_selection=facts['latest'])
    if action == 'upgrade':
        install(ops, state, True)
    if action.endswith('-agent') and 'old-sessions' not in ctx.get('skydive', ()):
        agent(ops, action.split('-')[0], facts)
        if action == 'local-agent' and ops.perform('remote_inspect_state')['supervisor.db']['sessions']:
            raise RuntimeError('remote agent launched before local check')


def failure(action, error, timeout=None):
    """Only forward fixed reasons. A command exception can contain arbitrary guest output."""
    if timeout is not None:
        return f'{action} failed ({timeout_reason(timeout)})'
    safe = {
        'desktop still running after Quit',
        'public default changed beyond this candidate; inspect and replan',
        'public latest response is malformed', 'missing override startup announcement',
        'public default changed since override selection', 'missing evidence of updater activity',
        'verification changed since staging', 'verified installation inputs changed',
        'installer inputs differ from the verified release', 'old app must have automatic updates disabled',
        'unexpected desktop identity across installation or restart', 'unexpected local supervisor version',
        'remote binary is not the expected release', 'remote supervisor is not active and running',
        'supervisor changed during observation', 'no active supervisor service',
        'unexpected agent launch', 'expected a single live terminal host and child',
        'expected one new session on the selected host', 'unexpected session before the first agent launch',
        'remote agent launched before local check', 'app did not return a running expected version before native binding',
        'installed marker, bundle and CLI must agree with the requested release',
        'a session has no captured conversation before Remove',
        'missing or stale window measurement', 'window did not settle', 'window measurement timed out',
        'window measurement helper exited', 'oversized window measurement', 'unexpected window measurement greeting',
        'the original owned native window is absent or ambiguous', 'native window identity is invalid',
        'native window bounds are not finite positive geometry', 'window measurements require the single-display guest fixture',
    }
    reason = str(error) if str(error) in safe else type(error).__name__
    return f'{action} failed ({reason})'


def next_command(root, state):
    """Offer only a whole group at the end of a successful prefix.

    Selection can change the updater branch. Both interfaces consult the
    current plan after each receipt, even if the old plan had no more work.
    """
    task = state['task']
    plan = command_plan(task, task['context']['update_path'])
    ordered = [step for steps in plan.values() for step in steps]
    completed = [row['action'] for row in state['steps']]
    if (state.get('in_flight') or (root / 'closed').exists() or any(not row['ok'] for row in state['steps'])
            or completed != ordered[:len(completed)]):
        raise RuntimeError('command out of sequence or prior outcome uncertain')
    if completed == ordered:
        return None
    expected = next(name for name, group in plan.items() if group[0] == ordered[len(completed)])
    # Unavailable old sessions cost P1 only. Finish P0, but don't offer
    # survival checks that require the missing identities.
    if expected == 'before' and any(row['action'] == 'seed-old' and row['facts'].get('unavailable')
                                    for row in state['steps']):
        return None
    return expected


def advance(root, state, command, *, source='terminal'):
    """Persist intent first. Losing either UI cannot enable a second installation.

    Only the first receipt of a group counts as a human action for timing.
    Stage and the adjacent automatic probes have their own durations.
    """
    task = state['task']
    ctx = task['context']
    expected = next_command(root, state)
    if not expected or command != expected:
        raise RuntimeError('command out of sequence or prior outcome uncertain')
    for index, action in enumerate(command_plan(task, ctx['update_path'])[command]):
        state['in_flight'] = action
        write_json(root / 'sequence.json', state, replace=True)
        facts = {}
        step = dict(action=action, ok=False, started=time.time())
        if 'skydive' in ctx:
            step['source'] = 'automatic' if index or command == 'stage' else source
        try:
            ops = operations(task, action)
            if 'skydive' in ctx:
                import skydive_commands
                skydive_commands.probe(ops, state, action, facts)
            else:
                gate(ops, state, action, facts)
            if action == 'stage':
                import trial_monitor

                wrappers(ops)
                trial_monitor.start(ops)
            step['ok'] = True
        except Exception as error:
            step['error'] = failure(action, error, facts.get('upgrade_timeout'))
        exported = retained(facts)
        if 'skydive' in ctx:
            exported.update(facts.get('proof', {}))
        step.update(facts=exported, at=time.time(), wait_seconds=facts.get('wait_seconds', 0))
        state['steps'].append(step)
        del state['in_flight']
        write_json(root / 'sequence.json', state, replace=True)
        if not step['ok']:
            break


def command_plan(task, path):
    """A rehearsal never gets commands for release-only actions."""
    if 'skydive' in task['context']:
        import skydive_commands
        return skydive_commands.groups(task['pass_id'], path, task['context']['skydive'])
    return groups(task['pass_id'], path)


def wrappers(ops):
    """Give the operator short, argument-free commands in this disposable guest only.

    Refuse to replace any previous directory. The command names bind to the
    private run directory and an immutable assignment ID, never shell input.
    """
    directory = ops.home / ('p2' if 'p2-announcements' in ops.context.get('skydive', ()) else 'trial')
    directory.mkdir(mode=0o700)
    commands = list(command_plan(ops.task, 'override'))[1:]
    for command in commands:
        # The first helper starts in the logged-in desktop session. Give
        # fallback frames distinct paths so a duplicate can't advance one.
        driver = ('skydive_control.py' if 'skydive' in ops.context and command == commands[0]
                  else 'trial_commands.py')
        argv = [sys.executable, '-B', str(ops.pass_dir / driver), ops.task['task_id'], command]
        path = directory / command
        path.write_text('#!/bin/sh\nexec ' + shlex.join(argv) + ' "$@"\n')
        path.chmod(0o700)


def transfer(task, action):
    """Freeze an export before sending it. A dropped transport can fetch the same evidence again."""
    import trial_monitor

    root = Path(task['context']['pass_directory'])
    with (root / 'sequence.lock').open('a') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        record = {k: task[k] for k in ('run_id', 'pass_id', 'task_id')}
        record.update(action=action, ok=True)
        path = root / 'sequence.json'
        if action == 'stage':
            if path.exists():
                raise RuntimeError('already staged')
            state = dict(task=task, steps=[])
            advance(root, state, 'stage')
            row = state['steps'][0]
            return dict(record, ok=row['ok'], observations=row['facts'], error=row.get('error'))
        # A staging failure before the first write can have no sequence.
        # Once issued, even an unanswered assignment may have run an installer.
        if not path.exists() and task.get('issued', True):
            raise RuntimeError('lost guest action history')
        state = json.loads(path.read_text()) if path.exists() else dict(task=task, steps=[])
        if task.get('issued', True) and not state['steps']:
            raise RuntimeError('empty guest action history')
        saved = state['task']
        if any(task['context'].get(k) != saved['context'].get(k) for k in ('skydive', 'addendum')):
            raise RuntimeError('assignment scope changed')
        if (any(task[k] != saved[k] for k in ('run_id', 'pass_id', 'task_id', 'settings'))
                or any(task['context'][k] != saved['context'][k] for k in (
                    'candidate', 'previous', 'previous_commit', 'digest', 'ssh', 'old_supports_override'))):
            raise RuntimeError('guest task differs from staged binding')
        if action == 'inspect':
            # No Operations.command calls here. Even a failed command can
            # rewrite managed state used by an active desktop launch.
            return dict(record, steps=state['steps'], in_flight=state.get('in_flight'))
        if action != 'export':
            raise RuntimeError('unexpected transfer action')
        (root / 'closed').touch()
        result = root / 'export.json'
        if not result.exists():
            monitor = trial_monitor.finish(operations(saved, action))
            record.update(steps=state['steps'], monitor=monitor, in_flight=state.get('in_flight'))
            if 'control' in state:
                record.update(control=state['control'], panel_error=state.get('panel_error'),
                              panel_startup_seconds=state.get('panel_startup_seconds'))
            write_json(result, record)
        return json.loads(result.read_text())


def message(command, task):
    """Make branch selection visible before the next UI action."""
    pair, path = task['pass_id'], task['context']['update_path']
    if command == 'upgrade':
        if pair == INSTALLER or (pair.startswith('upgrade-') and path == 'manual'):
            return 'INSTALLED WHILE RUNNING'
        return {'ordinary': 'ORDINARY', 'override': 'QUIT FOR OVERRIDE',
                'manual': 'STOP - stable discovery unavailable'}[path]
    if command == 'check':
        return 'READY FOR AGENT TESTS' if pair == INSTALLER else 'RESTART VERIFIED'
    if pair == 'fresh' and command == 'local':
        return 'OK'
    return {'install': 'INSTALLED AND LAUNCHED', 'override': 'OVERRIDE ACTIVE', 'pending': 'READY TO RESTART',
            'local': 'READY FOR REMOTE AGENT', 'remote': 'AGENTS VERIFIED'}.get(command, 'OK')


# Split the instruction across the panel's result line and disabled button.
# Terminal prints both parts together when it owns the final marker.
CHECK_FINDER = 'Check Finder · Use icon view'
FINDER_ACTION = 'Double-click an unselected folder icon'


def result(command, state):
    """Give the panel and Terminal the same branch signals, including partial P1 setup."""
    last = state['steps'][-1]
    if not last['ok']:
        return 'STOP - ' + last['error']
    if last['facts'].get('check_finder'):
        return CHECK_FINDER
    if last['facts'].get('unavailable'):
        return 'OLD SESSIONS UNAVAILABLE'
    reply = message(command, state['task'])
    if command.startswith('frame'):
        reply += ' ' + last['action'].removeprefix('frame')
    return reply


@contextmanager
def sequence(root, identity):
    """Read only under the export lock. Neither UI holds it while waiting for input."""
    with (root / 'sequence.lock').open('a') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        state = json.loads((root / 'sequence.json').read_text())
        if identity != state['task']['task_id']:
            raise RuntimeError('wrong assignment')
        yield state


def terminal(root, identity, command):
    """Fallback is an explicit handover. Losing the panel cannot grant it."""
    with sequence(root, identity) as state:
        if command == 'stage':
            raise RuntimeError('only the coordinator can stage an assignment')
        if 'skydive' in state['task']['context'] and state.get('control') != 'terminal':
            raise RuntimeError('no confirmed handover to Terminal')
        advance(root, state, command)
        status = result(command, state)
        return status + ' · ' + FINDER_ACTION if status == CHECK_FINDER else status


def main():
    """Terminal input selects one fixed group. Never accept extra arguments or echo raw failures."""
    os.umask(0o077)
    root = Path(__file__).resolve().parent
    try:
        _, identity, command = sys.argv
        reply = terminal(root, identity, command)
        print(reply)
        return int(reply.startswith('STOP'))
    except Exception:
        print('STOP - wrong order, busy helper or uncertain outcome. Do not retry.')
        return 1


if __name__ == '__main__':
    sys.exit(main())
