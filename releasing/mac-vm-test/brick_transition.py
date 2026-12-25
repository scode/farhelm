"""The short path between supervised assignments.

Only the coordinator can judge whether the operator described each UI
state. Import ends with the evidence for that decision. Advance starts
with the ID the coordinator inspected, in a new foreground session.
"""

from argparse import Namespace
from contextlib import ExitStack
import json
import sys

import brick_pool
from brick_test import artifact, subset, supervise, tier
import brick_timing
from control import Refused
import skydive
from trial_lifecycle import require_owner


def following(run, pair, task, *, preview=False):
    """Return the next pair, this pair for P2, or None at the end of scope.

    This is a preview under the workflow lock. Cleanup, preparation
    and ask still own their respective evidence and authorization gates.
    """
    entry = run.selected(pair)
    if not run.skydive or entry['phase'] != 'ready' or entry.get('pending_task'):
        raise Refused('need a ready pair without outstanding work')
    if (not task or not task.get('reply', {}).get('stopped') or not task.get('export')
            or not task.get('report') or task.get('export_loss')):
        raise Refused('need a stopped, exported assignment')
    # The operator can stop input while a guest action is still in
    # flight. A recorded P1 or P2 result alone would allow cleanup.
    if task.get('monitor', {}).get('interrupted_step'):
        raise Refused('investigate interrupted guest action before continuing')
    require_owner(run)
    brick_pool.require_pool(run, entry)
    run.require_no_failure()
    if any(run.in_scope(tier(entry, key)) and key not in entry['results'] for key in entry['required']):
        if run.operator_checks(pair, preview=True)[0] != 'p2-feedback-send':
            raise Refused('investigate incomplete assignment')
        return pair
    # During advance, cleanup itself re-reads the evidence.
    if preview and not run.cleanup_evidence_complete(entry):
        raise Refused('investigate failed or incomplete evidence before cleanup')
    pending = brick_pool.available(run)
    if pending and run.selected(pending[0])['priority'] == 'bonus':
        if not run.p0_executable_complete():
            raise Refused('bonus work blocked by incomplete P0 evidence')
        skydive.addendum(run)
    return pending[0] if pending else None


def retire(run, args, started):
    """Only the latest inspected reply can release the old pair.

    A stale command from before P2 must not delete the pair after P2.
    Run.cleanup checks the evidence and the controller verifies absence
    before returning. There is no automatic failed-pair discard here.
    """
    entry = run.selected(args.pass_id)
    if not run.skydive or not entry['tasks'] or entry['tasks'][-1]['id'] != args.id:
        raise Refused('expected the last inspected Skydive assignment ID')
    target = following(run, args.pass_id, entry['tasks'][-1])
    if target != args.next_pair or target == args.pass_id:
        raise Refused('not the next pair in scope, check brief before continuing')
    brick_pool.require_pool(run, run.selected(target))
    with brick_timing.phase(run, 'cleanup', args.pass_id, started=started):
        run.cleanup(args.pass_id)
    return target


def serve(run, args, started):
    """Own the visible guest until every Tart child exits, even after a failed ask.

    Hold the workflow lock through the lease handoff and preparation. This
    keeps a competing serve from briefly posing as a lost owner. Waiting
    is safe because the outgoing owner needs no workflow lock to exit.
    Guest-native retains its separate lease during test.
    """
    processes = []
    lease = None
    advance = args.action == 'advance'
    with ExitStack() as stack, run.inference:
        try:
            with run.locked():
                pair = retire(run, args, started) if advance else args.pass_id
                if run.skydive:
                    if run.selected(pair)['phase'] != 'pending':
                        raise Refused('cannot replace an existing owner')
                    with brick_timing.phase(run, 'owner-handoff', pair):
                        lease = stack.enter_context(run.tester_owner(args.pass_id if advance else None))
                        lease.truncate(0)
                with brick_timing.phase(run, 'prepare', pair, started=None if advance else started):
                    run.prepare(pair, processes, getattr(args, 'headless', False))
                if not advance:
                    print(json.dumps(run.report(), indent=2), flush=True)
            if advance:
                # Give a queued scope stop a chance to take effect. Ask
                # reloads the workflow and checks scope on the new pair.
                with run.locked(), brick_timing.phase(run, 'ask', pair):
                    output = skydive.transition(run, Namespace(command='ask', pass_id=pair))
                    print(output, flush=True)
        except BaseException as error:
            print(f'Transition failed: {error}. Inspect {run.directory} before any further action. '
                  'Started guests remain supervised.', file=sys.stderr, flush=True)
            raise
        finally:
            supervise(processes)
            if lease is not None:
                # Sign off on the children even if the original print
                # failed and the coordinator recovered the saved assignment.
                lease.write(pair)
                lease.flush()


