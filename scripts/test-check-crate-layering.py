"""Fixtures for check-crate-layering.py: synthetic `cargo metadata` graphs and manifests, no cargo run.

The layering rules keep GUI code from calling helm internals, keep the helm and the supervisor from linking each other
(R-8F135) and the crate they share from linking either (R-MVW53), keep the host crates standalone (R-3P6FJ and
R-M6VSZ), and keep GPUI and GPUI Kit inside the app crate; the lint rule keeps every GUI crate from unwrapping. These
cases make sure each forbidden shape fails with the rule that names it, that the shapes the rules allow
(dev-dependencies, the app crate's own GPUI and Kit use) pass, and that a named crate leaving the workspace is reported.
"""
import importlib.util
import pathlib
import subprocess
import sys
import tempfile
import unittest

SCRIPT = pathlib.Path(__file__).with_name("check-crate-layering.py")
spec = importlib.util.spec_from_file_location("layering", SCRIPT)
checker = importlib.util.module_from_spec(spec)
spec.loader.exec_module(checker)

ROOT = pathlib.Path("/repo")
DENY = '[lints.clippy]\nunwrap_used = "deny"\nexpect_used = "deny"\n'


def metadata(members, deps, root=ROOT):
    """A minimal `cargo metadata` document: `members` maps name -> manifest dir, `deps` maps name -> [(dep, kind)]."""
    names = set(members) | {d for edges in deps.values() for d, _ in edges}
    packages = [
        {"id": n, "name": n, "manifest_path": str(members.get(n, root / "registry" / n) / "Cargo.toml")} for n in names
    ]
    nodes = [
        {"id": n, "deps": [{"pkg": d, "dep_kinds": [{"kind": kind}]} for d, kind in deps.get(n, [])]} for n in names
    ]
    return {"packages": packages, "workspace_members": sorted(members), "resolve": {"nodes": nodes}}


class CrateLayeringTest(unittest.TestCase):
    """GUI crates must never reach the helm; only the GPUI app crates may reach GPUI or GPUI Kit."""

    def test_a_transitive_helm_dependency_fails_and_names_the_chain(self):
        """A GUI crate reaching the helm through an intermediate crate is a violation, reported with its chain."""
        meta = metadata(
            {"farhelm-gui": ROOT / "crates/gui/farhelm-gui", "shim": ROOT / "crates/shim"},
            {"farhelm-gui": [("shim", None)], "shim": [("farhelm-helm", None)]},
        )
        problems = checker.violations(meta, ROOT / "crates/gui")
        self.assertEqual(len(problems), 1)
        self.assertIn("farhelm-gui -> shim -> farhelm-helm", problems[0])
        self.assertIn("only over its API", problems[0])

    def test_dev_dependencies_do_not_count(self):
        """A test that stands up a helm through a dev-dependency is allowed."""
        meta = metadata({"farhelm-gui": ROOT / "crates/gui/farhelm-gui"}, {"farhelm-gui": [("farhelm-helm", "dev")]})
        self.assertEqual(checker.violations(meta, ROOT / "crates/gui"), [])

    def test_framework_free_gui_crate_reaching_gpui_fails(self):
        """A crate under crates/gui/ that is not a GPUI app crate must not depend on gpui-pre, even through a build dep."""
        meta = metadata(
            {"farhelm-grid-model": ROOT / "crates/gui/farhelm-grid-model"},
            {"farhelm-grid-model": [("gpui-pre", "build")]},
        )
        problems = checker.violations(meta, ROOT / "crates/gui")
        self.assertEqual(len(problems), 1)
        self.assertIn("farhelm-grid-model reaches gpui-pre", problems[0])
        self.assertIn("only the GPUI app crates may depend on GPUI or GPUI Kit", problems[0])

    def test_framework_free_gui_crate_reaching_kit_fails(self):
        """GPUI Kit stays behind the app crate's component layer: a framework-free crate may not depend on it."""
        meta = metadata(
            {"farhelm-input-mapping": ROOT / "crates/gui/farhelm-input-mapping"},
            {"farhelm-input-mapping": [("gpui-component", None)]},
        )
        problems = checker.violations(meta, ROOT / "crates/gui")
        self.assertEqual(len(problems), 1)
        self.assertIn("reaches gpui-component", problems[0])

    def test_gpui_app_crate_may_use_gpui_and_kit_and_the_gui_rules_skip_crates_outside_gui(self):
        """farhelm-gui depends on GPUI and Kit by design, and the GUI rules do not look at crates outside crates/gui/."""
        meta = metadata(
            {"farhelm-gui": ROOT / "crates/gui/farhelm-gui", "farhelm-desktop": ROOT / "crates/farhelm-desktop"},
            {
                "farhelm-gui": [("gpui-pre", None), ("gpui-component", None), ("gpui-base", None)],
                "farhelm-desktop": [("farhelm-helm", None), ("gpui-pre", None)],
            },
        )
        self.assertEqual(checker.violations(meta, ROOT / "crates/gui"), [])


