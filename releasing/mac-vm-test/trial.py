"""Coordinate the conversational P0 rehearsal. See TRIAL.md before starting.

The coordinator interprets the operator's prose. The CLI remembers who owes
a reply and which independent probes succeeded. Nothing here imports a
checkpoint into the release tester or issues a release verdict.
"""

import argparse
import hashlib
import json
import sys
import uuid

from brick_test import ORIGIN, artifact, download
from control import Refused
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


def next_step(entry, pair):
    """Keep release selection at the action boundary and probes between handoffs.

    Operator actions are intentionally absent. A coordinator can split a
    scenario across several replies without advancing a command check.
    """
    for check, last in CHECKS[pair].items():
        result = entry['observations'].get(check)
        if not result:
            break
        if result['status'] != 'pass':
            return None, None
    else:
        return None, None

    steps = ['stage', 'installed', 'launch']
    if pair != 'p0-fresh':
        if pair == 'p0-installer-upgrade':
            steps.append('old-remote')
        steps.append('select-update')
        if pair == 'p0-installer-upgrade':
            steps.append('upgrade')
        elif entry.get('update_path') == 'override':
            steps.append('override')
        elif entry.get('update_path') == 'manual':
            steps.append('discovery unavailable')
        steps += ['pending', 'restarted', 'local', 'remote', 'local-agent', 'remote-agent']
    for step in steps:
        if step == 'select-update':
            if 'latest_at_selection' not in entry:
                return check, step
        elif step not in entry.get('probes', {}):
            return check, step
        if step == last:
            return check, 'result'


def report(run):
    """Show every result, including an absent prerelease pair and lost evidence."""
    checks, pairs = {}, {}
    for pair, names in CHECKS.items():
        if pair not in run.data['plan']['p0_sequence']:
            checks['click-to-upgrade'] = {'status': 'skipped', 'detail': 'stable discovery only'}
            continue
        entry = run.selected(pair)
        pairs[pair] = {key: entry[key] for key in (
            'phase', 'previous', 'latest_at_selection', 'update_path', 'pending_task',
            'tasks', 'in_flight', 'probes', 'preparation_error', 'trial_setup_error', 'guests', 'ssh') if key in entry}
        pairs[pair]['next_check'], pairs[pair]['next_probe'] = next_step(entry, pair)
        blocked = entry.get('preparation_error') or entry.get('trial_setup_error')
        for check in names:
            result = entry['observations'].get(check)
            if result:
                row = result.copy()
                if not run.result_evidence_retained(row):
                    row['evidence_problem'] = 'missing or changed evidence'
                    if row['status'] == 'pass':
                        row['status'] = 'blocked'
            elif blocked:
                row = {'status': 'blocked', 'detail': f'depends on {blocked}'}
            else:
                row = {'status': 'not yet run'}
            checks[check] = row
            if row['status'] in ('fail', 'blocked') and not blocked:
                blocked = check
    return {'mode': 'P0 rehearsal only', 'candidate': run.data['plan']['candidate'],
            'pairs': pairs, 'checks': checks}


def note(text):
    """Allow literal stdin so operator text never needs shell interpolation."""
    value = (text if text is not None else sys.stdin.read(4097)).strip()
    if not value or len(value) > 4096:
        raise Refused('supply a nonempty note of at most 4096 characters')
    return value


