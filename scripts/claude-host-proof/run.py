"""Build the opt-in host client and record the isolated denial experiment.

Only setup has a network. Never start the downloaded programs on the build
machine, even to ask for their versions. The scripted peer also runs on its
own for machines where the SDK profile isn't available.
"""

import argparse
import json
from pathlib import Path
import platform
import shutil
import signal
import subprocess
import sys
import tempfile
import uuid

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
# Same Ubuntu base as the Linux test workers. Pull by digest, never by tag.
IMAGE = "docker.io/library/ubuntu@sha256:fe81560990fae86dc4743202b2cb4d3df98d0bcf949173cecef15ce1127ef852"
TEST = "claude_host_proof"


def build(driver: bool = False) -> tuple[Path, Path]:
    """Use Cargo's paths even when the worker has a custom target directory."""
    target = ["farhelm-supervisor", "--lib"] if driver else ["farhelm", "--test", TEST]
    output = subprocess.check_output([
        "cargo", "test", "--locked", "--no-run", "-p", *target,
        "--message-format=json-render-diagnostics",
    ], cwd=ROOT, text=True)
    if driver:
        # A supervisor library test doesn't build the production shim
        # and host executable the way the CLI integration test does.
        output += subprocess.check_output([
            "cargo", "build", "--locked", "-p", "farhelm", "--bin", "farhelm",
            "--message-format=json-render-diagnostics",
        ], cwd=ROOT, text=True)
    binaries = {}
    for line in output.splitlines():
        event = json.loads(line)
        if event.get("executable"):
            binaries[event["target"]["name"]] = Path(event["executable"])
    return binaries["farhelm_supervisor" if driver else TEST], binaries["farhelm"]


def record(label: str, command: list[str], env: dict[str, str] | None = None) -> int:
    """Retain one recorder directory even when a preflight fails before the first test."""
    argv = [
        sys.executable, "-B", "scripts/record-test-run.py", "--kind", "development",
        "--selection", label, "--concurrency", "one process at a time", "--timeout", "600",
        "--", *command,
    ]
    recorder = None
    interrupted = None

    def forward(signum, _frame):
        """The recorder owns a separate test group. Let it reap that group and finalize evidence."""
        nonlocal interrupted
        interrupted = interrupted or signum
        if recorder is not None:
            recorder.send_signal(signum)

    previous = {sig: signal.signal(sig, forward) for sig in (signal.SIGINT, signal.SIGTERM)}
    try:
        with subprocess.Popen(argv, cwd=ROOT, env=env, start_new_session=True) as recorder:
            # Cancellation can race the return from Popen.
            if interrupted is not None:
                recorder.send_signal(interrupted)
            status = recorder.wait()
        return 128 + interrupted if interrupted is not None else status
    finally:
        for sig, handler in previous.items():
            signal.signal(sig, handler)


def scripted(client: Path, home: Path, ssh: bool) -> int:
    """Run without Podman or any vendor code. Pass absolute paths before entering the empty home."""
    runtime = shutil.which("deno")
    if not runtime:
        print("COULD NOT RUN: scripted recovery requires Deno", file=sys.stderr)
        return 77
    # libtest returns success for an empty selection too.
    cases = ["joined_denial", "scripted_recovery", "scripted_limits", "scripted_gap", "scripted_lifetime"]
    if ssh:
        # Once this succeeds, losing the next connection is a test failure.
        probe = ["/usr/bin/ssh", "-4", "-T", "-oBatchMode=yes", "-oStrictHostKeyChecking=yes",
                 "-oControlMaster=no", "-oControlPath=none", "-oConnectTimeout=10", "localhost", "true"]
        if (platform.system() != "Linux" or not Path(probe[0]).is_file()
                or subprocess.run(probe, stdin=subprocess.DEVNULL).returncode):
            print("COULD NOT RUN: requires a Linux worker with self-SSH", file=sys.stderr)
            return 77
        cases.append("scripted_ssh")
    listed = subprocess.check_output([client, "--list", "--ignored"], text=True)
    for case in cases:
        if f"{case}: test" not in listed.splitlines():
            raise ValueError(f"missing {case} test")
    return record("scripted host recovery", [
        str(client), "--ignored", "--exact", *cases, "--test-threads=1", "--nocapture",
    ], {
        "PATH": "/usr/bin:/bin", "HOME": str(home),
        "FH_PROOF_DENO": str(Path(runtime).resolve()), "FH_PROOF_DIR": str(HERE),
        "FH_PROOF_BACKEND": "scripted",
    })


