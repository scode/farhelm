#!/usr/bin/env python3
"""Keep release-test commands and evidence outside the UI model's discretion.

The model chooses native UI actions and reports what it sees. This process owns
the finite command vocabulary, durable receipts and native-tool forwarding. A
failed operation closes the action gate before another tool call can execute;
returning an error to the model alone would still let a batched click run.
An explicitly identified read-only prerequisite can instead defer its sample:
it produces no acceptance receipt, and the model can establish the prerequisite.
"""

import argparse
import calendar
from collections import deque
import hashlib
import inspect
import json
import os
from pathlib import Path
import plistlib
import re
import shlex
import subprocess
import sys
import time
from urllib.request import urlopen

from checkpoint_contract import (ANNOUNCEMENTS_TEST_PATH, REMOTE_MAC_PASS, SIDES,
                                 available_operations, fixed_operations, host_identity,
                                 prerequisite_checks, require_applicable_operation,
                                 require_remote_host_start, require_reopen_transition)
from guest_ui import NativeUI, tool_definition, wait_running
from window_geometry import calibrate, select_frame


LIMIT = 512 * 1024
READINESS_DEFERRAL_LIMIT = 3


class ObservationNotReady(RuntimeError):
    """A read-only sample was requested before its prerequisite, without changing state.

Only explicitly classified observation guards use this exception. Transport,
command, native input and uncertain-action failures must keep the fatal gate.
"""


OPERATIONS = ('prerequisites', 'verify_candidate', 'verify_previous', 'fixture_clean', 'install_candidate',
              'install_previous', 'launch', 'launch_override', 'versions', 'remote_version',
              'announcements_feed', 'launch_announcements', 'relaunch_announcements',
              'remote_host_before', 'remote_host_after',
              'update_logs', 'public_latest', 'inspect_state', 'remote_inspect_state', 'terminal_hosts',
              'remote_terminal_hosts', 'host_survival', 'remote_host_survival', 'old_session_after',
              'remote_old_session_after', 'continuity_command',
              'continuity_before', 'continuity_remote_after',
              'continuity_reopen_before', 'continuity_reopen_after', 'prior_receipts', 'window_frame', 'finder_frame')
# Only the test's session identity columns. Schema introspection drops any
# absent column, so older releases' databases keep the same observation
# contract. A session's terminal is observed through its host process, never a
# stored column: the old-session checks compare processes, not what a row says.
SESSION_COLUMNS = ('id', 'name', 'generation', 'captured_conversation', 'conversation_source')
# Like remote_version's default install path, the Linux scripts assume the
# default state directory, `~/.local/state/farhelm`. A base that gave the
# provisioned supervisor an XDG_STATE_HOME would need them to follow it.
REMOTE_INSPECT = '''from pathlib import Path
import contextlib,json,sqlite3
p=Path.home()/'.local/state/farhelm/supervisor.db'
wanted=%r
observed={'present':False}
if p.is_file():
 with contextlib.closing(sqlite3.connect(p.as_uri()+'?mode=ro',uri=True)) as c:
  actual={row[1] for row in c.execute('PRAGMA table_info(sessions)')}
  columns=[name for name in wanted if name in actual]
  observed={'sessions':[dict(zip(columns,row)) for row in c.execute('SELECT '+','.join(columns)+' FROM sessions LIMIT 100')]} if columns else {}
print(json.dumps({'supervisor.db':observed}))
''' % (SESSION_COLUMNS,)
# Linux has exact argv (NUL-separated) and kernel start ticks. The script itself
# keeps only hosts whose last two arguments are `--socket` and a path in this
# state directory's hosts/, plus their direct children, and sends no other
# command line, not even the children's, off the guest.
REMOTE_HOSTS = '''from pathlib import Path
import json
prefix=str(Path.home()/'.local/state/farhelm/hosts')+'/'
boot=Path('/proc/sys/kernel/random/boot_id').read_text().strip()
rows=[]
for entry in Path('/proc').iterdir():
 if not entry.name.isdigit():
  continue
 try:
  argv=[part.decode(errors='replace') for part in (entry/'cmdline').read_bytes().split(b'\\0') if part]
  fields=(entry/'stat').read_text().rsplit(')',1)[1].split()
  row=dict(pid=int(entry.name),ppid=int(fields[1]),start=dict(start_ticks=int(fields[19]),boot_id=boot))
 except (OSError,ValueError,IndexError):
  continue
 if fields[0] in ('Z','X'):
  continue
 socket=argv[-1] if len(argv)>=2 and argv[-2]=='--socket' else ''
 row['args']=' --socket '+socket if socket.startswith(prefix) else ''
 rows.append(row)
hosts={row['pid'] for row in rows if row['args']}
print(json.dumps(dict(hosts_dir=prefix[:-1],rows=[row for row in rows if row['pid'] in hosts or row['ppid'] in hosts])))
'''


def parse_mac_processes(table):
    """Read `ps -o pid=,ppid=,stat=,lstart=,args=` rows: host candidates and their children, plus a skip count.

`lstart` is the kernel's process start time printed to the second under the C
locale: with the pid it is the Mac's platform start identity here, since pid
reuse within one second on a quiet guest is not a realistic collision. Zombies
are not live processes. A line that does not parse (a command line with an
unescaped newline, say) is skipped and counted rather than ending the
observation: hosts and their children always parse. Only processes whose
arguments contain ` --socket ` keep their command line here, and children keep
none; `select_hosts` then keeps nothing but a matching socket path, so no
other process's arguments reach a receipt.
"""
    rows, unparsed = [], 0
    for line in table.splitlines():
        parts = line.split(None, 8)
        try:
            pid, ppid = int(parts[0]), int(parts[1])
        except (ValueError, IndexError):
            unparsed += 1
            continue
        if len(parts) < 8:
            unparsed += 1
            continue
        if parts[2].startswith('Z'):
            continue
        rows.append({'pid': pid, 'ppid': ppid, 'start': ' '.join(parts[3:8]),
                     'args': parts[8] if len(parts) == 9 else ''})
    hosts = {row['pid'] for row in rows if ' --socket ' in row['args']}
    kept = [dict(row, args=row['args'] if row['pid'] in hosts else '') for row in rows
            if row['pid'] in hosts or row['ppid'] in hosts]
    return kept, unparsed


def select_hosts(rows, hosts_dir):
    """Identify terminal hosts by their socket in the supervisor's host directory, with their children.

A host's only argument is its socket (crates/terminal-host/SPEC.md, "Command line and
child spec"), and the supervisor keeps those sockets directly in
`<state dir>/hosts/`. Matching that, rather than a program name, keeps the
observation independent of which build started the host. Children are reported
as found; whether exactly one live child is required is the caller's premise.
"""
    prefix = hosts_dir.rstrip('/') + '/'
    hosts = []
    for row in rows:
        _, marker, socket = row['args'].rpartition(' --socket ')
        name = socket[len(prefix):]
        if not marker or not socket.startswith(prefix) or not name or '/' in name:
            continue
        children = sorted(({'pid': child['pid'], 'start': child['start']} for child in rows
                           if child['ppid'] == row['pid']), key=lambda child: child['pid'])
        hosts.append({'pid': row['pid'], 'start': row['start'], 'socket': socket, 'children': children})
    return sorted(hosts, key=lambda host: host['pid'])


