"""Small failure fixtures for the read-only workflow. No GitHub token or live artifact needed."""

import itertools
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
        with self.assertRaisesRegex(ValueError, "required Linux"):
            check(itertools.chain(itertools.repeat(chunk, 9000), ["SKIPPED real Podman environment coverage"],
                                  itertools.repeat(chunk, 9000)))

    def test_graph(self):
        """The verdict must see every dependency directly, and the rehearsal cannot publish."""
        workflow = Path(".github/workflows/release-candidate.yml").read_text()
        dependencies = workflow.split("  verdict:\n    needs: [")[1].split("]")[0]
        self.assertEqual(set(dependencies.split(", ")), c.JOBS)
        self.assertIn("    needs: [mac, linux, arm]\n", workflow)
        for text in (workflow, Path(".github/workflows/rehearse.yml").read_text()):
            self.assertNotIn("contents: write", text)
            self.assertNotIn("secrets: inherit", text)


if __name__ == "__main__":
    unittest.main()
