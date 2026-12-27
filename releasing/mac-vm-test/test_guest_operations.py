"""Inject command and provider failures at the managed UI/command boundary.

These tests establish ordering, durable handoffs and evidence ownership. The
fake native provider is deliberately not a Farhelm acceptance observation.
"""

import calendar
import contextlib
import hashlib
import io
import json
import os
import plistlib
from pathlib import Path
import select
import sqlite3
import subprocess
import sys
import tempfile
import time
import types
import unittest
from unittest import mock

from guest_operations import (ObservationNotReady, Operations, installer_environment, parse_mac_processes, remote_host_payload,
                              remote_host_snapshot, remote_mac_host_payload, run_fixed, select_hosts, serve, write_json)
from guest_tester import managed_result, native_args, prompt, TesterError, validate_observation
from checkpoint_contract import (REMOTE_MAC_PASS, EffectFailure, available_operations, require_old_session,
                                 required_operations, require_remote_host_effect, turn_timeout)
from guest_workflow import managed_instructions
from test_guest_tester import task
from test_window_geometry import observation


class ManagedOperationsTests(unittest.TestCase):
    """Keep failure handling and file ownership independent of model cooperation."""

    def setUp(self):
        """Own separate pass and attempt paths without changing the process environment."""
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.pass_dir = self.root / 'pass'
        self.pass_dir.mkdir()
        self.value = task()
        self.value['context'] = {'managed_operations': True, 'pass_directory': str(self.pass_dir),
            'source_checkout': str(self.pass_dir / 'source'), 'signed_inputs': str(self.pass_dir / 'signed'),
            'previous': 'v0.29.0', 'candidate': 'v0.30.0', 'ssh': {'alias': 'fixture-peer'},
            # The receipt handoff reads only prerequisites, so the fictional
            # checkpoints these tests hand receipts between are declared in order.
            'check_contracts': {key: {'priority': 'P0'} for key in ('check', 'update-discovery', 'update-relaunch',
                                                                    'later')}}
        self.output = self.pass_dir / 'attempt/output'
        (self.output / 'work').mkdir(parents=True)

    def operations(self, value=None, output=None, runner=None):
        """Use explicit fixture paths and optionally inject the fixed command boundary."""
        kwargs = {} if runner is None else {'runner': runner}
        return Operations(value or self.value, output or self.output, home=self.root / 'guest-home', **kwargs)

    def test_remote_menu_effects_distinguish_remove_from_uninstall(self):
        """An empty fixture or missing data cannot pass either menu check.

Remove must preserve the live supervisor and installed resources, whereas
Uninstall must remove them. Both retain the database, so swapped menu actions
or a destructive cleanup cannot be accepted from a model's success claim.
Remove closes its SSH connection, so the remote stdio proxy may exit while
the supervisor and terminal hosts keep running. Uninstall still counts it.
"""
        before = {'service': {'LoadState': 'loaded', 'ActiveState': 'active', 'SubState': 'running', 'MainPID': '71'},
                  'lib_present': True, 'unit_present': True, 'binary_sha256': 'binary', 'unit_sha256': 'unit',
                  'data_present': True, 'database_present': True, 'farhelm_pids': [71, 80],
                  'session_ids': ['session-a', 'session-b']}
        uninstalled = dict(before, service={'LoadState': 'not-found', 'ActiveState': 'inactive',
                                           'SubState': 'dead', 'MainPID': '0'}, lib_present=False,
                           unit_present=False, binary_sha256=None, unit_sha256=None, farhelm_pids=[])
        # Kept data is the same data: an emptied, replaced or unreadable
        # database fails even though the file is still there, and that is the
        # product's failure (EffectFailure), not the harness's.
        for ids in ([], ['other-session'], None):
            with self.subTest(after_ids=ids), self.assertRaisesRegex(EffectFailure, 'lost the retained'):
                require_remote_host_effect('remote-host-uninstall', before, dict(uninstalled, session_ids=ids))
        # Uninstall is complete only with nothing of Farhelm's left running: a
        # surviving terminal host fails it even with every file gone.
        with self.assertRaisesRegex(EffectFailure, 'terminal hosts running'):
            require_remote_host_effect('remote-host-uninstall', before, dict(uninstalled, farhelm_pids=[80]))
        with self.assertRaisesRegex(EffectFailure, 'Remove changed'):
            require_remote_host_effect('remote-host-remove', before, dict(before, farhelm_pids=[71]))
        # A failed premise (the scan did not see the supervisor, or the
        # starting database was unreadable) is the harness's: not an
        # EffectFailure.
        for label, start in (('supervisor unseen', dict(before, farhelm_pids=[80])),
                             ('unreadable start', dict(before, session_ids=None))):
            for check in ('remote-host-remove', 'remote-host-uninstall'):
                with self.subTest(premise=label, check=check):
                    with self.assertRaisesRegex(RuntimeError, 'provisioned running') as caught:
                        require_remote_host_effect(check, start, uninstalled)
                    self.assertNotIsInstance(caught.exception, EffectFailure)
        require_remote_host_effect('remote-host-remove', before, before)
        require_remote_host_effect('remote-host-uninstall', before, uninstalled)
        connected = dict(before, farhelm_pids=[71, 80, 81], stdio_proxy_pids=[81])
        disconnected = dict(before, stdio_proxy_pids=[])
        require_remote_host_effect('remote-host-remove', connected, disconnected)
        with self.assertRaisesRegex(EffectFailure, 'Remove changed'):
            require_remote_host_effect('remote-host-remove', connected, dict(disconnected, farhelm_pids=[71]))
        with self.assertRaisesRegex(EffectFailure, 'terminal hosts running'):
            require_remote_host_effect('remote-host-uninstall', connected,
                                       dict(uninstalled, farhelm_pids=[81], stdio_proxy_pids=[81]))
        for check, after in (('remote-host-remove', uninstalled), ('remote-host-uninstall', before)):
            with self.subTest(swapped=check), self.assertRaises(RuntimeError):
                require_remote_host_effect(check, before, after)
        for check, after in (('remote-host-remove', before), ('remote-host-uninstall', uninstalled)):
            for key in ('data_present', 'database_present'):
                with self.subTest(check=check, lost=key), self.assertRaises(RuntimeError):
                    require_remote_host_effect(check, before, dict(after, **{key: False}))
            with self.subTest(empty_start=check), self.assertRaises(RuntimeError):
                require_remote_host_effect(check, uninstalled, after)
        for key, value in (('MainPID', '72'), ('ActiveState', 'inactive')):
            with self.subTest(changed_service=key), self.assertRaises(RuntimeError):
                require_remote_host_effect('remote-host-remove', before,
                                          dict(before, service=dict(before['service'], **{key: value})))

    def test_remote_snapshot_requires_manager_and_records_files_independently(self):
        """A disconnected user bus cannot masquerade as a successful uninstall.

Read real fixture files with the production probe, executed from the exact
source text shipped to the peer; only systemctl is injected. Missing units may
return exit 1, but only a positive manager probe and explicit
not-found/inactive properties make that an acceptable absence observation.

The fixture home is reached through a symlink while the fictional procfs
reports resolved executable paths, as the kernel does. The process scan counts
the supervisor, a terminal host whose binary was already deleted and an SSH
proxy. Only the exact proxy invocation gets a role in the receipt. Unrelated
processes, unreadable links and non-process entries are skipped. A proxy that
exits while its command line is read cannot become an unexplained leftover. A damaged
database reads as no session ids rather than failing.
"""
        real_home = self.root / 'remote-home-real'
        home = self.root / 'remote-home'
        home.symlink_to(real_home)
        for path, data in (('.local/lib/farhelm/farhelm', b'binary'),
                           ('.config/systemd/user/farhelm-supervisor.service', b'unit')):
            file = real_home / path
            file.parent.mkdir(parents=True, exist_ok=True)
            file.write_bytes(data)
        (real_home / '.local/state/farhelm').mkdir(parents=True)
        with contextlib.closing(sqlite3.connect(real_home / '.local/state/farhelm/supervisor.db')) as connection, connection:
            connection.execute('CREATE TABLE sessions (id TEXT, token TEXT)')
            connection.executemany('INSERT INTO sessions VALUES (?, ?)', [('session-b', 'x'), ('session-a', 'y')])
        proc = self.root / 'proc'
        lib = real_home.resolve() / '.local/lib/farhelm'
        for name, target in (('71', lib / 'farhelm'), ('80', str(lib / 'farhelm') + ' (deleted)'),
                             ('81', lib / 'farhelm'), ('82', lib / 'farhelm'),
                             ('90', '/usr/bin/sleep'), ('95', None), ('self', lib / 'farhelm')):
            (proc / name).mkdir(parents=True)
            if target is not None:
                (proc / name / 'exe').symlink_to(target)
        (proc / '80' / 'cmdline').write_bytes(b'farhelm\0internal\0stdio-like\0')
        (proc / '81' / 'cmdline').write_bytes(b'farhelm\0internal\0stdio\0--state-dir\0/private\0')
        namespace = {}
        exec(compile(remote_host_payload(), 'remote-host-payload', 'exec'), namespace)
        shipped = namespace['remote_host_snapshot']
        loaded = b'LoadState=loaded\nActiveState=active\nSubState=running\nMainPID=71\n'
        def reply(code, output):
            """Expose exactly the subprocess text mode used by the Linux probe."""
            return subprocess.CompletedProcess([], code, output.decode(), '')
        open_path = Path.open
        exiting_proxy = proc / '82'
        command_line = exiting_proxy / 'cmdline'
        command_line.write_bytes(b'farhelm\0internal\0stdio\0')
        def open_during_exit(path, *args, **kwargs):
            """Remove only the owned proxy after the probe has found its executable."""
            if path == command_line:
                (exiting_proxy / 'exe').unlink()
                command_line.unlink()
            return open_path(path, *args, **kwargs)
        with (mock.patch('subprocess.run', side_effect=[reply(0, b'255\n'), reply(0, loaded)]),
              mock.patch.object(Path, 'open', open_during_exit)):
            snapshot = shipped(home, proc)
        self.assertFalse(command_line.exists(), 'the proxy disappeared during the scan')
        self.assertEqual(snapshot['binary_sha256'], hashlib.sha256(b'binary').hexdigest())
        self.assertEqual(snapshot['unit_sha256'], hashlib.sha256(b'unit').hexdigest())
        self.assertTrue(snapshot['database_present'])
        self.assertEqual(snapshot['farhelm_pids'], [71, 80, 81])
        self.assertEqual(snapshot['stdio_proxy_pids'], [81])
        self.assertEqual(snapshot['session_ids'], ['session-a', 'session-b'])
        # A link that cannot be read (here a directory, as for a process whose
        # link the kernel will not show this user) is skipped.
        (proc / '97' / 'exe').mkdir(parents=True)
        with mock.patch('subprocess.run', side_effect=[reply(0, b'255\n'), reply(0, loaded)]):
            self.assertEqual(shipped(home, proc)['farhelm_pids'], [71, 80, 81])
        for damage in (b'', b'not a database'):
            with self.subTest(damage=damage):
                (real_home / '.local/state/farhelm/supervisor.db').write_bytes(damage)
                with mock.patch('subprocess.run', side_effect=[reply(0, b'255\n'), reply(0, loaded)]):
                    self.assertIsNone(shipped(home, proc)['session_ids'])
        with mock.patch('guest_operations.subprocess.run', return_value=reply(1, b'')) as runner:
            with self.assertRaisesRegex(RuntimeError, 'user manager'):
                remote_host_snapshot(home, proc)
            self.assertEqual(runner.call_count, 1)
        missing = b'LoadState=not-found\nActiveState=inactive\nSubState=dead\nMainPID=0\n'
        with mock.patch('guest_operations.subprocess.run', side_effect=[reply(0, b'255\n'), reply(1, missing)]):
            self.assertEqual(remote_host_snapshot(home, proc)['service']['LoadState'], 'not-found')
        with mock.patch('guest_operations.subprocess.run', side_effect=[reply(0, b'255\n'), reply(1, loaded)]):
            with self.assertRaisesRegex(RuntimeError, 'service observation'):
                remote_host_snapshot(home, proc)

    def test_remote_menu_snapshots_are_ordered_and_before_cannot_be_replaced(self):
        """A late or overwritten baseline must not hide an earlier destructive menu action."""
        self.value['check_id'] = 'remote-host-remove'
        operations = self.operations()
        with self.assertRaisesRegex(RuntimeError, 'required first'):
            operations.perform('remote_host_after')
        before = {'service': {'ActiveState': 'active', 'SubState': 'running', 'MainPID': '71'},
                  'lib_present': True, 'unit_present': True, 'binary_sha256': 'binary', 'unit_sha256': 'unit',
                  'data_present': True, 'database_present': True, 'farhelm_pids': [71], 'session_ids': ['session-a']}
        with mock.patch.object(operations, 'ssh', return_value={'stdout': json.dumps(before)}) as ssh:
            operations.dispatch('remote_host_before')
            operations.dispatch('remote_host_after')
            self.assertIn('def remote_host_snapshot', ssh.call_args.args[0])
            with self.assertRaisesRegex(RuntimeError, 'already retained'):
                operations.dispatch('remote_host_before')
        self.assertNotIn('remote_host_before', available_operations('remote-supervisor-agent', 'p0-installer-upgrade', 'manual'))

    def test_remote_mac_uninstall_uses_launchd_paths_processes_and_retained_session_ids(self):
        """Exercise the source shipped over SSH with real files and independent launchd and ps responses."""
        home = self.root / 'guest-home'
        binary = home / '.local/lib/farhelm/farhelm'
        plist = home / 'Library/LaunchAgents/io.farhelm.supervisor.plist'
        database = home / '.local/state/farhelm/supervisor.db'
        for path in (binary, plist, database):
            path.parent.mkdir(parents=True)
        binary.write_bytes(b'fixture binary')
        plist.write_bytes(b'fixture launchd job')
        with contextlib.closing(sqlite3.connect(database)) as connection, connection:
            connection.execute('CREATE TABLE sessions (id TEXT PRIMARY KEY)')
            connection.execute('INSERT INTO sessions VALUES (?)', ('fixture-session',))
        namespace = {}
        exec(compile(remote_mac_host_payload(), 'remote-mac-host-payload', 'exec'), namespace)
        snapshot = namespace['remote_mac_host_snapshot']
        missing = 'Bad request.\nCould not find service "io.farhelm.supervisor" in domain for uid: 501\n'
        domain = ['/bin/launchctl', 'print', 'user/501']
        job = ['/bin/launchctl', 'print', 'user/501/io.farhelm.supervisor']
        processes = ['/bin/ps', '-ww', '-axo', 'pid=,comm=']

        def reply(status, stdout='', stderr=''):
            """Keep unavailable, absent and running substrate states independently observable."""
            return subprocess.CompletedProcess([], status, stdout, stderr)

        observed = mock.Mock(side_effect=[reply(0, 'domain'),
            reply(0, 'user/501/io.farhelm.supervisor = {\n\tstate = running\n\tpid = 71\n}\n'),
            reply(0, f' 71  {binary}\n\t80\t{binary}\n 90  /bin/sh\n')])
        before = snapshot(home, observed, uid=501)
        self.assertEqual([call.args[0] for call in observed.call_args_list], [domain, job, processes])
        self.assertEqual(before['farhelm_pids'], [71, 80])
        self.assertEqual(before['session_ids'], ['fixture-session'])

        binary.unlink()
        binary.parent.rmdir()
        plist.unlink()
        absent = mock.Mock(side_effect=[reply(0, 'domain'), reply(113, stderr=missing), reply(0, '90 /bin/sh\n')])
        after = snapshot(home, absent, uid=501)
        require_remote_host_effect('remote-host-uninstall', before, after, REMOTE_MAC_PASS)
        for changes in ({'unit_present': True}, {'farhelm_pids': [80]}, {'session_ids': []},
                        {'service': dict(after['service'], loaded=True)}):
            with self.subTest(changes=changes), self.assertRaises(EffectFailure):
                require_remote_host_effect('remote-host-uninstall', before, dict(after, **changes), REMOTE_MAC_PASS)
        with self.assertRaisesRegex(RuntimeError, 'provisioned running') as failure:
            require_remote_host_effect('remote-host-uninstall', dict(before, session_ids=[]), after, REMOTE_MAC_PASS)
        self.assertNotIsInstance(failure.exception, EffectFailure)
        with self.assertRaisesRegex(RuntimeError, 'job state is unavailable'):
            snapshot(home, mock.Mock(side_effect=[reply(0, 'domain'), reply(113, stderr='Permission denied\n')]), uid=501)

    def test_linux_preflight_runs_the_catalog_probe_on_the_peer(self):
        """The Mac's own relay cannot establish Linux readiness. Send the probe to the pinned peer."""
        self.value['check_id'] = 'native-preflight'
        operations = self.operations()
        receipt = {'stdout': '{"relay_catalog":true}'}
        with mock.patch.object(operations, 'command', side_effect=[{'stdout': '1'}, {}, receipt]) as calls:
            self.assertEqual(operations.perform('prerequisites')['linux'], receipt)
        peer = calls.call_args
        self.assertEqual(peer.args[0][-3:], ['fixture-peer', '/usr/bin/python3', '-'])
        source = peer.kwargs['data']
        self.assertTrue(source.endswith(b'\nlinux_probe()\n'))
        compile(source, '<peer>', 'exec')

    def test_remote_mac_uses_prepared_ssh_python_without_linux_preflight(self):
        """A headless Mac peer needs neither Codex credentials nor Linux-only process or Finder probes."""
        self.value['pass_id'] = REMOTE_MAC_PASS
        self.value['check_id'] = 'native-preflight'
        operations = self.operations()
        with mock.patch.object(operations, 'command', side_effect=[{'stdout': '1\n'}, {'stdout': 'fixture codex'}]) as calls:
            self.assertEqual(set(operations.perform('prerequisites')), {'virtualized_mac', 'mac_cli'})
            self.assertEqual([call.args[0][0] for call in calls.call_args_list],
                             ['/usr/sbin/sysctl', self.value['settings']['codex']])
        with mock.patch.object(operations, 'command') as invoke:
            operations.ssh('print("fixture")')
            self.assertEqual(invoke.call_args.args[0][-2:], [self.value['settings']['python'], '-'])
        self.assertNotIn('remote_terminal_hosts', available_operations('remote-host-uninstall', REMOTE_MAC_PASS, None))
        self.assertEqual(required_operations('native-preflight', REMOTE_MAC_PASS, None), {'prerequisites'})

    def test_remote_mac_rejects_an_empty_database_before_uninstall(self):
        """An unseeded baseline must close the command gate before the native action."""
        self.value['pass_id'] = REMOTE_MAC_PASS
        self.value['check_id'] = 'remote-host-uninstall'
        operations = self.operations()
        before = {'service': {'kind': 'launchd', 'loaded': True, 'state': 'running', 'pid': 71},
                  'lib_present': True, 'unit_present': True, 'binary_sha256': 'binary', 'unit_sha256': 'unit',
                  'data_present': True, 'database_present': True, 'farhelm_pids': [71], 'session_ids': []}
        with mock.patch.object(operations, 'ssh', return_value={'stdout': json.dumps(before)}):
            with self.assertRaisesRegex(RuntimeError, 'provisioned running host'):
                operations.dispatch('remote_host_before')
        self.assertNotIn('remote_host_before', operations.completed)
        self.assertTrue((self.output / 'managed-failure.json').is_file())

    def test_remote_menu_pass_requires_independent_effect_receipts(self):
        """Native success text alone cannot waive the SSH before/after acceptance contract."""
        for check in ('remote-host-remove', 'remote-host-uninstall'):
            with self.subTest(check=check):
                self.value['check_id'] = check
                self.value['pass_id'] = 'p0-installer-upgrade'
                write_json(self.output / 'managed-operations.json', {
                    'completed': sorted(required_operations(check, 'p0-installer-upgrade', 'manual') - {'remote_host_after'}),
                    'observations': {}, 'receipts': [], 'continuity': None}, replace=True)
                with self.assertRaisesRegex(TesterError, 'omitted operations: remote_host_after'):
                    managed_result(self.value, self.output, {'status': 'pass', 'detail': 'Native success claim'})
                self.assertIn('Remove' if check.endswith('remove') else 'Uninstall',
                              managed_instructions(check, 'p0-installer-upgrade', 'manual'))

    def test_snapshots_that_contradict_a_menu_pass_import_as_a_product_failure(self):
        """Lost data or a surviving terminal host is what the Uninstall did, so it fails the release, not the harness.

A pass claim whose independent snapshots contradict it from a valid start is
imported as fail; one whose starting premise failed stays a harness error.
"""
        self.value.update(check_id='remote-host-uninstall', pass_id='p0-installer-upgrade')
        before = {'service': {'LoadState': 'loaded', 'ActiveState': 'active', 'SubState': 'running', 'MainPID': '71'},
                  'lib_present': True, 'unit_present': True, 'binary_sha256': 'binary', 'unit_sha256': 'unit',
                  'data_present': True, 'database_present': True, 'farhelm_pids': [71],
                  'session_ids': ['session-a']}
        after = dict(before, service={'LoadState': 'not-found', 'ActiveState': 'inactive', 'SubState': 'dead',
                                      'MainPID': '0'}, lib_present=False, unit_present=False, binary_sha256=None,
                     unit_sha256=None, farhelm_pids=[], session_ids=None)
        def claim(start):
            """Import a pass claim over the given starting snapshot and the damaged after snapshot."""
            write_json(self.output / 'managed-operations.json', {
                'completed': sorted(required_operations('remote-host-uninstall', 'p0-installer-upgrade', 'manual')),
                'receipts': [], 'continuity': None,
                'observations': {'remote_host_before': start, 'remote_host_after': after}}, replace=True)
            return managed_result(self.value, self.output, {'status': 'pass', 'detail': 'Native success claim.'})
        result = claim(before)
        self.assertEqual(result['status'], 'fail')
        self.assertIn('lost the retained data', result['detail'])
        for invalid in ({'farhelm_pids': []}, {'session_ids': []}, {'session_ids': None}):
            with self.subTest(invalid=invalid), self.assertRaisesRegex(TesterError, 'effect premise failed'):
                claim(dict(before, **invalid))

    def test_installer_relaunch_pass_needs_the_owned_restart_to_a_new_app(self):
        """Installed candidate files beside the old, still-running app must not pass as a relaunch.

The installer pair's relaunch no longer requires the candidate supervisor,
which used to imply a new app. The owned restart's transition receipt has to
show a new app process instead, and the final observation must be that app.
"""
        self.value.update(check_id='update-relaunch', pass_id='p0-installer-upgrade')
        self.value['context'].update(update_path='manual')
        versions = {'installed': '0.30.0', 'bundle': '0.30.0', 'desktop_running': True,
                    'running_versions': ['0.29.0'], 'cli': {'stdout': 'farhelm 0.30.0\n'}}
        def attempt(final_pids, transition):
            """Write this attempt's record, with the transition receipt only when given."""
            receipts = []
            if transition is not None:
                write_json(self.output / 'work/managed-001-restart-transition.json', transition, replace=True)
                receipts.append('managed-001-restart-transition.json')
            write_json(self.output / 'managed-operations.json', {
                'completed': ['install_candidate', 'versions'], 'receipts': receipts, 'continuity': None,
                'observations': {'versions': dict(versions, desktop_pids=final_pids)}}, replace=True)
            return managed_result(self.value, self.output, {'status': 'pass', 'detail': 'Fictional relaunch claim'})
        moved = {'before': {'desktop_pids': [101]}, 'after': {'desktop_pids': [202]}}
        self.assertEqual(attempt([202], moved)['status'], 'pass')
        for label, final, transition in (('no restart receipt', [101], None),
                                         ('old app observed last', [101], moved),
                                         ('no new process', [101], {'before': {'desktop_pids': [101]},
                                                                    'after': {'desktop_pids': [101]}})):
            with self.subTest(case=label), self.assertRaisesRegex(TesterError, 'relaunch premise'):
                attempt(final, transition)

    def test_nonpass_observation_imports_without_any_fixed_operation(self):
        """A UI-only failed or unavailable observation is that observation, not a harness failure.

The old app failing to start an old session is seen before any receipt
exists; turning it into an automation failure would stop the installer
pair's remaining P0 checks. A pass still needs its receipts.
"""
        self.value.update(check_id='local-old-session', pass_id='p0-installer-upgrade')
        self.assertFalse((self.output / 'managed-operations.json').exists())
        for status in ('could-not-run', 'fail', 'permission-block'):
            with self.subTest(status=status):
                result = managed_result(self.value, self.output, {'status': status, 'detail': 'UI-only observation'})
                self.assertEqual((result['status'], result['evidence']), (status, []))
        with self.assertRaisesRegex(TesterError, 'no operation receipts'):
            managed_result(self.value, self.output, {'status': 'pass', 'detail': 'Unsupported pass claim'})

    def test_failed_command_blocks_native_call_even_when_client_continues(self):
        """The old failure batched a failed receipt command and a restart; the second must never be forwarded."""
        self.value['check_id'] = 'native-preflight'
        calls = []
        def runner(argv, **kwargs):
            """Fail the first fixed prerequisite command before any dependent UI can run."""
            calls.append(argv)
            return subprocess.CompletedProcess(argv, 1, b'', b'fixture command failure')
        operations = self.operations(runner=runner)
        native = types.SimpleNamespace(stdin=io.StringIO(), stdout=io.StringIO())
        messages = [
            {'jsonrpc': '2.0', 'id': 1, 'method': 'tools/call', 'params': {
                'name': 'brick_action', 'arguments': {'operation': 'prerequisites'}}},
            {'jsonrpc': '2.0', 'id': 2, 'method': 'tools/call', 'params': {
                'name': 'brick_ui', 'arguments': {'target': 'desktop', 'method': 'getState', 'args': []}}}]
        responses = []
        serve(self.value, self.output, native, [json.dumps(row) for row in messages], responses.append, operations)
        self.assertEqual(len(calls), 1)
        self.assertEqual(native.stdin.getvalue(), '')
        self.assertTrue(all(row['result']['isError'] for row in responses))
        self.assertIn('gate is closed', responses[1]['result']['content'][0]['text'])
        self.assertEqual(len(list((self.output / 'work').glob('managed-*-failed-command.json'))), 1)
        self.assertTrue((self.output / 'managed-failure.json').is_file())

    def test_readiness_response_keeps_native_lane_open_without_acceptance_receipt(self):
        """An early read-only sample can be corrected through UI in the same turn.

The response is successful protocol data, so native-event validation does not
mistake it for a provider error. It cannot mark the requested sample completed.
"""
        self.value.update(check_id='old-sessions', pass_id='p0-installer-upgrade')
        operations = self.operations()
        operations.perform = mock.Mock(side_effect=ObservationNotReady('observe the captured old session first'))
        native = types.SimpleNamespace(stdin=io.StringIO(), stdout=io.StringIO(json.dumps({
            'jsonrpc': '2.0', 'id': 2, 'result': {'content': [{'type': 'text', 'text': 'native state'}]}}) + '\n'))
        messages = [
            {'jsonrpc': '2.0', 'id': 1, 'method': 'tools/call', 'params': {
                'name': 'brick_action', 'arguments': {'operation': 'terminal_hosts'}}},
            {'jsonrpc': '2.0', 'id': 2, 'method': 'tools/call', 'params': {
                'name': 'brick_ui', 'arguments': {'target': 'desktop', 'method': 'getState', 'args': []}}}]
        responses = []
        serve(self.value, self.output, native, map(json.dumps, messages), responses.append, operations)
        response = json.loads(responses[0]['result']['content'][0]['text'])
        self.assertEqual(response['status'], 'not-ready')
        self.assertNotIn('isError', responses[0]['result'])
        self.assertIn('native state', responses[1]['result']['content'][0]['text'])
        self.assertIsNone(operations.failure)
        self.assertNotIn('terminal_hosts', operations.completed)
        self.assertFalse((self.output / 'managed-failure.json').exists())
        self.assertEqual(json.loads((self.output / 'managed-operations.json').read_text())['receipts'], [])

    def test_native_error_closes_gate_before_following_fixed_operation(self):
        """A refused native action must prevent a later installer just as a failed command prevents a click."""
        operations = self.operations(runner=lambda *args, **kwargs: self.fail('command ran after native failure'))
        native = types.SimpleNamespace(stdin=io.StringIO(), stdout=io.StringIO(json.dumps({
            'jsonrpc': '2.0', 'id': 1, 'result': {'isError': True, 'content': [{'type': 'text', 'text': 'fixture refusal'}]}}) + '\n'))
        messages = [
            {'jsonrpc': '2.0', 'id': 1, 'method': 'tools/call', 'params': {'name': 'brick_ui',
                'arguments': {'target': 'desktop', 'method': 'getState', 'args': []}}},
            {'jsonrpc': '2.0', 'id': 2, 'method': 'tools/call', 'params': {
                'name': 'brick_action', 'arguments': {'operation': 'install_candidate'}}}]
        responses = []
        serve(self.value, self.output, native, map(json.dumps, messages), responses.append, operations)
        self.assertEqual(len(native.stdin.getvalue().splitlines()), 1)
        self.assertIn('gate is closed', responses[1]['result']['content'][0]['text'])

    def test_native_client_request_is_answered_without_a_second_action_lane(self):
        """CUA's roots request must not deadlock while queued UI work must still respect a later failure."""
        operations = self.operations()
        replies = [
            {'jsonrpc': '2.0', 'id': 'native-roots', 'method': 'roots/list'},
            {'jsonrpc': '2.0', 'id': 1, 'result': {'isError': True,
                'content': [{'type': 'text', 'text': 'controlled native refusal'}]}}]
        native = types.SimpleNamespace(stdin=io.StringIO(), stdout=io.StringIO(
            ''.join(json.dumps(row) + '\n' for row in replies)))
        first = {'jsonrpc': '2.0', 'id': 1, 'method': 'tools/call',
                 'params': {'name': 'brick_ui', 'arguments': {'target': 'desktop', 'method': 'getState', 'args': []}}}
        queued = dict(first, id=2)
        client = {'jsonrpc': '2.0', 'id': 'native-roots', 'result': {'roots': []}}
        responses = []
        serve(self.value, self.output, native, map(json.dumps, (first, queued, client)), responses.append, operations)
        sent = [json.loads(row) for row in native.stdin.getvalue().splitlines()]
        self.assertEqual(len(sent), 2)
        self.assertEqual(sent[0]['params']['name'], 'js')
        self.assertEqual(sent[0]['params']['arguments']['code'], 'await cua.getState();')
        self.assertEqual(sent[1], client)
        self.assertEqual(responses[0]['method'], 'roots/list')
        self.assertIn('gate is closed', responses[-1]['result']['content'][0]['text'])

    def test_next_checkpoint_reads_retained_summary_without_raw_log(self):
        """Deleting a temporary source log cannot strand the next step after a receipt was retained."""
        self.value['check_id'] = 'update-discovery'
        operations = self.operations()
        raw = self.pass_dir / 'launch.log'
        raw.write_text('updater: override is active\n')
        operations.state['launch_log'] = str(raw)
        operations.dispatch('update_logs')
        raw.unlink()
        next_output = self.pass_dir / 'next-attempt/output'
        (next_output / 'work').mkdir(parents=True)
        value = dict(self.value, check_id='update-relaunch')
        next_operations = self.operations(value, next_output)
        result = next_operations.dispatch('prior_receipts')
        self.assertEqual(result['observation'][0]['value']['lines'], ['updater: override is active'])
        self.assertEqual(len(next_operations.state['receipts']), 1)
        self.assertFalse(raw.exists())

    def test_changed_retained_receipt_refuses_instead_of_reconstructing_it(self):
        """Digest binding distinguishes durable evidence from a filename that merely still exists."""
        operations = self.operations()
        name = operations.receipt('fixture-observation', {'version': '0.29.0'})
        (self.output / 'work' / name).write_text('{"version":"0.30.0"}')
        value = dict(self.value, check_id='later')
        later = self.operations(value)
        with self.assertRaisesRegex(RuntimeError, 'changed or disappeared'):
            later.dispatch('prior_receipts')
        self.assertIsNotNone(later.failure)

    def test_receipt_handoff_carries_only_the_checkpoints_this_one_depends_on(self):
        """A P0 or P2 checkpoint must not be stopped by a receipt an earlier P1 checkpoint left behind.

The handoff follows the same tier rule as the coordinator's sequencing: P0
reads earlier P0 receipts, P2 reads earlier P0 ones, P1 reads earlier P0 and
P1 ones. A changed P1 receipt therefore stays out of the P0 and P2 handoffs
and still fails the P1 one.
"""
        contracts = {'install': {'priority': 'P0'}, 'baseline': {'priority': 'P1'},
                     'upgrade': {'priority': 'P0'}, 'survival': {'priority': 'P1'}, 'send': {'priority': 'P2'}}
        self.value['context']['check_contracts'] = contracts
        def attempt(check):
            """Start one checkpoint's attempt in its own output directory, sharing the pass state."""
            output = self.pass_dir / check / 'output'
            (output / 'work').mkdir(parents=True)
            return self.operations(dict(self.value, check_id=check), output), output
        attempt('install')[0].receipt('install-receipt', {'installed': True})
        baseline, output = attempt('baseline')
        name = baseline.receipt('baseline-receipt', {'rows': 1})
        (output / 'work' / name).write_text('{"rows":2}')
        for check in ('upgrade', 'send'):
            with self.subTest(check=check):
                handoff = attempt(check)[0].dispatch('prior_receipts')['observation']
                self.assertEqual([row['check_id'] for row in handoff], ['install'])
        survival = attempt('survival')[0]
        with self.assertRaisesRegex(RuntimeError, 'changed or disappeared'):
            survival.dispatch('prior_receipts')

    def test_installer_cannot_replace_real_update_discovery(self):
        """The fixed API must preserve the acceptance boundary even if the model requests a shortcut."""
        self.value['check_id'] = 'update-discovery'
        operations = self.operations(runner=lambda *args, **kwargs: self.fail('installer boundary was bypassed'))
        with self.assertRaisesRegex(RuntimeError, 'substitute'):
            operations.dispatch('install_candidate')

    def test_old_installer_waits_for_both_fixture_and_verified_inputs(self):
        """Either missing premise must keep the old installer from running.

        Give the installer one premise at a time so each refusal depends
        on the other premise still being required.
        """
        self.value['check_id'] = 'old-fixture'
        for completed in ('fixture_clean', 'verify_previous'):
            with self.subTest(completed=completed):
                output = self.pass_dir / completed / 'output'
                (output / 'work').mkdir(parents=True)
                operations = self.operations(
                    output=output, runner=lambda *args, **kwargs: self.fail('installer ran before its premises'))
                operations.completed.add(completed)
                self.assertEqual(operations.completed, {completed})
                with self.assertRaisesRegex(RuntimeError, 'clean and verified'):
                    operations.dispatch('install_previous')
                self.assertIsNotNone(operations.failure)

    def test_installer_entrypoints_distinguish_fresh_fixtures_from_updates(self):
        """The new installer's update-only refusal must not prevent fresh or old-fixture setup.

Run a small installer contract fixture through the actual fixed operation and
shell boundary. It refuses a checksum-file invocation without an existing app,
and requires that same input for a manual upgrade of an existing app.
"""
        cases = (
            ('p0-fresh', 'install', 'install_candidate', False),
            ('fresh', 'install', 'install_candidate', False),
            ('p0-installer-upgrade', 'old-fixture', 'install_previous', False),
            ('upgrade-v0.31.0', 'old-fixture', 'install_previous', False),
            ('p0-installer-upgrade', 'update-relaunch', 'install_candidate', True),
            ('upgrade-v0.31.0', 'update-relaunch', 'install_candidate', True),
        )
        for number, (pass_id, check, operation, update) in enumerate(cases):
            with self.subTest(pass_id=pass_id, check=check):
                directory = self.root / f'install-{number}'
                output = directory / 'attempt/output'
                (output / 'work').mkdir(parents=True)
                context = dict(self.value['context'], pass_directory=str(directory),
                               signed_inputs=str(directory / 'signed'), update_path='manual')
                value = dict(self.value, pass_id=pass_id, check_id=check, context=context)
                signed = directory / ('old-signed-inputs' if operation == 'install_previous' else 'signed')
                signed.mkdir()
                version = context['previous' if operation == 'install_previous' else 'candidate']
                script = signed / 'install.sh'
                script.write_text('''if [ -n "${FARHELM_INSTALL_SUMS_FILE:-}" ]; then
    test -d "$HOME/Applications/Farhelm.app" || exit 23
    test "$FARHELM_INSTALL_SUMS_FILE" = "$EXPECTED_SUMS" || exit 24
elif [ "$EXPECT_UPDATE" = 1 ]; then
    exit 25
fi
test "$FARHELM_VERSION" = "$EXPECTED_VERSION" || exit 26
printf 'installer contract satisfied\\n'
''')
                sums = signed / 'SHA256SUMS'
                sums.write_text('fictional checksums\n')
                write_json(signed / 'verification.json', {
                    'version': version, 'installer_sha256': hashlib.sha256(script.read_bytes()).hexdigest(),
                    'sha256sums_sha256': hashlib.sha256(sums.read_bytes()).hexdigest()})
                home = directory / 'home'
                if update:
                    (home / 'Applications/Farhelm.app').mkdir(parents=True)

                def runner(argv, **kwargs):
                    """Give only the child its fixture home and the installer contract's expected mode."""
                    kwargs['env'] = dict(kwargs['env'], HOME=str(home), EXPECT_UPDATE=str(int(update)),
                                         EXPECTED_SUMS=str(sums), EXPECTED_VERSION=version)
                    return subprocess.run(argv, **kwargs)

                operations = Operations(value, output, runner=runner, home=home)
                if operation == 'install_previous':
                    operations.completed.update(('fixture_clean', 'verify_previous'))
                with mock.patch.object(operations, 'version', return_value={'installed': version.removeprefix('v')}):
                    result = operations.dispatch(operation)
                self.assertEqual(result['observation']['installer']['stdout'], 'installer contract satisfied\n')
                self.assertIn(operation, operations.completed)

    def test_installer_mode_does_not_inherit_another_updaters_inputs(self):
        """Ambient updater state must not turn setup into update-only or bind it to an unrelated generation."""
        ambient = {'PATH': '/fictional/bin', 'FARHELM_VERSION': 'v0.1.0',
                   'FARHELM_INSTALL_SUMS_FILE': '/other/SHA256SUMS', 'FARHELM_INSTALL_EXPECT': 'other-generation'}
        original = dict(ambient)
        for update in (False, True):
            with self.subTest(update=update):
                result = installer_environment(ambient, 'v0.32.0-rc.2', Path('/verified/SHA256SUMS'), update=update)
                self.assertEqual(result['FARHELM_VERSION'], 'v0.32.0-rc.2')
                self.assertEqual(result['PATH'], '/fictional/bin')
                self.assertNotIn('FARHELM_INSTALL_EXPECT', result)
                if update:
                    self.assertEqual(result['FARHELM_INSTALL_SUMS_FILE'], '/verified/SHA256SUMS')
                else:
                    self.assertNotIn('FARHELM_INSTALL_SUMS_FILE', result)
                self.assertEqual(ambient, original)

    def test_fixed_check_runs_only_its_selected_operation_without_native_provider(self):
        """Command-only acceptance must not spend a model turn or acquire a UI action lane."""
        self.value.update(check_id='artifact-verification', gui=False)
        operations = mock.Mock()
        operations.dispatch.return_value = {'receipt': 'managed-001-verify-candidate.json'}
        with mock.patch('sys.stdout', new_callable=io.StringIO) as stream:
            run_fixed(self.value, self.output, factory=lambda task, output: operations)
        operations.dispatch.assert_called_once_with('verify_candidate')
        rows = [json.loads(row) for row in stream.getvalue().splitlines()]
        self.assertEqual([row['type'] for row in rows], ['fixed.operation.completed', 'fixed.execution.completed'])
        self.assertEqual(rows[0]['identity']['attempt'], self.value['attempt'])
        self.assertEqual(json.loads((self.output / 'final.txt').read_text())['status'], 'pass')

    def test_fixed_executor_refuses_gui_and_stops_after_an_operation_failure(self):
        """Neither an unsupported checkpoint nor a failed command may manufacture fixed completion."""
        with self.assertRaisesRegex(RuntimeError, 'requires the native tester'):
            run_fixed(self.value, self.output, factory=lambda *args: self.fail('GUI acquired fixed commands'))
        self.value.update(check_id='artifact-verification', gui=False)
        operations = mock.Mock()
        operations.dispatch.side_effect = RuntimeError('fixture command failed')
        with mock.patch('sys.stdout', new_callable=io.StringIO) as stream:
            with self.assertRaisesRegex(RuntimeError, 'fixture command failed'):
                run_fixed(self.value, self.output, factory=lambda task, output: operations)
        self.assertEqual(stream.getvalue(), '')
        self.assertFalse((self.output / 'final.txt').exists())

    def test_fixed_installation_cannot_pass_on_the_installers_exit_alone(self):
        """A successful installer must agree with the installed marker, bundle and CLI before app startup."""
        self.value.update(check_id='install', gui=False)
        versions = {'installed': '0.30.0', 'bundle': '0.30.0', 'cli': {'stdout': 'farhelm 0.30.0\n'}}
        path = self.output / 'managed-operations.json'
        for field in ('installed', 'bundle', 'cli'):
            with self.subTest(field=field):
                wrong = dict(versions, **{field: {'stdout': 'farhelm 0.29.0\n'} if field == 'cli' else '0.29.0'})
                write_json(path, {'completed': ['install_candidate'], 'receipts': ['fixture.json'],
                    'observations': {'install_candidate': {'versions': wrong}}, 'continuity': None}, replace=True)
                with self.assertRaisesRegex(TesterError, 'installation-version'):
                    managed_result(self.value, self.output, {'status': 'pass', 'detail': 'unverified exit0'})

    def test_mutation_cannot_be_replayed_while_observations_can_poll(self):
        """A lost-looking UI response must not cause a second launch that conceals the first outcome."""
        self.value['check_id'] = 'app-start'
        operations = self.operations(runner=lambda *args, **kwargs: self.fail('repeated launch reached subprocess'))
        operations.completed.add('launch')
        with self.assertRaisesRegex(RuntimeError, 'cannot be replayed'):
            operations.dispatch('launch')
        self.assertIsNotNone(operations.failure)

    def test_tool_does_not_accept_commands_or_paths(self):
        """Finite operation names must not become an arbitrary shell or file interface."""
        operations = self.operations()
        with self.assertRaisesRegex(RuntimeError, 'unknown'):
            operations.dispatch('sh -c anything')
        native = types.SimpleNamespace(stdin=io.StringIO(), stdout=io.StringIO())
        responses = []
        serve(self.value, self.output, native, [json.dumps({'jsonrpc': '2.0', 'id': 1,
            'method': 'tools/call', 'params': {'name': 'brick_action', 'arguments': {
                'operation': 'versions', 'path': '/outside'}}})], responses.append, operations)
        self.assertTrue(responses[0]['result']['isError'])

    def test_managed_launch_disables_shell_and_uses_same_native_runtime(self):
        """A prompt restriction alone would leave the original source of accidental scripts available."""
        arguments = native_args(self.value['settings'], self.output)
        self.assertIn('features.shell_tool=false', arguments)
        self.assertIn('features.apps=false', arguments)
        self.assertIn('approval_policy="never"', arguments)
        self.assertIn('mcp_servers.cua_repl.default_tools_approval_mode="approve"', arguments)
        self.assertIn('guest_operations.py', ' '.join(arguments))
        text = prompt(self.value)
        self.assertIn('Shell access is disabled', text)
        self.assertIn('do not guess earlier paths', text)
        self.assertNotIn('Write result.json', text)

    def test_passing_ui_prose_cannot_omit_independent_commands(self):
        """The model's pass is insufficient when no machine-owned version observation was made."""
        self.value['check_id'] = 'app-start'
        write_json(self.output / 'managed-operations.json', {
            'completed': ['launch'], 'receipts': [], 'observations': {}, 'continuity': None})
        with self.assertRaisesRegex(TesterError, 'versions'):
            managed_result(self.value, self.output, {'status': 'pass', 'detail': 'fixture UI claim'})

    def test_old_running_process_cannot_pass_candidate_relaunch(self):
        """A correct app bundle and CLI can coexist with the old running app.

        Supply both candidate versions so only the old process blocks the pass.
        """
        self.value['check_id'] = 'update-relaunch'
        self.value['context']['update_path'] = 'ordinary'
        record = {'completed': ['versions'], 'receipts': [], 'continuity': None,
            'observations': {'versions': {'installed': '0.30.0', 'bundle': '0.30.0',
                'desktop_running': True, 'running_versions': ['0.29.0'], 'cli': {'stdout': 'farhelm 0.30.0\n'}}}}
        write_json(self.output / 'managed-operations.json', record)
        with self.assertRaisesRegex(TesterError, 'running-version'):
            managed_result(self.value, self.output, {'status': 'pass', 'detail': 'fixture UI claim'})

    def test_receipt_polling_keeps_handoff_size_bounded(self):
        """Repeated readiness observations retain history without nesting or duplicating handoff facts."""
        operations = self.operations()
        for number in range(25):
            operations.receipt('poll', {'counter': number})
        self.assertEqual(len(operations.state['receipts']), 1)
        self.assertEqual(len(list((self.output / 'work').glob('managed-*-poll.json'))), 25)
        later_output = self.pass_dir / 'later/output'
        (later_output / 'work').mkdir(parents=True)
        later = self.operations(dict(self.value, check_id='later'), later_output)
        observation = later.dispatch('prior_receipts')['observation']
        self.assertEqual(len(observation), 1)
        self.assertEqual(observation[0]['value']['counter'], 24)

    def test_candidate_process_cannot_hide_a_wrong_cli_version(self):
        """Installation and relaunch receipts must agree on the published CLI as well as the app process."""
        self.value['check_id'] = 'update-relaunch'
        self.value['context']['update_path'] = 'ordinary'
        write_json(self.output / 'managed-operations.json', {
            'completed': ['versions'], 'receipts': [], 'continuity': None,
            'observations': {'versions': {'installed': '0.30.0', 'bundle': '0.30.0',
                'desktop_running': True, 'running_versions': ['0.30.0'], 'cli': {'stdout': 'farhelm 0.29.0\n'}}}})
        with self.assertRaisesRegex(TesterError, 'running-version'):
            managed_result(self.value, self.output, {'status': 'pass', 'detail': 'fixture UI claim'})

    def test_bonus_task_carries_only_its_assigned_acceptance_contract(self):
        """The tester must not browse files or choose between unrelated recipe stages to learn its task."""
        self.value.update(pass_id='upgrade-v0.29.0', check_id='preserved-state')
        self.value['instructions'] = managed_instructions('preserved-state', 'upgrade-v0.29.0')
        text = prompt(self.value)
        self.assertIn('original sessions, saved brick-template', text)
        self.assertIn('same original session/captured identities', text)
        self.assertIn('Shell access is disabled', text)
        self.assertNotIn('## Select the upgrade path', text)
        self.assertNotIn('This is an automated release brick test checking', text)

    def test_feedback_task_embeds_the_authorized_message_without_file_browsing(self):
        """A fixture file read through Finder is unnecessary UI work and a possible new failure boundary."""
        text = managed_instructions('p2-feedback-send', 'p0-installer-upgrade')
        self.assertIn('[brick-test] vX.Y.Z', text)
        self.assertIn('This is an automated release brick test checking that this release can send feedback;', text)
        self.assertIn('Use native paste', text)
        self.assertNotIn('Read RECIPE', text)

    def test_announcement_task_uses_native_quit_for_both_launches(self):
        """The tester needs the managed Quit before enabling and clearing the feed override."""
        text = ' '.join(managed_instructions('p2-announcements', 'p0-installer-upgrade').split())
        self.assertIn('Use method quit with args [] on target farhelm, then call launch_announcements', text)
        self.assertIn('calling brick_ui quit again on the bound candidate, then call relaunch_announcements', text)

    def test_missing_announcement_file_reports_404_without_starting_the_app(self):
        """Either missing publication yields P2 evidence before any launch can mutate the guest."""
        self.value.update(pass_id='p0-installer-upgrade', check_id='p2-announcements')
        for statuses, missing in (([b'404'], 'announcements-test.json'),
                                  ([b'200', b'404'], 'announcements-test.json.minisig')):
            with self.subTest(missing=missing):
                runner = mock.Mock(side_effect=[
                    subprocess.CompletedProcess(['/usr/bin/curl'], 0, stdout, b'') for stdout in statuses])
                output = self.output.parent / missing
                (output / 'work').mkdir(parents=True)
                operations = self.operations(output=output, runner=runner)
                observation = operations.dispatch('announcements_feed')['observation']
                self.assertFalse(observation['available'])
                self.assertEqual(observation['outcome'], 'fail')
                self.assertEqual(observation['detail'], f'{missing} is not published yet (HTTP 404)')
                self.assertEqual(runner.call_count, len(statuses))
                argv = runner.call_args.args[0]
                self.assertEqual(argv[-1], 'https://get.farhelm.io/' + missing)
                self.assertNotIn('--location', argv)
                self.assertNotIn('--head', argv)
                # The reported missing input is an observation, while trying
                # to launch against it is a refused product mutation.
                self.assertIsNone(operations.failure)
                with self.assertRaisesRegex(RuntimeError, 'verify publication'):
                    operations.perform('launch_announcements')

    def test_announcement_origin_outage_is_a_retained_p2_observation(self):
        """An unavailable fixture must not latch a harness failure or fence the later pairs."""
        self.value.update(pass_id='p0-installer-upgrade', check_id='p2-announcements')
        for exit_code, stdout, statuses, detail in ((6, b'000', {}, 'curl exit 6'),
                                                    (0, b'503', {'announcements-test.json': 503}, 'HTTP 503')):
            with self.subTest(detail=detail):
                runner = mock.Mock(return_value=subprocess.CompletedProcess(['/usr/bin/curl'], exit_code, stdout, b''))
                output = self.output.parent / str(exit_code)
                (output / 'work').mkdir(parents=True)
                operations = self.operations(output=output, runner=runner)
                result = operations.dispatch('announcements_feed')['observation']
                self.assertFalse(result['available'])
                self.assertEqual(result['outcome'], 'could-not-run')
                self.assertEqual(result['status'], statuses)
                self.assertIn(detail, result['detail'])
                self.assertIsNone(operations.failure)

    def test_announcement_override_is_scoped_to_one_candidate_launch(self):
        """Require the two fixed app launches and observe only the intended environment key."""
        self.value.update(pass_id='p0-installer-upgrade', check_id='p2-announcements')
        calls = []
        def runner(argv, **kwargs):
            calls.append(argv)
            stdout = b''
            if argv[0] == '/usr/bin/curl':
                stdout = b'200'
            if argv[0] == '/bin/ps':
                stdout = b'farhelm-desktop UNRELATED_MARKER=private.fixture'
                if '--env' in calls[-2]:
                    stdout += b' FARHELM_ANNOUNCEMENTS_PATH=announcements-test.json'
            return subprocess.CompletedProcess(argv, 0, stdout, b'')

        operations = self.operations(runner=runner)
        self.assertTrue(operations.dispatch('announcements_feed')['observation']['available'])
        with mock.patch.object(operations, 'version', side_effect=[{'desktop_running': True},
                                                                   {'desktop_running': False},
                                                                   {'desktop_running': False}]), \
                mock.patch('guest_operations.wait_running', side_effect=[{'desktop_pids': [101]}, {'desktop_pids': [102]}]):
            deferred = operations.dispatch('launch_announcements')
            self.assertEqual(deferred['status'], 'not-ready')
            self.assertNotIn('launch_announcements', operations.completed)
            self.assertTrue(all(argv[0] != '/usr/bin/open' for argv in calls))
            staged = operations.dispatch('launch_announcements')['observation']
            normal = operations.dispatch('relaunch_announcements')['observation']
        self.assertEqual(staged['announcement_override'], 'announcements-test.json')
        self.assertIsNone(normal['announcement_override'])
        self.assertIn('FARHELM_ANNOUNCEMENTS_PATH=announcements-test.json', staged['command']['argv'])
        self.assertNotIn('--env', normal['command']['argv'])
        self.assertEqual([argv[1:4] for argv in calls if argv[0] == '/bin/ps'],
                         [['-Eww', '-p', '101'], ['-Eww', '-p', '102']])
        self.assertNotIn('private.fixture', json.dumps(operations.observations))
        allowed = available_operations('p2-feedback-send', 'p0-installer-upgrade', 'manual')
        self.assertTrue({'announcements_feed', 'launch_announcements', 'relaunch_announcements'}.isdisjoint(allowed))

    def test_window_contract_pairs_ten_images_with_measurements_and_control_checks(self):
        """App-only pixels cannot prove movement, and control closes must not escape the stationary-frame check."""
        text = managed_instructions('window-drag', 'fresh')
        for obligation in ('EXACTLY ten', 'After EACH screenshot call window_frame',
                           'after EVERY control input/close', 'image_scale', 'finder_frame',
                           'Searching “This Mac”', 'bind Finder again before any measurement',
                           'verify exactly one ordinary Finder window', 'Never guess',
                           'Measure once more after that close', 'finish all four double-click measurements',
                           'Never retry a gesture', 'Two or more missed double-clicks fail',
                           'Report fail if it navigates'):
            self.assertIn(obligation, text)
        self.assertIn('window_frame', required_operations('window-drag', 'fresh', None))
        self.assertNotIn('window_frame', available_operations('app-start', 'fresh', None))

    def test_only_the_window_check_can_request_finder_geometry(self):
        """A missing drag or Swift runtime must leave upgrades and the fresh baseline runnable."""
        for pass_id in ('p0-fresh', 'fresh', 'upgrade-v0.29.0'):
            with self.subTest(pass_id=pass_id):
                self.assertEqual(required_operations('native-preflight', pass_id, None), {'prerequisites'})
                self.assertNotIn('finder_frame', available_operations('native-preflight', pass_id, None))
                text = managed_instructions('native-preflight', pass_id)
                self.assertIn('paste nonsecret text', text)
        self.assertIn('finder_frame', available_operations('window-drag', 'fresh', None))

    def test_conversation_pass_requires_a_captured_identity(self):
        """An actual answer alone must not satisfy the bonus promise that the conversation can later resume."""
        self.value['check_id'] = 'codex-conversation'
        record = {'completed': ['inspect_state'], 'receipts': [], 'continuity': None,
                  'observations': {'inspect_state': {'supervisor.db': {
                      'sessions': [{'id': 'fixture-session', 'captured_conversation': None}]}}}}
        path = self.output / 'managed-operations.json'
        write_json(path, record)
        with self.assertRaisesRegex(TesterError, 'conversation capture'):
            managed_result(self.value, self.output, {'status': 'pass', 'detail': 'fixture UI answer'})
        record['observations']['inspect_state']['supervisor.db']['sessions'][0]['captured_conversation'] = 'fixture-conversation'
        write_json(path, record, replace=True)
        self.assertEqual(managed_result(self.value, self.output, {'status': 'pass', 'detail': 'fixture UI answer'})['status'], 'pass')

    def test_manual_restart_has_no_override_obligations_or_endpoint_probe(self):
        """A successful installer restart must not be rejected for an unexercised override's removal."""
        text = managed_instructions('update-relaunch', 'p0-installer-upgrade', 'manual')
        self.assertIn('install_candidate while the old app runs', text)
        self.assertNotIn('override', text)
        self.assertNotIn('public_latest', text)
        self.assertEqual(required_operations('update-relaunch', 'p0-installer-upgrade', 'manual'),
                         {'install_candidate', 'versions'})
        available = available_operations('update-relaunch', 'p0-installer-upgrade', 'manual')
        self.assertNotIn('public_latest', available)
        self.assertNotIn('launch_override', available)
        self.assertNotIn('launch', available)
        self.value['check_id'] = 'update-relaunch'
        self.value['context']['update_path'] = 'manual'
        operations = self.operations(runner=lambda *args, **kwargs: self.fail('irrelevant endpoint request executed'))
        with self.assertRaisesRegex(RuntimeError, 'override-removal'):
            operations.dispatch('public_latest')
        self.assertIsNotNone(operations.failure)

    def test_discovery_paths_compile_only_their_own_startup_premises(self):
        """Ordinary updates need no override launch; override updates must retain that launch as evidence."""
        ordinary = managed_instructions('update-discovery', 'p0-updater-upgrade', 'ordinary')
        self.assertIn('actual Check for updates', ordinary)
        self.assertNotIn('override', ordinary)
        override = managed_instructions('update-discovery', 'p0-updater-upgrade', 'override')
        self.assertIn('launch_override', override)
        self.assertIn('startup override announcement', override)
        self.assertIn('launch_override', required_operations('update-discovery', 'p0-updater-upgrade', 'override'))
        self.assertNotIn('launch_override', required_operations('update-relaunch', 'p0-updater-upgrade', 'override'))
        self.assertIn('launch_override', required_operations('update-relaunch', 'upgrade-v0.29.0', 'override'))

    def test_p0_native_readiness_uses_a_normal_finder_window_before_images(self):
        """Menu dismissal is a readiness premise, not an assumed effect of Escape.

A Help menu left over the Desktop made the native provider refuse a capture
before any product action. Every P0 fixture must establish the same ordinary
window/search probe without adding bonus gesture prerequisites.
"""
        for pass_id in ('p0-fresh', 'p0-installer-upgrade', 'p0-updater-upgrade'):
            with self.subTest(pass_id=pass_id):
                text = managed_instructions('native-preflight', pass_id, None)
                self.assertIn('normal file window', text)
                self.assertIn('File > New\nFinder Window', text)
                self.assertIn('Cancel secondary action', text)
                self.assertIn('Escape alone is not proof', text)
                self.assertIn('click its Search control', text)
                self.assertIn('Do not open\nHelp or Go to Folder', text)
                self.assertIn('This preflight does not require drag or double-click probes', text)

    def test_override_removal_accepts_exact_native_accessibility_version(self):
        """Native version text proves the channel even when a tooltip image is unavailable.

An unpromoted candidate and the public default must remain distinguishable.
Neither generic Up to date text nor an endpoint that now names the candidate
proves override removal. Keep this contract in both P0 and bonus upgrades.
"""
        for pass_id in ('p0-updater-upgrade', 'upgrade-v0.32.0'):
            with self.subTest(pass_id=pass_id):
                text = managed_instructions('update-relaunch', pass_id, 'override')
                self.assertIn('fresh native UI text naming\nthe exact public default', text)
                self.assertIn('accessibility text or its visible tooltip', text)
                self.assertIn('A tooltip image is optional', text)
                self.assertIn('An Up to date message alone does not distinguish', text)
                self.assertIn('indistinguishable\noverride-removal observation as a gap', text)
                self.assertIn('public_latest', required_operations('update-relaunch', pass_id, 'override'))
                self.assertIn('candidate acceptance image', text)

    def test_fast_discovery_keeps_durable_evidence_without_progress_images(self):
        """A completed updater must not fail because its progress UI vanished before capture.

The delivered contract still requires a native Restart offer and independent
logs/version observations. Both P0 discovery and combined bonus upgrades must
carry it; these assertions cover the contract, not native image meaning.
"""
        for path in ('ordinary', 'override'):
            for check, pass_id in (('update-discovery', 'p0-updater-upgrade'),
                                   ('update-relaunch', 'upgrade-v0.29.0')):
                with self.subTest(path=path, check=check):
                    text = managed_instructions(check, pass_id, path)
                    self.assertIn('Capture the completed native Restart\nto update offer', text)
                    self.assertIn('An installing-state screenshot is optional', text)
                    self.assertIn('Call update_logs and versions', text)

        self.value['check_id'] = 'update-discovery'
        self.value['context']['update_path'] = 'ordinary'
        write_json(self.output / 'managed-operations.json', {
            'completed': ['update_logs', 'versions'], 'receipts': [], 'continuity': None,
            'observations': {
                'update_logs': {'available': True, 'lines': ['updater: 0.30.0 is installed; a restart finishes the update']},
                'versions': {'installed': '0.30.0', 'bundle': '0.30.0',
                             'running_versions': ['0.29.0'], 'cli': {'stdout': 'farhelm 0.30.0\n'}}}})
        self.assertEqual(managed_result(self.value, self.output, {
            'status': 'pass', 'detail': 'Native completed Restart offer observed; installation already finished.'})['status'], 'pass')

    def test_discovery_requires_installed_candidate_despite_a_ui_success_claim(self):
        """A UI success claim cannot hide an incomplete installation.

The old process may remain alive until the next checkpoint, but the installed
record, bundle and CLI must independently agree on the candidate already.
"""
        self.value['check_id'] = 'update-discovery'
        self.value['context']['update_path'] = 'ordinary'
        versions = {'installed': '0.30.0', 'bundle': '0.30.0', 'cli': {'stdout': 'farhelm 0.30.0\n'}}
        for field in ('installed', 'bundle', 'cli'):
            with self.subTest(field=field):
                wrong = dict(versions, **{field: {'stdout': 'farhelm 0.29.0\n'} if field == 'cli' else '0.29.0'})
                write_json(self.output / 'managed-operations.json', {
                    'completed': ['update_logs', 'versions'], 'receipts': [], 'continuity': None,
                    'observations': {'versions': wrong, 'update_logs': {'available': True, 'lines': []}}}, replace=True)
                with self.assertRaisesRegex(TesterError, 'installation-version'):
                    managed_result(self.value, self.output, {'status': 'pass', 'detail': 'Unverified UI claim'})

    def test_remote_update_contract_observes_the_upgrade_on_relaunch(self):
        """A fast automatic update can finish before either remote checkpoint starts.

P0 observes the remote supervisor's upgrade on its own, with independent
service evidence, before its agent check needs a real remote agent response;
bonus upgrades still need original-process continuity from before the relaunch.
"""
        for check, pass_id in (('remote-supervisor-upgrade', 'p0-installer-upgrade'),
                               ('remote-update', 'upgrade-v0.29.0')):
            with self.subTest(check=check):
                text = managed_instructions(check, pass_id, 'override')
                self.assertIn("candidate's automatic remote update", text)
                self.assertIn('manual Update actions untouched', text)
                self.assertIn('remote_version', required_operations(check, pass_id, 'override'))
        self.assertIn('Launch no session', managed_instructions('remote-supervisor-upgrade', 'p0-installer-upgrade', 'manual'))
        agent = managed_instructions('remote-supervisor-agent', 'p0-installer-upgrade', 'manual')
        self.assertIn('remote-supervisor-upgrade established', agent)
        self.assertIn('actual\nanswer 42', agent)
        self.assertIn('continuity_remote_after', required_operations('remote-update', 'upgrade-v0.29.0', 'override'))
        self.assertNotIn('continuity_remote_before',
                         available_operations('remote-update', 'upgrade-v0.29.0', 'override'))

    def test_remote_update_continuity_uses_the_pre_relaunch_receipt(self):
        """A deferral must preserve the verdict and keep the earlier sample available for the actual check."""
        identity = {'pid': 103, 'start_ticks': 200, 'boot_id': '8503c7ff-c9c5-4d1c-9d14-bc7abe52671e'}
        before = dict(identity, counter=5)
        after = dict(identity, counter=12)
        self.value.update(check_id='continuity-before', pass_id='upgrade-v0.29.0')
        replies = [subprocess.CompletedProcess([], 0, json.dumps(sample).encode(), b'')
                   for sample in (dict(identity, counter=4), before)]
        earlier = self.operations(runner=mock.Mock(side_effect=replies))
        self.assertEqual(earlier.dispatch('continuity_before')['observation']['after'], before)
        earlier_record = json.loads((self.output / 'managed-operations.json').read_text())
        self.assertTrue(all((self.output / 'work' / name).is_file()
                            for name in earlier_record['continuity'].values()))

        later = dict(self.value, check_id='remote-update')
        runner = mock.Mock(return_value=subprocess.CompletedProcess([], 0, json.dumps(after).encode(), b''))
        output = self.pass_dir / 'later-attempt/output'
        (output / 'work').mkdir(parents=True)
        operations = self.operations(later, output, runner)
        pending = operations.dispatch('continuity_remote_after')
        self.assertEqual(pending['status'], 'not-ready')
        self.assertNotIn('continuity_remote_after', operations.completed)
        runner.assert_not_called()
        failure = {'status': 'could-not-run', 'detail': 'Candidate remote supervisor unavailable.'}
        deferred = managed_result(later, output, failure)
        self.assertEqual(validate_observation(later, deferred, output / 'work')['status'], 'could-not-run')
        operations.completed.add('remote_version')
        evidence = operations.dispatch('continuity_remote_after')['observation']
        self.assertEqual(evidence, {'before': before, 'after': after})
        runner.assert_called_once()
        ready = managed_result(later, output, failure)
        validate_observation(later, ready, output / 'work')
        self.assertEqual({key: json.loads((output / 'work' / name).read_text())
                          for key, name in ready['continuity'].items()}, evidence)

    def test_remote_update_continuity_requires_a_pre_relaunch_receipt(self):
        """Missing pre-relaunch evidence cannot fall back to the current live process."""
        self.value.update(check_id='remote-update', pass_id='upgrade-v0.29.0')
        runner = mock.Mock()
        operations = self.operations(runner=runner)
        operations.completed.add('remote_version')
        with self.assertRaisesRegex(RuntimeError, 'continuity-before retained no continuity-before receipt'):
            operations.dispatch('continuity_remote_after')
        runner.assert_not_called()

    def test_override_launch_waits_for_the_app_to_exit_after_its_structured_quit(self):
        """A launch issued while the asynchronous override Quit is still landing must not end the attempt.

The structured Quit only acknowledges the key press, so an app still exiting
right after it is expected, as for reopen. Specified: with the override Quit
recorded, launch_override defers as not ready and launches nothing while the
app runs, and the retry once the app has exited launches the previous release
with the update override; without that Quit, a running app still closes the
gate as before.
"""
        self.value.update(check_id='update-discovery', pass_id='upgrade-v0.29.0')
        self.value['context']['update_path'] = 'override'
        for quit_first in (True, False):
            with self.subTest(quit_first=quit_first):
                pids = [101]
                launches = []

                def launch(argv, **kwargs):
                    """Model the managed launch: it may only run once the old app has gone."""
                    self.assertEqual(pids, [])
                    launches.append(argv)
                    pids.append(202)
                    return subprocess.CompletedProcess(argv, 0, b'', b'')

                operations = self.operations(runner=mock.Mock(side_effect=launch))
                operations.version = mock.Mock(side_effect=lambda: {
                    'installed': '0.29.0', 'bundle': '0.29.0', 'desktop_running': bool(pids),
                    'desktop_pids': pids.copy(), 'running_versions': ['0.29.0'],
                    'cli': {'stdout': 'farhelm 0.29.0\n'}})
                if quit_first:
                    operations.completed.add('override_quit')
                    deferred = operations.dispatch('launch_override')
                    self.assertEqual(deferred['status'], 'not-ready')
                    self.assertIn('exit after the native Quit', deferred['detail'])
                    self.assertIsNone(operations.failure)
                    self.assertEqual(launches, [])
                    self.assertNotIn('launch_override', operations.completed)
                    pids.clear()
                    operations.dispatch('launch_override')
                    self.assertEqual(len(launches), 1)
                    self.assertIn('FARHELM_DESKTOP_UPDATE_LATEST=v0.30.0', launches[0])
                    self.assertIn('launch_override', operations.completed)
                else:
                    with self.assertRaisesRegex(RuntimeError, 'quit the app normally'):
                        operations.dispatch('launch_override')
                    self.assertIsNotNone(operations.failure)
                    self.assertEqual(launches, [])
                    self.assertNotIn('launch_override', operations.completed)

    def test_reopen_requires_a_quit_and_new_app_between_exported_samples(self):
        """Only one attempt's before, quit, launch and after observations can pass guest finalization."""
        self.value.update(check_id='reopen', pass_id='upgrade-v0.29.0')
        pids = [101]

        def launch(argv, **kwargs):
            """Model the managed app launch independently of its reported PID."""
            self.assertEqual(argv[0], '/usr/bin/open')
            self.assertEqual(pids, [])
            pids.append(202)
            return subprocess.CompletedProcess(argv, 0, b'', b'')

        operations = self.operations(runner=mock.Mock(side_effect=launch))
        operations.version = mock.Mock(side_effect=lambda: {
            'installed': '0.30.0', 'bundle': '0.30.0', 'desktop_running': bool(pids),
            'desktop_pids': pids.copy(), 'running_versions': ['0.30.0'], 'cli': {'stdout': 'farhelm 0.30.0\n'}})
        before = {'pid': 103, 'start_ticks': 200, 'boot_id': '8503c7ff-c9c5-4d1c-9d14-bc7abe52671e', 'counter': 5}
        after = dict(before, counter=12)
        operations.ssh = mock.Mock(side_effect=[{'stdout': json.dumps(value)} for value in (before, [], after)])
        self.assertEqual(operations.dispatch('continuity_reopen_after')['status'], 'not-ready')
        self.assertEqual(operations.dispatch('launch')['status'], 'not-ready')
        operations.ssh.assert_not_called()
        self.assertEqual(operations.dispatch('continuity_reopen_before')['observation'],
                         {'desktop_pids': [101], 'sample': before})
        responses = []
        native = types.SimpleNamespace(stdin=io.StringIO(), stdout=io.StringIO(
            '\n'.join(json.dumps({'jsonrpc': '2.0', 'id': number, 'result': {'content': []}})
                      for number in (1, 2)) + '\n'))
        calls = [json.dumps({'jsonrpc': '2.0', 'id': number, 'method': 'tools/call',
                            'params': {'name': 'brick_ui', 'arguments': {
                                'target': 'farhelm', 'method': method, 'args': []}}})
                 for number, method in enumerate(('bind', 'quit'), 1)]
        serve(self.value, self.output, native, calls, responses.append, operations)
        self.assertTrue(all(not reply['result'].get('isError') for reply in responses))
        self.assertIn('reopen_quit', operations.completed)
        self.assertIn('pressKey("super+q")', json.loads(native.stdin.getvalue().splitlines()[1])
                      ['params']['arguments']['code'])
        self.assertEqual(operations.dispatch('launch')['status'], 'not-ready')
        operations.runner.assert_not_called()
        pids.clear()
        self.assertEqual(operations.dispatch('launch')['observation']['running']['desktop_pids'], [202])
        operations.dispatch('versions')
        operations.dispatch('remote_version')
        self.assertEqual(operations.dispatch('continuity_reopen_after')['observation'],
                         {'before': before, 'after': after})
        claim = {'status': 'pass', 'detail': 'Fictional quit and relaunch across counter reads.'}
        accepted = managed_result(self.value, self.output, claim)
        self.assertEqual(accepted['status'], 'pass')
        name = next(ref for ref in accepted['evidence'] if ref.endswith('-reopen-transition.json'))
        path = self.output / 'work' / name
        transition = json.loads(path.read_bytes())
        self.assertEqual(transition['quit'], {'requested': True, 'desktop_pids': []})
        self.assertEqual(transition['after'], {'desktop_pids': [202], 'sample': after})

        for invalid, reason in (
                (dict(transition, identity=dict(transition['identity'], attempt='previous-attempt')), 'different attempt'),
                (dict(transition, quit={'requested': True, 'desktop_pids': [101]}), 'did not witness'),
                (dict(transition, quit={'requested': False, 'desktop_pids': []}), 'did not witness'),
                (dict(transition, launched_desktop_pids=[101]), 'new app process'),
                (dict(transition, after=dict(transition['after'], sample=before)), 'exported counter samples')):
            with self.subTest(reason=reason):
                write_json(path, invalid, replace=True)
                with self.assertRaisesRegex(TesterError, reason):
                    managed_result(self.value, self.output, claim)

    def test_reopen_does_not_reuse_a_before_sample_from_an_earlier_attempt(self):
        """Old pass-wide data cannot stand in for this attempt observing the original app."""
        self.value.update(check_id='reopen', pass_id='upgrade-v0.29.0')
        write_json(self.pass_dir / 'managed-state.json', {'receipts': [], 'reopen_before': {'counter': 5}})
        self.value['attempt'] = 'reopen-retry'
        runner = mock.Mock()
        operations = self.operations(runner=runner)
        self.assertEqual(operations.dispatch('continuity_reopen_after')['status'], 'not-ready')
        self.assertEqual(operations.dispatch('launch')['status'], 'not-ready')
        runner.assert_not_called()
        self.assertIsNone(operations.continuity_receipts)

    def test_an_unexpected_desktop_exit_cannot_authorize_reopen_launch(self):
        """An absent desktop only proves Quit after the guest's native request was acknowledged."""
        self.value.update(check_id='reopen', pass_id='upgrade-v0.29.0')
        runner = mock.Mock()
        operations = self.operations(runner=runner)
        running = {'installed': '0.30.0', 'bundle': '0.30.0', 'desktop_running': True,
                   'desktop_pids': [101], 'running_versions': ['0.30.0']}
        operations.version = mock.Mock(side_effect=[running, running])
        operations.ssh = mock.Mock(return_value={'stdout': json.dumps({'counter': 5})})
        operations.dispatch('continuity_reopen_before')
        self.assertIn('continuity_reopen_before', operations.completed)
        operations.version = mock.Mock(return_value=dict(running, desktop_running=False, desktop_pids=[]))
        response = operations.dispatch('launch')
        self.assertEqual(response['status'], 'not-ready')
        self.assertIn('native Quit', response['detail'])
        self.assertNotIn('launch', operations.completed)
        runner.assert_not_called()

    def test_native_failure_record_omits_image_payload(self):
        """The latch remains small even when a provider returns a screenshot beside its error."""
        operations = self.operations()
        reply = {'jsonrpc': '2.0', 'id': 1, 'result': {'isError': True, 'content': [
            {'type': 'text', 'text': 'controlled native refusal'},
            {'type': 'image', 'data': 'private-image-payload'}]}}
        native = types.SimpleNamespace(stdin=io.StringIO(), stdout=io.StringIO(json.dumps(reply) + '\n'))
        call = {'jsonrpc': '2.0', 'id': 1, 'method': 'tools/call',
                'params': {'name': 'brick_ui', 'arguments': {'target': 'desktop', 'method': 'getState', 'args': []}}}
        serve(self.value, self.output, native, [json.dumps(call)], lambda value: None, operations)
        retained = (self.output / 'managed-failure.json').read_text()
        self.assertIn('controlled native refusal', retained)
        self.assertNotIn('private-image-payload', retained)

    def test_wrong_pass_binding_refuses_before_any_guest_command(self):
        """A staging mistake must be detected before prerequisite probes or mutations begin."""
        self.value['context']['pass_directory'] = str(self.root / 'other-pass')
        with self.assertRaisesRegex(RuntimeError, 'executor-owned task path'):
            self.operations(runner=lambda *args, **kwargs: self.fail('command ran before binding check'))

    def test_background_reporters_do_not_identify_the_live_app_version(self):
        """Old session reporters survive updates; only the GUI's direct supervisor child identifies its active payload."""
        operations = self.operations()
        app = operations.home / 'Applications/Farhelm.app'
        (app / 'Contents/Versions').mkdir(parents=True)
        (app / 'Contents/Versions/installed').write_text('0.30.0')
        with (app / 'Contents/Info.plist').open('wb') as stream:
            plistlib.dump({'CFBundleShortVersionString': '0.30.0'}, stream)
        for live, reporter in (('0.29.0', '0.30.0'), ('0.30.0', '0.29.0')):
            with self.subTest(live=live):
                table = (f'101 1 {app}/Contents/MacOS/farhelm-desktop\n'
                         f'102 101 {app}/Contents/Versions/{live}/farhelm\n'
                         f'103 999 {app}/Contents/Versions/{reporter}/farhelm\n')
                def runner(argv, **kwargs):
                    """Expose the same paths with different ownership, without touching host process state."""
                    data = b'farhelm 0.30.0\n' if argv[-1] == '--version' else table.encode()
                    return subprocess.CompletedProcess(argv, 0, data, b'')
                operations.runner = runner
                measured = operations.version()
                self.assertEqual(measured['running_versions'], [live])
                self.assertEqual(measured['desktop_pids'], [101])

    def test_frame_history_is_complete_without_growing_export_references(self):
        """Ten native images leave room for one frame trace, not a separate exported file for every measurement."""
        self.value['check_id'] = 'window-drag'
        # Older executors kept a failed turn's frame samples in pass state.
        # Its image sequence starts at one just like this turn's.
        write_json(self.pass_dir / 'managed-state.json', {'receipts': [], 'window_frames': [{'target': 'old'}],
                                                         'window_measurements': {'farhelm': {'frame': {}}}})
        count = 0
        def runner(argv, **kwargs):
            """Return actual-shaped window metadata while making each observation distinguishable."""
            nonlocal count
            count += 1
            data = observation()
            data['windows'][0]['bounds']['X'] += count
            return subprocess.CompletedProcess(argv, 0, json.dumps(data).encode(), b'')
        operations = self.operations(runner=runner)
        with mock.patch.object(operations, 'version', return_value={
                'running_versions': ['0.30.0'], 'desktop_pids': [101]}):
            for number in range(1, 11):
                operations.latest_images['farhelm'] = {'width': 1600, 'height': 1200,
                    'sequence': number, 'sha256': 'fixture-image'}
                response = operations.dispatch('window_frame')['observation']
                self.assertNotIn('observations', response)
        retained = json.loads((self.output / 'work/managed-window-frames.json').read_text())
        self.assertEqual(len(retained['observations']), 10)
        self.assertEqual(retained['observations'][0]['observation']['frame']['x'], 113)
        self.assertEqual(retained['observations'][-1]['observation']['frame']['x'], 122)
        record = json.loads((self.output / 'managed-operations.json').read_text())
        self.assertEqual(len(record['receipts']), 3)
        self.assertIn('managed-window-frames.json', record['receipts'])

    def test_reused_detached_supervisor_counts_only_when_its_record_matches(self):
        """A reopened app reuses its detached supervisor, which is no longer its child.

Without the record the bonus reopen could never establish a running version.
The record counts only while an app runs and only when the live process
matches all of it: pid, program and start second. A stale record whose pid now
belongs to a terminal host or a reporter of the same versioned binary, or to a
later process, must not name the app's supervisor.
"""
        operations = self.operations()
        app = operations.home / 'Applications/Farhelm.app'
        state = operations.home / '.local/state/farhelm'
        state.mkdir(parents=True)
        program = f'{app}/Contents/Versions/0.30.0/farhelm'
        started = 'Sat Nov  1 12:00:05 2026'
        tables = {'table': (f'101 1 {app}/Contents/MacOS/farhelm-desktop\n'
                            f'102 1 {program}\n'
                            f'103 1 {app}/Contents/Versions/0.29.0/farhelm\n')}
        def runner(argv, **kwargs):
            """Answer the process table and the recorded pid's start time, never touching host processes."""
            if argv[:2] == ['/bin/ps', '-p']:
                self.assertEqual((kwargs['env']['TZ'], kwargs['env']['LC_ALL']), ('UTC', 'C'))
                return subprocess.CompletedProcess(argv, 0, (started + '\n').encode(), b'')
            return subprocess.CompletedProcess(argv, 0, tables['table'].encode(), b'')
        operations.runner = runner
        self.assertEqual(operations.version()['running_versions'], [])
        # The operation asks `ps` for UTC, so the record's second is read back with timegm.
        second = calendar.timegm(time.strptime(started, '%a %b %d %H:%M:%S %Y'))
        record = {'pid': 102, 'start': second * 1_000_000 + 123, 'program': program}
        for changed, expected in (({}, ['0.30.0']),
                                  ({'start': (second + 1) * 1_000_000}, []),
                                  ({'program': f'{app}/Contents/Versions/0.29.0/farhelm'}, []),
                                  ({'pid': 103}, [])):
            with self.subTest(changed=changed):
                (state / 'desktop-supervisor.json').write_text(json.dumps(dict(record, **changed)))
                self.assertEqual(operations.version()['running_versions'], expected)
        (state / 'desktop-supervisor.json').write_text(json.dumps(record))
        tables['table'] = tables['table'].replace('101 1 ', '101 1 /Applications/Other.app/')
        self.assertEqual(operations.version()['running_versions'], [], 'no running app, no live app supervisor')