def remote_host_snapshot(home=None, proc=None):
    """Observe installed resources without depending on a registered Farhelm host.

The same read-only probe runs over pinned SSH before and after the GUI action.
Check the user manager first: an absent unit is evidence only when its manager
answered, not when SSH or the session bus failed. No database contents or
authentication files enter this receipt.

`farhelm_pids` lists every process whose executable link points into
Farhelm's private lib directory (the supervisor and its terminal hosts alike,
a deleted binary included), matched against the path both as spelled and
resolved, since procfs reports the resolved one. Uninstall must leave none: a
removed unit with a supervisor or terminal host still running is not a
complete uninstall. `stdio_proxy_pids` identifies the subset tied to an SSH
connection, which may exit when Remove forgets that connection. Keep only the
PIDs in both lists. Farhelm's own processes run as this user, so links this
user cannot read are skipped. A missing command line leaves the PID in the
full list without assigning the proxy role unless its executable has also
disappeared since the first read.

`session_ids` are the kept database's session ids, read read-only, so an
uninstall that emptied or replaced the database cannot pass as one that kept
the data; an unreadable database reads as None.
"""
    import contextlib
    import os
    import sqlite3
    home = Path.home() if home is None else Path(home)
    proc = Path('/proc') if proc is None else Path(proc)
    manager = subprocess.run(['systemctl', '--user', 'show', '--property=Version', '--value'],
                             capture_output=True, text=True, timeout=20)
    if manager.returncode or not manager.stdout.strip():
        raise RuntimeError('remote user manager is unavailable')
    service = subprocess.run(['systemctl', '--user', 'show', 'farhelm-supervisor.service',
                              '--property=LoadState,ActiveState,SubState,MainPID'],
                             capture_output=True, text=True, timeout=20)
    fields = dict(line.split('=', 1) for line in service.stdout.splitlines() if '=' in line)
    if (not {'LoadState', 'ActiveState', 'SubState', 'MainPID'} <= fields.keys()
            or service.returncode not in (0, 1)
            or (service.returncode and fields['LoadState'] != 'not-found')):
        raise RuntimeError('remote service observation failed')
    lib = home / '.local/lib/farhelm'
    unit = home / '.config/systemd/user/farhelm-supervisor.service'
    binary = lib / 'farhelm'
    data = home / '.local/state/farhelm'
    prefixes = (str(lib) + '/', os.path.realpath(lib) + '/')
    running = []
    stdio_proxies = []
    for entry in proc.iterdir():
        if not entry.name.isdigit():
            continue
        try:
            target = os.readlink(entry / 'exe')
        except OSError:
            continue  # Another user's process, a kernel thread, or one that exited mid-scan.
        if target.startswith(prefixes):
            pid = int(entry.name)
            running.append(pid)
            # The first two arguments identify the proxy. Keep the read bounded
            # and require the terminating NUL so a truncated argument cannot match.
            try:
                with (entry / 'cmdline').open('rb') as command:
                    argv = command.read(4096).split(b'\0', 3)
            except OSError:
                argv = []
            if not argv or argv == [b'']:
                # Keep unknown live processes visible to Uninstall. Remove can
                # close a proxy while we scan it, so confirm it is gone first.
                try:
                    os.readlink(entry / 'exe')
                except FileNotFoundError:
                    running.pop()
                except OSError:
                    pass
                continue
            if len(argv) == 4 and argv[1:3] == [b'internal', b'stdio']:
                stdio_proxies.append(pid)
    database = data / 'supervisor.db'
    session_ids = None
    if database.is_file():
        try:
            with contextlib.closing(sqlite3.connect(database.as_uri() + '?mode=ro', uri=True,
                                                    timeout=10)) as connection:
                session_ids = sorted(row[0] for row in connection.execute('SELECT id FROM sessions'))
        except sqlite3.Error:
            session_ids = None
    return {'service': fields, 'lib_present': lib.exists(), 'unit_present': unit.exists(),
            'binary_sha256': hashlib.sha256(binary.read_bytes()).hexdigest() if binary.is_file() else None,
            'unit_sha256': hashlib.sha256(unit.read_bytes()).hexdigest() if unit.is_file() else None,
            'data_present': data.is_dir(), 'database_present': database.is_file(),
            'farhelm_pids': sorted(running), 'stdio_proxy_pids': sorted(stdio_proxies),
            'session_ids': session_ids}


def remote_host_payload():
    """Return the self-contained source the pinned SSH peer runs to define `remote_host_snapshot`.

The function travels as its own source text, so it may use only the imports
given here and the ones it makes itself; tests execute this exact text.
"""
    return 'from pathlib import Path\nimport subprocess,hashlib,json\n' + inspect.getsource(remote_host_snapshot)


def remote_mac_service(runner=subprocess.run, uid=None):
    """Distinguish a missing launchd job from an unavailable user domain.

An existing registration still counts as loaded without a PID. After
uninstall, only the known missing-service response from a working domain
proves that launchd cannot restart the supervisor.
"""
    uid = os.getuid() if uid is None else uid
    domain = f'user/{uid}'
    label = 'io.farhelm.supervisor'
    options = {'capture_output': True, 'text': True, 'timeout': 20, 'env': dict(os.environ, LC_ALL='C')}
    manager = runner(['/bin/launchctl', 'print', domain], **options)
    if manager.returncode:
        raise RuntimeError('remote launchd user domain is unavailable')
    job = runner(['/bin/launchctl', 'print', f'{domain}/{label}'], **options)
    if job.returncode:
        missing = f'Bad request.\nCould not find service "{label}" in domain for uid: {uid}'
        if job.returncode != 113 or job.stdout.strip() or job.stderr.strip() != missing:
            raise RuntimeError('remote launchd job state is unavailable')
        return {'kind': 'launchd', 'loaded': False, 'state': None, 'pid': None}
    state = re.search(r'^\tstate = (.+)$', job.stdout, re.MULTILINE)
    pid = re.search(r'^\tpid = ([0-9]+)$', job.stdout, re.MULTILINE)
    return {'kind': 'launchd', 'loaded': True, 'state': state[1] if state else None, 'pid': int(pid[1]) if pid else None}


def remote_mac_host_snapshot(home=None, runner=subprocess.run, uid=None):
    """Read the peer's independent uninstall evidence without trusting a cached host row.

The snapshot reads the user's launchd domain, exact lib and plist paths,
processes executing from that lib directory, and only session IDs from the
database. It can still inspect the peer when the app has forgotten the host.
"""
    import contextlib
    import sqlite3
    home = Path.home() if home is None else Path(home)
    service = remote_mac_service(runner, uid)
    lib = home / '.local/lib/farhelm'
    unit = home / 'Library/LaunchAgents/io.farhelm.supervisor.plist'
    binary = lib / 'farhelm'
    data = home / '.local/state/farhelm'
    prefixes = (str(lib) + '/', os.path.realpath(lib) + '/')
    processes = runner(['/bin/ps', '-ww', '-axo', 'pid=,comm='], capture_output=True, text=True, timeout=20, check=True)
    pids = []
    for line in processes.stdout.splitlines():
        fields = line.split(maxsplit=1)
        if len(fields) == 2 and fields[0].isdigit() and fields[1].startswith(prefixes):
            pids.append(int(fields[0]))
    database = data / 'supervisor.db'
    session_ids = None
    if database.is_file():
        try:
            with contextlib.closing(sqlite3.connect(database.as_uri() + '?mode=ro', uri=True,
                                                    timeout=10)) as connection:
                session_ids = sorted(row[0] for row in connection.execute('SELECT id FROM sessions'))
        except sqlite3.Error:
            pass
    return {'service': service, 'lib_present': lib.exists() or lib.is_symlink(),
            'unit_present': unit.exists() or unit.is_symlink(),
            'binary_sha256': hashlib.sha256(binary.read_bytes()).hexdigest() if binary.is_file() else None,
            'unit_sha256': hashlib.sha256(unit.read_bytes()).hexdigest() if unit.is_file() else None,
            'data_present': data.is_dir(), 'database_present': database.is_file(),
            'farhelm_pids': sorted(pids), 'session_ids': session_ids}


def remote_mac_host_payload():
    """Ship only the Mac-specific observations to the pinned SSH peer."""
    return ('from pathlib import Path\nimport hashlib,json,os,re,subprocess\n'
            + inspect.getsource(remote_mac_service) + '\n' + inspect.getsource(remote_mac_host_snapshot))


def installer_environment(environment, version, sums, *, update):
    """Select the published installer's fresh or updater entrypoint explicitly.

The checksum-file input also means update-only in newer releases: it protects
against an old app's updater reinstalling a removed app. Fresh candidate and
old-fixture installations must use the ordinary version-pinned entrypoint.
Only a manual upgrade hands over the verified checksums. Neither path inherits
another updater's checksum file or installation-generation expectation.
"""
    value = dict(environment)
    value.pop('FARHELM_INSTALL_SUMS_FILE', None)
    value.pop('FARHELM_INSTALL_EXPECT', None)
    value['FARHELM_VERSION'] = version
    if update:
        value['FARHELM_INSTALL_SUMS_FILE'] = str(sums)
    return value


def write_json(path, value, replace=False):
    """Keep complete private records, refusing accidental evidence replacement."""
    path = Path(path)
    content = json.dumps(value, indent=2).encode() + b'\n'
    if len(content) > LIMIT:
        raise RuntimeError('managed receipt exceeds its bound')
    if path.is_symlink() or (path.exists() and not replace):
        raise RuntimeError('managed record already exists or is redirected')
    temporary = path.with_name(path.name + '.pending')
    with temporary.open('xb') as stream:
        os.chmod(temporary, 0o600)
        stream.write(content)
    temporary.replace(path)


