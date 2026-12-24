"""Host-only HTTP bridge for one brick-test role.

The guest gets a short-lived bearer for two operations. Only the host reads the
provider profile. Successful provider payloads are trusted and streamed as-is.
"""

from contextlib import closing, contextmanager, suppress
from http.client import HTTPConnection, HTTPSConnection, HTTPException
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import os
from pathlib import Path
import re
import secrets
import socket
import stat
import threading
import tomllib
from urllib.parse import urlsplit


def _read_profile(path: Path):
    """Check the descriptor we actually read. A FIFO mustn't stall setup before fstat."""
    limit = 1024 * 1024
    fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    try:
        info = os.fstat(fd)
        if not stat.S_ISREG(info.st_mode) or info.st_mode & 0o077 or info.st_size > limit:
            raise ValueError()
        # The profile may grow between fstat and the read.
        with open(fd, "rb", closefd=False) as source:
            data = source.read(limit + 1)
        if len(data) > limit:
            raise ValueError()
        return tomllib.loads(data.decode())
    finally:
        os.close(fd)


def provider(path: Path):
    """Select one explicit bearer provider. Never fall back to a host login."""
    try:
        config = _read_profile(path)
        provider = config["model_providers"][config["model_provider"]]
        base = provider["base_url"].rstrip("/")
        url = urlsplit(base)
        token = provider["experimental_bearer_token"]
        catalog = base + "/models"
        if (
            provider["wire_api"] == "responses"
            and provider["requires_openai_auth"] is False
            and provider.get("model_catalog_url", catalog) == catalog
            and url.scheme in ("http", "https")
            and url.hostname and url.port != 0 and url.username is None
            and re.fullmatch(r"[!-~]+", base) and "?" not in base and "#" not in base
            and re.fullmatch(r"[!-~]+", token)
        ):
            return url, token
    except (OSError, ValueError, KeyError, AttributeError, TypeError):
        # File and decoder errors can contain the private path or profile text.
        pass
    raise ValueError("Expected a readable Codex Responses provider profile with bearer authentication")


class _Server(ThreadingHTTPServer):
    """Track both sockets even when http.client hands ownership to a response."""

    def __init__(self, provider, token):
        self.provider = provider
        self.token = token
        self.lock = threading.Lock()
        self.active = set()
        self.closed = False
        super().__init__(("127.0.0.1", 0), _Handler)

    @contextmanager
    def live(self, sock):
        """A late accept or DNS completion cannot authorize a request after exit."""
        with self.lock:
            if self.closed:
                raise ConnectionAbortedError()
            self.active.add(sock)
        try:
            yield
        finally:
            with self.lock:
                self.active.remove(sock)

    def revoke(self):
        """Interrupt reads and writes without waiting for provider or guest EOF."""
        with self.lock:
            self.closed = True
            for sock in self.active:
                with suppress(OSError):
                    sock.shutdown(socket.SHUT_RDWR)

    def handle_error(self, request, client_address):
        # The default traceback can include private request or provider data.
        pass


class Relay:
    """Keep the context open for the lifetime of the role's SSH forward."""

    def __init__(self, profile_path: Path):
        self._path = profile_path

    def __enter__(self):
        self.token = secrets.token_hex(32)
        self._server = _Server(provider(self._path), self.token)
        self.port = self._server.server_port
        self._thread = threading.Thread(target=self._server.serve_forever, args=(0.05,), daemon=True)
        try:
            self._thread.start()
        except BaseException:
            self._server.server_close()
            raise
        return self

    def __exit__(self, *exc):
        self._server.revoke()
        self._server.shutdown()
        self._server.server_close()
        self._thread.join()


_REQUEST = {
    "accept", "content-type", "content-encoding", "user-agent", "if-none-match",
    "session-id", "thread-id", "session_id", "thread_id", "originator",
    "x-client-request-id", "x-openai-internal-codex-responses-lite", "openai-beta",
}
_RESPONSE = {"content-type", "content-encoding", "etag", "x-request-id", "x-models-etag"}


def _headers(message, allowed):
    """Keep Codex metadata. Never copy routing, cookies or authorization."""
    result = {}
    for key, value in message.items():
        key = key.lower()
        if key in allowed or re.fullmatch("x-codex-[a-z0-9_-]+", key):
            if key in result or not re.fullmatch(r"[ -~]*", value):
                raise ValueError()
            result[key] = value
    return result


class _Handler(BaseHTTPRequestHandler):
    # One request per connection. This also lets us stream dechunked HTTP
    # bodies to EOF without copying the upstream transfer framing.
    timeout = 30

    def handle(self):
        with self.server.live(self.connection):
            super().handle()

    def log_message(self, *args):
        # Even malformed request lines and unknown methods can contain secrets.
        pass

    def send_error(self, code, *args):
        """Suppress reflected parser diagnostics, including unknown methods."""
        self.send_response_only(code)
        self.send_header("Connection", "close")
        self.end_headers()

    def do_GET(self):
        """Check the guest request completely before opening a provider connection."""
        auth = self.headers.get_all("Authorization", [])
        if len(auth) != 1 or not secrets.compare_digest(
            auth[0].encode(), f"Bearer {self.server.token}".encode()
        ):
            return self.send_error(401)

        # BaseHTTPRequestHandler normalizes leading slashes. Check the raw
        # target so even a normalized alias can't select an endpoint.
        target = self.requestline.split()[1]
        if self.command == "GET":
            valid = re.fullmatch(r"/models(?:\?client_version=[a-zA-Z0-9._+-]+)?", target)
        else:
            valid = target == "/responses"
        if not valid or "Upgrade" in self.headers:
            return self.send_error(404)

        # Require a known-size request. Accept exactly one framing so a
        # partial or ambiguous body can never start an inference request.
        lengths = self.headers.get_all("Content-Length", [] if self.command == "POST" else ["0"])
        if ("Transfer-Encoding" in self.headers or len(lengths) != 1
                or not re.fullmatch("[0-9]{1,10}", lengths[0])):
            return self.send_error(400)
        size = int(lengths[0])
        if self.command == "GET" and size:
            return self.send_error(400)
        if size > 64 * 1024 * 1024:
            return self.send_error(413)
        try:
            headers = _headers(self.headers, _REQUEST)
        except ValueError:
            return self.send_error(400)
        body = self.rfile.read(size)
        if len(body) != size:
            return self.send_error(400)

        url, token = self.server.provider
        headers["Authorization"] = f"Bearer {token}"
        headers["Accept-Encoding"] = "identity"
        connection = HTTPSConnection if url.scheme == "https" else HTTPConnection
        started = False
        try:
            with closing(connection(url.hostname, url.port, timeout=15)) as upstream:
                upstream.connect()
                upstream.sock.settimeout(300)
                with self.server.live(upstream.sock):
                    upstream.request(self.command, url.path + target, body or None, headers)
                    with upstream.getresponse() as response:
                        status = response.status
                        if not 200 <= status < 300 and status != 304:
                            return self.send_error(status if 400 <= status < 600 else 502)
                        fields = _headers(response.headers, _RESPONSE)
                        started = True
                        self.send_response_only(status)
                        for key, value in fields.items():
                            self.send_header(key, value)
                        self.end_headers()
                        # read(n) can wait for the entire buffer while Codex
                        # is waiting for an SSE event already on the socket.
                        while chunk := response.read1(65536):
                            self.wfile.write(chunk)
        except (OSError, HTTPException, ValueError):
            if not started:
                self.send_error(502)

    do_POST = do_GET