def progress(run, report):
    """Render progress without treating a missing result as a blocked test.

    Use the named projections from report for the tiered checks. A
    successful bonus result also needs a fresh verdict on its bytes.
    """
    lines = ['| Tier | Check | Result | Reason |', '| --- | --- | --- | --- |']

    def row(priority, label, result, reason=''):
        """Keep multi-line diagnostics inside one cell. The full detail stays in report.json."""
        reason = ' '.join(reason.split()).replace('|', r'\|')
        lines.append(f'| {priority} | {label} | {result} | {reason[:180]} |')

    def check(priority, label, entry, keys, verdict):
        """Preserve failures and settled skips even if the scope later narrows."""
        results = [entry['results'][key] for key in keys if key in entry['results']]
        blocked = next((result for result in results if result['status'] != 'pass'), None)
        if verdict == 'fail':
            row(priority, label, 'Failed', next((v['detail'] for v in results if v['status'] == 'fail'), ''))
        elif verdict == 'pass':
            row(priority, label, 'Passed')
        elif blocked:
            row(priority, label, 'Could not run', blocked['detail'])
        elif not run.in_scope(priority):
            row(priority, label, 'Intentional skip', run.scope_label())
        elif len(results) < len(keys) and entry['phase'] in ('pending', 'preparing'):
            row(priority, label, 'Not yet run')
        elif len(results) < len(keys):
            # The installer seeds P1 before P0 restarts. Losing that seed
            # doesn't explain why the supervisor checks weren't reached.
            missing = next(key for key in keys if key not in entry['results'])
            if priority in ('P1', 'P2'):
                block = run.dead_end(entry['id'], missing)
            else:
                block = run.order_block(entry['id'], missing, (priority,))
            # A stopped pair can stay up for a long time while somebody
            # investigates it. Name the blocker now, not once it's deleted.
            # An unfinished guest action stops all later assignments too.
            interrupted = run.interrupted_action(entry)
            if not (block or interrupted or entry['phase'] in ('failed', 'deleted') or entry.get('preparation_error')
                    or entry.get('automation_failure')):
                row(priority, label, 'Not yet run')
                return
            cause = block[1][1] if block and block[1] else entry.get('automation_failure', {}).get('check_id')
            reason = ('preparation failed' if entry.get('preparation_error') else
                      'a guest action was left unfinished' if interrupted else 'pair closed before check')
            row(priority, label, 'Could not run', f'not reached, stopped at {cause}' if cause else reason)
        else:
            row(priority, label, 'Could not run', 'missing or invalid evidence')

    for priority, named in run.named_checks().items():
        for label, pair, keys in named:
            if pair not in report['passes']:
                row(priority, label, 'Intentional skip', run.planned_discovery_skip())
                continue
            entry = report['passes'][pair]
            check(priority, label, entry, keys or list(entry['required']), report[priority.lower()]['checks'][label])
    for pair, entry in report['passes'].items():
        if entry['priority'] != 'bonus':
            continue
        if pair in report.get('excluded_history', []):
            row('bonus', pair, 'Intentional skip', 'historical baseline excluded by request')
        elif not entry['results']:
            check('bonus', pair, entry, list(entry['required']), entry['verdict'])
        else:
            # Later continuity milestones are meaningless in isolation.
            # Keep the preceding samples when rechecking each one.
            milestones = []
            for key, spec in entry['required'].items():
                if spec['continuity']:
                    milestones.append(key)
                keys = milestones if spec['continuity'] and key in entry['results'] else [key]
                check('bonus', f'{pair}/{key}', entry, [key], run.verdict(subset(entry, keys)))
    return '\n'.join(lines)