class Operations:
    """Execute named guest operations and retain facts independently of model prose.

All paths come from the host's claimed task. Tool arguments cannot provide a
command, source URL, filename or program. The persistent pass record carries
only receipt references and test observations, never authentication contents.
"""

    def __init__(self, task, output, runner=subprocess.run, home=None):
        self.task = task
        self.context = task['context']
        self.output = Path(output)
        self.work = self.output / 'work'
        self.home = Path.home() if home is None else Path(home)
        self.runner = runner
        self.pass_dir = Path(self.context['pass_directory'])
        if self.pass_dir.resolve() != self.output.parent.parent.resolve():
            raise RuntimeError('managed pass directory differs from the executor-owned task path')
        self.state_path = self.pass_dir / 'managed-state.json'
        self.state = json.loads(self.state_path.read_text()) if self.state_path.exists() else {'receipts': []}
        self.receipts = []
        self.completed = set()
        self.observations = {}
        self.latest_receipts = {}
        # Receipt filenames belong to this attempt. Only the observations needed later go in pass state.
        self.continuity_receipts = None
        self.latest_images = {}
        # Image sequence numbers start over in each tester turn. Mixing in
        # earlier measurements would let the old S1 stand in for the new one.
        self.window_measurements = {}
        self.window_frames = []
        self.failure = None
        self.readiness_deferrals = []

    def command(self, argv, *, cwd=None, env=None, data=None, timeout=60, private_output=False):
        """Check each fixed command before its caller can perform a later action.

`private_output` marks a command whose stdout can hold other processes' command
lines (a full process table). Its caller filters that output before anything
is retained, so a failure keeps only the exit status, the byte count and a
bounded stderr: a raw table must never reach a receipt, whatever the outcome.
Such output is held in memory only, so it gets a larger bound than receipts.
"""
        result = self.runner(argv, cwd=cwd, env=env, input=data, capture_output=True, timeout=timeout)
        row = {'argv': argv, 'returncode': result.returncode,
               'stdout': result.stdout.decode(errors='replace'), 'stderr': result.stderr.decode(errors='replace')}
        if len(json.dumps(row).encode()) > (16 * 1024 * 1024 if private_output else LIMIT):
            raise RuntimeError('managed command output exceeds its bound')
        if result.returncode:
            # Preserve the exact failed command too; a failure must not require
            # a second model-written script to explain what happened.
            retained = row if not private_output else dict(
                row, stdout=f'<{len(result.stdout)} bytes withheld: may hold other processes\' command lines>',
                stderr=row['stderr'][:2000])
            self.receipt('failed-command', retained)
            raise RuntimeError(f'managed command exited {result.returncode}: {argv[0]}')
        return row

    def receipt(self, name, value):
        """Give each observation a unique filename and a digest-bound durable reference."""
        filename = f'managed-{len(self.receipts) + 1:03d}-{name}.json'
        path = self.work / filename
        write_json(path, value)
        self.receipts.append(filename)
        # A handoff is a view of earlier receipts, not a new fact to nest in
        # every later handoff. Keeping it out avoids exponential transcript growth.
        if name != 'prior-receipts':
            self.state['receipts'] = [row for row in self.state['receipts']
                                      if (row['check_id'], row['operation']) != (self.task['check_id'], name)]
            self.state['receipts'].append({'check_id': self.task['check_id'], 'operation': name,
                'path': str(path), 'sha256': hashlib.sha256(path.read_bytes()).hexdigest()})
        self.latest_receipts[name] = filename
        self.save_record()
        write_json(self.state_path, self.state, replace=True)
        return filename

    def save_record(self):
        """Persist even the first failed command so diagnostics do not depend on a model's final reply."""
        selected = list(self.latest_receipts.values())
        selected.extend(name for name in self.receipts if name in ('verification.json', 'fixture-clean.json', 'managed-window-frames.json')
                        or name.startswith('managed-counter-'))
        write_json(self.output / 'managed-operations.json', {
            'completed': sorted(self.completed), 'receipts': list(dict.fromkeys(selected)),
            'observations': self.observations,
            'readiness_deferrals': self.readiness_deferrals,
            'continuity': self.continuity_receipts}, replace=True)

    def fail(self, message):
        """Latch one failure durably before replying to either tool client."""
        if self.failure is None:
            self.failure = str(message)[:4000]
            write_json(self.output / 'managed-failure.json', {'error': self.failure})

    def dispatch(self, operation):
        """Keep real failures fatal while allowing bounded, receipt-free readiness deferrals.

A premature read must not certify the wrong moment or count as completed.
Its structured response lets the tester correct its order in the same turn;
repeating the mistake past the bound stops an unproductive attempt.
"""
        if self.failure is not None:
            raise RuntimeError('test action gate is closed: ' + self.failure)
        if operation not in OPERATIONS:
            raise RuntimeError('unknown managed operation')
        try:
            require_applicable_operation(self.task['check_id'], self.task['pass_id'],
                                         self.context.get('update_path'), operation)
            # Repeating an uncertain installer or launch can hide the first
            # outcome. Observation operations may poll; mutations run once.
            # The survival comparison is an observation that also runs once:
            # repeated after the old session's Restart it would observe the
            # legitimate replacement and overwrite the comparison that counts.
            if operation in self.completed and operation in (
                    'install_previous', 'install_candidate', 'launch', 'launch_override',
                    'launch_announcements', 'relaunch_announcements',
                    'host_survival', 'remote_host_survival',
                    'continuity_reopen_before', 'continuity_reopen_after'):
                raise RuntimeError('managed mutation or one-time observation already completed; it cannot be replayed')
            value = self.perform(operation)
            name = self.receipt(operation.replace('_', '-'), value)
            self.completed.add(operation)
            self.observations[operation] = value
            self.save_record()
            return {'operation': operation, 'receipt': name, 'observation': value}
        except ObservationNotReady as error:
            if len(self.readiness_deferrals) >= READINESS_DEFERRAL_LIMIT:
                self.fail('read-only observation readiness deferral limit exceeded')
                raise RuntimeError(self.failure) from error
            response = {'operation': operation, 'status': 'not-ready', 'detail': str(error),
                        'remaining_deferrals': READINESS_DEFERRAL_LIMIT - len(self.readiness_deferrals) - 1}
            self.readiness_deferrals.append(response)
            self.save_record()
            return response
        except Exception as error:
            self.fail(f'{type(error).__name__}: {error}')
            raise

    def ssh(self, script, private_output=False):
        """Use the manifest-pinned peer and fixed Python, never a model command string."""
        python = (self.task['settings']['python'] if self.task['pass_id'] == REMOTE_MAC_PASS else '/usr/bin/python3')
        return self.command(['/usr/bin/ssh', '-o', 'BatchMode=yes', '-o', 'StrictHostKeyChecking=yes',
            self.context['ssh']['alias'], shlex.quote(python), '-'], data=script.encode(), timeout=30,
            private_output=private_output)

    def version(self):
        """Separate installed payloads from the live app and the supervisor it uses.

The GUI executable has an unversioned bundle path. Its supervisor uses the
versioned payload path; old session reporters and terminal hosts can outlive
app updates and must not be mistaken for it. A supervisor the app started is
its direct child. Since the app starts it detached, it outlives a quit, and a
later launch of the same app reuses it: by then it is no longer the app's
child, so the app's own supervisor record (`desktop-supervisor.json`) names
it instead. As the product's own stop does, the record is trusted only when
the live process matches all of it: pid, program path and start time (to the
second `ps` shows). It counts only while an app runs, so this still reports
the running app's supervisor, not a leftover one. The native UI readout
separately establishes the GUI's in-memory release, and PID changes establish
its restart.
"""
        app = self.home / 'Applications/Farhelm.app'
        result = {'installed': None, 'bundle': None, 'processes': [], 'running_versions': []}
        marker = app / 'Contents/Versions/installed'
        if marker.is_file():
            result['installed'] = marker.read_text().strip()
            with (app / 'Contents/Info.plist').open('rb') as stream:
                result['bundle'] = plistlib.load(stream).get('CFBundleShortVersionString')
            result['cli'] = self.command([str(self.home / '.local/bin/farhelm'), '--version'], timeout=30)
        processes = self.command(['/bin/ps', '-axo', 'pid=,ppid=,comm='])['stdout'].splitlines()
        result['processes'] = [line for line in processes if 'farhelm' in line.lower()]
        rows = [line.split(maxsplit=2) for line in result['processes']]
        desktop = {int(row[0]) for row in rows if len(row) == 3
                   and row[2] == str(app / 'Contents/MacOS/farhelm-desktop')}
        record = self.recorded_supervisor() if desktop else None
        for row in rows:
            if len(row) != 3:
                continue
            recorded = record is not None and int(row[0]) == record['pid'] and row[2] == record['program']
            if not (int(row[1]) in desktop or (recorded and self.started_at(record))):
                continue
            match = re.fullmatch(re.escape(str(app / 'Contents/Versions')) + r'/([^/]+)/farhelm', row[2])
            if match:
                result['running_versions'].append(match[1])
        result['running_versions'] = sorted(set(result['running_versions']))
        result['desktop_pids'] = sorted(desktop)
        result['desktop_running'] = bool(desktop)
        return result

    def announcements_feed(self):
        """Check publication without interpreting feed bytes or following redirects.

The candidate still has to download and authenticate the real feed. A missing
file is an ordinary retained P2 observation, since the app treats 404 quietly.
"""
        statuses = {}
        for name in (ANNOUNCEMENTS_TEST_PATH, ANNOUNCEMENTS_TEST_PATH + '.minisig'):
            url = 'https://get.farhelm.io/' + name
            argv = ['/usr/bin/curl', '--disable', '--silent', '--proto', '=https', '--max-time', '15',
                    '--max-filesize', '262144', '--output', '/dev/null', '--write-out', '%{http_code}', url]
            try:
                probe = self.runner(argv, capture_output=True, timeout=20)
            except subprocess.TimeoutExpired:
                return {'available': False, 'status': statuses, 'outcome': 'could-not-run',
                        'detail': f'the publication probe for {name} timed out'}
            code = probe.stdout.strip()
            if not re.fullmatch(rb'[1-5][0-9]{2}', code):
                return {'available': False, 'status': statuses, 'outcome': 'could-not-run',
                        'detail': f'could not reach {name} at the release origin (curl exit {probe.returncode})'}
            status = int(code)
            statuses[name] = status
            if not 200 <= status < 300:
                detail = (f'{name} is not published yet (HTTP 404)' if status == 404
                          else f'{name} returned HTTP {status}')
                return {'available': False, 'status': statuses,
                        'outcome': 'fail' if status == 404 else 'could-not-run', 'detail': detail}
            if probe.returncode:
                return {'available': False, 'status': statuses, 'outcome': 'could-not-run',
                        'detail': f'GET for {name} did not complete (curl exit {probe.returncode})'}
        return {'available': True, 'status': statuses}

    def check_announcement_launch(self, running, staged):
        """Inspect just the owned desktop process and retain only this variable's value."""
        pids = running['desktop_pids']
        if len(pids) != 1:
            raise RuntimeError('expected one candidate app for the announcement launch check')
        # Darwin's -E always displays the launch environment. The lowercase -e
        # can select all processes, depending on the compatibility mode.
        process = self.command(['/bin/ps', '-Eww', '-p', str(pids[0]), '-o', 'command='],
                               private_output=True)['stdout']
        if not process.strip():
            raise RuntimeError('could not read the running candidate app environment')
        match = re.search(r'(?:^|\s)FARHELM_ANNOUNCEMENTS_PATH=(\S*)', process)
        expected = ANNOUNCEMENTS_TEST_PATH if staged else None
        if (match[1] if match else None) != expected:
            raise RuntimeError('candidate app does not have the expected announcement override for this launch')
        return expected

    def recorded_supervisor(self):
        """Read the app's supervisor record, or None when absent, unreadable or incomplete.

Older releases tether their supervisor and write no record.
"""
        try:
            value = json.loads((self.home / '.local/state/farhelm/desktop-supervisor.json').read_text())
        except (OSError, ValueError):
            return None
        if (not isinstance(value, dict) or type(value.get('pid')) is not int or type(value.get('start')) is not int
                or not isinstance(value.get('program'), str)):
            return None
        return value

    def started_at(self, record):
        """Report whether the recorded pid's live process started in the record's start second.

The record keeps the kernel start time in microseconds since the epoch; `ps`
prints it to the second, here in UTC so that `timegm` reads it back without
the local daylight-saving ambiguity of one autumn hour. A pid that no longer
exists is an ordinary answer (False), not a failed command.
"""
        result = self.runner(['/bin/ps', '-p', str(record['pid']), '-o', 'lstart='], cwd=None,
                             env=dict(os.environ, LC_ALL='C', TZ='UTC'), input=None, capture_output=True, timeout=30)
        text = ' '.join(result.stdout.decode(errors='replace').split())
        if result.returncode or not text:
            return False
        try:
            started = calendar.timegm(time.strptime(text, '%a %b %d %H:%M:%S %Y'))
        except ValueError:
            return False
        return started == record['start'] // 1_000_000

    def perform(self, operation):
        """Implement the fixed vocabulary; native UI interactions stay in the official tool."""
        check = self.task['check_id']
        previous, candidate = self.context['previous'], self.context['candidate']
        source = Path(self.context['source_checkout'])
        signed = Path(self.context['signed_inputs'])
        app = self.home / 'Applications/Farhelm.app'
        if operation == 'prerequisites':
            mac = self.command(['/usr/sbin/sysctl', '-n', 'kern.hv_vmm_present'])
            if mac['stdout'].strip() != '1':
                raise RuntimeError('managed operations require a virtualized Mac')
            local = self.command([self.task['settings']['codex'], '--version'])
            result = {'virtualized_mac': mac, 'mac_cli': local}
            if self.task['pass_id'] == REMOTE_MAC_PASS:
                # This peer runs only a plain-command session. Its authenticated
                # SSH and launchd readiness were already proved at preparation.
                return result
            remote = self.ssh('''from pathlib import Path
import subprocess,json,stat,os
p=Path.home()/'.codex/auth.json'
s=p.lstat()
assert stat.S_ISREG(s.st_mode) and s.st_mode & 0o777 == 0o600 and s.st_uid==os.getuid()
r=subprocess.run(['codex','--version'],capture_output=True,text=True,timeout=20)
assert r.returncode==0
print(json.dumps(dict(cli=r.stdout.strip(),authentication_metadata='private regular file owned by guest')))
''')
            result['linux'] = remote
            return result
        if operation == 'prior_receipts':
            # Only the receipts of the checkpoints this one depends on, by the
            # same tier rule the coordinator sequences with. A P0 or P2 check
            # must not read, and so cannot be stopped by, a receipt that an
            # earlier P1 check left behind; an unreadable prerequisite receipt
            # still fails the read.
            needed = set(prerequisite_checks(self.context.get('check_contracts', {}), check))
            return [dict(check_id=row['check_id'], operation=row['operation'], value=self.read_receipt(row))
                    for row in self.state['receipts'] if row['check_id'] in needed]
        if operation in ('verify_candidate', 'verify_previous'):
            if check not in ('artifact-verification', 'old-fixture'):
                raise RuntimeError('signature verification belongs to artifact or old-fixture setup')
            commands = []
            if 'skydive' in self.context:
                # The one file git show needs comes from this tag. Avoid
                # downloading every old release and checking out main on
                # each fresh VM. Both verifications check the peeled commit.
                if not source.exists():
                    commands.append(self.command(['git', 'clone', '--quiet', '--depth=1', '--no-checkout',
                        '--filter=blob:none', '--branch', previous, self.context['source_url'], str(source)], timeout=180))
            elif not source.exists():
                commands.append(self.command(['git', 'clone', '--quiet', self.context['source_url'], str(source)], timeout=180))
            if 'skydive' not in self.context:
                commands.append(self.command(['git', 'fetch', '--quiet', 'origin', 'tag', previous], cwd=str(source), timeout=120))
            tag = 'refs/tags/' + previous if 'skydive' in self.context else previous
            commit = self.command(['git', 'rev-parse', tag + '^{commit}'], cwd=str(source))
            if commit['stdout'].strip() != self.context['previous_commit']:
                raise RuntimeError('previous source commit differs from the release plan')
            version = candidate if operation == 'verify_candidate' else previous
            destination = signed if operation == 'verify_candidate' else self.pass_dir / 'old-signed-inputs'
            if not destination.exists():
                argv = [sys.executable, str(Path(__file__).with_name('verify_release.py')),
                        '--previous', previous, '--version', version, '--output', str(destination)]
                if 'skydive' in self.context:
                    argv.extend(['--prefetched', str(self.pass_dir / 'prefetched')])
                commands.append(self.command(argv, cwd=str(source), timeout=180))
            report = json.loads((destination / 'verification.json').read_text())
            if report['version'] != version or report['previous_trust_ring'] != previous:
                raise RuntimeError('signed inputs belong to another release')
            if any(report[key] != 'verified' for key in ('signature', 'trusted_comment', 'installer_checksum')):
                raise RuntimeError('release verification is incomplete')
            # Keep the established host verification interface in the current
            # attempt, rather than asking a model to copy or reconstruct it.
            if operation == 'verify_candidate':
                write_json(self.work / 'verification.json', report)
                self.receipts.append('verification.json')
            return {'verification': report, 'commands': commands}
        if operation == 'fixture_clean':
            if check not in ('fixture-clean', 'old-fixture'):
                raise RuntimeError('cleanliness is a setup premise, never a repair operation')
            path = self.work / 'fixture-clean.json'
            self.command([sys.executable, str(Path(__file__).with_name('fixture_probe.py')), '--role', 'mac',
                '--ssh-alias', self.context['ssh']['alias'], '--mac-peer-python', self.task['settings']['python'],
                '--output', str(path)], timeout=180)
            report = json.loads(path.read_text())
            self.receipts.append('fixture-clean.json')
            if report.get('clean') is not True:
                raise RuntimeError('fixture contains Farhelm state')
            return {'clean': True, 'roles': [row['role'] for row in report['observations']]}
        if operation in ('install_previous', 'install_candidate'):
            allowed = check == 'old-fixture' if operation == 'install_previous' else (
                check == 'install' or (check == 'update-relaunch' and self.context['update_path'] == 'manual'))
            if not allowed:
                raise RuntimeError('installer cannot substitute for native updater discovery or relaunch')
            if operation == 'install_previous' and not {'fixture_clean', 'verify_previous'} <= self.completed:
                raise RuntimeError('old installation requires this attempt to establish clean and verified inputs first')
            directory = self.pass_dir / 'old-signed-inputs' if operation == 'install_previous' else signed
            verification = json.loads((directory / 'verification.json').read_text())
            version = previous if operation == 'install_previous' else candidate
            if (verification['version'] != version
                    or hashlib.sha256((directory / 'install.sh').read_bytes()).hexdigest() != verification['installer_sha256']
                    or hashlib.sha256((directory / 'SHA256SUMS').read_bytes()).hexdigest() != verification['sha256sums_sha256']):
                raise RuntimeError('installer differs from the verified release')
            environ = installer_environment(os.environ, version, directory / 'SHA256SUMS',
                                            update=check == 'update-relaunch')
            receipt = self.command(['/bin/sh', str(directory / 'install.sh')], env=environ, timeout=300)
            if operation == 'install_previous':
                state = self.home / '.local/state/farhelm'
                if state.exists():
                    raise RuntimeError('old app state already exists before first launch')
                state.mkdir(mode=0o700, parents=True)
                write_json(state / 'desktop-client.json', {'install_updates_automatically': False})
            return {'installer': receipt, 'versions': self.version()}
        if operation == 'announcements_feed':
            return self.announcements_feed()
        if operation in ('launch', 'launch_override', 'launch_announcements', 'relaunch_announcements'):
            allowed = {'launch': ('app-start', 'old-fixture', 'reopen'),
                       'launch_override': ('update-discovery', 'update-relaunch'),
                       'launch_announcements': ('p2-announcements',),
                       'relaunch_announcements': ('p2-announcements',)}[operation]
            if check not in allowed or (operation == 'launch_override' and self.context.get('update_path') != 'override'):
                raise RuntimeError('manual launch is forbidden at this checkpoint')
            if operation == 'launch_announcements' and not self.observations.get('announcements_feed', {}).get('available'):
                raise RuntimeError('verify publication of the standing announcement and its signature before launching')
            if operation == 'relaunch_announcements' and 'launch_announcements' not in self.completed:
                raise RuntimeError('no staged announcement launch to clear')
            if check == 'update-relaunch' and self.task['pass_id'].startswith('p0-'):
                raise RuntimeError('P0 relaunch must use the already-running app updater')
            if check == 'reopen' and 'continuity_reopen_before' not in self.completed:
                raise ObservationNotReady('sample the original process with continuity_reopen_before before Quit')
            if check == 'reopen' and 'reopen_quit' not in self.completed:
                raise ObservationNotReady('use the structured native Quit action before managed launch')
            stopped = self.version()
            if stopped['desktop_running']:
                if check in ('p2-announcements', 'reopen'):
                    raise ObservationNotReady('wait for the candidate app to exit after native Quit')
                # The structured override Quit only presses the key, so the app can still be exiting when the tester
                # launches: wait for it, as reopen does. Without that Quit, a running app is the tester's mistake.
                if operation == 'launch_override' and 'override_quit' in self.completed:
                    raise ObservationNotReady('wait for the app to exit after the native Quit')
                raise RuntimeError('quit the app normally through native UI before managed launch')
            logs = self.pass_dir / 'managed-logs'
            logs.mkdir(mode=0o700, exist_ok=True)
            number = len(list(logs.iterdir()))
            stdout, stderr = logs / f'launch-{number}.stdout', logs / f'launch-{number}.stderr'
            argv = ['/usr/bin/open', '-n', '--stdout', str(stdout), '--stderr', str(stderr)]
            if operation == 'launch_override':
                argv += ['--env', 'FARHELM_DESKTOP_UPDATE_LATEST=' + candidate]
            if operation == 'launch_announcements':
                argv += ['--env', 'FARHELM_ANNOUNCEMENTS_PATH=' + ANNOUNCEMENTS_TEST_PATH]
            argv.append(str(app))
            receipt = self.command(argv)
            self.state['launch_log'] = str(stderr)
            self.state['launch_stdout'] = str(stdout)
            self.receipt('launch-command', receipt)
            expected = previous if check == 'old-fixture' or operation == 'launch_override' else candidate
            before_pids = (self.observations['continuity_reopen_before']['desktop_pids'] if check == 'reopen'
                           else None)
            running = wait_running(self, expected.removeprefix('v'), label='launch', previous_pids=before_pids)
            if check == 'p2-announcements':
                path = self.check_announcement_launch(running, operation == 'launch_announcements')
                return {'command': receipt, 'running': running, 'announcement_override': path}
            if check == 'reopen':
                return {'command': receipt, 'running': running,
                        'quit': {'requested': True, 'desktop_pids': stopped['desktop_pids']}}
            return {'command': receipt, 'running': running}
        if operation == 'versions':
            return self.version()
        if operation == 'remote_version':
            if self.task['pass_id'] == REMOTE_MAC_PASS:
                value = self.ssh(remote_mac_host_payload() + '''
p = Path.home() / '.local/lib/farhelm/farhelm'
version = subprocess.run([str(p), '--version'], capture_output=True, text=True, timeout=20, check=True)
print(json.dumps({'version': version.stdout.strip(), 'service': remote_mac_service()}))
''')
                observed = json.loads(value['stdout'])
                service = observed['service']
                if observed['version'] != 'farhelm ' + candidate.removeprefix('v'):
                    raise RuntimeError('remote Mac binary is not the expected release')
                if not service['loaded'] or service['state'] != 'running' or not service['pid']:
                    raise RuntimeError('remote Mac supervisor is not running in launchd')
                return value
            value = self.ssh('''from pathlib import Path
import subprocess,json
p=Path.home()/'.local/lib/farhelm/farhelm'
rows=[]
for argv in ([str(p),'--version'],['systemctl','--user','show','farhelm-supervisor.service','--property=ActiveState,SubState,MainPID,ExecStart']):
 r=subprocess.run(argv,capture_output=True,text=True,timeout=20)
 rows.append(dict(argv=argv,returncode=r.returncode,stdout=r.stdout,stderr=r.stderr))
print(json.dumps(rows))
raise SystemExit(0 if all(r['returncode']==0 for r in rows) else 1)
''')
            rows = json.loads(value['stdout'])
            if check in ('old-fixture', 'remote-update', 'remote-supervisor-upgrade', 'remote-supervisor-agent',
                         'remote-host-remove'):
                expected = previous if check == 'old-fixture' else candidate
                if rows[0]['stdout'].strip() != 'farhelm ' + expected.removeprefix('v'):
                    raise RuntimeError('remote binary is not the expected release')
                if 'ActiveState=active' not in rows[1]['stdout'] or 'SubState=running' not in rows[1]['stdout']:
                    raise RuntimeError('remote supervisor is not active and running')
            return value
        if operation in ('remote_host_before', 'remote_host_after'):
            # Freeze the before premise once. Replacing it after the GUI action
            # would let an uninstall manufacture its own empty starting state.
            if operation == 'remote_host_before' and operation in self.completed:
                raise RuntimeError('remote host starting snapshot is already retained')
            if operation == 'remote_host_after' and 'remote_host_before' not in self.completed:
                raise RuntimeError('remote host starting snapshot is required first')
            if self.task['pass_id'] == REMOTE_MAC_PASS:
                script = remote_mac_host_payload() + '\nprint(json.dumps(remote_mac_host_snapshot()))\n'
            else:
                script = remote_host_payload() + '\nprint(json.dumps(remote_host_snapshot()))\n'
            sample = json.loads(self.ssh(script)['stdout'])
            if operation == 'remote_host_before':
                # Refuse the starting premise while the action gate can still
                # prevent the model from clicking Uninstall on this fixture.
                require_remote_host_start(sample, self.task['pass_id'])
            return sample
        if operation == 'public_latest':
            with urlopen('https://get.farhelm.io/latest', timeout=30) as response:
                value = response.read(256).decode().strip()
            if not re.fullmatch(r'v[0-9]+\.[0-9]+\.[0-9]+', value):
                raise RuntimeError('public latest response is malformed')
            return {'url': 'https://get.farhelm.io/latest', 'version': value}
        if operation == 'update_logs':
            path = self.state.get('launch_log')
            if path is None:
                return {'available': False, 'reason': 'this pass has no managed launch log'}
            path = Path(path)
            if not path.exists():
                return {'available': False, 'reason': 'launch log has not appeared yet'}
            if path.is_symlink() or path.stat().st_size > LIMIT:
                raise RuntimeError('managed launch log is redirected or exceeds its bound')
            lines = path.read_text(errors='replace').splitlines()
            return {'available': True, 'lines': [line for line in lines if 'updater' in line.lower()]}
        if operation == 'inspect_state':
            return self.inspect_state()
        if operation == 'remote_inspect_state':
            return json.loads(self.ssh(REMOTE_INSPECT)['stdout'])
        if operation in ('terminal_hosts', 'remote_terminal_hosts'):
            return self.terminal_hosts('remote' if operation.startswith('remote_') else 'local')
        if operation in ('host_survival', 'remote_host_survival'):
            return self.host_survival('remote' if operation.startswith('remote_') else 'local')
        if operation in ('old_session_after', 'remote_old_session_after'):
            return self.old_session_after('remote' if operation.startswith('remote_') else 'local')
        if operation in ('window_frame', 'finder_frame'):
            return self.window_frame('farhelm' if operation == 'window_frame' else 'finder')
        if operation.startswith('continuity_'):
            return self.continuity(operation)
        raise RuntimeError('operation has no implementation')

    def window_frame(self, target):
        """Measure one pinned native window and retain the whole gesture trace in one bounded artifact.

The model sees only the current measurement. The aggregate keeps every sample
without growing each tool reply with the full history or exhausting the
twenty-reference evidence budget alongside the ten required native images.
"""
        if target == 'farhelm':
            version = self.version()
            if self.context['candidate'].removeprefix('v') not in version['running_versions']:
                raise RuntimeError('candidate process is absent for window measurement')
            process_ids = set(version['desktop_pids'])
        else:
            rows = self.command(['/bin/ps', '-axo', 'pid=,comm='])['stdout'].splitlines()
            process_ids = {int(row.split()[0]) for row in rows if '/Finder.app/Contents/MacOS/Finder' in row}
        if not process_ids:
            raise RuntimeError('the selected native app has no owned process')
        command = self.command(['/usr/bin/swift', str(Path(__file__).with_name('window_geometry.swift')),
                                *[str(pid) for pid in sorted(process_ids)]], timeout=60)
        self.receipt('window-command-' + target, command)
        previous = self.window_measurements.get(target)
        frame = select_frame(json.loads(command['stdout']), process_ids, previous['frame'] if previous else None)
        image = self.latest_images.get(target)
        observation = {'frame': frame, 'image': image, 'image_scale': calibrate(frame, image, previous),
                       'display': json.loads(command['stdout'])['display'],
                       'sampled_at': time.time()}
        if previous is not None:
            observation['delta'] = {key: frame[key] - previous['frame'][key] for key in ('x', 'y', 'width', 'height')}
        history = self.window_frames
        if len(history) >= 64:
            raise RuntimeError('native window observation trace exceeds its bound')
        history.append({'target': target, 'observation': observation, 'command': command})
        self.window_measurements[target] = observation
        filename = 'managed-window-frames.json'
        write_json(self.work / filename, {'format': 1, 'observations': history}, replace=True)
        if filename not in self.receipts:
            self.receipts.append(filename)
        self.save_record()
        return observation

    def read_receipt(self, row):
        """Return a retained receipt's value only while its bytes still match the recorded digest."""
        path = Path(row['path'])
        if path.is_symlink() or not path.is_file() or hashlib.sha256(path.read_bytes()).hexdigest() != row['sha256']:
            raise RuntimeError('a prior managed receipt changed or disappeared')
        return json.loads(path.read_text())

    def prior_value(self, check, operation):
        """Read the latest retained value of one earlier checkpoint's operation in this pass.

This is how a fresh tester turn's machine-owned comparison reaches the
observations of `old-sessions`, without the model relaying them: the pass's managed
state outlives each attempt, and the digest binding refuses a changed file. A
missing or changed receipt fails the operation, so the comparison it feeds
cannot pass.
"""
        name = operation.replace('_', '-')
        rows = [row for row in self.state['receipts'] if row['check_id'] == check and row['operation'] == name]
        if not rows:
            raise RuntimeError(f'{check} retained no {name} receipt in this pass')
        return self.read_receipt(rows[-1])

    def sample_hosts(self, side):
        """Observe every live terminal host on one side of the pair, with its children's identities.

The Mac reads its process table through `ps`; the Linux peer reads `/proc`
over the pinned SSH alias, so its start identity is the kernel's start ticks
plus boot identity, as in the continuity oracle. Both outputs can name other
processes, so neither reaches a receipt raw, even on failure. Returns the
hosts and how many process-table lines could not be parsed.
"""
        if side == 'remote':
            observed = json.loads(self.ssh(REMOTE_HOSTS, private_output=True)['stdout'])
            return select_hosts(observed['rows'], observed['hosts_dir']), 0
        table = self.command(['/bin/ps', '-axww', '-o', 'pid=,ppid=,stat=,lstart=,args='],
                             env=dict(os.environ, LC_ALL='C'), private_output=True)['stdout']
        rows, unparsed = parse_mac_processes(table)
        return select_hosts(rows, str(self.home / '.local/state/farhelm/hosts')), unparsed

    def sample_sessions(self, side):
        """Read the side's session rows (the fixed identity columns only) at this moment."""
        if side == 'remote':
            observed = json.loads(self.ssh(REMOTE_INSPECT)['stdout'])
        else:
            observed = self.inspect_state()
        return observed.get('supervisor.db', {}).get('sessions', [])

    def old_session(self, side):
        """Return the one captured session row `old-sessions` retained for this side, from its digest-bound receipt."""
        rows = [row for row in self.prior_value('old-sessions', SIDES[side]['state']).get(
            'supervisor.db', {}).get('sessions', []) if row.get('captured_conversation')]
        if len(rows) != 1:
            raise RuntimeError('old-sessions retained no single captured session to compare')
        return {key: rows[0][key] for key in SESSION_COLUMNS if key in rows[0]}

    def terminal_hosts(self, side):
        """Record the side's terminal hosts; at `old-sessions`, the old session's one host.

At that checkpoint, which starts the old sessions on the previous release, this
is the baseline the old-session check compares against, so it is deferred
until this attempt has observed the side's one captured session (sampled
earlier, it could miss the session's host), and it requires exactly one host
with one live child: none means the previous release did not run the old
session in a terminal host, which this test no longer supports, and more would
make the survival comparison ambiguous. Either fails the operation. Everywhere
else the sample is a plain diagnostic that no decision depends on; the
old-session check takes its own samples.
"""
        names = SIDES[side]
        if self.task['check_id'] != 'old-sessions':
            hosts, unparsed = self.sample_hosts(side)
            return {'hosts': hosts, 'unparsed_lines': unparsed}
        rows = self.observations.get(names['state'], {}).get('supervisor.db', {}).get('sessions', [])
        if len(rows) != 1 or not rows[0].get('captured_conversation'):
            raise ObservationNotReady('Observe the one captured conversation with inspect_state or '
                                      'remote_inspect_state first, then request the terminal-host sample.')
        hosts, unparsed = self.sample_hosts(side)
        if len(hosts) != 1 or len(hosts[0]['children']) != 1:
            raise RuntimeError('old-sessions needs exactly one terminal host, with one live child, '
                               'for its old session')
        return {'hosts': hosts, 'unparsed_lines': unparsed}

    def host_survival(self, side):
        """Compare the old session and its terminal host with `old-sessions`, from samples this operation takes, once.

Every input is taken here, before the old session is touched, or read from the
digest-bound receipts of `old-sessions`; none depends on when the tester called an
earlier observation. The old session survived only if its row keeps its id and
launch generation and still has a captured conversation, and its terminal host
and that host's child are the same processes (pid and start identity), so a
replacement that restored the screen and resumed the conversation still reads
as not survived. Called after the session's Restart it reads as not survived
too: a late call can only be refused, never pass.
"""
        names = SIDES[side]
        old_hosts = self.prior_value('old-sessions', names['hosts'])['hosts']
        if len(old_hosts) != 1:
            # The baseline sample enforces this; a receipt retained under an
            # earlier contract, which allowed none, must not pass here.
            raise RuntimeError('old-sessions retained no single terminal host for the old session')
        old = self.old_session(side)
        current, unparsed = self.sample_hosts(side)
        rows = [row for row in self.sample_sessions(side) if row.get('id') == old['id']]
        row = rows[0] if len(rows) == 1 else None
        session_survived = (row is not None and row.get('generation') == old.get('generation')
                            and bool(row.get('captured_conversation')))
        observed = next((host for host in current if host['pid'] == old_hosts[0]['pid']), None)
        host_survived = observed == old_hosts[0]
        return {'survived': session_survived and host_survived,
                'session_survived': session_survived, 'host_survived': host_survived,
                'old_fixture_host': old_hosts[0], 'observed_host': observed,
                'old_session': old, 'current_session': row, 'pre_restart_hosts': current,
                'unparsed_lines': unparsed}

    def old_session_after(self, side):
        """Take the old-session check's final sample: its session row and the hosts, after its Restart.

Refused until `host_survival` ran in this attempt, so "after" is relative to a
comparison the coordinator owns. Hosts are compared with that comparison's
own pre-Restart sample, so a host counts as the restarted session's only if
it appeared since. A call made before the Restart shows the old launch
generation and no new host, which the import refuses.
"""
        names = SIDES[side]
        if names['survival'] not in self.completed:
            raise RuntimeError(f'call {names["survival"]} before observing the old session afterwards')
        survival = self.observations[names['survival']]
        hosts, unparsed = self.sample_hosts(side)
        rows = [row for row in self.sample_sessions(side) if row.get('id') == survival['old_session']['id']]
        before = {host_identity(host) for host in survival['pre_restart_hosts']}
        identities = {host_identity(host) for host in hosts}
        return {'session': rows[0] if len(rows) == 1 else None, 'hosts': hosts,
                'appeared_hosts': [host for host in hosts if host_identity(host) not in before],
                'old_host_present': host_identity(survival['old_fixture_host']) in identities,
                'unparsed_lines': unparsed}

    def inspect_state(self):
        """Read only the test's session, template and display-setting columns.

Never return token-bearing tables or arbitrary SQL. Schema introspection lets
the historical upgrade fixtures expose the same bounded observation contract.
"""
        import contextlib
        import sqlite3
        result = {}
        for database, tables in (('supervisor.db', {'sessions': SESSION_COLUMNS}),
                                 ('helm.db', {'launch_templates': ('name', 'fields_json'),
                                              'preferences': ('compact', 'codex_trust', 'tunnel_consent', 'color_terminal_frames')})):
            path = self.home / '.local/state/farhelm' / database
            if not path.is_file():
                result[database] = {'present': False}
                continue
            # A connection's own context manager only ends a transaction; close it too.
            with contextlib.closing(sqlite3.connect(path.as_uri() + '?mode=ro', uri=True)) as connection:
                observed = {}
                for table, wanted in tables.items():
                    actual = {row[1] for row in connection.execute(f'PRAGMA table_info({table})')}
                    columns = [name for name in wanted if name in actual]
                    if columns:
                        observed[table] = [dict(zip(columns, row)) for row in connection.execute(
                            f'SELECT {",".join(columns)} FROM {table} LIMIT 100')]
                result[database] = observed
        return result

    def continuity(self, operation):
        """Retain before/after pairs that span the operation each checkpoint proves.

The candidate can update the remote host as soon as it launches. The final
sample of the earlier continuity-before checkpoint is the remote update's
baseline, even when that update completes before the next turn observes it.
Reopen samples belong to the attempt that observed the app exit and come back.
A later attempt starts with its own running app and before sample.
"""
        directory = '~/farhelm-brick-test/counter-' + self.task['run_id']
        if operation == 'continuity_command':
            return {'command': 'python3 ~/farhelm-brick-test/continuity.py run ' + directory}
        script = ('from pathlib import Path; import runpy,json; '
                  'm=runpy.run_path(str(Path.home()/"farhelm-brick-test/continuity.py")); '
                  f'print(json.dumps(m["sample"](Path({directory!r}).expanduser())))')
        if operation == 'continuity_reopen_before':
            running = self.version()
            candidate = self.context['candidate'].removeprefix('v')
            pids = running['desktop_pids']
            if (not pids or running['installed'] != candidate or running['bundle'] != candidate
                    or candidate not in running['running_versions']):
                raise RuntimeError('sample before Quit while the candidate app is running')
            sample = json.loads(self.ssh(script)['stdout'])
            if self.version()['desktop_pids'] != pids:
                raise RuntimeError('candidate app changed while taking the before-Quit sample')
            return {'desktop_pids': pids, 'sample': sample}
        if operation == 'continuity_remote_after':
            if 'remote_version' not in self.completed:
                raise ObservationNotReady('confirm the connected candidate remote with remote_version first')
            before = self.prior_value('continuity-before', 'continuity_before')['after']
        elif operation == 'continuity_reopen_after':
            if not {'continuity_reopen_before', 'launch'} <= self.completed:
                raise ObservationNotReady('sample before Quit, then quit and call launch before the after sample')
            before = self.observations['continuity_reopen_before']['sample']
        else:
            before = self.state.get('original_counter')
        if before is None:
            before = json.loads(self.ssh(script)['stdout'])
        from continuity import require_progress
        deadline = time.monotonic() + 10
        while True:
            after = json.loads(self.ssh(script)['stdout'])
            if after['counter'] > before['counter']:
                break
            if time.monotonic() >= deadline:
                raise RuntimeError('original counter did not advance')
            time.sleep(0.2)
        require_progress(before, after)
        original = self.state.get('original_counter')
        if original is not None:
            for key in ('pid', 'start_ticks', 'boot_id'):
                if original[key] != after[key]:
                    raise RuntimeError('original continuity process was replaced')
        if operation == 'continuity_reopen_after':
            launch = self.observations['launch']
            identity = {key: self.task[key] for key in ('attempt', 'run_id', 'pass_id', 'check_id')}
            transition = {'identity': identity, 'before': self.observations['continuity_reopen_before'],
                          'quit': launch['quit'],
                          'launched_desktop_pids': launch['running']['desktop_pids'],
                          'after': {'desktop_pids': self.version()['desktop_pids'], 'sample': after}}
            require_reopen_transition(transition, identity, before, after)
            self.receipt('reopen-transition', transition)
        self.state['original_counter'] = after
        before_name = f'managed-counter-{operation}-before.json'
        after_name = f'managed-counter-{operation}-after.json'
        write_json(self.work / before_name, before)
        write_json(self.work / after_name, after)
        self.receipts.extend([before_name, after_name])
        self.continuity_receipts = {'before': before_name, 'after': after_name}
        return {'before': before, 'after': after}


