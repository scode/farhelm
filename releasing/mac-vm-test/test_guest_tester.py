"""Exercise unattended execution failures without claiming simulated UI is product proof.

The model subprocess fixtures write known event streams; real process ownership
and archive selection remain under test. Native-image fixtures only establish
provenance linkage, never a Farhelm rendering or agent-conversation result.
"""

import base64
import copy
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

from brick_test import plan
from test_brick_test import FakeSource
from guest_tester import (TesterError, child_exited, execution_calls, group_live, native_events, request, retain_native_captures,
                         run, stop_owned_group, validate_result)


PNG = base64.b64decode('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+j9AAAAABJRU5ErkJggg==')


def task(gui=True):
    """Supply explicit fictional guest paths rather than reading the host configuration."""
    return {'format': 1, 'attempt': 'attempt', 'run_id': 'run', 'pass_id': 'pass',
            'check_id': 'check', 'gui': gui, 'timeout_seconds': 30,
            'settings': {'codex': '/fixture/codex', 'python': '/fixture/python',
                         'desktop_app': '/fixture/Codex.app', 'model': 'fixture-model', 'effort': 'low'},
            'context': {}, 'instructions': 'Fixture checkpoint.'}


def events(image=b'fixture-native-image', tool='js'):
    """Make the capture bytes observable independently from the retained evidence file."""
    return [{'type': 'item.completed', 'item': {'type': 'mcp_tool_call', 'server': 'cua_repl',
            'tool': tool, 'status': 'completed', 'result': {'content': [
                {'type': 'image', 'data': base64.b64encode(image).decode()}]}}}, {'type': 'turn.completed'}]


def fallback_prefix():
    """Reproduce the startup diagnostics from a turn that went on to use HTTPS."""
    return [{'type': 'thread.started'}, {'type': 'turn.started'},
            *({'type': 'error', 'message': f'Reconnecting... {n}/5 (workspace routing discovery timed out)'}
              for n in range(2, 6)),
            {'type': 'item.completed', 'item': {'id': 'item_0', 'type': 'error', 'severity': 'warning',
                'message': 'Falling back from WebSockets to HTTPS transport. workspace routing discovery timed out'}}]


def result(value, status='pass'):
    """Use task identity and a separate observation; a process exit alone cannot pass."""
    return {'identity': {key: value[key] for key in ('attempt', 'run_id', 'pass_id', 'check_id')},
            'status': status, 'detail': 'Observed the declared fixture action.',
            'evidence': ['native.jpg'], 'continuity': None}


def fixed_events(value):
    """Keep fictional fixed execution distinct from the native-image fixture above."""
    identity = {key: value[key] for key in ('attempt', 'run_id', 'pass_id', 'check_id')}
    return [{'type': 'fixed.operation.completed', 'identity': identity,
             'operation': 'verify_candidate', 'receipt': 'managed-001-verify-candidate.json'},
            {'type': 'fixed.execution.completed', 'identity': identity}]