class HelmSupervisorLayeringTest(unittest.TestCase):
    """R-8F135: the helm never links the supervisor outside tests, and the crate they share links neither."""

    MEMBERS = {
        "farhelm-helm": ROOT / "crates/farhelm-helm",
        "farhelm-supervisor": ROOT / "crates/farhelm-supervisor",
        "farhelm-common": ROOT / "crates/farhelm-common",
        "farhelm-proto": ROOT / "crates/farhelm-proto",
        "farhelm-teststate": ROOT / "crates/farhelm-teststate",
        "terminal-host": ROOT / "crates/terminal-host",
        "agent-host": ROOT / "crates/agent-host",
    }

    def test_the_helm_reaching_the_supervisor_fails_even_transitively(self):
        """A normal or build edge from the helm to the supervisor, direct or through another crate, is a violation.

        Why: the helm once linked the supervisor for a handful of helpers, which let helm code call supervisor
        internals in-process. The check is what keeps that from coming back unnoticed.
        """
        for deps in (
            {"farhelm-helm": [("farhelm-supervisor", None)]},
            {"farhelm-helm": [("shim", "build")], "shim": [("farhelm-supervisor", None)]},
        ):
            problems = checker.violations(metadata(self.MEMBERS, deps), ROOT / "crates/gui")
            self.assertEqual(len(problems), 1, problems)
            self.assertIn("farhelm-helm reaches farhelm-supervisor", problems[0])
            self.assertIn("meet over the wire", problems[0])

    def test_the_supervisor_reaching_the_helm_fails(self):
        """R-8F135 forbids the link in both directions, so a supervisor edge to the helm is refused too."""
        problems = checker.violations(
            metadata(self.MEMBERS, {"farhelm-supervisor": [("farhelm-helm", None)]}), ROOT / "crates/gui"
        )
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("farhelm-supervisor reaches farhelm-helm", problems[0])

    def test_the_real_shape_passes(self):
        """The helm on proto and the shared crate, the supervisor on both too, and the helm's tests on the supervisor.

        A dev-dependency is how the helm's tests run a real supervisor in-process, which R-8F135 allows.
        """
        deps = {
            "farhelm-helm": [("farhelm-proto", None), ("farhelm-common", None), ("farhelm-supervisor", "dev")],
            "farhelm-supervisor": [("farhelm-proto", None), ("farhelm-common", None)],
            "farhelm-common": [("rusqlite", None), ("farhelm-teststate", "dev")],
            "farhelm-teststate": [("terminal-host", None)],
        }
        self.assertEqual(checker.violations(metadata(self.MEMBERS, deps), ROOT / "crates/gui"), [])

    def test_the_shared_crate_reaching_another_member_fails(self):
        """farhelm-common may use registry crates but no workspace member, so it can never carry a link back."""
        problems = checker.violations(
            metadata(self.MEMBERS, {"farhelm-common": [("farhelm-proto", None)]}), ROOT / "crates/gui"
        )
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("farhelm-common reaches farhelm-proto", problems[0])

    def test_the_shared_crate_reaching_a_member_through_a_registry_crate_fails(self):
        """A transitive edge counts: common -> shim -> proto names the whole chain."""
        deps = {"farhelm-common": [("shim", None)], "shim": [("farhelm-proto", "build")]}
        problems = checker.violations(metadata(self.MEMBERS, deps), ROOT / "crates/gui")
        self.assertEqual(len(problems), 1, problems)
        self.assertIn("farhelm-common reaches farhelm-proto (farhelm-common -> shim -> farhelm-proto)", problems[0])

    def test_a_named_crate_leaving_the_workspace_is_reported(self):
        """The rules skip absent crates for small fixtures, so the real check reports a missing name instead.

        Why: renaming the shared crate or the helm without updating the constants would otherwise switch R-8F135's and
        R-MVW53's checks off with the check still passing.
        """
        members = {name: path for name, path in self.MEMBERS.items() if name != "farhelm-common"}
        self.assertEqual(
            checker.missing_named_crates(metadata(members, {})),
            ["farhelm-common is not a workspace member; update the layering rules' crate names"],
        )
        self.assertEqual(checker.missing_named_crates(metadata(self.MEMBERS, {})), [])


