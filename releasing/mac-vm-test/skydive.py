"""Import a supervised operator's observations into the formal release run.

The operator owns the desktop from issuance until the one stopped reply.
Guest commands independently establish what was installed, running and
preserved. Only the operator can say what they actually saw on screen.
"""

import json
import inference
import sys
import time
import uuid

import brick_timing
from brick_test import artifact, tier
from brick_pool import require_pool
from control import Refused, atomic_json
import skydive_assignment
import skydive_commands
import trial
import trial_commands
from trial_guest import track_desktop
from trial_lifecycle import require_owner
from window_geometry import NoGestureEffect, require_frame_changes


REPLY_LIMIT = 64 * 1024


def reply(pair, checks, text):
    """Parse one redacted reply. Omitted observations stay missing.

    The coordinator transcribes the UI observations, never shell input.
    A partial reply still ends the operator's turn. Rejecting a claim of
    success for lack of evidence mustn't invite another attempt at Send.
    """
    if len(text) > REPLY_LIMIT:
        raise Refused('oversized operator reply')
    value = json.loads(text, object_pairs_hook=trial.unique_fields)
    if (not isinstance(value, dict) or value.keys() - {'report', 'checks', 'stopped', 'automation_failure'}
            or value.get('stopped') is not True or not isinstance(value.get('report'), str)
            or not value['report'].strip() or not isinstance(value.get('checks'), dict)
            or value['checks'].keys() - set(checks)
            or 'automation_failure' in value and value['automation_failure'] not in checks):
        raise Refused('expected a stopped operator, a report and checks for this assignment')
    for key, row in value['checks'].items():
        allowed = {'status', 'detail', 'observations', 'dispatched_before_scope_stop'}
        if key == 'update-relaunch':
            allowed.add('latest')
        if (not isinstance(row, dict) or row.keys() - allowed
                or row.get('status') not in ('pass', 'blocked', 'fail')
                or not isinstance(row.get('detail'), str) or not 0 < len(row['detail'].strip()) <= 4000
                or not isinstance(row.get('latest', ''), str)
                or type(row.get('dispatched_before_scope_stop', False)) is not bool
                or not isinstance(row.get('observations', {}), dict)
                or row.get('observations', {}).keys() - set(skydive_assignment.states(pair, key))
                or any(not isinstance(v, str) for v in row.get('observations', {}).values())):
            raise Refused(f'invalid operator result for {key}')
    return value


def receipt(run, pair, name, value):
    """Materialize the exact inputs to Run's existing receipt checks once per assignment.

    A crash can leave this file behind before the result is saved. Importing
    the same frozen export can reuse it, but never replace different bytes.
    """
    directory = run.directory / pair / run.selected(pair)['pending_task']['id']
    directory.mkdir(mode=0o700, exist_ok=True)
    ref = str((directory / name).relative_to(run.directory))
    if not (directory / name).exists():
        atomic_json(directory / name, value)
    if json.loads(artifact(run.directory, ref)) != value:
        raise Refused(f'{name} differs from earlier import')
    return ref


def cross_check(action, facts, completed):
    """A later probe must use the same baseline the host already observed.

    A plausible pair of snapshots in isolation says nothing about the
    window, session or installation under test if the first one changed.
    """
    if action.endswith('-agent') and 'baseline' in facts:
        side = action.split('-')[0]
        if completed[side]['baseline'] != facts['baseline']:
            raise Refused('agent launch baseline changed')
    if action in ('local-before', 'remote-before'):
        seed = completed['seed-old'][action.split('-')[0]]
        survival = facts['survival']
        if (seed['hosts'] != [survival['old_fixture_host']]
                or seed['sessions'] != [survival['old_session']]):
            raise Refused('survival used a different old session')
    if action in ('after-remove', 'after-uninstall', 'readded'):
        start = 'before-uninstall' if action == 'after-uninstall' else 'before-remove'
        if completed[start]['before'] != facts['before']:
            raise Refused('host menu baseline changed')
    if action in ('local-after', 'remote-after'):
        if completed[action.replace('-after', '-before')]['survival'] != facts['survival']:
            raise Refused('old session baseline changed')
    if action == 'readded' and completed['before-remove']['original'] != facts['original']:
        raise Refused('pre-Remove conversations changed')
    if action in ('preserved', 'resumed', 'reopen') and completed['seed-state']['snapshot'] != facts['original']:
        raise Refused('original session or template changed')
    if action == skydive_commands.FRAMES[-1]:
        frames = [completed[name]['frame'] for name in skydive_commands.FRAMES[:-1]]
        if frames + [facts['frame']] != facts['frames']:
            raise Refused('window measurements changed')
    if action in skydive_commands.FRAMES[1:]:
        first = completed[skydive_commands.FRAMES[0]]['frame']
        if facts['frame']['window_id'] != first['window_id']:
            raise Refused('measured window changed since first marker')


