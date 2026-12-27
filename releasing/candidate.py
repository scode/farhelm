"""Produce an immutable release candidate. Nothing here can create a GitHub Release.

Run 'python3 releasing/candidate.py preflight vX.Y.Z' before tagging. A rehearsal takes
its version from the checkout, including the sentinel on main. Only a real tag may publish.
"""

import json
import os
from pathlib import Path
import re
import runpy
import shutil
import subprocess
import sys
import tempfile
import time
import zipfile

from payloads import (ARCHIVES, ARM, DESKTOP, TARGETS, check_archive, digest, inventory,
                      names, output, require, validate, version)

ROOT = Path("candidate")
INDEX = "inventory.json"
JOBS = {"preflight", "mac_cli", "mac_desktop", "linux_tests", "mac", "linux", "arm", "verify_arm", "assemble"}
NUMBER = r"(?:0|[1-9][0-9]*)"
VERSION = rf"{NUMBER}\.{NUMBER}\.{NUMBER}(?:-(?:rc|dev)\.{NUMBER})?"


def announcement(v, changelog):
    """Keep the stable finalizer's notes boundary and the same-version prerelease fallback."""
    parser = runpy.run_path("releasing/check-changelog.py")["parse_changelog"]
    _, releases = parser(changelog)
    base = v.split("-")[0]
    prerelease = base != v
    section = next((r for r in releases if r.version == base), None)
    require(prerelease or (section and releases[0] is section), "stable tag must match the newest section")
    title = f"v{v}"
    body = []
    if section:
        title = section.heading_text.replace(f"v{base}", title, 1)
        body += ["## Release Notes", "", section.body_text(), ""]
    for package in (DESKTOP, "farhelm"):
        body += [f"# {package} {v}", "", f"## Download {package} {v}", "",
                 "| File | Platform |", "| --- | --- |"]
        for name, (binary, target) in sorted(ARCHIVES.items()):
            if binary == package:
                url = f"https://github.com/scode/farhelm/releases/download/v{v}/{name}"
                label = {"mac": "Apple Silicon macOS", "linux": "x64 MUSL Linux", "arm": "ARM64 MUSL Linux"}
                platform = next(label[job] for job, triple in TARGETS.items() if triple == target)
                body.append(f"| [{name}]({url}) | {platform} |")
        body.append("")
    return {"title": title, "prerelease": prerelease, "body": "\n".join(body)}


def check_tag(tag, v):
    """The same spelling is used in the URL, compiled version and signed trusted comment."""
    require(re.fullmatch(VERSION, v) and tag == f"v{v}", f"invalid release tag {tag!r} for {v}")


def preflight(tag):
    """Fail cheaply on stale locks, missing package targets and malformed changelogs."""
    v = version()
    if tag is not None:
        check_tag(tag, v)
    elif v != "0.0.0-unreleased":
        check_tag(f"v{v}", v)
    subprocess.run([sys.executable, "releasing/check-changelog.py", "format"], check=True)
    metadata = json.loads(subprocess.check_output(["cargo", "metadata", "--locked", "--format-version=1"]))
    for pkg in metadata["packages"]:
        if pkg["id"] in metadata["workspace_members"]:
            require(pkg["version"] == v, f"workspace version mismatch: {pkg['name']}")
    binaries = {(pkg["name"], target["name"]) for pkg in metadata["packages"]
                if pkg["id"] in metadata["workspace_members"] and pkg["version"] == v
                for target in pkg["targets"] if "bin" in target["kind"]}
    for binary, _ in ARCHIVES.values():
        require((binary, binary) in binaries, f"missing {binary} at version {v}")
    print(json.dumps(announcement(v, Path("CHANGELOG.md").read_text()), indent=2))
    print(*sorted(ARCHIVES), sep="\n")


def artifact_id(value):
    """An absent output must never turn into an unfiltered artifact download."""
    require(isinstance(value, str) and re.fullmatch("[1-9][0-9]*", value), "invalid artifact ID")
    return value


def api(path, env=os.environ):
    return ["gh", "api", f"repos/{env['GITHUB_REPOSITORY']}/{path}"]


