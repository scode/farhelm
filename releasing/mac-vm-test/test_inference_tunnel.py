"""Exercise the SSH lifecycle with real pipes and fictional guest identities."""

import base64
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import Mock, patch
import uuid

from control import Refused
from inference_tunnel import AUTHORIZE, Tunnel
from network import HOST_KEY, MAC_PYTHON


def key(byte):
    """Make distinct synthetic wire records so swapping the two keys fails."""
    data = b'\0\0\0\x0bssh-ed25519\0\0\0 ' + byte * 32
    return b'ssh-ed25519 ' + base64.b64encode(data)


class Tunnels(unittest.TestCase):
    """Use a private control journal and a local echo peer in place of Tart."""

    def setUp(self):
        self.control = Mock(data={'run_id': str(uuid.uuid4())})
        self.control.owned.return_value = 'owned-clone'
        self.control.command.side_effect = [
            Mock(stdout=b'192.168.64.2\n'), Mock(stdout=key(b'h') + b' guest-comment\n')]
        self.control.runner.side_effect = self.generate
        self.peer = ['/bin/cat']

    def generate(self, argv, **kwargs):
        """Stand in for keygen without generating an actual login identity."""
        self.identity = Path(argv[argv.index('-f') + 1])
        self.assertEqual(self.identity.parent.stat().st_mode & 0o777, 0o700)
        self.identity.write_bytes(b'private-placeholder')
        self.identity.with_suffix('.pub').write_bytes(key(b'c') + b' host-comment\n')

    def spawn(self, argv, **kwargs):
        """Observe the pin and durable intent before allowing a real spawn."""
        self.argv = argv
        self.assertEqual(self.control.record.call_args.args[0], 'intent')
        known = next(arg.split('=', 1)[1] for arg in argv if arg.startswith('UserKnownHostsFile='))
        self.assertEqual(Path(known).read_bytes(), b'192.168.64.2 ' + key(b'h') + b'\n')
        self.child = subprocess.Popen(self.peer, **kwargs)
        return self.child

    def test_mac(self):
        """Keep the listener live after destroying the key and reap it without Tart."""
        with Tunnel(self.control, 'mac', 33441, spawn=self.spawn) as tunnel:
            tunnel.check()
            self.assertFalse(self.identity.parent.exists())
            self.control.owned.assert_called_once_with('mac')
            self.control.command.assert_called_with('exec', 'owned-clone', '/bin/cat', HOST_KEY, capture_output=True)
            mutation = self.control.mutate.call_args
            self.assertEqual(mutation.args[0], ['exec', '-i', 'owned-clone', MAC_PYTHON, '-I', '-c', AUTHORIZE, 'admin'])
            self.assertTrue(49152 <= tunnel.port <= 65535)
            self.assertEqual(mutation.kwargs['input'],
                             (f'restrict,port-forwarding,permitlisten="127.0.0.1:{tunnel.port}",'
                              'permitopen="invalid.invalid:1",command="/bin/cat" ').encode() + key(b'c'))
            self.assertEqual(self.argv[self.argv.index('-R') + 1], f'127.0.0.1:{tunnel.port}:127.0.0.1:33441')
            self.assertEqual(self.argv[-4:], ['-l', 'admin', '192.168.64.2', '/bin/cat'])
            self.assertEqual(self.argv[:5], ['/usr/bin/ssh', '-F', '/dev/null', '-T', '-i'])
            for option in ('IdentitiesOnly=yes', 'IdentityAgent=none', 'StrictHostKeyChecking=yes',
                           'GlobalKnownHostsFile=/dev/null', 'BatchMode=yes', 'ExitOnForwardFailure=yes'):
                self.assertIn(option, self.argv)
            intent, result = self.control.record.call_args_list
            self.assertEqual(result.args[:3], ('result', *intent.args[1:3]))
            for forbidden in ('ssh-ed25519', 'private-placeholder', 'guest-comment', 'host-comment'):
                self.assertNotIn(forbidden, str(self.control.record.call_args_list))
            self.control.reset_mock()
        self.assertEqual(self.control.mock_calls, [])
        self.assertIsNotNone(self.child.returncode)
        self.assertTrue(self.child.stdin.closed and self.child.stdout.closed)

    def test_linux_disconnect(self):
        """The profile account must match both ends. Even exit zero loses the tunnel."""
        with Tunnel(self.control, 'linux', 33441, 'guest', spawn=self.spawn) as tunnel:
            self.assertEqual(self.argv[-3], 'guest')
            self.assertEqual(self.control.mutate.call_args.args[0][3:], ['/usr/bin/python3', '-I', '-c', AUTHORIZE, 'guest'])
            self.child.stdin.close()
            self.assertEqual(self.child.wait(timeout=3), 0)
            with self.assertRaisesRegex(Refused, 'linux.*down'):
                tunnel.check()

    def test_unowned(self):
        """Ownership failure must precede even the DHCP lookup."""
        self.control.owned.side_effect = Refused('replaced')
        with self.assertRaisesRegex(Refused, 'replaced'):
            with Tunnel(self.control, 'mac', 33441, spawn=self.spawn):
                self.fail()
        self.control.command.assert_not_called()
        self.control.runner.assert_not_called()

    def test_multiple_pins(self):
        """A second key in the guest response cannot broaden host trust."""
        self.control.command.side_effect = [Mock(stdout=b'192.168.64.2'), Mock(stdout=key(b'h') + b'\n' + key(b'x'))]
        with self.assertRaisesRegex(Refused, 'one Ed25519'):
            with Tunnel(self.control, 'mac', 33441, spawn=self.spawn):
                self.fail()
        self.control.mutate.assert_not_called()

    def test_setup_timeout(self):
        """A live process alone cannot establish the guest has accepted the forward."""
        self.peer = [sys.executable, '-c', 'import sys; sys.stdin.read()']
        with patch('inference_tunnel.select.select', return_value=([], [], [])):
            with self.assertRaisesRegex(Refused, 'timed out'):
                with Tunnel(self.control, 'mac', 33441, spawn=self.spawn):
                    self.fail()
        self.assertIsNotNone(self.child.returncode)
        self.assertFalse(self.identity.parent.exists())
        self.assertIn('failed', self.control.record.call_args.args[-1])

    def test_journal_failure(self):
        """An unrecordable result after authentication must unwind the live child."""
        self.control.record.side_effect = [None, OSError('journal')]
        with self.assertRaisesRegex(OSError, 'journal'):
            with Tunnel(self.control, 'mac', 33441, spawn=self.spawn):
                self.fail()
        self.assertIsNotNone(self.child.returncode)
        self.assertFalse(self.identity.parent.exists())

    def test_stubborn_child(self):
        """Teardown cannot depend on the remote session accepting a graceful stop."""
        with Tunnel(self.control, 'mac', 33441, spawn=self.spawn):
            # Simulate a stuck first wait. Retain the real wait to prove the
            # owned process actually died from the escalation.
            wait = self.child.wait
            self.child.terminate = Mock()
            self.child.wait = Mock(side_effect=[subprocess.TimeoutExpired('ssh', 3), None])
            self.child.kill = Mock(wraps=self.child.kill)
        self.child.kill.assert_called_once()
        self.assertLess(wait(timeout=3), 0)

    def test_authorize(self):
        """Keep peer authorization intact and never redirect the append via a symlink."""
        with tempfile.TemporaryDirectory() as root:
            setup = ('import pwd, types, os\n'
                     'pwd.getpwuid = lambda uid: types.SimpleNamespace(pw_uid=uid, pw_name="guest", pw_dir=os.getcwd())\n')
            cmd = [sys.executable, '-I', '-c', setup + AUTHORIZE, 'guest']
            path = Path(root, '.ssh', 'authorized_keys')
            path.parent.mkdir()
            path.write_bytes(b'existing')
            subprocess.run(cmd, input=b'new', cwd=root, check=True, timeout=5)
            self.assertEqual(path.read_bytes(), b'existing\nnew\n')
            original = path.rename(path.with_name('other'))
            path.symlink_to(original)
            self.assertTrue(path.is_symlink())
            result = subprocess.run(cmd, input=b'unwanted', cwd=root, capture_output=True, timeout=5)
            self.assertNotEqual(result.returncode, 0)
            self.assertEqual(original.read_bytes(), b'existing\nnew\n')
