"""Coordinate the conversational P0 rehearsal. See TRIAL.md before starting.

The coordinator interprets the operator's prose. The CLI remembers who owes
a reply and which independent probes succeeded. Nothing here imports a
checkpoint into the release tester or issues a release verdict.
"""

import argparse
import hashlib
import json
import inference
import sys
import time
import uuid

from brick_test import artifact, pass_roles
from control import Refused, atomic_json
from fixture_probe import require_clean_pair
from trial_assignment import assignment
from trial_guest import FRESH, FRESH_PAIRS, INSTALLER, UPDATER
import trial_guest
import trial_lifecycle as lifecycle


# The final probe for each named observation. A failed check stops just
# its pair. In particular, discovery cannot hide an installer regression.
CHECKS = {
    'p0-fresh': {'fresh-install': 'launch'},
    'p0-updater-upgrade': {'click-to-upgrade': 'restarted'},
    'p0-installer-upgrade': {
        'installer-upgrade': 'restarted',
        'local-supervisor-upgrade': 'local',
        'remote-supervisor-upgrade': 'remote',
        'local-supervisor-agent': 'local-agent',
        'remote-supervisor-agent': 'remote-agent',
    },
}


SCENARIOS = {FRESH: 'fresh', INSTALLER: 'upgrade', UPDATER: 'updater'}


def report(run):
    """Recheck the private files even after retirement. A trial never issues a release verdict."""
    checks, pairs = {}, {}
    for pair, names in CHECKS.items():
        if pair not in run.data['plan']['p0_sequence']:
            checks['click-to-upgrade'] = {'status': 'skipped', 'detail': run.planned_discovery_skip()}
            continue
        entry = run.selected(pair)
        pairs[pair] = {key: entry[key] for key in (
            'phase', 'previous', 'latest_at_selection', 'update_path', 'pending_task', 'tasks', 'timing',
            'preparation_error', 'trial_setup_error', 'guests', 'ssh', 'evidence', 'monitor') if key in entry}
        blocked = entry.get('preparation_error') or entry.get('trial_setup_error')
        for check in names:
            result = entry['observations'].get(check)
            if result:
                row = result.copy()
                if not row.get('sha256') or not run.result_evidence_retained(row):
                    row['evidence_problem'] = 'missing or changed evidence'
                    if row['status'] == 'pass':
                        row['status'] = 'blocked'
            elif blocked:
                row = {'status': 'blocked', 'detail': f'depends on {blocked}'}
            else:
                row = {'status': 'not yet run'}
            checks[check] = row
    count = sum('assignment' in task for entry in pairs.values()
                for task in [*entry['tasks'], entry.get('pending_task') or {}])
    return {'mode': 'P0 rehearsal only', 'candidate': run.data['plan']['candidate'],
            'candidate_commit': run.data['plan']['candidate_commit'],
            'sha256sums_sha256': run.data['plan']['sha256sums_sha256'],
            'latest_at_plan': run.data['plan']['latest_at_plan'],
            'assignments': count, 'pairs': pairs, 'checks': checks,
            'seven_checks_complete': all(row['status'] in ('pass', 'fail') for row in checks.values())}


def unique_fields(items):
    """Don't let a second status in hand-entered JSON silently overwrite a failure."""
    if len(dict(items)) != len(items):
        raise Refused('duplicate report field')
    return dict(items)


def reply(pair, text):
    """The coordinator maps the operator's prose once. Missing observations cannot pass."""
    if len(text) > 8192:
        raise Refused('reply exceeds 8192 characters')
    value = json.loads(text, object_pairs_hook=unique_fields)
    if (not isinstance(value, dict) or set(value) != {'report', 'checks'}
            or not isinstance(value['report'], str) or not value['report'].strip()
            or not isinstance(value['checks'], dict) or value['checks'].keys() - CHECKS[pair].keys()):
        raise Refused('expected one report and checks for this pair')
    for name, row in value['checks'].items():
        allowed = {'status', 'detail', 'latest'} if pair == UPDATER else {'status', 'detail'}
        if (not isinstance(row, dict) or row.keys() - allowed or row.get('status') not in ('pass', 'fail', 'blocked')
                or not isinstance(row.get('detail'), str) or not row['detail'].strip()
                or not isinstance(row.get('latest', ''), str)):
            raise Refused(f'invalid observation for {name}')
    return value


def transfer(run, pair, action):
    """Bind every receipt to the one outstanding assignment before trusting its contents."""
    entry = run.selected(pair)
    task = entry['pending_task']
    ref = trial_guest.execute(run, pair, action)['evidence']
    if not ref.startswith(pair + '/'):
        raise Refused('wrong evidence directory')
    raw = artifact(run.directory, ref)
    body = json.loads(raw)
    if (body.get('action') != action or body.get('run_id') != run.data['run_id']
            or body.get('pass_id') != pair or body.get('task_id') != task['id']):
        raise Refused('guest evidence does not match this assignment')
    if action in ('stage', 'export'):
        task[action] = ref
    entry.setdefault('evidence', {})[ref] = hashlib.sha256(raw).hexdigest()
    run.save()
    return body


