"""Speculative work for a supervised brick run.

The pool owns at most one future headless peer. The foreground serve
command always owns the visible Mac. A reservation leaves the pass pending
so it cannot satisfy an ordering gate or accept an operator assignment.
"""

from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager, ExitStack
import fcntl
import json
import subprocess
import sys
import uuid

import brick_timing
from control import Refused


def bases(run, roles):
    """Check both source images before cloning either, and again at promotion."""
    profile = run.profile.values
    inspector = run.control()
    result = {}
    for role in roles:
        base = (profile.get('remote_mac_base', profile['mac_base']) if role == 'remote-mac'
                else profile[role + '_base'])
        name = base['name']
        if inspector.identity(name).lower() != base['mac_address']:
            raise Refused('prepared base hardware identity changed')
        value = json.loads(inspector.command('get', name, '--format', 'json', capture_output=True).stdout)
        if value['State'] != 'stopped':
            raise Refused('prepared base must remain stopped')
        result[role] = name
    return result


def initialize(control):
    """Persist the ownership boundary before issuing the first clone command."""
    control.directory.mkdir(mode=0o700)
    control.data = {'format': 1, 'run_id': str(uuid.uuid4()), 'vms': {}}
    control.save()


@contextmanager
def lease(run):
    """A replacement pool cannot adopt a dead owner's live Tart children."""
    with (run.directory / '.pool.lock').open('a') as stream:
        fcntl.flock(stream, fcntl.LOCK_EX | fcntl.LOCK_NB)
        yield


def require_pool(run, entry):
    """Fail closed on owner loss even after the warm peer joined an active pair."""
    if entry.get('reserve') != 'peer':
        return
    try:
        with lease(run):
            raise Refused('headless peer owner missing, reconcile before continuing')
    except BlockingIOError:
        return


def available(run):
    """Keep scope and scheduling separate. Only future, untouched pairs qualify."""
    return [key for key, entry in run.data['passes'].items()
            if entry['phase'] == 'pending' and run.in_scope(entry['priority']) and not run.history_excluded(key)]


def park_next(run):
    """Claim one pair's disks. A slow clone mustn't stall a reply or scope stop.

    The reservation records intent. Only the locked manifest establishes
    whether both clones actually exist. Activation and drain wait on that
    manifest, so neither can race a clone or mistake it for an untouched pair.
    """
    from brick_test import pass_roles

    with ExitStack() as stack:
        with run.locked():
            if run.data.get('pool') != 'running':
                return False
            pair = next((key for key in available(run) if 'reserve' not in run.selected(key)), None)
            if not pair:
                return False
            run.budget()
            sources = bases(run, pass_roles(pair))
            control = run.control(run.directory / pair)
            initialize(control)
            stack.enter_context(control.locked())
            run.selected(pair)['reserve'] = 'disks'
            run.save()
        with brick_timing.phase(run, 'park', pair):
            for role, source in sources.items():
                control.clone(role, source)
    return True


def room_for_peer(control, role):
    """Skip speculation unless macOS can cover the peer with free or reclaimable memory.

    This is a snapshot. Budget the whole configured VM and leave another
    guest's worth for the host. Ordinary on-demand boot remains available.
    """
    try:
        config = control.tart_home / 'vms' / control.owned(role) / 'config.json'
        size = json.loads(config.read_text())['memorySize']
        output = subprocess.check_output(['/usr/bin/vm_stat'], text=True, timeout=5)
        header, *lines = output.splitlines()
        page = int(header.split('page size of ')[1].split()[0])
        counts = dict(line.split(':', 1) for line in lines if ':' in line)
        reclaimable = sum(int(counts[key].strip().rstrip('.')) for key in ('Pages free', 'Pages inactive'))
        return type(size) is int and 0 < size * 2 <= page * reclaimable
    except (IndexError, KeyError, OSError, ValueError, TypeError, subprocess.SubprocessError):
        return False


