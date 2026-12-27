"""Publish only a verified candidate and independently verify the public bytes.

No signing happens here. The writer only compares data. The read-only job runs the
downloaded executable after comparing its digest with the candidate.
"""

import json
import os
from pathlib import Path
import subprocess
import sys
import time

from candidate import ROOT, api, candidate, check_tag
from payloads import ARCHIVES
from payloads import digest, output, require, validate, version


def request(path):
    return json.loads(subprocess.check_output(api(path), timeout=60))


def check_ref(tag, sha):
    """Peel annotated tags before comparing the live ref to the triggering commit."""
    ref = request(f"git/ref/tags/{tag}")["object"]
    while ref["type"] == "tag":
        ref = request("git/tags/" + ref["sha"])["object"]
    require(ref["type"] == "commit" and ref["sha"] == sha, "tag no longer names this commit")


def publish(tag, data):
    """Only the writer can see drafts. Fail closed on a failed or incomplete listing."""
    pages = json.loads(subprocess.check_output(api("releases?per_page=100") + ["--paginate", "--slurp"], timeout=180))
    require(pages and all(item["tag_name"] != tag for page in pages for item in page),
            f"{tag} already has a release or draft")
    check_ref(tag, data["commit"])
    notes = Path("release-notes.md")
    notes.write_text(data["body"])
    command = ["gh", "release", "create", tag, "--verify-tag", "--target", data["commit"],
               "--title", data["title"], "--notes-file", notes]
    if data["prerelease"]:
        command.append("--prerelease")
    subprocess.run([*command, *[ROOT / name for name in sorted(ARCHIVES)]], check=True)


def download_table(body):
    """Stable notes may have been finalized since the first read-back."""
    start = body.find("\n# ") if body.startswith("## Release Notes\n") else 0
    require(start >= 0, "missing download tables")
    return body[start:].strip()


def check_listing(release, tag, data):
    """Reject unexpected assets even if they are empty or still uploading."""
    release_id = release.get("id")
    require(type(release_id) is int and release_id > 0, "invalid GitHub release ID")
    require(release["tag_name"] == tag and not release["draft"] and release["name"] == data["title"]
            and release["prerelease"] == data["prerelease"], "wrong release metadata")
    assets = release["assets"]
    require(sorted(item["name"] for item in assets) == sorted(ARCHIVES), "wrong GitHub release inventory")
    require(all(a["state"] == "uploaded" and a["size"] > 0 for a in assets), "incomplete assets")
    body = release["body"].replace("\r\n", "\n").strip()
    expected = data["body"].strip()
    if body != expected:
        heading = "## Release Notes\n"
        require(not data["prerelease"] and body.startswith(heading) and expected.startswith(heading)
                and download_table(body) == download_table(expected), "wrong release body or downloads")
        print("::warning::Release notes differ from tag. Verify approved text before signing.")
    return assets


def verify(tag, data, members, directory=Path("published")):
    """Allow listing lag, then fetch by the exact asset IDs from a single complete snapshot."""
    require(members == sorted(ARCHIVES), "checksum inventory drift")
    check_ref(tag, data["commit"])
    for delay in (0, 2, 4, 8, 16):
        time.sleep(delay)
        try:
            listing = request(f"releases/tags/{tag}")
            assets = check_listing(listing, tag, data)
            break
        except (subprocess.SubprocessError, ValueError):
            if delay == 16:
                raise
    directory.mkdir()
    for item in assets:
        with (directory / item["name"]).open("xb") as stream:
            subprocess.run(api(f"releases/assets/{int(item['id'])}") + ["-H", "Accept: application/octet-stream"],
                           stdout=stream, check=True, timeout=180)
    # Capture the event checkout's installer before running a downloaded CLI.
    installer = digest(Path("scripts/install.sh"))
    validate(directory, data["hashes"])
    # validate checked the exact public bytes against these hashes. The fifth
    # input comes from the event checkout, independent of subsequent tag moves.
    # Keep the log and unsigned comparison file identical down to the final LF.
    hashes = {**data["hashes"], "install.sh": installer}
    sums = "".join(f"{hashes[name]}  {name}\n" for name in sorted(hashes))
    with (directory / "SHA256SUMS").open("xb") as stream:
        stream.write(sums.encode("ascii"))
    print(sums, end="")
    # A recreated release can have the same tag, commit and bytes. Use the
    # snapshot that supplied the downloaded asset IDs, never a fresh lookup.
    output("release_id", str(listing["id"]))


def main(mode):
    """Missing workflow outputs must fail before a writer can touch a release."""
    tag = os.environ["GITHUB_REF_NAME"]
    check_tag(tag, version())
    require(os.environ["GITHUB_REF_TYPE"] == "tag" and os.environ["GITHUB_EVENT_NAME"] == "push",
            "expected a tag push")
    data = candidate(os.environ["ARTIFACT"], os.environ["DIGEST"])
    if mode == "publish":
        publish(tag, data)
    else:
        require(mode == "verify", "unknown release operation")
        verify(tag, data, os.environ["SUMS_MEMBERS"].split())
    output("complete", "yes")


if __name__ == "__main__":
    main(*sys.argv[1:])
