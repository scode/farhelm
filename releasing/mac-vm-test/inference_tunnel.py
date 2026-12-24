"""Give one disposable guest a loopback path to the host's inference relay.

The guest gets a public key. The host needs neither an SSH agent nor an
entry for a short-lived DHCP address in the operator's known_hosts.
"""

import base64
from contextlib import suppress
import ipaddress
import os
from pathlib import Path
import re
import secrets
import select
import shlex
import subprocess
import tempfile
import time
import uuid

from control import Refused
from network import HOST_KEY, MAC_PYTHON


# The peer may already authorize the GUI Mac. Append without following
# symlinks, changing the account's other keys or trusting HOME from Tart.
AUTHORIZE = """
import os, pwd, stat, sys

account = pwd.getpwuid(os.getuid())
if account.pw_name != sys.argv[1]:
    raise SystemExit('unexpected Tart account')
os.chdir(account.pw_dir)
try:
    os.mkdir('.ssh', 0o700)
except FileExistsError:
    pass
directory = os.open('.ssh', os.O_DIRECTORY | os.O_NOFOLLOW)
if os.fstat(directory).st_uid != account.pw_uid:
    raise SystemExit('unexpected .ssh owner')
flags = os.O_WRONLY | os.O_APPEND | os.O_CREAT | os.O_NOFOLLOW | os.O_NONBLOCK
with os.fdopen(os.open('authorized_keys', flags, 0o600, dir_fd=directory), 'wb') as out:
    info = os.fstat(out.fileno())
    if not stat.S_ISREG(info.st_mode) or info.st_uid != account.pw_uid or info.st_nlink != 1:
        raise SystemExit('unsafe authorized_keys')
    out.write(b'\\n' + sys.stdin.buffer.read() + b'\\n')
"""


def public_key(raw):
    """Keep one Ed25519 identity, dropping any machine-specific comment.

    Neither a second host pin nor another authorization line may ride along
    in what should be the comment of the first key.
    """
    lines = raw.splitlines()
    fields = lines[0].split() if len(lines) == 1 else []
    if len(fields) < 2 or fields[0] != b'ssh-ed25519' or not re.fullmatch(rb'[A-Za-z0-9+/]{68}', fields[1]):
        raise Refused('expected one Ed25519 public key')
    # SSH encodes two length-prefixed strings, the algorithm and 32-byte
    # public key. The 51-byte record takes 68 base64 characters.
    if not base64.b64decode(fields[1]).startswith(b'\0\0\0\x0bssh-ed25519\0\0\0 '):
        raise Refused('invalid Ed25519 key encoding')
    return b' '.join(fields[:2])