def compact(value, limit):
    """Mark excerpts explicitly so a clipped receipt sends the reader back to the original."""
    text = json.dumps(value, separators=(',', ':'))
    return text if len(text) <= limit else text[:limit] + '… [inspect full evidence]'


def receipts(run, task):
    """Show the ordered guest samples alongside the importer's independent decisions.

    An OK here means only that the guest completed that action. The
    host can still reject the receipt or an observation can be missing.
    """
    if 'export' not in task:
        return 'No export.'
    try:
        body = json.loads(artifact(run.directory, task['export']))
        lines = []
        for step in body['steps'][:64]:
            sample = {k: step[k] for k in ('action', 'ok', 'started', 'at', 'wait_seconds', 'error') if k in step}
            facts = {k: v for k, v in step['facts'].items() if k not in ('homes', 'frames')}
            if 'clean' in facts:
                facts['clean'] = facts['clean']['clean']
            lines.append(compact(sample, 240) + ' ' + compact(facts, 720))
        if len(body['steps']) > len(lines):
            lines.append('Additional steps in export.')
        return '\n'.join(lines)
    except (OSError, KeyError, TypeError, ValueError, Refused):
        return 'Could not read guest receipts. Inspect the export.'


def brief(run, pair):
    """Save the complete report and print a bounded view of the latest assignment.

    This command never talks to the guests, replays instructions or
    interprets testimony. It copies the pending assignment verbatim
    from workflow.json to report.json if the original output was lost.
    """
    if not run.skydive:
        raise Refused('brief requires a supervised Skydive run')
    entry = run.selected(pair)
    report = run.status()
    task = entry.get('pending_task') or (entry['tasks'][-1] if entry['tasks'] else {})
    try:
        target = following(run, pair, task, preview=True)
        if target == pair:
            action = 'Inspect before separate P2 ask on this pair.'
        elif target:
            action = f"After inspection: advance DIR {pair} {task['id']} {target}"
        else:
            action = 'No further pair in scope. Inspect and finish cleanup.'
    except (Refused, OSError, ValueError) as error:
        action = f'Check status: {error}'
    binding = dict(run=run.data['run_id'], pair=pair, phase=entry['phase'], scope=report['scope'],
                   candidate=report['plan']['candidate'], previous=entry['previous'],
                   window=entry.get('guests', {}).get('mac', {}).get('name'),
                   peer=entry.get('ssh', {}).get('alias'), assignments=report['assignments'],
                   pending=bool(entry.get('pending_task')), pool=report['pool'])
    if 'inference_live' in report['passes'][pair]:
        binding['inference_live'] = report['passes'][pair]['inference_live']
    validation = {key: value['status'] for key, value in entry['results'].items()}
    summary = {k: task[k] for k in ('id', 'stage', 'report', 'export', 'monitor', 'timing', 'owner_lost',
                                    'collection_error', 'export_loss') if k in task}
    verdicts = dict(requested=report['requested_verdict'], full=report['verdict'],
                    automation=report['automation']['verdict'], claims=report['promotion_blocked_pending_review'],
                    **{tier: report[tier]['verdict'] for tier in ('p0', 'p1', 'p2')})
    sections = [compact(binding, 1024), compact(summary, 2048), compact(verdicts, 512),
                'Imported results ' + compact(validation, 1536), progress(run, report),
                'Stopped reply ' + compact(task.get('reply'), 8192), 'Guest receipts', receipts(run, task)]
    output = '\n'.join(sections)
    if len(output) > 32768:
        output = output[:32768] + '\nTruncated. Inspect report.json and the original receipts before proceeding.'
    return output + '\n' + action[:512]