def reconcile(run, pair, steps):
    """Match the ordered guest prefix, even when the old app's update path changed.

    P1 seed failure is the one observation that can be unavailable before a
    later P0 success. Keep that hole explicit. A failed synchronous command
    otherwise ends the reliable prefix, regardless of the operator's report.

    Follow the app's process through every step, as the guest's probe does. It
    may change only where the assignment relaunches it, and has to change
    there. The guest's own tracking can't vouch for a history that reached
    the host altered or incomplete.
    """
    entry = run.selected(pair)
    task = entry['pending_task']

    def expected():
        """Rebuild the remaining order when the action-time default changes the updater branch."""
        groups = skydive_commands.groups(pair, entry['update_path'], task['checks'])
        return [action for group in groups.values() for action in group]

    order = expected()
    completed, failures = {}, {}
    # P2 continues with the app that the installer assignment left running.
    # Its restarts aren't written back to the pair, so importing the same
    # export again starts from the same process.
    followup = 'p2-announcements' in task['checks']
    desktop = {'trial_desktop': entry.get('trial_desktop')} if followup else {}
    for i, step in enumerate(steps):
        action = step['action']
        if i >= len(order) or order[i] != action:
            return completed, failures, 'unexpected order of guest commands'
        facts = step['facts']
        # Even a failed final marker may contain a complete, contradictory
        # trace. Check the individual samples before blaming the release.
        if step.get('ok') is not True and not (action == skydive_commands.FRAMES[-1] and 'frames' in facts):
            timeout = facts.get('upgrade_timeout')
            if pair.startswith('upgrade-') and action == 'restarted' and isinstance(timeout, dict):
                # The report otherwise carries only a reference to the export.
                # Rebuild the diagnostic from the plan and the allowed fields.
                snapshot = trial_commands.upgrade_timeout(
                    run.data['plan']['candidate'].removeprefix('v'), timeout.get('restarted'), timeout)
                task['upgrade_timeout'] = snapshot
                return completed, failures, trial_commands.timeout_reason(snapshot)
            if facts.get('product_failure'):
                failures[action] = facts['product_failure']
            return completed, failures, f'{action} stopped: {step.get("error", "incomplete")}'
        if action == 'seed-old' and facts.get('unavailable'):
            continue
        try:
            if action == 'stage':
                staged = json.loads(artifact(run.directory, task['stage']))
                if staged['ok'] is not True or staged['observations'] != facts:
                    raise Refused('staging evidence changed')
            skydive_commands.validate(run, pair, action, facts)
            cross_check(action, facts, completed)
            if action != 'installed' and (action != 'stage' or followup):
                identity = facts['desktop']
                relaunched = action in ('bell', 'normal', 'launch-again')
                track_desktop(desktop, 'restarted' if relaunched else action, identity)
                if action == 'reopen' and facts['transition']['launched_desktop_pids'] != [identity['pid']]:
                    raise Refused('reopen names another desktop process')
                if action in skydive_commands.COMMON and not followup:
                    entry.update(desktop)
            if action == skydive_commands.FRAMES[-1]:
                try:
                    require_frame_changes(facts['frames'])
                except RuntimeError as error:
                    # A failed Finder delivery check can explain unchanged
                    # bounds. It cannot explain a resize or a control move.
                    visual = task.get('reply', {}).get('checks', {}).get('window-drag', {})
                    if isinstance(error, NoGestureEffect) and visual.get('status') == 'blocked':
                        return completed, failures, str(error)
                    failures[action] = str(error)
                    return completed, failures, f'{action} failed: {error}'
                if step.get('ok') is not True:
                    raise Refused('last window measurement did not complete')
            if action == 'select-update':
                latest = facts['latest']
                if 'latest_at_selection' not in entry:
                    run.select_update(pair, latest)
                if latest != entry['latest_at_selection'] or facts['update_path'] != entry['update_path']:
                    raise Refused('update decision mismatch')
                order = expected()
            completed[action] = facts
        except (KeyError, TypeError, RuntimeError, ValueError, OverflowError) as error:
            return completed, failures, f'{action} evidence rejected: {error}'
    return completed, failures, None