def transition(run, args):
    """Run under the trial lock. Persist the assignment before giving it out.

    If a command dies midway, even a missing receipt cannot prove that it
    never acted. Leave the marker for diagnosis and allow a blocked result.
    """
    pair = args.pair
    entry = run.selected(pair)
    if entry['phase'] != 'ready' or not entry.get('guests'):
        raise Refused('this pair is not ready')
    pending = entry.get('pending_task')
    if args.command == 'reply':
        if not pending or args.id != pending['id']:
            raise Refused('no matching assignment; reconcile before continuing')
        entry['tasks'].append(dict(pending, reply=note(args.text)))
        del entry['pending_task']
        run.save()
        return entry['tasks'][-1]
    if args.command == 'guest' and args.action == 'inspect':
        return trial_guest.execute(run, pair, 'inspect')
    if pending:
        raise Refused('wait for the outstanding reply')
    check, expected = next_step(entry, pair)
    if not check:
        raise Refused('no remaining check on this pair')
    if args.command == 'result':
        return record(run, entry, pair, args, check, expected)
    if entry.get('in_flight'):
        raise Refused('uncertain command outcome; inspect and record the interruption')
    if args.command == 'ask':
        entry['pending_task'] = {'id': uuid.uuid4().hex[:8], 'check': check,
                                 'before': expected, 'assignment': note(args.text)}
        run.save()
        return entry['pending_task']
    action = args.action if args.command == 'guest' else args.command
    if action != expected:
        raise Refused(f'{check} expects {expected}')
    # A reply about installation can't also be the operator's account of
    # Restart, or of an app that had yet to launch when they replied.
    if action not in ('stage', 'launch', 'upgrade', 'select-update') and not any(
            task['before'] == action for task in entry['tasks']):
        raise Refused(f'collect the operator observation before {action}')
    if action == 'select-update':
        run.select_update(pair, download(ORIGIN + '/latest').decode().strip())
        return {key: entry[key] for key in ('latest_at_selection', 'update_path')}
    entry['in_flight'] = action
    run.save()
    receipt = trial_guest.execute(run, pair, action)
    ref = receipt['evidence']
    raw = artifact(run.directory, ref)
    body = json.loads(raw)
    if (body.get('ok') is not True or body.get('action') != action or body.get('pass_id') != pair
            or body.get('run_id') != run.data['run_id']):
        raise Refused('guest evidence does not match this probe')
    entry.setdefault('probes', {})[action] = {'file': ref, 'digest': hashlib.sha256(raw).hexdigest()}
    del entry['in_flight']
    run.save()
    return receipt


def record(run, entry, pair, args, check, expected):
    """Keep the operator account separate from machine evidence.

    Successful probes are necessary but cannot establish what was visible.
    The coordinator must judge the replies before claiming a trial success.
    """
    if args.check != check:
        raise Refused(f'next check is {check}')
    tasks = [task for task in entry['tasks'] if task['check'] == check]
    replies = [task['id'] for task in tasks]
    if args.status == 'pass' and (pair == 'p0-fresh' or entry.get('update_path') == 'override'):
        if not any(task['before'] == 'result' for task in tasks):
            raise Refused('collect the final UI observation after launch or override removal')
    if args.status == 'pass' and (not replies or expected != 'result' or entry.get('in_flight')):
        raise Refused('need operator observation and completed independent checks')
    hashes = {v['file']: v['digest'] for v in entry.get('probes', {}).values()}
    for ref in args.evidence:
        if not ref.startswith(pair + '/') or '..' in ref.split('/'):
            raise Refused('use evidence from this pair')
        hashes.setdefault(ref, hashlib.sha256(artifact(run.directory, ref)).hexdigest())
    row = dict(status=args.status, detail=note(args.text), replies=replies, sha256=hashes)
    if args.status == 'pass' and not run.result_evidence_retained(row):
        raise Refused('evidence changed; inspect before reporting')
    entry['observations'][check] = row
    run.save()
    return row


def main(argv=None):
    """Use only trial storage, even for status and shutdown."""
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest='command', required=True)
    commands.add_parser('init').add_argument('version')
    for name in ('status', 'serve', 'stop', 'finish', 'guest', 'ask', 'reply', 'select-update', 'result'):
        sub = commands.add_parser(name)
        sub.add_argument('directory')
        if name != 'status':
            sub.add_argument('pair', choices=CHECKS)
        if name == 'guest':
            sub.add_argument('action', choices=trial_guest.ACTIONS)
        if name == 'reply':
            sub.add_argument('id')
        if name == 'result':
            sub.add_argument('check')
            sub.add_argument('status', choices=('pass', 'fail', 'blocked'))
            sub.add_argument('--evidence', action='append', default=[])
        if name in ('ask', 'reply', 'result'):
            sub.add_argument('text', nargs='?')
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
        print(json.dumps(value, indent=2))


if __name__ == '__main__':
    try:
        main()
    except (Refused, OSError, ValueError) as error:
        sys.exit(str(error))
