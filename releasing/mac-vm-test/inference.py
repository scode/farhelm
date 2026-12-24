"""Inference belongs to the foreground owner of a single working pair."""

from contextlib import contextmanager, ExitStack
import fcntl
from pathlib import Path
import threading

from control import Refused
from guest_inference import configure
from inference_relay import Relay
from inference_tunnel import Tunnel


@contextmanager
def connect(control, config, roles, linux_user):
    """Give each active guest its own short-lived route to the host provider.

    Enter under the pair lock, after pinned guest networking is ready. A
    partial setup unwinds immediately, even though the caller must still
    supervise the guests. The surviving configuration on a retained trial
    disk points at a dead listener once the foreground owner exits.
    """
    if roles not in (('mac',), ('mac', 'linux')):
        raise Refused('inference requires owned Mac or Mac and Linux guests')
    with ExitStack() as resources:
        tunnels = []
        for role in roles:
            relay = resources.enter_context(Relay(Path(config['inference_profile'])))
            tunnel = resources.enter_context(Tunnel(control, role, relay.port, linux_user))
            runtime = config['settings']
            cli, python = ((runtime['codex'], runtime['python']) if role == 'mac'
                           else ('codex', '/usr/bin/python3'))
            configure(control, role, tunnel.port, relay.token, cli, python)
            tunnels.append(tunnel)
        # Linux setup may have taken long enough to lose the first connection.
        for tunnel in tunnels:
            tunnel.check()
        with _lease(control.directory, tunnels):
            yield


@contextmanager
def _lease(directory, tunnels):
    """Advertise readiness across CLI calls until the owner or either SSH child exits.

    The monitor never takes a workflow lock. In particular, a stalled operator
    handoff cannot keep a dead tunnel marked live. Losing the lease fences
    new work without interfering with collecting evidence or retiring VMs.
    """
    with (directory / '.inference.lock').open('xb') as stream:
        fcntl.flock(stream, fcntl.LOCK_EX)
        stop = threading.Event()

        def watch():
            """Release the lease on the first observed loss, including a monitor failure."""
            try:
                while not stop.wait(0.5):
                    for tunnel in tunnels:
                        tunnel.check()
            except Refused:
                # Expected on guest shutdown too. Only a ready pair needs the lease.
                return
            finally:
                fcntl.flock(stream, fcntl.LOCK_UN)

        worker = threading.Thread(target=watch, daemon=True)
        worker.start()
        try:
            yield worker
        finally:
            stop.set()
            worker.join()


def live(directory):
    """A shared probe never impersonates the exclusive owner to another reader."""
    try:
        with (directory / '.inference.lock').open('rb') as stream:
            try:
                fcntl.flock(stream, fcntl.LOCK_SH | fcntl.LOCK_NB)
            except BlockingIOError:
                return True
    except FileNotFoundError:
        pass
    return False


def require_live(run, pair, entry):
    """Fence dispatch only. A stopped reply must still be importable after transport loss."""
    if entry.get('inference_roles') and not live(run.directory / pair):
        raise Refused('inference owner or tunnel lost, preserve evidence and use a fresh pair')
