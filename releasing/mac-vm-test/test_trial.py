"""Walk the operator protocol with real release planning and fictional guest evidence."""

from argparse import Namespace
import json
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

from brick_test import Run, plan
from control import Refused
from test_brick_test import FakeSource
import trial


class Conversation(unittest.TestCase):
    """Drive the CLI transitions without any machine profile, network or live process."""

    def prepare(self, version='v0.25.0', latest='v0.24.0'):
        """Supply only the state a ready pair exposes to the conversation."""
        root = Path(self.enterContext(tempfile.TemporaryDirectory())).resolve()
        release = plan(version, latest, FakeSource(['v0.24.0']), floor='v0.23.0')
        run = self.workflow = Run(root, SimpleNamespace(values={'evidence_root': str(root)}))
        run.path = root / 'trial.json'
        run.data = dict(plan=release, run_id='fictional', passes={})
        for pair in release['passes']:
            if pair['id'] in release['p0_sequence']:
                (root / pair['id']).mkdir()
                run.data['passes'][pair['id']] = dict(pair, phase='ready', guests={'mac': {}},
                                                       tasks=[], observations={}, results={})
        self.enterContext(patch.object(run, 'note'))
        self.enterContext(patch.object(trial, 'download', return_value=latest.encode()))
        self.execute = self.enterContext(patch.object(trial.trial_guest, 'execute', side_effect=self.probe))

    def probe(self, run, pair, action):
        """A real file lets report distinguish a successful observation from one lost later."""
        ref = pair + '/' + action + '.json'
        (run.directory / ref).write_text(json.dumps(dict(action=action, pass_id=pair,
                                                        run_id=run.data['run_id'], ok=True)))
        return {'evidence': ref}

    def step(self, command, **kwargs):
        """Use the same command boundary as the coordinator, including persisted handoffs."""
        return trial.transition(self.workflow, Namespace(command=command, pair=self.pair, **kwargs))

    def task(self, observation):
        """A visible claim alone cannot stand in for the next command receipt."""
        task = self.step('ask', text='Observe the named window and stop')
        self.step('reply', id=task['id'], text=observation)

    def result(self, name, status='pass'):
        """Record the coordinator's interpretation separately from the reply."""
        self.step('result', check=name, status=status, text='reviewed observations', evidence=[])

    def start(self, pair):
        """On all paths the operator installs before the first managed launch."""
        self.pair = pair
        self.step('guest', action='stage')
        self.task('Installer exited successfully')
        self.step('guest', action='installed')
        self.step('guest', action='launch')
        self.task('Expected version visible and local host connected')

    def test_end_to_end(self):
        """Exercise all seven results and both stable paths. Prereleases must leave a gap."""
        for version, latest in [('v0.25.0', 'v0.24.0'), ('v0.25.0', 'v0.25.0'),
                                ('v0.25.0-rc.1', 'v0.24.0'), ('v0.25.0-dev.1', 'v0.24.0')]:
            with self.subTest(version=version, latest=latest):
                self.prepare(version, latest)
                self.start('p0-fresh')
                self.result('fresh-install')
                stable = '-' not in version
                if stable:
                    self.start('p0-updater-upgrade')
                    path = self.step('select-update')['update_path']
                    self.assertEqual(path, 'ordinary' if latest == version else 'override')
                    if path == 'override':
                        self.task('Quit')
                        self.step('guest', action='override')
                    self.task('Check for updates found candidate and offers restart')
                    self.step('guest', action='pending')
                    self.task('Restarted into candidate')
                    self.step('guest', action='restarted')
                    if path == 'override':
                        self.task('Fresh check shows ' + latest)
                    self.result('click-to-upgrade')
                self.start('p0-installer-upgrade')
                self.task('Added the pinned host')
                self.step('guest', action='old-remote')
                self.assertEqual(self.step('select-update')['update_path'], 'manual')
                self.step('guest', action='upgrade')
                self.task('Installed while running')
                self.step('guest', action='pending')
                self.task('Restarted into candidate')
                self.step('guest', action='restarted')
                self.result('installer-upgrade')
                with self.assertRaisesRegex(Refused, 'expects local'):
                    self.step('guest', action='local-agent')
                for side in ('local', 'remote'):
                    self.task(side + ' connected at candidate version')
                    self.step('guest', action=side)
                    self.result(side + '-supervisor-upgrade')
                for side in ('local', 'remote'):
                    self.task(side + ' agent answered 42')
                    self.step('guest', action=side + '-agent')
                    self.result(side + '-supervisor-agent')
                checks = trial.report(self.workflow)['checks']
                self.assertEqual(len(checks), 7)
                self.assertEqual(sum(r['status'] == 'pass' for r in checks.values()), 7 if stable else 6)
                self.assertEqual(checks['click-to-upgrade']['status'], 'pass' if stable else 'skipped')
                self.assertTrue(all(not e['results'] for e in self.workflow.data['passes'].values()))

    def test_interrupted_assignment(self):
        """A stale reply cannot release a pending task, even after reopening the file."""
        self.prepare()
        self.pair = 'p0-fresh'
        task = self.step('ask', text='Report the window')
        saved = json.loads(self.workflow.path.read_text())
        self.assertEqual(saved['passes'][self.pair]['pending_task'], task)
        with self.assertRaisesRegex(Refused, 'no matching'):
            self.step('reply', id='stale', text='done')
        with self.assertRaisesRegex(Refused, 'outstanding'):
            self.step('guest', action='stage')
        self.execute.assert_not_called()

    def test_failed_discovery(self):
        """A working independent installer must never cure failed discovery."""
        self.prepare()
        self.start('p0-updater-upgrade')
        self.step('select-update')
        self.task('Quit')
        self.step('guest', action='override')
        self.task('Check did not find candidate')
        self.result('click-to-upgrade', 'fail')
        with self.assertRaisesRegex(Refused, 'no remaining'):
            self.step('guest', action='upgrade')
        self.start('p0-installer-upgrade')
        self.assertEqual(trial.report(self.workflow)['checks']['click-to-upgrade']['status'], 'fail')

    def test_contradiction(self):
        """An observed success cannot clear an interrupted probe or authorize replay."""
        self.prepare()
        self.pair = 'p0-fresh'
        self.step('guest', action='stage')
        self.task('Installed')
        self.execute.side_effect = Refused('wrong version')
        with self.assertRaisesRegex(Refused, 'wrong version'):
            self.step('guest', action='installed')
        with self.assertRaisesRegex(Refused, 'uncertain'):
            self.step('guest', action='installed')
        with self.assertRaisesRegex(Refused, 'observation'):
            self.result('fresh-install')
        self.result('fresh-install', 'blocked')
        self.assertEqual(trial.report(self.workflow)['checks']['fresh-install']['status'], 'blocked')

    def test_lost_evidence(self):
        """Losing command evidence invalidates a trial success even with intact replies."""
        self.prepare()
        self.start('p0-fresh')
        self.result('fresh-install')
        self.assertEqual(trial.report(self.workflow)['checks']['fresh-install']['status'], 'pass')
        (self.workflow.directory / self.pair / 'launch.json').write_text('{}')
        self.assertEqual(trial.report(self.workflow)['checks']['fresh-install']['status'], 'blocked')
