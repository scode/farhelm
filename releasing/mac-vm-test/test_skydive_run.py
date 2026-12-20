"""Exercise the formal runner's boundaries without a GUI, VM or credentials."""

import hashlib
import unittest
from unittest.mock import patch

from brick_test import Run, plan
from control import Refused
from test_brick_test import FakeSource
import test_guest_workflow as setup
import test_brick_test as fixtures
from trial_guest import FRESH, INSTALLER


class OperatorRun(unittest.TestCase):
    """Use the same fictional consent and owned-pair substrate as the native tests."""

    def setUp(self):
        """Separate setup records let a test revoke live feedback after the first assignment."""
        self.f = f = fixtures.WorkflowTests()
        self.addCleanup(f.doCleanups)
        f.setUp()
        self.setup = s = setup.SetupTests()
        self.addCleanup(s.doCleanups)
        s.setUp()
        s.receipt['bases'] = {role: f.profile.values[role + '_base'] for role in ('mac', 'linux')}
        s.write('fixture.json', s.receipt)
        s.write('consent.json', dict(s.authorization, feedback_send_approved=True))
        f.profile.values.update(format=2, guest_tester=s.config)
        self.release = plan('v0.25.0-rc.1', 'v0.24.0', FakeSource(), floor='v0.23.0')
        self.release['sha256sums_sha256'] = 'a' * 64
        self.flow = Run(f.evidence / 'formal', f.profile, factory=f.model.factory, connector=f.model.connect,
                        disk_usage=f.run.disk_usage)
        self.flow.create(self.release, runner='skydive')

    def test_restored_desktop_is_closed_only_in_the_owned_gui_guest(self):
        """A restored sign-in window can obscure Terminal before the first handoff.

        Match only the desktop executable. Helpers and lookalikes must
        survive, as must every process on the peer.
        """
        model = self.f.model
        runner = model.runner

        def restored(argv, **kwargs):
            """Expose a restored app alongside a helper and a same-name process elsewhere."""
            result = runner(argv, **kwargs)
            if argv[3:4] == ['/bin/ps']:
                result.stdout = (b'  27 /Applications/ChatGPT.app/Contents/MacOS/ChatGPT\n'
                                 b'  28 /Applications/ChatGPT.app/Contents/MacOS/ChatGPT Helper\n'
                                 b'  29 /other/ChatGPT\n')
            return result

        with self.flow.locked(), patch.object(model, 'runner', restored):
            self.flow.prepare(FRESH, [])
            guest = self.flow.selected(FRESH)['guests']['mac']['name']
            signals = [call for call in model.calls if '/bin/kill' in call]
            self.assertEqual(signals, [['tart', 'exec', guest, '/bin/kill', '-TERM', '27']])

    def test_pending_work_excludes_another_operator_manual_evidence_and_discard(self):
        """Even emergency cleanup must wait for the operator to relinquish the visible desktop."""
        run = self.flow
        with run.locked():
            self.assertTrue(run.skydive)
            self.assertEqual(run.data['format'], 2)
            run.prepare(FRESH, [])
            checks = run.operator_checks(FRESH)
            self.assertEqual(checks, ['artifact-verification', 'fixture-clean', 'install', 'app-start'])
            run.selected(FRESH)['pending_task'] = {'checks': checks, 'id': 'active'}
            run.limit_scope('p0-only')
        with run.locked():
            with self.assertRaisesRegex(Refused, 'outstanding'):
                run.operator_checks(FRESH)
            with self.assertRaisesRegex(Refused, 'assignment import'):
                run.record(FRESH, 'install', 'fail', [], 'unverified failure')
            with self.assertRaisesRegex(Refused, 'outstanding'):
                run.cleanup(FRESH, discard_failed=True)

    def test_p2_needs_retained_p0_and_current_consent(self):
        """A plan, an issued batch and an old approval are each insufficient authority to send."""
        run = self.flow
        with run.locked(), patch('brick_test.copy_credentials') as copy:
            run.prepare(FRESH, [])
            run.cleanup(FRESH, discard_failed=True)
            copy.assert_not_called()
            # Model a completed fresh pair before dispatching the independent installer.
            path = run.directory / 'receipt'
            path.write_bytes(b'checked')
            result = dict(status='pass', sha256={'receipt': hashlib.sha256(path.read_bytes()).hexdigest()})
            fresh = run.selected(FRESH)
            fresh['results'] = dict.fromkeys(fresh['required'], result)
            run.prepare(INSTALLER, [])
            copy.assert_called_once()
            entry = run.selected(INSTALLER)
            first = run.operator_checks(INSTALLER)
            self.assertIn('old-sessions', first)
            self.assertIn('remote-host-uninstall', first)
            self.assertNotIn('p2-feedback-send', first)
            entry['tasks'].append({'checks': first})
            with self.assertRaisesRegex(Refused, 'repeat'):
                run.operator_checks(INSTALLER)
            entry['results'] = dict.fromkeys(first, result)
            uninstall = run.directory / 'uninstall'
            uninstall.write_bytes(b'changed')
            entry['results']['remote-host-uninstall'] = dict(status='fail', sha256={
                'uninstall': hashlib.sha256(b'checked').hexdigest()})
            with self.assertRaisesRegex(Refused, 'restore P1 evidence'):
                run.operator_checks(INSTALLER)
            uninstall.write_bytes(b'checked')
            self.assertEqual(run.operator_checks(INSTALLER), ['p2-feedback-send', 'p2-announcements'])
            self.setup.write('consent.json', self.setup.authorization)
            with self.assertRaisesRegex(Refused, 'live P2 feedback'):
                run.operator_checks(INSTALLER)
            run.limit_scope('p1-only')
            with self.assertRaisesRegex(Refused, 'live P2 feedback'):
                run.continue_full()
            self.setup.write('consent.json', dict(self.setup.authorization, feedback_send_approved=True))
            run.continue_full()
            path.write_bytes(b'replaced')
            with self.assertRaisesRegex(Refused, 'valid evidence'):
                run.operator_checks(INSTALLER)
            entry['pending_task'] = dict(id='sent', checks=['p2-feedback-send'], reply={'checks': {}})
            run.operator_record(INSTALLER, 'p2-feedback-send', 'fail', 'Send returned an error', ['uninstall'])
            self.assertEqual(entry['results']['p2-feedback-send']['status'], 'fail')
