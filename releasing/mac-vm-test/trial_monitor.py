"""Observe the assigned pair from its Mac while the operator owns the desktop.

These samples explain what happened between synchronous checks. Even a
gap-free trace can miss a short-lived state. Never use it in place of a gate.
Keep this process independent of Operations.command. Its failure path writes
cached managed state, which could undo another process's launch log selection.
"""

from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager, suppress
import json
import os
from pathlib import Path
import re
import shlex
import signal
import subprocess
import sys
import time


# Leave room in the shared export for diagnostics and the gate receipts.
HISTORY_LIMIT = 64 * 1024
HEARTBEAT = 30
SAMPLE = 1
REMOTE_PERIOD = 5
REMOTE_TIMEOUT = 6
SERVICE = 'farhelm-supervisor.service'
# The host compares the app's start time from these samples with the one the
# gates read, as text. `ps` prints it in the caller's language and time zone,
# so both use exactly this environment.
PS_ENV = {'LC_ALL': 'C', 'TZ': 'UTC'}


def local(home, run=subprocess.run):
    """Keep only the install marker and process identities from the owned app bundle.

    The bundle path doesn't identify the running desktop version. In particular
    its installed marker changes while the old desktop is still on screen.
    """
    contents = home / 'Applications/Farhelm.app/Contents'
    marker = contents / 'Versions/installed'
    version = None
    if marker.is_file():
        with marker.open('rb') as stream:
            version = stream.read(80).strip().decode('ascii')
        if not re.fullmatch(r'\d+\.\d+\.\d+(?:-(?:rc|dev)\.\d+)?', version):
            raise ValueError('unrecognized marker')
    output = run(['/bin/ps', '-axwwo', 'pid=,ppid=,lstart=,comm='], capture_output=True,
                 check=True, timeout=3, env=PS_ENV).stdout
    desktop, payloads = [], []
    for line in output.decode(errors='replace').splitlines():
        fields = line.split(maxsplit=7)
        if len(fields) != 8:
            continue
        pid, parent, *start, program = fields
        identity = {'pid': int(pid), 'parent': int(parent), 'started': ' '.join(start)}
        if program == str(contents / 'MacOS/farhelm-desktop'):
            desktop.append(identity)
        elif match := re.fullmatch(re.escape(str(contents / 'Versions')) +
                                   r'/(\d+\.\d+\.\d+(?:-(?:rc|dev)\.\d+)?)/farhelm', program):
            # Terminal hosts can use this same binary. The synchronous version
            # probe checks which of these processes is actually the supervisor.
            payloads.append(dict(identity, version=match[1]))
    return dict(installed=version, desktop=desktop, payloads=payloads)


def peer(alias, *command, run=subprocess.run):
    """Only the fixed service queries below cross the pair's pinned SSH connection."""
    return run(['/usr/bin/ssh', '-o', 'BatchMode=yes', '-o', 'StrictHostKeyChecking=yes',
                alias, *command], stdin=subprocess.DEVNULL, capture_output=True, check=True,
               timeout=REMOTE_TIMEOUT).stdout


def service(alias):
    """Sample service transitions independently of registration in Farhelm."""
    try:
        output = peer(alias, 'systemctl', '--user', 'show', SERVICE,
                      '--property=LoadState,ActiveState,SubState,MainPID,ExecMainStartTimestampMonotonic')
    except subprocess.CalledProcessError as exc:
        # Before provisioning, systemctl can print a valid absent observation
        # and exit 4. An empty reply or a failed SSH connection proves nothing.
        if exc.returncode != 4 or b'LoadState=not-found' not in (exc.stdout or b'').splitlines():
            raise
        output = exc.stdout
    fields = dict(line.split('=', 1) for line in output.decode().splitlines())
    if fields['LoadState'] == 'not-found':
        return {'load': 'not-found'}
    active, sub = fields['ActiveState'], fields['SubState']
    if not all(re.fullmatch('[a-z-]{1,32}', state) for state in (active, sub)):
        raise ValueError('unrecognized service state')
    return dict(active=active, sub=sub, pid=int(fields['MainPID']),
                started_us=int(fields['ExecMainStartTimestampMonotonic']))


