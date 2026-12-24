"""Exercise the two HTTP boundaries with an isolated, fictional provider."""

from contextlib import closing
import gzip
from http.client import HTTPConnection
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
import socket
import tempfile
import threading
import unittest

from inference_relay import Relay


class Provider(BaseHTTPRequestHandler):
    """Hold the second event until the client sees the first or disconnects."""

    def log_message(self, *args):
        pass

    def do_GET(self):
        """Offer private headers even on success so the test detects blind forwarding."""
        body = self.rfile.read(int(self.headers.get("Content-Length", 0)))
        self.server.requests.append((self.path, dict(self.headers), body))
        self.send_response(self.server.status)
        self.send_header("Location", "/private")
        self.send_header("Set-Cookie", "private")
        if self.command == "GET":
            self.send_header("Content-Encoding", "gzip")
            self.end_headers()
            self.wfile.write(gzip.compress(b'{"models":[]}'))
            return
        self.send_header("Content-Type", "text/event-stream")
        self.end_headers()
        self.wfile.write(b"data: first\n\n")
        self.connection.settimeout(5)
        if self.server.wait_for_close:
            if self.rfile.read(1) == b"":
                self.server.disconnected.set()
        elif self.server.release.wait(5):
            self.wfile.write(b"data: last\n\n")

    do_POST = do_GET


class RelayTest(unittest.TestCase):
    def setUp(self):
        """Give each role a fresh provider, with no ambient Codex configuration."""
        self.provider = provider = ThreadingHTTPServer(("127.0.0.1", 0), Provider)
        self.addCleanup(provider.server_close)
        provider.requests = []
        provider.status = 200
        provider.release = threading.Event()
        provider.disconnected = threading.Event()
        provider.wait_for_close = False
        threading.Thread(target=provider.serve_forever, args=(0.05,), daemon=True).start()
        self.addCleanup(provider.shutdown)
        self.addCleanup(provider.release.set)
        self.path = Path(self.enterContext(tempfile.TemporaryDirectory())) / "profile.toml"
        self.path.touch(mode=0o600)
        base = f"http://127.0.0.1:{provider.server_port}/api"
        self.path.write_text(f'''
model_provider = "fixture"
[model_providers.fixture]
wire_api = "responses"
requires_openai_auth = false
base_url = "{base}"
model_catalog_url = "{base}/models"
experimental_bearer_token = "permanent"
''')

    def request(self, role, method="GET", target="/models", body=None, **headers):
        """Leave the stream open so the test controls when each event is read."""
        client = self.enterContext(closing(HTTPConnection("127.0.0.1", role.port, timeout=3)))
        headers.setdefault("Authorization", "Bearer " + role.token)
        client.request(method, target, body, headers)
        return self.enterContext(client.getresponse())

    def test_private_file(self):
        """Even valid TOML must come from a private, bounded regular file."""
        link = self.path.with_name("link")
        link.symlink_to(self.path)
        for path in (link, self.path.parent):
            with self.subTest(path=path.name), self.assertRaises(ValueError):
                with Relay(path):
                    self.fail("unexpected listener")
        for mode in (0o640, 0o604):
            self.path.chmod(mode)
            with self.subTest(mode=mode), self.assertRaises(ValueError):
                with Relay(self.path):
                    self.fail("unexpected listener")
        self.path.chmod(0o600)
        with self.path.open("a") as source:
            source.write("#" * 1024 * 1024)
        with self.assertRaises(ValueError):
            with Relay(self.path):
                self.fail("unexpected listener")

    def test_profile(self):
        """Reject catalog redirection without disclosing the profile or its path."""
        self.path.write_text(self.path.read_text().replace("/api/models", "/private"))
        with self.assertRaises(ValueError) as error:
            with Relay(self.path):
                self.fail("unexpected listener")
        self.assertNotIn(str(self.path), str(error.exception))
        self.assertNotIn("permanent", str(error.exception))

    def test_scope(self):
        """Another role's bearer and aliases of allowed paths must never reach the provider."""
        with Relay(self.path) as role, Relay(self.path) as other:
            response = self.request(role, Authorization="Bearer " + other.token)
            self.assertEqual(response.status, 401)
            for method, path in [("GET", "//models"), ("GET", "/responses"), ("POST", "/models"),
                                 ("GET", "/models?other=value"), ("POST", "/responses/extra")]:
                self.assertEqual(self.request(role, method, path).status, 404)
            self.assertEqual(self.request(role, Upgrade="websocket").status, 404)
            self.assertEqual(self.provider.requests, [])

    def test_catalog(self):
        """Preserve compressed bytes and protocol metadata across credential substitution."""
        with Relay(self.path) as role:
            response = self.request(role, target="/models?client_version=1.0", **{
                "Host": "guest", "Cookie": "private", "Session-Id": "session",
                "X-Codex-Test": "turn", "X-Client-Request-Id": "client",
            })
            self.assertEqual(response.status, 200)
            self.assertEqual(response.headers["content-encoding"], "gzip")
            self.assertEqual(gzip.decompress(response.read()), b'{"models":[]}')
            self.assertNotIn("Location", response.headers)
            self.assertNotIn("Set-Cookie", response.headers)
            [(path, headers, body)] = self.provider.requests
            self.assertEqual(path, "/api/models?client_version=1.0")
            self.assertEqual(headers["Authorization"], "Bearer permanent")
            self.assertNotEqual(headers["Host"], "guest")
            self.assertNotIn("Cookie", headers)
            self.assertEqual(headers["session-id"], "session")
            self.assertEqual(headers["x-codex-test"], "turn")
            self.assertEqual(headers["x-client-request-id"], "client")

    def test_errors(self):
        """The retry gate needs 429. Redirects must not carry credentials to another path."""
        with Relay(self.path) as role:
            for status, expected in [(302, 502), (429, 429)]:
                self.provider.status = status
                response = self.request(role)
                self.assertEqual(response.status, expected)
                self.assertNotIn("Location", response.headers)
                self.assertEqual(response.read(), b"")
            self.assertEqual(len(self.provider.requests), 2)

    def test_stream(self):
        """Require the first event while EOF is impossible, including with compressed input."""
        with Relay(self.path) as role:
            compressed = gzip.compress(b"{}")
            response = self.request(role, "POST", "/responses", compressed, **{"Content-Encoding": "gzip"})
            self.assertEqual(response.headers["content-type"], "text/event-stream")
            self.assertEqual(response.readline(), b"data: first\n")
            self.provider.release.set()
            self.assertEqual(response.read(), b"\ndata: last\n\n")
            [(path, headers, body)] = self.provider.requests
            self.assertEqual(path, "/api/responses")
            self.assertEqual(headers["content-encoding"], "gzip")
            self.assertEqual(body, compressed)

    def test_shutdown(self):
        """Role exit revokes a running stream on both sides without waiting for provider EOF."""
        self.provider.wait_for_close = True
        with Relay(self.path) as role:
            response = self.request(role, "POST", "/responses", b"{}")
            self.assertEqual(response.readline(), b"data: first\n")
        self.assertTrue(self.provider.disconnected.wait(3))
        self.assertEqual(response.read(), b"\n")
        with self.assertRaises(ConnectionRefusedError):
            socket.create_connection(("127.0.0.1", role.port), timeout=3)
