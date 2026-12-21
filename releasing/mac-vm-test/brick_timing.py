"""Host wall time across separate invocations of the supervised brick test.

The foreground Tart owner lives through entire assignments. Only instrument
the work it does, or its lifetime will hide the very gaps we're looking for.
A task's existing guest timeline answers a different question. In particular,
don't add guest command seconds to an interval that already contains them.
"""

from contextlib import contextmanager
import json
import math
import sys
import time
import uuid

from control import atomic_json


def initialized(run, started):
    """Include planning in runs that reached durable workflow creation."""
    with phase(run, 'init', started=started):
        pass


@contextmanager
def phase(run, name, pair=None, *, started=None, clock=time.time):
    """Give each invocation its own file so overlapping workers can't lose updates.

    Write the start separately so killing a worker leaves an open interval.
    A missing timing file must never turn a completed command into a retry
    or prevent the owner from supervising a partially started pair.
    """
    if not run.skydive:
        yield
        return

    path = run.directory / 'host-timing' / f'{uuid.uuid4()}.json'
    # CLI timing begins before the command validates its arguments.
    # Don't persist arbitrary command-line text from a rejected invocation.
    row = dict(phase=name, pair=pair if pair in run.data['passes'] else None,
               started=clock() if started is None else started)

    def save():
        """Keep diagnostic writes independent of the workflow lock and its verdict."""
        try:
            path.parent.mkdir(mode=0o700, exist_ok=True)
            atomic_json(path, row)
        except OSError as error:
            print(f'Host timing unavailable for {name}: {error}', file=sys.stderr)

    save()
    try:
        yield
    except BaseException as error:
        # Errors can include guest output. The class is enough to locate
        # the failed transition in the private journal.
        row['error'] = type(error).__name__
        raise
    finally:
        row['ended'] = clock()
        save()


def coverage(rows):
    """Return the duration of the union of intervals and the gaps in that union.

    A phase may be inside another phase, or overlap a different worker.
    Neither should make a 30-second boot count for more than 30 seconds.
    """
    gaps = []
    seconds = 0
    until = None
    for row in sorted(rows, key=lambda item: item['started']):
        start, end = row['started'], row['ended']
        if until is None or start > until:
            if until is not None:
                gaps.append(dict(started=until, ended=start, seconds=start - until))
            until = start
        seconds += max(0, end - until)
        until = max(until, end)
    return seconds, gaps


def report(run):
    """Measure through the last observation, so a later status query adds no time.

    The assignment interval includes chat and transcription. We cannot tell
    how long Skydive was actually active. Open intervals carry no guessed
    duration. A clock correction may invalidate an interval, in which case
    leave it out and flag the gap in the diagnostics.
    """
    spans = []
    issues = []
    try:
        for path in (run.directory / 'host-timing').glob('*.json'):
            try:
                spans.append(json.loads(path.read_text()))
            except (OSError, ValueError, RecursionError):
                issues.append('unreadable phase')
    except OSError:
        issues.append('unreadable timing directory')

    for pair, entry in run.data['passes'].items():
        for task in [*entry['tasks'], entry.get('pending_task') or {}]:
            if 'issued' in task:
                spans.append(dict(phase='handoff', pair=pair, task=task['id'],
                                  started=task['issued'], ended=task.get('received')))

    complete = []
    for row in spans:
        try:
            if not isinstance(row['phase'], str) or not math.isfinite(row['started']):
                raise ValueError
            if row.get('ended') is None:
                issues.append(f"open phase: {row['phase']}")
                continue
            if not math.isfinite(row['ended']) or row['ended'] < row['started']:
                raise ValueError
        except (KeyError, ValueError, TypeError, OverflowError):
            issues.append('invalid phase or host clock change')
            continue
        row['seconds'] = row['ended'] - row['started']
        complete.append(row)
    complete.sort(key=lambda item: item['started'])
    if not any(row['phase'] == 'init' for row in complete):
        issues.append('missing initialization time')
    host, _ = coverage(row for row in complete if row['phase'] != 'handoff')
    handoff, _ = coverage(row for row in complete if row['phase'] == 'handoff')
    observed, gaps = coverage(complete)
    unknown = sum(gap['seconds'] for gap in gaps)
    return dict(elapsed_seconds=observed + unknown, host_seconds=host,
                handoff_seconds=handoff, overlap_seconds=max(0, host + handoff - observed),
                unobserved_seconds=unknown, gaps=gaps, spans=complete, issues=issues)