def save_evidence(run, pair, label, data):
    """Keep interrupted imports alongside later reads. Never replace the previous attempt."""
    ref = f'{pair}/{label}-{uuid.uuid4()}.json'
    atomic_json(run.directory / ref, data)
    run.selected(pair)['evidence'][ref] = hashlib.sha256(artifact(run.directory, ref)).hexdigest()


def record(entry, pair, completed, problem):
    """Judge each check only from its own UI observation and the required prefix of guest receipts."""
    task = entry['pending_task']
    blocked = None
    for name, last in CHECKS[pair].items():
        row = task['reply']['checks'].get(name, {'status': 'blocked', 'detail': 'missing operator observation'})
        status, detail = row['status'], row['detail']
        if blocked:
            status, detail = 'blocked', f'depends on {blocked}'
        elif pair == UPDATER and completed.get('select-update', {}).get('update_path') == 'manual':
            status, detail = 'fail', 'stable discovery unavailable'
        elif status == 'pass':
            if last not in completed:
                status, detail = 'blocked', problem or f'missing {last}'
            elif pair == UPDATER and entry['update_path'] == 'override':
                latest = completed[last].get('latest', {}).get('version')
                if not latest or latest != entry['latest_at_selection'] or row.get('latest') != latest:
                    status, detail = 'blocked', 'override removal unproved'
        entry['observations'][name] = dict(status=status, detail=detail, replies=[task['id']],
                                           sha256=entry['evidence'].copy())
        if status != 'pass' and not blocked:
            blocked = name


def verify_stage(run, pair, facts):
    """The assignment promises verified installers. Check that promise before handing it out."""
    plan = run.data['plan']
    old = run.selected(pair)['previous']
    require_clean_pair(facts['clean'], pass_roles(pair)[1])
    versions = {'candidate': plan['candidate']}
    if pair not in FRESH_PAIRS:
        versions['previous'] = old
    for name, version in versions.items():
        receipt = facts[name]
        if (receipt['version'] != version or receipt['previous_trust_ring'] != old
                or any(receipt[field] != 'verified' for field in ('signature', 'trusted_comment', 'installer_checksum'))
                or not receipt['installer_sha256'] or not receipt['sha256sums_sha256']
                or name == 'candidate' and receipt['sha256sums_sha256'] != plan['sha256sums_sha256']):
            raise Refused('signed input verification differs from plan')


def validate_gate(run, pair, action, facts):
    """Cross-check exported facts against the plan independently of the guest's success bit."""
    entry = run.selected(pair)
    candidate = run.data['plan']['candidate']
    old = entry['previous']
    if action == 'stage':
        staged = json.loads(artifact(run.directory, entry['pending_task']['stage']))
        if staged['observations'] != facts or staged['ok'] is not True:
            raise Refused('staging evidence changed')
        verify_stage(run, pair, facts)
        return
    before = action in ('installed', 'launch', 'old-remote', 'select-update', 'upgrade', 'override')
    installed = old if before and pair not in FRESH_PAIRS else candidate
    if pair not in FRESH_PAIRS and (before or action == 'pending') and facts['automatic_updates'] is not False:
        raise Refused('automatic updates not disabled')
    live = facts['launch']['running'] if action in ('launch', 'override') else facts['versions']
    supervisor = old if action == 'pending' else installed
    trial_guest.require_versions(live, installed, None if action in ('installed', 'restarted') else supervisor)
    if live['desktop_pids'] != ([] if action == 'installed' else [facts['desktop']['pid']]):
        raise Refused('desktop identity mismatch')
    if action == 'override' and facts['override_active'] is not True:
        raise Refused('override startup unproved')
    discovery = pair == UPDATER or (pair.startswith('upgrade-') and entry['update_path'] != 'manual')
    if action == 'pending' and discovery and facts['updater_installed'] is not True:
        raise Refused('no updater installation evidence')
    if action in ('old-remote', 'upgrade', 'remote', 'remote-agent'):
        remote = facts['remote']
        if (not remote['pid'] or not remote['active'] or not remote['running']
                or remote['version'] != installed.removeprefix('v')):
            raise Refused('remote service mismatch')
    # A formal installer run can already have old sessions. Its new
    # agent check compares against the actual baseline on each host.
    seeded = 'old-sessions' in entry.get('pending_task', {}).get('checks', ())
    if action in ('local', 'remote') and not seeded and facts['sessions'] != []:
        raise Refused('initial sessions present')
    if action.endswith('-agent'):
        session, = facts['sessions']
        host, = facts['hosts']
        child, = host['children']
        if (not session['id'] or type(session['generation']) is not int
                or not all(p['pid'] and p['start'] for p in (host, child))
                or facts['agent'] != 'codex' or facts['model'] != run.profile.values['guest_tester']['settings']['model']):
            raise Refused('agent evidence mismatch')