class StandaloneHostLayeringTest(unittest.TestCase):
    """The host crates reach no other workspace member, outside their tests."""

    MEMBERS = HelmSupervisorLayeringTest.MEMBERS

    def test_a_host_crate_reaching_a_member_fails_even_transitively(self):
        """A normal or build edge from either host crate to a workspace member, direct or through another crate, fails.

        Why: a running host outlives every release that started it (R-3P6FJ, R-M6VSZ), so code
        that changes with Farhelm must never be compiled into one; the check keeps a convenient import from doing it.
        """
        for host in ("terminal-host", "agent-host"):
            for deps in (
                {host: [("farhelm-common", None)]},
                {host: [("shim", "build")], "shim": [("farhelm-proto", None)]},
            ):
                problems = checker.violations(metadata(self.MEMBERS, deps), ROOT / "crates/gui")
                self.assertEqual(len(problems), 1, problems)
                self.assertIn(f"{host} reaches", problems[0])
                self.assertIn("a host crate depends on no other workspace crate", problems[0])

    def test_the_real_shape_passes(self):
        """Registry crates are fine, and so is the agent host's dev-dependency on the terminal host's codec.

        The agent host's tests compare its shared connection frames with the terminal host's byte for byte, which needs
        the terminal host crate in its tests only.
        """
        deps = {
            "terminal-host": [("libc", None)],
            "agent-host": [("libc", None), ("terminal-host", "dev"), ("proptest", "dev")],
        }
        self.assertEqual(checker.violations(metadata(self.MEMBERS, deps), ROOT / "crates/gui"), [])

    def test_a_host_crate_leaving_the_workspace_is_reported(self):
        """Renaming a host crate without updating STANDALONE would switch its rule off; the real check says so."""
        members = {name: path for name, path in self.MEMBERS.items() if name != "agent-host"}
        self.assertEqual(
            checker.missing_named_crates(metadata(members, {})),
            ["agent-host is not a workspace member; update the layering rules' crate names"],
        )


