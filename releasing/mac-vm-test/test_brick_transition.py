"""Exercise the ordinary handoff against fictional guests and real ownership locks."""

from argparse import Namespace
from contextlib import ExitStack, redirect_stderr, redirect_stdout
import io
import json
import time
import unittest
from unittest.mock import patch

import brick_transition
from control import Refused
import skydive
import test_skydive
import test_skydive_run
from trial_guest import FRESH, INSTALLER
from trial_lifecycle import require_owner


class Transition(unittest.TestCase):
    """Use real staging, validation, cleanup and lease probing across two assignments."""

    def setUp(self):
        """Reach the first stopped reply with a retained, validated export."""
        lifecycle = test_skydive_run.OperatorRun()
        self.addCleanup(lifecycle.doCleanups)
        lifecycle.setUp()
        self.model = lifecycle.f.model
        self.flow = run = lifecycle.flow
        operator = test_skydive.OperatorImport()
        self.addCleanup(operator.doCleanups)
        operator.setUp()
        self.operator = operator
        self.connect = self.enterContext(patch('inference.connect'))
        self.owner = self.enterContext(ExitStack())
        self.lease = self.owner.enter_context(run.tester_owner())
        with run.locked():
            self.children = []
            run.prepare(FRESH, self.children)
            operator.entry = entry = run.selected(FRESH)
            skydive.transition(run, Namespace(command='ask', pass_id=FRESH))
            task = entry['pending_task']
            self.args = Namespace(action='advance', pass_id=FRESH, id=task['id'], next_pair=INSTALLER)
            skydive.transition(run, Namespace(command='reply', pass_id=FRESH, id=task['id'],
                                             text=json.dumps(operator.reply)))
            self.assertEqual(run.verdict(entry), 'pass')
            self.window = entry['guests']['mac']['name']
        self.output = self.enterContext(redirect_stdout(io.StringIO()))
        self.enterContext(redirect_stderr(io.StringIO()))
        self.supervise = self.enterContext(patch('brick_transition.supervise'))
        run.pause = self.release

    def release(self, delay):
        """The simulated outgoing process signs off only after both guests disappeared."""
        self.assertNotIn(self.window, self.model.states)
        self.assertEqual([child.poll() for child in self.children], [0, 0])
        self.lease.write(FRESH)
        self.owner.close()
        self.operator.entry = self.flow.selected(INSTALLER)
        stage = self.operator.stage
        stage['previous'] = dict(stage['candidate'], version='v0.24.0')

    def advance(self):
        """Use the same foreground entry point as the CLI."""
        brick_transition.serve(self.flow, self.args, time.time())

    def test_dropped_inference_prevents_installer_handoff(self):
        """Loss during the transition must stop staging without abandoning the new Tart children."""
        with patch('inference.live', return_value=False), self.assertRaisesRegex(Refused, 'tunnel lost'):
            self.advance()
        self.supervise.assert_called_once()
        self.assertEqual(len(self.supervise.call_args.args[0]), 2)
        self.assertEqual(self.operator.actions, ['stage', 'export'])
        with self.flow.locked():
            self.assertNotIn('pending_task', self.flow.selected(INSTALLER))

    def test_stopped_reply_to_next_owned_assignment(self):
        """Show the new ID before blocking on supervision. Output loss cannot authorize another ask."""
        run = self.flow
        with run.locked():
            text = brick_transition.brief(run, FRESH)
            for match in (self.window, self.args.id, 'fixture-peer', 'Matched window', 'measured_command_seconds',
                          'installer_checksum', 'app-start', 'fresh-install-start | Passed',
                          'click-to-upgrade | Intentional skip', 'feedback-send | Not yet run',
                          f'advance DIR {FRESH} {self.args.id} {INSTALLER}'):
                self.assertIn(match, text)
            self.assertTrue((run.directory / 'report.json').is_file())

        def wait(children):
            """Model the time after printing while the next operator still owns the desktop."""
            with run.locked():
                self.assertEqual(run.selected(FRESH)['phase'], 'deleted')
                self.assertEqual(len(children), 2)
                self.assertEqual([child.poll() for child in children], [None, None])
                require_owner(run)
                self.connect.return_value.__enter__.assert_called_once()
                self.connect.return_value.__exit__.assert_not_called()
                task = run.selected(INSTALLER)['pending_task']
                self.assertIn(task['assignment'], self.output.getvalue())
                self.assertNotIn('p2-feedback-send', task['checks'])
                self.assertIn(task['id'], brick_transition.brief(run, INSTALLER))
                with self.assertRaisesRegex(Refused, 'already started'):
                    skydive.transition(run, Namespace(command='ask', pass_id=INSTALLER))

        self.supervise.side_effect = wait
        self.advance()
        self.supervise.assert_called_once()
        self.connect.return_value.__exit__.assert_called_once()
        self.assertEqual(self.operator.actions, ['stage', 'export', 'stage'])
        with run.tester_owner(INSTALLER):
            pass

    def test_changed_export_invalidates_progress_and_stops_retirement(self):
        """A passing import cannot make a later lost receipt harmless."""
        run = self.flow
        with run.locked():
            ref = run.selected(FRESH)['tasks'][-1]['export']
            (run.directory / ref).write_bytes(b'')
            self.assertIn('fresh-install-start | Could not run', brick_transition.brief(run, FRESH))
        with self.assertRaises(Refused):
            self.advance()
        self.assertEqual(self.model.states[self.window], 'running')

    def test_failed_deletion_stops_before_new_preparation(self):
        """If the deleted guest is still listed, don't replace the old owner or stage a task."""
        with patch('control.Control.listed', return_value=True), self.assertRaisesRegex(Refused, 'still listed'):
            self.advance()
        self.assertEqual(len(self.model.children), 2)
        self.assertEqual(self.flow.selected(INSTALLER)['phase'], 'pending')
        self.assertEqual(self.operator.actions, ['stage', 'export'])

    def test_stale_id_wrong_target_and_lost_owner_cannot_clean(self):
        """Late acknowledgments and incorrect pair selections must leave both guests running."""
        for field, value in [('id', 'stale'), ('next_pair', 'fresh')]:
            with patch.object(self.args, field, value), self.assertRaises(Refused):
                self.advance()
        self.owner.close()
        with self.assertRaisesRegex(Refused, 'owner'):
            self.advance()
        self.assertEqual([child.poll() for child in self.children], [None, None])

    def test_owner_exit_is_bounded_and_requires_success(self):
        """A late or crashed process cannot transfer the lease just by losing its lock."""
        run = self.flow
        with patch.object(run, 'clock', side_effect=[0, 11]), self.assertRaisesRegex(Refused, 'did not exit'):
            self.advance()
        self.assertNotIn(self.window, self.model.states)
        self.assertEqual(len(self.model.children), 2)
        self.owner.close()
        with self.assertRaisesRegex(Refused, 'clean exit'), run.tester_owner(FRESH):
            self.fail('unclean exit accepted')

    def test_stopped_operator_does_not_clear_an_interrupted_action(self):
        """A guest command may outlast its operator. Leave both guests available for investigation."""
        with self.flow.locked():
            self.flow.selected(FRESH)['tasks'][-1]['monitor']['interrupted_step'] = 'install'
            self.flow.save()
        with self.assertRaisesRegex(Refused, 'interrupted guest action'):
            self.advance()
        self.assertEqual([child.poll() for child in self.children], [None, None])

    def test_staging_failure_keeps_new_owner_and_claim(self):
        """Never unwind supervision or retry a partially staged assignment."""
        self.operator.execute.side_effect = Refused('lost stage')
        with self.assertRaisesRegex(Refused, 'lost stage'):
            self.advance()
        self.supervise.assert_called_once()
        self.assertEqual(len(self.supervise.call_args.args[0]), 2)
        self.assertEqual((self.flow.directory / '.tester-owner.lock').read_text(), INSTALLER)
        with self.flow.locked():
            task = self.flow.selected(INSTALLER)['pending_task']
            self.assertNotIn('assignment', task)
            self.assertNotIn('reply', task)
            with self.assertRaisesRegex(Refused, 'outstanding'):
                self.flow.cleanup(INSTALLER)

    def test_child_failure_prevents_signoff(self):
        """Releasing the lock after unsuccessful supervision cannot authorize the next boot."""
        self.supervise.side_effect = Refused('child failed')
        with self.assertRaisesRegex(Refused, 'child failed'):
            self.advance()
        self.assertEqual((self.flow.directory / '.tester-owner.lock').read_text(), '')

    def test_deleted_pair_keeps_the_blocker(self):
        """Unreached supervisors after a failed restart have no receipts to lose.

        The pair can stay up for hours while it's investigated, so the
        blocker has to show before deletion too. A pair that can still reach
        the check, or hasn't had its turn, must not look blocked.
        """
        with self.flow.locked():
            entry = self.flow.selected(INSTALLER)

            def supervisor():
                """Return the table's row for a check nothing ever reached."""
                table = brick_transition.progress(self.flow, self.flow.report())
                return next(line for line in table.splitlines() if 'local-supervisor-upgrade' in line)

            for phase in ('pending', 'preparing', 'ready'):
                entry['phase'] = phase
                self.assertIn('| Not yet run |', supervisor())
            entry['phase'] = 'failed'
            entry['preparation_error'] = 'Refused'
            self.assertIn('Could not run | preparation failed', supervisor())
            del entry['preparation_error']
            entry['phase'] = 'ready'
            entry['automation_failure'] = dict(check_id='old-fixture', kind='harness-failure', status='could-not-run',
                                               detail='tool error')
            self.assertIn('Could not run | not reached, stopped at old-fixture', supervisor())
            del entry['automation_failure']
            entry['tasks'].append(dict(monitor=dict(interrupted_step='bell')))
            self.assertIn('Could not run | a guest action was left unfinished', supervisor())
            entry['tasks'].pop()
            entry['results']['old-sessions'] = dict(status='could-not-run', detail='no old session', sha256={})
            self.assertIn('| Not yet run |', supervisor())
            entry['results']['update-relaunch'] = dict(status='fail', detail='restart failed')
            for phase in ('ready', 'failed', 'deleted'):
                entry['phase'] = phase
                self.assertIn('Could not run | not reached, stopped at update-relaunch', supervisor())

    def test_progress_distinguishes_scope_from_chain_skips(self):
        """Report the recorded cause of a blocked check even when other work was excluded by request."""
        run = self.flow
        with run.locked():
            run.limit_scope('p1-only')
            entry = run.selected(INSTALLER)
            entry['results']['remote-host-remove'] = dict(status='skipped', detail='old session unavailable')
            table = brick_transition.progress(run, run.report())
            self.assertIn('remote-host-remove | Could not run | old session unavailable', table)
            self.assertIn('feedback-send | Intentional skip | stop after P1', table)
            self.assertIn('remote-host-uninstall | Not yet run', table)

    def test_p2_is_separate_and_preview_does_not_dispatch(self):
        """An eligible P2 holds the same pair until its own ask or a scope stop.

        Use retained bytes from the first import to model a completed
        installer batch. The import tests cover their actual content.
        """
        run = self.flow
        with run.locked():
            fresh = run.selected(FRESH)
            task = fresh['tasks'][-1]
            run.cleanup(FRESH)
            run.prepare(INSTALLER, [])
            entry = run.selected(INSTALLER)
            checks = run.operator_checks(INSTALLER)
            self.assertNotIn('p2-feedback-send', checks)
            entry['tasks'].append(dict(task, id='installer', checks=checks))
            entry['results'] = dict.fromkeys(checks, fresh['results']['app-start'])
            run.save()
            before = run.path.read_bytes()
            self.assertIn('separate P2 ask', brick_transition.brief(run, INSTALLER))
            self.assertEqual(run.path.read_bytes(), before)
            args = Namespace(id='installer', pass_id=INSTALLER, next_pair='p1-remote-mac')
            with self.assertRaisesRegex(Refused, 'not the next pair'):
                brick_transition.retire(run, args, time.time())
            self.assertEqual(entry['phase'], 'ready')
            run.limit_scope('p1-only')
            text = brick_transition.brief(run, INSTALLER)
            self.assertIn(f'advance DIR {INSTALLER} installer p1-remote-mac', text)
            self.assertNotIn('separate P2 ask', text)
            self.assertEqual(self.operator.actions, ['stage', 'export'])

    def test_long_observation_keeps_original(self):
        """Bound output without changing the private evidence or omitting progress."""
        run = self.flow
        with run.locked():
            task = run.selected(FRESH)['tasks'][-1]
            task['reply']['report'] = 'detailed ' * 5000
            text = brick_transition.brief(run, FRESH)
            self.assertLess(len(text), 33000)
            self.assertIn('inspect full evidence', text)
            self.assertIn('fresh-install-start | Passed', text)
            saved = json.loads((run.directory / 'report.json').read_text())
            self.assertEqual(saved['passes'][FRESH]['tasks'][-1]['reply'], task['reply'])