def mac_table(*rows):
    """Render fictional `ps -o pid=,ppid=,stat=,lstart=,args=` rows in the C locale's layout."""
    return ''.join(f'{pid:>5} {ppid:>5} Ss   Sat Nov  1 12:00:{second:02d} 2026 {args}\n'
                   for pid, ppid, second, args in rows)


class OldSessionTests(unittest.TestCase):
    """Carry P0's old-session terminal facts from the old fixture to the later checkpoint turns.

Each checkpoint is a separate attempt with its own operations object, as in a
real run: only the pass's managed state and its digest-bound receipts connect
them. Process tables and session rows are fictional, except where a test
executes the real Linux `/proc` scan against processes it owns. Each fictional
host's child carries a private-looking argument, so every test also shows that
no command line other than a host's socket reaches a receipt.
"""

    def setUp(self):
        """Own one pass directory, a fictional guest home and a mutable modeled process table."""
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.pass_dir = self.root / 'pass'
        self.pass_dir.mkdir()
        self.home = self.root / 'guest-home'
        self.state = self.home / '.local/state/farhelm'
        self.state.mkdir(parents=True)
        self.hosts = str(self.state / 'hosts')
        self.table = ''
        self.attempts = 0
        self.context = {'managed_operations': True, 'pass_directory': str(self.pass_dir),
                        'source_checkout': str(self.pass_dir / 'source'), 'signed_inputs': str(self.pass_dir / 'signed'),
                        'previous': 'v0.29.0', 'candidate': 'v0.30.0', 'ssh': {'alias': 'fixture-peer'}}
        self.addCleanup(self.assert_no_private_argument)

    def assert_no_private_argument(self):
        """No retained record of any attempt may carry a child's or another process's command line."""
        for path in self.pass_dir.rglob('*'):
            if path.is_file():
                self.assertNotIn('private-marker', path.read_text(errors='replace'), str(path))

    def host(self, pid, second, child, name='a1'):
        """Model one terminal host and its live child; only the host's socket argument may be kept."""
        return [(pid, 1, second, f'/fixture/Versions/0.29.0/farhelm internal terminal-host --socket {self.hosts}/{name}'),
                (child, pid, second, '/fixture/codex --private-marker')]

    def sessions(self, generation, new=True):
        """Write the old session's supervisor row, and the new agent session's once it exists."""
        path = self.state / 'supervisor.db'
        path.unlink(missing_ok=True)
        with contextlib.closing(sqlite3.connect(path)) as connection, connection:
            connection.execute('CREATE TABLE sessions (id TEXT, name TEXT, generation INTEGER, '
                               'captured_conversation TEXT, token TEXT)')
            rows = [('session-1', 'old', generation, 'conversation-1', 'private-marker')]
            if new:
                rows.append(('session-2', 'new', 1, None, 'private-marker'))
            for row in rows:
                connection.execute('INSERT INTO sessions VALUES (?,?,?,?,?)', row)

    def attempt(self, check_id, pass_id='p0-installer-upgrade', **context):
        """Start one checkpoint's operations, reading the pass state earlier attempts left."""
        value = task()
        value.update(check_id=check_id, pass_id=pass_id, context=dict(self.context, **context))
        self.attempts += 1
        output = self.pass_dir / f'attempt-{self.attempts}' / 'output'
        (output / 'work').mkdir(parents=True)
        def runner(argv, **kwargs):
            """Serve the current modeled process table to the fixed `ps` command only."""
            if argv[0] != '/bin/ps':
                raise AssertionError('unexpected guest command: ' + argv[0])
            return subprocess.CompletedProcess(argv, 0, self.table.encode(), b'')
        return value, output, Operations(value, output, runner=runner, home=self.home)

    def old_fixture(self, *rows):
        """Record the local baseline `old-sessions` keeps: the captured session first, then the processes."""
        self.table = mac_table(*rows)
        self.sessions(generation=1, new=False)
        _, _, operations = self.attempt('old-sessions')
        operations.dispatch('inspect_state')
        return operations.dispatch('terminal_hosts')['observation']['hosts']

    def old_session(self, before, after, generation, before_generation=1, new=True):
        """Run the old-session turn: survival on the pre-Restart table, the final sample on the later one.

By default both tables include the new agent session's row, as in a run where
the new-session check left it running; `new=False` leaves it out, as in a run
where it was gone by then, which nothing in the comparison may depend on.
"""
        value, output, operations = self.attempt('local-old-session')
        operations.dispatch('prior_receipts')
        self.table = mac_table(*before)
        self.sessions(before_generation, new=new)
        survival = operations.dispatch('host_survival')['observation']
        self.table = mac_table(*after)
        self.sessions(generation, new=new)
        operations.dispatch('old_session_after')
        return value, output, survival

    def accept(self, value, output):
        """Apply the import gate to a model's pass claim for this attempt."""
        return managed_result(value, output, {'status': 'pass', 'detail': 'fictional UI observation'})

    def test_old_session_requires_the_same_host_and_child_then_a_restart_onto_a_new_host(self):
        """A replacement that merely restores the screen and resumes the conversation must not pass.

This is the upgrade promise P1 checks for every release: a running agent
session keeps its terminal host across the upgrade, then Restart resumes it in
a new one. The baseline identities reach the later turn only through
retained receipts. A changed start time on the same pid, a new child, another
pid on the same socket name, or a launch generation that moved before the
comparison is a replacement. After the Restart the old host must be gone,
exactly one new host present and the generation later: a leaked old host, no
new host, or no new generation is refused.
"""
        old = self.host(200, 1, 201)
        self.assertEqual(len(self.old_fixture(*old)), 1)
        new = self.host(400, 5, 401, name='b2')
        restarted = self.host(500, 9, 501, name='c3')
        value, output, survival = self.old_session([*old, *new], [*new, *restarted], generation=2)
        self.assertEqual((survival['survived'], survival['old_session']['id']), (True, 'session-1'))
        self.assertEqual(self.accept(value, output)['status'], 'pass')
        with self.subTest(case='the new agent session is gone by the comparison'):
            value, output, survival = self.old_session(old, restarted, generation=2, new=False)
            self.assertIs(survival['survived'], True)
            self.assertEqual(self.accept(value, output)['status'], 'pass')
        for label, replacement in (('restarted host', self.host(200, 7, 201)),
                                   ('new child', [old[0], (202, 200, 1, '/fixture/codex --private-marker')]),
                                   ('other pid, same socket', self.host(210, 7, 211))):
            with self.subTest(replacement=label):
                value, output, survival = self.old_session([*replacement, *new], [*new, *restarted], generation=2)
                self.assertIs(survival['survived'], False)
                with self.assertRaisesRegex(TesterError, 'did not survive'):
                    self.accept(value, output)
        with self.subTest(replacement='relaunched before the comparison'):
            value, output, survival = self.old_session([*old, *new], [*new, *restarted], generation=3,
                                                       before_generation=2)
            self.assertEqual((survival['session_survived'], survival['host_survived']), (False, True))
            with self.assertRaisesRegex(TesterError, 'did not survive'):
                self.accept(value, output)
        for label, after, generation, refusal in (('old host leaked', [*old, *new, *restarted], 2, 'still running'),
                                                  ('no new host', new, 2, 'did not move'),
                                                  ('no new generation', [*new, *restarted], 1, 'restart and resume')):
            with self.subTest(after=label):
                value, output, _ = self.old_session([*old, *new], after, generation)
                with self.assertRaisesRegex(TesterError, refusal):
                    self.accept(value, output)

    def test_early_baseline_sample_can_complete_after_observing_capture(self):
        """A deferred baseline must use the observed captured session before issuing its receipt.

The same attempt continues after the read-only prerequisite response. An
empty early observation cannot count as a completed terminal-host sample.
"""
        self.sessions(generation=1, new=False)
        self.table = mac_table(*self.host(200, 1, 201))
        _, _, operations = self.attempt('old-sessions')
        self.assertEqual(operations.dispatch('terminal_hosts')['status'], 'not-ready')
        self.assertEqual(operations.completed, set())
        self.assertEqual(operations.observations, {})
        operations.dispatch('inspect_state')
        sampled = operations.dispatch('terminal_hosts')
        self.assertEqual(len(sampled['observation']['hosts']), 1)
        self.assertIn('terminal_hosts', operations.completed)
        self.assertEqual(len(operations.readiness_deferrals), 1)
        self.assertIsNone(operations.failure)

    def test_repeated_readiness_deferrals_are_bounded(self):
        """Repeatedly skipping the captured-session observation must end an unproductive attempt."""
        _, output, operations = self.attempt('old-sessions')
        for remaining in (2, 1, 0):
            self.assertEqual(operations.dispatch('terminal_hosts')['remaining_deferrals'], remaining)
        with self.assertRaisesRegex(RuntimeError, 'deferral limit exceeded'):
            operations.dispatch('terminal_hosts')
        self.assertTrue((output / 'managed-failure.json').is_file())
        self.assertNotIn('terminal_hosts', operations.completed)

    def test_decisions_do_not_depend_on_when_the_tester_sampled(self):
        """Out-of-order calls must end in a refusal or an unavailable check, never a pass.

A baseline sampled before the old session's capture could miss its host, a
final sample needs the comparison first, a comparison made after the Restart
sees the legitimate replacement as not surviving, and a final sample taken
before the Restart shows nothing moved.
"""
        old = self.host(200, 1, 201)
        new = self.host(400, 5, 401, name='b2')
        restarted = self.host(500, 9, 501, name='c3')
        self.table = mac_table(*old)
        self.sessions(generation=1, new=False)
        _, _, operations = self.attempt('old-sessions')
        self.assertEqual(operations.dispatch('terminal_hosts')['status'], 'not-ready')
        self.assertNotIn('terminal_hosts', operations.completed)
        self.old_fixture(*old)
        _, _, operations = self.attempt('local-old-session')
        with self.assertRaisesRegex(RuntimeError, 'before observing the old session afterwards'):
            operations.dispatch('old_session_after')
        value, output, survival = self.old_session([*new, *restarted], [*new, *restarted], generation=2,
                                                   before_generation=2)
        self.assertIs(survival['survived'], False, 'a comparison made after the Restart cannot pass')
        with self.assertRaisesRegex(TesterError, 'did not survive'):
            self.accept(value, output)
        value, output, survival = self.old_session([*old, *new], [*old, *new], generation=1)
        self.assertIs(survival['survived'], True)
        with self.assertRaisesRegex(TesterError, 'restart and resume'):
            self.accept(value, output)

    def test_survival_is_compared_once_before_the_restart_replaces_the_host(self):
        """A second comparison after Restart would see the legitimate replacement and overwrite the one that counts."""
        old = self.host(200, 1, 201)
        self.old_fixture(*old)
        _, _, operations = self.attempt('local-old-session')
        self.table = mac_table(*old)
        self.sessions(generation=1)
        operations.dispatch('host_survival')
        with self.assertRaisesRegex(RuntimeError, 'cannot be replayed'):
            operations.dispatch('host_survival')
        self.assertIsNotNone(operations.failure)

    def test_old_sessions_baseline_must_be_exactly_one_host_with_one_child(self):
        """No host, two hosts or a childless host would leave the survival comparison nothing unambiguous to compare.

The previous release must run the old session in a terminal host: an old
session anywhere else is no longer a case this test supports, so the baseline
refuses it rather than recording a comparison that could only fail later.
"""
        old = self.host(200, 1, 201)
        cases = (('no host', ''), ('two hosts', mac_table(*old, *self.host(210, 2, 211, name='z9'))),
                 ('childless host', mac_table(old[0])))
        self.sessions(generation=1, new=False)
        for label, table in cases:
            with self.subTest(case=label):
                self.table = table
                _, _, operations = self.attempt('old-sessions')
                operations.dispatch('inspect_state')
                with self.assertRaisesRegex(RuntimeError, 'exactly one terminal host'):
                    operations.dispatch('terminal_hosts')
                self.assertIsNotNone(operations.failure)
        self.table = mac_table(*old)
        _, _, operations = self.attempt('old-sessions')
        operations.dispatch('inspect_state')
        self.assertEqual(len(operations.dispatch('terminal_hosts')['observation']['hosts']), 1)

    def test_a_baseline_retained_without_a_host_cannot_pass_survival(self):
        """A baseline receipt with no host, which an earlier contract accepted, must not compare as survived.

The baseline sample now refuses that case itself; this is the comparison's own
guard for a retained receipt that does not hold to that refusal.
"""
        self.sessions(generation=1, new=False)
        _, _, operations = self.attempt('old-sessions')
        operations.dispatch('inspect_state')
        operations.receipt('terminal-hosts', {'hosts': [], 'unparsed_lines': 0})
        _, _, operations = self.attempt('local-old-session')
        self.sessions(generation=1)
        with self.assertRaisesRegex(RuntimeError, 'no single terminal host'):
            operations.dispatch('host_survival')
        self.assertIsNotNone(operations.failure)

    def test_old_sessions_pass_needs_one_captured_session_per_host_on_the_previous_release(self):
        """Restart is only offered after capture, so an uncaptured old session cannot carry the later checks.

The sessions must also be on the previous release, which the version premise
checks: started on the candidate, they would show nothing about an upgrade.
"""
        value = dict(task(), check_id='old-sessions', pass_id='p0-installer-upgrade', context=self.context)
        output = self.root / 'old-sessions-output'
        output.mkdir()
        completed = sorted(required_operations('old-sessions', 'p0-installer-upgrade', 'manual'))
        versions = {'installed': '0.29.0', 'bundle': '0.29.0', 'desktop_running': True,
                    'running_versions': ['0.29.0'], 'cli': {'stdout': 'farhelm 0.29.0\n'}}
        def record(remote_sessions):
            """Write the import record with the given remote session rows and one captured local row."""
            write_json(output / 'managed-operations.json', {
                'completed': completed, 'receipts': [], 'continuity': None, 'observations': {
                    'versions': versions,
                    'inspect_state': {'supervisor.db': {'sessions': [{'id': 's', 'captured_conversation': 'c'}]}},
                    'remote_inspect_state': {'supervisor.db': {'sessions': remote_sessions}}}}, replace=True)
        for remote in ([], [{'id': 'r', 'captured_conversation': None}],
                       [{'id': 'r', 'captured_conversation': 'c'}, {'id': 'x', 'captured_conversation': 'd'}]):
            with self.subTest(remote=remote):
                record(remote)
                with self.assertRaisesRegex(TesterError, 'old-session capture'):
                    managed_result(value, output, {'status': 'pass', 'detail': 'fictional'})
        record([{'id': 'r', 'captured_conversation': 'c'}])
        self.assertEqual(managed_result(value, output, {'status': 'pass', 'detail': 'fictional'})['status'], 'pass')
        versions.update(installed='0.30.0', bundle='0.30.0', running_versions=['0.30.0'],
                        cli={'stdout': 'farhelm 0.30.0\n'})
        record([{'id': 'r', 'captured_conversation': 'c'}])
        with self.assertRaisesRegex(TesterError, 'running-version'):
            managed_result(value, output, {'status': 'pass', 'detail': 'fictional'})

    def test_contract_confines_samples_to_their_checkpoints_and_floors_long_turns(self):
        """Only `old-sessions` records the baseline, and only old-session turns compare and sample afterwards.

A comparison offered elsewhere could be run at the wrong moment; a baseline
demanded of an old fixture would hold it to sessions it no longer starts, and
would let a failed old-version agent turn fail that P0 checkpoint. Each
supervisor's upgrade checkpoint observes only its own supervisor. The
checkpoints that wait on genuine agent turns get a longer turn than the
default, never past the tester's maximum.
"""
        installer = 'p0-installer-upgrade'
        baseline = {'inspect_state', 'remote_inspect_state', 'terminal_hosts', 'remote_terminal_hosts'}
        self.assertLessEqual(baseline | {'versions'}, required_operations('old-sessions', installer, 'manual'))
        for pass_id, path in ((installer, 'manual'), ('p0-updater-upgrade', 'ordinary'), ('upgrade-v0.29.0', 'manual')):
            self.assertFalse(baseline & required_operations('old-fixture', pass_id, path))
        # The installer pair and bonus upgrades provision the remote host their
        # later checks upgrade; the updater pair checks discovery only.
        self.assertIn('remote_version', required_operations('old-fixture', installer, 'manual'))
        self.assertNotIn('remote_version', required_operations('old-fixture', 'p0-updater-upgrade', 'ordinary'))
        once = {'host_survival', 'remote_host_survival', 'old_session_after', 'remote_old_session_after'}
        for check in ('old-fixture', 'old-sessions', 'local-supervisor-upgrade', 'remote-supervisor-upgrade',
                      'local-supervisor-agent', 'remote-supervisor-agent', 'reopen'):
            self.assertFalse(once & available_operations(check, installer, 'manual'))
        self.assertEqual(required_operations('local-supervisor-upgrade', installer, 'manual'), {'versions'})
        self.assertEqual(required_operations('remote-supervisor-upgrade', installer, 'manual'), {'remote_version'})
        # The new-session checks sample no terminal: nothing later depends on it.
        self.assertEqual(required_operations('local-supervisor-agent', installer, 'manual'), {'versions'})
        self.assertEqual(required_operations('remote-supervisor-agent', installer, 'manual'), {'remote_version'})
        self.assertEqual(required_operations('local-old-session', installer, 'manual'),
                         {'prior_receipts', 'host_survival', 'old_session_after'})
        self.assertEqual(required_operations('remote-old-session', installer, 'manual'),
                         {'prior_receipts', 'remote_host_survival', 'remote_old_session_after'})
        self.assertFalse({'remote_host_survival', 'remote_old_session_after'}
                         & available_operations('local-old-session', installer, 'manual'))
        self.assertEqual(turn_timeout('old-sessions', installer, 1200), 1800)
        self.assertEqual(turn_timeout('old-fixture', installer, 1200), 1200)
        self.assertEqual(turn_timeout('local-old-session', installer, 3000), 3000)
        self.assertEqual(turn_timeout('old-sessions', installer, 3600), 3600)

    def test_mac_process_rows_keep_only_hosts_in_this_state_directory_and_their_children(self):
        """A socket elsewhere, a nested path or a zombie child is not the session's host; odd lines are counted.

A line that does not parse, such as a command line continued on a new line,
must not end the observation.
"""
        table = mac_table(*self.host(200, 1, 201),
                          (300, 1, 3, '/fixture/farhelm internal terminal-host --socket /tmp/other/hosts/a1'),
                          (301, 300, 3, '-zsh'),
                          (310, 1, 4, f'/fixture/farhelm --socket {self.hosts}/nested/a1'))
        table += '  202   200 Z    Sat Nov  1 12:00:01 2026 (zsh)\n'
        table += 'continued prompt line one two three four five six seven eight\n'
        table += 'x\n'
        rows, unparsed = parse_mac_processes(table)
        self.assertEqual(unparsed, 2)
        self.assertNotIn('private-marker', json.dumps(rows))
        self.assertEqual(select_hosts(rows, self.hosts),
                         [{'pid': 200, 'start': 'Sat Nov 1 12:00:01 2026', 'socket': self.hosts + '/a1',
                           'children': [{'pid': 201, 'start': 'Sat Nov 1 12:00:01 2026'}]}])

    def test_failed_process_scan_retains_no_command_line(self):
        """A failed `ps` can print other processes' arguments; only its status and safe diagnostics may be kept.

The gate still closes, and the failure receipt says how much output was
withheld, so the attempt stays diagnosable without the private table.
"""
        self.sessions(generation=1, new=False)
        value, output, operations = self.attempt('old-sessions')
        operations.dispatch('inspect_state')
        def failing(argv, **kwargs):
            """Return a partial table holding a private argument, with a failing status."""
            return subprocess.CompletedProcess(argv, 1, mac_table(*self.host(200, 1, 201)).encode(),
                                               b'ps: fixture failure\n')
        operations.runner = failing
        with self.assertRaisesRegex(RuntimeError, 'exited 1'):
            operations.dispatch('terminal_hosts')
        self.assertIsNotNone(operations.failure)
        retained = [json.loads(path.read_text()) for path in (output / 'work').glob('managed-*-failed-command.json')]
        self.assertEqual(len(retained), 1)
        self.assertEqual(retained[0]['returncode'], 1)
        self.assertIn('withheld', retained[0]['stdout'])
        self.assertIn('fixture failure', retained[0]['stderr'])

    def test_old_fixtures_sample_hosts_as_a_plain_diagnostic(self):
        """Only `old-sessions` is a baseline; an unprompted sample at an old fixture must not fail the attempt.

No old fixture starts a session any more, so neither the capture premise nor
the one-host rule applies there.
"""
        self.table = mac_table(*self.host(200, 1, 201), *self.host(210, 2, 211, name='z9'))
        for pass_id in ('p0-installer-upgrade', 'p0-updater-upgrade', 'upgrade-v0.29.0'):
            with self.subTest(pass_id=pass_id):
                _, _, operations = self.attempt('old-fixture', pass_id=pass_id)
                self.assertEqual(len(operations.dispatch('terminal_hosts')['observation']['hosts']), 2)
                self.assertIsNone(operations.failure)

    def start_host(self, name):
        """Start an owned stand-in terminal host with one child, and return it with the child's pid.

The host prints its child's pid only after that child has exec'd, so a scan
cannot see a fork still carrying the host's own arguments. Closing the host's
stdin ends both; cleanup tolerates a host the test already stopped.
"""
        code = ('import subprocess,sys\n'
                'c=subprocess.Popen([sys.executable,"-c","import sys;print(\'ready\',flush=True);sys.stdin.read()",'
                '"--private-marker"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)\n'
                'c.stdout.readline()\n'
                'print(c.pid,flush=True)\n'
                'sys.stdin.read()\n'
                'c.stdin.close()\n'
                'c.wait(timeout=10)\n')
        host = subprocess.Popen([sys.executable, '-c', code, '--socket', self.hosts + '/' + name],
                                stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        self.addCleanup(self.stop_host, host)
        if not select.select([host.stdout], [], [], 30)[0]:
            self.fail('owned fixture host did not report its child within 30 seconds')
        return host, int(host.stdout.readline())

    def stop_host(self, host):
        """End an owned stand-in host and its child through stdin, with a bounded wait."""
        if not host.stdin.closed:
            host.stdin.close()
        host.wait(timeout=10)
        if not host.stdout.closed:
            host.stdout.close()

    @unittest.skipUnless(sys.platform == 'linux', 'the remote scan reads Linux /proc')
    def test_remote_side_runs_end_to_end_on_real_linux_processes(self):
        """Drive the remote baseline, survival comparison and final sample over the modeled peer.

The modeled SSH transport runs the exact script texts locally against owned
processes and an explicit child-only HOME, so the remote operation names, the
remote session rows and the private-output path all compose as a real run
would use them. A real process whose last arguments are `--socket` and a path
in the state directory's hosts/ is found with its one real child and kernel
start identities; no child's command line leaves the modeled peer; the
session-row script drops columns outside the contract. A Restart onto a new
host, with the old host gone, passes the import's check.
"""
        old, child = self.start_host('r1')
        self.sessions(generation=3, new=False)
        transported = []
        def runner(argv, **kwargs):
            """Run the pinned-peer script text with this test's fictional home, never the harness environment."""
            self.assertEqual(argv[0], '/usr/bin/ssh')
            result = subprocess.run([sys.executable, '-'], input=kwargs['input'], capture_output=True,
                                    timeout=30, env={'HOME': str(self.home), 'PATH': os.defpath})
            transported.append(result.stdout)
            return result
        def attempt(check_id):
            """Start one remote checkpoint's operations on the shared pass state."""
            value = dict(task(), check_id=check_id, pass_id='p0-installer-upgrade', context=self.context)
            self.attempts += 1
            output = self.pass_dir / f'remote-{self.attempts}/output'
            (output / 'work').mkdir(parents=True)
            return Operations(value, output, runner=runner, home=self.root / 'mac-home')
        operations = attempt('old-sessions')
        rows = operations.dispatch('remote_inspect_state')['observation']['supervisor.db']['sessions']
        self.assertEqual(rows, [{'id': 'session-1', 'name': 'old', 'generation': 3,
                                 'captured_conversation': 'conversation-1'}])
        hosts = operations.dispatch('remote_terminal_hosts')['observation']['hosts']
        self.assertEqual([(entry['pid'], entry['socket']) for entry in hosts], [(old.pid, self.hosts + '/r1')])
        self.assertEqual([entry['pid'] for entry in hosts[0]['children']], [child])
        self.assertEqual(set(hosts[0]['start']), {'start_ticks', 'boot_id'})
        # The new agent session's host is already running at the comparison,
        # so only the Restart's host can count as having appeared since.
        self.start_host('r2')
        self.sessions(generation=3)
        operations = attempt('remote-old-session')
        operations.dispatch('prior_receipts')
        survival = operations.dispatch('remote_host_survival')['observation']
        self.assertIs(survival['survived'], True)
        self.stop_host(old)
        restarted, _ = self.start_host('r3')
        self.sessions(generation=4)
        after = operations.dispatch('remote_old_session_after')['observation']
        self.assertEqual([entry['pid'] for entry in after['appeared_hosts']], [restarted.pid])
        self.assertFalse(after['old_host_present'])
        require_old_session(operations.observations, 'remote')
        self.assertTrue(all(b'private-marker' not in raw for raw in transported))


if __name__ == '__main__':
    unittest.main()
