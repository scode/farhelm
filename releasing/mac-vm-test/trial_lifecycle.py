"""Prepare one P0 rehearsal pair at a time and keep every disk.

The release coordinator opens workflow.json. A rehearsal never creates that
file, even during initialization. It borrows the coordinator's fixture setup,
not its release verdict, native tester or deletion path.
"""

import json
from pathlib import Path
import sys
import uuid

from brick_test import ORIGIN, REPO, Run, Source, download, metadata, plan, supervise
from control import Refused
from guest_workflow import copy_credentials, require_setup
from machine_profile import Profile, discover


def trial(directory, profile=None):
    """Keep the normal private root and profile binding, with a disjoint state filename."""
    run = Run(directory, profile or Profile.load(discover(), repo=REPO))
    run.path = run.directory / 'trial.json'
    return run


def init(version, profile=None):
    """Use one release plan and disk baseline across all retained pairs.

The caller checks the candidate's upgrade floor against this checkout first,
as for release planning. Availability here still needs guest verification.
"""
    profile = profile or Profile.load(discover(), repo=REPO)
    require_setup(profile)
    release = plan(version, download(ORIGIN + '/latest').decode().strip(), Source())
    inputs, info = metadata(version)
    release.update(info)
    release['passes'] = [p for p in release['passes'] if p['id'] in release['p0_sequence']]
    root = Path(profile.values['evidence_root'])
    root.mkdir(mode=0o700, parents=True, exist_ok=True)
    run = trial(root / ('trial-' + str(uuid.uuid4())), profile)
    run.create(release, inputs, scope='p0-only')
    run.data.update(kind='operator-trial', gui_backend='operator')
    for entry in run.data['passes'].values():
        entry.update(tasks=[], observations={})
    run.save()
    return run.directory


def load(directory, profile=None):
    """Refuse partial initialization and any release workflow before touching guests."""
    run = trial(directory, profile)
    with run.locked():
        if run.data.get('kind') != 'operator-trial':
            raise Refused('expected an initialized operator trial')
    return run


def serve(run, pass_id):
    """Own Tart children until shutdown, including when preparation fails.

The foreground lease spans the wait but the workflow lock must be free for
handoffs and stop. Only the installer pair needs authenticated product agents.
"""
    processes = []
    with run.tester_owner():
        try:
            with run.locked():
                entry = run.selected(pass_id)
                prior = run.data['plan']['p0_sequence']
                if any(run.selected(key)['phase'] != 'stopped' for key in prior[:prior.index(pass_id)]):
                    raise Refused('finish the previous trial pair first')
                require_setup(run.profile)
                run.prepare(pass_id, processes)
                control = run.pair(pass_id)
                try:
                    with control.locked():
                        if pass_id == 'p0-installer-upgrade':
                            copy_credentials(control, require_setup(run.profile))
                        entry.update(guests=control.data['vms'], ssh=control.data['ssh'])
                        run.save()
                        print(json.dumps({'window': control.owned('mac'), 'ssh_alias': entry['ssh']['alias']}),
                              flush=True)
                except BaseException as error:
                    entry['phase'] = 'failed'
                    entry['preparation_error'] = type(error).__name__
                    run.save()
                    raise
        except BaseException as error:
            print(f'Trial setup failed: {error}. Inspect retained guests before shutdown.', file=sys.stderr, flush=True)
            raise
        finally:
            supervise(processes)
            # Setup can fail after both starts. Preserve their successful
            # exits before that exception unwinds, never on a partial spawn.
            if len(processes) == 2:
                with run.locked():
                    run.selected(pass_id)['supervision_complete'] = True
                    run.save()


def require_owner(run):
    """A ready manifest survives its foreground process. Don't issue new work on that alone."""
    try:
        with run.tester_owner():
            raise Refused('trial foreground owner is missing')
    except Refused as error:
        if not isinstance(error.__cause__, BlockingIOError):
            raise


def stop(run, pass_id):
    """After evidence export, take the pair out of service before requesting shutdown.

An interrupted shutdown leaves the pair fenced. Reconcile it before another
attempt. A still-running guest must never be force-stopped.
"""
    with run.locked():
        entry = run.selected(pass_id)
        if entry['phase'] not in ('ready', 'failed') or entry.get('pending_task'):
            raise Refused('resolve outstanding work on a prepared trial pair before stopping')
        if entry.get('tasks') and (not entry.get('evidence')
                                   or not run.result_evidence_retained({'sha256': entry['evidence']})):
            raise Refused('missing or changed trial evidence, reconcile before shutdown')
        require_owner(run)
        control = run.pair(pass_id)
        entry['phase'] = 'retiring'
        run.save()
        with control.locked():
            for role in ('mac', 'linux'):
                if control.state(role)['State'] != 'stopped':
                    control.shutdown(role)


def finish(run, pass_id):
    """Release the scheduling slot only after foreground exit and verified stopped disks.

The next pair is independent of product failures here. A shutdown failure
or missing supervision evidence still prevents automatic progression.
"""
    with run.tester_owner(), run.locked():
        entry = run.selected(pass_id)
        if entry['phase'] != 'retiring' or not entry.get('supervision_complete'):
            raise Refused('wait for clean shutdown and successful foreground supervision')
        control = run.control(run.directory / pass_id)
        with control.locked():
            for role in ('mac', 'linux'):
                if control.state(role)['State'] != 'stopped':
                    raise Refused('both owned trial guests must be stopped')
        run.note('decision', f'Operator trial {pass_id} stopped. Both owned disks retained.')
        # The release scheduler keeps preparation_error blocking until
        # deletion. A verified, retained trial pair has no deletion step.
        if 'preparation_error' in entry:
            entry['trial_setup_error'] = entry.pop('preparation_error')
        entry['phase'] = 'stopped'
        run.save()
