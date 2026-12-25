"""Exercise the rehearsal through real workflow files and synthetic Tart children."""

from argparse import Namespace
from functools import partial
import json
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

import brick_test
from control import Refused
import test_native_coordinator as fixtures
import trial
from trial_guest import BOOTSTRAP
import trial_lifecycle as lifecycle


class TrialLifecycleTests(unittest.TestCase):
    """Use the native suite's fictional consent, hardware and disk budget."""

    def setUp(self):
        """Inject the same machine for every invocation, including resume and shutdown."""
        native = fixtures.NativeCoordinatorTests()
        self.addCleanup(native.doCleanups)
        native.setUp()
        self.connect = native.connect
        self.machine = f = native.fixture
        run = partial(brick_test.Run, factory=f.model.factory, connector=f.model.connect, disk_usage=f.run.disk_usage)
        self.enterContext(mock.patch.object(lifecycle, 'Run', run))
        with (mock.patch.object(lifecycle, 'Source', return_value=native.source),
              mock.patch.object(lifecycle, 'download', return_value=b'v0.24.0'),
              mock.patch.object(lifecycle, 'plan', partial(brick_test.plan, floor='v0.23.0')),
              mock.patch.object(lifecycle, 'metadata', return_value=({}, {'sha256sums_sha256': 'a' * 64}))):
            directory = lifecycle.init('v0.25.0', f.profile)
        self.run = lifecycle.load(directory, f.profile)

    def test_owner_is_required(self):
        """A saved ready pair cannot authorize work when its foreground owner has gone away."""
        with self.assertRaisesRegex(Refused, 'owner is missing'):
            lifecycle.require_owner(self.run)
        with self.run.tester_owner():
            lifecycle.require_owner(self.run)

    def test_native_and_trial_roots_are_disjoint(self):
        """Even explicit native discard cannot delete a trial, or vice versa."""
        self.assertTrue(self.run.path.is_file())
        with self.assertRaisesRegex(Refused, 'workflow state is missing'):
            with brick_test.Run(self.run.directory, self.machine.profile).locked():
                self.fail('native cleanup must not open trial state')
        self.assertTrue(self.machine.run.path.is_file())
        with self.assertRaisesRegex(Refused, 'workflow state is missing'):
            lifecycle.load(self.machine.run.directory, self.machine.profile)

    def retire(self, pass_id):
        """Interleave the coordinator's stop with the owner's wait, without wall-clock races."""
        def supervise(children):
            """The workflow lock must be free but the foreground lease must still be held."""
            self.assertEqual(len(children), 2)
            self.assertTrue(all(child.poll() is None for child in children))
            with self.run.locked():
                entry = self.run.selected(pass_id)
                self.assertEqual(entry['phase'], 'ready')
                self.assertEqual(entry['ssh']['alias'], 'fixture-peer')
                entry['pending_task'] = 'T1'
                self.run.save()
            with self.assertRaisesRegex(Refused, 'outstanding'):
                lifecycle.stop(self.run, pass_id)
            self.assertTrue(all(child.poll() is None for child in children))
            with self.run.locked():
                entry = self.run.selected(pass_id)
                entry.pop('pending_task')
                entry['tasks'] = [{'id': 'interrupted'}]
                entry['evidence'] = {pass_id + '/missing.json': 'lost'}
                self.run.save()
            with self.assertRaisesRegex(Refused, 'missing or changed'):
                lifecycle.stop(self.run, pass_id)
            self.assertTrue(all(child.poll() is None for child in children))
            with self.run.locked():
                self.run.selected(pass_id).update(tasks=[], evidence={})
                self.run.save()
            lifecycle.stop(self.run, pass_id)
            self.assertTrue(all(child.poll() == 0 for child in children))
            with self.assertRaisesRegex(Refused, 'live coordinator'):
                lifecycle.finish(self.run, pass_id)
            brick_test.supervise(children)

        with mock.patch.object(lifecycle, 'supervise', supervise):
            lifecycle.serve(self.run, pass_id)
        lifecycle.finish(self.run, pass_id)
        self.assertEqual(self.run.selected(pass_id)['phase'], 'stopped')

    def test_retention_preserves_order_and_one_budget(self):
        """Three independent pairs can finish without resetting disk growth or deleting any VM."""
        fresh, updater, installer = self.run.data['plan']['p0_sequence']
        with self.assertRaisesRegex(Refused, 'previous trial pair'):
            lifecycle.serve(self.run, installer)
        self.retire(fresh)
        self.machine.free -= 6 * 1024 ** 3
        with self.assertRaisesRegex(Refused, 'growth'):
            lifecycle.serve(self.run, updater)
        self.assertEqual(len(self.machine.model.children), 2)
        self.machine.free += 6 * 1024 ** 3
        self.retire(updater)
        self.connect.assert_not_called()
        self.retire(installer)
        calls = self.machine.model.calls
        self.connect.assert_called_once()
        self.assertEqual(self.connect.call_args.args[2], ('mac', 'linux'))
        self.connect.return_value.__exit__.assert_called_once()
        self.assertFalse(any(call[1] == 'delete' for call in calls))
        self.assertEqual(list(self.machine.model.states.values()), ['stopped'] * 8)

    def command(self, name, pass_id):
        """Start each coordinator command from the saved file, as its own process does."""
        run = lifecycle.load(self.run.directory, self.machine.profile)
        with run.locked():
            return trial.transition(run, Namespace(command=name, pair=pass_id))

    def saved(self, pass_id):
        """Read what the next command will see, not what this process still remembers."""
        return json.loads(self.run.path.read_text())['passes'][pass_id]

    def test_refusal_before_staging_leaves_no_assignment(self):
        """Nothing reached the guest, so the pair must stay free to be asked for again or stopped."""
        fresh = self.run.data['plan']['p0_sequence'][0]
        model = self.machine.model

        def refuse(children):
            """Fail each check that runs before the staging command is sent."""
            manifest = self.run.directory / fresh / 'manifest.json'
            original = manifest.read_text()
            mac = self.run.selected(fresh)['guests']['mac']['name']
            with (mock.patch('guest_workflow.source_url', side_effect=Refused('no public origin')),
                  self.assertRaisesRegex(Refused, 'no public origin')):
                self.command('ask', fresh)
            self.assertNotIn('pending_task', self.saved(fresh))
            with mock.patch('guest_workflow.source_url', return_value='https://github.com/fictional/source'):
                with (mock.patch.dict(model.states, {mac: 'stopped'}),
                      self.assertRaisesRegex(Refused, 'must still be running')):
                    self.command('ask', fresh)
                self.assertNotIn('pending_task', self.saved(fresh))
                manifest.write_text(json.dumps(dict(json.loads(original), ssh={'alias': 'other'})))
                with self.assertRaisesRegex(Refused, 'SSH binding changed'):
                    self.command('ask', fresh)
                self.assertNotIn('pending_task', self.saved(fresh))
                manifest.write_text(original)
            self.assertFalse(any(BOOTSTRAP in call for call in model.calls))
            lifecycle.stop(self.run, fresh)
            brick_test.supervise(children)

        with mock.patch.object(lifecycle, 'supervise', refuse):
            lifecycle.serve(self.run, fresh)
        lifecycle.finish(self.run, fresh)

    def test_lost_staging_can_be_collected_and_stopped(self):
        """A staging command that failed on its way leaves an assignment that only `collect` can close.

        The guest never made its directory, and before this the export failed there too, so the pair could neither be
        collected nor stopped. The guest side is the real bootstrap in an empty home.
        """
        fresh = self.run.data['plan']['p0_sequence'][0]
        model = self.machine.model
        runner = model.runner
        home = self.enterContext(tempfile.TemporaryDirectory())
        reserved = []

        def guest(argv, **kwargs):
            """Drop the staging command, then let the export run."""
            if BOOTSTRAP not in argv:
                return runner(argv, **kwargs)
            if json.loads(kwargs['input'])['action'] == 'stage':
                reserved.append(self.saved(fresh).get('pending_task'))
                raise subprocess.CalledProcessError(1, argv)
            return subprocess.run([sys.executable, '-B', '-c', BOOTSTRAP], input=kwargs['input'], check=True,
                                  capture_output=True, timeout=10, env={'HOME': home})

        def recover(children):
            """Follow TRIAL.md: ask, collect, then stop."""
            with (mock.patch('guest_workflow.source_url', return_value='https://github.com/fictional/source'),
                  self.assertRaises(subprocess.CalledProcessError)):
                self.command('ask', fresh)
            task = self.saved(fresh)['pending_task']
            self.assertEqual(reserved, [task])
            with self.assertRaisesRegex(Refused, 'already started'):
                self.command('ask', fresh)
            with self.assertRaisesRegex(Refused, 'outstanding'):
                lifecycle.stop(self.run, fresh)
            rows = self.command('collect', fresh)
            self.assertEqual({name: row['status'] for name, row in rows.items()}, {'fresh-install': 'blocked'})
            self.assertNotIn('pending_task', self.saved(fresh))
            lifecycle.stop(self.run, fresh)
            brick_test.supervise(children)

        with mock.patch.object(model, 'runner', guest), mock.patch.object(lifecycle, 'supervise', recover):
            lifecycle.serve(self.run, fresh)
        lifecycle.finish(self.run, fresh)
        self.assertEqual(self.saved(fresh)['phase'], 'stopped')

    def test_ssh_failure_after_both_starts(self):
        """A verified shutdown releases the next pair even when setup raised before serving."""
        fresh, updater, _ = self.run.data['plan']['p0_sequence']

        def retire_failed(children):
            """Simulate the second invocation while the failed foreground owner waits."""
            self.assertEqual(len(children), 2)
            self.assertTrue(all(child.poll() is None for child in children))
            self.assertEqual(self.run.selected(fresh)['phase'], 'failed')
            lifecycle.stop(self.run, fresh)
            self.assertTrue(all(child.poll() == 0 for child in children))
            brick_test.supervise(children)

        with (mock.patch.object(self.run, 'connector', side_effect=Refused('SSH unavailable')),
              mock.patch.object(lifecycle, 'supervise', retire_failed),
              self.assertRaisesRegex(Refused, 'SSH unavailable')):
            lifecycle.serve(self.run, fresh)
        lifecycle.finish(self.run, fresh)
        self.assertEqual(self.run.selected(fresh)['trial_setup_error'], 'Refused')
        self.retire(updater)