def forward(native, message, emit, incoming=None, pending=None, observe=None):
    """Forward one native request to completion before reading another model action.

Serial forwarding is deliberate: a command failure must close the gate before
a following native click, even if the model submitted both without checking.
Native notifications and server-to-client requests are preserved while waiting
for the matching response. A roots/list request can occur during the first CUA
call; its client reply must reach the provider without opening another action
lane. Other model requests wait in the same serial queue.
"""
    if observe is not None:
        observe('to-native', message)
    native.stdin.write(json.dumps(message) + '\n')
    native.stdin.flush()
    if 'id' not in message or 'method' not in message:
        return None
    for line in native.stdout:
        response = json.loads(line)
        if observe is not None:
            observe('from-native', response)
        if response.get('id') == message['id'] and 'method' not in response:
            return response
        emit(response)
        if 'id' in response and 'method' in response:
            if incoming is None or pending is None:
                raise RuntimeError('native provider requested a client response without a protocol channel')
            for client_line in incoming:
                client = json.loads(client_line)
                if 'method' not in client or client.get('method', '').startswith('notifications/'):
                    if observe is not None:
                        observe('to-native', client)
                    native.stdin.write(json.dumps(client) + '\n')
                    native.stdin.flush()
                    if client.get('id') == response['id'] and 'method' not in client:
                        break
                else:
                    pending.append(client)
            else:
                raise RuntimeError('client closed before answering the native provider')
    raise RuntimeError('native provider closed before replying')


