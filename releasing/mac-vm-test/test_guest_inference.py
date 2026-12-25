"""Exercise the actual stdin bootstrap in a fictional clone against a local catalog."""

from http.server import BaseHTTPRequestHandler, HTTPServer
import json
from pathlib import Path
import stat
import subprocess
import sys
import tempfile
import threading
import tomllib
import unittest
from unittest import mock

from control import Refused
import guest_inference as inference


TOKEN = 'fixture-only-capability'


class Catalog(BaseHTTPRequestHandler):
    """Record requests in memory so a redirect or duplicate probe is observable."""

    def do_GET(self):
        """Only the expected capability may see the sample catalog."""
        authorization = self.headers.get('Authorization')
        self.server.requests.append((self.path, authorization))
        valid = authorization == 'Bearer ' + TOKEN and self.path == '/models?client_version=1.2.3'
        self.send_response(self.server.status if valid else 401)
        self.send_header('Location', '/unexpected')
        self.end_headers()
        self.wfile.write(self.server.body)

    def log_message(self, *args):
        """Keep even fictional request details out of test logs."""


class GuestInferenceTests(unittest.TestCase):
    """Use a separate child home so a guest refusal can never alter the host's Codex settings."""

    def setUp(self):
        """Use a kernel-assigned port, a private home and a fake Tart boundary."""
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.home = Path(directory.name)
        self.directory = self.home / '.codex'
        self.config = self.directory / 'config.toml'
        cli = self.home / 'codex'
        cli.write_text('#!/bin/sh\necho codex-cli 1.2.3\n')
        cli.chmod(0o700)
        self.server = HTTPServer(('127.0.0.1', 0), Catalog)
        self.server.requests = []
        self.server.status = 200
        self.server.body = b'{"models":[{"slug":"fixture"}]}'
        self.addCleanup(self.server.server_close)
        worker = threading.Thread(target=self.server.serve_forever, args=(0.01,))
        worker.start()
        self.addCleanup(worker.join)
        self.addCleanup(self.server.shutdown)
        self.control = mock.Mock()
        self.control.owned.side_effect = lambda role: 'owned-' + role
        self.control.mutate.side_effect = self.execute

    def execute(self, argv, detail, **kwargs):
        """Run the exact guest code and payload, substituting only the interpreter and guest home."""
        self.assertNotIn(TOKEN, repr((argv, detail)))
        self.assertIn(TOKEN.encode(), kwargs['input'])
        self.assertEqual(argv[:2], ['exec', '-i'])
        self.assertTrue(kwargs['capture_output'])
        completed = subprocess.run([sys.executable, *argv[4:]], check=True, timeout=15,
                                   env={'HOME': str(self.home)}, **kwargs)
        self.assertEqual((completed.stdout, completed.stderr), (b'', b''))
        return completed

    def configure(self, role='mac'):
        """Use one relay per test. Repeated calls refer to the same clone and capability."""
        inference.configure(self.control, role, self.server.server_port, TOKEN, str(self.home / 'codex'),
                            '/opt/homebrew/bin/python3' if role == 'mac' else '/usr/bin/python3')

    def test_interactive_and_native_use_same_provider(self):
        """Trusted projects must survive setup and subsequent preflight must never need an OAuth file."""
        self.directory.mkdir()
        self.directory.chmod(0o775)
        original = '[features]\nshell_tool = true\n[projects."/guest"]\ntrust_level = "trusted"\n'
        self.config.write_text(original)
        # Under umask 002 the file would be group-writable, which setup refuses.
        self.config.chmod(0o644)
        self.configure()
        self.assertEqual(self.control.mutate.call_args.args[0][2:4], ['owned-mac', '/opt/homebrew/bin/python3'])
        content = self.config.read_bytes()
        self.configure()
        self.assertEqual(self.config.read_bytes(), content)
        self.assertEqual(self.server.requests, [('/models?client_version=1.2.3', 'Bearer ' + TOKEN)] * 2)
        self.assertFalse((self.directory / 'auth.json').exists())
        self.assertEqual(stat.S_IMODE(self.directory.stat().st_mode), 0o700)
        self.assertEqual(stat.S_IMODE(self.config.stat().st_mode), 0o600)
        config = tomllib.loads(content.decode())
        self.assertEqual(config['projects'], tomllib.loads(original)['projects'])
        self.assertEqual(config['features'], {'shell_tool': True, 'api_key_model_discovery': True})
        url = f'http://127.0.0.1:{self.server.server_port}'
        expected = dict(name='OpenAI', base_url=url, wire_api='responses', supports_websockets=False,
                        requires_openai_auth=False, model_catalog_url=url + '/models')
        self.assertEqual(config['model_provider'], 'brick')
        self.assertEqual(config['model_providers']['brick'], dict(expected, experimental_bearer_token=TOKEN))
        script = Path(inference.__file__).read_text() + '\nprint(json.dumps(native_settings()[0]))'
        result = subprocess.run([sys.executable, '-I', '-'], env={'HOME': str(self.home)}, input=script,
                                check=True, timeout=10, capture_output=True, text=True)
        self.assertNotIn(TOKEN, result.stdout)
        self.assertEqual(json.loads(result.stdout), {
            'model_provider': 'brick', 'features.api_key_model_discovery': True,
            **{'model_providers.brick.' + k: v for k, v in dict(expected, env_key=inference.ENV_KEY).items()}})

    def test_linux_rechecks_live_catalog_and_absence_of_login(self):
        """A successful initial configuration must not mask a later stale login or a dead relay."""
        self.configure('linux')
        self.assertEqual(self.control.mutate.call_args.args[0][2:4], ['owned-linux', '/usr/bin/python3'])
        script = Path(inference.__file__).read_text() + '\nlinux_probe()'

        def probe():
            """Use the same fictional CLI version in place of a real CLI on the guest PATH."""
            return subprocess.run([sys.executable, '-I', '-'], input=script, text=True, timeout=15, capture_output=True,
                                  env={'HOME': str(self.home), 'PATH': str(self.home)})

        result = probe()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue(json.loads(result.stdout)['relay_catalog'])
        self.assertNotIn(TOKEN, result.stdout)
        self.server.status = 401
        self.assertNotEqual(probe().returncode, 0)
        self.assertEqual(len(self.server.requests), 3)
        self.server.status = 200
        (self.directory / 'auth.json').touch()
        self.assertNotEqual(probe().returncode, 0)
        self.assertEqual(len(self.server.requests), 3)

    def test_failed_catalog_cannot_publish_credentials_or_follow_redirects(self):
        """A listening port alone is insufficient. Refuse redirects and an empty or malformed catalog."""
        for status, body in [(302, b''), (200, b'{"models":[]}'), (200, TOKEN.encode())]:
            with self.subTest(status=status, body=body):
                self.server.status, self.server.body = status, body
                self.server.requests.clear()
                with self.assertRaises(Refused) as failure:
                    self.configure()
                self.assertNotIn(TOKEN, str(failure.exception))
                self.assertEqual(self.server.requests, [('/models?client_version=1.2.3', 'Bearer ' + TOKEN)])
                self.assertFalse(self.config.exists())

    def test_refuse_unsafe_guest_state_before_network_or_replacement(self):
        """Never redirect a capability or silently replace another provider or login."""
        self.directory.symlink_to(self.home)
        with self.assertRaises(Refused):
            self.configure()
        self.directory.unlink()
        self.directory.mkdir()
        self.config.symlink_to(self.home / 'missing')
        with self.assertRaises(Refused):
            self.configure()
        self.assertTrue(self.config.is_symlink())
        self.config.unlink()
        login = self.directory / 'auth.json'
        login.touch()
        with self.assertRaises(Refused):
            self.configure()
        self.assertTrue(login.exists())
        login.unlink()
        for text in ('model_provider = "other"', '[model_providers.brick]', 'invalid config',
                     '[features]\napi_key_model_discovery=false', 'cli_auth_credentials_store="keyring"'):
            self.config.write_text(text)
            with self.subTest(text=text), self.assertRaises(Refused):
                self.configure()
            self.assertEqual(self.config.read_text(), text)
        self.assertEqual(self.server.requests, [])

    def test_only_transient_catalog_failure_retries(self):
        """One read-only retry is bounded. A rejected bearer gets no second attempt."""
        for status, attempts, reason in ((503, 2, 'catalog'), (401, 1, 'http-401')):
            self.server.status = status
            self.server.requests.clear()
            with self.assertRaisesRegex(Refused, reason):
                self.configure()
            self.assertEqual(len(self.server.requests), attempts)
            self.assertFalse(self.config.exists())

    def test_remote_mac_runs_no_codex(self):
        """The headless peer only runs a plain command and must never receive a capability."""
        with self.assertRaises(Refused):
            self.configure('remote-mac')
        self.control.mutate.assert_not_called()