def summarize(data):
    """Only allowlisted event labels leave the guest. Log lines can include tokens."""
    labels = ('install', 'update', 'override', 'restart', 'supervisor', 'connect',
              'timeout', 'refused', 'failed', 'error', 'warn', 'panic')
    rows = [[label for label in labels if label.encode() in line] for line in data.lower().splitlines()]
    counts = Counter(label for row in rows for label in row)
    return {'sample_bytes': len(data), 'matching_lines': dict(counts),
            'recent': [row for row in rows if row][-10:]}


def diagnostics(root, home, alias):
    """Report gaps explicitly. The app's restart does not guarantee redirected stderr."""
    # Operations.perform numbers launches by counting files. Each contributes
    # a stdout and a stderr, so the override is launch-2 unless the first
    # launch only produced one stream.
    logs = root / 'managed-logs'
    files = {'installer': root / 'signed-inputs/install.log',
             'previous_installer': root / 'old-signed-inputs/install.log',
             'desktop': logs / 'launch-0.stderr',
             'override': logs / 'launch-1.stderr' if (logs / 'launch-1.stderr').exists() else logs / 'launch-2.stderr',
             'supervisor': home / '.local/state/farhelm/supervisor.log'}
    result = {'relaunch': 'no dedicated stderr capture'}
    for name, path in files.items():
        result[name] = 'unavailable'
        try:
            if path.is_file() and not path.is_symlink():
                with path.open('rb') as stream:
                    offset = max(0, os.fstat(stream.fileno()).st_size - 32768)
                    stream.seek(offset)
                    result[name] = dict(summarize(stream.read(32768)), offset=offset)
        except OSError:
            continue
    try:
        # Bound the bytes before SSH transports them. A successful tail cannot
        # turn a failed journal read into a report of an empty log.
        pipeline = (f'journalctl --user -u {SERVICE} -n 64 --no-pager --quiet --output=short '
                    '2>/dev/null | tail -c 32768')
        output = peer(alias, '/bin/bash', '-o', 'pipefail', '-c', shlex.quote(pipeline))
        result['linux'] = summarize(output[-32768:]) if output else 'no records'
    except (OSError, subprocess.SubprocessError):
        result['linux'] = 'unavailable'
    return result


class History:
    """One writer, one clock, with enough reserved space to explain an early exit."""

    def __init__(self, stream, identity):
        self.stream = stream
        self.identity = identity
        self.sequence = 0
        self.last = {}

    def emit(self, source, kind, observations):
        """Stop before exhausting the transport budget. Never rotate away early evidence."""
        event = dict(self.identity, seq=self.sequence + 1, at=time.time(), source=source,
                     kind=kind, observations=observations)
        row = json.dumps(event).encode() + b'\n'
        if self.stream.tell() + len(row) > HISTORY_LIMIT - (0 if kind == 'stop' else 512):
            raise OverflowError('history full')
        self.stream.write(row)
        self.stream.flush()
        self.sequence += 1

    def sample(self, source, probe, now):
        """Keep changes, sparse liveness and probe failures without subprocess output."""
        try:
            value = probe()
        except (OSError, ValueError, KeyError, subprocess.SubprocessError) as exc:
            self.emit(source, 'gap', {'error': type(exc).__name__})
            self.last.pop(source, None)
            return
        previous, when = self.last.get(source, (None, 0))
        if previous != value:
            self.emit(source, 'change', value)
        elif now - when >= HEARTBEAT:
            self.emit(source, 'heartbeat', {})
        else:
            return
        self.last[source] = value, now