def isolated(client: Path, farhelm: Path, scratch: Path, driver: bool) -> int:
    """Mount only the two executables, staged dependencies and fixture sources.

    Cargo embeds the absolute Farhelm path in the client. Mount that file at its
    build path instead of exposing the rest of the checkout or its parent.
    """
    podman = shutil.which("podman")
    if not podman or platform.system() != "Linux" or platform.machine() != "x86_64":
        print("COULD NOT RUN: Linux x86_64 with rootless Podman required", file=sys.stderr)
        return 77
    pod = [podman, "--remote=false"]
    rootless = subprocess.check_output(pod + ["info", "--format", "{{.Host.Security.Rootless}}"], text=True)
    if rootless.strip() != "true":
        print("COULD NOT RUN: refusing rootful Podman", file=sys.stderr)
        return 77
    stage = scratch / "stage"
    profile = ["--driver"] if driver else []
    subprocess.run([sys.executable, "-I", "-B", str(HERE / "stage.py"), str(stage), *profile], check=True)
    missing = subprocess.run(pod + ["image", "exists", IMAGE]).returncode
    if missing:
        subprocess.run(pod + ["pull", IMAGE], check=True)

    # A private name lets the timeout path clean up just this run. The base is
    # a shared bootstrap input. There is no derived image or persistent volume.
    name = "fh-proof-" + scratch.name
    print("container", name, flush=True)
    command = pod + [
        "run", "--init", "--rm", "--name", name, "--pull=never", "--network=none",
        "--http-proxy=false", "--read-only", "--cap-drop=all", "--security-opt=no-new-privileges",
        "--tmpfs=/tmp:rw,exec,nosuid,nodev,size=1g,mode=1777", "--workdir=/tmp",
        "--volume", f"{client}:/client:ro",
        "--volume", f"{stage}:/stage:ro",
    ]
    if not driver:
        command.extend(["--volume", f"{farhelm}:{farhelm}:ro"])
    else:
        command.extend(["--volume", f"{farhelm}:/farhelm:ro",
                        "--volume", f"{stage}/sdk:/global/@anthropic-ai/claude-agent-sdk:ro"])
    for module in ("inside", "helper", "scripted", "sdk", "messages"):
        source = HERE / f"{module}.ts"
        if source.is_symlink() or not source.is_file():
            raise ValueError("fixture must contain only regular TypeScript files")
        command.extend(["--volume", f"{source}:/fixture/{source.name}:ro"])
    command.extend([
        IMAGE, "/usr/bin/env", "-i", "HOME=/tmp/home", "PATH=/usr/bin:/bin",
        "DENO_NO_UPDATE_CHECK=1", "DENO_DIR=/tmp/cache", "/stage/deno", "run",
        "--no-config", "--no-lock", "--no-npm", "--cached-only", "-A", "/fixture/inside.ts", *profile,
    ])
    try:
        return record("isolated Claude host proof", command)
    finally:
        subprocess.run(pod + ["rm", "--force", "--ignore", name], check=True)


def main() -> int:
    """Keep all setup artifacts disposable, including partial downloads."""
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--scripted-only", action="store_true")
    mode.add_argument("--driver", action="store_true")
    parser.add_argument("--ssh-localhost", action="store_true", help="also check logout on a disposable Linux worker")
    args = parser.parse_args()
    if args.ssh_localhost and not args.scripted_only:
        parser.error("--ssh-localhost requires --scripted-only")
    client, farhelm = build(args.driver)
    parent = Path(tempfile.gettempdir()) / "farhelm-tmp"
    parent.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=parent, prefix=str(uuid.uuid4()) + "-") as temporary:
        scratch = Path(temporary)
        print("staging directory", scratch, flush=True)
        if args.scripted_only:
            return scripted(client, scratch, args.ssh_localhost)
        return isolated(client, farhelm, scratch, args.driver)


if __name__ == "__main__":
    sys.exit(main())
