"""Exercise the formal assignment boundary with real private files and a fictional guest."""

from argparse import Namespace
from functools import partial
import hashlib
import json
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import Mock, patch

from brick_test import Run, pass_roles, plan
from control import Refused
from fixture_probe import probe
import guest_ui
import skydive
import skydive_commands
import skydive_control
from skydive_assignment import states
import trial_commands
from test_brick_test import FakeSource
from test_fixture_probe import Commands
from test_skydive_commands import host
from test_window_geometry import trace
from trial_guest import FRESH, FRESH_PAIRS, INSTALLER


class OperatorImport(unittest.TestCase):
    """Keep the real foreground lease and acceptance rules, replacing only external operations."""

    def setUp(self):
        """Give the guest independently specified versions and observations for a fresh installation."""
        root = Path(self.enterContext(tempfile.TemporaryDirectory())).resolve()
        self.run_state = run = Run(root / 'run', SimpleNamespace(values={'evidence_root': str(root),
                                                                        'journal': str(root / 'journal'),
                                                                        'tart_home': str(root / 'storage'),
                                                                        'operator_policy': 'fictional'}))
        self.enterContext(patch.object(run, 'budget', return_value=10**12))
        self.enterContext(patch.object(run, 'note'))
        self.enterContext(patch('brick_test.require_setup'))
        release = plan('v0.25.0-rc.1', 'v0.24.0', FakeSource(), floor='v0.23.0')
        release['sha256sums_sha256'] = 'a' * 64
        run.create(release, scope='p0-only', runner='skydive')
        self.entry = run.selected(FRESH)
        (run.directory / FRESH).mkdir()
        self.entry.update(phase='ready', guests={'mac': {'name': 'window'}}, ssh={'alias': 'peer'})
        run.save()
        self.execute = self.enterContext(patch('trial_guest.execute', side_effect=self.transfer))
        clean = [probe(role, Path('/fixture/home'), {}, runner=Commands(), present=lambda path: False,
                       which=lambda name: None) for role in ('mac', 'linux')]
        signed = dict(version='v0.25.0-rc.1', previous_trust_ring='v0.24.0', signature='verified',
                      trusted_comment='verified', installer_checksum='verified', sha256sums_sha256='a' * 64,
                      installer_sha256='b' * 64)
        self.stage = dict(homes=dict(local='/fixture/home', remote='/fixture/home'), candidate=signed,
                          clean=dict(format=1, clean=True, observations=clean))
        self.actions = []
        self.reply = dict(stopped=True, report='Matched window and stopped after checking Local.',
                          checks={'app-start': dict(status='pass', detail='Candidate opened on the empty list.',
                                                   observations={'version': '0.25.0-rc.1', 'session-list': 'empty',
                                                                 'local': 'connected'})})

    def transfer(self, run, pair, action):
        """A short machine trace lets the test vary the command evidence independently of the reply."""
        self.actions.append(action)
        # The coordinator reloads the workflow between preparation and
        # dispatch to pick up a queued change of scope.
        self.entry = run.selected(pair)
        task = self.entry['pending_task']
        identity = dict(pass_id=pair, task_id=task['id'], run_id=run.data['run_id'])
        body = dict(identity, action=action, ok=True)
        if action == 'stage':
            body.update(observations=self.stage)
            self.entry['homes'] = self.stage['homes']
        else:
            self.assertEqual(action, 'export')
            version = '0.25.0-rc.1'
            installed = dict(installed=version, bundle=version, cli={'stdout': 'farhelm ' + version},
                             desktop_pids=[], running_versions=[])
            running = dict(installed, desktop_pids=[10], running_versions=[version])
            facts = {'stage': self.stage, 'installed': dict(versions=installed, installer_log_bytes=14),
                     'launch': dict(launch={'running': running}, desktop=dict(pid=10, start='first'))}
            events = [dict(identity, seq=1, source='mac', kind='change', at=0, observations={'desktop': []}),
                      dict(identity, seq=2, source='monitor', kind='stop', at=5, observations={'reason': 'requested'})]
            body.update(steps=[dict(action=name, facts=value, ok=True, started=i, at=i + 0.5)
                               for i, (name, value) in enumerate(facts.items())],
                        monitor=dict(healthy=True, gaps=[], events=events))
        ref = pair + '/' + action + '.json'
        (run.directory / ref).write_text(json.dumps(body))
        return dict(evidence=ref)

    def call(self, command, **fields):
        """Use the same assignment dispatch as the CLI with injected stdin."""
        return skydive.transition(self.run_state, Namespace(command=command, pass_id=FRESH, **fields))

    def start(self):
        """The owner must still be holding its lease while the conversation is open."""
        self.enterContext(self.run_state.tester_owner())
        message = self.call('ask')
        task_id = self.entry['pending_task']['id']
        self.assertIn(task_id, message)
        self.assertIn('/fixture/home/trial/install', message)
        self.assertEqual(self.actions, ['stage'])
        return task_id

    def test_lost_owner_blocks_staging(self):
        """A ready manifest without the supervisor must not issue work to a stale window."""
        with self.assertRaisesRegex(Refused, 'owner'):
            self.call('ask')
        self.execute.assert_not_called()
        self.assertNotIn('pending_task', self.entry)

    def test_upgrade_timeout_report(self):
        """A missed deadline stops the upgrade. The report must explain it after the guest is gone.

        The on-disk candidate may already be present when the old app is still
        running. Vary the app and supervisor independently in the last sample.
        """
        run, pair = self.run_state, 'upgrade-v0.24.0'
        entry = run.selected(pair)
        expected, old = '0.25.0-rc.1', '0.24.0'
        private = '/private/guest/output'
        cases = [
            ([1], [expected], expected, False, [expected], 'no replacement app running at the deadline'),
            ([2], [old], expected, True, [old], 'local supervisor differs from the expected version'),
            ([1], [old], expected, False, [old],
             'no replacement app running at the deadline, local supervisor differs from the expected version'),
            (None, [], None, None, [], 'app restart unknown, app installation version unavailable, '
             'local supervisor version unavailable'),
            ([2], [private, expected], private, True, [None, expected],
             'app installation version unavailable, local supervisor version unavailable'),
            ([2], [old] * 9, expected, True, None, 'local supervisor version unavailable'),
            ([], [expected], old, False, [expected],
             'no replacement app running at the deadline, app installation differs from the expected version'),
        ]
        for pids, running, installed, restarted, versions, reason in cases:
            with self.subTest(pids=pids, running=running):
                sample = dict(desktop_running=bool(pids), desktop_pids=pids, installed=installed,
                              bundle=installed if installed in (old, expected) else '1.0.' + '9' * 80,
                              running_versions=running, cli=dict(stdout=private), processes=[private])
                with tempfile.TemporaryDirectory() as directory:
                    root = Path(directory)
                    ctx = dict(pass_directory=directory, skydive=['update-relaunch'], candidate='v' + expected,
                               previous='v' + old, previous_commit='source', digest='a' * 64, ssh={},
                               old_supports_override=False, update_path='manual')
                    task = dict(run_id=run.data['run_id'], pass_id=pair, task_id='upgrade', settings={}, context=ctx)
                    steps = []
                    for name, actions in trial_commands.command_plan(task, 'manual').items():
                        if name == 'check':
                            break
                        steps.extend(dict(action=action, ok=True) for action in actions)
                    state = dict(task=task, trial_desktop=dict(pid=1, start='old'), steps=steps)
                    first = dict(desktop_running=False, desktop_pids=[], running_versions=[])
                    wait = partial(guest_ui.wait_running, clock=iter((0, 1, 60)).__next__, pause=lambda _: None)
                    with (patch.object(trial_commands, 'wait_running', wait),
                          patch.object(trial_commands.Operations, 'version', side_effect=[first, sample]),
                          patch('trial_monitor.finish', return_value={})):
                        trial_commands.advance(root, state, 'check')
                        problem = 'upgrade timed out, ' + reason
                        self.assertEqual(trial_commands.result('check', state), f'STOP - restarted failed ({problem})')
                        with self.assertRaisesRegex(RuntimeError, 'prior outcome uncertain'):
                            trial_commands.next_command(root, state)
                        exported = trial_commands.transfer(task, 'export')
                self.assertNotIn(private, json.dumps(exported))
                step = exported['steps'][-1]
                self.assertEqual((step['action'], step['ok']), ('restarted', False))
                disk = installed if installed in (expected, old) else None
                snapshot = dict(expected=expected, restarted=restarted, running_versions=versions,
                                installed=disk, bundle=disk)
                self.assertEqual(step['facts'], dict(upgrade_timeout=snapshot))

                # Replay just the failed group. Even a damaged export can't
                # inject arbitrary diagnostics into the saved host report.
                step['error'] = private
                step['facts']['upgrade_timeout'].update(extra=private, expected=private)
                if installed == old:
                    # Exercise the actual host stop once. A pair can only
                    # record the outcome of a given checkpoint once.
                    self.installer_at('p2-feedback-send')
                    entry.update(phase='ready', update_path='manual')
                    self.reported(entry, ctx['skydive'], {})
                    (run.directory / 'export.json').write_text(json.dumps(exported))
                    entry['pending_task']['export'] = 'export.json'
                else:
                    entry['pending_task'] = dict(id='upgrade', checks=ctx['skydive'], reply={'checks': {}})
                with patch.object(skydive_commands, 'groups', return_value=dict(check=['restarted', 'preserved'])):
                    result = skydive.reconcile(run, pair, [step])
                self.assertEqual(skydive.assess(entry, 'update-relaunch', None, ['restarted'], *result, ctx['candidate']),
                                 ('could-not-run', problem))
                if installed == old:
                    skydive.record(run, pair, *result)
                skydive.archive(run, pair)
                run.status()
                report = json.loads((run.directory / 'report.json').read_text())
                archived = report['passes'][pair]
                if installed == old:
                    check = archived['results']['update-relaunch']
                    self.assertEqual((check['status'], check['detail']), ('could-not-run', problem))
                    self.assertEqual(archived['automation_failure']['check_id'], 'update-relaunch')
                saved = archived['tasks'][-1]
                self.assertEqual(saved['upgrade_timeout'], snapshot)
                self.assertNotIn(private, json.dumps(saved))

    def test_ready_before_upgrade_deadline(self):
        """The supervisor can catch up without a second app launch or a timeout receipt."""
        first = dict(desktop_running=True, desktop_pids=[2], running_versions=['0.24.0'])
        ready = dict(first, running_versions=['0.25.0'])
        ops = Mock()
        ops.version.side_effect = [first, ready]
        observed = guest_ui.wait_running(ops, '0.25.0', label='restarted', previous_pids=[1],
                                         clock=iter((0, 59)).__next__, pause=lambda _: None)
        self.assertEqual(observed, ready)
        ops.receipt.assert_not_called()

    def test_handoff_budget(self):
        """Count issued assignments, including the final reply and every historical upgrade.

        Supply fictional observations inside the staged sequence. Exercise the
        scheduler, assignment renderer, export, reply parser and saved count.
        The other tests vary individual receipts independently of the visual report.
        """
        run = self.run_state
        run.profile.values.update(operator_policy='fictional', guest_tester={'settings': {'model': 'test'}})
        for suffix in ('', '-rc.1', '-dev.1'):
            for scope, count in [('p0-only', 2), ('p1-only', 3), ('p2-only', 4), ('full', 5)]:
                with self.subTest(suffix=suffix, scope=scope):
                    release = plan('v0.25.0' + suffix, 'v0.24.0', FakeSource(['v0.24.0']), floor='v0.23.0')
                    release['sha256sums_sha256'] = 'a' * 64
                    run = Run(run.directory.parent / (scope + suffix), run.profile)
                    with patch.object(run, 'budget', return_value=10**12), patch.object(run, 'note'):
                        run.create(release, scope=scope, runner='skydive')
                        self.exercise_plan(run, count + int(not suffix))
        # Exercise the exact reduced RC matrix as well as the default.
        # A planned but excluded fixture must cost no operator exchange.
        release = plan('v0.25.0-rc.1', 'v0.24.0', FakeSource(), floor='v0.23.0')
        release['sha256sums_sha256'] = 'a' * 64
        run = Run(run.directory.parent / 'one-history', run.profile)
        with patch.object(run, 'budget', return_value=10**12), patch.object(run, 'note'):
            run.create(release, runner='skydive', history=['v0.24.0'])
            self.exercise_plan(run, 5)
            tasks = [task for entry in run.data['passes'].values() for task in entry['tasks']]
            self.assertEqual(len(tasks), 6)
            self.assertEqual([task['timing']['observed_control_clicks'] for task in tasks], [0, 13, 2, 3, 7, 23])

    def exercise_plan(self, run, count):
        """Only a separate, eligible installer follow-up may include the live feedback instructions."""
        pairs = list(run.data['plan']['p0_sequence'])
        if run.in_scope('P1'):
            pairs.append('p1-remote-mac')
        if run.in_scope('bonus'):
            historical = [key for key in run.data['passes'] if key.startswith('upgrade-')]
            self.assertEqual(historical, ['upgrade-v0.24.0', 'upgrade-v0.23.0'])
            historical = [key for key in historical if not run.history_excluded(key)]
            pairs.extend([*historical, 'fresh'])
            count += len(historical)
            (run.directory / 'addendum.md').write_text('Check the release-specific change.')
            run.add_check('fresh', 'extra-command')
            run.add_check('fresh', 'extra-dialog', gui=True)
        self.execute.side_effect = self.guest
        with (run.tester_owner(), patch('trial_commands.wrappers'), patch('trial_monitor.start'),
              patch('skydive_commands.probe', side_effect=self.observe)):
            for pair in pairs:
                (run.directory / pair).mkdir()
                entry = run.selected(pair)
                entry.update(phase='ready', guests={'mac': {'name': 'owned'}}, ssh={'alias': 'peer'},
                             homes={'local': '/home/local', 'remote': '/home/remote'})
                for index in range(2 if pair == INSTALLER and run.in_scope('P2') else 1):
                    message = skydive.transition(run, Namespace(command='ask', pass_id=pair))
                    task = entry['pending_task']
                    self.assertEqual('Press Send once' in message, index == 1)
                    self.assertEqual('/home/local/trial/seed' in message, pair.startswith('upgrade-') or
                                     (pair == INSTALLER and run.in_scope('P1') and not index))
                    if pair == 'fresh':
                        self.assertEqual(task['checks'][-3:], ['extra-command', 'extra-dialog', 'window-drag'])
                    groups = skydive_commands.groups(pair, entry['update_path'], task['checks'])
                    steps = self.operate(task, groups, message)
                    if pair == 'fresh':
                        self.check_window_import(run, steps)
                    self.check_desktop_import(run, pair, steps)
                    rows = {}
                    for key in task['checks']:
                        visual = {field: f'{key} showed {field}' for field in states(pair, key)}
                        if 'version' in visual:
                            visual['version'] = (entry['previous'] if key in ('old-fixture', 'seed-state')
                                                 else run.data['plan']['candidate'])
                        if visual:
                            rows[key] = dict(status='pass', detail=f'Observed {key}', observations=visual)
                            if key == 'update-relaunch' and entry['update_path'] == 'override':
                                rows[key]['latest'] = 'v0.24.0'
                    skydive.transition(run, Namespace(command='reply', pass_id=pair, id=task['id'],
                                                     text=json.dumps(dict(stopped=True, report='finished', checks=rows))))
                    timing = entry['tasks'][-1]['timing']
                    self.assertEqual(timing['observed_terminal_commands'], 1)
                    self.assertEqual(timing['observed_control_clicks'], len(groups) - 2)
                    self.assertEqual(timing['frame_markers'], 19 if pair == 'fresh' else 0)
                    self.assertEqual({k: v['detail'] for k, v in entry['results'].items() if v['status'] != 'pass'}, {})
                entry['phase'] = 'deleted'
                run.save()
        with run.locked():
            report = run.report()
            self.assertEqual(report['assignments'], count)
            self.assertEqual(report['requested_verdict'], 'pass' if run.data['plan']['candidate'] == 'v0.25.0'
                             else 'could not run')
            self.assertTrue(run.p0_executable_complete())

    def operate(self, task, groups, message):
        """Each click must match the assigned step and leave its own receipt before the next offer."""
        first = 'feed' if 'p2-announcements' in task['checks'] else 'install'
        prefix = '/home/local/p2/' if first == 'feed' else '/home/local/trial/'
        offered = []

        def respond(offer):
            """Substitute only the guest panel, leaving the controller and disk sequence intact."""
            self.assertEqual(offer['task'], task['id'])
            self.assertFalse(offer['status'].startswith('STOP'), offer)
            if not offer['token']:
                self.assertTrue(offer['status'].startswith('Complete'))
                return None
            command = offer['token'].split(':')[-1]
            self.assertIn(prefix + command + '`', message)
            offered.append(command)
            return offer['token']

        skydive_control.drive(self.root, task['id'], first, respond)
        self.assertEqual(offered, list(groups)[1:])
        steps = json.loads((self.root / 'sequence.json').read_text())['steps']
        self.assertEqual([s['source'] for s in steps[1:] if s['source'] != 'automatic'],
                         ['terminal'] + ['control'] * (len(offered) - 1))
        return steps

    def check_desktop_import(self, run, pair, steps):
        """The app may change its process only at an assigned relaunch, and has to change it there.

        An unexpected restart is a crash the later checks would miss. A relaunch that kept the process never happened,
        so whatever it was meant to show is unproved.
        """
        entry = run.selected(pair)
        by_action = {step['action']: step for step in steps}
        completed, failures, problem = skydive.reconcile(run, pair, steps)
        self.assertEqual((list(completed), failures, problem), (list(by_action), {}, None))
        stored = entry['trial_desktop']
        self.assertEqual(skydive.reconcile(run, pair, steps), (completed, failures, problem))
        self.assertEqual(entry['trial_desktop'], stored)

        other = dict(pid=99, start='99')
        before = {action: by_action[previous]['facts'].get('desktop')
                  for previous, action in zip(by_action, list(by_action)[1:])}
        if 'override' in by_action:
            # Hold all of the updater evidence fixed, including the startup
            # announcement. Even a consistent process through pending can't
            # prove that Quit and reopen happened before the check.
            override = by_action['override']['facts']
            self.assertTrue(override['override_active'])
            self.assertNotEqual(override['desktop'], before['override'])
            self.assertEqual(override['desktop'], by_action['pending']['facts']['desktop'])
            for fault in ('unchanged', 'missing start'):
                with self.subTest(pair=pair, override=fault):
                    changed = json.loads(json.dumps(steps))
                    rows = {step['action']: step['facts'] for step in changed}
                    if fault == 'unchanged':
                        old = before['override']
                        rows['override']['desktop'] = rows['pending']['desktop'] = old
                        rows['override']['launch']['running']['desktop_pids'] = [old['pid']]
                        rows['pending']['versions']['desktop_pids'] = [old['pid']]
                        reason = 'unexpected desktop identity'
                    else:
                        del rows['override']['desktop']['start']
                        reason = 'missing desktop identity'
                    prefix, failures, problem = skydive.reconcile(run, pair, changed)
                    self.assertNotIn('override', prefix)
                    self.assertFalse(failures)
                    self.assertIn(f'override evidence rejected: {reason}', problem)
        cases = {key: other for key in ('feed', 'before-remove', 'peer', 'terminal', 'preserved', 'before-quit',
                                        'reopen', 'frame1', 'frame5', 'frame19')}
        cases.update({key: before.get(key) for key in ('bell', 'normal', 'launch-again')})
        for action in cases.keys() & by_action.keys():
            with self.subTest(pair=pair, action=action):
                changed = json.loads(json.dumps(steps))
                facts = changed[list(by_action).index(action)]['facts']
                facts['desktop'] = cases[action]
                facts['versions']['desktop_pids'] = [cases[action]['pid']]
                for sample in facts.get('samples', []):
                    sample['frame']['pid'] = 99
                if 'frame' in facts:
                    facts['frame']['pid'] = 99
                if 'frames' in facts:
                    # The last marker repeats its frame here. A mismatch
                    # would be refused before the process is compared.
                    facts['frames'][-1]['pid'] = 99
                prefix, failures, problem = skydive.reconcile(run, pair, changed)
                self.assertNotIn(action, prefix)
                self.assertFalse(failures)
                self.assertIn('unexpected desktop identity', problem)
        if 'reopen' in by_action:
            changed = json.loads(json.dumps(steps))
            changed[list(by_action).index('reopen')]['facts']['transition']['launched_desktop_pids'] = [99]
            self.assertIn('another desktop process', skydive.reconcile(run, pair, changed)[2])

    def check_window_import(self, run, steps):
        """F9 still matters if F10 and F19 both show exactly the expected restored window."""
        i = next(i for i, step in enumerate(steps) if step['action'] == 'frame9')
        self.assertEqual(steps[i]['facts']['frame'], steps[-1]['facts']['frame'])
        for replacement in ([], [steps[i + 1]], [steps[i - 1]]):
            prefix, failures, problem = skydive.reconcile(run, 'fresh', steps[:i] + replacement + steps[i + 1:])
            self.assertNotIn('frame9', prefix)
            self.assertIn('frame8', prefix)
            self.assertFalse(failures)
            self.assertIn('order', problem)

        # An out-of-place window is a product failure only if the
        # corresponding marker really did settle there.
        moved = json.loads(json.dumps(steps))
        facts = moved[i]['facts']
        facts['frame']['x'] += 5
        moved[-1]['facts']['frames'][8] = facts['frame']
        moved[-1]['ok'] = False
        _, failures, problem = skydive.reconcile(run, 'fresh', moved)
        self.assertFalse(failures)
        self.assertIn('unsettled', problem)
        for sample in facts['samples']:
            sample['frame'] = facts['frame']
        _, failures, problem = skydive.reconcile(run, 'fresh', moved)
        self.assertIn('control interaction', failures['frame19'])

        # A failed delivery diagnostic can explain F2 staying put. It
        # cannot erase other movement, or turn missing input into a pass.
        lost = json.loads(json.dumps(steps))
        frame = lost[i-8]['facts']['frame']
        facts = lost[i-7]['facts']
        facts['frame'] = lost[-1]['facts']['frames'][1] = frame
        for sample in facts['samples']:
            sample['frame'] = frame
        lost[-1]['ok'] = False
        entry = run.selected('fresh')
        row = dict(status='blocked', detail='Finder drag also had no effect')
        with patch.dict(entry['pending_task'], reply=dict(checks={'window-drag': row})):
            prefix, failures, problem = skydive.reconcile(run, 'fresh', lost)
            self.assertIn('no effect', problem)
            result = skydive.assess(entry, 'window-drag', row, skydive_commands.FRAMES,
                                    prefix, failures, problem, None)
            self.assertEqual(result, ('could-not-run', row['detail']))
            self.assertIn('frame19', skydive.reconcile(run, 'fresh', moved)[1])
        self.assertIn('frame19', skydive.reconcile(run, 'fresh', lost)[1])

        # A missed zoom or restore inverts the remaining toggles. The
        # window then stays zoomed across the stationary controls.
        for missed in (4, 5, 6, 7):
            toggles = json.loads(json.dumps(steps))
            frames = toggles[-1]['facts']['frames']
            ordinary, zoomed = frames[2:4]
            current = ordinary
            for number, step in enumerate(toggles[-16:], 4):
                if number <= 7 and number != missed:
                    current = zoomed if current == ordinary else ordinary
                step['facts']['frame'] = frames[number-1] = current
                for sample in step['facts']['samples']:
                    sample['frame'] = current
            toggles[-1]['facts']['check_finder'] = True
            for status, verdict in [('blocked', 'could-not-run'), ('fail', 'fail')]:
                row = dict(status=status, detail='Finder stayed put' if status == 'blocked' else 'Finder navigated')
                with patch.dict(entry['pending_task'], reply=dict(checks={'window-drag': row})):
                    prefix, failures, problem = skydive.reconcile(run, 'fresh', toggles)
                    self.assertIn('no effect', problem)
                    result = skydive.assess(entry, 'window-drag', row, skydive_commands.FRAMES,
                                            prefix, failures, problem, None)
                    self.assertEqual(result[0], verdict)
            self.assertIn('frame19', skydive.reconcile(run, 'fresh', toggles)[1])

        # With no working double-click at all, Finder's silence is no
        # excuse. The operator's blocked mark can't hide the failure.
        stuck = json.loads(json.dumps(steps))
        frames = stuck[-1]['facts']['frames']
        for number, step in enumerate(stuck[-16:], 4):
            step['facts']['frame'] = frames[number-1] = frames[2]
            for sample in step['facts']['samples']:
                sample['frame'] = frames[2]
        stuck[-1]['ok'] = False
        row = dict(status='blocked', detail='Finder stayed put')
        with patch.dict(entry['pending_task'], reply=dict(checks={'window-drag': row})):
            self.assertIn('did not enlarge', skydive.reconcile(run, 'fresh', stuck)[1]['frame19'])

    def guest(self, run, pair, action):
        """Stand in for Tart transport. Each assignment gets its own on-disk guest sequence."""
        entry = run.selected(pair)
        pending = entry['pending_task']
        self.root = run.directory / pair / ('guest-' + pending['id'])
        self.root.mkdir(exist_ok=True)
        identity = dict(task_id=pending['id'], pass_id=pair, run_id=run.data['run_id'])
        ctx = dict(pass_directory=str(self.root), skydive=pending['checks'], candidate=run.data['plan']['candidate'],
                   digest='a' * 64, ssh=entry['ssh'], previous=entry['previous'], previous_commit='source',
                   old_supports_override=True, update_path=entry['update_path'], addendum=pending.get('addendum'))
        task = dict(identity, settings=dict(model='test'), context=ctx)
        events = [dict(identity, seq=1, source='mac', kind='change', at=0, observations={'desktop': []}),
                  dict(identity, seq=2, source='monitor', kind='stop', at=10, observations={'reason': 'requested'})]
        with patch('trial_monitor.finish', return_value=dict(healthy=True, events=events, gaps=[])):
            body = trial_commands.transfer(task, action)
        ref = pair + '/' + pending['id'] + '-' + action + '.json'
        (run.directory / ref).write_text(json.dumps(body))
        return dict(evidence=ref)

    def observe(self, ops, state, action, facts):
        """Supply versioned machine observations independently of the operator's UI testimony."""
        ctx, pair = ops.context, ops.task['pass_id']
        mac = pair == 'p1-remote-mac'
        candidate, previous = ctx['candidate'], ctx['previous']
        if action == 'stage' and 'p2-feedback-send' not in ctx['skydive']:
            signed = dict(self.stage['candidate'], previous_trust_ring=previous)
            clean = [probe(role, Path('/fixture/home'), {}, runner=Commands(), present=lambda p: False,
                           which=lambda n: None) for role in pass_roles(pair)]
            facts.update(candidate=dict(signed, version=candidate), previous=dict(signed, version=previous),
                         clean=dict(format=1, clean=True, observations=clean))
            return
        old = pair not in FRESH_PAIRS and action in ('installed', 'launch', 'old-remote', 'select-update', 'upgrade',
                                                     'override', 'seed-old', 'seed-state', 'continuity-before')
        version = (previous if old else candidate)[1:]
        pid = 1 if old or action == 'pending' else 2
        # The override opens another copy of the old release. That
        # process stays up until Restart to update starts the candidate.
        if action in ('override', 'pending') and ctx['update_path'] == 'override':
            pid = 5
        # P2 and the historical pairs relaunch the candidate once more.
        if action in ('bell', 'launch-again', 'reopen') or (action == 'extra' and pair not in FRESH_PAIRS):
            pid = 3
        elif action == 'normal':
            pid = 4
        live = dict(installed=version, bundle=version, cli={'stdout': 'farhelm ' + version},
                    desktop_pids=[] if action == 'installed' else [pid],
                    running_versions=[previous[1:] if action == 'pending' else version])
        facts.update(versions=live, desktop=dict(pid=pid, start=str(pid)), automatic_updates=False)
        proof = facts['proof'] = {}
        service = dict(pid=31, version=version, active=True, running=True)
        if action in ('launch', 'override'):
            facts.update(launch={'running': live}, override_active=action == 'override')
            facts['versions'] = dict(live, desktop_pids=[])
        if action == 'select-update':
            facts.update(latest='v0.24.0', update_path=ctx['update_path'])
        if action == 'pending':
            facts.update(updater_installed=True)
        if action == 'restarted':
            facts.update(latest={'version': 'v0.24.0'})
        if action in ('old-remote', 'upgrade', 'remote', 'remote-agent'):
            facts['remote'] = service
        first = dict(id='old', generation=1, captured_conversation='original')
        second = dict(id='new', generation=1, captured_conversation='newer')
        seeded = 'old-sessions' in ctx['skydive']
        if action == 'seed-old':
            proof.update({side: dict(sessions=[first], hosts=[host(10)]) for side in ('local', 'remote')})
        if action in ('local', 'remote', 'local-agent', 'remote-agent', 'conversation'):
            facts['sessions'] = [first] if seeded else []
            if seeded:
                proof.update(baseline=dict(ids=['old'], hosts=[host(10)]),
                             observed=[first, second], terminals=[host(10), host(20)])
            if action.endswith('-agent') or action == 'conversation':
                facts.update(agent='codex', model='test', sessions=[second], hosts=[host(20)])
        if action in ('local-before', 'local-after', 'remote-before', 'remote-after'):
            proof.update(survival=dict(survived=True, old_fixture_host=host(10), old_session=first),
                         after=dict(session=dict(first, generation=2), appeared_hosts=[host(30)], old_host_present=False))
        if action in ('before-remove', 'after-remove', 'readded', 'before-uninstall', 'after-uninstall'):
            active = (dict(kind='launchd', loaded=True, state='running', pid=31) if mac else
                      dict(ActiveState='active', SubState='running', MainPID='31'))
            stopped = (dict(kind='launchd', loaded=False, pid=None) if mac else
                       dict(MainPID='0', ActiveState='inactive', LoadState='not-found'))
            before = dict(service=active, farhelm_pids=[31], session_ids=['old'] if mac else ['old', 'new'],
                          lib_present=True, unit_present=True, binary_sha256='binary', unit_sha256='unit',
                          data_present=True, database_present=True)
            gone = dict(before, service=stopped, farhelm_pids=[], lib_present=False, unit_present=False,
                        binary_sha256=None, unit_sha256=None)
            proof.update(before=before, after=gone if action == 'after-uninstall' else before,
                         original=[first, second], sessions=[first, second])
        if action in ('peer', 'readded', 'remote-update', 'reopen'):
            proof.update(service=service, mac=dict(version='farhelm ' + version,
                                                  service=dict(loaded=True, pid=31, state='running')))
        if action == 'feed':
            proof.update(feed=dict(available=True, status={'announcements-test.json': 200,
                                                           'announcements-test.json.minisig': 200}))
        if action in ('bell', 'normal'):
            proof.update(announcement_override='announcements-test.json' if action == 'bell' else None)
        if action == 'terminal':
            proof.update(session=second, terminal=host(20))
        if action == 'extra':
            proof.update(addendum=hashlib.sha256(ctx['addendum'].encode()).hexdigest())
        if action.startswith('frame'):
            frames = [dict(row['observation']['frame'], pid=pid) for row in trace()]
            frames.extend([frames[-1]] * 9)
            frame = frames[int(action[5:]) - 1]
            proof.update(frame=frame, samples=[dict(request=f'{action}-{i}', frame=frame) for i in range(3)])
            if action == 'frame19':
                proof.update(frames=frames)
        if action in ('seed-state', 'preserved', 'resumed', 'reopen'):
            original = dict(session=first, templates=['saved'], preferences=[dict(compact=True)])
            proof.update(original=original, snapshot=dict(original, session=dict(first, generation=2))
                         if action in ('resumed', 'reopen') else original)
        milestones = ('continuity-before', 'remote-update', 'reopen')
        if action in milestones:
            before = dict(counter=milestones.index(action), pid=7, start_ticks=10, boot_id=ops.task['run_id'])
            after = dict(before, counter=before['counter'] + 1)
            proof.update(continuity=dict(before=before, after=after))
            if action == 'reopen':
                identity = dict(run_id=ops.task['run_id'], pass_id=pair, attempt=ops.task['task_id'], check_id=action)
                proof.update(transition=dict(identity=identity, before=dict(desktop_pids=[2], sample=before),
                                             quit=dict(requested=True, desktop_pids=[]), launched_desktop_pids=[3],
                                             after=dict(desktop_pids=[3], sample=after)))

    def test_single_reply_and_recovery(self):
        """An interrupted export can retry collection, never issuance, input or product actions."""
        task_id = self.start()
        text = json.dumps(self.reply)
        with self.assertRaisesRegex(Refused, 'matching'):
            self.call('reply', id='stale', text=text)
        with self.assertRaisesRegex(Refused, 'stopped'):
            self.call('reply', id=task_id, text=json.dumps(dict(self.reply, stopped=False)))
        with self.assertRaisesRegex(Refused, 'outstanding'):
            self.call('collect')
        self.assertEqual(self.actions, ['stage'])
        self.execute.side_effect = Refused('lost transport')
        with self.assertRaisesRegex(Refused, 'lost transport'):
            self.call('reply', id=task_id, text=text)
        saved = json.loads(self.run_state.path.read_text())['passes'][FRESH]
        self.assertEqual(saved['pending_task']['reply'], self.reply)
        with self.assertRaisesRegex(Refused, 'matching'):
            self.call('reply', id=task_id, text=text)
        self.execute.side_effect = self.transfer
        results = self.call('collect')
        self.assertEqual(self.actions, ['stage', 'export'])
        self.assertEqual(self.run_state.verdict(self.entry), 'pass', results)
        self.assertNotIn('pending_task', self.entry)
        self.assertEqual([task['id'] for task in self.entry['tasks']], [task_id])
        self.assertNotIn('native', results['app-start'])
        report = self.entry['tasks'][0]['report']
        (self.run_state.directory / report).write_text('{}')
        self.assertEqual(self.run_state.verdict(self.entry), 'could not run')

    def test_visual_gap_preserves_commands(self):
        """A missing visual observation leaves actual install evidence intact without passing the UI."""
        task_id = self.start()
        self.reply['checks']['app-start']['observations']['local'] = 'OK'
        results = self.call('reply', id=task_id, text=json.dumps(self.reply))
        self.assertEqual(results['install']['status'], 'pass')
        self.assertEqual(results['app-start']['status'], 'could-not-run')
        self.assertIn('local', results['app-start']['detail'])

    def test_placeholders_and_wrong_candidate(self):
        """An acknowledgment cannot substitute for three observations or override a wrong readout."""
        row = self.reply['checks']['app-start']
        for visual in [dict.fromkeys(row['observations'], 'looked fine'),
                       dict(row['observations'], version='0.24.0')]:
            status, _ = skydive.assess(self.entry, 'app-start', dict(row, observations=visual),
                                       ['launch'], {'launch': {}}, {}, None, 'v0.25.0-rc.1')
            self.assertEqual(status, 'could-not-run')

    def test_dispatched_send_and_independent_failure(self):
        """A scope stop preserves a send underway. A proven 404 survives a simultaneous harness fault."""
        run = self.run_state
        entry = run.selected(INSTALLER)
        feedback, feed = 'p2-feedback-send', 'p2-announcements'
        row = dict(status='pass', detail='Dialog closed after Send', dispatched_before_scope_stop=True,
                   observations={key: 'Observed ' + key for key in states(INSTALLER, feedback)})
        row['observations']['version'] = '0.25.0-rc.1'
        report = dict(stopped=True, report='Stopped after Send', checks={feedback: row})
        (run.directory / 'reply').write_text(json.dumps(report))
        entry.update(phase='ready', pending_task=dict(id='sent', checks=[feedback, feed],
                                                     report='reply', reply=report))
        skydive.record(run, INSTALLER, {'stage': {}}, {}, None)
        self.assertTrue(entry['results'][feedback]['dispatched_before_scope_stop'])
        self.assertNotIn(feed, entry['results'])
        # Model a different stopped report at the announcement boundary.
        run.data['scope'] = 'full'
        report.update(automation_failure=feed, report='Helper stopped')
        skydive.record(run, INSTALLER, {'stage': {}}, {'feed': 'signature HTTP 404'}, 'feed failed')
        self.assertEqual(entry['results'][feed]['status'], 'fail')
        self.assertIn('404', entry['results'][feed]['detail'])
        self.assertEqual(entry['automation_failure']['check_id'], feed)

    def installer_at(self, check):
        """Put the installer pair where every check before `check` passed with retained evidence, as P0 fresh did."""
        run = self.run_state
        run.data['scope'] = 'full'
        run.profile.values.update(guest_tester={'settings': {'model': 'test'}})
        (run.directory / 'reply').write_text('stopped')
        result = dict(status='pass', detail='done',
                      sha256={'reply': hashlib.sha256((run.directory / 'reply').read_bytes()).hexdigest()})
        self.entry['results'] = dict.fromkeys(self.entry['required'], result)
        entry = run.selected(INSTALLER)
        keys = list(entry['required'])
        entry.update(phase='ready', guests={'mac': {'name': 'window'}}, ssh={'alias': 'peer'},
                     results=dict.fromkeys(keys[:keys.index(check)], result))
        return entry

    def reported(self, entry, checks, rows, **reply):
        """Reserve one assignment whose stopped operator gave these rows."""
        entry['pending_task'] = dict(id='task', checks=checks, report='reply', started=0,
                                     reply=dict(stopped=True, report='Helper stopped', checks=rows, **reply))

    def test_lesser_tool_errors_leave_the_rest_available(self):
        """A tool error in P1 or P2 costs that check, not the feedback send, cleanup or bonus work after it.

        It used to latch an automation failure on the pair, which refused all of those.
        """
        run = self.run_state
        first = 'local-old-session'
        entry = self.installer_at(first)
        self.reported(entry, [key for key, spec in entry['required'].items() if spec['priority'] != 'P2'], {})
        skydive.record(run, INSTALLER, {}, {}, 'local-before stopped: CalledProcessError')
        self.assertEqual(entry['results'][first]['status'], 'could-not-run')
        self.assertIn('local-before', entry['results'][first]['detail'])
        self.assertEqual(entry['results']['remote-host-uninstall']['status'], 'skipped')
        self.assertNotIn('automation_failure', entry)
        self.assertNotIn('import_failure', entry['pending_task'])
        skydive.archive(run, INSTALLER)

        # The same error with an action the guest never finished is different:
        # nobody knows what it still does, so the live send has to wait.
        monitor = entry['tasks'][-1].setdefault('monitor', {})
        monitor['interrupted_step'] = 'local-before'
        with self.assertRaisesRegex(Refused, 'interrupted guest action'):
            run.operator_checks(INSTALLER)
        del monitor['interrupted_step']

        feedback, feed = checks = ['p2-feedback-send', 'p2-announcements']
        self.assertEqual(run.operator_checks(INSTALLER), checks)
        sent = dict(status='pass', detail='Dialog closed after Send',
                    observations={key: 'Observed ' + key for key in states(INSTALLER, feedback)})
        sent['observations']['version'] = '0.25.0-rc.1'
        self.reported(entry, checks, {feedback: sent})
        skydive.record(run, INSTALLER, {'stage': {}, 'feed': {}}, {}, 'bell stopped: TimeoutError')
        self.assertEqual(entry['results'][feedback]['status'], 'pass')
        self.assertEqual(entry['results'][feed]['status'], 'could-not-run')
        self.assertNotIn('automation_failure', entry)
        skydive.archive(run, INSTALLER)
        self.assertTrue(run.cleanup_evidence_complete(entry))
        entry['tasks'][-1].setdefault('monitor', {})['interrupted_step'] = 'bell'
        self.assertFalse(run.cleanup_evidence_complete(entry))

    def test_bonus_tool_error_stops_the_pair(self):
        """Bonus keeps the strict rule: a tool error whose check has no row ends its pair, unlike in P1 and P2."""
        run = self.run_state
        self.installer_at('p2-feedback-send')
        entry = run.selected('fresh')
        entry['phase'] = 'ready'
        first = next(iter(entry['required']))
        self.reported(entry, [first], {})
        skydive.record(run, 'fresh', {}, {}, 'stage stopped: CalledProcessError')
        self.assertEqual(entry['results'][first]['status'], 'could-not-run')
        self.assertEqual(entry['automation_failure']['check_id'], first)

    def test_rejected_result_stops_only_the_upper_tiers(self):
        """The importer can refuse a reported pass, e.g. for broken continuity. The tier decides what that costs."""
        run = self.run_state
        cases = ((INSTALLER, 'local-old-session', False), (INSTALLER, 'p2-announcements', False),
                 (INSTALLER, 'local-supervisor-upgrade', True), ('fresh', 'remote-terminal', True))
        for pair, check, stops in cases:
            with self.subTest(check=check):
                entry = self.installer_at(check if pair == INSTALLER else 'p2-feedback-send')
                if pair != INSTALLER:
                    entry = run.selected(pair)
                    entry['phase'] = 'ready'
                self.reported(entry, [check], {check: dict(status='pass', detail='Observed it working')})
                original = run.operator_record

                def refuse(pair, key, status, *args, **kwargs):
                    """Contradict the claim, then accept the record of that contradiction."""
                    if status == 'pass':
                        raise Refused('contradicted by an earlier sample')
                    return original(pair, key, status, *args, **kwargs)

                with (patch.object(run, 'operator_record', refuse),
                      patch('skydive.assess', return_value=('pass', 'ok'))):
                    skydive.record(run, pair, {}, {}, None)
                self.assertEqual(entry['results'][check]['status'], 'could-not-run')
                self.assertIn('contradicted', entry['results'][check]['detail'])
                self.assertEqual('automation_failure' in entry, stops)
                entry.pop('automation_failure', None)

    def test_interrupted_staging_stops_only_the_upper_tiers(self):
        """Nobody ran anything, so collecting it must not cost the pair more than its tier does."""
        run = self.run_state
        body = dict(action='export', ok=True, steps=[], monitor=dict(healthy=False, events=[], gaps=[]))

        def export(run, pair, action):
            """Answer like a guest whose staging never took effect."""
            self.assertEqual(action, 'export')
            identity = dict(pass_id=pair, task_id='task', run_id=run.data['run_id'])
            (run.directory / pair).mkdir(exist_ok=True)
            (run.directory / pair / 'export.json').write_text(json.dumps(dict(body, **identity)))
            return dict(evidence=pair + '/export.json')

        self.execute.side_effect = export
        p2 = ['p2-feedback-send', 'p2-announcements']
        for pair, checks, stops in ((INSTALLER, p2, False), (FRESH, list(self.entry['required']), True),
                                    ('fresh', ['install'], True)):
            with self.subTest(pair=pair):
                self.installer_at('p2-feedback-send')
                entry = run.selected(pair)
                entry['phase'] = 'ready'
                for key in checks:
                    entry['results'].pop(key, None)
                entry['pending_task'] = dict(id='task', checks=checks, started=0)
                results = skydive.collect(run, pair)
                self.assertEqual({results[key]['status'] for key in checks if key in results}, {'could-not-run'})
                self.assertEqual(len(results), len(entry['required']) if pair == INSTALLER else 1)
                self.assertEqual('automation_failure' in entry, stops)
                entry.pop('automation_failure', None)

    def test_interrupted_p1_failure(self):
        """A journal interruption after saving a failure must still settle the dependent skips on resume."""
        run = self.run_state
        run.data['scope'] = 'p1-only'
        entry = run.selected(INSTALLER)
        first = 'local-old-session'
        keys = [key for key, spec in entry['required'].items() if spec['priority'] != 'P2']
        entry['results'] = {key: dict(status='pass') for key in keys[:keys.index(first)]}
        (run.directory / 'reply').write_text('stopped after a lost session')
        row = dict(status='fail', detail='Old Local session disappeared')
        entry.update(phase='ready', pending_task=dict(id='first', checks=keys, report='reply',
                                                     reply=dict(stopped=True, checks={first: row})))
        with patch.object(run, 'note', side_effect=OSError('interrupted')), self.assertRaises(OSError):
            skydive.record(run, INSTALLER, {}, {}, None)
        with run.locked():
            results = run.selected(INSTALLER)['results']
            self.assertEqual(results[first]['status'], 'fail')
            self.assertNotIn('remote-old-session', results)
            skydive.record(run, INSTALLER, {}, {}, None)
            self.assertEqual(results['remote-old-session']['status'], 'skipped')

    def test_changed_stage(self):
        """A second, inconsistent copy of the signed receipt must not replace the original.

        It is also the P0 case of a tool error without a row, which ends the pair.
        """
        task_id = self.start()
        self.stage['candidate']['installer_sha256'] = 'c' * 64
        results = self.call('reply', id=task_id, text=json.dumps(self.reply))
        self.assertEqual(results['artifact-verification']['status'], 'could-not-run')
        self.assertIn('staging evidence changed', results['artifact-verification']['detail'])
        self.assertEqual(self.entry['automation_failure']['check_id'], 'artifact-verification')
        self.assertNotIn('app-start', results)

    def test_changed_baselines(self):
        """The final action cannot rewrite an earlier baseline or window measurement."""
        with self.assertRaisesRegex(Refused, 'agent launch baseline'):
            skydive.cross_check('local-agent', {'baseline': []}, {'local': {'baseline': ['old']}})
        frames = skydive_commands.FRAMES
        history = {key: {'frame': i} for i, key in enumerate(frames)}
        with self.assertRaisesRegex(Refused, 'window measurements'):
            skydive.cross_check(frames[-1], dict(frame=18, frames=[18] * len(frames)), history)

    def test_owner_lost_during_assignment(self):
        """Recover evidence after a stopped reply, without allowing an ownerless next assignment."""
        with self.run_state.tester_owner():
            self.call('ask')
            task_id = self.entry['pending_task']['id']
        with self.assertRaisesRegex(Refused, 'owner'):
            self.call('collect')
        with self.assertRaisesRegex(Refused, 'owner'):
            self.call('reply', id=task_id, text=json.dumps(self.reply))
        self.assertEqual(self.actions, ['stage'])
        results = self.call('collect')
        self.assertEqual(results['app-start']['status'], 'pass')
        self.assertEqual(self.actions, ['stage', 'export'])
        self.assertEqual(self.entry['automation_failure']['check_id'], 'operator-owner')
        with self.assertRaisesRegex(Refused, 'stop after'):
            self.run_state.require_no_failure()

    def test_lost_export(self):
        """A transport outage alone cannot release an active operator or authorize a replay."""
        task_id = self.start()
        loss = [task_id, 'guest disk unreadable after investigation']
        with self.assertRaisesRegex(Refused, 'stopped operator'):
            self.call('collect', failed_export=loss)
        self.execute.side_effect = Refused('disk unavailable')
        self.reply['checks']['app-start']['status'] = 'fail'
        with self.assertRaisesRegex(Refused, 'disk unavailable'):
            self.call('reply', id=task_id, text=json.dumps(self.reply))
        self.assertTrue(self.run_state.report()['promotion_blocked_pending_review'])
        with self.assertRaisesRegex(Refused, 'matching'):
            self.call('collect', failed_export=['stale', loss[1]])
        self.call('collect', failed_export=loss)
        self.assertNotIn('pending_task', self.entry)
        self.assertEqual(self.entry['tasks'][0]['reply'], self.reply)
        self.assertEqual(self.entry['unverified_failures'][0]['identity']['check_id'], 'app-start')
        self.assertEqual(len(self.run_state.report()['unverified_product_failures']), 1)
        with self.assertRaisesRegex(Refused, 'stop after'):
            self.call('ask')