@contextmanager
def warm_panel(identity):
    """Populate Swift's module cache while the assignment is on its way.

    The monitor and Terminal run as the same guest user. Importing AppKit
    exercises the cold compiler path without creating an application or
    reading the assignment. Leave the real launch and all checks to Terminal
    even if this speculative import fails or is still running.
    """
    child = None
    if 'task_id' in identity:  # Only formal Skydive assignments use the panel.
        with suppress(OSError, subprocess.SubprocessError):
            # Avoid invoking the command-line tools installer on an incomplete fixture.
            subprocess.run(['/usr/bin/xcode-select', '-p'], check=True, timeout=2,
                           stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            child = subprocess.Popen(['/usr/bin/swift', '-e', 'import AppKit'],
                                     stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                                     stderr=subprocess.DEVNULL, start_new_session=True)
    try:
        yield child
    finally:
        if child and child.poll() is None:
            # Stop the compiler too if the Swift driver spawned one. The
            # unreaped session leader still pins this process group.
            with suppress(ProcessLookupError):
                os.killpg(child.pid, signal.SIGKILL)
            child.wait(timeout=2)


def watch(root, identity, alias):
    """A slow Linux query must not hide a Mac restart. Keep at most one in flight.

    The time on a Linux event is when the Mac collected the result. A delayed
    reply can't establish ordering with a desktop action inside that interval.
    """
    with (root / 'events').open('xb') as stream:
        history = History(stream, identity)
        try:
            with ThreadPoolExecutor(max_workers=1) as worker, warm_panel(identity) as compiler:
                remote = None
                next_remote = last = time.monotonic()
                while not (root / 'stop').exists():
                    now = time.monotonic()
                    if now - last > 2 * SAMPLE:
                        history.emit('mac', 'gap', {'seconds': now - last})
                    last = now
                    history.sample('mac', lambda: local(Path.home()), now)
                    if compiler and (code := compiler.poll()) is not None:
                        # Record the first sample observing completion, without compiler output.
                        history.emit('panel-import', 'change', {'exit': code})
                        compiler = None
                    if remote and remote.done():
                        history.sample('linux', remote.result, now)
                        remote = None
                    if not remote and now >= next_remote and identity['pass_id'] != 'p1-remote-mac':
                        remote = worker.submit(service, alias)
                        next_remote = now + REMOTE_PERIOD
                    if 'mac' in history.last and not (root / 'ready').exists():
                        (root / 'ready').touch()
                    time.sleep(max(0, SAMPLE - (time.monotonic() - now)))
                if remote:
                    history.sample('linux', remote.result, time.monotonic())
        except OverflowError:
            history.emit('monitor', 'stop', {'reason': 'history full'})
        else:
            history.emit('monitor', 'stop', {'reason': 'requested'})
    (root / 'done').touch()


def identity(ops):
    """A run can retain several pairs, each with its own event sequence."""
    result = {name: ops.task[name] for name in ('run_id', 'pass_id')}
    if 'skydive' in ops.task.get('context', {}):
        result['task_id'] = ops.task['task_id']
    return result


def start(ops):
    """Detach from the staging channel only after reserving a fresh private directory."""
    directory = ops.pass_dir / 'monitor'
    directory.mkdir(mode=0o700)
    child = subprocess.Popen([sys.executable, '-B', str(Path(__file__).resolve()),
                              json.dumps(identity(ops)), ops.context['ssh']['alias']],
                             cwd=directory, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                             stderr=subprocess.DEVNULL, start_new_session=True)
    deadline = time.monotonic() + 8
    while time.monotonic() < deadline and child.poll() is None:
        if (directory / 'ready').exists():
            return
        time.sleep(0.1)
    (directory / 'stop').touch()
    raise RuntimeError('trial monitor failed to start')


def read_history(directory, expected):
    """Keep an interrupted prefix for diagnosis without calling it a clean export."""
    events = []
    try:
        with (directory / 'events').open('rb') as stream:
            for line in stream.read(HISTORY_LIMIT + 1).splitlines():
                event = json.loads(line)
                if (not isinstance(event, dict) or event.get('seq') != len(events) + 1
                        or any(event.get(key) != value for key, value in expected.items())
                        or event.get('kind') not in ('change', 'heartbeat', 'gap', 'stop')):
                    break
                events.append(event)
            else:
                if (stream.tell() <= HISTORY_LIMIT and (directory / 'done').exists()
                        and any(row.get('source') == 'mac' and row['kind'] == 'change' for row in events)
                        and events[-1]['kind'] == 'stop'
                        and events[-1].get('observations') == {'reason': 'requested'}):
                    return events, True
    except (OSError, ValueError):
        pass
    return events, False


def finish(ops):
    """Stop by private file, never by a PID carried across an operator handoff."""
    directory = ops.pass_dir / 'monitor'
    if directory.is_dir():
        (directory / 'stop').touch()
        deadline = time.monotonic() + REMOTE_TIMEOUT + 6
        while not (directory / 'done').exists() and time.monotonic() < deadline:
            time.sleep(0.1)
    events, healthy = read_history(directory, identity(ops))
    return dict(events=events, healthy=healthy,
                gaps=[event['seq'] for event in events if event['kind'] == 'gap'],
                diagnostics=diagnostics(ops.pass_dir, ops.home, ops.context['ssh']['alias']))


if __name__ == '__main__':
    os.umask(0o077)
    watch(Path.cwd(), json.loads(sys.argv[1]), sys.argv[2])
