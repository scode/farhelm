"""Exercise speculative VM work across the real workflow and pair locks."""

import fcntl
from pathlib import Path
import unittest
from unittest.mock import Mock, patch

import brick_pool
import test_skydive_run
from checkpoint_contract import REMOTE_MAC_PASS
from control import Refused, atomic_json
from trial_guest import FRESH, INSTALLER


class Pool(unittest.TestCase):
    """Only Tart, credentials, public downloads and host resources are fictional."""

    def setUp(self):
        """Keep the normal Skydive consent and scope checks in the activation path."""
        fixture = test_skydive_run.OperatorRun()
        self.addCleanup(fixture.doCleanups)
        fixture.setUp()
        self.run_state = fixture.flow
        self.model = fixture.f.model
        self.bases = self.model.states.copy()
        self.spawns = self.enterContext(patch.object(self.model, 'spawn', wraps=self.model.spawn))
        self.connect = self.enterContext(patch('inference.connect'))
        self.room = self.enterContext(patch('brick_pool.room_for_peer', return_value=True))
        self.inputs = self.enterContext(patch('skydive_inputs.prepare_inputs', return_value={}))

    def test_remote_peer_uses_distinct_frozen_base(self):
        """Remote Login can be specific to the peer image. Check its identity and stopped state."""
        run = self.run_state
        peer = dict(name='separate-peer', mac_address='02:00:00:00:00:ff')
        directory = Path(run.profile.values['tart_home']) / 'vms' / peer['name']
        directory.mkdir()
        atomic_json(directory / 'config.json', {'macAddress': peer['mac_address']})
        run.profile.values['remote_mac_base'] = peer
        roles = ('mac', 'remote-mac')
        self.model.states[peer['name']] = 'running'
        with self.assertRaisesRegex(Refused, 'remain stopped'):
            brick_pool.bases(run, roles)
        self.model.states[peer['name']] = 'stopped'
        sources = brick_pool.bases(run, roles)
        self.assertEqual(sources['remote-mac'], peer['name'])
        self.assertEqual(sources['mac'], run.profile.values['mac_base']['name'])

    def test_clones_leave_workflow_available_and_low_memory_defers_boot(self):
        """A slow clone mustn't delay a scope stop. Memory pressure should cost only a cold start."""
        run = self.run_state
        self.room.return_value = False
        with run.locked():
            run.limit_scope('p0-only')
            run.prepare(FRESH, [])
            run.data.update(pool='running', format=3)
            run.save()
        original = self.model.runner

        def inspect(argv, **kwargs):
            """Test the independent command's actual lock without waiting for a timeout."""
            if argv[1] == 'clone':
                with (run.directory / '.workflow.lock').open('a') as stream:
                    fcntl.flock(stream, fcntl.LOCK_EX | fcntl.LOCK_NB)
            return original(argv, **kwargs)

        with patch.object(self.model, 'runner', inspect):
            self.assertTrue(brick_pool.park_next(run))
        brick_pool.advance(run, [])
        with run.locked():
            self.assertEqual(run.selected(INSTALLER)['reserve'], 'cold')
            self.assertEqual(self.spawns.call_count, 2)
            run.cleanup(FRESH, discard_failed=True)
            run.prepare(INSTALLER, [])
            self.assertEqual(self.spawns.call_count, 4)
            run.cleanup(INSTALLER, discard_failed=True)
            brick_pool.drain(run)
        self.assertEqual(self.model.states, self.bases)

    def test_scoped_pool_serves_one_peer_per_activation(self):
        """A live assignment may overlap the next headless boot, never a second window.

        Drive the foreground loop at its scheduling boundary. No real sleep
        or race against a background thread is needed to make progress.
        """
        run = self.run_state
        with run.locked():
            run.limit_scope('p1-only')
            run.prepare(FRESH, [])
            run.selected(FRESH)['pending_task'] = dict(id='active', checks=run.operator_checks(FRESH))
            run.save()
        initial = self.spawns.call_count
        self.assertEqual(initial, 2)

        def handoff(_):
            """Activate the installer once, then stop before using the reserved remote Mac."""
            nonlocal ticks
            ticks += 1
            self.assertLess(ticks, 10)
            with run.locked():
                installer = run.selected(INSTALLER)
                remote = run.selected(REMOTE_MAC_PASS)
                self.assertNotIn('reserve', run.selected('fresh'))
                if installer.get('reserve') != 'peer':
                    return
                if installer['phase'] == 'pending':
                    self.assertEqual(self.spawns.call_count, initial + 1)
                    peer = self.spawns.call_args.args[0]
                    self.assertIn('--no-graphics', peer)
                    self.assertTrue(peer[-1].endswith('-linux'))
                    self.assertEqual(self.model.states[peer[-1]], 'running')
                    self.connect.assert_not_called()
                    with self.assertRaises(Refused):
                        run.prepare(INSTALLER, [])
                    with self.assertRaisesRegex(Refused, 'outstanding'):
                        run.cleanup(FRESH, discard_failed=True)
                    # Model operator release without claiming a product pass.
                    run.selected(FRESH).pop('pending_task')
                    run.cleanup(FRESH, discard_failed=True)
                    children = []
                    run.prepare(INSTALLER, children)
                    self.assertEqual(len(children), 1)
                    self.assertEqual(installer['guests']['linux']['name'], peer[-1])
                    self.assertEqual(self.spawns.call_count, initial + 2)
                    self.assertNotIn('--no-graphics', self.spawns.call_args.args[0])
                    with self.assertRaises(Refused):
                        run.prepare(INSTALLER, [])
                    self.connect.assert_called_once()
                    return
                if remote.get('reserve') != 'peer':
                    return
                self.assertEqual(remote['phase'], 'pending')
                self.assertEqual(self.spawns.call_count, initial + 3)
                peer = self.spawns.call_args.args[0]
                self.assertIn('--no-graphics', peer)
                self.assertTrue(peer[-1].endswith('-remote-mac'))
                self.assertEqual(self.model.states[peer[-1]], 'running')
                run.limit_scope('p0-only')
                brick_pool.drain(run)
                self.assertNotIn(peer[-1], self.model.states)
                self.assertNotIn('reserve', remote)
                self.assertEqual(installer['phase'], 'ready')
                for guest in installer['guests'].values():
                    self.assertEqual(self.model.states[guest['name']], 'running')
                run.cleanup(INSTALLER, discard_failed=True)

        ticks = 0
        run.pause = handoff
        # A leaked fake guest would otherwise spin the production owner
        # forever on failure. Assert the exact handles and exit states here.
        with patch('brick_test.supervise') as supervise:
            brick_pool.serve(run)
        self.assertEqual(run.data['pool'], 'stopped')
        self.assertEqual(self.model.states, self.bases)
        self.assertEqual(set(self.inputs.call_args.args[1]), {INSTALLER, REMOTE_MAC_PASS})
        supervise.assert_called_once_with([self.model.children[2], self.model.children[4]])
        self.assertTrue(all(child.poll() == 0 for child in self.model.children))

    def test_interrupted_pool_is_recorded_as_failed(self):
        """Ctrl-C ends the pool like any error. A saved `running` would claim an owner that is gone."""
        run = self.run_state
        with run.locked():
            run.limit_scope('p0-only')
        run.pause = Mock(side_effect=KeyboardInterrupt)
        with patch('brick_test.supervise') as supervise, self.assertRaises(KeyboardInterrupt):
            brick_pool.serve(run)
        run.pause.assert_called_once()
        supervise.assert_called_once_with([])
        with run.locked():
            self.assertEqual(run.data['pool'], 'failed')
            brick_pool.drain(run)
        self.assertEqual(self.model.states, self.bases)

    def test_lost_peer_owner_blocks_activation(self):
        """A running peer and its saved identity alone cannot replace the pool's live lease."""
        run = self.run_state
        with run.locked():
            run.limit_scope('p0-only')
            run.prepare(FRESH, [])
            run.data.update(pool='running', format=3)
            run.save()
        children = []
        with brick_pool.lease(run):
            for _ in range(4):
                brick_pool.advance(run, children)
                if children:
                    break
            self.assertEqual(len(children), 1)
            self.assertIsNone(children[0].poll())
        with run.locked():
            run.cleanup(FRESH, discard_failed=True)
            with self.assertRaisesRegex(Refused, 'owner missing'):
                run.prepare(INSTALLER, [])
            self.assertEqual(run.selected(INSTALLER)['phase'], 'pending')
            self.assertEqual(self.spawns.call_count, 3)
            brick_pool.drain(run)
        self.assertEqual(children[0].poll(), 0)
        self.assertEqual(self.model.states, self.bases)
