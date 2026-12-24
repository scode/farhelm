"""Exercise the rehearsal through real workflow files and synthetic Tart children."""

from functools import partial
import unittest
from unittest import mock

import brick_test
from control import Refused
import test_native_coordinator as fixtures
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
              mock.patch.object(lifecycle, 'metadata', return_value=({}, {}))):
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