def serve(task, output, native, incoming, emit, operations=None, observe=None):
    """Expose native CUA plus a finite command tool behind one failure gate."""
    operations = Operations(task, output) if operations is None else operations
    ui = NativeUI(operations)
    incoming = iter(incoming)
    pending = deque()
    continuation = None
    while True:
        try:
            message = pending.popleft() if pending else json.loads(next(incoming))
        except StopIteration:
            if continuation is not None:
                operations.fail('client closed during native input request')
            break
        if observe is not None:
            observe('from-client', message)
        method = message.get('method')
        try:
            native_message = message
            ui_parameters = None
            rebinding = False
            if method == 'tools/call':
                if operations.failure is not None:
                    raise RuntimeError('test action gate is closed: ' + operations.failure)
                parameters = message['params']
                if continuation is not None:
                    # An input request suspends exactly one native call. Resume
                    # its generated JS with the client's new RPC id and answers.
                    # Re-running prepare could repeat a Restart click or reject
                    # it as a second attempt while the first is still pending.
                    original, generated, challenge, rebinding = continuation
                    answers = parameters.get('inputResponses')
                    if (parameters['name'] != 'brick_ui' or parameters.get('arguments') != original
                            or not isinstance(answers, dict) or not answers
                            or answers.keys() != challenge['inputRequests'].keys()
                            or parameters.get('requestState') != challenge.get('requestState')):
                        raise RuntimeError('expected a matching native input response')
                    ui_parameters = original
                    protocol = {key: parameters[key] for key in ('_meta', 'inputResponses', 'requestState')
                                if key in parameters}
                    native_message = dict(message, params=dict(protocol, name='js', arguments=generated))
                    continuation = None
                elif 'inputResponses' in parameters or 'requestState' in parameters:
                    raise RuntimeError('unexpected native input response')
                elif parameters['name'] == 'brick_action':
                    arguments = parameters.get('arguments', {})
                    if set(arguments) != {'operation'}:
                        raise RuntimeError('brick_action accepts only a named operation')
                    value = operations.dispatch(arguments['operation'])
                    emit({'jsonrpc': '2.0', 'id': message['id'], 'result': {
                        'content': [{'type': 'text', 'text': json.dumps(value)}]}})
                    continue
                elif parameters['name'] != 'brick_ui':
                    raise RuntimeError('only structured native UI and fixed operations are available')
                else:
                    ui_parameters = parameters['arguments']
                    native_message = ui.prepare(message)
            response = forward(native, native_message, emit, incoming, pending, observe)
            if response is None:
                continue
            if method == 'tools/list' and 'result' in response:
                allowed = available_operations(task['check_id'], task['pass_id'], task['context'].get('update_path'))
                response['result']['tools'] = [tool_definition(), {'name': 'brick_action',
                    'description': 'Run one fixed release-test operation and retain its receipt. A failure blocks all later tools.',
                    'inputSchema': {'type': 'object', 'properties': {'operation': {'type': 'string', 'enum': sorted(allowed)}},
                                    'required': ['operation'], 'additionalProperties': False}}]
            if method == 'tools/call' and (response.get('error') or response.get('result', {}).get('isError')):
                # The event stream keeps the full provider reply. The failure
                # latch needs only text, never embedded screenshot bytes or
                # pages of first-use API documentation.
                result = response.get('result', {})
                detail = response.get('error') or [block.get('text', '') for block in result.get('content', [])
                                                   if block.get('type') == 'text']
                operations.fail('native operation failed: ' + json.dumps(detail))
            elif (ui_parameters is not None and not rebinding
                  and response.get('result', {}).get('resultType') != 'input_required'):
                ui.complete(ui_parameters, response)
                if ui_parameters['method'] == 'restart':
                    # A native click and an AX read must not straddle process
                    # teardown in the same JS call. The process oracle owns
                    # this handoff before a second native request is allowed.
                    rebinding = True
                    native_message = ui.settle_restart(message)
                    response = forward(native, native_message, emit, incoming, pending, observe)
                    if response.get('error') or response.get('result', {}).get('isError'):
                        raise RuntimeError('native candidate rebind failed after process readiness')
            # The click and the follow-up bind can each request client input.
            # Return that request verbatim. Only the client supplies answers.
            if ui_parameters is not None and response.get('result', {}).get('resultType') == 'input_required':
                continuation = (ui_parameters, native_message['params']['arguments'], response['result'], rebinding)
            emit(response)
        except Exception as error:
            operations.fail(f'{type(error).__name__}: {error}')
            emit({'jsonrpc': '2.0', 'id': message.get('id'), 'result': {
                'isError': True, 'content': [{'type': 'text', 'text': str(error)}]}})