def observed_prefix(run, pair, monitor, steps):
    """Bound proof by the last reliable Mac sample when the sampler disappears.

    The old process can exit and the desktop can briefly be absent. Seeing
    an intermediate third process makes automatic return ambiguous. Separate
    the intentional override launch by starting this comparison at pending.
    Linux replies arrive asynchronously and can't order the Mac transition.
    """
    events = monitor['events']
    mac = []
    for index, event in enumerate(events, 1):
        if (event.get('run_id') != run.data['run_id'] or event.get('pass_id') != pair
                or event.get('seq') != index):
            return [], 'monitor identity or sequence mismatch'
        if event.get('source') == 'mac':
            mac.append(event)
    # Discovery ended without a restart. The signed fixture and the public
    # default suffice to prove failure even if observation stopped meanwhile.
    unavailable = (pair == UPDATER and steps and steps[-1]['action'] == 'select-update'
                   and steps[-1]['facts'].get('update_path') == 'manual')
    if not mac or not any(e['kind'] == 'change' and 'desktop' in e['observations'] for e in mac):
        if unavailable:
            return steps, 'missing Mac observation'
        return [], 'missing Mac observation'
    complete = (monitor['healthy'] is True and events[-1]['kind'] == 'stop'
                and events[-1]['observations'] == {'reason': 'requested'})
    through = max(e['at'] for e in mac if e['kind'] in ('change', 'heartbeat'))
    pending = None
    for index, step in enumerate(steps):
        if not step.get('ok'):
            break
        if not complete and not unavailable and step['at'] > through:
            return steps[:index], 'incomplete monitoring history'
        if step['action'] == 'pending':
            pending = step
        if step['action'] == 'restarted' and pending:
            old, new = (row['facts'].get('desktop') for row in (pending, step))
            returned = False
            for event in mac:
                if not pending['at'] <= event['at'] <= step['at']:
                    continue
                if event['kind'] == 'gap':
                    return steps[:index], 'monitor gap during restart'
                if event['kind'] == 'change':
                    desktops = [dict(pid=p['pid'], start=p['started']) for p in event['observations']['desktop']]
                    if desktops != [new] and (returned or desktops not in ([], [old])):
                        return steps[:index], 'ambiguous restart in Mac observations'
                    returned = desktops == [new]
    return steps, None if complete else 'incomplete monitoring history'


def reconcile(run, pair, steps):
    """Recompute discovery from the observation taken at the action boundary.

    Run.select_update persists the choice. An interruption after that write
    permits importing the same observation again, never choosing a new one.
    """
    from trial_commands import actions

    entry = run.selected(pair)
    expected = actions(pair, entry['update_path'])
    completed = {}
    desktop = {}
    for index, step in enumerate(steps):
        action = step['action']
        if index >= len(expected) or expected[index] != action:
            return {}, 'unexpected guest action order'
        if step.get('ok') is not True:
            return completed, f'{action} stopped: {step.get("error", "incomplete")}'
        facts = step['facts']
        try:
            validate_gate(run, pair, action, facts)
            if action == 'select-update':
                latest = facts['latest']
                if 'latest_at_selection' not in entry:
                    run.select_update(pair, latest)
                if latest != entry['latest_at_selection'] or facts['update_path'] != entry['update_path']:
                    return completed, 'update decision mismatch'
                expected = actions(pair, entry['update_path'])
            if action not in ('stage', 'installed'):
                identity = facts['desktop']
                if not identity.get('pid') or not identity.get('start'):
                    return completed, 'missing desktop identity'
                trial_guest.track_desktop(desktop, action, identity)
            completed[action] = facts
        except (KeyError, TypeError, RuntimeError, ValueError) as error:
            return completed, f'{action} evidence rejected: {error}'
    return completed, None


def timeline(run, pair, task, steps, monitor):
    """Keep measurements on guest time and the operator's account on host time.

    Only measured commands have a known duration. Don't count the time the
    conversation sat idle as either guest work or a known human delay.
    Formal steps also say how they started. Keep that separate from the
    event source so the monitor and gate remain distinguishable.
    """
    events = list(monitor['events'])
    active = waiting = 0
    for step in steps:
        elapsed = max(0, step['at'] - step['started'])
        wait = min(elapsed, step.get('wait_seconds', 0))
        active += elapsed - wait
        waiting += wait
        trigger = {'trigger': step['source']} if 'source' in step else {}
        events.append(dict(at=step['at'], source='gate', **trigger, **{key: step[key] for key in
                           ('action', 'ok', 'started', 'error') if key in step}))
    events.sort(key=lambda row: row['at'])
    total = max(0, task['received'] - task['started'])
    timing = dict(elapsed_seconds=total, measured_command_seconds=active,
                  known_wait_seconds=waiting, unknown_seconds=max(0, total - active - waiting))
    save_evidence(run, pair, 'timeline', dict(id=task['id'], timing=timing, measured=events, operator=task))
    return timing


