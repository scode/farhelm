"""Exercise the host's evidence and handoff boundaries with fictional guest exports."""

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
from test_fixture_probe import Commands
from fixture_probe import probe
import trial
from trial_guest import FRESH, UPDATER, INSTALLER


class Conversation(unittest.TestCase):
    """Use real private files and the foreground lease without touching a machine profile."""

    def prepare(self, version='v0.25.0', latest='v0.24.0', supported=True):
        """Make the baseline distinct from both the candidate and the new process."""
        root = Path(self.enterContext(tempfile.TemporaryDirectory())).resolve()
        source = FakeSource(['v0.24.0'] if supported else [])
        release = plan(version, latest, source, floor='v0.23.0')
        release['sha256sums_sha256'] = 'a' * 64
        profile = SimpleNamespace(values={'evidence_root': str(root), 'guest_tester': {'settings': {'model': 'm'}}})
        run = self.workflow = Run(root, profile)
        run.path = root / 'trial.json'
        run.data = dict(plan=release, run_id='fictional', passes={})
        for pair in release['passes']:
            if pair['id'] in release['p0_sequence']:
                (root / pair['id']).mkdir()
                run.data['passes'][pair['id']] = dict(pair, phase='ready', guests={'mac': {'name': 'window'}},
                    ssh={'alias': 'peer'}, homes={'local': '/Users/test', 'remote': '/home/test'},
                    tasks=[], observations={}, results={})
        self.enterContext(patch.object(run, 'note'))
        self.enterContext(run.tester_owner())
        self.execute = self.enterContext(patch.object(trial.trial_guest, 'execute', side_effect=self.probe))

    def test_lost_inference_prevents_installer_assignment(self):
        """A live trial owner alone cannot establish the two agent paths are still available."""
        self.prepare()
        self.pair = INSTALLER
        self.workflow.selected(INSTALLER)['inference_roles'] = ['mac', 'linux']
        with self.assertRaisesRegex(Refused, 'tunnel lost'):
            self.step('ask')
        self.execute.assert_not_called()

    def probe(self, run, pair, action):
        """Leave a digestible artifact like the staged tool. No Tart operations are allowed."""
        task = run.selected(pair)['pending_task']
        body = dict(action=action, pass_id=pair, task_id=task['id'], run_id=run.data['run_id'], ok=True)
        if action == 'stage':
            body['observations'] = self.stage
        elif action == 'export':
            body.update(self.export)
        ref = pair + '/' + action + '.json'
        (run.directory / ref).write_text(json.dumps(body))
        return {'evidence': ref}

    def step(self, command, **kwargs):
        """Call the same transition as the CLI, including the durable pending assignment."""
        return trial.transition(self.workflow, Namespace(command=command, pair=self.pair, **kwargs))

    def start(self, pair):
        """Supply an independently specified sequence for each path, including the pending interval."""
        self.pair = pair
        self.entry = self.workflow.selected(pair)
        candidate = self.workflow.data['plan']['candidate']
        previous = self.entry['previous']
        clean = [probe(role, Path('/fixture/home'), {}, runner=Commands(),
                       present=lambda path: False, which=lambda name: None) for role in ('mac', 'linux')]
        receipt = dict(previous_trust_ring=previous, signature='verified', trusted_comment='verified',
                       installer_checksum='verified', sha256sums_sha256='a' * 64, installer_sha256='b' * 64)
        self.stage = dict(candidate=dict(receipt, version=candidate),
                          clean=dict(format=1, clean=True, observations=clean))
        if pair != FRESH:
            self.stage['previous'] = dict(receipt, version=previous)
        text = self.step('ask')
        self.id = self.entry['pending_task']['id']
        self.assertIn(self.id, text)
        self.assertIn('/Users/test/trial/install', text)
        path = self.entry['update_path']
        self.rows = {'stage': self.stage}
        if pair == INSTALLER:
            sequence = ['old-remote', 'select-update', 'upgrade', 'pending', 'restarted',
                        'local', 'remote', 'local-agent', 'remote-agent']
        elif pair == UPDATER:
            sequence = ['select-update']
            if path == 'override':
                sequence.append('override')
            if path != 'manual':
                sequence += ['pending', 'restarted']
        else:
            sequence = []
        pid = 1
        for name in ['installed', 'launch', *sequence]:
            if name in ('override', 'restarted'):
                pid += 1
            updated = 'pending' in self.rows or name == 'pending' or pair == FRESH
            version = (candidate if updated else previous)[1:]
            live = dict(installed=version, bundle=version, cli={'stdout': 'farhelm ' + version},
                        desktop_pids=[] if name == 'installed' else [pid],
                        running_versions=[previous[1:] if name == 'pending' else version])
            facts = self.rows[name] = dict(versions=live, automatic_updates=False,
                desktop=dict(pid=pid, start=str(pid)), sessions=[])
            if name in ('launch', 'override'):
                facts.update(versions=dict(live, desktop_pids=[]), launch={'running': live},
                             override_active=name == 'override')
            if name == 'select-update':
                facts.update(latest=self.workflow.data['plan']['latest_at_plan'], update_path=path)
            if name == 'pending':
                facts.update(updater_installed=True)
            if name == 'restarted' and path == 'override':
                facts.update(latest={'version': previous})
            if name in ('old-remote', 'upgrade', 'remote', 'remote-agent'):
                facts.update(remote=dict(pid=10, version=version, active=True, running=True))
            if name.endswith('-agent'):
                facts.update(agent='codex', model='m', sessions=[dict(id=name, generation=0)],
                             hosts=[{'pid': 10, 'start': 'first', 'children': [{'pid': 11, 'start': 'later'}]}])
        steps = [dict(action=name, facts=facts, ok=True, started=i, at=i + 0.5)
                 for i, (name, facts) in enumerate(self.rows.items())]
        events = [dict(run_id='fictional', pass_id=pair, seq=1, kind='change', at=0, source='mac',
                       observations={'desktop': []}),
                  dict(run_id='fictional', pass_id=pair, seq=2, kind='stop', at=len(steps), source='monitor',
                       observations={'reason': 'requested'})]
        self.export = dict(steps=steps, monitor=dict(healthy=True, gaps=[], events=events))
        self.claims = {name: dict(status='pass', detail='observed ' + name) for name in trial.CHECKS[pair]}
        if path == 'override':
            self.claims['click-to-upgrade']['latest'] = previous

    def finish(self):
        """One reply carries all applicable checks, even when the sequence ended early."""
        return self.step('reply', id=self.id, text=json.dumps(dict(report='visible observations', checks=self.claims)))

    def test_handoffs(self):
        """Changing the number of conversations must preserve all seven individual outcomes."""
        for version, latest in [('v0.25.0', 'v0.24.0'), ('v0.25.0', 'v0.25.0'),
                                ('v0.25.0-rc.1', 'v0.24.0'), ('v0.25.0-dev.1', 'v0.24.0')]:
            with self.subTest(version=version, latest=latest):
                self.prepare(version, latest)
                for pair in self.workflow.data['plan']['p0_sequence']:
                    self.start(pair)
                    self.finish()
                report = trial.report(self.workflow)
                stable = '-' not in version
                self.assertEqual(report['assignments'], 3 if stable else 2)
                self.assertEqual(self.execute.call_count, 2 * report['assignments'])
                self.assertEqual(len(report['checks']), 7)
                for name, row in report['checks'].items():
                    skipped = not stable and name == 'click-to-upgrade'
                    self.assertEqual(row['status'], 'skipped' if skipped else 'pass', row)
                self.assertEqual(report['seven_checks_complete'], stable)
                self.assertTrue(all(not e['results'] for e in self.workflow.data['passes'].values()))

    def test_outstanding(self):
        """A stale, duplicated or misplaced report must never advance the task."""
        self.prepare()
        self.start(FRESH)
        with self.assertRaisesRegex(Refused, 'no matching'):
            self.step('reply', id='stale', text='{}')
        with self.assertRaisesRegex(Refused, 'already started'):
            self.step('ask')
        with self.assertRaisesRegex(Refused, 'outstanding'):
            self.step('collect')
        with self.assertRaisesRegex(Refused, 'for this pair'):
            self.step('reply', id=self.id, text='{"report":"ok","checks":{"installer-upgrade":{}}}')
        self.assertEqual(self.execute.call_count, 1)
        self.finish()
        with self.assertRaisesRegex(Refused, 'no outstanding'):
            self.finish()

    def test_export_retry(self):
        """Only collection may resume after the operator's answer has been saved."""
        self.prepare()
        self.start(FRESH)
        self.execute.side_effect = Refused('transport')
        with self.assertRaisesRegex(Refused, 'transport'):
            self.finish()
        self.assertIn('reply', json.loads(self.workflow.path.read_text())['passes'][FRESH]['pending_task'])
        with self.assertRaisesRegex(Refused, 'no matching'):
            self.finish()
        self.execute.side_effect = self.probe
        self.assertEqual(self.step('collect')['fresh-install']['status'], 'pass')
        self.assertEqual([call.args[2] for call in self.execute.call_args_list], ['stage', 'export', 'export'])

    def test_stable_discovery(self):
        """No installer result can cure an old app's inability to discover a stable candidate."""
        self.prepare(supported=False)
        self.start(UPDATER)
        self.export['monitor']['healthy'] = False
        self.export['monitor']['events'].pop()
        self.assertEqual(self.finish()['click-to-upgrade']['status'], 'fail')
        self.start(INSTALLER)
        self.finish()
        self.assertEqual(trial.report(self.workflow)['checks']['click-to-upgrade']['status'], 'fail')

    def test_override_requires_relaunch(self):
        """A positive trial report cannot replace proof that the override started a new process."""
        self.prepare()
        self.start(UPDATER)
        old = self.rows['launch']['desktop']
        self.assertTrue(self.rows['override']['override_active'])
        self.rows['override']['desktop'] = self.rows['pending']['desktop'] = old
        self.rows['override']['launch']['running']['desktop_pids'] = [old['pid']]
        self.rows['pending']['versions']['desktop_pids'] = [old['pid']]
        result = self.finish()['click-to-upgrade']
        self.assertEqual(result['status'], 'blocked')
        self.assertIn('override evidence rejected: unexpected desktop identity', result['detail'])

    def test_override_removal(self):
        """A generic UI observation cannot disprove a leaked override."""
        self.prepare()
        self.start(UPDATER)
        del self.claims['click-to-upgrade']['latest']
        self.assertEqual(self.finish()['click-to-upgrade']['status'], 'blocked')

    def test_contradictions(self):
        """Contradictory measurements defeat even a plausible positive operator report."""
        for fault in ('latest', 'pending', 'restart', 'lost', 'receipt', 'task'):
            with self.subTest(fault=fault):
                self.prepare()
                self.start(INSTALLER)
                if fault == 'latest':
                    self.rows['select-update']['latest'] = 'v0.26.0'
                if fault == 'pending':
                    self.export['steps'] = [s for s in self.export['steps'] if s['action'] != 'pending']
                if fault == 'restart':
                    self.rows['restarted']['desktop'] = self.rows['pending']['desktop']
                if fault == 'lost':
                    self.export['monitor']['healthy'] = False
                if fault == 'receipt':
                    self.stage.clear()
                if fault == 'task':
                    self.export['task_id'] = 'other'
                    with self.assertRaisesRegex(Refused, 'does not match'):
                        self.finish()
                    continue
                self.assertEqual(self.finish()['installer-upgrade']['status'], 'blocked')

    def test_partial_failure(self):
        """A stopped agent leaves both earlier supervisor results assessable."""
        self.prepare()
        self.start(INSTALLER)
        self.export['steps'] = self.export['steps'][:-2]
        self.claims['local-supervisor-agent'] = dict(status='blocked', detail='sign-in prompt')
        del self.claims['remote-supervisor-agent']
        rows = self.finish()
        self.assertEqual([row['status'] for row in rows.values()], ['pass'] * 3 + ['blocked'] * 2)

    def test_restart_trace(self):
        """A brief absence is normal. A third desktop or an observation gap hides the restart outcome."""
        for kind, desktop, status in [('change', [], 'pass'), ('change', [{'pid': 17, 'started': 'x'}], 'blocked'),
                                      ('gap', [], 'blocked')]:
            with self.subTest(kind=kind, desktop=desktop):
                self.prepare()
                self.start(INSTALLER)
                events = self.export['monitor']['events']
                at = next(row['at'] for row in self.export['steps'] if row['action'] == 'pending')
                events.insert(1, dict(events[0], seq=2, at=at + 0.1, kind=kind, observations={'desktop': desktop}))
                events[-1]['seq'] = 3
                self.assertEqual(self.finish()['installer-upgrade']['status'], status)

    def test_late_monitor_loss(self):
        """Losing the sampler during an agent turn leaves both prior supervisor observations intact."""
        self.prepare()
        self.start(INSTALLER)
        monitor = self.export['monitor']
        at = next(row['at'] for row in self.export['steps'] if row['action'] == 'remote')
        monitor['healthy'] = False
        monitor['events'][-1] = dict(monitor['events'][0], seq=2, at=at + 0.1, kind='heartbeat', observations={})
        self.assertEqual([r['status'] for r in self.finish().values()], ['pass'] * 3 + ['blocked'] * 2)

    def test_service(self):
        """A changed remote service blocks both agents without losing the local result."""
        self.prepare()
        self.start(INSTALLER)
        self.rows['remote']['remote']['running'] = False
        rows = self.finish()
        self.assertEqual([row['status'] for row in rows.values()], ['pass'] * 2 + ['blocked'] * 3)

    def test_lost_evidence(self):
        """A saved success must be revoked when the exported file changes."""
        self.prepare()
        self.start(FRESH)
        self.finish()
        (self.workflow.directory / FRESH / 'export.json').write_text('{}')
        self.assertEqual(trial.report(self.workflow)['checks']['fresh-install']['status'], 'blocked')
