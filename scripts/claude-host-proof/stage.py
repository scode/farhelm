"""Stage the Linux x64 proof in a fresh directory without executing package code.

The caller owns the disposable directory, including cleanup on failure. Only
mount it read-only after success. Run both binaries inside isolation only.
"""

import argparse
import base64
import hashlib
import http.client
import json
from pathlib import Path
import shutil
import sys
import tarfile
import tempfile


# npm dist.integrity (SHA-512), checked against the registry signatures when
# pinned. These identify the published bytes. They don't attest to the build.
SDK = "@anthropic-ai/claude-agent-sdk"
NATIVE = SDK + "-linux-x64"
DENO = "@deno/linux-x64-glibc"
SDK_VERSION = "0.3.354"
CLI_VERSION = "2.1.354"
DENO_VERSION = "2.9.10"
NODE = "node-linux-x64"
NODE_VERSION = "22.16.0"
PINS = {
    NODE: "CPa9zqHR5L3Ia3qqhIchDcm1JPX79JBvwYEyE8unAcXV0CAuYFRTu42To/PDahjgd5z7etByh6FAkyD4Hvd10w==",
    SDK: "9lk05vJUrtQyb0O/iGxMuKXc6gOdb0oeqO1VJ5KlahWN9gez7NziMxHI4ktzptQLwPZ2GknYTCNRd4CC4BWeKg==",
    NATIVE: "Dv0LNd5ZGu7gWVYJfYfEvtZjcem+LZMc729cNMt3HazWuWOXDqkyTQ/j87IGvnTmf1CCe8P6T8AN1CRTREClcA==",
    DENO: "Tb1+MxuGrPT3T7E+tiG0C9W/hbgakzvbkJHI9xPEWlmafODo8S+3FSHxpAQcrXG67/MCpTpB2TR6Lye1xT9S/w==",
}


def stage_package(name: str, version: str, entry: Path) -> tuple[str, dict, dict]:
    """Return the staged file's SHA-256, package metadata and any CLI manifest.

    Use direct HTTPS so neither npm configuration nor a redirect can pick
    another registry. Never use an archive path as a destination.
    """
    archive = f"{name.split('/')[-1]}-{version}.tgz"
    with tempfile.TemporaryFile(dir=entry.parent) as data:
        registry = http.client.HTTPSConnection("registry.npmjs.org", timeout=60)
        try:
            registry.request("GET", f"/{name}/-/{archive}")
            with registry.getresponse() as response:
                if response.status != 200:
                    raise RuntimeError(f"{archive}: HTTP {response.status}")
                shutil.copyfileobj(response, data)
        finally:
            registry.close()
        data.seek(0)
        if hashlib.file_digest(data, "sha512").digest() != base64.b64decode(PINS[name]):
            raise ValueError(f"{archive}: SHA-512 mismatch")
        data.seek(0)

        # The native packages put the large binary first. Read in archive
        # order to avoid decompressing it again to get at package.json.
        documents = {}
        with tarfile.open(fileobj=data, mode="r:gz") as package:
            payload = "package/bin/node" if name == NODE else "package/" + entry.name
            for member in package:
                if member.name not in (payload, "package/package.json", "package/manifest.json"):
                    continue
                if not member.isfile():
                    raise ValueError(f"{archive}: expected a regular file for {member.name}")
                with package.extractfile(member) as source:
                    if member.name == payload:
                        with entry.open("xb") as output:
                            shutil.copyfileobj(source, output)
                    else:
                        documents[member.name] = json.load(source)

    metadata = documents["package/package.json"]
    # Only the Node package.json includes a leading v. The archive
    # name uses the bare version. Check each spelling exactly.
    declared_version = f"v{version}" if name == NODE else version
    if (metadata["name"], metadata["version"]) != (name, declared_version):
        raise ValueError(f"{archive}: unexpected package identity")
    with entry.open("rb") as staged:
        digest = hashlib.file_digest(staged, "sha256").hexdigest()
    print(f"{name}@{version} {entry.name} sha256={digest}", file=sys.stderr)
    return digest, metadata, documents.get("package/manifest.json", {})


def stage(dest: Path, driver: bool = False) -> None:
    """Check the actual executable against the independently pinned SDK manifest."""
    dest.mkdir()
    (dest / "sdk").mkdir()
    # The root entry bundles its peers (see the SDK README on /core).
    # Import it by absolute path. No node_modules or package manager needed.
    _, sdk, manifest = stage_package(SDK, SDK_VERSION, dest / "sdk" / "sdk.mjs")
    if driver:
        # The production adapter resolves the package's public entry
        # point under the global root supplied by the supervisor.
        (dest / "sdk" / "package.json").write_text(json.dumps(sdk))
        stage_package(NODE, NODE_VERSION, dest / "node")
        (dest / "node").chmod(0o555)
    if sdk["optionalDependencies"][NATIVE] != SDK_VERSION or sdk["claudeCodeVersion"] != CLI_VERSION:
        raise ValueError("unexpected SDK and CLI pairing")
    digest, _, _ = stage_package(NATIVE, SDK_VERSION, dest / "claude")
    if manifest["version"] != CLI_VERSION or manifest["platforms"]["linux-x64"]["checksum"] != digest:
        raise ValueError(f"executable does not match Claude Code {CLI_VERSION}")
    # Deno's bare builtin lookup still rejects readline with npm disabled.
    # Resolve the SDK's node imports explicitly without editing its bytes.
    modules = (
        "async_hooks buffer child_process crypto events fs fs/promises module net os path "
        "readline stream stream/promises string_decoder url util"
    ).split()
    (dest / "sdk" / "imports.json").write_text(json.dumps({"imports": {m: "node:" + m for m in modules}}))
    stage_package(DENO, DENO_VERSION, dest / "deno")
    for binary in ("claude", "deno"):
        (dest / binary).chmod(0o555)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("dest", type=Path)
    parser.add_argument("--driver", action="store_true")
    args = parser.parse_args()
    stage(args.dest, args.driver)