def specific(text):
    """Reject bare acknowledgments. The coordinator still has to judge the actual prose."""
    summary = text.strip().casefold().strip(' .!')
    return bool(summary) and summary not in ('ok', 'yes', 'done', 'pass', 'passed', 'success', 'true', 'confirmed',
                                             'all good', 'as expected', 'looks good', 'works', 'verified')


def assess(entry, key, row, gates, completed, failures, problem, candidate):
    """A green UI report can't overrule a machine contradiction or stand in for a missing command."""
    for action in gates:
        if action in failures:
            return 'fail', failures[action]
    if key == 'update-discovery' and completed.get('select-update', {}).get('update_path') == 'manual':
        return 'fail', 'stable discovery unavailable'
    if row and row['status'] != 'pass':
        return ('fail' if row['status'] == 'fail' else 'could-not-run'), row['detail'].strip()
    for action in gates:
        if action not in completed:
            return 'could-not-run', problem or f'missing {action}'
    if entry['required'][key]['gui'] or key == 'addendum' or key.startswith('extra-'):
        if not row or not specific(row['detail']):
            return 'could-not-run', f'missing operator observation for {key}'
        expected = skydive_assignment.states(entry['id'], key)
        for state in expected:
            if not specific(row.get('observations', {}).get(state, '')):
                return 'could-not-run', f'missing operator observation for {key}/{state}'
        values = {row['observations'][state].strip().casefold() for state in expected}
        if len(expected) > 1 and len(values) == 1:
            return 'could-not-run', f'repeated placeholder for {key}'
        if 'version' in expected:
            target = entry['previous'] if key in ('old-fixture', 'seed-state') else candidate
            if row['observations']['version'].strip() not in (target, target.removeprefix('v')):
                return 'could-not-run', f'unexpected version readout for {key}'
        if key == 'update-relaunch' and entry['update_path'] == 'override':
            latest = completed.get('restarted', {}).get('latest', {}).get('version')
            if not latest or latest != entry['latest_at_selection'] or row.get('latest') != latest:
                return 'could-not-run', 'override removal unproved'
    return 'pass', row['detail'].strip() if row else f'validated guest operations for {key}'


def retain_check(run, pair, key, status, completed):
    """Keep the underlying operator report and command history alongside derived checks.

    The Run importer rechecks signed inputs, fixture cleanliness, continuity
    and reopening. Give it the same receipt shapes the probes produced.
    """
    task = run.selected(pair)['pending_task']
    refs = [task[name] for name in ('stage', 'export', 'report') if name in task]
    before = after = None
    if status == 'pass':
        if key == 'artifact-verification':
            refs.append(receipt(run, pair, 'verification.json', completed['stage']['candidate']))
        elif key == 'fixture-clean':
            refs.append(receipt(run, pair, 'fixture-clean.json', completed['stage']['clean']))
        elif key in ('continuity-before', 'remote-update', 'reopen'):
            samples = completed[key]['continuity']
            before = receipt(run, pair, key + '-before.json', samples['before'])
            after = receipt(run, pair, key + '-after.json', samples['after'])
            if key == 'reopen':
                refs.append(receipt(run, pair, 'app-reopen-transition.json', completed[key]['transition']))
    return refs, before, after


def stops_pair(entry, key):
    """Say whether a check that didn't pass, or a tool error in it, ends the whole pair.

    P1 and P2 only lose their own check and what depends on it. The
    guest-native runner does the same for P1, but a P2 tool failure still
    stops its pair. The operator can still stop a pair in any tier by
    naming an `automation_failure`, which is how a login or permission
    prompt is reported.
    """
    return tier(entry, key) in ('P0', 'bonus')


