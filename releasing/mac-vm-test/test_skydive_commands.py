"""Exercise the commands independently of release verdicts and any real guest."""

import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import Mock, patch

from checkpoint_contract import REMOTE_MAC_PASS
from guest_operations import Operations
import skydive_commands as sky
import trial_commands as commands
from test_window_geometry import observation, trace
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

    def test_uncaptured_conversation_stops_before_remove(self):
        """Stop while both sessions still exist. After Remove, a missing conversation would look like a lost one.

        It's the fixture that isn't ready, so this must not count as a product failure either.
        """
        rows = [dict(id='old', generation=1, captured_conversation='one'),
                dict(id='new', generation=1, captured_conversation=None)]
        with tempfile.TemporaryDirectory() as directory:
            task = dict(pass_id=INSTALLER, context=dict(pass_directory=directory))
            with (patch.object(Operations, 'perform', return_value=dict(session_ids=['old', 'new'])),
                  patch.object(Operations, 'sample_sessions', return_value=rows)):
                proof = {}
                with self.assertRaisesRegex(RuntimeError, 'no captured conversation') as caught:
                    sky.menu(commands.operations(task, 'before-remove'), 'before-remove', proof)
                self.assertNotIn('product_failure', proof)
                self.assertEqual(proof['original'], rows)
                self.assertIn('no captured conversation before Remove',
                              commands.failure('before-remove', caught.exception))
                rows[1]['captured_conversation'] = 'two'
                sky.menu(commands.operations(task, 'before-remove'), 'before-remove', {})

    def test_addendum_is_checked_against_the_assignment(self):
        """The guest answers for the text it was given. Later edits to the host's file prove nothing about it."""
        version = '1.0.0'
        live = dict(installed=version, bundle=version, cli={'stdout': 'farhelm ' + version}, desktop_pids=[1],
                    running_versions=[version])
        facts = dict(versions=live, desktop=dict(pid=1, start='first'))
        with tempfile.TemporaryDirectory() as directory:
            entry = dict(previous='v0.9.0', pending_task=dict(checks=['addendum'], addendum='Check the new dialog.'))
            run = Mock(directory=Path(directory), data=dict(plan=dict(candidate='v1.0.0')))
            run.selected.return_value = entry
            file = run.directory / 'addendum.md'
            for change in (lambda: file.write_text('Something else.'), lambda: file.write_bytes(b'\xff'), file.unlink):
                change()
                given = hashlib.sha256(b'Check the new dialog.').hexdigest()
                sky.validate(run, 'fresh', 'extra', dict(facts, addendum=given))
                with self.assertRaisesRegex(ValueError, 'addendum changed'):
                    other = hashlib.sha256(b'Something else.').hexdigest()
                    sky.validate(run, 'fresh', 'extra', dict(facts, addendum=other))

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
        """Only the next numbered fallback helper can take a measurement, even for stationary frames."""
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            task = dict(pass_id='fresh', context=dict(pass_directory=directory, skydive=['window-drag'],
                                                     update_path=None))
            state = dict(task=task, steps=[])
            first = list(sky.groups('fresh', None, {}).values())
            state['steps'] = [dict(action=action, ok=True) for group in first[:-len(sky.FRAMES)] for action in group]
            with patch.object(sky, 'probe') as probe:
                for i in range(1, 20):
                    commands.advance(root, state, f'frame{i}')
                    self.assertEqual(probe.call_args.args[2], f'frame{i}')
                    self.assertTrue(state['steps'][-1]['ok'])
                with self.assertRaisesRegex(RuntimeError, 'out of sequence'):
                    commands.advance(root, state, 'frame19')
                self.assertEqual(probe.call_count, 19)

    def test_panel_relaunch_waits_only_for_exit(self):
        """A fast click after Quit may observe the old process. Never retry the launch itself."""
        ops = Mock()
        ops.version.side_effect = [dict(desktop_running=value) for value in (True, True, False)]
        facts = {}
        pauses = []
        sky.wait_for_quit(ops, facts, clock=iter([0, 1, 2, 3]).__next__, pause=pauses.append)
        self.assertEqual(facts['wait_seconds'], 3)
        self.assertEqual(len(pauses), 2)
        ops.version.side_effect = None
        ops.version.return_value = dict(desktop_running=True)
        with self.assertRaisesRegex(RuntimeError, 'still running'):
            sky.wait_for_quit(ops, facts, clock=iter([0, 10, 10]).__next__, pause=self.fail)
        ops.perform.assert_not_called()

    def test_frame_driver_lifetime(self):
        """Two marker commands share one child. Stopping early must release it by EOF."""
        desktop = dict(pid=101, start='earlier')
        ops = Mock(task=dict(pass_id='fresh'), context=dict(skydive=['window-drag'], candidate='v1.2.3'))
        ops.version.return_value = dict(installed='1.2.3', bundle='1.2.3', cli=dict(stdout='farhelm 1.2.3'),
                                        running_versions=['1.2.3'], desktop_pids=[101])
        state = dict(trial_desktop=desktop)
        # Exercise real pipes with a fictional window server. Each fresh
        # observation echoes the request just as the Swift helper does.
        program = """import json, sys
value = json.loads(sys.argv[1])
print('ready', flush=True)
for request in sys.stdin:
    if request.startswith('frame2-'):
        value['windows'][0]['bounds']['X'] = 197
    print(json.dumps(dict(value, request=request.strip())), flush=True)
"""
        children = []
        spawn = subprocess.Popen

        def substitute(argv, **options):
            """Use the driver's actual pipe configuration and keep the child for the exit assertion."""
            self.assertEqual(argv[-2:], ['--serve', '101'])
            child = spawn([sys.executable, '-B', '-c', program, json.dumps(observation())], **options)
            children.append(child)
            return child

        with (patch.object(commands, 'desktop', return_value=desktop),
              patch.object(subprocess, 'Popen', side_effect=substitute), sky.frame_sampler()):
            self.assertFalse(children)
            for marker, x in [('frame1', 112), ('frame2', 197)]:
                facts = {}
                sky.probe(ops, state, marker, facts)
                self.assertEqual(facts['proof']['frame']['x'], x)
                self.assertEqual(len(children), 1)
                self.assertIsNone(children[0].poll())
        self.assertEqual(children[0].returncode, 0)

    def test_partial_frame_response_and_stuck_helper(self):
        """A partial line is no measurement. A child ignoring EOF must be killed and reaped."""
        child = Mock()
        child.stdout.read.side_effect = [b'ready\n', b'{"unfinished"']
        child.wait.side_effect = subprocess.TimeoutExpired('swift', 2)
        with (patch.object(subprocess, 'Popen') as spawn,
              patch.object(sky.select, 'select', side_effect=[([1], [], []), ([1], [], []), ([], [], [])])):
            spawn.return_value.__enter__.return_value = child
            with self.assertRaises(subprocess.TimeoutExpired) as error:
                with sky._swift(101) as query:
                    query('frame1-0', float('inf'))
            self.assertIsInstance(error.exception.__context__, TimeoutError)
            child.stdin.close.assert_called_once()
            child.kill.assert_called_once()
            spawn.return_value.__exit__.assert_called_once()

    def test_settled_wrong_geometry(self):
        """An intermediate control move still fails after the window returns to its prior position."""
        desktop = dict(pid=101, start='earlier')
        ops = Mock(task=dict(pass_id='fresh'), context=dict(skydive=['window-drag'], candidate='v1.2.3'))
        ops.version.return_value = dict(installed='1.2.3', bundle='1.2.3', cli=dict(stdout='farhelm 1.2.3'),
                                        running_versions=['1.2.3'], desktop_pids=[101])
        frames = [row['observation']['frame'] for row in trace()]
        frames.extend([frames[-1]] * 8)
        frames[8]['x'] += 3
        facts = {}
        state = dict(trial_desktop=desktop, frames=frames)
        restored = observation()
        restored['windows'][0]['bounds'].update(X=137, Y=76)
        with (patch.object(commands, 'desktop', return_value=desktop), patch.object(sky, '_swift') as helper,
              self.assertRaisesRegex(RuntimeError, 'control interaction')):
            helper.return_value.__enter__.return_value.side_effect = lambda request, _: dict(restored, request=request)
            sky.probe(ops, state, 'frame19', facts)
        self.assertEqual(frames[-1], frames[6])
        self.assertEqual(facts['proof']['frames'], frames)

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