def advance(run, children):
    """Park the plan and warm only the next peer while an assignment can run.

    Reserve under the workflow lock. Keep the pair lock through boot but
    release the workflow lock first so ask, reply and status needn't wait
    for SSH readiness. No code under just the pair lock takes the workflow
    lock. Promotion and drain both acquire the locks in the same order.
    """
    from brick_test import pass_roles

    if park_next(run):
        return True
    with ExitStack() as stack:
        with run.locked():
            if run.data.get('pool') != 'running':
                return False
            pending = available(run)
            if not pending:
                return True
            active = [key for key, row in run.data['passes'].items() if row['phase'] == 'ready']
            if len(active) != 1:
                return True
            pair = pending[0]
            entry = run.selected(pair)
            if entry.get('reserve') != 'disks' or any(
                    row.get('reserve') == 'peer' and row['phase'] == 'pending'
                    for row in run.data['passes'].values()):
                return True
            role = pass_roles(pair)[1]
            if role == 'remote-mac' and 'remote-mac' in pass_roles(active[0]):
                return True
            run.budget()
            control = run.control(run.directory / pair)
            stack.enter_context(control.locked())
            if not room_for_peer(control, role):
                entry['reserve'] = 'cold'
                run.save()
                run.note('decision', f'Keep {pair} stopped. Memory headroom for another peer was not established.')
                return True
            entry['reserve'] = 'peer'
            run.save()
        try:
            with brick_timing.phase(run, 'warm', pair):
                control.start(role, headless=True)
                control.ready(role, 120)
                control.data['warmed'] = role
                control.save()
        finally:
            children.extend(control.processes)
    return True


def use_reserve(run, entry, control, sources):
    """Require the original stopped primary and, if warm, a supervised peer."""
    if entry.get('reserve') not in ('disks', 'cold', 'peer'):
        raise Refused('incomplete reservation, inspect and drain')
    for role, source in sources.items():
        control.owned(role)
        if control.data['vms'][role]['source'] != source:
            raise Refused('reserved guest source changed')
    require_pool(run, entry)
    if entry['reserve'] == 'peer':
        peer = next(role for role in sources if role != 'mac')
        if control.data.get('warmed') != peer:
            raise Refused('headless peer did not finish warming')
        return (peer,)
    return ()


def drain(run):
    """Retire only unused reservations. An activated pass always needs normal cleanup.

    Archive its manifest separately so a later scope expansion can create
    fresh disks without losing evidence or reviving an old identity.
    """
    if not run.skydive:
        raise Refused('only formal Skydive runs can have reservations')
    if 'pool' not in run.data:
        return
    run.data['pool'] = 'stopped'
    run.save()
    for pair, entry in run.data['passes'].items():
        if entry['phase'] != 'pending' or 'reserve' not in entry:
            continue
        control = run.control(run.directory / pair)
        with control.locked():
            control.retire_pair(tuple(control.data['vms']))
            archive = f"retired-{control.data['run_id']}"
            control.directory.rename(run.directory / archive)
            entry.setdefault('retired', []).append(archive)
            del entry['reserve']
            run.save()
            run.note('decision', f'Retired unused reservation for {pair}, manifest in {archive}.')


def prepare_public_inputs(run, pairs):
    """Keep the source snapshot stable while the owner reloads its workflow."""
    from skydive_inputs import prepare_inputs
    with brick_timing.phase(run, 'prefetch'):
        return prepare_inputs(run, pairs)


def serve(run):
    """Hold one foreground lease until every prestarted child exits, including on error."""
    from brick_test import supervise
    from copy import copy

    children = []
    with ExitStack() as stack:
        with run.locked():
            if not run.skydive or run.data.get('pool'):
                raise Refused('pool requires a new Skydive run without a prior pool')
            # Check first, or a duplicate invocation could briefly pass
            # for the missing original owner during promotion.
            stack.enter_context(lease(run))
            run.require_operator_setup(feedback=run.in_scope('P2'))
            run.budget()
            pairs = available(run)
            run.data.update(pool='running', format=3)
            run.save()
        try:
            # Public inputs can take longer than all the disk clones. The
            # activation path can always fall back to a cold verification.
            with ThreadPoolExecutor(max_workers=1) as worker:
                prefetch = worker.submit(prepare_public_inputs, copy(run), pairs)
                while advance(run, children):
                    if prefetch and prefetch.done():
                        with run.locked():
                            run.data['prefetch'] = prefetch.result()
                            run.save()
                        prefetch = None
                    for child in children:
                        child.poll()
                    run.pause(0.25)
        except BaseException as error:
            # Ctrl-C included. A pool left recorded as running would look
            # as if it still had an owner.
            with run.locked():
                run.data['pool'] = 'failed'
                run.save()
                run.note('decision', f'Pool failed ({type(error).__name__}). Inspect reservations before drain.')
            print('Pool failed. Retaining supervision until cleanup and drain.', file=sys.stderr, flush=True)
            raise
        finally:
            supervise(children)
