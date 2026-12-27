"""Offline evidence for the boundary between guest inspection and manual input."""

import hashlib
from itertools import chain, repeat
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import Mock, patch

import trial_commands as commands
import trial_monitor
from trial_guest import BOOTSTRAP, STAGED_FILES, FRESH, INSTALLER, UPDATER, install_command, observe, track_desktop


class TrialGuestTests(unittest.TestCase):
    """Use a fictional guest home and explicit version samples. The isolated import uses just Python."""

    def setUp(self):
        """The installer fixture starts on a verified previous release, before first launch."""
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        home = Path(directory.name)
        self.inputs = home / 'signed-inputs'
        self.inputs.mkdir()
        self.old = home / 'old-signed-inputs'
        self.old.mkdir()
        self.settings = home / '.local/state/farhelm/desktop-client.json'
        self.ops = Mock(home=home, pass_dir=home, work=home, task={'pass_id': INSTALLER},
                        context=dict(previous='v1.0.0', candidate='v1.1.0', update_path='manual',
                                     signed_inputs=str(self.inputs), digest=self.verified(self.inputs, 'v1.1.0')))
        self.ops.version.return_value = {'desktop_pids': [], 'installed': '1.0.0', 'bundle': '1.0.0',
                                         'cli': {'stdout': 'farhelm 1.0.0\n'}, 'running_versions': []}

    def verified(self, path, version):
        """Use inert bytes. The hashes allow the test to change one input after verification."""
        (path / 'install.sh').write_bytes(b'installer')
        (path / 'SHA256SUMS').write_bytes(b'sums')
        digest = hashlib.sha256(b'sums').hexdigest()
        (path / 'verification.json').write_text(json.dumps(dict(version=version, sha256sums_sha256=digest,
            installer_sha256=hashlib.sha256(b'installer').hexdigest())))
        return digest

    def test_stage_never_installs_or_probes_unneeded_credentials(self):
        """A fresh operator handoff ends before installation, without probing Linux logins."""
        self.ops.task['pass_id'] = FRESH
        report = json.loads((self.inputs / 'verification.json').read_text())
        self.ops.perform.side_effect = [None, {'verification': report}]
        homes = {'local': str(self.ops.home), 'remote': '/home/other'}
        clean = dict(observations=[dict(role='mac', home=homes['local']), dict(role='linux', home=homes['remote'])])
        (self.ops.work / 'fixture-clean.json').write_text(json.dumps(clean))
        facts = {}
        with patch('fixture_probe.require_clean_pair') as verify:
            command = observe(self.ops, 'stage', facts)
        self.assertEqual(facts['homes'], homes)
        verify.assert_called_once_with(clean, 'linux')
        self.assertEqual([call.args[0] for call in self.ops.perform.call_args_list], ['fixture_clean', 'verify_candidate'])
        self.assertIn('FARHELM_VERSION=v1.1.0', command)
        self.assertIn('-u FARHELM_INSTALL_SUMS_FILE', command)
        self.assertNotIn('FARHELM_INSTALL_SUMS_FILE=', command)
        self.assertFalse(self.settings.exists())

    def test_upgrade_keeps_old_app_open_and_pins_sums(self):
        """Automatic updates must be off before launch, only upgrade hands the installer local sums."""
        (self.old / 'install.log').write_text('finished')
        self.assertFalse(self.settings.exists())
        observe(self.ops, 'installed', {})
        self.assertIs(json.loads(self.settings.read_text())['install_updates_automatically'], False)
        self.ops.version.return_value.update(desktop_pids=[5], running_versions=['1.0.0'])
        command = observe(self.ops, 'upgrade', {})
        self.ops.perform.assert_called_once_with('remote_version')
        self.assertIn(f'FARHELM_INSTALL_SUMS_FILE={self.inputs}/SHA256SUMS', command)
        self.assertIn('-u FARHELM_INSTALL_EXPECT', command)
        (self.inputs / 'install.sh').write_bytes(b'different')
        with self.assertRaisesRegex(RuntimeError, 'inputs changed'):
            install_command(self.inputs, 'v1.1.0', True, self.ops.context['digest'])

    def test_raced_launch_or_stale_cli_cannot_establish_old_fixture(self):
        """An operator's apparent success must never overwrite an existing app's settings."""
        (self.old / 'install.log').write_text('finished')
        self.ops.version.return_value.update(desktop_pids=[1])
        with self.assertRaisesRegex(RuntimeError, 'app started'):
            observe(self.ops, 'installed', {})
        self.ops.version.return_value.update(desktop_pids=[], cli={'stdout': 'farhelm 1.1.0'})
        with self.assertRaisesRegex(RuntimeError, 'marker, bundle and CLI'):
            observe(self.ops, 'installed', {})
        self.assertFalse(self.settings.exists())

    def test_override_replaces_process_before_installation(self):
        """PID reuse can mask a real relaunch. Track the new start time until Restart to update."""
        entry = {}
        old = dict(pid=1, start='first')
        reopened = dict(pid=1, start='second')
        track_desktop(entry, 'launch', old)
        with self.assertRaisesRegex(RuntimeError, 'unexpected desktop identity'):
            track_desktop(entry, 'override', old)
        track_desktop(entry, 'override', reopened)
        with self.assertRaisesRegex(RuntimeError, 'unexpected desktop identity'):
            track_desktop(entry, 'pending', old)
        track_desktop(entry, 'pending', reopened)
        with self.assertRaisesRegex(RuntimeError, 'unexpected desktop identity'):
            track_desktop(entry, 'restarted', reopened)
        track_desktop(entry, 'restarted', dict(pid=2, start='third'))

    def test_override_needs_two_complete_identities(self):
        """A missing observation on either side of Quit cannot prove that the process changed."""
        observed = dict(pid=1, start='first')
        for missing in (None, [], {}, {'pid': 2}, {'start': 'second'}, {'pid': 2, 'start': ' '}):
            with self.subTest(missing=missing):
                for old, new in ((observed, missing), (missing, observed)):
                    with self.assertRaisesRegex(RuntimeError, 'missing desktop identity'):
                        track_desktop({'trial_desktop': old}, 'override', new)

    def test_restart_checks_desktop_before_supervisor(self):
        """A changed CLI is no restart. A new app can return before supervisor handover."""
        obs = dict(desktop_pids=[1], installed='1.1.0', bundle='1.1.0', cli={'stdout': 'farhelm 1.1.0'},
                   running_versions=['1.0.0'])
        self.ops.version.return_value = obs
        old = {'pid': 1, 'start': 'first'}
        entry = {'trial_desktop': old}
        track_desktop(entry, 'pending', old)
        with self.assertRaisesRegex(RuntimeError, 'desktop identity'):
            track_desktop(entry, 'pending', dict(old, start='reused'))
        with self.assertRaisesRegex(RuntimeError, 'desktop identity'):
            track_desktop(entry, 'restarted', old)
        track_desktop(entry, 'restarted', {'pid': 2, 'start': 'second'})
        obs['desktop_pids'] = [2]
        observe(self.ops, 'restarted', {})
        with self.assertRaisesRegex(RuntimeError, 'local supervisor'):
            observe(self.ops, 'local', {})

    def start_override(self, readings):
        """Launch the old app with the override. Its log gives `readings` in turn, then repeats the last one.

        The clock moves only when the wait pauses, so a test decides how long the app takes without sleeping.
        """
        self.ops.task['pass_id'] = UPDATER
        self.ops.context.update(update_path='override')
        self.settings.parent.mkdir(parents=True)
        self.settings.write_text('{"install_updates_automatically":false}')
        running = dict(self.ops.version.return_value, desktop_pids=[2], running_versions=['1.0.0'])
        operations = chain(['launch_override'], repeat('update_logs'))
        logs = chain(readings, repeat(readings[-1]))
        now = [0]

        def perform(name):
            """One launch, then nothing but readings of its log."""
            self.assertEqual(name, next(operations))
            return {'running': running} if name == 'launch_override' else next(logs)

        def pause(seconds):
            """Advance the injected clock."""
            now[0] += seconds

        self.ops.perform.side_effect = perform
        self.facts = {}
        observe(self.ops, 'override', self.facts, clock=lambda: now[0], pause=pause)

    def test_override_waits_for_a_late_startup_line(self):
        """The app is up before its updater writes the line, so an early look must not fail the trial."""
        line = 'updater: FARHELM_DESKTOP_UPDATE_LATEST override is active'
        self.start_override([{'available': False, 'reason': 'launch log has not appeared yet'},
                             {'available': True, 'lines': []}, {'available': True, 'lines': [line]}])
        self.assertEqual(self.facts['logs']['lines'], [line])
        self.assertEqual(self.facts['wait_seconds'], 2)

    def test_missing_override_line_fails_at_the_deadline(self):
        """An app that never got the override still fails, later than its 30-second login lookup can last."""
        last = {'available': True, 'lines': ['updater: active for bundle']}
        with self.assertRaisesRegex(RuntimeError, 'missing override startup announcement'):
            self.start_override([last])
        self.assertEqual(self.facts['logs'], last)
        self.assertEqual(self.facts['wait_seconds'], 60)

    def test_only_a_bonus_restart_waits_for_the_supervisor(self):
        """A bonus upgrade checks survival right after the restart. A P0 pair has to reach its Update action."""
        state = {'trial_desktop': {'pid': 1, 'start': 'old'}}
        for pair, expected in [('upgrade-v1.0.0', True), (INSTALLER, False), (UPDATER, False)]:
            with (self.subTest(pair=pair), patch.object(commands, 'observe'),
                  patch.object(commands, 'desktop', return_value={'pid': 2, 'start': 'new'}),
                  patch.object(commands, 'wait_running') as wait):
                self.ops.task['pass_id'] = pair
                commands.gate(self.ops, dict(state), 'restarted', {'versions': {}})
                self.assertIs(wait.call_args.kwargs['supervisor'], expected)
                self.assertEqual(wait.call_args.kwargs['previous_pids'], [1])

    def test_start_time_reads_like_the_monitor(self):
        """The host compares the gate's start time with the monitor's as text.

        A guest's time zone or a truncated line must not make one process look like two, so both calls to `ps` get
        the same environment, nothing inherited, and full width.
        """
        stamp = 'Wed Jan  7 12:00:00 2026'
        program = self.ops.home / 'Applications/Farhelm.app/Contents/MacOS/farhelm-desktop'
        self.ops.command.return_value = {'stdout': f'{stamp} {program}\n'}
        gate = commands.desktop(self.ops, {'desktop_pids': [10]})
        run = Mock(return_value=subprocess.CompletedProcess([], 0, f'10 1 {stamp} {program}\n'.encode()))
        sample, = trial_monitor.local(self.ops.home, run)['desktop']
        self.assertEqual(gate, {'pid': sample['pid'], 'start': sample['started']})
        for call in (self.ops.command.call_args, run.call_args):
            self.assertEqual(call.kwargs['env'], {'LC_ALL': 'C', 'TZ': 'UTC'})
            self.assertIn('ww', call.args[0][1])

    def test_override_removal_needs_distinguishable_default(self):
        """Promotion during discovery means the endpoint cannot disprove a leaked override."""
        self.ops.task['pass_id'] = UPDATER
        self.ops.context.update(update_path='override', latest_at_selection='v1.0.0')
        self.ops.version.return_value.update(desktop_pids=[2], installed='1.1.0', bundle='1.1.0',
                                             cli={'stdout': 'farhelm 1.1.0'})
        self.ops.perform.return_value = {'version': 'v1.1.0'}
        with self.assertRaisesRegex(RuntimeError, 'public default changed'):
            observe(self.ops, 'restarted', {})

    def test_agent_requires_a_new_session_on_the_right_host(self):
        """A P0 turn needs a new row. Capturing its conversation for resume is a separate test."""
        self.ops.version.return_value.update(desktop_pids=[2], installed='1.1.0', bundle='1.1.0',
                                             running_versions=['1.1.0'], cli={'stdout': 'farhelm 1.1.0'})
        rows = []
        self.ops.perform.return_value = {'supervisor.db': {'sessions': rows}}
        observe(self.ops, 'remote', {})
        self.ops.perform.assert_called_with('remote_inspect_state')
        with self.assertRaisesRegex(RuntimeError, 'new session'):
            observe(self.ops, 'remote-agent', {})
        rows.append({'id': 'new'})
        with self.assertRaisesRegex(RuntimeError, 'unexpected session'):
            observe(self.ops, 'remote', {})
        observe(self.ops, 'remote-agent', {})

    def test_isolated_guest_import(self):
        """The guest only gets staged files. A local host-only import would break all commands."""
        root = self.ops.home / 'stage'
        root.mkdir()
        for name in STAGED_FILES:
            shutil.copyfile(Path(__file__).with_name(name), root / name)
        code = """import sys
sys.path.insert(0, sys.argv[1])
import trial_commands, trial_monitor
from update_path import update_path
print(update_path('v1.1.0', 'v1.1.0', False))
"""
        output = subprocess.check_output([sys.executable, '-I', '-B', '-c', code, str(root)], timeout=10)
        self.assertEqual(output.strip(), b'ordinary')

    def test_install_rechecks_original_receipt(self):
        """Replacing even the verification file cannot bless edited installer bytes."""
        self.verified(self.old, "v1.0.0")
        report = json.loads((self.old / 'verification.json').read_text())
        state = {'steps': [{'facts': {'previous': report}}]}
        commands.install(self.ops, state, False)
        self.ops.command.assert_called_once()
        changed = b'another installer'
        (self.old / 'install.sh').write_bytes(changed)
        (self.old / 'verification.json').write_text(json.dumps(
            dict(report, installer_sha256=hashlib.sha256(changed).hexdigest())))
        with self.assertRaisesRegex(RuntimeError, 'verification changed'):
            commands.install(self.ops, state, False)
        self.ops.command.assert_called_once()

    def test_service_pid_rechecked(self):
        """The running service must still own the executable whose version the probe checked."""
        value = {'stdout': json.dumps([dict(stdout='farhelm 1.1.0'),
                                       dict(stdout='MainPID=42\nActiveState=active\nSubState=running')])}
        self.ops.ssh.return_value = {'stdout': '42'}
        self.assertEqual(commands.service(self.ops, value)['pid'], 42)
        self.assertIn('/proc/42/exe', self.ops.ssh.call_args.args[0])
        self.ops.ssh.return_value = {'stdout': '43'}
        with self.assertRaisesRegex(RuntimeError, 'changed during'):
            commands.service(self.ops, value)

    def test_service_settling(self):
        """An old executable may outlive replacement on disk. Wait only for a bounded handover."""
        value = {'stdout': json.dumps([dict(stdout='farhelm 1.1.0'),
                                       dict(stdout='MainPID=42\nActiveState=active\nSubState=running')])}
        facts = {'remote': value, 'versions': {}}
        desktop = dict(pid=1, start='first')
        with (patch.object(commands, 'observe'), patch.object(commands, 'desktop', return_value=desktop),
              patch.object(commands.time, 'sleep') as sleep, patch.object(commands.time, 'monotonic') as clock):
            clock.side_effect = [0, 1, 1, 2, 0, 61]
            self.ops.ssh.side_effect = [{'stdout': 'replacing'}, {'stdout': '42'}, {'stdout': 'replacing'}]
            commands.gate(self.ops, {'trial_desktop': desktop}, 'remote', facts)
            self.assertEqual(facts['remote']['pid'], 42)
            with self.assertRaises(commands.Settling):
                commands.gate(self.ops, {}, 'remote', {'remote': value})
            sleep.assert_called_once_with(1)

    def test_missing_sequence(self):
        """Export must not manufacture a clean history after a staged installer might have run."""
        task = dict(run_id='r', pass_id=FRESH, task_id='t', issued=True,
                    context={'pass_directory': str(self.ops.home)})
        with self.assertRaisesRegex(RuntimeError, 'lost guest action history'):
            commands.transfer(task, 'export')
        self.assertFalse((self.ops.home / 'closed').exists())

    def test_staging_that_ran_nothing(self):
        """Only an assignment nobody received, whose staging ran no action, can close with an empty history.

        For an issued one a missing directory means the evidence is lost. Once staging took its lock, its own record
        holds what happened. An empty answer would hide either.
        """
        def bootstrap(home, context, action, issued):
            """Run the command that Tart sends, with a temporary home."""
            task = dict(run_id='r' * 12, pass_id=FRESH, task_id='t', issued=issued, context=context)
            return subprocess.run([sys.executable, '-B', '-c', BOOTSTRAP], capture_output=True, timeout=10,
                                  input=json.dumps(dict(task=task, action=action)).encode(), env={'HOME': str(home)})

        for name, context in (('trial-' + 'r' * 12, {}), ('skydive-t', {'skydive': ['install']})):
            for action in ('export', 'inspect'):
                with self.subTest(name=name, action=action), tempfile.TemporaryDirectory() as home:
                    empty = dict(run_id='r' * 12, pass_id=FRESH, task_id='t', action=action, ok=True, steps=[],
                                 monitor=dict(healthy=False, events=[], gaps=[]))
                    self.assertEqual(json.loads(bootstrap(home, context, action, False).stdout), empty)
                    lost = bootstrap(home, context, action, True)
                    self.assertNotEqual(lost.returncode, 0)
                    self.assertIn(b'FileNotFoundError', lost.stderr)
                    # A full disk can stop the copy halfway.
                    root = Path(home) / name
                    root.mkdir()
                    (root / 'trial_guest.py').write_text('def guest(p):\n    return "asked the guest"\n')
                    self.assertEqual(json.loads(bootstrap(home, context, action, False).stdout), empty)
                    (root / 'sequence.lock').touch()
                    self.assertEqual(json.loads(bootstrap(home, context, action, False).stdout), 'asked the guest')

    def test_failure_reasons(self):
        """Preserve actionable public-default refusals without leaking arbitrary command errors."""
        reason = 'public default changed beyond this candidate; inspect and replan'
        self.assertIn(reason, commands.failure('select-update', ValueError(reason)))
        self.assertNotIn('secret', commands.failure('launch', RuntimeError('secret')))

    def test_launch_requires_configured_codex_and_live_child(self):
        """A shell can create a session and show text, so check both launch and process."""
        self.ops.task['settings'] = {'model': 'model'}
        facts = {'sessions': [{'id': 'new', 'generation': 0}]}
        self.ops.ssh.return_value = {'stdout': json.dumps(['new', True, 'command', None, None])}
        with self.assertRaisesRegex(RuntimeError, 'unexpected agent'):
            commands.agent(self.ops, 'remote', facts)
        self.ops.ssh.return_value = {'stdout': json.dumps(['new', True, 'agent', 'codex', 'model'])}
        self.ops.sample_hosts.return_value = ([{'children': []}], 0)
        with self.assertRaisesRegex(RuntimeError, 'live terminal'):
            commands.agent(self.ops, 'remote', facts)
        self.ops.sample_hosts.return_value = ([{'children': [{'pid': 3, 'start': 'abc'}]}], 0)
        commands.agent(self.ops, 'remote', facts)
        self.assertEqual(facts['hosts'][0]['children'][0]['pid'], 3)

    def test_pending_needs_actual_installation_log(self):
        """Even with the candidate on disk, the updater may have skipped installing it."""
        self.ops.context.update(update_path='override')
        self.settings.parent.mkdir(parents=True)
        self.settings.write_text('{"install_updates_automatically":false}')
        self.ops.version.return_value.update(desktop_pids=[1], installed='1.1.0', bundle='1.1.0',
                                             running_versions=['1.0.0'], cli={'stdout': 'farhelm 1.1.0'})
        for pair in (UPDATER, 'upgrade-v1.0.0'):
            self.ops.task['pass_id'] = pair
            for line in ('updater: active for bundle',
                         'updater: 1.0.0 is installed; a restart finishes the update',
                         'updater: 1.1.0 is installed',
                         'updater: 1.1.0 is installed and waits for a restart; not installing 1.2.0'):
                with self.subTest(pair=pair, line=line):
                    self.ops.perform.return_value = {'lines': [line]}
                    with self.assertRaisesRegex(RuntimeError, 'updater activity'):
                        observe(self.ops, 'pending', {})
            for tag in ('1.1.0', 'v1.1.0'):
                with self.subTest(pair=pair, tag=tag):
                    line = f'INFO updater: {tag} is installed; a restart finishes the update'
                    self.ops.perform.return_value = {'lines': [line]}
                    facts = {}
                    observe(self.ops, 'pending', facts)
                    self.assertTrue(facts['updater_installed'])

    def test_interrupted_group_cannot_replay(self):
        """A killed installer must leave intent on disk before any possible side effect."""
        root = self.ops.home
        state = dict(task=dict(pass_id=INSTALLER, context={'update_path': 'manual'}),
                     steps=[dict(action='stage', ok=True)])
        with patch.object(commands, 'operations', return_value=self.ops), patch.object(
                commands, 'gate', side_effect=KeyboardInterrupt) as gate:
            with self.assertRaisesRegex(RuntimeError, 'sequence'):
                commands.advance(root, state, 'upgrade')
            gate.assert_not_called()
            with self.assertRaises(KeyboardInterrupt):
                commands.advance(root, state, 'install')
            saved = json.loads((root / 'sequence.json').read_text())
            self.assertEqual(saved['in_flight'], 'installed')
            with self.assertRaisesRegex(RuntimeError, 'uncertain'):
                commands.advance(root, saved, 'install')
            gate.assert_called_once()

    def test_export_freezes_partial_failure(self):
        """Lost transfer can re-fetch the same evidence and never restart a failed launch."""
        task = dict(run_id='r', pass_id=FRESH, task_id='t', settings={},
                    context=dict(self.ops.context, pass_directory=str(self.ops.home), ssh={},
                                 previous_commit='abc', old_supports_override=False))
        state = dict(task=task, steps=[dict(action='stage', ok=True)])
        with patch.object(commands, 'operations', return_value=self.ops), patch.object(
                commands, 'gate', side_effect=[None, RuntimeError('private error')]), patch(
                'trial_monitor.finish', return_value={'events': []}) as finish:
            commands.advance(self.ops.home, state, 'install')
            self.assertEqual([step['ok'] for step in state['steps']], [True, True, False])
            self.assertNotIn('private error', json.dumps(state))
            with self.assertRaisesRegex(RuntimeError, 'binding'):
                commands.transfer(dict(task, task_id='stale'), 'export')
            finish.assert_not_called()
            result = commands.transfer(task, 'export')
            self.assertEqual(result['steps'], state['steps'])
            self.assertEqual(result, commands.transfer(task, 'export'))
            finish.assert_called_once()
