"""Exercise the commands independently of release verdicts and any real guest."""

from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import Mock, patch

from checkpoint_contract import REMOTE_MAC_PASS
from guest_operations import Operations
import skydive_commands as sky
import trial_commands as commands
from trial_guest import INSTALLER, UPDATER


def host(pid):
    """Identity includes a start time so a reused pid isn't the same terminal."""
    return dict(pid=pid, start='earlier', children=[dict(pid=pid + 1, start='earlier')])


class Commands(unittest.TestCase):
    def test_replaced_conversation(self):
        """A new capture on the same session cannot prove preservation or recovery."""
        old = dict(id='old', generation=1, captured_conversation='one')
        new = dict(old, captured_conversation='two')
        seed = dict(session=old, templates=['saved'], preferences=[{'compact': True}])
        with self.assertRaisesRegex(ValueError, 'preserved'):
            sky.check_snapshot('preserved', seed, dict(seed, session=new))
        peer = dict(new, id='peer')
        with self.assertRaisesRegex(ValueError, 'conversations'):
            sky.require_readded(dict(original=[old, peer], sessions=[new, peer],
                                      before={'session_ids': ['old', 'peer']}))

    def test_partial_seed_timeout(self):
        """A remote read timeout leaves the local sample intact and the next P0 command eligible."""
        with tempfile.TemporaryDirectory() as directory:
            task = dict(pass_id=INSTALLER, context=dict(pass_directory=directory, update_path='manual',
                                                       skydive=['old-sessions']))
            old = dict(id='old', generation=1, captured_conversation='one')
            proof = {}
            with (patch.object(Operations, 'sample_sessions', side_effect=[[old], subprocess.TimeoutExpired('ssh', 10)]),
                  patch.object(Operations, 'sample_hosts', return_value=([host(1)], 0))):
                sky.old_sessions(commands.operations(task, 'seed-old'), proof)
            self.assertEqual(proof['local']['sessions'], [old])
            self.assertTrue(proof['unavailable'])
            state = dict(task=task, steps=[dict(action=action, ok=True) for action in
                                           ('stage', 'installed', 'launch', 'old-remote', 'seed-old')])
            state['steps'][-1]['facts'] = proof
            with patch.object(sky, 'probe') as probe:
                commands.advance(Path(directory), state, 'upgrade')
                self.assertEqual([call.args[2] for call in probe.call_args_list], ['select-update', 'upgrade'])

    def test_delta(self):
        """An earlier or partially seeded session must never count as a newly working agent."""
        before = dict(ids=['old'], hosts=[host(1)])
        old, new = dict(id='old'), dict(id='new')
        self.assertEqual(sky.delta(before, [old, new], [host(1), host(3)]), (new, host(3)))
        for rows, hosts in [([old], [host(1), host(3)]), ([old, new], [host(1)]),
                            ([new], [host(3), host(5)]), ([new], [dict(host(3), children=[])])]:
            with self.subTest(rows=rows, hosts=hosts), self.assertRaises(ValueError):
                sky.delta(before, rows, hosts)

    def test_commands(self):
        """Authorization for a later batch must never be implied by staging the earlier one."""
        p0 = sky.groups(INSTALLER, 'manual', ['old-fixture'])
        self.assertEqual(p0, commands.groups(INSTALLER, 'manual'))
        full = sky.groups(INSTALLER, 'manual', ['old-sessions'])
        self.assertLess(list(full).index('seed'), list(full).index('upgrade'))
        self.assertLess(list(full).index('remote'), list(full).index('before'))
        p2 = sky.groups(INSTALLER, 'manual', ['p2-feedback-send', 'p2-announcements'])
        self.assertEqual(list(p2), ['stage', 'feed', 'bell', 'normal'])
        self.assertEqual(full.keys() & p2.keys(), {'stage'})
        self.assertEqual(list(sky.groups(REMOTE_MAC_PASS, None, [])), ['stage', 'install', 'peer', 'end', 'gone'])
        self.assertNotIn('pending', sky.groups(UPDATER, 'manual', []))
        self.assertIn('pending', sky.groups('upgrade-v1.0.0', 'manual', []))

    def test_seed_unavailable(self):
        """No captured conversation on the previous release blocks P1 but leaves P0 runnable."""
        with tempfile.TemporaryDirectory() as directory:
            task = dict(pass_id=INSTALLER, context=dict(pass_directory=directory))
            ops = commands.operations(task, 'seed-old')
            proof = {}
            with patch.object(ops, 'sample_sessions', return_value=[]):
                sky.old_sessions(ops, proof)
            self.assertTrue(proof['unavailable'])

    def test_old_session_comparison(self):
        """Separate invocations must preserve original identities across both app and agent restarts."""
        with tempfile.TemporaryDirectory() as directory:
            task = dict(pass_id=INSTALLER, context=dict(pass_directory=directory))
            old = dict(id='old', generation=1, captured_conversation='one')
            new = dict(id='new', generation=1, captured_conversation='two')
            with (patch.object(Operations, 'sample_sessions', return_value=[old]) as rows,
                  patch.object(Operations, 'sample_hosts', return_value=([host(1)], 0)) as hosts):
                seed = {}
                sky.old_sessions(commands.operations(task, 'seed-old'), seed)
                self.assertEqual(seed['local']['sessions'], [old])
                rows.return_value = [old, new]
                hosts.return_value = ([host(1), host(3)], 0)
                before = {}
                sky.survival(commands.operations(task, 'local-before'), 'local-before', before)
                self.assertTrue(before['survival']['survived'])
                rows.return_value = [dict(old, generation=2), new]
                hosts.return_value = ([host(5), host(3)], 0)
                after = {}
                sky.survival(commands.operations(task, 'local-after'), 'local-after', after)
                self.assertEqual(after['after']['appeared_hosts'], [host(5)])
                self.assertEqual(after['survival'], before['survival'])

    def test_frame_sequence(self):
        """One repeatable short name collects bounded ordered measurements, then closes."""
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            task = dict(pass_id='fresh', context=dict(pass_directory=directory, skydive=['window-drag'],
                                                     update_path=None))
            state = dict(task=task, steps=[])
            first = list(sky.groups('fresh', None, {}).values())
            state['steps'] = [dict(action=action, ok=True) for group in first[:-len(sky.FRAMES)] for action in group]
            with patch.object(sky, 'probe') as probe:
                for i in range(1, 20):
                    commands.advance(root, state, 'frame')
                    self.assertEqual(probe.call_args.args[2], f'frame{i}')
                    self.assertTrue(state['steps'][-1]['ok'])
                with self.assertRaisesRegex(RuntimeError, 'out of sequence'):
                    commands.advance(root, state, 'frame')
                self.assertEqual(probe.call_count, 19)

    def test_p2_stage(self):
        """The second assignment must still be operating on the installer pair's candidate."""
        desktop = {'pid': 42, 'start': 'earlier'}
        ops = Mock(task={'pass_id': INSTALLER}, context=dict(skydive=['p2-announcements'],
                                                            candidate='v1.2.3', desktop=desktop))
        ops.version.return_value = dict(installed='1.2.3', bundle='1.2.3', cli={'stdout': 'farhelm 1.2.3'},
                                        desktop_pids=[42], running_versions=['1.2.3'])
        with patch.object(commands, 'desktop', return_value=desktop) as sample:
            sky.probe(ops, {}, 'stage', {})
            sample.return_value = dict(desktop, start='later')
            with self.assertRaisesRegex(RuntimeError, 'desktop identity'):
                sky.probe(ops, {}, 'stage', {})

    def test_missing_feed(self):
        """404 proves an absent publication. A connection problem only prevents testing it."""
        for outcome in ('fail', 'could-not-run'):
            ops = Mock(task={}, observations={}, completed=set())
            ops.perform.return_value = dict(available=False, outcome=outcome, detail='missing feed')
            proof = {}
            with self.assertRaisesRegex(RuntimeError, 'missing feed'):
                sky.announcements(ops, 'feed', proof)
            self.assertEqual('product_failure' in proof, outcome == 'fail')