class GuestTesterTests(unittest.TestCase):
    """Refuse stale, forged and blocked observations while retaining private diagnostics."""

    def setUp(self):
        """Own all fixture artifacts without changing the test process environment."""
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        # These executor fixtures must never inspect the actual user's
        # configuration. Provider parsing has its own isolated guest tests.
        settings = mock.patch('guest_inference.native_settings', return_value=(
            {'model_provider': 'brick', 'model_providers.brick.env_key': 'BRICK_INFERENCE_TOKEN'},
            {'BRICK_INFERENCE_TOKEN': 'fictional-capability'}))
        self.provider = settings.start()
        self.addCleanup(settings.stop)

    def test_reconnect_requires_the_whole_fallback_and_normal_native_evidence(self):
        """A transport warning can precede a valid pass. It cannot excuse a failed tool or a missing capture."""
        value = task()
        prefix = fallback_prefix()

        def turn_with_capture(data):
            """Give the native call a matching start so the recovered turn has no outstanding input."""
            finish, done = events(data, tool='brick_ui')
            finish['item']['id'] = 'item_1'
            start = dict(finish['item'], status='in_progress', result=None)
            return [{'type': 'item.started', 'item': start}, finish, done]

        turn = turn_with_capture(b'fixture-native-image')
        (self.root / 'native.jpg').write_bytes(b'fixture-native-image')
        self.assertEqual(validate_result(value, result(value), self.root, prefix + turn)['status'], 'pass')
        failed = dict(turn[1], item=dict(turn[1]['item'], status='failed'))
        unknown = [{'type': phase, 'item': {'id': 'extra', 'type': 'unknown'}}
                   for phase in ('item.started', 'item.completed')]
        for rows in (prefix[:-1] + turn, prefix[:2] + prefix[3:] + turn, prefix + turn[:-1],
                     prefix + unknown + turn,
                     prefix + [turn[0], failed, turn[-1]], prefix + [{'type': 'turn.failed'}] + turn,
                     prefix + turn[:2] + [turn[0], turn[-1]], prefix + turn + [prefix[2]],
                     prefix + [turn[-1]], prefix + turn_with_capture(b'unrelated')):
            with self.subTest(rows=rows), self.assertRaises(TesterError):
                validate_result(value, result(value), self.root, rows)

    def test_planned_stable_upgrade_names_cross_the_guest_envelope_boundary(self):
        """Public planner names must reach the tester without weakening path ownership.

P0 uses plain identifiers, but each bonus baseline embeds a dotted stable tag.
This composes the real planner and validator, so a hand-shaped task cannot hide
that cross-phase naming mismatch. Its fixed floor preserves the fictional
historical pass names when a later release raises the production boundary.
"""
        coverage = plan('v0.25.0', 'v0.24.0', FakeSource(['v0.23.0', 'v0.24.0']), floor='v0.23.0')
        for entry in coverage['passes']:
            value = dict(task(), pass_id=entry['id'])
            with self.subTest(pass_id=entry['id']):
                self.assertEqual(request(value)['pass_id'], entry['id'])

    def test_dotted_pass_names_cannot_escape_or_weaken_other_identifiers(self):
        """Only canonical stable upgrade tags need dots; other task names retain their grammar."""
        for name in ('../upgrade-v0.24.0', 'upgrade-v0.24.0/other', 'upgrade-v0.24.0..',
                     'upgrade-v00.24.0', 'upgrade-v0.24.0-rc.1', 'other.name',
                     'upgrade-v' + '1' * 101 + '.0.0'):
            with self.subTest(name=name), self.assertRaises(TesterError):
                request(dict(task(), pass_id=name))
        for key in ('attempt', 'run_id', 'check_id'):
            with self.subTest(key=key), self.assertRaises(TesterError):
                request(dict(task(), **{key: 'upgrade-v0.24.0'}))

    def test_native_capture_is_required_and_cannot_be_replaced(self):
        """Matching prose and a completed turn must not admit an unrelated image."""
        value = task()
        (self.root / 'native.jpg').write_bytes(b'fixture-native-image')
        self.assertEqual(validate_result(value, result(value), self.root, events())['status'], 'pass')
        (self.root / 'native.jpg').write_bytes(b'fabricated-other-image')
        with self.assertRaisesRegex(TesterError, 'actual native'):
            validate_result(value, result(value), self.root, events())
        with self.assertRaisesRegex(TesterError, 'no actual'):
            validate_result(value, result(value), self.root, [{'type': 'turn.completed'}])

    def test_fixed_provenance_is_complete_bound_and_never_native(self):
        """Fixed completion can prove only its exact command-only task, never GUI input or a model turn."""
        value = dict(task(False), check_id='artifact-verification', context={'managed_operations': True})
        rows = fixed_events(value)
        self.assertEqual(execution_calls(value, rows), [])
        with self.assertRaisesRegex(TesterError, 'turn did not complete'):
            native_events(rows)
        invalid = [rows[:-1], rows + events(), fixed_events(dict(value, attempt='other')),
                   [dict(rows[0], operation='install_candidate'), rows[1]]]
        for changed in invalid:
            with self.subTest(events=changed), self.assertRaises(TesterError):
                execution_calls(value, changed)
        for changed in (dict(value, gui=True), dict(value, check_id='app-start')):
            with self.subTest(task=changed), self.assertRaises(TesterError):
                execution_calls(changed, rows)

    def test_command_checkpoint_uses_an_owned_fixed_child_instead_of_codex(self):
        """The normal executor must retain fixed receipts while preserving its child ownership and export path."""
        value = dict(task(False), check_id='artifact-verification', context={'managed_operations': True})
        output = self.root / 'fixed'
        value['settings']['python'] = sys.executable
        final = {'status': 'pass', 'detail': 'Fixed verification fixture completed.'}
        record = {'completed': ['verify_candidate'], 'receipts': ['managed-001-verify-candidate.json'],
                  'observations': {}, 'continuity': None}
        script = ('import json;from pathlib import Path; '
                  'p=Path(' + repr(str(output)) + '); '
                  '(p/"final.txt").write_text(' + repr(json.dumps(final)) + '); '
                  '(p/"managed-operations.json").write_text(' + repr(json.dumps(record)) + '); '
                  '(p/"work/managed-001-verify-candidate.json").write_text("{\\"fixture\\":true}"); '
                  '[print(json.dumps(row),flush=True) for row in ' + repr(fixed_events(value)) + ']')
        captured = []

        def spawn(argv, **kwargs):
            """Emulate only the fixed child; a Codex argv here is the regression this fixture must catch."""
            captured.extend(argv)
            return subprocess.Popen([sys.executable, '-c', script], **kwargs)

        summary = run(value, output, spawner=spawn)
        self.assertEqual(captured[0], sys.executable)
        self.assertIn('--fixed', captured)
        self.provider.assert_not_called()
        self.assertNotIn(value['settings']['codex'], captured)
        self.assertEqual(summary['status'], 'pass')
        self.assertEqual(summary['native_calls'], 0)
        self.assertTrue((output / 'export/managed-001-verify-candidate.json').is_file())

    def test_failed_fixed_child_keeps_its_command_receipt_without_a_final_reply(self):
        """A command's stderr must survive even when no model or final JSON observation exists."""
        value = dict(task(False), check_id='artifact-verification', context={'managed_operations': True})
        output = self.root / 'fixed-failed'
        record = {'completed': [], 'receipts': ['managed-001-failed-command.json'],
                  'observations': {}, 'continuity': None}
        script = ('import json;from pathlib import Path; '
                  'p=Path(' + repr(str(output)) + '); '
                  '(p/"managed-operations.json").write_text(' + repr(json.dumps(record)) + '); '
                  '(p/"work/managed-001-failed-command.json").write_text("{\\"stderr\\":\\"fixture refusal\\"}"); '
                  'raise SystemExit(1)')

        def spawn(argv, **kwargs):
            """Fail the fixed process after its durable command receipt, without returning a final observation."""
            return subprocess.Popen([sys.executable, '-c', script], **kwargs)

        with self.assertRaisesRegex(TesterError, 'process failed'):
            run(value, output, spawner=spawn)
        self.assertIn('fixture refusal', (output / 'export/managed-001-failed-command.json').read_text())
        summary = json.loads((output / 'execution.json').read_text())
        self.assertEqual(summary['status'], 'automation-failure')
        self.assertEqual(summary['unverified_result']['status'], 'automation-failure')

    def test_managed_native_provenance_rejects_executable_ui_code(self):
        """A managed pass must use the structured bridge even if an unrestricted JS call returned a real image."""
        value = dict(task(), context={'managed_operations': True})
        (self.root / 'native.jpg').write_bytes(b'fixture-native-image')
        with self.assertRaisesRegex(TesterError, 'executable UI code'):
            validate_result(value, result(value), self.root, events())
        accepted = validate_result(value, result(value), self.root, events(tool='brick_ui'))
        self.assertEqual(accepted['status'], 'pass')

    def test_window_images_keep_occurrences_even_when_cropped_pixels_repeat(self):
        """A moved window can have identical cropped pixels; its separate timed acceptance states must survive export."""
        value = dict(task(), check_id='window-drag')
        capture_events = events(PNG, tool='brick_ui')
        capture_events.insert(1, copy.deepcopy(capture_events[0]))
        empty = dict(result(value), evidence=[])
        retained = retain_native_captures(value, empty, self.root, capture_events)
        self.assertEqual(len(retained['evidence']), 2)
        self.assertEqual((self.root / retained['evidence'][0]).read_bytes(), PNG)
        self.assertEqual((self.root / retained['evidence'][1]).read_bytes(), PNG)

    def test_window_verdict_survives_export(self):
        """A delivery claim can explain one missed toggle. It can't excuse a broken row or a moving control.

        Use the executor's export so an unchanged result.json beside a
        corrected in-memory verdict would fail the test too.
        """
        from test_window_geometry import trace
        from window_geometry import image_metadata

        task_value = dict(task(), pass_id='fresh', check_id='window-drag', context={'managed_operations': True})
        name = 'managed-window-frames.json'
        operations = dict(completed=['prior_receipts', 'window_frame'], receipts=[name], observations={}, continuity=None)

        def native(method, args, image=None, target='farhelm'):
            """Keep each gesture and each app capture a separate structured call."""
            event = events(image or PNG, tool='brick_ui')[0]
            event['item']['arguments'] = dict(target=target, method=method, args=args)
            if image is None:
                event['item']['result']['content'] = []
            return event

        cases = [((), 'pass', '', 'pass'), ((), 'could-not-run', '', 'could-not-run'),
                 ((4, 5), 'pass', '', 'fail'), ((4, 5), 'could-not-run', '', 'fail'),
                 ((4, 5, 6, 7), 'could-not-run', '', 'fail'), ((6,), 'could-not-run', 'control', 'fail')]
        cases.extend(((miss,), status, '', status) for miss in (4, 7) for status in ('could-not-run', 'fail'))
        cases.append(((4,), 'pass', '', 'fail'))
        for fault in ('partial', 'pid', 'hash', 'gesture', 'bounds', 'sequence', 'scale', 'late'):
            cases.append(((4, 5), 'could-not-run', fault, 'could-not-run'))
            cases.append(((), 'pass', fault, 'automation-failure'))
        for target in ('finder', 'farhelm'):
            cases.append(((4, 5), 'could-not-run', target, 'fail'))
            cases.append(((), 'pass', target, 'automation-failure'))
        for index, (misses, status, fault, expected) in enumerate(cases):
            with self.subTest(misses=misses, status=status, fault=fault):
                output = self.root / str(index)
                history = trace(misses)
                stream = []
                for number, row in enumerate(history, 1):
                    if number in (2, 3):
                        stream.append(native('drag', [[110, 20], [210, 70]]))
                    if 4 <= number <= 7 and not (fault == 'gesture' and number == 5):
                        stream.append(native('click', [[110, 20], {'clickCount': 2}]))
                    # Fictional JPEG headers match the frame dimensions.
                    # A drag can produce the very same bytes as S1.
                    frame = row['observation']['frame']
                    image = bytes.fromhex('ffd8ffc0000b08%04x%04x01011100ffd9' % (frame['height'], frame['width']))
                    stream.append(native('getScreenshot', [], image))
                    block = stream[-1]['item']['result']['content'][0]
                    row['observation'].update(image=image_metadata(block, number), image_scale={'x': 1, 'y': 1})
                    measure = events(PNG, tool='brick_action')[0]
                    measure['item'].update(arguments={'operation': 'window_frame'}, result={'content': []})
                    stream.append(measure)
                if fault == 'late':
                    # The fourth sample came after the fifth gesture.
                    stream[10], stream[11] = stream[11], stream[10]
                history.append(copy.deepcopy(history[-1]))
                if fault in ('finder', 'farhelm'):
                    stream.append(native('getScreenshot', [], PNG, target=fault))
                    extra = copy.deepcopy(history[-1])
                    extra['target'] = fault
                    extra['observation']['image'] = image_metadata(stream[-1]['item']['result']['content'][0], 11)
                    history.append(extra)
                if fault == 'partial':
                    del history[-2:]
                if fault == 'hash':
                    history[3]['observation']['image']['sha256'] = '0' * 64
                if fault == 'scale':
                    history[3]['observation']['image_scale'] = None
                if fault == 'sequence':
                    history[3], history[4] = history[4], history[3]
                if fault in ('control', 'pid', 'bounds'):
                    intermediate = copy.deepcopy(history[6])
                    key = {'control': 'x', 'pid': 'pid', 'bounds': 'height'}[fault]
                    intermediate['observation']['frame'][key] = 0 if fault == 'bounds' else 444
                    history.insert(7, intermediate)
                detail = 'Observed the window sequence.'
                if misses and status != 'pass':
                    stream.append(native('click', [12, {'clickCount': 2}], target='finder'))
                    detail = 'Finder navigated.' if status == 'fail' else 'Finder stayed put.'
                stream.append({'type': 'turn.completed'})
                final = dict(status=status, detail=detail)

                def spawn(argv, **kwargs):
                    """Supply the operation receipts independently of the model's native event stream."""
                    (output / 'final.txt').write_text(json.dumps(final))
                    (output / 'managed-operations.json').write_text(json.dumps(operations))
                    (output / 'work' / name).write_text(json.dumps(dict(format=1, observations=history)))
                    lines = '\n'.join(map(json.dumps, stream))
                    return subprocess.Popen([sys.executable, '-c', f'print({lines!r})'], **kwargs)

                if expected == 'automation-failure':
                    with self.assertRaisesRegex(TesterError, 'managed window measurement premise'):
                        run(task_value, output, spawner=spawn)
                    self.assertEqual(json.loads((output / 'execution.json').read_text())['status'], expected)
                    continue
                summary = run(task_value, output, spawner=spawn)
                export = output / 'export'
                accepted = json.loads((export / 'result.json').read_text())
                self.assertEqual(summary['status'], expected)
                self.assertEqual(accepted, summary['result'])
                self.assertEqual(accepted['status'], expected)
                self.assertEqual(json.loads((export / 'final.txt').read_text()), final)
                self.assertEqual(len(list(export.glob('native-capture-*'))), 10)
                self.assertEqual(json.loads((export / name).read_text())['observations'], history)
                if status != expected:
                    reason = 'control interaction' if fault == 'control' else 'did not enlarge'
                    self.assertIn('no effect' if len(misses) == 1 and not fault else reason, accepted['detail'])

    def test_managed_final_reply_gets_machine_receipts_without_model_files(self):
        """The UI model returns only an observation; trusted execution owns JSON and capture persistence."""
        value = dict(task(), pass_id='p0-fresh', check_id='native-preflight', context={'managed_operations': True})
        output = self.root / 'managed'
        final = {'status': 'pass', 'detail': 'Observed the controlled native fixture.'}
        operations = {'completed': ['prerequisites'], 'receipts': ['commands.json'],
                      'observations': {}, 'continuity': None}
        script = ('import json;from pathlib import Path; '
                  'p=Path(' + repr(str(output)) + '); '
                  '(p/"final.txt").write_text(' + repr(json.dumps(final)) + '); '
                  '(p/"managed-operations.json").write_text(' + repr(json.dumps(operations)) + '); '
                  '(p/"work/commands.json").write_text("{\\"fixture\\":true}"); '
                  '[print(json.dumps(row),flush=True) for row in ' + repr(events(PNG, tool='brick_ui')) + ']')
        captured = []
        def spawn(argv, **kwargs):
            """Model the separate trusted operation record and native provider event stream in one owned child."""
            self.assertEqual(kwargs['env']['BRICK_INFERENCE_TOKEN'], 'fictional-capability')
            captured.extend(argv)
            return subprocess.Popen([sys.executable, '-c', script], **kwargs)
        summary = run(value, output, spawner=spawn)
        self.assertEqual(summary['status'], 'pass')
        self.assertIn('--ignore-user-config', captured)
        self.assertIn('model_provider="brick"', captured)
        self.assertIn('model_providers.brick.env_key="BRICK_INFERENCE_TOKEN"', captured)
        self.assertNotIn('fictional-capability', ' '.join(captured))
        for path in (output / 'export').rglob('*'):
            if path.is_file():
                self.assertNotIn(b'fictional-capability', path.read_bytes())
        self.assertIn('danger-full-access', captured)
        self.assertIn('features.shell_tool=false', captured)
        self.assertNotIn('--yolo', captured)
        self.assertEqual(summary['result']['evidence'], ['commands.json', 'native-capture-001.png'])
        export = output / 'export'
        self.assertEqual(json.loads((export / 'final.txt').read_text()), final)
        self.assertTrue((export / 'commands.json').is_file())
        self.assertEqual((export / 'native-capture-001.png').read_bytes(), PNG)

    def test_managed_failure_keeps_command_and_capture_despite_model_pass(self):
        """A mistaken model pass cannot clear a latched failure or discard the command that caused it."""
        value = dict(task(), check_id='native-preflight', context={'managed_operations': True})
        output = self.root / 'managed-failure'
        final = {'status': 'pass', 'detail': 'Unverified model claim.'}
        operations = {'completed': [], 'receipts': ['failed-command.json'], 'observations': {}, 'continuity': None}
        script = ('import json;from pathlib import Path; '
                  'p=Path(' + repr(str(output)) + '); '
                  '(p/"final.txt").write_text(' + repr(json.dumps(final)) + '); '
                  '(p/"managed-failure.json").write_text(' + repr(json.dumps({'error': 'fixture command failed'})) + '); '
                  '(p/"managed-operations.json").write_text(' + repr(json.dumps(operations)) + '); '
                  '(p/"work/failed-command.json").write_text("{\\"returncode\\":1}"); '
                  '[print(json.dumps(row),flush=True) for row in ' + repr(events(PNG, tool='brick_ui')) + ']')
        def spawn(argv, **kwargs):
            """Emit a completed model turn while independently retaining the failed operation boundary."""
            return subprocess.Popen([sys.executable, '-c', script], **kwargs)
        with self.assertRaisesRegex(TesterError, 'fixture command failed'):
            run(value, output, spawner=spawn)
        export = output / 'export'
        execution = json.loads((export / 'execution.json').read_text())
        self.assertEqual(execution['status'], 'automation-failure')
        self.assertEqual(json.loads((export / 'final.txt').read_text()), final)
        self.assertTrue((export / 'failed-command.json').is_file())
        self.assertTrue((export / 'native-capture-001.png').is_file())

    def test_managed_tool_failure_preserves_an_unverified_product_failure(self):
        """A disappearing app can cause a tool error; that must not erase the tester's earlier product-failure claim."""
        value = dict(task(), check_id='app-start', context={'managed_operations': True})
        output = self.root / 'managed-product-failure'
        final = {'status': 'fail', 'detail': 'Observed the controlled app disappear during its action.'}
        operations = {'completed': [], 'receipts': [], 'observations': {}, 'continuity': None}
        script = ('import json;from pathlib import Path; '
                  'p=Path(' + repr(str(output)) + '); '
                  '(p/"final.txt").write_text(' + repr(json.dumps(final)) + '); '
                  '(p/"managed-failure.json").write_text(' + repr(json.dumps({'error': 'later native read failed'})) + '); '
                  '(p/"managed-operations.json").write_text(' + repr(json.dumps(operations)) + '); '
                  '[print(json.dumps(row),flush=True) for row in ' + repr(events(PNG, tool='brick_ui')) + ']')
        def spawn(argv, **kwargs):
            """Keep the independent failure latch and model claim in one owned disposable process."""
            return subprocess.Popen([sys.executable, '-c', script], **kwargs)
        with self.assertRaisesRegex(TesterError, 'later native read'):
            run(value, output, spawner=spawn)
        summary = json.loads((output / 'execution.json').read_text())
        self.assertEqual(summary['status'], 'automation-failure')
        self.assertEqual(summary['unverified_result']['status'], 'fail')
        self.assertIn(final['detail'], summary['unverified_result']['detail'])
        self.assertEqual(json.loads((output / 'export/final.txt').read_text()), final)

    def test_managed_permission_refusal_is_retained_on_nonzero_exit(self):
        """An executor failure must still tell the host scheduler that the guest hit a permission block."""
        value = dict(task(), check_id='old-sessions', context={'managed_operations': True})
        output = self.root / 'managed-permission-refusal'
        final = {'status': 'permission-block', 'detail': 'The fixture denied screen recording.'}

        def spawn(_argv, **kwargs):
            """Emit a bounded reply before the owned provider child exits unsuccessfully."""
            script = 'import sys; from pathlib import Path; Path(sys.argv[1]).write_text(sys.argv[2]); sys.exit(7)'
            return subprocess.Popen([sys.executable, '-c', script, str(output / 'final.txt'), json.dumps(final)], **kwargs)

        with self.assertRaisesRegex(TesterError, 'tester process failed'):
            run(value, output, spawner=spawn)

        summary = json.loads((output / 'export/execution.json').read_text())
        self.assertEqual((summary['status'], summary['exit_code']), ('automation-failure', 7))
        self.assertEqual(summary['unverified_result']['status'], 'permission-block')
        self.assertEqual(summary['unverified_result']['detail'], final['detail'])

    def test_failed_tool_and_failed_turn_cannot_be_hidden_by_result(self):
        """Vendor refusal and model errors are execution failures even with a pass file."""
        for stream in ([{'type': 'turn.failed'}], [{'type': 'error'}], events()[:-1]):
            with self.subTest(stream=stream), self.assertRaises(TesterError):
                native_events(stream)
        stream = events()
        stream[0]['item']['result']['isError'] = True
        with self.assertRaisesRegex(TesterError, 'refused'):
            native_events(stream)

    def test_identity_auth_names_and_symlinks_are_rejected(self):
        """Evidence belongs to this attempt and cannot export an authentication store."""
        value = task()
        (self.root / 'native.jpg').write_bytes(b'fixture-native-image')
        stale = result(value)
        stale['identity']['attempt'] = 'old-attempt'
        with self.assertRaisesRegex(TesterError, 'identity'):
            validate_result(value, stale, self.root, events())
        forbidden = result(value)
        forbidden['evidence'] = ['auth.json']
        with self.assertRaisesRegex(TesterError, 'authentication'):
            validate_result(value, forbidden, self.root, events())
        (self.root / 'native.jpg').unlink()
        (self.root / 'native.jpg').symlink_to(self.root / 'elsewhere')
        with self.assertRaisesRegex(TesterError, 'escapes'):
            validate_result(value, result(value), self.root, events())
        value['format'] = True
        with self.assertRaises(TesterError):
            request(value)

    def test_native_capture_persistence_needs_no_model_image_file(self):
        """The executor must preserve exact tool bytes when the model supplies no encoding script or image reference."""
        value = task()
        observed = result(value)
        observed['evidence'] = []
        script = ('import json;from pathlib import Path; '
                  'p=Path(' + repr(str(self.root / 'attempt/work/result.json')) + '); '
                  'p.write_text(' + repr(json.dumps(observed)) + '); '
                  '[print(json.dumps(row),flush=True) for row in ' + repr(events(PNG)) + ']')
        def spawn(argv, **kwargs):
            """Use a real owned child whose only image output is the controlled native event stream."""
            return subprocess.Popen([sys.executable, '-c', script], **kwargs)
        summary = run(value, self.root / 'attempt', spawner=spawn)
        export = self.root / 'attempt/export'
        self.assertEqual(summary['status'], 'pass')
        self.assertEqual(summary['result']['evidence'], ['native-capture-001.png'])
        self.assertEqual((export / 'native-capture-001.png').read_bytes(), PNG)
        self.assertEqual(json.loads((export / 'model-result.json').read_text()), observed)
        self.assertEqual(json.loads((export / 'result.json').read_text()), summary['result'])
        self.assertEqual((export / 'native-capture-001.png').stat().st_mode & 0o777, 0o600)
        self.assertEqual((self.root / 'attempt/work/native-capture-001.png').stat().st_mode & 0o777, 0o600)

    def test_selected_nested_receipt_is_exported_without_its_neighbors(self):
        """A signed-input receipt may keep its relative path without exporting the scratch tree.

The old-fixture tester naturally places verification beside downloaded inputs.
This exercises the owned child and real export path, including private parent
permissions, rather than merely weakening the observation validator.
"""
        value = task()
        observed = result(value)
        observed['evidence'] = ['old-signed-inputs/verification.json']
        work = self.root / 'attempt/work'
        script = ('import json;from pathlib import Path; '
                  'w=Path(' + repr(str(work)) + '); '
                  '(w/"old-signed-inputs").mkdir(); '
                  '(w/"old-signed-inputs/verification.json").write_text("verified public installer"); '
                  '(w/"old-signed-inputs/auth.json").write_text("fictional unselected fixture"); '
                  '(w/"old-signed-inputs/scratch.txt").write_text("unselected scratch"); '
                  '(w/"result.json").write_text(' + repr(json.dumps(observed)) + '); '
                  '[print(json.dumps(row),flush=True) for row in ' + repr(events(PNG)) + ']')
        def spawn(argv, **kwargs):
            """Produce the exact nested reference that the previous real old-fixture attempt rejected."""
            return subprocess.Popen([sys.executable, '-c', script], **kwargs)
        summary = run(value, self.root / 'attempt', spawner=spawn)
        self.assertEqual(summary['status'], 'pass')
        self.assertTrue((work / 'old-signed-inputs/auth.json').is_file())
        self.assertTrue((work / 'old-signed-inputs/scratch.txt').is_file())
        exported = self.root / 'attempt/export/old-signed-inputs'
        self.assertEqual({path.name for path in exported.iterdir()}, {'verification.json'})
        self.assertEqual((exported / 'verification.json').read_text(), 'verified public installer')
        self.assertEqual(exported.stat().st_mode & 0o777, 0o700)
        self.assertEqual((exported / 'verification.json').stat().st_mode & 0o777, 0o600)
        self.assertIn('old-signed-inputs/verification.json', summary['result']['evidence'])
        self.assertEqual((self.root / 'attempt/export/native-capture-001.png').read_bytes(), PNG)

    def test_nested_paths_still_refuse_traversal_credentials_and_executor_records(self):
        """Directory support cannot admit an absolute path, unsafe component or renamed executor record."""
        value = task(False)
        cases = {'../receipt.txt': 'attempt only', 'inputs/../receipt.txt': 'attempt only',
                 './receipt.txt': 'attempt only', 'inputs//receipt.txt': 'attempt only',
                 '/receipt.txt': 'attempt only', 'inputs\\receipt.txt': 'attempt only',
                 'inputs/auth.json': 'authentication', 'credentials/receipt.txt': 'authentication',
                 'inputs/task.json': 'executor records', 'inputs/events.jsonl': 'executor records',
                 'inputs/stderr.txt': 'executor records',
                 'task.json/receipt.txt': 'executor records', 'Task.json/receipt.txt': 'executor records'}
        for reference, reason in cases.items():
            with self.subTest(reference=reference):
                observed = result(value)
                observed['evidence'] = [reference]
                with self.assertRaisesRegex(TesterError, reason):
                    validate_result(value, observed, self.root, events())

    def test_nested_receipt_cannot_cross_even_an_internal_symlink_directory(self):
        """Every referenced directory must be owned directly, even when its symlink resolves inside the attempt."""
        actual = self.root / 'actual'
        actual.mkdir()
        (actual / 'receipt.txt').write_text('owned receipt')
        link = self.root / 'redirected'
        link.symlink_to(actual, target_is_directory=True)
        self.assertTrue(link.is_symlink())
        self.assertEqual((link / 'receipt.txt').read_text(), 'owned receipt')
        observed = result(task(False))
        observed['evidence'] = ['redirected/receipt.txt']
        with self.assertRaisesRegex(TesterError, 'escapes'):
            validate_result(task(False), observed, self.root, events())

    def test_case_only_reference_aliases_are_rejected_before_export(self):
        """Two spellings of one Mac file cannot collide during exclusive evidence copying.

Both paths exist on either case-sensitive or case-insensitive test volumes.
The refusal spans evidence and continuity; an identical repeated spelling is
still safe because selected export names are deduplicated exactly.
"""
        for name in ('Receipt.txt', 'receipt.txt'):
            (self.root / name).write_text('controlled command receipt')
            self.assertTrue((self.root / name).is_file())
        value = task(False)
        for continuity in (False, True):
            with self.subTest(continuity=continuity):
                observed = result(value)
                observed['evidence'] = ['Receipt.txt', 'receipt.txt']
                if continuity:
                    observed['evidence'] = ['Receipt.txt']
                    observed['continuity'] = {'before': 'Receipt.txt', 'after': 'receipt.txt'}
                with self.assertRaisesRegex(TesterError, 'case aliases'):
                    validate_result(value, observed, self.root, events())
        observed = result(value)
        observed['evidence'] = ['Receipt.txt', 'Receipt.txt']
        self.assertEqual(validate_result(value, observed, self.root, events())['status'], 'pass')

    def test_nested_native_capture_name_remains_executor_owned(self):
        """A subdirectory cannot hide a model-created file under a reserved automatic-capture basename."""
        nested = self.root / 'images'
        nested.mkdir()
        (nested / 'native-capture-001.png').write_bytes(PNG)
        observed = result(task())
        observed['evidence'] = ['images/native-capture-001.png']
        with self.assertRaisesRegex(TesterError, 'belong to the executor'):
            retain_native_captures(task(), observed, self.root, events(PNG))
        self.assertFalse((self.root / 'native-capture-001.png').exists())
        (nested / 'Native-Capture-002.png').write_bytes(PNG)
        observed['evidence'] = ['images/Native-Capture-002.png']
        with self.assertRaisesRegex(TesterError, 'belong to the executor'):
            retain_native_captures(task(), observed, self.root, events(PNG))
        self.assertFalse((self.root / 'native-capture-001.png').exists())

    def test_latest_distinct_captures_obey_the_reference_bound(self):
        """Long native interaction cannot turn diagnostics into an unbounded image archive."""
        value = task()
        observed = result(value, 'could-not-run')
        observed['evidence'] = []
        rows = []
        for index in range(12):
            rows.extend(events(f'synthetic-image-{index}'.encode())[:-1])
        rows.extend(events(b'synthetic-image-0')[:-1])
        enriched = retain_native_captures(value, observed, self.root, rows)
        self.assertEqual(len(enriched['evidence']), 10)
        self.assertEqual([(self.root / ref).read_bytes() for ref in enriched['evidence']],
                         [f'synthetic-image-{index}'.encode() for index in range(3, 12)] + [b'synthetic-image-0'])
        self.assertEqual(observed['evidence'], [])

    def test_capture_collision_does_not_overwrite_an_existing_path(self):
        """A stale or redirected executor filename must stop rather than replace someone else's bytes."""
        (self.root / 'commands.txt').write_text('controlled command receipt')
        observed = result(task())
        observed['evidence'] = ['commands.txt']
        foreign = self.root / 'foreign.txt'
        foreign.write_bytes(b'preserve')
        (self.root / 'native-capture-001.png').symlink_to(foreign)
        with self.assertRaises(FileExistsError):
            retain_native_captures(task(), observed, self.root, events(PNG))
        self.assertEqual(foreign.read_bytes(), b'preserve')

    def test_capture_bytes_share_the_command_evidence_budget(self):
        """Image retention must not evade the aggregate bound already reserved for command receipts."""
        (self.root / 'commands.txt').write_bytes(b'x' * (16 * 1024 * 1024))
        observed = result(task())
        observed['evidence'] = ['commands.txt']
        enriched = retain_native_captures(task(), observed, self.root, events(PNG))
        self.assertEqual(enriched['evidence'], ['commands.txt'])
        self.assertFalse((self.root / 'native-capture-001.png').exists())

    def test_capture_budget_keeps_recent_images_that_fit(self):
        """When two screenshots each fit but cannot fit together, the later acceptance state takes priority."""
        (self.root / 'commands.txt').write_bytes(b'x' * (16 * 1024 * 1024 - 64))
        observed = result(task(), 'fail')
        observed['evidence'] = ['commands.txt']
        older, newer = b'older-state' * 4, b'latest-state' * 4
        self.assertLessEqual(len(older), 64)
        self.assertLessEqual(len(newer), 64)
        self.assertGreater(len(older) + len(newer), 64)
        rows = events(older)[:-1] + events(newer)[:-1]
        enriched = retain_native_captures(task(), observed, self.root, rows)
        self.assertEqual(enriched['evidence'], ['commands.txt', 'native-capture-001.bin'])
        self.assertEqual((self.root / 'native-capture-001.bin').read_bytes(), newer)

    def test_explicit_tester_fault_remains_automation_failure(self):
        """An evidence-script fault after useful UI output cannot condemn the product as failed."""
        value = task()
        with self.assertRaises(TesterError):
            run(value, self.root / 'attempt', spawner=self.spawn_writer(value, 'automation-failure'))
        summary = json.loads((self.root / 'attempt/export/execution.json').read_text())
        self.assertEqual(summary['status'], 'automation-failure')
        self.assertEqual(summary['unverified_result']['status'], 'automation-failure')
        self.assertEqual(summary['exit_code'], 0)
        self.assertIsNone(summary['cleanup_error'])

    def test_truncated_events_keep_failure_claim_receipt_and_complete_capture(self):
        """An interrupted final write must not erase earlier diagnostic proof or turn a failed child into a pass."""
        value = task()
        observed = result(value, 'fail')
        observed['evidence'] = ['commands.txt']
        script = ('import json,sys;from pathlib import Path; '
                  'root=Path(' + repr(str(self.root / 'attempt/work')) + '); '
                  '(root/"commands.txt").write_text("controlled failure receipt"); '
                  '(root/"result.json").write_text(' + repr(json.dumps(observed)) + '); '
                  '[print(json.dumps(row),flush=True) for row in ' + repr(events(PNG)[:-1]) + ']; '
                  'sys.stdout.write("{\\\"type\\\":");sys.stdout.flush();sys.exit(1)')
        def spawn(argv, **kwargs):
            """Leave a genuinely truncated child log after a complete native row and safe observation."""
            return subprocess.Popen([sys.executable, '-c', script], **kwargs)
        with self.assertRaisesRegex(TesterError, 'process failed'):
            run(value, self.root / 'attempt', spawner=spawn)
        export = self.root / 'attempt/export'
        summary = json.loads((export / 'execution.json').read_text())
        self.assertEqual(summary['status'], 'automation-failure')
        self.assertEqual(summary['unverified_result']['status'], 'fail')
        self.assertEqual((export / 'commands.txt').read_text(), 'controlled failure receipt')
        self.assertEqual((export / 'native-capture-001.png').read_bytes(), PNG)
        self.assertEqual(json.loads((export / 'model-result.json').read_text()), observed)

    def test_capture_failure_keeps_safe_raw_failure_receipt(self):
        """Image retention failure cannot erase the product claim or replace a foreign executor path."""
        value = task()
        observed = result(value, 'fail')
        observed['evidence'] = ['commands.txt']
        script = ('import json,sys;from pathlib import Path; '
                  'root=Path(' + repr(str(self.root / 'attempt/work')) + '); '
                  '(root/"commands.txt").write_text("controlled failure receipt"); '
                  '(root/"native-capture-001.png").write_text("preserve"); '
                  '(root/"result.json").write_text(' + repr(json.dumps(observed)) + '); '
                  '[print(json.dumps(row),flush=True) for row in ' + repr(events(PNG)) + '];sys.exit(1)')
        def spawn(argv, **kwargs):
            """Make exclusive capture creation fail after establishing a safe independent command receipt."""
            return subprocess.Popen([sys.executable, '-c', script], **kwargs)
        with self.assertRaises(TesterError):
            run(value, self.root / 'attempt', spawner=spawn)
        export = self.root / 'attempt/export'
        summary = json.loads((export / 'execution.json').read_text())
        self.assertEqual(summary['unverified_result'], observed)
        self.assertEqual((export / 'commands.txt').read_text(), 'controlled failure receipt')
        self.assertFalse((export / 'native-capture-001.png').exists())
        self.assertEqual((self.root / 'attempt/work/native-capture-001.png').read_text(), 'preserve')

    def test_partial_utf8_tail_keeps_safe_failure_observation(self):
        """Killing a writer mid-character must not discard complete earlier native rows or command receipts."""
        value = task()
        observed = result(value, 'fail')
        observed['evidence'] = ['commands.txt']
        script = ('import json,sys;from pathlib import Path; '
                  'root=Path(' + repr(str(self.root / 'attempt/work')) + '); '
                  '(root/"commands.txt").write_text("controlled failure receipt"); '
                  '(root/"result.json").write_text(' + repr(json.dumps(observed)) + '); '
                  '[print(json.dumps(row),flush=True) for row in ' + repr(events(PNG)[:-1]) + ']; '
                  'sys.stdout.buffer.write(b\'{"text":"\\xc3\');sys.stdout.buffer.flush();sys.exit(1)')
        def spawn(argv, **kwargs):
            """Write an actual invalid UTF-8 suffix through the real child's byte stream."""
            return subprocess.Popen([sys.executable, '-c', script], **kwargs)
        with self.assertRaises(TesterError):
            run(value, self.root / 'attempt', spawner=spawn)
        export = self.root / 'attempt/export'
        summary = json.loads((export / 'execution.json').read_text())
        self.assertEqual(summary['unverified_result']['status'], 'fail')
        self.assertEqual((export / 'commands.txt').read_text(), 'controlled failure receipt')
        self.assertEqual((export / 'native-capture-001.png').read_bytes(), PNG)

    def test_raw_failure_cannot_export_model_images_under_executor_names(self):
        """Diagnostic salvage must preserve the claim without making model-made captures look executor-owned."""
        value = task()
        observed = result(value, 'fail')
        observed['evidence'] = ['commands.txt', 'native-capture-001.png', 'images/native-capture-002.png']
        script = ('import json,sys;from pathlib import Path; '
                  'root=Path(' + repr(str(self.root / 'attempt/work')) + '); '
                  '(root/"commands.txt").write_text("controlled failure receipt"); '
                  '(root/"native-capture-001.png").write_text("model-made image"); '
                  '(root/"images").mkdir(); '
                  '(root/"images/native-capture-002.png").write_text("nested model-made image"); '
                  '(root/"result.json").write_text(' + repr(json.dumps(observed)) + ');sys.exit(1)')
        def spawn(argv, **kwargs):
            """Have a real failed child explicitly claim an executor-reserved image filename."""
            return subprocess.Popen([sys.executable, '-c', script], **kwargs)
        with self.assertRaises(TesterError):
            run(value, self.root / 'attempt', spawner=spawn)
        export = self.root / 'attempt/export'
        summary = json.loads((export / 'execution.json').read_text())
        self.assertEqual(summary['unverified_result']['status'], 'fail')
        self.assertEqual(summary['unverified_result']['evidence'], ['commands.txt'])
        self.assertFalse((export / 'native-capture-001.png').exists())
        self.assertFalse((export / 'images').exists())
        self.assertEqual(json.loads((export / 'model-result.json').read_text()), observed)

    def spawn_writer(self, value, status='pass', extra=''):
        """Launch a real isolated child that produces a controlled model outcome.

Ignoring model argv is intentional: this fixture tests executor ownership and
result import, with no credentials, model service or UI permissions involved.
"""
        script = ('import json;from pathlib import Path;'
                  'root=Path(' + repr(str(self.root / 'attempt/work')) + ');'
                  '(root/"native.jpg").write_bytes(b"fixture-native-image");'
                  '(root/"result.json").write_text(' + repr(json.dumps(result(value, status))) + ');'
                  '(root/"auth.json").write_text("unreferenced-private-fixture");'
                  '(root/"scratch").mkdir();'
                  '[print(json.dumps(row),flush=True) for row in ' + repr(events()) + '];' + extra)
        def spawn(argv, **kwargs):
            """Preserve the executor's real stdio, descriptor and process-group contract."""
            self.assertTrue(kwargs['close_fds'])
            self.assertTrue(kwargs['start_new_session'])
            return subprocess.Popen([sys.executable, '-c', script], **kwargs)
        return spawn

    def test_permission_result_stops_and_exports_only_validated_artifacts(self):
        """A successful child exit cannot convert a permission block into a pass."""
        value = task()
        summary = run(value, self.root / 'attempt', spawner=self.spawn_writer(value, 'permission-block'))
        self.assertEqual(summary['exit_code'], 0)
        self.assertEqual(summary['status'], 'permission-block')
        exported = self.root / 'attempt/export'
        self.assertTrue((exported / 'native.jpg').is_file())
        self.assertFalse((exported / 'auth.json').exists())
        self.assertFalse((exported / 'scratch').exists())
        self.assertTrue(all(p.stat().st_mode & 0o077 == 0 for p in exported.iterdir()))
        with self.assertRaises(FileExistsError):
            run(value, self.root / 'attempt', spawner=self.spawn_writer(value))

    def test_deadline_failure_retains_summary_and_reaps_child(self):
        """A silent live child is terminated, rather than mistaken for absent evidence."""
        process = []
        def spawn(argv, **kwargs):
            """Retain the actual child handle so teardown can be checked independently."""
            child = subprocess.Popen([sys.executable, '-c', 'import time;time.sleep(60)'], **kwargs)
            process.append(child)
            return child
        ticks = iter([0, 31])
        with self.assertRaisesRegex(TesterError, 'deadline'):
            run(task(), self.root / 'attempt', spawner=spawn, clock=lambda: next(ticks))
        self.assertIsNotNone(process[0].returncode)
        summary = json.loads((self.root / 'attempt/export/execution.json').read_text())
        self.assertEqual(summary['status'], 'automation-failure')
        self.assertFalse((self.root / 'attempt/export/native.jpg').exists())

    def test_completed_leader_retains_identity_until_group_cleanup(self):
        """WNOWAIT must keep the exited leader owned until cleanup sends its signals."""
        child = subprocess.Popen([sys.executable, '-c', 'pass'], start_new_session=True)
        self.addCleanup(lambda: child.wait(timeout=5))
        os.waitid(os.P_PID, child.pid, os.WEXITED | os.WNOWAIT)
        self.assertTrue(child_exited(child))
        self.assertIsNone(child.returncode)
        stop_owned_group(child)
        self.assertEqual(child.returncode, 0)

    def test_surviving_mcp_child_is_terminated_after_leader_exits(self):
        """An exited leader must not conceal a live MCP descendant that ignores TERM."""
        receipt = self.root / 'peer.json'
        peer = ('import signal,time;signal.signal(signal.SIGTERM,signal.SIG_IGN);'
                'print("peer-ready",flush=True);time.sleep(60)')
        script = ('import json,subprocess,sys;from pathlib import Path;'
                  'peer=subprocess.Popen([sys.executable,"-c",' + repr(peer) + '],stdout=subprocess.PIPE);'
                  'assert peer.stdout.readline()==b"peer-ready\\n";'
                  'Path(' + repr(str(receipt)) + ').write_text(json.dumps({"pid":peer.pid,"ready":True}))')
        leader = subprocess.Popen([sys.executable, '-c', script], start_new_session=True)
        self.addCleanup(lambda: stop_owned_group(leader) if leader.returncode is None else None)
        os.waitid(os.P_PID, leader.pid, os.WEXITED | os.WNOWAIT)
        self.assertTrue(json.loads(receipt.read_text())['ready'])
        self.assertTrue(group_live(leader.pid))
        stop_owned_group(leader)
        peer_pid = json.loads(receipt.read_text())['pid']
        observed = subprocess.run(['/bin/ps', '-o', 'stat=', '-p', str(peer_pid)], capture_output=True, timeout=5)
        self.assertEqual(observed.stderr, b'')
        state = observed.stdout.strip()
        # ps uses exit 1 for an absent PID. Other failures or diagnostics are
        # unavailable evidence, not proof that the owned descendant is gone.
        self.assertEqual(observed.returncode, 0 if state else 1)
        self.assertTrue(not state or state.startswith(b'Z'))

    def test_cancel_marker_acknowledges_only_after_child_cleanup(self):
        """Coordinator cancellation remains failed evidence, with an observed stopped executor."""
        (self.root / 'cancel.json').write_text(json.dumps({'attempt': 'attempt'}))
        owned = []
        def spawn(argv, **kwargs):
            """Retain the real handle to verify the acknowledgement's lifetime claim."""
            child = subprocess.Popen([sys.executable, '-c', 'import time;time.sleep(60)'], **kwargs)
            owned.append(child)
            self.assertFalse(child_exited(child))
            return child
        with self.assertRaisesRegex(TesterError, 'cancelled'):
            run(task(), self.root / 'attempt', spawner=spawn)
        self.assertIsNotNone(owned[0].returncode)
        self.assertEqual(json.loads((self.root / 'executor-state.json').read_text())['phase'], 'stopped')

    def test_cleanup_error_cannot_publish_stopped_after_leader_reaped(self):
        """A cleanup exception retains its fence even when the leader already returned zero."""
        def failed_cleanup(process):
            """Model the exact late-failure boundary: reaped leader, unverified descendants."""
            process.wait(timeout=5)
            raise TesterError('unobserved group cleanup')
        value = task()
        with mock.patch('guest_tester.stop_owned_group', side_effect=failed_cleanup), self.assertRaises(TesterError):
            run(value, self.root / 'attempt', spawner=self.spawn_writer(value))
        summary = json.loads((self.root / 'attempt/export/execution.json').read_text())
        self.assertIsNotNone(summary['cleanup_error'])
        self.assertEqual(json.loads((self.root / 'executor-state.json').read_text())['phase'], 'cleanup-failed')
        self.assertTrue((self.root / 'attempt/export/native.jpg').is_file())
        self.assertEqual(summary['status'], 'automation-failure')


if __name__ == '__main__':
    unittest.main()