def record(run, pair, completed, failures, problem):
    """Import in the original order, including an old-session failure before a working upgrade.

    Run.settle owns dependent skips. It runs after each import. Already
    saved rows survive an interrupted import and must never be replaced.

    A missing or contradicted check fences the pair only where `stops_pair`
    says so. Elsewhere it could not run, and P2, ordinary cleanup and later
    bonus pairs stay available.
    """
    entry = run.selected(pair)
    task = entry['pending_task']
    answer = task['reply']
    gates = skydive_commands.gates(pair, entry['update_path'], task['checks'])
    # Run.record saves each result before journaling and settling its
    # dependents. A crash in between must not send us into a blocked check.
    run.settle()
    automation = task.get('import_failure', answer.get('automation_failure'))
    for key in task['checks']:
        row = answer['checks'].get(key)
        if key in entry['results']:
            if key == automation:
                break
            if entry['results'][key]['status'] != 'pass' and stops_pair(entry, key):
                break
            continue
        if not run.in_scope(tier(entry, key)) and not (row and row.get('dispatched_before_scope_stop')):
            continue
        status, detail = assess(entry, key, row, gates[key], completed, failures, problem,
                                run.data['plan']['candidate'])
        if key == automation and not any(action in failures for action in gates[key]):
            status, detail = 'could-not-run', answer['report'][:4000]
        refs, before, after = retain_check(run, pair, key, status, completed)
        if (problem and status == 'could-not-run' and not row and stops_pair(entry, key)
                and not failures and not automation):
            automation = task['import_failure'] = key
        try:
            run.operator_record(pair, key, status, detail, refs, before=before, after=after)
        except Refused as error:
            # A cross-check such as continuity can only be assessed against
            # earlier accepted results. Keep the contradiction.
            if status != 'pass' or key in entry['results']:
                raise
            status = 'could-not-run'
            if stops_pair(entry, key):
                automation = task['import_failure'] = key
            run.operator_record(pair, key, status, str(error)[:4000], refs)
        if automation == key or (status != 'pass' and stops_pair(entry, key)):
            break
    if automation:
        entry['automation_failure'] = dict(check_id=automation, kind='harness-failure', status='could-not-run',
                                           detail=problem or answer['report'][:4000])


def collect(run, pair):
    """Retry only the read of a frozen guest export after a transport interruption."""
    entry = run.selected(pair)
    task = entry['pending_task']
    if 'reply' not in task:
        if 'assignment' in task:
            raise Refused('wait for the outstanding stopped reply')
        task.update(received=time.time(), reply=dict(report='staging interrupted', checks={}))
        if stops_pair(entry, task['checks'][0]):
            task['reply']['automation_failure'] = task['checks'][0]
        run.save()
    if 'export' not in task:
        with brick_timing.phase(run, 'export', pair):
            trial.transfer(run, pair, 'export')
    # A P0 receipt lost after Send invalidates P0 but must not prevent
    # collection of the separately dispatched P2 assignment.
    current = {task[key]: entry['evidence'][task[key]] for key in ('stage', 'export') if key in task}
    if not run.result_evidence_retained({'sha256': current}):
        raise Refused('missing or changed evidence before import')
    body = json.loads(artifact(run.directory, task['export']))
    if body.get('ok') is not True:
        raise Refused('guest export incomplete')
    steps, monitor = body['steps'], body['monitor']
    if 'report' not in task:
        task['report'] = receipt(run, pair, 'operator.json', dict(
            run_id=run.data['run_id'], pass_id=pair, task_id=task['id'], assignment=task.get('assignment'),
            checks=task['checks'], reply=task['reply']))
        task['timing'] = trial.timeline(run, pair, task, steps, monitor)
        task['timing'].update(brick_timing.guest_actions(steps, body.get('in_flight')))
        run.save()
    if any(event.get('task_id') != task['id'] for event in monitor['events']):
        prefix, interruption = [], 'wrong assignment in monitor history'
    else:
        prefix, interruption = trial.observed_prefix(run, pair, monitor, steps)
    completed, failures, problem = reconcile(run, pair, prefix)
    task['monitor'] = dict(healthy=monitor['healthy'], gaps=monitor['gaps'])
    if 'control' in body:
        task['monitor'].update(control=body['control'], panel_error=body.get('panel_error'))
        task['timing']['panel_startup_seconds'] = body.get('panel_startup_seconds')
    if body.get('in_flight'):
        task['monitor']['interrupted_step'] = body['in_flight']
        problem = problem or 'unfinished guest action'
    if problem or interruption:
        task['monitor']['evidence_problem'] = problem or interruption
    record(run, pair, completed, failures, problem or interruption)
    if task.get('owner_lost'):
        # Lost supervision fences any next assignment even if the entire
        # prefix happened to be observable. Preserve earlier product facts.
        entry.setdefault('automation_failure', dict(check_id='operator-owner', kind='harness-failure',
                                                     status='could-not-run', detail='foreground owner lost'))
    return archive(run, pair)


