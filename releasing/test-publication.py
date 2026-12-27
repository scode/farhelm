"""Offline fixtures for the parts of a tag push that a rehearsal cannot exercise."""

from pathlib import Path
import json
import unittest
from unittest.mock import patch

import github_release as release
from candidate import announcement


class PublicationTests(unittest.TestCase):
    def setUp(self):
        """A complete stable release with tagged notes and no dist metadata."""
        self.data = dict(announcement("1.2.3", "## v1.2.3 - 2026-11-21\n\nOriginal."), commit="abc")
        self.tag = "v1.2.3"
        self.listing = dict(tag_name=self.tag, draft=False, name=self.data["title"],
                            body=self.data["body"], prerelease=False,
                            assets=[dict(name=name, size=10, state="uploaded") for name in release.ARCHIVES])

    def check(self, **changes):
        return release.check_listing({**self.listing, **changes}, self.tag, self.data)

    def test_inventory(self):
        """One missing asset, unsigned extra, stalled upload or duplicate invalidates the snapshot."""
        assets = self.check()
        self.assertEqual(len(assets), 4)
        for invalid in (assets[:-1], assets + assets[:1], assets + [dict(name="SHA256SUMS")],
                        [dict(assets[0], size=0), *assets[1:]], [dict(assets[0], state="new"), *assets[1:]]):
            with self.assertRaises(ValueError):
                self.check(assets=invalid)

    def test_metadata(self):
        """A finalized draft can pass a retry, but the title, release kind and links must still agree."""
        with patch("builtins.print") as warning:
            self.check(body=self.data["body"].replace("Original.", "Approved."))
            warning.assert_called_once()
        for invalid in (dict(draft=True), dict(prerelease=True), dict(name="other"), dict(tag_name="v1.2.4"),
                        dict(body=self.data["body"].replace("/download/", "/else/"))):
            with self.assertRaises(ValueError):
                self.check(**invalid)

    def test_moved_tag(self):
        """Verify the commit even for an annotated tag. A matching tag name alone is insufficient."""
        with patch.object(release, "request", side_effect=[
            {"object": {"type": "tag", "sha": "annotated"}},
            {"object": {"type": "commit", "sha": "other"}},
        ]):
            with self.assertRaisesRegex(ValueError, "no longer"):
                release.check_ref(self.tag, "abc")

    def test_writer(self):
        """An existing draft blocks creation. Only the four payloads can reach a new release."""
        with patch.object(release, "api", return_value=["gh"]), patch.object(release, "check_ref") as ref, \
                patch("subprocess.check_output") as listing, patch("subprocess.run") as run, \
                patch.object(Path, "write_text"):
            for draft in (True, False):
                listing.return_value = json.dumps([[], [{"tag_name": self.tag, "draft": draft}]])
                with self.assertRaisesRegex(ValueError, "already"):
                    release.publish(self.tag, self.data)
            run.assert_not_called()
            listing.return_value = "[[]]"
            release.publish(self.tag, self.data)
            ref.assert_called_once_with(self.tag, "abc")
            args = run.call_args.args[0]
            self.assertEqual(args[-4:], [Path("candidate") / n for n in sorted(release.ARCHIVES)])
            self.assertIn("--verify-tag", args)
            self.assertNotIn("--prerelease", args)
            release.publish("v1.2.3-dev.1", dict(self.data, prerelease=True))
            self.assertIn("--prerelease", run.call_args.args[0])

    def test_writer_boundary(self):
        """A writer must directly require a positive verdict, even if a workflow call was skipped."""
        text = Path(".github/workflows/release.yml").read_text()
        self.assertEqual(text.count("contents: write"), 1)
        publish = text.split("  publish:\n")[1].split("  validate:\n")[0]
        for fragment in ("needs: candidate", "contents: write", "needs.candidate.outputs.approved == 'yes'",
                         "needs.candidate.result == 'success'", "needs.candidate.outputs.commit == github.sha"):
            self.assertIn(fragment, publish)
        self.assertIn("needs: [candidate, publish, validate]", text)
        self.assertNotIn("continue-on-error", text)


if __name__ == "__main__":
    unittest.main()
