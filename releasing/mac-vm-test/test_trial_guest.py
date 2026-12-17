"""Offline evidence for the boundary between guest inspection and manual input."""

import hashlib
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import Mock, patch

from trial_guest import FRESH, INSTALLER, UPDATER, install_command, observe, track_desktop


class TrialGuestTests(unittest.TestCase):
    """Use a fictional guest home and explicit version samples. No process runs."""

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
        (self.ops.work / 'fixture-clean.json').write_text('{}')
        with patch('fixture_probe.require_clean_pair') as verify:
            command = observe(self.ops, 'stage', {})
        verify.assert_called_once_with({})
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

    def test_restart_checks_desktop_before_supervisor(self):
        """A changed CLI is no restart. A new app can return before supervisor handover."""
        obs = dict(desktop_pids=[1], installed='1.1.0', bundle='1.1.0', cli={'stdout': 'farhelm 1.1.0'},
                   running_versions=['1.0.0'])
        self.ops.version.return_value = obs
        entry = {'trial_desktop': [1]}
        for action, pid, expected in [('pending', 2, False), ('pending', 1, True),
                                      ('restarted', 1, False), ('restarted', 2, True)]:
            obs['desktop_pids'] = [pid]
            record = dict(ok=True, observations=dict(versions=obs))
            track_desktop(entry, action, record)
            self.assertEqual(record['ok'], expected)
        observe(self.ops, 'restarted', {})
        with self.assertRaisesRegex(RuntimeError, 'local supervisor'):
            observe(self.ops, 'local', {})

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
        self.ops.sample_sessions.return_value = []
        observe(self.ops, 'remote', {})
        self.ops.sample_sessions.assert_called_once_with('remote')
        with self.assertRaisesRegex(RuntimeError, 'new session'):
            observe(self.ops, 'remote-agent', {})
        self.ops.sample_sessions.return_value = [{'id': 'new'}]
        with self.assertRaisesRegex(RuntimeError, 'unexpected session'):
            observe(self.ops, 'remote', {})
        observe(self.ops, 'remote-agent', {})