def archive(run, pair):
    """Keep the assignment and any unverified product claims even if its export was lost."""
    entry = run.selected(pair)
    task = entry['pending_task']
    for key, row in task['reply']['checks'].items():
        if (row['status'] == 'fail' and key != 'old-sessions'
                and entry['results'].get(key, {}).get('status') != 'fail'):
            entry.setdefault('unverified_failures', []).append(
                dict(identity={'check_id': key}, detail=row['detail']))
    entry.setdefault('tasks', []).append(entry.pop('pending_task'))
    run.save()
    run.settle()
    return entry['results']


def addendum(run):
    """Catch missing bonus instructions before a new boot and again at dispatch."""
    try:
        text = artifact(run.directory, 'addendum.md', limit=32768).decode()
    except (OSError, UnicodeError, Refused) as error:
        raise Refused('need a readable addendum.md within 32 KiB') from error
    if not text.strip():
        raise Refused('bonus assignments require a filled addendum.md')
    return text


def transition(run, args):
    """Advance one assignment under Run's lock. Only ask returns instructions.

    Reserve before staging so even a failed stage can only be collected.
    Recheck the external send boundary after the potentially long staging
    step and before the operator receives any instructions for P2.
    """
    pair = args.pass_id
    entry = run.selected(pair)
    if not run.skydive or entry['phase'] != 'ready' or not entry.get('guests'):
        raise Refused('a prepared Skydive release pair is required')
    pending = entry.get('pending_task')
    if args.command == 'ask':
        if pending:
            raise Refused('assignment already started')
        require_owner(run)
        require_pool(run, entry)
        inference.require_live(run, pair, entry)
        checks = run.operator_checks(pair)
        task = dict(id=f'{pair}-{uuid.uuid4().hex[:8]}', checks=checks, started=time.time())
        if 'addendum' in checks:
            task['addendum'] = addendum(run)
        entry['pending_task'] = task
        run.save()
        with brick_timing.phase(run, 'stage', pair):
            stage = trial.transfer(run, pair, 'stage')
        if stage.get('ok') is not True:
            raise Refused('staging failed, collect diagnostics')
        skydive_commands.validate(run, pair, 'stage', stage['observations'])
        require_owner(run)
        require_pool(run, entry)
        inference.require_live(run, pair, entry)
        if 'p2-feedback-send' in checks:
            run.require_operator_setup(feedback=True)
            reason = run.chain_block(pair, 'p2-feedback-send', 'pass')
            if reason:
                raise Refused(reason)
        task['assignment'] = skydive_assignment.assignment(run, pair, task['id'], checks)
        # Exclude staging from the handoff interval, even on a slow guest.
        task['issued'] = time.time()
        run.save()
        return task['assignment']
    if not pending:
        raise Refused('no outstanding assignment')
    if args.command == 'reply':
        if pending['id'] != args.id or 'assignment' not in pending or 'reply' in pending:
            raise Refused('no matching outstanding assignment')
        text = getattr(args, 'text', None)
        value = reply(pair, pending['checks'], text if text is not None else sys.stdin.read(REPLY_LIMIT + 1))
        pending.update(reply=value, received=time.time())
        run.save()
    try:
        require_owner(run)
        require_pool(run, entry)
    except Refused:
        # A lost owner cannot drive more work. The stopped operator's
        # existing evidence can still be exported from the bound guests
        # after explicit reconciliation, without replaying any action.
        if args.command != 'collect' or ('assignment' in pending and not pending.get('reply', {}).get('stopped')):
            raise
        pending['owner_lost'] = True
        run.save()
    if args.command == 'inspect':
        return trial.transfer(run, pair, 'inspect')
    if args.command not in ('reply', 'collect'):
        raise Refused('unexpected coordinator action')
    if args.command == 'collect' and getattr(args, 'failed_export', None):
        identity, reason = args.failed_export
        if (identity != pending['id'] or not pending.get('collection_error') or not 0 < len(reason.strip()) <= 1000
                or ('assignment' in pending and not pending.get('reply', {}).get('stopped'))):
            raise Refused('need the matching failed collection, a stopped operator and the reason export is lost')
        # The user may have already sent feedback. Retain the entire
        # stopped reply, fence the pair and never manufacture a verdict.
        pending['export_loss'] = reason
        entry['automation_failure'] = dict(check_id='operator-export', kind='harness-failure',
                                           status='could-not-run', detail=reason)
        run.note('decision', f'Lost export for {identity}. See private assessment before cleanup.')
        return archive(run, pair)
    try:
        return collect(run, pair)
    except Exception as error:
        if 'pending_task' in entry and 'reply' in pending:
            pending['collection_error'] = type(error).__name__
            run.save()
        raise
