"""Small failure fixtures for the read-only workflow. No GitHub token or live artifact needed."""

import itertools
import json
import tempfile
import zipfile
from unittest.mock import patch
from pathlib import Path
import runpy
import unittest

import candidate as c


class CandidateTests(unittest.TestCase):
    def test_verdict(self):
        """Neither a skipped prerequisite nor its disappearance can qualify a candidate."""
        good = {name: {"result": "success"} for name in c.JOBS}
        c.check_results(good, c.JOBS)
        for name in c.JOBS:
            for result in ("failure", "cancelled", "skipped", ""):
                with self.assertRaisesRegex(ValueError, name):
                    c.check_results({**good, name: {"result": result}}, c.JOBS)
            with self.assertRaisesRegex(ValueError, "prerequisites"):
                c.check_results({k: v for k, v in good.items() if k != name}, c.JOBS)

    def test_tags(self):
        """Only the three version forms named by the release procedure reach packaging."""
        for v in ("1.2.3", "1.2.3-rc.4", "1.2.3-dev.12"):
            c.check_tag("v" + v, v)
            with self.assertRaises(ValueError):
                c.check_tag(v, v)
        for v in ("0.0.0-unreleased", "1.2.3-pre", "1.2.3-rc.01", "1.2.3\n"):
            with self.assertRaises(ValueError):
                c.check_tag("v" + v, v)

    def test_announcement(self):
        """The finalizer must find the tagged notes above the unchanged package boundary."""
        text = "## v1.2.3 - 2026-11-12\n\nExample.\n"
        stable = c.announcement("1.2.3", text)
        self.assertEqual(stable["title"], "v1.2.3 - 2026-11-12")
        self.assertTrue(stable["body"].startswith("## Release Notes\n\nExample.\n\n# farhelm-desktop "))
        self.assertEqual(stable["body"].count("/releases/download/v1.2.3/"), 4)
        self.assertNotIn(".sha256", stable["body"])
        rc = c.announcement("1.2.3-rc.1", text)
        self.assertIn("Example.", rc["body"])
        self.assertTrue(rc["prerelease"])
        self.assertNotIn("Example.", c.announcement("1.3.0-dev.1", text)["body"])
        with self.assertRaisesRegex(ValueError, "newest"):
            c.announcement("1.2.3", "## v1.3.0 - 2026-11-13\n\n" + text)

    def test_ids(self):
        """Reject empty and partial artifact lists before the first download."""
        for value in ("", "0", "1,2", "-1", "1\n", None):
            with self.assertRaises(ValueError):
                c.artifact_id(value)
        with self.assertRaisesRegex(ValueError, "duplicate"):
            c.collect(c.TARGETS, {j: {"outputs": {"artifact": "7"}} for j in c.TARGETS})

    def test_skip_in_middle(self):
        """A skip between large passing outputs is absent from bounded head and tail storage."""
        check = runpy.run_path("releasing/check-coverage.py")["check"]
        chunk = "ok " + "x" * 1024
        check(["SKIPPED unrelated platform"])
        with self.assertRaises(ValueError):
            check(["SKIPPED the_protocol_survives_a_login_zsh: no zsh on PATH"])
        with self.assertRaisesRegex(ValueError, "required Linux"):
            check(itertools.chain(itertools.repeat(chunk, 9000), ["SKIPPED real Podman environment coverage"],
                                  itertools.repeat(chunk, 9000)))

    def test_download(self):
        """Reject stale inputs and allow only one retry of a truncated ZIP."""
        env = {"GITHUB_RUN_ID": "7", "GITHUB_SHA": "sha", "GITHUB_REPOSITORY": "example/repo"}
        meta = {"expired": False, "workflow_run": {"id": 7, "head_sha": "sha"}}

        def write_zip(command, *, stdout, **kwargs):
            with zipfile.ZipFile(stdout, "w") as archive:
                archive.writestr("payload", b"correct")

        with tempfile.TemporaryDirectory() as work, patch("time.sleep"), patch("subprocess.run") as run, \
                patch("subprocess.check_output") as lookup:
            directory = Path(work)
            for invalid in (dict(meta, expired=True), dict(meta, workflow_run={"id": 9, "head_sha": "sha"}),
                            dict(meta, workflow_run={"id": 7, "head_sha": "other"})):
                lookup.return_value = json.dumps(invalid)
                with self.assertRaisesRegex(ValueError, "expired"):
                    c.fetch("1", ["payload"], directory, env)
            run.assert_not_called()
            lookup.return_value = json.dumps(meta)
            with self.assertRaises(zipfile.BadZipFile):
                c.fetch("1", ["payload"], directory, env)
            self.assertEqual(run.call_count, 2)
            run.reset_mock(side_effect=True)
            # First attempt leaves a zero-byte download.
            def retry(*args, **kwargs):
                if run.call_count == 2:
                    write_zip(*args, **kwargs)
            run.side_effect = retry
            c.fetch("1", ["payload"], directory, env)
            self.assertEqual((directory / "payload").read_bytes(), b"correct")

    def test_arm_binding(self):
        """A valid ARM binary checked in a different attempt cannot approve different bytes."""
        needs = {name: {"result": "success", "outputs": {}} for name in c.JOBS}
        needs["assemble"]["outputs"] = {"artifact": "1", "digest": "abc"}
        hashes = {name: "correct" for name in c.ARCHIVES}
        for job in c.TARGETS:
            needs[job]["outputs"]["hashes"] = json.dumps({name: hashes[name] for name in c.names(job)})
        needs["verify_arm"]["outputs"]["digest"] = "other"
        with patch.object(c, "candidate", return_value={"hashes": hashes}):
            with self.assertRaisesRegex(ValueError, "ARM mismatch"):
                c.verdict(needs)

    def test_graph(self):
        """The verdict must see every dependency directly, and the rehearsal cannot publish."""
        workflow = Path(".github/workflows/release-candidate.yml").read_text()
        dependencies = workflow.split("  verdict:\n    needs: [")[1].split("]")[0]
        self.assertEqual(set(dependencies.split(", ")), c.JOBS)
        self.assertIn("if: always()", workflow.split("  verdict:")[1])
        self.assertIn("    needs: [mac, linux, arm]\n", workflow)
        for text in (workflow, Path(".github/workflows/rehearse.yml").read_text()):
            self.assertNotIn("contents: write", text)
            self.assertNotIn("secrets: inherit", text)


if __name__ == "__main__":
    unittest.main()
