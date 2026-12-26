"""Exercise the guest's actual on-disk gate, replacing AppKit and product operations."""

import io
import json
import os
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

import skydive_commands
import skydive_control as panel
import trial_commands as gate
from trial_guest import FORMAL_FILES, STAGED_FILES, INSTALLER, UPDATER
from test_window_geometry import trace


class Control(unittest.TestCase):
    def setUp(self):
        """Use one disposable staged assignment per case. Never run an app or probe a user session."""
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.path = self.root / 'sequence.json'
        self.real_probe = skydive_commands.probe
        self.probe = self.enterContext(patch.object(skydive_commands, 'probe'))
        self.stage()

    def stage(self, pair='fresh', checks=(), path=None):
        """Start just after signed-input staging. The panel has no staging privileges."""
        ctx = dict(pass_directory=str(self.root), update_path=path, skydive=list(checks))
        self.task = dict(task_id='current', pass_id=pair, context=ctx)
        gate.write_json(self.path, dict(task=self.task, steps=[dict(action='stage', ok=True, facts={})]),
                        replace=True)

    def saved(self):
        """Check what survives a helper exit, independent of the last screen update."""
        return json.loads(self.path.read_text())

    def test_wrappers(self):
        """P2 has its own launcher. A trial gets neither the code nor panel entry points."""
        self.assertTrue({'skydive_control.swift', 'skydive_control.py'} <= set(FORMAL_FILES) - set(STAGED_FILES))
        ops = SimpleNamespace(home=self.root, task=self.task, context=self.task['context'], pass_dir=self.root)
        gate.wrappers(ops)
        trial = self.root / 'trial'
        self.assertIn('skydive_control.py current install', (trial / 'install').read_text())
        self.assertIn('trial_commands.py current frame9', (trial / 'frame9').read_text())
        self.assertFalse((trial / 'frame').exists())
        self.stage(INSTALLER, ['p2-feedback-send', 'p2-announcements'])
        ops.task = self.task
        ops.context = self.task['context']
        gate.wrappers(ops)
        self.assertIn('skydive_control.py current feed', (self.root / 'p2/feed').read_text())
        self.assertFalse((self.root / 'p2/install').exists())

    def test_branch_recomputed(self):
        """Never offer a planned branch when selection at the update boundary changed it."""
        self.stage(UPDATER, path='ordinary')

        def changed(ops, state, action, facts):
            if action == 'select-update':
                ops.context['update_path'] = 'override'

        self.probe.side_effect = changed
        offers = []

        def accept(offer):
            offers.append((offer['label'], offer['status']))
            return offer['token'] or None

        panel.drive(self.root, 'current', 'install', accept)
        self.assertEqual(offers, [('install', ''), ('upgrade', 'INSTALLED AND LAUNCHED'),
                                  ('override', 'QUIT FOR OVERRIDE'), ('pending', 'OVERRIDE ACTIVE'),
                                  ('check', 'READY TO RESTART'), ('', 'Complete · RESTART VERIFIED')])

    def test_final_measurement_offer(self):
        """Only an isolated missed toggle ends helper work with a Finder instruction instead of Complete or STOP."""
        desktop = dict(pid=101, start='earlier')
        versions = dict(installed='1.2.3', bundle='1.2.3', cli=dict(stdout='farhelm 1.2.3'),
                        running_versions=['1.2.3'], desktop_pids=[101])

        def measure(ops, state, action, facts):
            """Drive real frame probes after the simulated candidate launch."""
            if action == 'launch':
                state['trial_desktop'] = desktop
            if action in skydive_commands.FRAMES:
                ops.context['candidate'] = 'v1.2.3'
                ops.version = lambda: versions
                self.real_probe(ops, state, action, facts)

        self.probe.side_effect = measure
        for misses, drag_lost in (((), False), ((4,), False), ((5,), False), ((7,), False), ((4, 5), False),
                                  ((), True), ((6,), True)):
            with self.subTest(misses=misses, drag_lost=drag_lost):
                self.stage()
                frames = [row['observation']['frame'] for row in trace(misses)]
                frames.extend([frames[-1]] * 9)
                if drag_lost:
                    frames[1] = frames[0]
                offers = []

                def accept(offer):
                    """A disabled button must never send a further command."""
                    offers.append(offer)
                    if misses == (5,) and offer['token'].endswith(':frame19'):
                        return 'terminal:' + offer['token']
                    return offer['token'] or None

                with (patch.object(gate, 'desktop', return_value=desktop), patch.object(skydive_commands, '_swift'),
                      patch.object(skydive_commands, 'settle', side_effect=frames)):
                    panel.drive(self.root, 'current', 'install', accept)
                    if misses == (5,):
                        # The fallback has no second line for the button caption.
                        reply = gate.terminal(self.root, 'current', 'frame19')
                        self.assertEqual(reply, 'Check Finder · Use icon view · Double-click an unselected folder icon')
                        continue
                self.assertEqual(offers[-2]['label'], 'F19 Settings closed')
                self.assertEqual(offers[-1]['token'], '')
                self.assertEqual(self.saved()['steps'][-1]['facts']['frames'], frames)
                if drag_lost or len(misses) > 1:
                    self.assertTrue(offers[-1]['status'].startswith('STOP'))
                elif misses:
                    self.assertEqual(offers[-1]['status'], 'Check Finder · Use icon view')
                    self.assertEqual(offers[-1]['label'], 'Double-click an unselected folder icon')
                else:
                    self.assertEqual(offers[-1]['status'], 'Complete · OK 19')

    def test_duplicate_stationary_marker(self):
        """A stale click for F8 must not satisfy F9 even if it would measure identical geometry."""
        accepted = []

        def duplicate(offer):
            if offer['label'] == 'F9 Delete dragged':
                return accepted[-1]
            accepted.append(offer['token'])
            return offer['token']

        with self.assertRaisesRegex(RuntimeError, 'unexpected control input'):
            panel.drive(self.root, 'current', 'install', duplicate)
        self.assertEqual(self.saved()['steps'][-1]['action'], 'frame8')
        self.assertIn('current:', accepted[-1])
        self.assertTrue(accepted[-1].endswith(':frame8'))

    def test_export_while_idle(self):
        """Export can freeze the sequence between offers. Even an already displayed click expires."""
        def close(offer):
            (self.root / 'closed').touch()
            return offer['token']

        with self.assertRaisesRegex(RuntimeError, 'out of sequence'):
            panel.drive(self.root, 'current', 'install', close)
        self.probe.assert_not_called()

    def test_wrong_assignment(self):
        """A stale launcher can't claim another assignment, even one with the same first step."""
        with self.assertRaisesRegex(RuntimeError, 'wrong assignment'):
            panel.drive(self.root, 'previous', 'install', self.fail)
        self.assertNotIn('control', self.saved())
        self.probe.assert_not_called()

    def test_idle_deadline_and_export(self):
        """An idle timeout mustn't run the next operation or turn completion into a failure."""
        child = SimpleNamespace(stdin=io.BytesIO())
        offer = dict(starting=False, token='next')
        with self.assertRaises(TimeoutError):
            panel.panel_exchange(self.root, child, offer, clock=iter([0, 14400]).__next__)
        self.assertIsNone(panel.panel_exchange(self.root, child, dict(offer, token=''),
                                               clock=iter([0, 14400]).__next__))
        (self.root / 'closed').touch()
        self.assertIsNone(panel.panel_exchange(self.root, child, offer))

    def test_failed_exchange_export(self):
        """A lost startup acknowledgment leaves a cause without a fabricated install receipt."""
        self.task.update(run_id='run', settings={})
        self.task['context'].update(candidate='candidate', previous=None, previous_commit=None,
                                    digest='digest', ssh={}, old_supports_override=False)
        state = self.saved()
        state['task'] = self.task
        gate.write_json(self.path, state, replace=True)

        def disconnect(offer):
            """A raw exception may include private output."""
            raise BrokenPipeError('private output')

        with self.assertRaises(BrokenPipeError):
            panel.drive(self.root, 'current', 'install', disconnect)
        with patch('trial_monitor.finish', return_value={}), patch.object(gate, 'operations'):
            body = gate.transfer(self.task, 'export')
        self.assertEqual(body['panel_error'], dict(command='install', error='BrokenPipeError'))
        self.assertEqual(body['control'], 'panel')
        self.assertEqual(body['steps'], state['steps'])

    def test_broken_panel_pipe(self):
        """EOF, partial writes and a second request in the same write must never count as a click."""
        for message in (b'', b'token', b'token\ntoken\n'):
            with self.subTest(message=message):
                read, write = os.pipe()
                with os.fdopen(read, 'rb') as output:
                    with os.fdopen(write, 'wb') as sender:
                        sender.write(message)
                    child = SimpleNamespace(stdin=io.BytesIO(), stdout=output, poll=lambda: None)
                    with self.assertRaisesRegex(RuntimeError, 'control stopped'):
                        panel.panel_exchange(self.root, child, dict(starting=False))

    def test_unavailable_seed(self):
        """Don't invite an unsafe old-session click after a good P0 run on an incomplete fixture."""
        self.stage(INSTALLER, ['old-sessions'], 'manual')

        def observe(ops, state, action, facts):
            if action == 'seed-old':
                facts['proof'] = {'unavailable': True}

        self.probe.side_effect = observe
        seen = []

        def accept(offer):
            seen.append(offer['status'])
            return offer['token'] or None

        panel.drive(self.root, 'current', 'install', accept)
        self.assertIn('OLD SESSIONS UNAVAILABLE', seen)
        self.assertEqual(seen[-1], 'Complete · AGENTS VERIFIED')
        self.assertEqual(self.saved()['steps'][-1]['action'], 'remote-agent')

    def test_death_before_and_after(self):
        """Losing either the startup ack or the installation reply cannot enable a second install."""
        for boundary, actions in [('install', []), ('peer', ['installed', 'launch'])]:
            self.stage()
            self.probe.reset_mock()

            def disconnect(offer):
                if offer['label'] == boundary:
                    raise BrokenPipeError
                return offer['token']

            with self.assertRaises(BrokenPipeError):
                panel.drive(self.root, 'current', 'install', disconnect)
            with self.assertRaisesRegex(RuntimeError, 'already started'):
                panel.drive(self.root, 'current', 'install', self.fail)
            with self.assertRaisesRegex(RuntimeError, 'handover'):
                gate.terminal(self.root, 'current', boundary)
            self.assertEqual([call.args[2] for call in self.probe.call_args_list], actions)

    def test_interruption_during_command(self):
        """Busy input loses the sequence lock. Interrupted work stays uncertain even after lock release."""
        def interrupt(*args):
            with self.assertRaises(BlockingIOError):
                gate.terminal(self.root, 'current', 'peer')
            raise KeyboardInterrupt

        self.probe.side_effect = interrupt
        with self.assertRaises(KeyboardInterrupt):
            panel.drive(self.root, 'current', 'install', lambda offer: offer['token'])
        self.assertEqual(self.saved()['in_flight'], 'installed')
        with self.assertRaisesRegex(RuntimeError, 'handover'):
            gate.terminal(self.root, 'current', 'install')
        self.probe.assert_called_once()

    def test_stop(self):
        """A failed probe closes both interfaces, preserving the safe failure reason and earlier actions."""
        self.probe.side_effect = [None, None, RuntimeError('private output')]
        offers = []

        def record(offer):
            offers.append(offer)
            return offer['token'] or None

        panel.drive(self.root, 'current', 'install', record)
        self.assertEqual(offers[-1]['status'], 'STOP - peer failed (RuntimeError)')
        self.assertEqual(offers[-1]['token'], '')
        self.assertEqual([s['ok'] for s in self.saved()['steps']], [True, True, True, False])

    def test_explicit_switch(self):
        """A confirmed handover after F8 allows only F9 next. Replaying a short frame name is unsafe."""
        def switch(offer):
            if offer['label'] == 'F9 Delete dragged':
                return 'terminal:' + offer['token']
            return offer['token']

        panel.drive(self.root, 'current', 'install', switch)
        self.assertEqual(self.saved()['steps'][-1]['action'], 'frame8')
        for wrong in ('frame8', 'frame', 'frame10'):
            with self.assertRaisesRegex(RuntimeError, 'out of sequence'):
                gate.terminal(self.root, 'current', wrong)
        self.assertEqual(gate.terminal(self.root, 'current', 'frame9'), 'OK 9')
        self.assertEqual(self.saved()['steps'][-1]['source'], 'terminal')
