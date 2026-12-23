"""Exercise native action construction and the process boundary around Restart.

The fake provider proves call ordering, never Farhelm behavior. Actual release
acceptance still needs its genuine provider event stream and inspected images.
"""

import io
import json
from pathlib import Path
import tempfile
import types
import unittest
from unittest import mock

from guest_operations import Operations, serve
from guest_ui import NativeUI, tool_definition
from test_guest_tester import task


def ui_call(identifier, target, method, args):
    """Build the structured client envelope without executable model text."""
    return {'jsonrpc': '2.0', 'id': identifier, 'method': 'tools/call',
            'params': {'name': 'brick_ui', 'arguments': {'target': target, 'method': method, 'args': args}}}


def version(value, running=True):
    """Distinguish the actual executable from candidate bytes already installed on disk."""
    return {'installed': '0.30.0', 'bundle': '0.30.0', 'desktop_running': running,
            'running_versions': [value] if running else [],
            'desktop_pids': [101 if value == '0.29.0' else 202] if running else []}


class NativeUITests(unittest.TestCase):
    """A restart crosses processes under harness control, never inside an arbitrary UI script."""

    def setUp(self):
        """Keep all receipts in an owned fictional pass with injected process observations."""
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.output = self.root / 'pass/attempt/output'
        (self.output / 'work').mkdir(parents=True)
        self.task = task()
        self.task.update(check_id='update-relaunch', pass_id='p0-installer-upgrade')
        self.task['context'] = {'pass_directory': str(self.root / 'pass'),
                                'candidate': 'v0.30.0', 'previous': 'v0.29.0'}
        self.operations = Operations(self.task, self.output, home=self.root / 'guest')

    def test_native_text_is_an_argument_and_cannot_batch_another_action(self):
        """Punctuation in entered text cannot become a second JavaScript statement or native input."""
        ui = NativeUI(self.operations)
        ui.bound.add('farhelm')
        text = 'hello"); await brickFarhelm.click(99); //'
        request = ui.prepare(ui_call(1, 'farhelm', 'paste', [text]))
        self.assertEqual(request['params']['arguments']['code'],
                         'await brickFarhelm.paste(' + json.dumps(text) + ');')
        with self.assertRaisesRegex(RuntimeError, 'documented arguments'):
            ui.prepare(ui_call(2, 'farhelm', 'typeText', [text]))
        with self.assertRaisesRegex(RuntimeError, 'documented arguments'):
            ui.prepare(ui_call(2, 'farhelm', 'eval', ['arbitrary code']))

    def test_text_range_selection_is_finder_only(self):
        """A writable Farhelm field can reject selection and end the whole attempt.

        The provider's own docs still mention selectText, so check both what
        the guest sees and what the bridge will send for a bound app.
        """
        methods = tool_definition()['inputSchema']['properties']['method']['enum']
        self.assertNotIn('selectText', methods)
        self.assertIn('finderSelectText', methods)
        ui = NativeUI(self.operations)
        ui.bound.update(('farhelm', 'finder'))
        for method in ('selectText', 'finderSelectText'):
            with self.subTest(method=method), self.assertRaisesRegex(RuntimeError, 'documented arguments'):
                ui.prepare(ui_call(1, 'farhelm', method, [52, '~']))
        request = ui.prepare(ui_call(2, 'finder', 'finderSelectText', [52, '~']))
        self.assertEqual(request['params']['arguments']['code'], 'await brickFinder.selectText(52, "~");')

    def test_absent_farhelm_cannot_be_launched_by_native_binding(self):
        """Binding after a failed restart must not turn an absent app into an apparent successful return."""
        ui = NativeUI(self.operations)
        with mock.patch.object(self.operations, 'version', return_value=version('0.29.0', running=False)):
            with self.assertRaisesRegex(RuntimeError, 'cannot launch'):
                ui.prepare(ui_call(1, 'farhelm', 'bind', []))
        self.assertEqual(ui.bound, set())

    def test_announcements_allow_one_native_quit_before_each_launch(self):
        """Both candidate processes need a Quit, with a fresh binding after the staged launch."""
        self.task['check_id'] = 'p2-announcements'
        ui = NativeUI(self.operations)
        bind = ui_call(1, 'farhelm', 'bind', [])
        quit_call = ui_call(2, 'farhelm', 'quit', [])
        response = {'result': {'content': []}}
        with mock.patch.object(self.operations, 'version', return_value=version('0.30.0')):
            ui.prepare(bind)
            ui.complete(bind['params']['arguments'], response)
            with self.assertRaisesRegex(RuntimeError, 'verify publication'):
                ui.prepare(quit_call)
            self.operations.observations['announcements_feed'] = {'available': True}

            for launch in ('launch_announcements', 'relaunch_announcements'):
                with self.subTest(launch=launch):
                    request = ui.prepare(quit_call)
                    self.assertEqual(request['params']['arguments']['code'], 'await brickFarhelm.pressKey("super+q");')
                    ui.complete(quit_call['params']['arguments'], response)
                    self.assertNotIn('farhelm', ui.bound)
                    with self.assertRaisesRegex(RuntimeError, 'already attempted'):
                        ui.prepare(quit_call)

                    self.operations.completed.add(launch)
                    if launch == 'launch_announcements':
                        with self.assertRaisesRegex(RuntimeError, 'bind the running candidate'):
                            ui.prepare(quit_call)
                    ui.prepare(bind)
                    ui.complete(bind['params']['arguments'], response)

            with self.assertRaisesRegex(RuntimeError, 'already attempted'):
                ui.prepare(quit_call)
        self.assertNotIn('reopen_quit', self.operations.completed)

    def test_staged_override_can_quit_before_discovery_but_not_before_p0_restart(self):
        """Only checkpoints that stage the override can quit the old process.

P0 keeps that process running across checkpoints so its Restart to update
offer can drive the candidate relaunch. Bonus discovery and restart share a
checkpoint. A second Quit in that checkpoint could dismiss the running updater.
"""
        cases = (
            ('update-discovery', 'p0-updater-upgrade', 'override', True),
            ('update-relaunch', 'upgrade-v0.29.0', 'override', True),
            ('update-relaunch', 'p0-updater-upgrade', 'override', False),
            ('update-discovery', 'p0-updater-upgrade', 'ordinary', False),
        )
        for check, pass_id, path, can_quit in cases:
            with self.subTest(check=check, pass_id=pass_id, path=path):
                self.task.update(check_id=check, pass_id=pass_id)
                self.operations.context['update_path'] = path
                self.operations.completed.clear()
                ui = NativeUI(self.operations)
                call = ui_call(1, 'farhelm', 'quit', [])
                with mock.patch.object(self.operations, 'version', return_value=version('0.29.0')):
                    if not can_quit:
                        ui.bound.add('farhelm')
                        with self.assertRaisesRegex(RuntimeError, 'requires an update override'):
                            ui.prepare(call)
                        continue
                    with self.assertRaisesRegex(RuntimeError, 'bind the running previous release'):
                        ui.prepare(call)
                    ui.bound.add('farhelm')
                    request = ui.prepare(call)
                    self.assertEqual(request['params']['arguments']['code'], 'await brickFarhelm.pressKey("super+q");')
                    ui.complete(call['params']['arguments'], {'result': {'content': []}})
                    self.assertNotIn('farhelm', ui.bound)
                    self.assertNotIn('reopen_quit', self.operations.completed)
                    with self.assertRaisesRegex(RuntimeError, 'already attempted'):
                        ui.prepare(call)

    def test_ax_only_menu_observation_cannot_reuse_an_earlier_image(self):
        """A successful menu observation may omit its image; retain it without borrowing stale calibration."""
        self.task.update(check_id='window-drag', pass_id='fresh')
        ui = NativeUI(self.operations)
        self.operations.latest_images['finder'] = {'sequence': 1}
        response = {'result': {'content': [{'type': 'text', 'text': 'controlled menu AX state'}]}}
        ui.complete({'target': 'finder', 'method': 'getAXStateAndScreenshot', 'args': []}, response)
        self.assertIsNone(self.operations.latest_images['finder'])
        self.assertEqual(response['result']['content'][0]['text'], 'controlled menu AX state')

    def test_restart_waits_for_candidate_before_native_rebind(self):
        """Restart and its rebind share the client's MCP metadata and finish before a queued read.

        A missing protocol version or capability map can make the provider
        reject the rebind after the one allowed click already took effect.
        """
        replies = [{'jsonrpc': '2.0', 'id': identifier, 'result': {'content': []}} for identifier in (1, 2, 2, 3)]
        native = types.SimpleNamespace(stdin=io.StringIO(), stdout=io.StringIO(
            ''.join(json.dumps(reply) + '\n' for reply in replies)))
        calls = [ui_call(1, 'farhelm', 'bind', []), ui_call(2, 'farhelm', 'restart', [[150, 80]]),
                 ui_call(3, 'farhelm', 'getAXState', [{'disableDiffing': True}])]
        metadata = {'io.modelcontextprotocol/protocolVersion': '2026-07-28',
                    'io.modelcontextprotocol/clientCapabilities': {'roots': {}}}
        calls[1]['params']['_meta'] = metadata
        responses = []
        observations = [version('0.29.0'), version('0.29.0'), version('0.30.0'), version('0.30.0')]
        with mock.patch.object(self.operations, 'version', side_effect=observations):
            serve(self.task, self.output, native, map(json.dumps, calls), responses.append, self.operations)
        self.assertFalse(any(row.get('result', {}).get('isError') for row in responses))
        requests = [json.loads(line)['params'] for line in native.stdin.getvalue().splitlines()]
        self.assertEqual([params.get('_meta') for params in requests], [None, metadata, metadata, None])
        self.assertNotIn('_meta', requests[0])
        codes = [params['arguments']['code'] for params in requests]
        self.assertEqual(len(codes), 4)
        self.assertIn('cua.getApp', codes[0])
        self.assertEqual(codes[1], 'await brickFarhelm.click([150, 80]);')
        self.assertIn('cua.getApp', codes[2])
        self.assertIn('getAXState', codes[3])
        transition = json.loads(next((self.output / 'work').glob('*restart-transition.json')).read_text())
        self.assertEqual(transition['before']['running_versions'], ['0.29.0'])
        self.assertEqual(transition['after']['running_versions'], ['0.30.0'])

    def test_restart_resumes_the_call_that_requested_input(self):
        """Only the client's answer can complete a suspended click or rebind.

        Restart uses one client request for two distinct native calls. An
        answer to the rebind must never reach the earlier click. Conversely,
        an answer to the click must not leak into the initial rebind.
        """
        def answer(identifier, state):
            """The client repeats the public tool arguments even when the rebind needs input."""
            call = ui_call(identifier, 'farhelm', 'restart', [[150, 80]])
            call['params'].update(inputResponses={'ask': {'answer': state}}, requestState=state)
            return call

        calls = [ui_call(1, 'farhelm', 'bind', []), ui_call(2, 'farhelm', 'restart', [[150, 80]]),
                 answer(3, 'click'), answer(4, 'bind')]
        replies = [{'jsonrpc': '2.0', 'id': identifier, 'result': (
            {'resultType': 'input_required', 'requestState': state, 'inputRequests': {'ask': {}}}
            if state else {'content': []})}
            for identifier, state in [(1, None), (2, 'click'), (3, None), (3, 'bind'), (4, None)]]
        native = types.SimpleNamespace(stdin=io.StringIO(), stdout=io.StringIO(
            ''.join(json.dumps(reply) + '\n' for reply in replies)))
        responses = []
        observations = [version('0.29.0'), version('0.29.0'), version('0.30.0'), version('0.30.0')]
        with mock.patch.object(self.operations, 'version', side_effect=observations):
            serve(self.task, self.output, native, map(json.dumps, calls), responses.append, self.operations)
        self.assertIsNone(self.operations.failure)
        self.assertEqual(responses, [replies[0], replies[1], replies[3], replies[4]])
        requests = [json.loads(line) for line in native.stdin.getvalue().splitlines()]
        self.assertEqual([row['id'] for row in requests], [1, 2, 3, 3, 4])
        params = [row['params'] for row in requests]
        self.assertEqual(params[1]['arguments'], params[2]['arguments'])
        self.assertIn('.click(', params[2]['arguments']['code'])
        self.assertEqual(params[3]['arguments'], params[4]['arguments'])
        self.assertIn('cua.getApp', params[4]['arguments']['code'])
        for field in ('requestState', 'inputResponses'):
            self.assertEqual([p.get(field) for p in params],
                             [None, None, calls[2]['params'][field], None, calls[3]['params'][field]])

    def test_wrong_input_response_closes_the_gate(self):
        """An unrelated answer cannot complete a pending bind or authorize another UI action."""
        first = ui_call(1, 'finder', 'bind', [])
        wrong = ui_call(2, 'finder', 'bind', [])
        wrong['params'].update(inputResponses={'ask': {}}, requestState='different')
        reply = {'jsonrpc': '2.0', 'id': 1, 'result': {'resultType': 'input_required', 'requestState': 'pending',
                                                     'inputRequests': {'ask': {}}}}
        native = types.SimpleNamespace(stdin=io.StringIO(), stdout=io.StringIO(json.dumps(reply) + '\n'))
        responses = []
        serve(self.task, self.output, native, map(json.dumps, [first, wrong]), responses.append, self.operations)
        self.assertIn('matching native input response', self.operations.failure)
        self.assertEqual(len(native.stdin.getvalue().splitlines()), 1)
        self.assertTrue(responses[-1]['result']['isError'])

    def test_stateless_input_response_must_answer_the_requested_key(self):
        """Without a state token the input keys still distinguish unrelated answers."""
        first = ui_call(1, 'finder', 'bind', [])
        wrong = ui_call(2, 'finder', 'bind', [])
        wrong['params']['inputResponses'] = {'other': {}}
        reply = {'jsonrpc': '2.0', 'id': 1, 'result': {'resultType': 'input_required', 'inputRequests': {'ask': {}}}}
        native = types.SimpleNamespace(stdin=io.StringIO(), stdout=io.StringIO(json.dumps(reply) + '\n'))
        serve(self.task, self.output, native, map(json.dumps, [first, wrong]), lambda value: None, self.operations)
        self.assertIn('matching native input response', self.operations.failure)
        self.assertEqual(len(native.stdin.getvalue().splitlines()), 1)

    def test_missing_candidate_refuses_without_native_rebind_or_second_click(self):
        """A restart timeout retains the last process observation and never repairs itself by launching the app."""
        ui = NativeUI(self.operations, clock=iter((0, 61)).__next__, pause=lambda value: self.fail('unbounded wait'))
        ui.bound.add('farhelm')
        call = ui_call(1, 'farhelm', 'restart', [[150, 80]])
        with mock.patch.object(self.operations, 'version', return_value=version('0.29.0')):
            ui.prepare(call)
            with self.assertRaisesRegex(RuntimeError, 'did not return'):
                ui.settle_restart(call)
            with self.assertRaisesRegex(RuntimeError, 'already attempted'):
                ui.prepare(call)
        self.assertEqual(len(list((self.output / 'work').glob('*restart-timeout.json'))), 1)

    def test_p0_relaunch_leaves_the_supervisor_to_its_own_checkpoint(self):
        """A candidate app back with its old supervisor must reach `local-supervisor-upgrade`, Update action included.

Only the P0 upgrade pairs relax the oracle; a bonus upgrade's same observation
still times out, and either way a new app process with the candidate bundle
installed is required.
"""
        old_supervisor = dict(version('0.30.0'), running_versions=['0.29.0'])
        for pass_id, refused in (('p0-installer-upgrade', False), ('p0-updater-upgrade', False),
                                 ('upgrade-v0.29.0', True)):
            with self.subTest(pass_id=pass_id):
                self.task['pass_id'] = pass_id
                ui = NativeUI(self.operations, clock=iter((0, 0, 61)).__next__, pause=lambda value: None)
                ui.bound.add('farhelm')
                call = ui_call(1, 'farhelm', 'restart', [[150, 80]])
                with mock.patch.object(self.operations, 'version',
                                       side_effect=[version('0.29.0'), old_supervisor, old_supervisor]):
                    ui.prepare(call)
                    if refused:
                        with self.assertRaisesRegex(RuntimeError, 'did not return'):
                            ui.settle_restart(call)
                    else:
                        self.assertIn('cua.getApp', ui.settle_restart(call)['params']['arguments']['code'])

    def test_candidate_supervisor_cannot_hide_an_unchanged_gui_process(self):
        """Restart requires a new app process, not only candidate payloads or a newly started supervisor."""
        ui = NativeUI(self.operations, clock=iter((0, 61)).__next__, pause=lambda value: self.fail('unbounded wait'))
        ui.bound.add('farhelm')
        call = ui_call(1, 'farhelm', 'restart', [[150, 80]])
        unchanged = dict(version('0.30.0'), desktop_pids=[101])
        with mock.patch.object(self.operations, 'version', side_effect=[version('0.29.0'), unchanged]):
            ui.prepare(call)
            with self.assertRaisesRegex(RuntimeError, 'did not return'):
                ui.settle_restart(call)


if __name__ == '__main__':
    unittest.main()
