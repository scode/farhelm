"""Offline fixtures for the parts of a tag push that a rehearsal cannot exercise."""

from pathlib import Path
import hashlib
import json
import subprocess
import tempfile
import textwrap
import payloads
import unittest
from unittest.mock import patch

import github_release as release
from candidate import announcement


class PublicationTests(unittest.TestCase):
    def setUp(self):
        """A complete stable release with tagged notes and no dist metadata."""
        self.data = dict(announcement("1.2.3", "## v1.2.3 - 2026-11-21\n\nOriginal."), commit="abc")
        self.tag = "v1.2.3"
        self.listing = dict(id=853, tag_name=self.tag, draft=False, name=self.data["title"],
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

    def test_release_identity(self):
        """A valid asset list alone cannot identify a release after recreation."""
        missing = self.listing.copy()
        del missing["id"]
        with self.assertRaisesRegex(ValueError, "release ID"):
            release.check_listing(missing, self.tag, self.data)
        for value in (None, True, 0, -1, "853", 1.5):
            with self.assertRaisesRegex(ValueError, "release ID"):
                self.check(id=value)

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
            self.assertEqual(args[args.index("--target") + 1], self.data["commit"])
            self.assertNotIn("--prerelease", args)
            release.publish("v1.2.3-dev.1", dict(self.data, prerelease=True))
            self.assertIn("--prerelease", run.call_args.args[0])

    def test_writer_aborts(self):
        """A listing failure or a moved tag must be detected before the first write."""
        with patch.object(release, "api", return_value=["gh"]), patch.object(release, "check_ref") as ref, \
                patch("subprocess.check_output") as listing, patch("subprocess.run") as run, \
                patch.object(Path, "write_text"):
            listing.side_effect = ["[]", subprocess.CalledProcessError(1, "gh"), "[[]]"]
            ref.side_effect = ValueError("moved")
            for error in (ValueError, subprocess.CalledProcessError, ValueError):
                with self.assertRaises(error):
                    release.publish(self.tag, self.data)
            ref.assert_called_once_with(self.tag, "abc")
            run.assert_not_called()

    def test_readback(self):
        """Retry a partial listing, download by ID and reject changed bytes before executing anything."""
        names = sorted(release.ARCHIVES)
        assets = [dict(asset, id=i) for i, asset in enumerate(self.listing["assets"], 101)]
        self.data["hashes"] = {a["name"]: hashlib.sha256(str(a["id"]).encode()).hexdigest() for a in assets}

        def download(command, *, stdout, **kwargs):
            """Make wrong IDs observable in the real digest comparison."""
            self.assertTrue(command[0].startswith("releases/assets/"))
            stdout.write(command[0].split("/")[-1].encode())

        complete = dict(self.listing, assets=assets)
        with tempfile.TemporaryDirectory() as root, patch.object(release, "api", side_effect=lambda p: [p]), \
                patch.object(release, "check_ref"), patch("time.sleep") as wait, patch("builtins.print") as log, \
                patch("subprocess.run", side_effect=download), patch.object(payloads, "check_archive") as check, \
                patch.object(release, "output") as output, \
                patch.object(release, "request", side_effect=[dict(complete, id=852, assets=[]), complete, complete]) as request:
            with self.assertRaisesRegex(ValueError, "inventory drift"):
                release.verify(self.tag, self.data, names[:-1], Path(root) / "missing")
            request.assert_not_called()
            release.verify(self.tag, self.data, names, Path(root) / "good")
            # Only the accepted snapshot owns the assets, even across a retry.
            output.assert_called_once_with("release_id", "853")
            self.assertEqual(request.call_count, 2)
            output.reset_mock()
            self.assertEqual(wait.call_count, 2)
            self.assertEqual(check.call_count, 4)
            # Pin the bytes an independent signer will compare, including the
            # installer basename, separators, order and trailing newline.
            installer = hashlib.sha256(Path("scripts/install.sh").read_bytes()).hexdigest()
            expected = "".join(f"{self.data['hashes'][name]}  {name}\n" for name in names)
            expected += f"{installer}  install.sh\n"
            self.assertEqual((Path(root) / "good/SHA256SUMS").read_bytes(), expected.encode())
            log.assert_called_once_with(expected, end="")
            check.reset_mock()
            log.reset_mock()
            self.data["hashes"][names[0]] = "0" * 64
            with self.assertRaisesRegex(ValueError, "bytes differ"):
                release.verify(self.tag, self.data, names, Path(root) / "corrupt")
            check.assert_not_called()
            log.assert_not_called()
            output.assert_not_called()
            self.assertFalse((Path(root) / "corrupt/SHA256SUMS").exists())

    def test_validation_handoff(self):
        """Only a successful upload of the single comparison file can complete the signing handoff."""
        validator = Path(".github/workflows/sign-sums.yml").read_text()
        upload = validator.split("run: python3 releasing/github_release.py verify\n")[1]
        self.assertIn("uses: actions/upload-artifact@", upload)
        self.assertIn("name: validated-checksums-${{ github.run_id }}-${{ github.run_attempt }}\n", upload)
        self.assertIn("path: published/SHA256SUMS\n", upload)
        self.assertIn("if-no-files-found: error", upload)
        self.assertNotIn("continue-on-error", validator)
        self.assertNotIn("contents: write", validator)
        self.assertIn("checksums: ${{ steps.upload.outputs.artifact-id }}", validator)
        self.assertIn("value: ${{ jobs.validate.outputs.checksums }}", validator)
        self.assertIn("release_id: ${{ steps.verify.outputs.release_id }}", validator)
        self.assertIn("value: ${{ jobs.validate.outputs.release_id }}", validator)
        ready = Path(".github/workflows/release.yml").read_text().split("  ready:\n")[1]
        self.assertIn("needs.validate.result == 'success'", ready)
        self.assertIn("needs.validate.outputs.complete == 'yes'", ready)
        self.assertIn("CHECKSUMS: ${{ needs.validate.outputs.checksums }}", ready)
        self.assertIn("RELEASE_ID: ${{ needs.validate.outputs.release_id }}", ready)

    def test_ready_script(self):
        """A retry must link the exact validator output in both the CLI log and the web summary."""
        ready = Path(".github/workflows/release.yml").read_text().split("  ready:\n")[1]
        script = textwrap.dedent(ready.split("        run: |\n")[1])
        run = "https://example.org/project/repo/actions/runs/41"
        expected = (f"Verified v1.2.3 at abc · release_id=853 · [Attempt 3]({run}/attempts/3) · "
                    f"[Unsigned SHA256SUMS (artifact 72)]({run}/artifacts/72)\n")
        cases = [("false", "72", "853", False), ("true", "72", "853", True)]
        for invalid in ("", "0", "7x"):
            cases.extend([("true", invalid, "853", False), ("true", "72", invalid, False)])
        for approved, artifact, release_id, success in cases:
            with self.subTest(approved=approved, artifact=artifact, release_id=release_id), tempfile.TemporaryDirectory() as root:
                summary = Path(root) / "summary"
                env = dict(READY=approved, CHECKSUMS=artifact, RELEASE_ID=release_id, GITHUB_STEP_SUMMARY=str(summary),
                           GITHUB_SERVER_URL="https://example.org", GITHUB_REPOSITORY="project/repo",
                           GITHUB_RUN_ID="41", GITHUB_RUN_ATTEMPT="3", GITHUB_REF_NAME=self.tag, GITHUB_SHA="abc")
                result = subprocess.run(["bash", "-eo", "pipefail", "-c", script], env=env,
                                        capture_output=True, text=True, timeout=10)
                self.assertEqual(result.returncode == 0, success, result.stderr)
                self.assertEqual(result.stdout, expected if success else "")
                if success:
                    self.assertEqual(summary.read_text(), expected)
                else:
                    self.assertFalse(summary.exists())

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
