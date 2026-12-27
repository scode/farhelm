"""Build and check the four Farhelm archives. Run from the checkout root with Python 3.11+.

The Mac builder and separate ARM verifier execute their native CLIs. Assembly and public validation run on x86-64
and check the entire set. Hashes bind the native checks to the bytes crossing those boundaries.
"""

import hashlib
import json
import os
from pathlib import Path
import platform
import subprocess
import sys
import tarfile
import tempfile
import tomllib

MAC = "aarch64-apple-darwin"
ARM = "aarch64-unknown-linux-musl"
X86 = "x86_64-unknown-linux-musl"
DESKTOP = "farhelm-desktop"
TARGETS = {"mac": MAC, "arm": ARM, "linux": X86}
# Adding a binary crate must never opt it into distribution. The parity test compares
# these four choices with the shared installer and provisioning inventory.
ARCHIVES = {f"farhelm-{target}.tar.gz": ("farhelm", target) for target in TARGETS.values()}
ARCHIVES[f"{DESKTOP}-{MAC}.tar.gz"] = (DESKTOP, MAC)
ICON = Path("packaging/farhelm-desktop/Farhelm.icns")


def version():
    """The tagged source is authoritative even when the caller supplies a version."""
    return tomllib.loads(Path("Cargo.toml").read_text())["workspace"]["package"]["version"]


def require(ok, message):
    """Release checks must run even when Python assertions are disabled."""
    if not ok:
        raise ValueError(message)


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def names(job):
    """The two Mac archives travel together. Each Linux job has exactly one."""
    return sorted(name for name, (_, target) in ARCHIVES.items() if target == TARGETS[job])


def inventory(directory, expected):
    """Refuse extras as well as missing files, including leftovers after a retry."""
    require(not directory.is_symlink(), f"unexpected link: {directory}")
    actual = sorted(p.name for p in directory.iterdir())
    require(actual == sorted(expected), f"{directory}: got {actual}, expected {sorted(expected)}")
    for path in directory.iterdir():
        require(not path.is_symlink() and path.is_file() and path.stat().st_size, f"bad payload: {path}")
    return {name: digest(directory / name) for name in actual}


def package(archive, binary):
    """Use explicit members and modes so neither the builder's umask nor macOS metadata leaks in."""
    package_name, _ = ARCHIVES[archive.name]
    prefix = archive.name.removesuffix(".tar.gz")
    files = {package_name: binary, "LICENSE": Path("LICENSE")}
    if package_name == DESKTOP:
        files[ICON.name] = binary.with_name(ICON.name)
    with tarfile.open(archive, "x:gz") as tar:
        root = tarfile.TarInfo(prefix)
        root.type, root.mode = tarfile.DIRTYPE, 0o755
        tar.addfile(root)
        for name, path in files.items():
            info = tarfile.TarInfo(f"{prefix}/{name}")
            info.mode = 0o755 if name == package_name else 0o644
            info.size = path.stat().st_size
            require(info.size and not path.is_symlink(), f"invalid input {path}")
            with path.open("rb") as stream:
                tar.addfile(info, stream)


def check_cli(path, expected_version):
    """A valid executable can still lack the build mark that enables remote provisioning."""
    for args, expected in [
        (["--version"], f"farhelm {expected_version}\n"),
        (["internal", "build-info"], f"version={expected_version}\nrelease-build=yes\n"),
    ]:
        actual = subprocess.check_output([str(path), *args], timeout=60)
        require(actual == expected.encode(), f"{path} {args} returned {actual[:200]!r}")


def check_archive(archive, native):
    """Inspect both Linux architectures with readelf, but only execute on the matching CPU."""
    binary, target = ARCHIVES[archive.name]
    prefix = archive.name.removesuffix(".tar.gz")
    with tempfile.TemporaryDirectory() as work:
        path = Path(work) / binary
        command = [sys.executable, "scripts/check-release-archive.py", "--archive", archive,
                   "--prefix", prefix, "--binary", binary, "--extract-to", path]
        if binary == DESKTOP:
            command.extend(["--extra-file", ICON.name])
        if target == MAC:
            command.extend(["--expect-file", "Mach-O 64-bit", "--expect-file", "arm64", "--reject-file", "x86_64"])
        subprocess.run(command, check=True)
        if target != MAC:
            subprocess.run(["scripts/check-static-elf.sh", path, target], check=True)
        if binary == "farhelm" and target == native:
            check_cli(path, version())
    with tarfile.open(archive) as tar:
        for entry in tar:
            leaf = Path(entry.name).name
            mode = 0o755 if entry.isdir() or leaf == binary else 0o644
            require(entry.mode == mode, f"{entry.name}: unexpected mode {entry.mode:o}")
            if leaf in ("LICENSE", ICON.name):
                source = ICON if leaf == ICON.name else Path("LICENSE")
                require(tar.extractfile(entry).read() == source.read_bytes(), f"{entry.name}: wrong contents")


def validate(directory, hashes):
    """Run the same checks on the assembled and publicly downloaded release."""
    require(inventory(directory, ARCHIVES) == hashes, "release bytes differ from builder outputs")
    for name in sorted(ARCHIVES):
        check_archive(directory / name, X86)


def build(job, directory):
    """Keep the desktop native and scope the musl flags to the CLI on each Linux runner."""
    target = TARGETS[job]
    host = {"mac": ("Darwin", "arm64"), "linux": ("Linux", "x86_64"), "arm": ("Linux", "aarch64")}
    require((platform.system(), platform.machine()) == host[job], f"wrong runner for {job}")
    require(not any(key in os.environ for key in ("CARGO_ENCODED_RUSTFLAGS", "RUSTFLAGS")), "unexpected Rust flags")
    directory.mkdir()
    with tempfile.TemporaryDirectory() as work:
        env = dict(os.environ, FARHELM_RELEASE_BUILD="1", CARGO_TARGET_DIR=work)
        subprocess.run(["rustup", "target", "add", target], check=True)
        flags = "" if target == MAC else "-Ctarget-feature=+crt-static -Clink-self-contained=yes"
        subprocess.run(["cargo", "build", "--locked", "--profile", "dist", "--target", target, "-p", "farhelm"],
                       env=dict(env, RUSTFLAGS=flags), check=True)
        package(directory / f"farhelm-{target}.tar.gz", Path(work) / target / "dist/farhelm")
        if target == MAC:
            stage = Path("target/dist-desktop")
            require(not stage.exists(), "stale desktop staging directory")
            env.setdefault("CC", "clang")
            env.setdefault("CXX", "clang++")
            subprocess.run(["scripts/build-desktop-binary.sh"], env=env, check=True)
            package(directory / f"{DESKTOP}-{MAC}.tar.gz", stage / DESKTOP)
            for name in names(job):
                check_archive(directory / name, MAC)
    return inventory(directory, names(job))


def output(key, value):
    """Only compact, single-line values cross job boundaries."""
    require("\n" not in value and "\r" not in value, "multiline output")
    with open(os.environ["GITHUB_OUTPUT"], "a") as stream:
        print(f"{key}={value}", file=stream)


if __name__ == "__main__":
    job, = sys.argv[1:]
    output("hashes", json.dumps(build(job, Path("payload")), sort_keys=True))