def fetch(value, expected, directory, env=os.environ):
    """Require the producing run and exact flat file set. Never extract arbitrary paths.

    GitHub has returned incomplete listings just after upload. Retry a direct lookup
    once, in fresh staging, without broadening the selection to a name or another run.
    """
    endpoint = f"actions/artifacts/{artifact_id(value)}"
    for attempt in range(2):
        try:
            meta = json.loads(subprocess.check_output(api(endpoint, env), timeout=60))
            require(str(meta["workflow_run"]["id"]) == env["GITHUB_RUN_ID"]
                    and meta["workflow_run"]["head_sha"] == env["GITHUB_SHA"]
                    and not meta["expired"], "wrong or expired artifact")
            with tempfile.TemporaryDirectory() as work:
                path = Path(work) / "download.zip"
                with path.open("wb") as stream:
                    subprocess.run(api(endpoint + "/zip", env), stdout=stream, check=True, timeout=180)
                with zipfile.ZipFile(path) as archive:
                    require(sorted(archive.namelist()) == sorted(expected), f"incomplete artifact {value}")
                    for name in expected:
                        with archive.open(name) as source, (directory / name).open("xb") as dest:
                            shutil.copyfileobj(source, dest)
            return
        except (subprocess.SubprocessError, zipfile.BadZipFile, ValueError):
            if attempt:
                raise
            for name in expected:
                (directory / name).unlink(missing_ok=True)
            time.sleep(5)


def collect(jobs, needs):
    """Bind each job to its own archive names and digests before running any binary."""
    ids = [artifact_id(needs[j]["outputs"]["artifact"]) for j in jobs]
    require(len(set(ids)) == len(ids), "duplicate artifact ID")
    hashes = {}
    for job, value in zip(jobs, ids):
        with tempfile.TemporaryDirectory() as work:
            directory = Path(work)
            fetch(value, names(job), directory)
            actual = inventory(directory, names(job))
            require(actual == json.loads(needs[job]["outputs"]["hashes"]), f"{job} artifact changed")
            for name in actual:
                shutil.move(directory / name, ROOT / name)
            hashes.update(actual)
    return hashes


def manifest(hashes):
    """The publisher can recompute every field from its own checkout without executing a payload."""
    return dict(commit=os.environ["GITHUB_SHA"], version=version(), hashes=hashes,
                **announcement(version(), Path("CHANGELOG.md").read_text()))


def candidate(value, expected):
    """Recheck the complete handoff independently in the verdict, publisher and public validator."""
    ROOT.mkdir()
    fetch(value, [*ARCHIVES, INDEX], ROOT)
    require(digest(ROOT / INDEX) == expected, "candidate inventory changed")
    files = inventory(ROOT, [*ARCHIVES, INDEX])
    del files[INDEX]
    data = json.loads((ROOT / INDEX).read_text())
    require(data == manifest(files), "candidate disagrees with event, announcement or files")
    return data


def check_results(needs, jobs):
    """A skipped prerequisite is not a passing gate, even if the enclosing workflow is green."""
    require(needs.keys() == jobs, f"unexpected prerequisites {list(needs)}")
    for job, status in needs.items():
        require(status["result"] == "success", f"{job}: {status['result']}")


def verdict(needs):
    check_results(needs, JOBS)
    outputs = needs["assemble"]["outputs"]
    data = candidate(outputs["artifact"], outputs["digest"])
    for job in TARGETS:
        expected = {name: data["hashes"][name] for name in names(job)}
        require(json.loads(needs[job]["outputs"]["hashes"]) == expected, f"{job} changed")
    require(needs["verify_arm"]["outputs"]["digest"] == data["hashes"][names("arm")[0]], "ARM mismatch")
    for key in ("artifact", "digest"):
        output(key, outputs[key])
    output("commit", data["commit"])
    output("version", data["version"])
    output("approved", "yes")


def main(command, *args):
    if command == "preflight":
        preflight(*args)
    elif command == "check":
        release = os.environ["GITHUB_REF_TYPE"] == "tag"
        if release:
            require(os.environ["GITHUB_EVENT_NAME"] == "push" and os.environ["CREATED"] == "true"
                    and os.environ["DELETED"] == "false", "expected a new tag")
        preflight(os.environ["GITHUB_REF_NAME"] if release else None)
    elif command == "verdict":
        verdict(json.loads(os.environ["NEEDS"]))
    elif command in ("assemble", "verify-arm"):
        ROOT.mkdir()
        needs = json.loads(os.environ["NEEDS"])
        if command == "verify-arm":
            hashes = collect(["arm"], needs)
            name = names("arm")[0]
            check_archive(ROOT / name, ARM)
            output("digest", hashes[name])
        else:
            hashes = collect(TARGETS, needs)
            validate(ROOT, hashes)
            path = ROOT / INDEX
            path.write_text(json.dumps(manifest(hashes), sort_keys=True, indent=2))
            output("digest", digest(path))
    else:
        raise SystemExit("expected preflight TAG, check, assemble, verify-arm or verdict")


if __name__ == "__main__":
    main(*sys.argv[1:])
