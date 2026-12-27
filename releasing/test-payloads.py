"""Exercise the archive boundary without running any released executable."""

from pathlib import Path
import tarfile
import tempfile
import unittest
from unittest.mock import patch

import payloads as p


class PayloadTests(unittest.TestCase):
    def test_published_names(self):
        """Rust checks this block against the product inventory, independently of the packager."""
        workflow = Path(".github/workflows/sign-sums.yml").read_text()
        block = workflow.split("# BEGIN SUMS MEMBERS")[1].split("# END SUMS MEMBERS")[0]
        self.assertEqual(block.split()[2:], sorted(p.ARCHIVES))

    def test_native_execution(self):
        """Only native CLI payloads can prove their release mark on this runner."""
        with tempfile.TemporaryDirectory() as work, patch("subprocess.run"), patch.object(p, "check_cli") as cli:
            directory = Path(work)
            binary = directory / "binary"
            binary.write_bytes(b"fixture")
            for job, target in p.TARGETS.items():
                archive = directory / f"farhelm-{target}.tar.gz"
                p.package(archive, binary)
                for native in p.TARGETS.values():
                    cli.reset_mock()
                    p.check_archive(archive, native)
                    self.assertEqual(cli.call_count, int(native == target), job)

    def test_archive_drift(self):
        """A valid digest alone cannot catch an improperly staged icon or a non-executable CLI."""
        with tempfile.TemporaryDirectory() as work, patch("subprocess.run"):
            directory = Path(work)
            binary = directory / p.DESKTOP
            binary.write_bytes(b"fixture")
            binary.with_name(p.ICON.name).write_bytes(b"wrong icon")
            archive = directory / f"{p.DESKTOP}-{p.MAC}.tar.gz"
            p.package(archive, binary)
            with self.assertRaisesRegex(ValueError, "wrong contents"):
                p.check_archive(archive, p.MAC)
            bad = directory / p.names("linux")[0]
            with tarfile.open(bad, "w:gz") as tar:
                tar.addfile(tarfile.TarInfo("farhelm"))
            with self.assertRaisesRegex(ValueError, "unexpected mode"):
                p.check_archive(bad, p.ARM)

    def test_changed_bytes(self):
        """A complete inventory must still match what the native jobs checked."""
        with tempfile.TemporaryDirectory() as work:
            directory = Path(work)
            for name in p.ARCHIVES:
                (directory / name).write_bytes(b"archive")
            hashes = p.inventory(directory, p.ARCHIVES)
            (directory / name).write_bytes(b"changed")
            with self.assertRaisesRegex(ValueError, "release bytes differ"):
                p.validate(directory, hashes)

    def test_inventory(self):
        """One missing, extra or empty file must block the handoff even if the downloader succeeded."""
        with tempfile.TemporaryDirectory() as work:
            directory = Path(work)
            members = p.names("mac")
            self.assertEqual(len(members), 2)
            for name in members:
                (directory / name).write_bytes(b"archive")
            self.assertEqual(set(p.inventory(directory, members)), set(members))
            with self.assertRaisesRegex(ValueError, "expected"):
                p.inventory(directory, members[:1])
            (directory / members[0]).write_bytes(b"")
            with self.assertRaisesRegex(ValueError, "bad payload"):
                p.inventory(directory, members)
            (directory / members[0]).unlink()
            with self.assertRaisesRegex(ValueError, "expected"):
                p.inventory(directory, members)

    def test_layout(self):
        """The installer gets the icon with the desktop only and can execute either Mac binary."""
        with tempfile.TemporaryDirectory() as work:
            directory = Path(work)
            (directory / p.ICON.name).write_bytes(p.ICON.read_bytes())
            for name in p.ARCHIVES:
                binary = "farhelm-desktop" if name.startswith("farhelm-desktop-") else "farhelm"
                (directory / binary).write_bytes(b"fixture")
                p.package(directory / name, directory / binary)
                prefix = name[:-7]
                expected = {prefix: 0o755, f"{prefix}/{binary}": 0o755, f"{prefix}/LICENSE": 0o644}
                if binary == "farhelm-desktop":
                    expected[f"{prefix}/Farhelm.icns"] = 0o644
                with tarfile.open(directory / name) as tar:
                    self.assertEqual([(entry.name, entry.mode) for entry in tar], list(expected.items()))

    def test_mark(self):
        """A correct version cannot compensate for a missing mark or malformed build info."""
        with patch("subprocess.check_output", return_value=b"farhelm 0.0.0\n"):
            with self.assertRaisesRegex(ValueError, "version"):
                p.check_cli(Path("fixture"), "1.0.0")
        good = b"version=1.0.0\nrelease-build=yes\n"
        for info in (good, good.rstrip(), good.replace(b"yes", b"no")):
            with patch("subprocess.check_output", side_effect=[b"farhelm 1.0.0\n", info]):
                if info == good:
                    p.check_cli(Path("fixture"), "1.0.0")
                else:
                    with self.assertRaisesRegex(ValueError, "build-info"):
                        p.check_cli(Path("fixture"), "1.0.0")


if __name__ == "__main__":
    unittest.main()