def collect(run, pair):
    """A transport failure leaves the original reply and task intact for collection only."""
    entry = run.selected(pair)
    task = entry['pending_task']
    if 'assignment' in task and 'reply' not in task:
        raise Refused('wait for the outstanding reply')
    if 'reply' not in task:
        task.update(received=time.time(), reply={'report': 'staging interrupted', 'checks': {}})
        run.save()
    body = transfer(run, pair, 'export')
    if body.get('ok') is not True:
        raise Refused('evidence export failed')
    steps, monitor = body['steps'], body['monitor']
    entry['timing'] = timeline(run, pair, task, steps, monitor)
    entry['monitor'] = dict(healthy=monitor['healthy'], gaps=monitor['gaps'])
    prefix, interruption = observed_prefix(run, pair, monitor, steps)
    completed, problem = reconcile(run, pair, prefix)
    problem = problem or interruption
    if not run.result_evidence_retained({'sha256': entry['evidence']}):
        raise Refused('missing or changed evidence before import')
    if body.get('in_flight'):
        entry['monitor']['interrupted_step'] = body['in_flight']
    if problem:
        entry['monitor']['evidence_problem'] = problem
    record(entry, pair, completed, problem)
    entry['tasks'].append(entry.pop('pending_task'))
    run.save()
    return entry['observations']


def transition(run, args):
    """Reserve the only assignment before staging so a lost terminal cannot repeat it.

    `trial_guest.execute` saves that reservation just before it sends the
    staging command. Don't save it here: a refusal before anything was sent
    has to leave the pair free to be asked for again or stopped.
    """
    pair = args.pair
    entry = run.selected(pair)
    if entry['phase'] != 'ready' or not entry.get('guests'):
        raise Refused('this pair is not ready')
    pending = entry.get('pending_task')
    if args.command == 'ask':
        if pending or entry['tasks'] or entry.get('in_flight') or entry['observations']:
            raise Refused('assignment already started')
        lifecycle.require_owner(run)
        inference.require_live(run, pair, entry)
        task = entry['pending_task'] = dict(id=SCENARIOS[pair] + '-' + uuid.uuid4().hex[:8], started=time.time())
        stage = transfer(run, pair, 'stage')
        if stage.get('ok') is not True:
            raise Refused('staging failed, collect diagnostics')
        verify_stage(run, pair, stage['observations'])
        lifecycle.require_owner(run)
        inference.require_live(run, pair, entry)
        task['assignment'] = assignment(run, pair, task['id'])
        run.save()
        return task['assignment']
    if not pending:
        raise Refused('no outstanding assignment')
    lifecycle.require_owner(run)
    if args.command == 'inspect':
        return transfer(run, pair, 'inspect')
    if args.command == 'reply':
        if pending['id'] != args.id or 'assignment' not in pending or 'reply' in pending:
            raise Refused('no matching outstanding assignment')
        pending.update(reply=reply(pair, args.text if args.text is not None else sys.stdin.read(8193)),
                       received=time.time())
        run.save()
    elif args.command != 'collect':
        raise Refused('unexpected coordinator action')
    return collect(run, pair)


def main(argv=None):
    """Only ask prints a message to forward. Reports stay in the private coordinator session."""
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='command', required=True)
    commands.add_parser('init').add_argument('version')
    for name in ('status', 'serve', 'stop', 'finish', 'inspect', 'ask', 'reply', 'collect'):
        sub = commands.add_parser(name)
        sub.add_argument('directory')
        if name != 'status':
            sub.add_argument('pair', choices=CHECKS)
        if name == 'reply':
            sub.add_argument('id')
            sub.set_defaults(text=None)
    args = parser.parse_args(argv)
    if args.command == 'init':
        print(lifecycle.init(args.version))
        return
    run = lifecycle.load(args.directory)
    if args.command in ('serve', 'stop', 'finish'):
        getattr(lifecycle, args.command)(run, args.pair)
        return
    with run.locked():
        value = report(run) if args.command == 'status' else transition(run, args)
        print(value if args.command == 'ask' else json.dumps(value, indent=2))


if __name__ == '__main__':
    try:
        main()
    except (Refused, OSError, ValueError) as error:
        sys.exit(str(error))
