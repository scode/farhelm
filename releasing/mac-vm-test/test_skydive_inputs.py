"""Exercise the prefetch boundary without credentials, network or VMs."""

import base64
import hashlib
import io
import json
from pathlib import Path
import subprocess
import tempfile
import threading
from types import SimpleNamespace
import unittest
from unittest.mock import patch
import zlib

from guest_operations import Operations
from skydive_inputs import helpers, prepare_inputs, staged_files
from verify_release import verify


class InputTest(unittest.TestCase):
    """An optional prefetch can save work but can never authorize an installation."""

    def setUp(self):
        """Two pairs share a previous tag. A third uses a missing older release."""
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.old = 'v0.27.0'
        self.target = 'v0.28.0'
        self.pairs = {'p0-installer-upgrade': {'previous': self.old},
                      'upgrade-v0.27.0': {'previous': self.old}, 'upgrade-v0.26.0': {'previous': 'v0.26.0'}}
        self.run = SimpleNamespace(directory=self.root, selected=self.pairs.__getitem__,
                                   data={'plan': {'candidate': self.target}})
        self.installer = b'example\r\n'
        self.files = {'install.sh': self.installer,
                      'SHA256SUMS': f'{hashlib.sha256(self.installer).hexdigest()} install.sh'.encode(),
                      'SHA256SUMS.minisig': f'trusted comment: farhelm {self.target}\n'.encode()}
        candidate = self.root / 'candidate-inputs'
        candidate.mkdir()
        for name, content in self.files.items():
            (candidate / name).write_bytes(content)

    def test_reuse_and_fallback(self):
        """A missing old release leaves working pairs independent, including a concurrent ask."""
        def fetch(tag):
            if tag != self.old:
                raise OSError('private diagnostic')
            return self.files, {}

        first = staged_files(self.run, 'p0-installer-upgrade', [])
        self.assertEqual(first['files'], helpers())
        self.assertEqual(len(first['inputs']), 3)
        with patch('brick_test.metadata', side_effect=fetch) as download:
            result = prepare_inputs(self.run, self.pairs)
        self.assertEqual(download.call_count, 2)
        self.assertEqual(result, {self.old: 'prepared', 'v0.26.0': 'OSError'})
        ready = staged_files(self.run, 'p0-installer-upgrade', [])
        self.assertEqual(json.loads(zlib.decompress(base64.b64decode(ready['packed']))), helpers())
        self.assertEqual(len(ready['inputs']), 6)
        self.assertEqual(base64.b64decode(ready['inputs'][self.old + '-install.sh']), self.installer)
        self.assertEqual(staged_files(self.run, 'upgrade-v0.26.0', [])['inputs'], first['inputs'])
        self.assertNotIn('inputs', staged_files(self.run, 'p0-installer-upgrade', ['p2-feedback-send']))
        with patch('skydive_inputs.helpers', return_value={'fixed.py': 'updated'}):
            self.assertEqual(staged_files(self.run, 'fresh', [])['files'], {'fixed.py': 'updated'})

    def test_prefetch_never_supplies_guests_installation_bytes(self):
        """Even with complete reference copies, the guest must fetch every file concurrently."""
        barrier = threading.Barrier(3, timeout=5)
        def fetch(url, timeout):
            barrier.wait()
            return io.BytesIO(self.files[url.rsplit('/', 1)[1]])

        for name, value in self.files.items():
            (self.root / f'{self.target}-{name}').write_bytes(value)
        source = 'pub const RELEASE_KEY_RING: &[&str] = &["old"];'
        with (patch('verify_release.subprocess.check_output', return_value=source),
              patch('verify_release.subprocess.run', return_value=SimpleNamespace(returncode=0)) as check,
              patch('verify_release.urlopen', side_effect=fetch) as get,
              patch('sys.stdout', new_callable=io.StringIO)):
            verify(self.old, self.target, self.root / 'good', self.root)
            self.assertCountEqual([c.args[0] for c in get.call_args_list],
                                  [f'https://get.farhelm.io/{self.target}/{name}' for name in self.files])
            self.assertEqual(check.call_args.args[0][:4], ['minisign', '-V', '-P', 'old'])
            (self.root / f'{self.target}-install.sh').write_bytes(b'changed')
            with self.assertRaisesRegex(ValueError, 'install.sh changed since prefetch'):
                verify(self.old, self.target, self.root / 'bad', self.root)
            self.assertFalse((self.root / 'bad/verification.json').exists())
            self.assertEqual((self.root / 'bad/install.sh').read_bytes(), self.installer)
            get.side_effect = OSError('unavailable')
            with self.assertRaisesRegex(OSError, 'unavailable'):
                verify(self.old, self.target, self.root / 'offline', self.root)

    def test_shallow_tag(self):
        """A filtered clone must still resolve the previous tag and read its actual source."""
        def git(*args):
            return subprocess.check_output(['git', *args], cwd=self.root, timeout=15).decode().strip()

        git('init', '--quiet')
        git('config', 'uploadpack.allowFilter', 'true')
        (self.root / 'ring').write_text('example')
        git('add', 'ring')
        git('-c', 'user.name=Fixture', '-c', 'user.email=fixture@example.org',
            '-c', 'commit.gpgSign=false', 'commit', '-qm', 'fixture')
        git('-c', 'tag.gpgSign=false', 'tag', self.old)
        commit = git('rev-parse', 'HEAD')
        guest = self.root / 'guest'
        output = guest / 'attempt/output'
        (output / 'work').mkdir(parents=True)
        context = dict(skydive=[], pass_directory=str(guest), signed_inputs=str(guest / 'signed'),
                       previous=self.old, candidate=self.target, previous_commit='wrong',
                       source_url=self.root.as_uri(), source_checkout=str(guest / 'source'))
        ops = Operations(dict(check_id='old-fixture', context=context), output)
        with self.assertRaisesRegex(RuntimeError, 'previous source commit differs'):
            ops.perform('verify_candidate')
        self.assertEqual(git('-C', 'guest/source', 'rev-parse', self.old + '^{commit}'), commit)
        self.assertEqual(git('-C', 'guest/source', 'show', self.old + ':ring'), 'example')
        self.assertFalse((guest / 'source/ring').exists())