class Tunnel:
    """Enter under Control.locked() and keep the context through guest shutdown.

    The caller owns the relay and can poll check() while the fixture is live.
    Shutdown itself can disconnect SSH, so exiting only reaps our host child.
    """

    def __init__(self, control, role, relay_port, linux_user=None, *, spawn=subprocess.Popen):
        if role not in ('mac', 'linux'):
            raise Refused('unexpected inference guest')
        self.user = 'admin' if role == 'mac' else linux_user
        if not self.user or not re.fullmatch(r'[a-z_][a-z0-9_-]*[$]?', self.user):
            raise Refused('invalid inference guest account')
        if type(relay_port) is not int or not 1 <= relay_port <= 65535:
            raise Refused('invalid inference relay port')
        self.control = control
        self.role = role
        self.relay_port = relay_port
        self.port = 49152 + secrets.randbelow(16384)
        self.spawn = spawn
        self.child = None

    def __enter__(self):
        """Discard the private key as soon as the authenticated session is up."""
        c = self.control
        guest = c.owned(self.role)
        try:
            address = ipaddress.IPv4Address(c.command('ip', guest, '--wait', '10',
                                                      capture_output=True).stdout.decode().strip())
        except ValueError:
            raise Refused('invalid inference guest address') from None
        if (not address.is_private or address.is_loopback or address.is_link_local
                or address.is_reserved or address.is_unspecified):
            raise Refused('expected a private guest IPv4 address')
        pin = public_key(c.command('exec', guest, '/bin/cat', HOST_KEY, capture_output=True).stdout)
        prefix = f'fh-{uuid.UUID(c.data["run_id"]).hex[:8]}-{self.role}-'
        try:
            with tempfile.TemporaryDirectory(dir='/tmp', prefix=prefix) as work:
                identity = Path(work) / 'key'
                known = Path(work) / 'known_hosts'
                known.write_bytes(str(address).encode() + b' ' + pin + b'\n')
                c.runner(['/usr/bin/ssh-keygen', '-q', '-t', 'ed25519', '-N', '', '-C', '', '-f', str(identity)],
                         check=True, timeout=10, stdin=subprocess.DEVNULL, capture_output=True)
                key = public_key(identity.with_suffix('.pub').read_bytes())
                self._authorize(guest, key)
                self._start(str(address), str(identity), str(known))
        except BaseException:
            self._stop()
            raise
        return self

    def _authorize(self, guest, key):
        """Limit the key to this listener and a pipe for the owner's lifetime.

        OpenSSH's port-forwarding option restores both directions under
        restrict. Constrain the unused direction to a reserved invalid name.
        """
        options = (f'restrict,port-forwarding,permitlisten="127.0.0.1:{self.port}",'
                   'permitopen="invalid.invalid:1",command="/bin/cat" ')
        python = MAC_PYTHON if self.role == 'mac' else '/usr/bin/python3'
        self.control.mutate(['exec', '-i', guest, python, '-I', '-c', AUTHORIZE, self.user],
                            'Authorize the temporary inference forward on the owned clone.',
                            input=options.encode() + key, capture_output=True)

    def _start(self, address, identity, known):
        """Journal setup synchronously so the next owner can see its outcome."""
        command = ['/usr/bin/ssh', '-F', '/dev/null', '-T', '-i', identity,
                   '-o', 'IdentitiesOnly=yes', '-o', 'IdentityAgent=none',
                   '-o', 'StrictHostKeyChecking=yes', '-o', 'GlobalKnownHostsFile=/dev/null',
                   '-o', f'UserKnownHostsFile={known}', '-o', 'UpdateHostKeys=no',
                   '-o', 'BatchMode=yes', '-o', 'ExitOnForwardFailure=yes',
                   '-o', 'ConnectTimeout=10', '-o', 'ServerAliveInterval=10', '-o', 'ServerAliveCountMax=3',
                   '-R', f'127.0.0.1:{self.port}:127.0.0.1:{self.relay_port}', '-l', self.user, address, '/bin/cat']
        event = str(uuid.uuid4())
        display = shlex.join(command)
        self.control.record('intent', event, display, 'Start the guest inference forward.')
        try:
            self.child = self.spawn(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
            self._ready()
            self.check()
        except BaseException as error:
            self.control.record('result', event, display, f'Forward setup failed ({type(error).__name__}).')
            raise
        self.control.record('result', event, display, 'Authenticated inference forward ready.')

    def _ready(self):
        """Require a reply from the forced command, even on a quiet guest.

        SSH requests the forward before starting the command. With
        ExitOnForwardFailure a rejected listener must fail setup. Keeping
        stdin open also ties the remote cat to the coordinator's lifetime
        if it dies without unwinding its context managers.
        """
        challenge = secrets.token_hex(16).encode() + b'\n'
        self.child.stdin.write(challenge)
        self.child.stdin.flush()
        deadline = time.monotonic() + 20
        while challenge:
            stream = self.child.stdout
            if not select.select([stream], [], [], max(0, deadline - time.monotonic()))[0]:
                raise Refused('inference SSH readiness timed out')
            reply = os.read(stream.fileno(), len(challenge))
            if not reply or not challenge.startswith(reply):
                raise Refused('inference SSH readiness failed')
            challenge = challenge[len(reply):]

    def check(self):
        """Report a dead SSH transport independently of provider availability."""
        if self.child is None or self.child.poll() is not None:
            raise Refused(f'{self.role} inference SSH tunnel is down')

    def _stop(self):
        """Bound the wait even if forwarded connections outlive the session."""
        child = self.child
        if child is None:
            return
        try:
            if child.poll() is None:
                child.terminate()
            try:
                child.wait(timeout=3)
            except subprocess.TimeoutExpired:
                child.kill()
                child.wait(timeout=3)
        finally:
            # A failed handshake can leave buffered challenge bytes on a
            # broken pipe. Don't replace the original failure on close.
            self.child = None
            for stream in (child.stdout, child.stdin):
                with suppress(OSError):
                    stream.close()

    def __exit__(self, *_):
        self._stop()
