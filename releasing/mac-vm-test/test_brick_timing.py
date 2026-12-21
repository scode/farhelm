"""Check the host timeline without depending on scheduler speed or a live guest."""

from pathlib import Path
from tempfile import TemporaryDirectory
from types import SimpleNamespace
import unittest

import brick_timing


class HostTiming(unittest.TestCase):
    """Represent separate invocations using just their shared directory and task history."""

    def setUp(self):
        """Use the same task shape for a fresh assignment and a second exchange on that pair."""
        directory = TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.entry = dict(tasks=[])
        self.run_state = SimpleNamespace(directory=Path(directory.name), skydive=True,
                                         data=dict(passes=dict(installer=self.entry, next=dict(tasks=[]))))

    def test_parallel_preparation_is_counted_once(self):
        """Work during the handoff can't extend elapsed time or hide later inter-command gaps."""
        run = self.run_state
        clock = iter([2, 4, 5, 6, 6, 8, 10, 17, 20]).__next__
        with brick_timing.phase(run, 'init', started=0, clock=clock):
            pass
        with brick_timing.phase(run, 'prepare', 'installer', clock=clock):
            with brick_timing.phase(run, 'boot', 'installer', clock=clock):
                pass
        with brick_timing.phase(run, 'warm', 'next', clock=clock):
            pass
        self.entry['tasks'].append(dict(id='first', issued=7, received=11))
        self.entry['pending_task'] = dict(id='second', issued=12, received=16)
        with brick_timing.phase(run, 'cleanup', 'installer', clock=clock):
            pass

        report = brick_timing.report(run)
        self.assertEqual(report['issues'], [])
        self.assertEqual(report['elapsed_seconds'], 20)
        self.assertEqual(report['host_seconds'], 9)
        self.assertEqual(report['handoff_seconds'], 8)
        self.assertEqual(report['overlap_seconds'], 2)
        self.assertEqual(report['unobserved_seconds'], 5)
        self.assertEqual([gap['seconds'] for gap in report['gaps']], [2, 1, 1, 1])
        self.assertEqual([row['task'] for row in report['spans'] if 'task' in row], ['first', 'second'])

    def test_partial_and_failed_commands(self):
        """A failed phase keeps its duration and never stores private exception text.

        A reader racing an active worker sees an open phase. Reading the
        report much later mustn't inflate that duration.
        """
        run = self.run_state
        with self.assertRaisesRegex(RuntimeError, 'private'):
            with brick_timing.phase(run, 'init', started=1, clock=lambda: 3):
                self.assertIn('open phase: init', brick_timing.report(run)['issues'])
                raise RuntimeError('private')
        report = brick_timing.report(run)
        self.assertEqual(report['elapsed_seconds'], 2)
        self.assertEqual(report['spans'][0]['error'], 'RuntimeError')
        self.assertNotIn('private', str(report))
        self.assertEqual(report, brick_timing.report(run))

    def test_bad_timing_cannot_block_status(self):
        """Clock jumps or unreadable diagnostics mustn't prevent evidence review and cleanup."""
        run = self.run_state
        with brick_timing.phase(run, 'init', started=5, clock=lambda: 2):
            pass
        (run.directory / 'host-timing' / 'broken.json').write_text('{')
        report = brick_timing.report(run)
        self.assertIn('unreadable phase', report['issues'])
        self.assertIn('invalid phase or host clock change', report['issues'])
        self.assertEqual(report['spans'], [])
