"""Exercise the archive boundary without running any released executable."""

from pathlib import Path
import tarfile
import tempfile
import unittest
from unittest.mock import patch

import payloads as p


class PayloadTests(unittest.TestCase):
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
