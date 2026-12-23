"""Synthetic history and probe boundaries. Never inspect the test machine's services."""

import io
import json
from pathlib import Path
import shlex
import signal
import subprocess
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import Mock, patch

import trial_monitor as monitor


PAIR = dict(run_id='test', pass_id='p0-installer-upgrade')


class MonitorTests(unittest.TestCase):
    """Timing tests supply sample times directly so scheduler delays cannot decide them."""

    def test_history(self):
        """A quiet guest leaves sparse heartbeats, and a failed sample forces a new baseline."""
        stream = io.BytesIO()
        history = monitor.History(stream, PAIR)
        good = Mock(return_value={'desktop': []})
        history.sample('mac', good, 0)
        history.sample('mac', good, 1)
        history.sample('mac', good, monitor.HEARTBEAT)
        history.sample('mac', Mock(side_effect=OSError('secret')), monitor.HEARTBEAT + 1)
        history.sample('mac', good, monitor.HEARTBEAT + 2)
        rows = [json.loads(line) for line in stream.getvalue().splitlines()]
        self.assertEqual([row['kind'] for row in rows], ['change', 'heartbeat', 'gap', 'change'])
        self.assertEqual([row['seq'] for row in rows], [1, 2, 3, 4])
        self.assertNotIn(b'secret', stream.getvalue())

    def test_full(self):
        """A noisy guest cannot evict earlier samples or consume the final explanation."""
        stream = io.BytesIO()
        history = monitor.History(stream, PAIR)
        history.emit('mac', 'change', {'installed': None})
        with self.assertRaises(OverflowError):
            history.emit('mac', 'change', {'oversize': 'X' * monitor.HISTORY_LIMIT})
        history.emit('monitor', 'stop', {'reason': 'history full'})
        self.assertLessEqual(stream.tell(), monitor.HISTORY_LIMIT)
        self.assertEqual([json.loads(line)['seq'] for line in stream.getvalue().splitlines()], [1, 2])

    def test_interrupted(self):
        """A missing acknowledgment, changed identity or torn write cannot pass as clean shutdown."""
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            with (root / 'events').open('xb') as stream:
                history = monitor.History(stream, PAIR)
                history.emit('mac', 'change', {})
                history.emit('monitor', 'stop', {'reason': 'requested'})
            self.assertFalse(monitor.read_history(root, PAIR)[1])
            (root / 'done').touch()
            self.assertTrue(monitor.read_history(root, PAIR)[1])
            self.assertEqual(monitor.read_history(root, dict(PAIR, run_id='other')), ([], False))
            with (root / 'events').open('ab') as stream:
                stream.write(b'{')
            prefix, healthy = monitor.read_history(root, PAIR)
            self.assertFalse(healthy)
            self.assertEqual(len(prefix), 2)

    def test_local(self):
        """Installation can change underneath a running desktop. Preserve both identities separately."""
        with tempfile.TemporaryDirectory() as temporary:
            home = Path(temporary)
            contents = home / 'Applications/Farhelm.app/Contents'
            (contents / 'Versions').mkdir(parents=True)
            (contents / 'Versions/installed').write_text('1.2.3-rc.4\n')
            stamp = 'Wed Jan  7 12:00:00 2026'
            output = (f'10 1 {stamp} {contents}/MacOS/farhelm-desktop\n'
                      f'11 10 {stamp} {contents}/Versions/1.2.2/farhelm\n'
                      f'12 1 {stamp} /other/private-process\n')
            value = monitor.local(home, Mock(return_value=subprocess.CompletedProcess([], 0, output.encode())))
            self.assertEqual(value['installed'], '1.2.3-rc.4')
            self.assertEqual(value['desktop'], [dict(pid=10, parent=1, started='Wed Jan 7 12:00:00 2026')])
            self.assertEqual([row['version'] for row in value['payloads']], ['1.2.2'])
            self.assertNotIn('private-process', json.dumps(value))

    def test_remote(self):
        """A clean guest has no unit. Losing SSH must not count as another clean observation."""
        absent = b'LoadState=not-found\n'
        output = b'LoadState=loaded\nActiveState=active\nSubState=running\nMainPID=7\nExecMainStartTimestampMonotonic=123\n'
        replies = [subprocess.CalledProcessError(4, 'ssh', absent), absent, output,
                   subprocess.CalledProcessError(255, 'ssh', absent), subprocess.CalledProcessError(4, 'ssh', b'')]
        with patch.object(monitor, 'peer', side_effect=replies) as peer:
            self.assertEqual(monitor.service('fixture'), {'load': 'not-found'})
            self.assertEqual(monitor.service('fixture'), {'load': 'not-found'})
            value = monitor.service('fixture')
            for _ in range(2):
                with self.assertRaises(subprocess.CalledProcessError):
                    monitor.service('fixture')
        self.assertEqual(peer.call_args.args[0], 'fixture')
        self.assertIn('LoadState', peer.call_args.args[-1])
        self.assertEqual(value, dict(active='active', sub='running', pid=7, started_us=123))

    def test_delayed_peer(self):
        """A pending SSH probe must let the Mac sample again and drain before stop acknowledgment."""
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            future = Mock()
            future.done.return_value = False

            def drain():
                self.assertTrue((root / 'stop').exists())
                self.assertFalse((root / 'done').exists())
                return {'pid': 42}

            def advance(_):
                self.assertTrue((root / 'ready').exists())
                if local.call_count == 2:
                    (root / 'stop').touch()

            future.result.side_effect = drain
            with patch.object(monitor, 'ThreadPoolExecutor') as pool, \
                    patch.object(monitor, 'local', side_effect=[{'pid': 1}, {'pid': 2}]) as local, \
                    patch.object(monitor.time, 'monotonic', return_value=1), \
                    patch.object(monitor.time, 'sleep', side_effect=advance):
                worker = pool.return_value.__enter__.return_value
                worker.submit.return_value = future
                monitor.watch(root, PAIR, 'fixture')
            worker.submit.assert_called_once_with(monitor.service, 'fixture')
            events, healthy = monitor.read_history(root, PAIR)
            self.assertTrue(healthy)
            self.assertEqual([(e['source'], e['observations'].get('pid')) for e in events],
                             [('mac', 1), ('mac', 2), ('linux', 42), ('monitor', None)])

    def test_journal_bound(self):
        """Limit even a single huge message before transport, preserving upstream failures."""
        def fixture(alias, *command):
            # Substitute stdin for journalctl before running the fixed tail in a local shell.
            argv = shlex.split(' '.join(command))
            reader, separator, tail = argv[-1].partition('|')
            self.assertTrue(reader.startswith('journalctl '))
            self.assertEqual(separator, '|')
            argv[-1] = f'cat |{tail}'
            output = subprocess.run(argv, input=b'X' * 50000 + b'error', capture_output=True,
                                    timeout=5, check=True).stdout
            self.assertEqual(len(output), 32768)
            argv[-1] = f'false |{tail}'
            self.assertNotEqual(subprocess.run(argv, capture_output=True, timeout=5).returncode, 0)
            return output

        with tempfile.TemporaryDirectory() as temporary, patch.object(monitor, 'peer', side_effect=fixture):
            result = monitor.diagnostics(Path(temporary), Path(temporary), 'fixture')
        self.assertEqual(result['linux']['matching_lines'], {'error': 1})

    def test_export_before_stage(self):
        """Failed preparation can still collect logs without inventing a successful observer."""
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            ops = SimpleNamespace(pass_dir=root, home=root, task=PAIR, context={'ssh': {'alias': 'fixture'}})
            with patch.object(monitor, 'peer', side_effect=subprocess.TimeoutExpired('ssh', 6)):
                result = monitor.finish(ops)
            self.assertFalse(result['healthy'])
            self.assertEqual(result['events'], [])
            self.assertEqual(result['diagnostics']['linux'], 'unavailable')
            self.assertFalse((root / 'monitor').exists())

    def test_logs(self):
        """Diagnostic labels must survive redaction, but no part of a token may travel with them."""
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / 'signed-inputs').mkdir()
            (root / 'signed-inputs/install.log').write_bytes(b'X' * 40000 + b'install failed: secret')
            with patch.object(monitor, 'peer', return_value=b'supervisor timeout: secret'):
                result = monitor.diagnostics(root, root, 'fixture')
            self.assertEqual(result['installer']['sample_bytes'], 32768)
            self.assertEqual(result['installer']['matching_lines'], {'install': 1, 'failed': 1})
            self.assertEqual(result['linux']['recent'], [['supervisor', 'timeout']])
            self.assertEqual(result['desktop'], 'unavailable')
            self.assertNotIn('secret', json.dumps(result))

    def test_skydive_warms_only_the_import(self):
        """A cold Swift cache can delay every clone. Never start the panel or wait for it here."""
        with patch.object(monitor.subprocess, 'run') as tools, patch.object(monitor.subprocess, 'Popen') as spawn:
            with monitor.warm_panel(PAIR) as trial:
                self.assertIsNone(trial)
            tools.assert_not_called()
            spawn.assert_not_called()
            with monitor.warm_panel(dict(PAIR, task_id='formal')) as child:
                self.assertIs(child, spawn.return_value)
                self.assertEqual(spawn.call_args.args[0], ['/usr/bin/swift', '-e', 'import AppKit'])
                self.assertTrue(spawn.call_args.kwargs['start_new_session'])
                child.wait.assert_not_called()
                child.poll.return_value = 0
            child.wait.assert_not_called()

    def test_warmup_interruption(self):
        """Early export must retire a slow compiler, even when sampling raised."""
        with (patch.object(monitor.subprocess, 'run'), patch.object(monitor.subprocess, 'Popen') as spawn,
              patch.object(monitor.os, 'killpg') as kill):
            child = spawn.return_value
            child.poll.return_value = None
            with self.assertRaises(OverflowError), monitor.warm_panel(dict(PAIR, task_id='formal')):
                raise OverflowError
            kill.assert_called_once_with(child.pid, signal.SIGKILL)
            child.wait.assert_called_once_with(timeout=2)

    def test_missing_tools(self):
        """An incomplete fixture must never trigger the developer tools installer to warm the cache."""
        with (patch.object(monitor.subprocess, 'run', side_effect=OSError),
              patch.object(monitor.subprocess, 'Popen') as spawn,
              monitor.warm_panel(dict(PAIR, task_id='formal')) as child):
            self.assertIsNone(child)
            spawn.assert_not_called()