def main():
    """Run a fixed command checkpoint or serve structured actions through the native provider."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--task', required=True, type=Path)
    parser.add_argument('--output', required=True, type=Path)
    parser.add_argument('--fixed', action='store_true')
    args = parser.parse_args()
    task = json.loads(args.task.read_text())
    if args.fixed:
        run_fixed(task, args.output)
        return
    # A lost bridge may have completed an installer or click before its reply
    # was lost. Refuse an automatic client restart instead of replaying actions.
    write_json(args.output / 'managed-bridge.json', {'attempt': task['attempt'], 'started': True})
    resources = Path(task['settings']['desktop_app']) / 'Contents/Resources/cua_node'
    argv = [str(resources / 'bin/node'), str(resources / 'lib/node_modules/@oai/cua-repl/bin/cua-repl.mjs')]
    protocol = args.output / 'managed-protocol.jsonl'
    def observe(direction, value):
        """Retain bounded protocol progress without tool arguments, images or private result bodies."""
        if protocol.exists() and protocol.stat().st_size > 256 * 1024:
            raise RuntimeError('managed protocol diagnostics exceed their bound')
        with protocol.open('a') as stream:
            os.chmod(protocol, 0o600)
            row = {'direction': direction, 'method': value.get('method'),
                   'id': value.get('id'), 'error': bool(value.get('error'))}
            if direction == 'from-native' and value.get('method') == 'elicitation/create':
                metadata = value.get('params', {}).get('_meta', {})
                row['approval_tool'] = {key: metadata.get(key) for key in ('connector_id', 'tool_name')}
            stream.write(json.dumps(row) + '\n')
    def emit(value):
        """Keep stdout exclusively MCP protocol; diagnostics belong to stderr."""
        observe('to-client', value)
        print(json.dumps(value), flush=True)
    with subprocess.Popen(argv, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True) as native:
        try:
            serve(task, args.output, native, sys.stdin, emit, observe=observe)
        finally:
            native.terminate()
            native.wait(timeout=10)


def run_fixed(task, output, factory=Operations):
    """Run a whitelisted command checkpoint without starting a model or native provider.

Events use their own execution type: they never impersonate a model turn or
native screenshot. The parent still imports exact operation receipts and
validates the selected checkpoint's independent acceptance premises.
"""
    selected = fixed_operations(task)
    if selected is None:
        raise RuntimeError('checkpoint requires the native tester, not fixed execution')
    operations = factory(task, output)
    identity = {key: task[key] for key in ('attempt', 'run_id', 'pass_id', 'check_id')}
    for operation in selected:
        result = operations.dispatch(operation)
        print(json.dumps({'type': 'fixed.operation.completed', 'identity': identity,
                          'operation': operation, 'receipt': result['receipt']}), flush=True)
    write_json(Path(output) / 'final.txt', {'status': 'pass',
        'detail': 'Fixed executor completed ' + ', '.join(selected) + '; independent receipts retained.'})
    print(json.dumps({'type': 'fixed.execution.completed', 'identity': identity}), flush=True)


if __name__ == '__main__':
    main()