class GuiLintTableTest(unittest.TestCase):
    """Every GUI crate denies unwrap_used and expect_used, so no new crate silently escapes the rule."""

    def check(self, manifests, workspace=None):
        """Write each manifest under a temporary crates/gui/<name>/ and return the lint check's problems."""
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            members = {}
            for name, text in manifests.items():
                crate = root / "crates/gui" / name
                crate.mkdir(parents=True)
                (crate / "Cargo.toml").write_text(text)
                members[name] = crate
            return checker.lint_violations(metadata(members, {}, root), root / "crates/gui", workspace or {}, ())

    def test_a_crate_without_the_table_fails(self):
        """A GUI crate with no [lints.clippy] is reported, naming both lints."""
        problems = self.check({"farhelm-grid-model": '[package]\nname = "farhelm-grid-model"\n'})
        self.assertEqual(len(problems), 1)
        self.assertIn("farhelm-grid-model does not deny unwrap_used, expect_used", problems[0])

    def test_a_crate_that_only_warns_fails(self):
        """`warn` is not enough: the rule needs the lint to fail the build."""
        problems = self.check({"a": '[lints.clippy]\nunwrap_used = "deny"\nexpect_used = { level = "warn" }\n'})
        self.assertEqual(len(problems), 1)
        self.assertIn("does not deny expect_used", problems[0])

    def test_direct_and_inherited_denies_pass(self):
        """A crate's own deny table passes, and so does `[lints] workspace = true` over a workspace table that denies."""
        workspace = {"workspace": {"lints": {"clippy": {"unwrap_used": "deny", "expect_used": {"level": "deny"}}}}}
        self.assertEqual(self.check({"a": DENY, "b": "[lints]\nworkspace = true\n"}, workspace), [])


class OutsideGuiLintTableTest(unittest.TestCase):
    """The crates outside crates/gui/ that GUI code runs through are held to the same rule, by name."""

    def check(self, manifests, also):
        """Write each manifest under a temporary crates/<name>/ and return the lint check's problems for `also`."""
        with tempfile.TemporaryDirectory() as directory:
            root = pathlib.Path(directory)
            members = {}
            for name, text in manifests.items():
                crate = root / "crates" / name
                crate.mkdir(parents=True)
                (crate / "Cargo.toml").write_text(text)
                members[name] = crate
            return checker.lint_violations(metadata(members, {}, root), root / "crates/gui", {}, also)

    def test_a_named_crate_outside_gui_without_the_table_fails(self):
        """The desktop app's crate is checked although it is not under crates/gui/, and an unnamed neighbor is not."""
        problems = self.check(
            {"farhelm-desktop": '[package]\nname = "farhelm-desktop"\n', "farhelm-helm": "[package]\n"},
            ("farhelm-desktop",),
        )
        self.assertEqual(len(problems), 1)
        self.assertIn("farhelm-desktop does not deny unwrap_used, expect_used", problems[0])

    def test_a_named_crate_that_left_the_workspace_fails(self):
        """Renaming or removing a named crate must not drop it from the rule silently."""
        problems = self.check({"farhelm-desktop": DENY}, ("farhelm-desktop", "farhelm-helm-client"))
        self.assertEqual(problems, ["farhelm-helm-client is not a workspace member; update ALSO_DENY_UNWRAP"])

    def test_named_crates_with_the_table_pass(self):
        """The real shape passes: both named crates deny in their own table."""
        self.assertEqual(self.check({"farhelm-desktop": DENY, "farhelm-helm-client": DENY}, checker.ALSO_DENY_UNWRAP), [])


class CargoFailureTest(unittest.TestCase):
    """A cargo metadata failure must fail the check with cargo's own explanation, not a Python traceback."""

    def test_metadata_failure_reports_cargo_stderr(self):
        """With cargo replaced by a stand-in that fails, the script exits 1 and passes the stand-in's stderr through."""
        with tempfile.TemporaryDirectory() as directory:
            fake = pathlib.Path(directory) / "cargo"
            fake.write_text('#!/bin/sh\necho "error: the lock file needs to be updated" >&2\nexit 101\n')
            fake.chmod(0o755)
            result = subprocess.run(
                [sys.executable, "-B", str(SCRIPT)],
                capture_output=True,
                text=True,
                env={"PATH": f"{directory}:/usr/bin:/bin"},
            )
        self.assertEqual(result.returncode, 1)
        self.assertIn("cargo metadata failed (exit 101)", result.stderr)
        self.assertIn("the lock file needs to be updated", result.stderr)


if __name__ == "__main__":
    unittest.main()
