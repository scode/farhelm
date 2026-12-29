"""Self-tests for scripts/spec-for: the spec grammar, ownership, resolution, the checks, and the CLI modes.

spec-for is only useful if its answer to "which rules apply here" is exactly right: a file it forgets to list is a rule
nobody reads, and a check that passes a malformed tree lets routing drift silently. These tests pin each behavior the
tool's module docstring describes to a small fixture tree built in code. Most build an in-memory tree and call the
tool's functions directly; the CLI and base/head cases run against throwaway git repositories in temporary
directories, which the tests create and remove. Nothing here touches the checkout (one test reads the real AGENTS.md
next to this file) or the test process's environment variables: the git children get a cleaned copy of the
environment passed to them instead (`GIT_ENV`).

Rule IDs in this file are made up. The tool's own rule-citation check exempts this file for that reason.
"""
from __future__ import annotations

import contextlib
import importlib.machinery
import importlib.util
import io
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

SCRIPT = pathlib.Path(__file__).with_name("spec-for")
# The script has no .py suffix (like the repository's other executables), so the loader must be named explicitly.
_loader = importlib.machinery.SourceFileLoader("spec_for", str(SCRIPT))
_spec = importlib.util.spec_from_loader("spec_for", _loader)
sf = importlib.util.module_from_spec(_spec)
# dataclasses resolves string annotations through sys.modules, so the module must be registered before it runs.
sys.modules["spec_for"] = sf
_loader.exec_module(sf)


# ---------------------------------------------------------------------------------------------------------------------
# Fixture builders
# ---------------------------------------------------------------------------------------------------------------------

# A synthetic "Instructions by path" section with the same shapes as the real one: a prefix, an "except"
# parenthetical, "the version in", a note parenthetical, and the "any test" prose.
SYNTHETIC_AGENTS = """# Agents

## Instructions by path

Before creating, editing or deleting anything under these paths, read the file named:

- `plans/`: `plans/AGENTS.md`.
- `releasing/` (except fragment files under `releasing/changelog.d/`), `CHANGELOG.md`, the version in `Cargo.toml` or
  `packaging/dist.toml`, `release.yml` (generated: never hand-edit it): `releasing/AGENTS.md`.
- `scripts/`, any test: `.agents/validation.md`.

## Flows

- not an instruction: `x.md`.
"""

# A copy of the root AGENTS.md section as it stood when these tests were written, kept for the fixtures that need the
# real shapes (the terminal-host routing, the docs-media bullet). It does not follow later edits of AGENTS.md;
# `test_the_live_agents_md_parses_bullet_by_bullet` is what holds the parser to the text agents read today.
REAL_AGENTS_SECTION ="""## Instructions by path

Before creating, editing or deleting anything under these paths, read the file named:

- `plans/`: `plans/AGENTS.md`.
- `releasing/` (except fragment files under `releasing/changelog.d/`), `CHANGELOG.md`, the version in `Cargo.toml` or
  `packaging/farhelm-desktop/dist.toml`, `.github/workflows/release.yml` (generated: never hand-edit it),
  `dist-workspace.toml`, `.github/dist-build-setup.yml`: `releasing/AGENTS.md`.
- `review_feedback_queue/`, `TRIAGE_OUTCOMES.md`, `TRIAGE_OUTCOMES_ARCHIVE.md`: `review_feedback_queue/AGENTS.md`.
- `website/`, `README.md`: `website/AGENTS.md`.
- `deflake/`: `deflake/AGENTS.md`.
- `lore/`: `lore/AGENTS.md`.
- `crates/gui/farhelm-gui/src/marks.rs`, `crates/gui/farhelm-gui/src/marks/`: `docs/harness-marks.md`.
- `crates/farhelm-supervisor/tests/fixtures/screens/`: `docs/agent-screen-fixtures.md`.
- `crates/terminal-host/`: `crates/terminal-host/SPEC.md` (running hosts outlive every release; its "Change policy").
- `packaging/farhelm-desktop/`, `website/src/assets/intro/`, `docs/readme-hero/`, `docs/readme-video/`,
  `docs/docs-shots/`, `scripts/readme-screenshot.sh`, `scripts/publish-readme-hero.sh`, `scripts/readme-video.sh`,
  `scripts/docs-screenshots.sh`, `scripts/docs_shots.py`, `scripts/docs-shots/`, `scripts/publish-docs-shots.sh`:
  `.agents/docs-media.md`.
- `.github/workflows/`, `scripts/`, any test: `.agents/validation.md`.
- `vendor/`: `vendor/README.md` (never edit the upstream trees there without their patch files).

## Flows
"""


def spec(title: str, rules: dict[str, str] | None = None, manifest: str | None = None, details: dict | None = None,
         enforced: str = "review", intro: str = "") -> str:
    """Render a spec file in the grammar: optional TOML front matter, title, Summary and Rules sections.

    `rules` maps ID to summary text; `details` optionally maps ID to extra detail prose. With no rules the file says
    `No rules yet.` and has no Rules section, which is the grammar's form for an empty file.
    """
    out = f"+++\n{manifest}\n+++\n\n" if manifest is not None else ""
    out += f"# {title}\n\n{intro}"
    if not rules:
        return out + "## Summary\n\nNo rules yet.\n"
    out += "## Summary\n\n" + "".join(f"- {rule_id}: {text}\n" for rule_id, text in rules.items())
    out += "\n## Rules\n"
    for rule_id in rules:
        extra = (details or {}).get(rule_id, "Detail.")
        out += f"\n### {rule_id}: title\n\n{extra}\n\nenforced_by: {enforced}\n"
    return out


def base_files() -> dict[str, str]:
    """A small, valid module tree that exercises every routing feature. `ValidFixtureTest` keeps it check-clean.

    Layout: the root (parts global, sessions, alerts; one trigger), `crates/proto`, `crates/helm` (depends on proto,
    implements sessions, exports its child `crates/helm/store`), `crates/gui` with child `crates/gui/focus` and a
    mixed `crates/gui/src`, `crates/ntfy` claiming a file inside the helm, `crates/terminal-host`, and `website` with
    a docs mapping. A root SHARED contract binds helm and gui.
    """
    root_manifest = """summary = "Farhelm."

[[trigger]]
name = "wire-format"
question = "Does this change what an older component sees on the wire?"
paths = ["crates/proto/src/**"]
content = ['#\\[derive\\([^)]*Serialize']
open = ["crates/proto", "sessions"]
"""
    files = {
        "AGENTS.md": SYNTHETIC_AGENTS,
        "plans/AGENTS.md": "plans\n",
        "releasing/AGENTS.md": "releasing\n",
        ".agents/validation.md": "validation\n",
        "CONTRACT/index.md": f"+++\n{root_manifest}+++\n\n# Product\n\nHow to read the product parts.\n",
        "CONTRACT/global.md": spec("Global", {"R-0G10B": "Never lose user data."}, 'kind = "global"\nscope = "all"'),
        "CONTRACT/sessions.md": spec("Sessions", {"R-1SE55": "Restart keeps the conversation."}),
        "CONTRACT/alerts.md": spec("Alerts", {"R-2A1RT": "Alerts are rate limited."}),
        "INTERNALS.md": spec("Principles", {"R-3PR1N": "No logging to stdout."}),
        "SHARED/bundle.md": spec("Bundle", {"R-4BND1": "Bundle layout."},
                                 'participants = ["crates/helm", "crates/gui"]'),
        "crates/proto/CONTRACT.md": spec("Proto", {"R-5PR0T": "Frames are length prefixed."}, 'summary = "Wire."'),
        "crates/proto/INTERNALS.md": spec("Proto internals", {"R-6PR0T": "Encoding is hand written."}),
        "crates/proto/src/lib.rs": "pub struct Frame;\n",
        "crates/helm/CONTRACT.md": spec(
            "Helm", {"R-7HE1M": "The helm owns sessions."},
            'summary = "The helm."\ndepends = ["crates/proto"]\nimplements = ["sessions"]\n'
            'exports = ["crates/helm/store"]',
        ),
        "crates/helm/INTERNALS.md": spec("Helm internals", {"R-8HE1M": "One actor per host."}),
        "crates/helm/src/lib.rs": "// helm\n",
        "crates/helm/src/ntfy.rs": "// ntfy\n",
        "crates/helm/tests/basic.rs": "// test\n",
        "crates/helm/store/CONTRACT.md": spec("Store", None, 'summary = "Store."'),
        "crates/helm/store/INTERNALS.md": spec("Store internals"),
        "crates/helm/store/db.rs": "// db\n",
        "crates/gui/CONTRACT.md": spec(
            "GUI", {"R-9GV1A": "One window per helm."},
            'summary = "The GUI."\nimplements = ["alerts"]\nmixed = ["crates/gui/src"]\n\n'
            '[[owns]]\npath = "crates/gui/src/main.rs"\ntag = "permanent"\nreason = "stays in crates/gui/src"\n',
        ),
        "crates/gui/INTERNALS.md": spec("GUI internals", {"R-AGV1B": "No threads in GUI code."}),
        "crates/gui/src/main.rs": "// main\n",
        "crates/gui/src/focus.rs": "// focus root, beside its module directory crates/gui/src/focus/\n",
        "crates/gui/src/focus/CONTRACT.md": spec(
            "Focus", None,
            'summary = "Focus."\n\n[[owns]]\npath = "crates/gui/src/focus.rs"\ntag = "permanent"\n'
            'reason = "the module root file stays beside its directory"\n',
        ),
        "crates/gui/src/focus/INTERNALS.md": spec("Focus internals"),
        "crates/gui/src/focus/ring.rs": "// ring\n",
        "crates/ntfy/CONTRACT.md": spec(
            "Ntfy", None,
            'summary = "Alerts."\nimplements = ["alerts"]\n\n'
            '[[owns]]\npath = "crates/helm/src/ntfy.rs"\ntag = "move"\nreason = "moves to crates/ntfy later"\n',
        ),
        "crates/ntfy/INTERNALS.md": spec("Ntfy internals"),
        "crates/terminal-host/CONTRACT.md": spec("Terminal host", None, 'summary = "Hosts."'),
        "crates/terminal-host/INTERNALS.md": spec("Terminal host internals"),
        "crates/terminal-host/SPEC.md": "# Terminal host spec\n\nNot in the grammar.\n",
        "crates/terminal-host/src/lib.rs": "// host\n",
        "deflake/SPEC.md": "# Deflake\n",
        "deflake/run.py": "# run\n",
        "website/CONTRACT.md": spec(
            "Website", None,
            'summary = "Docs site."\n\n[[docs]]\npage = "website/docs/sessions.mdx"\nparts = ["sessions"]\n',
        ),
        "website/INTERNALS.md": spec("Website internals"),
        "website/docs/sessions.mdx": "# Sessions\n",
        "spec-lore/HISTORY.md": "# Root history\n\nretired: R-ZZZZ9\n",
        "spec-lore/crates/helm/HISTORY.md": "# Helm history\n",
        "SPEC.md": "The specs are a module tree; run scripts/spec-for.\n",
        "SPEC_impl.md": "old\n",
    }
    return files


def bookkeeping_files() -> dict[str, str]:
    """`base_files` plus bookkeeping marks, one per routing source a marked path must not reach.

    The helm marks a list a script writes under its `tests/` (test timings: the module docstring allows a marked list
    there, unlike test data such as a golden list) and a directory of notes, so its dependency, part and SHARED contract
    are what a marked path drops; proto marks a file under its trigger-watched
    `src/`; the store, a child module, marks a file so its ancestors can be seen kept; the website marks its mapped docs
    page. `BookkeepingTest.test_the_marked_fixture_passes_every_check` keeps it check-clean.
    """
    def mark(path: str, reason: str) -> str:
        return f'\n\n[[bookkeeping]]\npath = "{path}"\nreason = "{reason}"'

    files = base_files()
    helm_exports = 'exports = ["crates/helm/store"]'
    files["crates/helm/CONTRACT.md"] = files["crates/helm/CONTRACT.md"].replace(
        helm_exports,
        helm_exports + mark("crates/helm/tests/timings.txt", "a list a script writes")
        + mark("crates/helm/fragments/", "draft notes"),
    )
    files["crates/proto/CONTRACT.md"] = files["crates/proto/CONTRACT.md"].replace(
        'summary = "Wire."', 'summary = "Wire."' + mark("crates/proto/src/gen.txt", "generated"))
    files["crates/helm/store/CONTRACT.md"] = files["crates/helm/store/CONTRACT.md"].replace(
        'summary = "Store."', 'summary = "Store."' + mark("crates/helm/store/schema.lock", "a lock file"))
    files["website/CONTRACT.md"] = files["website/CONTRACT.md"].replace(
        'parts = ["sessions"]\n', 'parts = ["sessions"]' + mark("website/docs/sessions.mdx", "an example") + "\n")
    files.update({
        "crates/helm/tests/timings.txt": "basic.rs 0.4s\n",
        "crates/helm/fragments/one.md": "a note\n",
        "crates/proto/src/gen.txt": "generated\n",
        "crates/helm/store/schema.lock": "lock\n",
    })
    return files


def mapping_of(files: dict[str, str]):
    return sf.load_mapping(sf.Tree.from_dict(files))


def paths_of(resolution, tier=None) -> list[str]:
    return [e.path for e in resolution.entries if tier is None or e.tier == tier]


def entry(resolution, path):
    return next(e for e in resolution.entries if e.path == path)


def run_cli(*argv: str, cwd: pathlib.Path = pathlib.Path("/")) -> tuple[int, str, str]:
    """Run the tool's main in-process, capturing stdout and stderr (no environment change, no subprocess).

    `cwd` is injected rather than changed with chdir. It defaults to `/`, outside every fixture repository, so
    relative input paths resolve against `--root` no matter where the test process itself was started.
    """
    out, err = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        code = sf.main(list(argv), cwd=cwd)
    return code, out.getvalue(), err.getvalue()


GIT = ["git", "-c", "user.name=spec-for test", "-c", "user.email=test@example.invalid", "-c", "commit.gpgsign=false",
       "-c", "core.hooksPath=/dev/null", "-c", "init.defaultBranch=main"]

# The environment for the fixture repositories' git children: this process's, minus every GIT_* variable. Run from a
# git hook or a tool that exports GIT_DIR, GIT_WORK_TREE or GIT_INDEX_FILE, a child git would otherwise act on that
# repository instead of the throwaway one `-C` names, so `git init` and `commit` here could write to the enclosing
# checkout. It is a copy handed to each child; the test process's own environment is never modified.
GIT_ENV = {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}


class GitRepo:
    """A throwaway git repository in a temporary directory, for CLI and base/head tests.

    Identity, signing and hooks are set per command with `-c`, so the user's global git configuration cannot break a
    commit, and each child runs with `GIT_ENV`, so no inherited GIT_* variable can point it at another repository.
    """

    def __init__(self, testcase: unittest.TestCase):
        directory = tempfile.TemporaryDirectory()
        testcase.addCleanup(directory.cleanup)
        self.root = pathlib.Path(directory.name)
        self.git("init", "-q")

    def git(self, *args: str) -> str:
        result = subprocess.run([*GIT, "-C", str(self.root), *args], capture_output=True, text=True, env=GIT_ENV)
        if result.returncode != 0:
            raise AssertionError(f"git {args} failed: {result.stderr}")
        return result.stdout

    def write(self, files: dict[str, str]) -> None:
        for path, text in files.items():
            target = self.root / path
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(text)

    def remove(self, *paths: str) -> None:
        for path in paths:
            (self.root / path).unlink()

    def commit(self, message: str) -> str:
        self.git("add", "-A")
        self.git("commit", "-q", "-m", message)
        return self.git("rev-parse", "HEAD").strip()

    def cli(self, *argv: str, cwd: pathlib.Path = pathlib.Path("/")) -> tuple[int, str, str]:
        return run_cli("--root", str(self.root), *argv, cwd=cwd)


# ---------------------------------------------------------------------------------------------------------------------
# Grammar
# ---------------------------------------------------------------------------------------------------------------------


class GrammarTest(unittest.TestCase):
    """The spec file grammar: what the parser accepts, what it reports, and how it measures the summary."""

    def test_summary_lines_wrap_onto_indented_continuations(self):
        """dprint wraps long summary bullets; continuation lines indented two spaces must join into one summary.

        Spec: summary text is everything after `R-XXXXX: ` up to the next bullet or blank line, continuations joined.
        """
        text = "# T\n\n## Summary\n\n- R-AAAA1: first part\n  second part\n- R-AAAA2: other\n\n## Rules\n\n" \
               "### R-AAAA1: a\n\nx\n\nenforced_by: review\n\n### R-AAAA2: b\n\ny\n\nenforced_by: review\n"
        parsed = sf.parse_spec("X.md", text, "internals")
        self.assertEqual(parsed.errors, [])
        self.assertEqual(parsed.rules["R-AAAA1"].summary, "first part second part")
        self.assertEqual(parsed.rules["R-AAAA2"].summary, "other")
        summary_section = "## Summary\n\n- R-AAAA1: first part\n  second part\n- R-AAAA2: other\n\n"
        self.assertEqual(parsed.summary_bytes, len(summary_section.encode()))

    def test_summary_and_rules_must_match_one_to_one(self):
        """Progressive disclosure needs every summary line to have its detail and no detail to hide without a summary.

        Spec: a summary ID without a detail section and a detail section without a summary line are both errors.
        """
        text = "# T\n\n## Summary\n\n- R-AAAA1: one\n\n## Rules\n\n### R-AAAA2: two\n\nx\n\nenforced_by: review\n"
        errors = sf.parse_spec("X.md", text, "internals").errors
        self.assertTrue(any("R-AAAA2 has a detail section but no summary line" in e for e in errors), errors)
        self.assertTrue(any("R-AAAA1 has a summary line but no" in e for e in errors), errors)

    def test_enforced_by_forms(self):
        """Every rule names how it is enforced, in a form the target check can verify.

        Spec: exactly one `enforced_by:` paragraph per detail; values are test:<path>::<name>, lint:<path>::<name>,
        check:<script> [args] or review, comma-separated.
        """
        good = "test:crates/a/tests/x.rs::restart_keeps, lint:crates/gui/clippy.toml::Notification, " \
               "check:scripts/check-x.py --strict, review"
        parsed = sf.parse_spec("X.md", spec("T", {"R-AAAA1": "one"}, enforced=good), "internals")
        self.assertEqual(parsed.errors, [])
        self.assertEqual(len(parsed.rules["R-AAAA1"].enforced_by), 4)
        bad = sf.parse_spec("X.md", spec("T", {"R-AAAA1": "one"}, enforced="tests:foo"), "internals")
        self.assertTrue(any("enforced_by value `tests:foo`" in e for e in bad.errors), bad.errors)
        missing = "# T\n\n## Summary\n\n- R-AAAA1: one\n\n## Rules\n\n### R-AAAA1: a\n\nx\n"
        self.assertTrue(any("exactly one `enforced_by:`" in e for e in sf.parse_spec("X.md", missing, "x").errors))
        twice = missing + "\nenforced_by: review\n\nenforced_by: review\n"
        self.assertTrue(any("has 2" in e for e in sf.parse_spec("X.md", twice, "x").errors))
        joined = missing + "more text\nenforced_by: review\n"
        self.assertTrue(
            any("has 0" in e for e in sf.parse_spec("X.md", joined, "x").errors),
            "enforced_by joined into a prose paragraph must not count; dprint would have merged it",
        )

    def test_a_comma_in_check_arguments_stays_in_the_arguments(self):
        """`check:<script> [args]` invites arbitrary arguments, and splitting at every comma turned
        `check:scripts/x.py --only a,b` into a check plus a bogus value `b` that failed the grammar.

        Spec: a comma separates values only where the text after it reads as a value (`<kind>:` or `review`); a
        comma inside check arguments stays there; a misspelled kind after a comma is still its own, rejected value
        rather than an argument of the check before it.
        """
        parsed = sf.parse_spec(
            "X.md", spec("T", {"R-AAAA1": "one"}, enforced="check:scripts/x.py --only a,b, test:t.rs::n,review"),
            "internals")
        self.assertEqual(parsed.errors, [])
        self.assertEqual(parsed.rules["R-AAAA1"].enforced_by,
                         ["check:scripts/x.py --only a,b", "test:t.rs::n", "review"])
        typo = sf.parse_spec("X.md", spec("T", {"R-AAAA1": "one"}, enforced="check:x.py --all, tests:foo"),
                             "internals")
        self.assertEqual(typo.rules["R-AAAA1"].enforced_by, ["check:x.py --all", "tests:foo"])
        self.assertTrue(any("enforced_by value `tests:foo`" in e for e in typo.errors), typo.errors)

    def test_a_file_with_no_rules_yet(self):
        """A new module starts empty; `No rules yet.` is its valid form, and only without a Rules section."""
        self.assertEqual(sf.parse_spec("X.md", spec("T"), "internals").errors, [])
        with_rules_section = spec("T") + "\n## Rules\n"
        errors = sf.parse_spec("X.md", with_rules_section, "internals").errors
        self.assertTrue(any("`No rules yet.` but the file has a `## Rules` section" in e for e in errors), errors)
        empty = "# T\n\n## Summary\n\n"
        self.assertTrue(any("lists no rules" in e for e in sf.parse_spec("X.md", empty, "internals").errors))

    def test_malformed_ids_and_headings_are_reported(self):
        """IDs are Crockford base32 (no I, L, O, U); every `###` under Rules is a rule; only Summary and Rules exist."""
        text = "# T\n\n## Summary\n\n- R-AAAAI: bad id\n\n## Rules\n\n### Notes\n\n## Extra\n"
        errors = sf.parse_spec("X.md", text, "internals").errors
        self.assertTrue(any("does not start with a rule ID" in e for e in errors), errors)
        self.assertTrue(any("`### Notes` under `## Rules` is not" in e for e in errors), errors)
        self.assertTrue(any("unexpected heading `## Extra`" in e for e in errors), errors)

    def test_headings_and_fields_inside_code_blocks_do_not_count(self):
        """A detail may quote Markdown in a code block; its headings and `enforced_by:` lines are not structure."""
        detail = "```\n### R-AAAA9: not a rule\nenforced_by: review\n## Not a section\n```"
        parsed = sf.parse_spec("X.md", spec("T", {"R-AAAA1": "one"}, details={"R-AAAA1": detail}), "internals")
        self.assertEqual(parsed.errors, [])
        self.assertEqual(parsed.rules["R-AAAA1"].enforced_by, ["review"])

    def test_bold_group_labels_in_the_summary(self):
        """Long summaries are grouped for the reader; a label is structure, not a rule, but it is still read.

        Spec: a line that is only bold text in `## Summary` is a group label: no parity error, no rule,
        and its bytes count in the summary. Bold text that is not a whole line is still stray text.
        """
        text = ("# T\n\n## Summary\n\n**Session list**\n\n- R-AAAA1: one\n\n**Restart**\n\n- R-AAAA2: two\n\n"
                "## Rules\n\n### R-AAAA1: a\n\nenforced_by: review\n\n### R-AAAA2: b\n\nenforced_by: review\n")
        parsed = sf.parse_spec("X.md", text, "internals")
        self.assertEqual(parsed.errors, [])
        self.assertEqual(sorted(parsed.rules), ["R-AAAA1", "R-AAAA2"])
        summary = "## Summary\n\n**Session list**\n\n- R-AAAA1: one\n\n**Restart**\n\n- R-AAAA2: two\n\n"
        self.assertEqual(parsed.summary_bytes, len(summary.encode()))
        stray = sf.parse_spec("X.md", text.replace("**Restart**", "**Restart** and more"), "internals")
        self.assertTrue(any("unexpected text in `## Summary`" in e for e in stray.errors), stray.errors)

    def test_a_detail_section_may_be_only_its_fields(self):
        """A rule fully said by its summary line needs no detail prose, only how it is enforced.

        Spec: a detail section holding only `enforced_by:`, optionally with `Why:` and `open-question:`, parses
        without errors.
        """
        text = ("# T\n\n## Summary\n\n- R-AAAA1: one\n- R-AAAA2: two\n\n## Rules\n\n"
                "### R-AAAA1: a\n\nenforced_by: review\n\n"
                "### R-AAAA2: b\n\nWhy: users lose work otherwise.\n\nenforced_by: review\n\n"
                "open-question: all hosts?\n")
        parsed = sf.parse_spec("X.md", text, "internals")
        self.assertEqual(parsed.errors, [])
        self.assertEqual(parsed.rules["R-AAAA1"].enforced_by, ["review"])
        self.assertEqual(parsed.rules["R-AAAA2"].open_questions, ["all hosts?"])

    def test_an_empty_summary_line_is_an_error(self):
        """The summary line is what agents read; a bullet with only an ID hides its rule from the must-read tier."""
        text = "# T\n\n## Summary\n\n- R-AAAA1:\n\n## Rules\n\n### R-AAAA1: a\n\nx\n\nenforced_by: review\n"
        errors = sf.parse_spec("X.md", text, "internals").errors
        self.assertEqual(errors, ["X.md:5: R-AAAA1 has an empty summary line"])

    def test_an_index_counts_only_its_intro_as_must_read(self):
        """The manifest in CONTRACT/index.md is routing data; only the intro after it counts, as for CONTRACT.md.

        Without this, a parts-directory module with a long claim list would cost every dependent its whole manifest.
        """
        manifest = 'summary = "x"\n' + "".join(
            f'\n[[owns]]\npath = "a/f{i}.rs"\ntag = "move"\nreason = "later"\n' for i in range(50))
        body = "\n# Store\n\nHow to read the parts.\n"
        index = sf.parse_spec("m/CONTRACT/index.md", f"+++\n{manifest}+++\n{body}", "index")
        self.assertEqual(index.errors, [])
        self.assertEqual((index.bytes, index.summary_bytes), (len(body.encode()), len(body.encode())))

    def test_open_question_and_index_files(self):
        """`open-question:` marks a rule in doubt; CONTRACT/index.md holds a manifest and intro but never rules."""
        detail = "x\n\nopen-question: does restart keep the model?"
        parsed = sf.parse_spec("X.md", spec("T", {"R-AAAA1": "one"}, details={"R-AAAA1": detail}), "internals")
        self.assertEqual(parsed.rules["R-AAAA1"].open_questions, ["does restart keep the model?"])
        index = sf.parse_spec("CONTRACT/index.md", spec("T", {"R-AAAA1": "one"}, 'summary = "x"'), "index")
        self.assertTrue(any("holds the manifest and an intro only" in e for e in index.errors), index.errors)

    def test_every_open_question_of_a_rule_is_kept(self):
        """An open question makes its disputed part of a rule non-authoritative for the compliance review; a second
        `open-question:` paragraph used to replace the first, so one disputed point silently read as settled.

        Spec: `open-question:` may repeat; each paragraph is kept in file order, parses without error, and `check
        --list-open-questions` lists each one on its own line.
        """
        detail = "x\n\nopen-question: does restart keep the model?\n\nopen-question: and on remote hosts?"
        files = base_files()
        files["crates/helm/INTERNALS.md"] = spec("HI", {"R-8HE1M": "x"}, details={"R-8HE1M": detail})
        mapping = mapping_of(files)
        rule = mapping.specs["crates/helm/INTERNALS.md"].rules["R-8HE1M"]
        self.assertEqual(rule.open_questions, ["does restart keep the model?", "and on remote hosts?"])
        result = sf.run_checks(mapping)
        self.assertEqual(result.errors, [])
        self.assertEqual(result.open_questions, [
            "crates/helm/INTERNALS.md: R-8HE1M: and on remote hosts?",
            "crates/helm/INTERNALS.md: R-8HE1M: does restart keep the model?",
        ])


# ---------------------------------------------------------------------------------------------------------------------
# Instructions by path
# ---------------------------------------------------------------------------------------------------------------------


class InstructionsParserTest(unittest.TestCase):
    """Process routing comes from AGENTS.md at run time, so the parser must read the real list's shapes correctly."""

    def test_real_section(self):
        """Against the verbatim root section: every bullet parses, with its exclusion, any-test prose and notes.

        Spec: split at the last ": `"; "except" parentheticals exclude; other parentheticals are notes; "any test"
        matches test paths; a token ending in `/` is a prefix, anything else exact.
        """
        entries, errors = sf.parse_instructions("# A\n\n" + REAL_AGENTS_SECTION)
        self.assertEqual(errors, [])
        self.assertEqual(len(entries), 12)

        def files_for(path):
            return [e.file for e in entries if e.match(path)]

        self.assertEqual(files_for("releasing/notes.md"), ["releasing/AGENTS.md"])
        self.assertEqual(files_for("releasing/changelog.d/fix.md"), [])
        self.assertEqual(files_for("Cargo.toml"), ["releasing/AGENTS.md"])
        self.assertEqual(files_for("crates/x/Cargo.toml"), [], "a token without / matches exactly, never a suffix")
        self.assertEqual(files_for("crates/terminal-host/src/lib.rs"), ["crates/terminal-host/SPEC.md"])
        self.assertEqual(files_for("crates/helm/tests/e2e.rs"), [".agents/validation.md"])
        self.assertEqual(files_for("crates/helm/src/store_tests.rs"), [".agents/validation.md"])
        self.assertEqual(files_for("scripts/readme-video.sh"), [".agents/docs-media.md", ".agents/validation.md"])
        self.assertEqual(files_for("crates/helm/src/lib.rs"), [])
        release = next(e for e in entries if e.file == "releasing/AGENTS.md")
        self.assertEqual(release.match("Cargo.toml"), "the version in Cargo.toml")
        self.assertEqual(release.match("packaging/farhelm-desktop/dist.toml"),
                         "the version in packaging/farhelm-desktop/dist.toml")
        self.assertEqual(release.match("dist-workspace.toml"), "dist-workspace.toml")

    def test_any_test_covers_the_repositorys_test_naming_conventions(self):
        """Every kind of test the repository has gets the validation instructions, not just Rust and scripts/.

        Spec: Rust tests/ dirs and *tests.rs modules, Python test_*.py and test-*.py anywhere, JS *.test.{js,mjs,ts},
        files under a *-tests/ directory; ordinary source that merely contains "test" in its name does not count.
        """
        tests = [
            "crates/helm/tests/e2e.rs", "crates/helm/src/store_tests.rs", "crates/helm/src/x/tests.rs",
            "deflake/test-deflake.py", "releasing/mac-vm-test/test_guest.py", "scripts/test_hunt.py",
            "crates/farhelm-supervisor/asset-js-tests/omp-conversation.test.mjs", "website/src/a.test.ts",
            # Only the `*-tests/` directory makes these tests: neither name matches any file-name convention.
            "crates/farhelm-supervisor/asset-js-tests/scenarios.mjs", "vendor/pair-tests/src/lib.rs",
        ]
        for path in tests:
            self.assertTrue(sf.is_test_path(path), path)
        for path in ("crates/helm/src/testing.rs", "crates/helm/src/latest.py", "docs/testing.md", "attest.py",
                     "crates/farhelm-supervisor/assets/scenarios.mjs", "vendor/pair/src/lib.rs"):
            self.assertFalse(sf.is_test_path(path), path)

    def test_synthetic_section_stops_at_the_next_heading(self):
        """Bullets after the section's end are not instructions, and a note parenthetical's tokens are not patterns."""
        entries, errors = sf.parse_instructions(SYNTHETIC_AGENTS)
        self.assertEqual(errors, [])
        self.assertEqual([e.file for e in entries], ["plans/AGENTS.md", "releasing/AGENTS.md", ".agents/validation.md"])
        self.assertIsNone(next(e for e in entries if e.file == "releasing/AGENTS.md").match("generated"))

    def test_missing_or_empty_section_is_an_error(self):
        """Check 11: if the section disappears or stops parsing, process routing would go silent."""
        self.assertEqual(sf.parse_instructions("# A\n")[1], ["AGENTS.md has no `## Instructions by path` section"])
        self.assertEqual(sf.parse_instructions("## Instructions by path\n\nprose\n")[1],
                         ["`## Instructions by path` in AGENTS.md yields no entries"])

    def test_each_bullet_that_yields_no_entry_is_an_error(self):
        """Only an entirely unparseable section used to fail check 11. One bullet rewritten out of shape (``- `lore/`:
        read lore/AGENTS.md first.``) was skipped without a word while the others still parsed, and every path under
        `lore/` silently lost its process file.

        Spec: each bullet that yields no entry is one error naming its AGENTS.md line and why: no ``: ` `` before a
        backticked file, no backticked file after it, or no path outside parentheses and no "any test"; the bullets
        around it still parse; `check` fails with that error, and resolution warns that process routing may be
        incomplete without failing.
        """
        broken = SYNTHETIC_AGENTS.replace(
            "- `scripts/`, any test: `.agents/validation.md`.",
            "- `lore/`: read lore/AGENTS.md first.\n- (notes only `x/`): `notes.md`.\n"
            "- `scripts/`, any test: `.agents/validation.md`.",
        )
        self.assertNotEqual(broken, SYNTHETIC_AGENTS, "premise: the bullets were inserted")
        entries, errors = sf.parse_instructions(broken)
        self.assertEqual([e.file for e in entries], ["plans/AGENTS.md", "releasing/AGENTS.md", ".agents/validation.md"])
        self.assertEqual(len(errors), 2, errors)
        self.assertTrue(
            errors[0].startswith("AGENTS.md:10: an `## Instructions by path` bullet yields no entry (no ': `'"),
            errors[0])
        self.assertIn("`lore/`: read lore/AGENTS.md first.", errors[0])
        self.assertTrue(errors[1].startswith("AGENTS.md:11: "), errors[1])
        self.assertIn("no backticked path outside parentheses", errors[1])
        no_target = sf.parse_instructions("## Instructions by path\n\n- `a/`: `` and prose\n")[1]
        self.assertEqual(len(no_target), 1, no_target)
        files = base_files()
        files["AGENTS.md"] = broken
        mapping = mapping_of(files)
        self.assertEqual(sf.run_checks(mapping).errors, errors)
        routed = sf.resolve(mapping, ["lore/2026-01-01-decision.md"])
        self.assertEqual(routed.errors, [])
        self.assertEqual(routed.warnings, [f"process routing may be incomplete: {e}" for e in errors])

    def test_the_live_agents_md_parses_bullet_by_bullet(self):
        """The fixtures above are copies; this holds the parser to the AGENTS.md agents read today, so an edit there
        that drifts out of the parsed shape fails the self-test as well as `check`.

        Spec: the root AGENTS.md next to this script (read only) has the section, and every bullet in it yields an
        entry. Skipped when the file is absent, as in a scratch copy of the two tool files.
        """
        agents = SCRIPT.resolve().parents[1] / "AGENTS.md"
        if not agents.is_file():
            self.skipTest(f"no AGENTS.md at {agents}")
        entries, errors = sf.parse_instructions(agents.read_text())
        self.assertEqual(errors, [])
        self.assertGreater(len(entries), 0)


# ---------------------------------------------------------------------------------------------------------------------
# Ownership
# ---------------------------------------------------------------------------------------------------------------------


class OwnershipTest(unittest.TestCase):
    """Ownership decides every module listed, so each rule and its precedence is pinned here."""

    def setUp(self):
        self.mapping = mapping_of(base_files())

    def owners(self, path):
        return sf.owners_of(self.mapping, path)

    def test_nearest_ancestor_module_by_default(self):
        """Without a claim a path belongs to its nearest ancestor module; a planned path works the same way."""
        self.assertEqual(self.owners("crates/helm/src/lib.rs").owners, ["crates/helm"])
        self.assertEqual(self.owners("crates/helm/store/new_file.rs").owners, ["crates/helm/store"])
        self.assertEqual(self.owners("README.md").owners, ["."])
        self.assertEqual(self.owners("crates/helm").owners, ["crates/helm"], "a module directory owns itself")

    def test_an_exact_claim_overrides_the_directory(self):
        """A claimed file belongs to the claimer, not to the module whose directory it sits in."""
        ownership = self.owners("crates/helm/src/ntfy.rs")
        self.assertEqual(ownership.owners, ["crates/ntfy"])
        self.assertTrue(ownership.claimed)

    def test_unclaimed_files_in_mixed_directories_are_errors(self):
        """In a mixed directory falling back to the directory's module is the drift `mixed` exists to stop.

        Spec: an unclaimed existing file and a planned one are both errors; a claimed file is fine.
        """
        files = base_files()
        files["crates/gui/src/stray.rs"] = "// unclaimed\n"
        mapping = mapping_of(files)
        for path in ("crates/gui/src/stray.rs", "crates/gui/src/planned.rs"):
            ownership = sf.owners_of(mapping, path)
            self.assertEqual(ownership.owners, [])
            self.assertIn("new file in mixed directory crates/gui/src must be claimed", ownership.error)
        self.assertEqual(sf.owners_of(mapping, "crates/gui/src/main.rs").owners, ["crates/gui"])
        self.assertIn(
            "crates/gui/src/stray.rs: file in mixed directory crates/gui/src", "\n".join(sf.run_checks(mapping).errors)
        )

    def test_claims_name_exact_files_not_patterns(self):
        """Claims are exact on purpose: a pattern would claim files nobody has looked at yet.

        Spec: an `[[owns]]` path holding a glob is a check error, of either tag, and claims nothing: a file it would
        match keeps its directory owner. A Rust `X.rs` beside a module directory `X/` gets no special treatment; in a
        mixed directory it needs an exact claim like any other file.
        """
        files = base_files()
        files["crates/proto/CONTRACT.md"] = files["crates/proto/CONTRACT.md"].replace(
            'summary = "Wire."',
            'summary = "Wire."\n\n[[owns]]\npath = "crates/helm/src/*.rs"\ntag = "move"\nreason = "x"\n',
        )
        mapping = mapping_of(files)
        errors = "\n".join(sf.run_checks(mapping).errors)
        self.assertIn("[[owns]] path crates/helm/src/*.rs is a pattern; claims name exact files", errors)
        self.assertEqual(sf.owners_of(mapping, "crates/helm/src/lib.rs").owners, ["crates/helm"])

        sibling = base_files()
        sibling["crates/gui/src/focus/CONTRACT.md"] = spec("Focus", None, 'summary = "Focus."')
        mapping = mapping_of(sibling)
        self.assertIn("mixed directory crates/gui/src", sf.owners_of(mapping, "crates/gui/src/focus.rs").error)
        self.assertIn("crates/gui/src/focus.rs: file in mixed directory", "\n".join(sf.run_checks(mapping).errors))

    def test_shared_claims_are_valid_only_when_mutual(self):
        """One owner per file, unless the claimers declared the sharing on both sides (a file waiting to be split)."""
        files = base_files()
        claim = '\n\n[[owns]]\npath = "crates/helm/src/ntfy.rs"\ntag = "move"\nreason = "split later"\n'
        files["crates/gui/CONTRACT.md"] = files["crates/gui/CONTRACT.md"].replace(
            'reason = "stays in crates/gui/src"', 'reason = "stays in crates/gui/src"' + claim.rstrip("\n")
            + '\nshared_with = ["crates/ntfy"]')
        one_sided = mapping_of(files)
        ownership = sf.owners_of(one_sided, "crates/helm/src/ntfy.rs")
        self.assertEqual(sorted(ownership.owners), ["crates/gui", "crates/ntfy"])
        self.assertIn("crates/ntfy does not list crates/gui in shared_with", ownership.error)
        files["crates/ntfy/CONTRACT.md"] = files["crates/ntfy/CONTRACT.md"].replace(
            'reason = "moves to crates/ntfy later"',
            'reason = "moves to crates/ntfy later"\nshared_with = ["crates/gui"]',
        )
        mutual = mapping_of(files)
        self.assertIsNone(sf.owners_of(mutual, "crates/helm/src/ntfy.rs").error)
        self.assertEqual(sf.run_checks(mutual).errors, [])


def owns(path: str, reason: str, extra: str = "") -> str:
    """An `[[owns]]` table to append to a manifest, with tag `permanent` and optional extra key lines."""
    return f'\n\n[[owns]]\npath = "{path}"\ntag = "permanent"\nreason = "{reason}"{extra}'


def directory_claim_files() -> dict[str, str]:
    """`base_files` plus a fixture set claimed as a directory, the shape of the real grid fixtures.

    The fixtures sit in the helm's `tests/` (two files, one in a subdirectory) and proto claims the whole directory,
    so without the claim every file there would fall to the helm.
    `DirectoryClaimTest.test_the_fixture_passes_every_check` keeps it check-clean.
    """
    files = base_files()
    files.update({
        "crates/helm/tests/fixtures/a.json": "{}\n",
        "crates/helm/tests/fixtures/sub/b.json": "{}\n",
    })
    files["crates/proto/CONTRACT.md"] = files["crates/proto/CONTRACT.md"].replace(
        'summary = "Wire."', 'summary = "Wire."' + owns("crates/helm/tests/fixtures/", "golden frames proto replays"))
    return files


class DirectoryClaimTest(unittest.TestCase):
    """Directory claims: one `[[owns]]` for a fixture or asset set that changes as a whole.

    Without them a set like the grid's 200 golden frames needs a claim per file, and a new fixture falls to whichever
    module holds the directory (or fails a `mixed` directory) until someone adds its claim. They are the one place a
    claim reaches files nobody has looked at, so how they combine with other claims and the refusals that keep them
    off code and specs are pinned.
    """

    FIXTURES = "crates/helm/tests/fixtures/"

    def test_the_fixture_passes_every_check(self):
        """Fixture premise: the directory claim alone is check-clean, so each fault injected below is the one seen."""
        self.assertEqual(check_errors(directory_claim_files()), "")

    def test_a_directory_claim_covers_every_file_under_it_including_new_ones(self):
        """Spec: every file under the claimed directory, at any depth and planned or tracked, belongs to the claimer
        as a claimed path; a sibling, or a directory that merely shares the name as a prefix, keeps its own owner."""
        mapping = mapping_of(directory_claim_files())
        for path in ("a.json", "sub/b.json", "sub/planned.json"):
            ownership = sf.owners_of(mapping, self.FIXTURES + path)
            self.assertEqual(ownership.owners, ["crates/proto"], path)
            self.assertTrue(ownership.claimed, path)
            self.assertIsNone(ownership.error, path)
        self.assertEqual(sf.owners_of(mapping, "crates/helm/tests/basic.rs").owners, ["crates/helm"])
        self.assertEqual(sf.owners_of(mapping, "crates/helm/tests/fixtures-old/x.json").owners, ["crates/helm"])

    def test_a_claim_inside_another_modules_claimed_directory_is_a_second_claimer(self):
        """A claim that silently overrode a directory claim would take files out of the set with nothing in the
        directory claimer's manifest saying so; counting it as a second claimer makes both manifests say it.

        Spec: an exact claim, or a deeper directory claim, by another module inside a claimed directory makes the
        files it covers claimed by both, valid only when each lists the other in `shared_with`; the error names the
        file or directory and, when the claim lacking `shared_with` is the outer directory's, that directory. Shared
        mutually, both own those files and the rest of the set keeps its one owner. A module's own exact claim inside
        its own directory claim is no second claimer.
        """
        def claim_inside(files, proto_shares: str, others_share: str) -> None:
            files["crates/ntfy/CONTRACT.md"] = files["crates/ntfy/CONTRACT.md"].replace(
                'reason = "moves to crates/ntfy later"',
                'reason = "moves to crates/ntfy later"'
                + owns(self.FIXTURES + "a.json", "one alert frame", others_share))
            files["crates/gui/CONTRACT.md"] = files["crates/gui/CONTRACT.md"].replace(
                'reason = "stays in crates/gui/src"',
                'reason = "stays in crates/gui/src"' + owns(self.FIXTURES + "sub/", "window frames", others_share))
            files["crates/proto/CONTRACT.md"] = files["crates/proto/CONTRACT.md"].replace(
                'reason = "golden frames proto replays"', 'reason = "golden frames proto replays"' + proto_shares)

        unshared = directory_claim_files()
        claim_inside(unshared, "", "")
        errors = check_errors(unshared)
        self.assertIn("crates/helm/tests/fixtures/a.json is claimed by crates/ntfy, crates/proto, but crates/ntfy does "
                      "not list crates/proto in shared_with", errors)
        self.assertIn("crates/helm/tests/fixtures/sub/ is claimed by crates/gui, crates/proto, but crates/gui does not "
                      "list crates/proto in shared_with", errors)

        one_sided = directory_claim_files()
        claim_inside(one_sided, "", '\nshared_with = ["crates/proto"]')
        self.assertIn("crates/helm/tests/fixtures/a.json is claimed by crates/ntfy, crates/proto, but crates/proto "
                      "does not list crates/ntfy in shared_with (its claim on crates/helm/tests/fixtures/)",
                      check_errors(one_sided))

        mutual = directory_claim_files()
        claim_inside(mutual, '\nshared_with = ["crates/ntfy", "crates/gui"]', '\nshared_with = ["crates/proto"]')
        mapping = mapping_of(mutual)
        self.assertEqual(sf.run_checks(mapping).errors, [])
        self.assertEqual(sf.owners_of(mapping, self.FIXTURES + "a.json").owners, ["crates/ntfy", "crates/proto"])
        self.assertEqual(sf.owners_of(mapping, self.FIXTURES + "sub/b.json").owners, ["crates/gui", "crates/proto"])
        self.assertEqual(sf.owners_of(mapping, self.FIXTURES + "other.json").owners, ["crates/proto"])

        own = directory_claim_files()
        own["crates/proto/CONTRACT.md"] = own["crates/proto/CONTRACT.md"].replace(
            'reason = "golden frames proto replays"',
            'reason = "golden frames proto replays"' + owns(self.FIXTURES + "a.json", "the same set"))
        self.assertEqual(check_errors(own), "")
        self.assertEqual(sf.owners_of(mapping_of(own), self.FIXTURES + "a.json").owners, ["crates/proto"])

    def test_a_directory_claim_claims_the_files_of_a_mixed_directory(self):
        """Spec: a file in a `mixed` directory is claimed when a directory claim covers it, so a new fixture there is
        no error; the same file without the directory claim is one (premise)."""
        mixed = 'summary = "The helm."\nmixed = ["crates/helm/tests/fixtures/sub"]'
        without = base_files()
        without["crates/helm/tests/fixtures/sub/b.json"] = "{}\n"
        without["crates/helm/CONTRACT.md"] = without["crates/helm/CONTRACT.md"].replace('summary = "The helm."', mixed)
        self.assertIn("crates/helm/tests/fixtures/sub/b.json: file in mixed directory", check_errors(without))
        files = directory_claim_files()
        files["crates/helm/CONTRACT.md"] = files["crates/helm/CONTRACT.md"].replace('summary = "The helm."', mixed)
        files[self.FIXTURES + "sub/new.json"] = "{}\n"
        self.assertEqual(check_errors(files), "")
        self.assertEqual(sf.owners_of(mapping_of(files), self.FIXTURES + "sub/new.json").owners, ["crates/proto"])

    def test_a_directory_claim_is_refused_where_it_would_take_a_module_or_names_nothing(self):
        """Ordinary code stays claimed file by file; a module's own directory is the code a claim can tell apart.

        Spec: a directory claim on a directory holding a module (its own or one below it), on the repository root, or
        on a directory with no tracked file is a check error.
        """
        cases = [
            ("crates/helm/", "[[owns]] directory crates/helm/ holds module crates/helm; a directory claim is for a "
                             "fixture or asset set"),
            ("crates/", "[[owns]] directory crates/ holds module crates/gui"),
            ("/", "[[owns]] path / claims the repository root"),
            ("crates/helm/gone/", "[[owns]] path crates/helm/gone/ is not an existing directory"),
        ]
        for path, expected in cases:
            with self.subTest(path):
                files = base_files()
                files["crates/proto/CONTRACT.md"] = files["crates/proto/CONTRACT.md"].replace(
                    'summary = "Wire."', 'summary = "Wire."' + owns(path, "x"))
                self.assertIn(expected, check_errors(files))

    def test_a_directory_claim_is_refused_over_code_or_specs(self):
        """Whether a directory is a fixture or asset set rests on review, but the files a claim must never swallow
        unseen can be told apart: code is claimed file by file, and spec files route by their module.

        Spec: a directory claim covering, at any depth, a Rust source file, a file named CONTRACT.md, INTERNALS.md or
        HISTORY.md, or a file inside a CONTRACT or INTERNALS parts directory is a check error naming that file; the
        root's product parts are refused although the root module is no module the module refusal counts.
        """
        cases = [
            ({"sub/gen.rs": "// generated\n"}, self.FIXTURES,
             "[[owns]] directory crates/helm/tests/fixtures/ holds Rust source crates/helm/tests/fixtures/sub/gen.rs; "
             "a directory claim is for a fixture or asset set, never code or specs"),
            ({"HISTORY.md": "# History\n"}, self.FIXTURES,
             "holds spec file crates/helm/tests/fixtures/HISTORY.md"),
            ({"sub/INTERNALS/a.md": "# Part\n"}, self.FIXTURES,
             "holds spec file crates/helm/tests/fixtures/sub/INTERNALS/a.md"),
            ({}, "CONTRACT/", "[[owns]] directory CONTRACT/ holds spec file CONTRACT/alerts.md"),
            ({}, "spec-lore/", "[[owns]] directory spec-lore/ holds spec file spec-lore/HISTORY.md"),
        ]
        for extra, path, expected in cases:
            with self.subTest(path=path, extra=list(extra)):
                files = directory_claim_files()
                files.update({self.FIXTURES + name: text for name, text in extra.items()})
                if path != self.FIXTURES:
                    files["crates/gui/CONTRACT.md"] = files["crates/gui/CONTRACT.md"].replace(
                        'reason = "stays in crates/gui/src"', 'reason = "stays in crates/gui/src"' + owns(path, "x"))
                self.assertIn(expected, check_errors(files))

    def test_one_directory_claimed_by_two_modules_must_be_shared_mutually(self):
        """Spec: like an exact claim, a directory two modules claim is valid only when each lists the other in
        `shared_with`. `check` reports it once, on the directory; a file under it carries the same error naming the
        file and the directory claim it came through, since the file is not what the manifest to fix names."""
        files = directory_claim_files()
        files["crates/gui/CONTRACT.md"] = files["crates/gui/CONTRACT.md"].replace(
            'reason = "stays in crates/gui/src"',
            'reason = "stays in crates/gui/src"' + owns(self.FIXTURES, "y", '\nshared_with = ["crates/proto"]'))
        one_sided = mapping_of(files)
        self.assertIn("crates/helm/tests/fixtures/ is claimed by crates/gui, crates/proto, but crates/proto does not "
                      "list crates/gui in shared_with", check_errors(files))
        self.assertEqual(
            sf.owners_of(one_sided, self.FIXTURES + "a.json").error,
            "crates/helm/tests/fixtures/a.json is claimed by crates/gui, crates/proto, but crates/proto does not list "
            "crates/gui in shared_with (its claim on crates/helm/tests/fixtures/)")
        files["crates/proto/CONTRACT.md"] = files["crates/proto/CONTRACT.md"].replace(
            'reason = "golden frames proto replays"',
            'reason = "golden frames proto replays"\nshared_with = ["crates/gui"]')
        self.assertEqual(check_errors(files), "")
        self.assertEqual(
            sorted(sf.owners_of(mapping_of(files), self.FIXTURES + "a.json").owners), ["crates/gui", "crates/proto"])

    def test_a_directory_claim_matches_whatever_trailing_slashes_it_was_written_with(self):
        """Spec: `dir//` is the same claim as `dir/`, so a stray slash neither drops the claim nor fails a check."""
        files = directory_claim_files()
        files["crates/proto/CONTRACT.md"] = files["crates/proto/CONTRACT.md"].replace(
            f'path = "{self.FIXTURES}"', f'path = "{self.FIXTURES}/"')
        self.assertEqual(check_errors(files), "")
        self.assertEqual(sf.owners_of(mapping_of(files), self.FIXTURES + "a.json").owners, ["crates/proto"])

    def test_a_bookkeeping_mark_under_a_claimed_directory_belongs_to_the_claimer(self):
        """A mark lightens routing only for its own module's paths, and a directory claim decides whose those are.

        Spec: a directory bookkeeping mark inside a claimed directory is valid in the claimer's manifest and an error,
        naming the claim, in the manifest of the module whose directory holds it.
        """
        mark = '\n\n[[bookkeeping]]\npath = "crates/helm/tests/fixtures/sub/"\nreason = "a list a script writes"'
        files = directory_claim_files()
        claimer = dict(files)
        claimer["crates/proto/CONTRACT.md"] = files["crates/proto/CONTRACT.md"].replace(
            'reason = "golden frames proto replays"', 'reason = "golden frames proto replays"' + mark)
        self.assertEqual(check_errors(claimer), "")
        holder = dict(files)
        holder["crates/helm/CONTRACT.md"] = files["crates/helm/CONTRACT.md"].replace(
            'exports = ["crates/helm/store"]', 'exports = ["crates/helm/store"]' + mark)
        self.assertIn(
            "[[bookkeeping]] path crates/helm/tests/fixtures/sub/ falls to the directory claim of crates/proto, "
            "not crates/helm", check_errors(holder))

    def test_a_file_under_a_directory_claim_routes_like_a_claimed_file(self):
        """Spec: the claimer is the owner and the path is listed as claimed, so the INTERNALS of the module whose
        directory physically holds it is listed too (step 10)."""
        path = self.FIXTURES + "sub/b.json"
        resolution = sf.resolve(mapping_of(directory_claim_files()), [path])
        self.assertEqual(resolution.owners, ["crates/proto"])
        self.assertEqual(resolution.claimed, [path])
        self.assertIn("physical location of claimed", entry(resolution, "crates/helm/INTERNALS.md").reason)


# ---------------------------------------------------------------------------------------------------------------------
# Resolution
# ---------------------------------------------------------------------------------------------------------------------


class ResolutionTest(unittest.TestCase):
    """The reading list: order, tiers, de-duplication and every source of entries in the numbered steps of the module
    docstring."""

    def setUp(self):
        self.mapping = mapping_of(base_files())

    def resolve(self, *paths, lines=None):
        return sf.finish(self.mapping, sf.resolve(self.mapping, list(paths), lines))

    def test_order_and_tiers_for_a_module_file(self):
        """The canonical case: root files in full, then the owner, its dependency's CONTRACT only, parts and shared.

        Spec: steps 1, 3, 4 and 5 in that order; the root CONTRACT index is never listed; a dependency's INTERNALS
        never is either.
        """
        result = self.resolve("crates/helm/src/lib.rs")
        self.assertEqual(result.errors, [])
        self.assertEqual(paths_of(result, sf.FULL), [])
        self.assertEqual([e.path for e in result.entries if e.every_shard], ["INTERNALS.md", "CONTRACT/global.md"])
        self.assertEqual(paths_of(result, sf.SUMMARY), [
            "INTERNALS.md", "CONTRACT/global.md", "crates/helm/CONTRACT.md", "crates/helm/INTERNALS.md",
            "SHARED/bundle.md",
        ])
        self.assertEqual(paths_of(result, sf.INDEX), ["crates/proto/CONTRACT.md", "CONTRACT/sessions.md"])
        self.assertNotIn("crates/proto/INTERNALS.md", paths_of(result))
        self.assertNotIn("CONTRACT/index.md", paths_of(result))
        self.assertEqual(entry(result, "crates/proto/CONTRACT.md").reason, "dependency of crates/helm")

    def test_ancestors_without_the_root_contract(self):
        """Working on internals means honoring the public contracts above; the root CONTRACT is the whole product."""
        result = self.resolve("crates/helm/store/db.rs")
        listed = [e.path for e in result.entries if e.tier == sf.SUMMARY and not e.every_shard]
        self.assertEqual(listed[:4], [
            "crates/helm/INTERNALS.md", "crates/helm/CONTRACT.md", "crates/helm/store/CONTRACT.md",
            "crates/helm/store/INTERNALS.md",
        ])
        self.assertEqual(entry(result, "crates/helm/INTERNALS.md").reason, "ancestor of crates/helm/store")
        self.assertFalse([p for p in paths_of(result) if p.startswith("CONTRACT/") and p != "CONTRACT/global.md"])

    def test_each_file_is_listed_once_with_its_first_reason(self):
        """Two paths sharing modules must not double-count sizes; the first (most specific step) listing wins."""
        result = self.resolve("crates/helm/src/lib.rs", "crates/helm/store/db.rs")
        listed = paths_of(result)
        self.assertEqual(len(listed), len(set(listed)))
        self.assertEqual(entry(result, "crates/helm/CONTRACT.md").reason, "owner")

    def test_an_owner_is_labelled_owner_even_when_another_owner_depends_on_it(self):
        """An owner's rules bind the change directly; calling them a dependency's contract understates that.

        Spec: a module that is both an owner and a dependency (or ancestor) of another owner is listed
        with reason "owner"; the other reasons stay available as `also` (JSON `also_reasons`).
        """
        result = self.resolve("crates/helm/src/lib.rs", "crates/proto/src/lib.rs")
        proto = entry(result, "crates/proto/CONTRACT.md")
        self.assertEqual(proto.reason, "owner")
        # The proto path also fires the wire-format trigger, which opens the same CONTRACT: a second alternate.
        self.assertEqual(proto.also[0], "dependency of crates/helm")
        self.assertTrue(proto.also[1].startswith("trigger wire-format"), proto.also)
        json_entry = sf.resolution_json(result)["entries"][paths_of(result).index("crates/proto/CONTRACT.md")]
        self.assertEqual(json_entry["also_reasons"], proto.also)
        nested = self.resolve("crates/helm/store/db.rs", "crates/helm/src/lib.rs")
        self.assertEqual(entry(nested, "crates/helm/CONTRACT.md").reason, "owner")
        self.assertEqual(entry(nested, "crates/helm/CONTRACT.md").also, ["ancestor of crates/helm/store"])

    def test_triggers_fire_by_path_and_by_diff_content(self):
        """Concerns like wire formats cut across modules; triggers route them by path or by changed text.

        Spec: a path pattern with ** fires on a matching input; a content regex fires only in diff mode, on a
        changed line; the trigger's name and question are the reason.
        """
        by_path = self.resolve("crates/proto/src/frame/codec.rs")
        self.assertIn("CONTRACT/sessions.md", paths_of(by_path))
        self.assertTrue(entry(by_path, "CONTRACT/sessions.md").reason.startswith("trigger wire-format: Does this"))
        without_diff = self.resolve("crates/gui/src/main.rs")
        self.assertNotIn("crates/proto/CONTRACT.md", paths_of(without_diff))
        with_diff = self.resolve(
            "crates/gui/src/main.rs", lines={"crates/gui/src/main.rs": ["#[derive(Debug, Serialize)]"]}
        )
        self.assertEqual(entry(with_diff, "crates/proto/CONTRACT.md").reason.split(":")[0], "trigger wire-format")
        unrelated = self.resolve("crates/gui/src/main.rs", lines={"crates/gui/src/main.rs": ["let x = 1;"]})
        self.assertNotIn("crates/proto/CONTRACT.md", paths_of(unrelated))

    def test_glob_segments(self):
        """`*` stays within a segment and `**` crosses them; fnmatch's `*` would cross `/` and over-fire."""
        self.assertTrue(sf.glob_regex("crates/*/src/**").match("crates/a/src/x/y.rs"))
        self.assertFalse(sf.glob_regex("crates/*.rs").match("crates/a/b.rs"))
        self.assertTrue(sf.glob_regex("**/Cargo.toml").match("Cargo.toml"))

    def test_blast_radius_of_a_changed_contract_part_and_shared_contract(self):
        """A changed promise must reach everyone relying on it: dependents, implementers, docs pages, participants."""
        contract = self.resolve("crates/proto/CONTRACT.md")
        self.assertEqual(entry(contract, "crates/helm/CONTRACT.md").reason, "depends on changed crates/proto")
        self.assertNotIn("crates/helm/INTERNALS.md", paths_of(contract))
        part = self.resolve("CONTRACT/sessions.md")
        self.assertEqual(entry(part, "crates/helm/CONTRACT.md").reason, "implements changed part sessions")
        self.assertEqual(entry(part, "website/docs/sessions.mdx").tier, sf.DOCS)
        shared = self.resolve("SHARED/bundle.md")
        self.assertEqual(entry(shared, "crates/gui/CONTRACT.md").reason, "participant of changed SHARED/bundle.md")
        self.assertIn("crates/helm/CONTRACT.md", paths_of(shared))

    def test_a_changed_part_or_shared_contract_is_on_its_own_list(self):
        """The contract being changed must be read and counted, though no owner's listing would include it.

        Spec: a changed root part or SHARED file is listed itself (summary tier, reason "changed") ahead of the
        modules it affects; the root CONTRACT as a whole still is not.
        """
        part = self.resolve("CONTRACT/sessions.md")
        self.assertEqual(entry(part, "CONTRACT/sessions.md").reason, "changed")
        self.assertEqual(entry(part, "CONTRACT/sessions.md").tier, sf.SUMMARY)
        self.assertNotIn("CONTRACT/alerts.md", paths_of(part))
        shared = self.resolve("SHARED/bundle.md")
        self.assertEqual(entry(shared, "SHARED/bundle.md").reason, "changed")
        self.assertGreater(shared.must_read_bytes(), sum(e.bytes for e in shared.entries if e.tier == sf.FULL))

    def test_module_mode_legacy_specs_bind_the_module_and_everything_below_it(self):
        """A binding legacy spec reaches child modules too, and the table, not a hardcoded name, decides it."""
        files = base_files()
        files["crates/terminal-host/wire/CONTRACT.md"] = spec("Wire", None, 'summary = "Host wire."')
        files["crates/terminal-host/wire/INTERNALS.md"] = spec("Wire internals")
        mapping = mapping_of(files)
        child = sf.resolve(mapping, ["crates/terminal-host/wire/frame.rs"])
        self.assertEqual(child.owners, ["crates/terminal-host/wire"])
        self.assertIn("crates/terminal-host/SPEC.md", paths_of(child, sf.LEGACY))
        files["crates/proto/SPEC.md"] = "# Proto legacy spec\n"
        table = dict(sf.NESTED_LEGACY_SPECS, **{"crates/proto/SPEC.md": ("crates/proto", "module")})
        with mock.patch.object(sf, "NESTED_LEGACY_SPECS", table):
            proto = sf.resolve(mapping_of(files), ["crates/proto/src/lib.rs"])
        self.assertIn("crates/proto/SPEC.md", paths_of(proto, sf.LEGACY))

    def test_a_legacy_spec_follows_its_module_in_for_any_reason(self):
        """The terminal host's spec binds whenever its module's contract is read, not only when it owns the path.

        Spec: if any spec file of the module at crates/terminal-host or below is listed, for whatever
        reason, its SPEC.md is listed in full in the legacy tier with that reason; otherwise it is not listed.
        """
        files = base_files()
        files["CONTRACT/index.md"] = files["CONTRACT/index.md"].replace(
            'open = ["crates/proto", "sessions"]', 'open = ["crates/proto", "sessions", "crates/terminal-host"]')
        mapping = mapping_of(files)
        by_trigger = sf.resolve(mapping, ["crates/proto/src/codec.rs"])
        self.assertIn("crates/terminal-host/CONTRACT.md", paths_of(by_trigger, sf.SUMMARY), "premise")
        legacy = entry(by_trigger, "crates/terminal-host/SPEC.md")
        self.assertEqual(legacy.tier, sf.LEGACY)
        self.assertTrue(legacy.reason.startswith("trigger wire-format: Does this change"), legacy.reason)

        files = base_files()
        files["crates/helm/CONTRACT.md"] = files["crates/helm/CONTRACT.md"].replace(
            'depends = ["crates/proto"]', 'depends = ["crates/proto", "crates/terminal-host"]')
        mapping = mapping_of(files)
        self.assertEqual(sf.run_checks(mapping).errors, [], "premise: the dependency is visible")
        by_dependency = sf.resolve(mapping, ["crates/helm/src/lib.rs"])
        legacy = entry(by_dependency, "crates/terminal-host/SPEC.md")
        self.assertEqual(legacy.tier, sf.LEGACY)
        self.assertTrue(legacy.reason.startswith("dependency of crates/helm (nested legacy spec"), legacy.reason)
        self.assertNotIn("crates/terminal-host/INTERNALS.md", paths_of(by_dependency))

        unrelated = sf.resolve(mapping_of(base_files()), ["crates/gui/src/main.rs"])
        self.assertNotIn("crates/terminal-host/SPEC.md", paths_of(unrelated))

        # The real AGENTS.md routes crates/terminal-host/ paths to the same file as a process instruction; the
        # binding must-read listing replaces that, so the file is listed once and counted in the legacy total. The
        # process reason it replaces used to vanish; every reason a file was listed for stays visible as `also`.
        files = base_files()
        files["AGENTS.md"] = "# Agents\n\n" + REAL_AGENTS_SECTION
        owned = sf.resolve(mapping_of(files), ["crates/terminal-host/src/lib.rs"])
        legacy = entry(owned, "crates/terminal-host/SPEC.md")
        self.assertEqual(legacy.tier, sf.LEGACY)
        self.assertEqual(paths_of(owned).count("crates/terminal-host/SPEC.md"), 1)
        self.assertTrue(legacy.reason.startswith("owner (nested legacy spec"), legacy.reason)
        self.assertEqual(legacy.also, ["process instructions for crates/terminal-host/"])

    def test_a_trigger_naming_a_contract_file_exactly_does_not_bind_the_legacy_spec(self):
        """The running-sessions trigger needs the terminal host's CONTRACT, not its 41 KB legacy spec, for every
        launch or installer change; terminal-host-wire changes do need the spec. The trigger's `open` says which.

        Spec: a spec file listed only through a trigger `open` entry naming that exact file binds no nested legacy
        spec; one also listed for any binding reason (a trigger opening the module, ownership) still binds it, with
        that reason, whichever listing came first.
        """
        exact = (
            '\n[[trigger]]\nname = "exact"\nquestion = "Exact?"\npaths = ["crates/gui/src/**", '
            '"crates/terminal-host/**"]\nopen = ["crates/terminal-host/CONTRACT.md"]\n'
        )
        module = '\n[[trigger]]\nname = "module"\nquestion = "Module?"\npaths = ["crates/gui/src/**"]\n' \
                 'open = ["crates/terminal-host"]\n'

        def resolve_with(*triggers, paths=("crates/gui/src/main.rs",)):
            files = base_files()
            files["CONTRACT/index.md"] = files["CONTRACT/index.md"].replace(
                "+++\n\n# Product", "".join(triggers) + "+++\n\n# Product")
            mapping = mapping_of(files)
            self.assertEqual(sf.run_checks(mapping).errors, [], "premise: the triggers are valid")
            # Without the legacy spec in the tree, every "not listed" assertion below would hold vacuously.
            self.assertIn("crates/terminal-host/SPEC.md", mapping.tree.paths, "premise: the legacy spec exists")
            return sf.resolve(mapping, list(paths))

        alone = resolve_with(exact)
        self.assertIn("crates/terminal-host/CONTRACT.md", paths_of(alone, sf.SUMMARY))
        self.assertNotIn("crates/terminal-host/SPEC.md", paths_of(alone))
        twice = resolve_with(exact, exact.replace('"exact"', '"exact2"'))
        self.assertEqual(len(entry(twice, "crates/terminal-host/CONTRACT.md").also), 1, "premise: listed twice")
        self.assertNotIn("crates/terminal-host/SPEC.md", paths_of(twice))
        # One trigger opening the file and the module gives one reason, binding through the module entry.
        self_both = resolve_with(exact.replace('open = ["crates/terminal-host/CONTRACT.md"]',
                                               'open = ["crates/terminal-host/CONTRACT.md", "crates/terminal-host"]'))
        self.assertIn("crates/terminal-host/SPEC.md", paths_of(self_both, sf.LEGACY))
        for order in ((exact, module), (module, exact)):
            with self.subTest(first=order[0].split('"')[1]):
                both = resolve_with(*order)
                legacy = entry(both, "crates/terminal-host/SPEC.md")
                self.assertEqual(legacy.tier, sf.LEGACY)
                self.assertTrue(legacy.reason.startswith("trigger module: Module?"), legacy.reason)
        owned = resolve_with(exact, paths=("crates/terminal-host/src/lib.rs",))
        self.assertTrue(entry(owned, "crates/terminal-host/SPEC.md").reason.startswith("owner (nested legacy spec"))

    def test_missing_declared_targets_are_warned_about(self):
        """A listing that silently skips unwritten parts and modules looks complete; resolution must say it is not.

        Spec: for every owner, each `implements` part and `depends`/`wire_depends` module that does not
        exist, and each fired trigger `open` target that does not exist, is one warning naming the declaring module
        and its manifest, deduplicated across paths; there are no errors for them. `--part` warns the same way for
        the part's implementers.
        """
        files = base_files()
        files["crates/helm/CONTRACT.md"] = files["crates/helm/CONTRACT.md"].replace(
            'depends = ["crates/proto"]', 'depends = ["crates/proto", "crates/ghost"]\nwire_depends = ["crates/far"]'
        ).replace('implements = ["sessions"]', 'implements = ["sessions", "restart"]')
        files["CONTRACT/index.md"] = files["CONTRACT/index.md"].replace(
            'open = ["crates/proto", "sessions"]', 'open = ["crates/proto", "sessions", "wire-format-part"]')
        mapping = mapping_of(files)
        result = sf.resolve(mapping, ["crates/helm/src/lib.rs", "crates/helm/src/ntfy2.rs", "crates/proto/src/a.rs"])
        self.assertEqual(result.errors, [])
        self.assertEqual(result.warnings, [
            "root (CONTRACT/index.md) trigger wire-format opens 'wire-format-part', which is no module, part or spec "
            "file; nothing is listed for it",
            "crates/helm (crates/helm/CONTRACT.md) implements part 'restart', which does not exist; its rules are not "
            "listed",
            "crates/helm (crates/helm/CONTRACT.md) depends names crates/ghost, which is not a module; its CONTRACT is "
            "not listed",
            "crates/helm (crates/helm/CONTRACT.md) wire_depends names crates/far, which is not a module; its CONTRACT "
            "is not listed",
        ])
        part = sf.resolve_part(mapping, "sessions")
        self.assertEqual(len(part.warnings), 3)
        self.assertTrue(all(w.startswith("crates/helm (") for w in part.warnings), part.warnings)
        clean = sf.resolve(mapping_of(base_files()), ["crates/helm/src/lib.rs"])
        self.assertEqual(clean.warnings, [])
        # The root's own declarations are named "root", not a bare ".", which reads like a stray character.
        files = base_files()
        files["CONTRACT/index.md"] = files["CONTRACT/index.md"].replace(
            'summary = "Farhelm."', 'summary = "Farhelm."\nimplements = ["nope"]')
        root = sf.resolve(mapping_of(files), ["README.md"])
        self.assertEqual(root.owners, ["."])
        self.assertEqual(root.warnings, [
            "root (CONTRACT/index.md) implements part 'nope', which does not exist; its rules are not listed"])

    def test_a_docs_page_routes_to_the_parts_it_documents(self):
        """Editing a docs page must be checked against the promises it describes, not only the website's rules.

        Spec: an input that is a mapped page, or lies under a mapped page directory (planned pages
        included), lists each mapped root part at summary level with reason "docs page documents this part".
        """
        page = self.resolve("website/docs/sessions.mdx")
        self.assertEqual(page.owners, ["website"])
        self.assertEqual(entry(page, "CONTRACT/sessions.md").reason, "docs page documents this part")
        self.assertEqual(entry(page, "CONTRACT/sessions.md").tier, sf.SUMMARY)
        files = base_files()
        files["website/CONTRACT.md"] = files["website/CONTRACT.md"].replace(
            'parts = ["sessions"]\n',
            'parts = ["sessions"]\n\n[[docs]]\npage = "website/docs/alerts/"\nparts = ["alerts", "sessions"]\n',
        )
        files["website/docs/alerts/index.mdx"] = "# Alerts\n"
        mapping = mapping_of(files)
        self.assertEqual(sf.run_checks(mapping).errors, [], "premise: the directory mapping is valid")
        under = sf.resolve(mapping, ["website/docs/alerts/quiet-hours.mdx"])
        self.assertEqual([e.path for e in under.entries if e.reason == "docs page documents this part"],
                         ["CONTRACT/alerts.md", "CONTRACT/sessions.md"])
        unmapped = sf.resolve(mapping, ["website/docs/other.mdx", "website/docs/alerts-old.mdx"])
        self.assertFalse([e for e in unmapped.entries if e.reason == "docs page documents this part"])

    def test_process_instructions_and_nested_legacy_specs(self):
        """Process files come from AGENTS.md and the legacy-spec table; terminal-host's spec is binding in full."""
        result = self.resolve("scripts/tool.py", "crates/helm/tests/basic.rs", "deflake/run.py",
                              "crates/terminal-host/src/lib.rs", "releasing/changelog.d/x.md")
        self.assertEqual(paths_of(result, sf.PROCESS), [".agents/validation.md", "deflake/SPEC.md"])
        self.assertEqual(entry(result, ".agents/validation.md").reason, "process instructions for scripts/")
        self.assertEqual(entry(result, "deflake/SPEC.md").reason, "process spec for deflake/")
        self.assertIn("crates/terminal-host/SPEC.md", paths_of(result, sf.LEGACY))
        self.assertNotIn("releasing/AGENTS.md", paths_of(result), "the except-parenthetical excludes changelog.d")
        tests_only = self.resolve("crates/helm/tests/basic.rs")
        self.assertEqual(entry(tests_only, ".agents/validation.md").reason, "process instructions for any test")

    def test_history_is_listed_separately_and_not_counted(self):
        """History is for changing rules, not following them: its own section, outside the must-read total."""
        result = self.resolve("crates/helm/src/lib.rs")
        self.assertEqual(paths_of(result, sf.HISTORY), ["spec-lore/HISTORY.md", "spec-lore/crates/helm/HISTORY.md"])
        counted = sum(e.must_read_bytes() for e in result.entries if e.tier == sf.HISTORY)
        self.assertEqual(counted, 0)

    def test_a_claimed_file_also_routes_to_its_physical_ancestors_internals(self):
        """Code that lives in the helm follows the helm's internal rules even while another module owns it."""
        result = self.resolve("crates/helm/src/ntfy.rs")
        self.assertEqual(result.owners, ["crates/ntfy"])
        self.assertEqual(result.claimed, ["crates/helm/src/ntfy.rs"])
        self.assertEqual(entry(result, "crates/helm/INTERNALS.md").reason,
                         "physical location of claimed crates/helm/src/ntfy.rs")
        self.assertNotIn("crates/helm/CONTRACT.md", paths_of(result))

    def test_invalid_paths_are_errors_but_the_rest_still_resolves(self):
        """An unowned path fails the run without hiding what the other paths need."""
        files = base_files()
        mapping = mapping_of(files)
        result = sf.resolve(mapping, ["crates/gui/src/new.rs", "crates/helm/src/lib.rs"])
        self.assertEqual(len(result.errors), 1)
        self.assertIn("crates/gui/src/new.rs", result.errors[0])
        self.assertIn("crates/helm/CONTRACT.md", paths_of(result))

    def test_tiers_count_summaries_and_over_the_target_the_warning_names_the_culprit(self):
        """The must-read total is what a reviewer must read; past one reviewer's target the tool must say who is too
        big, and must not offer to read less: a search fallback in this warning is what made reviewers skim.

        Spec: the full tier counts whole files, other spec files count only their Summary section; over the target the
        listing is sharded and a warning names the module contributing most and the largest files, with no fallback.
        """
        result = self.resolve("crates/helm/src/lib.rs")
        helm = entry(result, "crates/helm/CONTRACT.md")
        self.assertLess(helm.summary_bytes, helm.bytes)
        full = sum(e.bytes for e in result.entries if e.tier == sf.FULL)
        summaries = sum(e.summary_bytes for e in result.entries if e.tier == sf.SUMMARY)
        indexed = sum(e.index_bytes for e in result.entries if e.tier == sf.INDEX)
        self.assertEqual(result.must_read_bytes(), full + summaries + indexed)
        self.assertEqual(result.warnings, [])

        files = base_files()
        # Give crates/proto many rules so its INDEX-tier title list alone overflows the shard target.
        many_rules = {f"R-5P{i:03d}": "Frames are length prefixed." for i in range(900)}
        titles = {rid: "x" * 300 for rid in many_rules}
        proto_lines = [
            "+++", 'summary = "Wire."', "+++", "", "# Proto", "", "## Summary", "",
            *[f"- {rid}: {txt}" for rid, txt in many_rules.items()], "", "## Rules", "",
        ]
        for rid, title in titles.items():
            proto_lines += [f"### {rid}: {title}", "", "Detail.", "", "enforced_by: review", ""]
        files["crates/proto/CONTRACT.md"] = "\n".join(proto_lines)
        mapping = mapping_of(files)
        result = sf.finish(mapping, sf.resolve(mapping, ["crates/helm/src/lib.rs"]))
        self.assertGreater(len(result.shards), 1, "premise: over the target, the listing is sharded")
        size = [w for w in result.warnings if w.startswith("must-read total")]
        self.assertEqual(len(size), 1, result.warnings)
        self.assertIn(f"over one reviewer's target of {sf.kb(result.shard_target_bytes)}", size[0])
        self.assertIn(f"split into {len(result.shards)} shards", size[0])
        self.assertIn("largest contributors: crates/helm (", size[0])
        # The dependency is the oversized module; naming only its dependent would point at the wrong fix.
        self.assertIn("largest files: crates/proto/CONTRACT.md (", size[0])
        self.assertIn("module crates/proto)", size[0])
        self.assertIn("1 dependencies", size[0])
        for word in ("fallback", "search", "grep"):
            self.assertNotIn(word, size[0].lower())

    def test_an_index_file_is_not_listed_under_details(self):
        """DETAILS lists rule sections to read on demand; a CONTRACT/index.md has none, so it must not appear there."""
        files = base_files()
        manifest = files.pop("crates/proto/CONTRACT.md").split("# Proto")
        files["crates/proto/CONTRACT/index.md"] = manifest[0] + "# Proto\n\nIntro.\n"
        files["crates/proto/CONTRACT/frames.md"] = spec("Frames", {"R-5PR0T": "Frames are length prefixed."})
        mapping = mapping_of(files)
        result = sf.resolve(mapping, ["crates/proto/src/lib.rs"])
        self.assertIn("crates/proto/CONTRACT/index.md", paths_of(result, sf.SUMMARY), "premise: the index is listed")
        out = io.StringIO()
        sf.render(result, out)
        details = out.getvalue().split("DETAILS:")[1].split("HISTORY:")[0]
        self.assertIn("crates/proto/CONTRACT/frames.md", details)
        self.assertNotIn("index.md", details)

    def test_human_output_shape(self):
        """The listing agents read: tier headings, sizes, details, history and the total line.

        Spec: every must-read heading says "in full" (summaries included: the whole `## Summary` section), DETAILS asks
        for the detail of every rule the change plausibly touches, and nothing invites a search instead of reading
        (a listing that did, with "grep the rule ID", is what reviewers skimmed by); the total names one reviewer's
        target; a listing within it has no SHARDS block.
        """
        out = io.StringIO()
        sf.render(self.resolve("crates/helm/src/lib.rs"), out)
        text = out.getvalue()
        self.assertTrue(text.startswith("spec-for: 1 path -> modules crates/helm\n"), text)
        for heading in (
            "MUST READ IN FULL: SUMMARIES (the whole `## Summary` section of each)",
            "MUST SCAN IN FULL: RULE INDEX (rule IDs and titles; `--index` prints inline, `expand` opens matches)",
            "DETAILS: read the detail section of every rule your change plausibly touches", "HISTORY:",
            "TOTAL MUST-READ SPECS", "(one reviewer's target, 175.8 KB (about 45,000 tokens), applies to "
            "this total only)", "TOTAL NESTED LEGACY SPECS", "TOTAL PROCESS", "TOTAL ALL-IN",
        ):
            self.assertIn(heading, text)
        self.assertRegex(text, r"crates/helm/CONTRACT.md +owner +\d+\.\d KB of \d+\.\d KB")
        self.assertNotIn("grep", text)
        self.assertNotIn("SHARDS", text)

    def test_the_listing_shows_every_reason_for_a_file(self):
        """A file listed as an owner and as a trigger target binds the change both ways; showing only the first
        reason hid the trigger's question from the human reader.

        Spec: the entry's line keeps its first reason; the other reasons follow in order, each on an indented `also:`
        line of its own (joined on one line, a few trigger questions made the listing far wider than the capped
        reason column); JSON carries the same list as `also_reasons`.
        """
        result = self.resolve("crates/proto/src/lib.rs", "crates/helm/src/lib.rs")
        proto = entry(result, "crates/proto/CONTRACT.md")
        self.assertEqual(proto.reason, "owner")
        self.assertEqual(len(proto.also), 2, "premise: two more reasons, a dependency and a trigger")
        self.assertTrue(proto.also[1].startswith("trigger wire-format"), "premise: the trigger is one of them")
        out = io.StringIO()
        sf.render(result, out)
        lines = out.getvalue().split("\n")
        index = next(i for i, line in enumerate(lines) if line.lstrip().startswith("crates/proto/CONTRACT.md "))
        self.assertRegex(lines[index], r"crates/proto/CONTRACT.md +owner +\d")
        self.assertEqual(lines[index + 1:index + 3], [f"    also: {reason}" for reason in proto.also])
        self.assertNotIn("also:", lines[index - 1] + lines[index + 3], "only entries with alternates get the lines")
        json_entry = sf.resolution_json(result)["entries"][paths_of(result).index("crates/proto/CONTRACT.md")]
        self.assertEqual(json_entry["also_reasons"], proto.also)

    def test_a_long_reason_overflows_instead_of_widening_the_listing(self):
        """A trigger's reason carries its whole question; padding every line to it made the real listing about 250
        columns wide.

        Spec: the reason column is padded to at most REASON_COLUMN_CAP characters; a longer label overflows on its
        own line, still separated from its size, and every other line keeps the capped width.
        """
        files = base_files()
        question = "Does this change what an older component sees on the wire? " * 4
        files["CONTRACT/index.md"] = files["CONTRACT/index.md"].replace(
            "Does this change what an older component sees on the wire?", question.strip())
        mapping = mapping_of(files)
        result = sf.finish(mapping, sf.resolve(mapping, ["crates/proto/src/lib.rs"]))
        long_label = entry(result, "CONTRACT/sessions.md").reason
        self.assertGreater(len(long_label), sf.REASON_COLUMN_CAP, "premise: a label past the cap")
        out = io.StringIO()
        sf.render(result, out)
        width = max(len(e.path) for e in result.entries) + 2
        limit = 2 + max(width, 38) + sf.REASON_COLUMN_CAP + 2 + 18
        rows = [line for line in out.getvalue().split("\n") if line.startswith("  ") and line.endswith(" KB")]
        overflowing = [line for line in rows if long_label in line]
        self.assertEqual(len(overflowing), 1)
        self.assertRegex(overflowing[0], re.escape(long_label) + r"  +\d+\.\d KB of \d+\.\d KB$")
        for line in rows:
            if line not in overflowing:
                self.assertLessEqual(len(line), limit, line)

    def test_a_diff_keeps_the_base_mappings_other_reasons_as_alternates(self):
        """When base and head both list a file, the head entry wins; the reason only the base gave (here a dependency
        the change removes) used to vanish from every output.

        Spec: `merge_base` adds each base reason the kept head entry lacks to its alternates, marked "(base
        mapping)", and adds nothing when both sides agree.
        """
        paths = ["crates/helm/src/lib.rs", "crates/proto/src/lib.rs"]
        base = sf.resolve(self.mapping, paths)
        files = base_files()
        files["crates/helm/CONTRACT.md"] = files["crates/helm/CONTRACT.md"].replace('depends = ["crates/proto"]\n', "")
        head = sf.resolve(mapping_of(files), paths)
        self.assertNotIn("dependency of crates/helm", entry(head, "crates/proto/CONTRACT.md").also, "premise")
        merged = sf.merge_base(head, base)
        proto = entry(merged, "crates/proto/CONTRACT.md")
        self.assertEqual(proto.reason, "owner")
        self.assertIn("dependency of crates/helm (base mapping)", proto.also)
        same = sf.merge_base(head, sf.resolve(mapping_of(files), paths))
        self.assertEqual(entry(same, "crates/proto/CONTRACT.md").also, entry(head, "crates/proto/CONTRACT.md").also)

    def test_a_diff_marks_every_base_only_reason_and_loses_none(self):
        """Two merge paths broke the "(base mapping)" marking and the every-reason promise: an entry only the base
        listed printed its alternates unmarked, as if the head gave them, and a base legacy listing that replaced a
        head process listing dropped the head's reasons entirely.

        Spec: a base-only entry is `mapping="base"` and marks each alternate; a base legacy entry replacing a head
        process entry keeps its own reason (marked through `mapping`), marks its alternates unless head gave them
        too, and then lists the head entry's reasons unmarked; the human listing prints each with its marking.
        """
        def resolution(*entries):
            return sf.Resolution([], [], [], list(entries), [], [], [])

        head = resolution(
            sf.Entry("deflake/SPEC.md", "process instructions for deflake/", sf.PROCESS, 10, 10, also=["shared"]),
        )
        base = resolution(
            sf.Entry("deflake/SPEC.md", "nested legacy spec of deflake", sf.LEGACY, 10, 10, also=["shared", "b2"]),
            sf.Entry("crates/gone/CONTRACT.md", "owner", sf.SUMMARY, 10, 5, also=["dependency of crates/helm"]),
        )
        merged = sf.merge_base(head, base)
        legacy = entry(merged, "deflake/SPEC.md")
        self.assertEqual((legacy.tier, legacy.mapping, legacy.reason),
                         (sf.LEGACY, "base", "nested legacy spec of deflake"))
        self.assertEqual(legacy.also, ["b2 (base mapping)", "process instructions for deflake/", "shared"])
        gone = entry(merged, "crates/gone/CONTRACT.md")
        self.assertEqual((gone.mapping, gone.also), ("base", ["dependency of crates/helm (base mapping)"]))
        out = io.StringIO()
        sf.render(merged, out)
        text = out.getvalue()
        self.assertRegex(text, r"crates/gone/CONTRACT.md +owner \(base mapping\)")
        self.assertIn("\n    also: dependency of crates/helm (base mapping)\n", text)
        self.assertIn("\n    also: process instructions for deflake/\n", text)

    def test_process_instructions_are_labelled_as_process_not_must_read(self):
        """Instruction files are read when the change is about that process; the output must not call them must-read.

        Spec: the section header names AGENTS.md "Instructions by path" and says when to read them; no
        process line says "read in full"; the totals are unchanged.
        """
        out = io.StringIO()
        result = self.resolve("scripts/tool.py")
        sf.render(result, out)
        text = out.getvalue()
        self.assertIn('PROCESS INSTRUCTIONS (AGENTS.md "Instructions by path"): read when the change is about that '
                      "process", text)
        self.assertNotIn("read in full", text.split("PROCESS INSTRUCTIONS")[1])
        self.assertRegex(text, r"\.agents/validation\.md +process instructions for scripts/")
        self.assertIn(f"TOTAL PROCESS {sf.kb(result.tier_bytes(sf.PROCESS))}", text)

    def test_totals_are_split_and_the_shard_target_counts_specs_only(self):
        """Legacy specs and instruction files are read whole but are not the module tree's to shrink.

        Spec: the spec must-read total (root files in full plus summaries), the legacy total and the
        PROCESS total are separate, the all-in total is their sum, and only the spec total meets the shard target.
        """
        files = base_files()
        target = sf.SHARD_TARGET_TOKENS * sf.BYTES_PER_TOKEN
        files["crates/terminal-host/SPEC.md"] = "# Terminal host\n\n" + "t" * target
        mapping = mapping_of(files)
        result = sf.finish(mapping, sf.resolve(mapping, ["crates/terminal-host/src/lib.rs", "scripts/x.py"]))
        legacy = entry(result, "crates/terminal-host/SPEC.md")
        process = entry(result, ".agents/validation.md")
        self.assertEqual((legacy.tier, process.tier), (sf.LEGACY, sf.PROCESS))
        self.assertEqual(result.tier_bytes(sf.LEGACY), legacy.bytes)
        self.assertEqual(result.tier_bytes(sf.PROCESS), process.bytes)
        self.assertLess(result.must_read_bytes(), target)
        self.assertEqual(result.all_in_bytes(), result.must_read_bytes() + legacy.bytes + process.bytes)
        self.assertEqual(result.warnings, [], "a huge legacy spec alone must not trip the shard target")
        self.assertEqual(len(result.shards), 1, "nor split the listing")
        data = sf.resolution_json(result)
        self.assertEqual(
            (data["legacy_bytes"], data["process_bytes"], data["all_in_bytes"], data["shard_target_applies_to"]),
            (legacy.bytes, process.bytes, result.all_in_bytes(), "must_read_bytes"),
        )
        out = io.StringIO()
        sf.render(result, out)
        self.assertIn(f"TOTAL ALL-IN {sf.kb(result.all_in_bytes())}", out.getvalue())


class BookkeepingTest(unittest.TestCase):
    """Bookkeeping marks ("Bookkeeping paths" in the module docstring): a marked path routes only to its owner's own
    spec files.

    Marks exist because a generated list or a changelog fragment used to pull in its owner's whole dependency, part and
    trigger fan-out, tens of KB of must-read nobody needed. The risk runs the other way too: a mark that dropped more
    than it should, or lightened an ordinary file, would hide binding rules. So each test pins what a marked path
    drops and what it, and every unmarked path beside it, keeps.
    """

    def setUp(self):
        self.mapping = mapping_of(bookkeeping_files())

    def resolve(self, *paths, lines=None):
        return sf.resolve(self.mapping, list(paths), lines)

    def test_the_marked_fixture_passes_every_check(self):
        """The fixture's marks are valid ones, so the routing tests below are not testing a broken manifest."""
        self.assertEqual(check_errors(bookkeeping_files()), "")

    def test_a_marked_file_lists_only_its_owners_own_files_and_process_instructions(self):
        """The point of a mark: none of the owner's dependencies, parts or SHARED contracts are listed for it.

        Spec: a path every owner marks gets steps 1, 3, 8 and 9 only (root files, the owner's CONTRACT and
        INTERNALS, process instructions, history), and a note naming the path, its owner and the mark's reason.
        """
        full = self.resolve("crates/helm/src/lib.rs")
        for path in ("crates/proto/CONTRACT.md", "CONTRACT/sessions.md", "SHARED/bundle.md"):
            self.assertIn(path, paths_of(full), "premise: an ordinary helm file routes to its fan-out")
        result = self.resolve("crates/helm/tests/timings.txt")
        self.assertEqual(result.errors, [])
        self.assertEqual(result.owners, ["crates/helm"])
        self.assertEqual(paths_of(result, sf.FULL), [])
        self.assertEqual([e.path for e in result.entries if e.every_shard], ["INTERNALS.md", "CONTRACT/global.md"])
        self.assertEqual(
            [e.path for e in result.entries if e.tier == sf.SUMMARY and not e.every_shard],
            ["crates/helm/CONTRACT.md", "crates/helm/INTERNALS.md"],
        )
        self.assertEqual(paths_of(result, sf.INDEX), [])
        self.assertEqual(paths_of(result, sf.PROCESS), [".agents/validation.md"])
        self.assertEqual(paths_of(result, sf.HISTORY), ["spec-lore/HISTORY.md", "spec-lore/crates/helm/HISTORY.md"])
        self.assertEqual(len(result.notes), 1)
        self.assertTrue(
            result.notes[0].startswith("crates/helm/tests/timings.txt is bookkeeping in crates/helm (a list a script"),
            result.notes,
        )

    def test_a_marked_file_keeps_its_owners_ancestors(self):
        """A child module's file still answers to the contracts above it, marked or not.

        Spec: step 2 (ancestors' INTERNALS and CONTRACT) applies to a marked path's owner.
        """
        result = self.resolve("crates/helm/store/schema.lock")
        self.assertEqual([e.path for e in result.entries if e.tier == sf.SUMMARY and not e.every_shard], [
            "crates/helm/INTERNALS.md", "crates/helm/CONTRACT.md", "crates/helm/store/CONTRACT.md",
            "crates/helm/store/INTERNALS.md",
        ])

    def test_a_marked_path_fires_no_trigger_by_path_or_by_its_changed_lines(self):
        """A fragment that merely mentions a watched name must not pull in that concern's contracts.

        Spec: trigger paths are matched against unmarked inputs only, and content regexes against lines keyed to an
        unmarked file or to no file (lines git could not attribute still fire, erring toward more routing).
        """
        self.assertIn("CONTRACT/sessions.md", paths_of(self.resolve("crates/proto/src/lib.rs")), "premise")
        self.assertNotIn("CONTRACT/sessions.md", paths_of(self.resolve("crates/proto/src/gen.txt")))
        line = ["#[derive(Debug, Serialize)]"]
        note = "crates/helm/fragments/one.md"
        self.assertNotIn("crates/proto/CONTRACT.md", paths_of(self.resolve(note, lines={note: line})))
        beside = self.resolve(note, "crates/gui/src/main.rs", lines={note: line, "crates/gui/src/main.rs": ["x"]})
        self.assertNotIn("crates/proto/CONTRACT.md", paths_of(beside))
        self.assertIn("crates/proto/CONTRACT.md", paths_of(self.resolve(note, lines={None: line})))
        unmarked = self.resolve(note, "crates/gui/src/main.rs", lines={"crates/gui/src/main.rs": line})
        self.assertIn("crates/proto/CONTRACT.md", paths_of(unmarked))

    def test_a_marked_docs_page_adds_no_parts(self):
        """The docs map is a routing source like `implements`; a marked page skips it too."""
        page = "website/docs/sessions.mdx"
        self.assertIn("CONTRACT/sessions.md", paths_of(sf.resolve(mapping_of(base_files()), [page])), "premise")
        self.assertNotIn("CONTRACT/sessions.md", paths_of(self.resolve(page)))

    def test_a_marked_directory_covers_files_added_later(self):
        """A new changelog fragment must not need a manifest edit; that is why a directory can be marked.

        Spec: a mark ending in `/` covers every path under the directory, existing or planned, at any depth, and
        nothing that merely shares its name as a prefix.
        """
        own = ["crates/helm/CONTRACT.md", "crates/helm/INTERNALS.md"]
        for path in ("crates/helm/fragments/one.md", "crates/helm/fragments/new.md", "crates/helm/fragments/a/b.md"):
            with self.subTest(path):
                self.assertEqual(
                    [e.path for e in self.resolve(path).entries if e.tier == sf.SUMMARY and not e.every_shard], own
                )
        self.assertIn("crates/proto/CONTRACT.md", paths_of(self.resolve("crates/helm/fragmentsx.md")))
        self.assertIn("crates/proto/CONTRACT.md", paths_of(self.resolve("crates/helm/tests/timings.txt.orig")),
                      "a file mark covers that exact file only")

    def test_a_shared_file_is_bookkeeping_only_when_every_owner_marks_it(self):
        """A co-owner that does not mark a shared file still has rules about it, and must still route it in full."""
        files = base_files()
        ntfy_reason = 'reason = "moves to crates/ntfy later"'
        files["crates/ntfy/CONTRACT.md"] = files["crates/ntfy/CONTRACT.md"].replace(
            ntfy_reason, ntfy_reason + '\nshared_with = ["crates/helm"]')
        files["crates/helm/CONTRACT.md"] = files["crates/helm/CONTRACT.md"].replace(
            'exports = ["crates/helm/store"]',
            'exports = ["crates/helm/store"]\n\n[[owns]]\npath = "crates/helm/src/ntfy.rs"\ntag = "permanent"\n'
            'reason = "shared"\nshared_with = ["crates/ntfy"]\n\n[[bookkeeping]]\npath = "crates/helm/src/ntfy.rs"\n'
            'reason = "x"',
        )
        self.assertEqual(check_errors(files), "", "premise: a valid shared claim the helm marks")
        result = sf.resolve(mapping_of(files), ["crates/helm/src/ntfy.rs"])
        self.assertEqual(sorted(result.owners), ["crates/helm", "crates/ntfy"])
        self.assertIn("crates/proto/CONTRACT.md", paths_of(result))
        self.assertEqual(result.notes, [])

    def test_a_marked_and_an_ordinary_file_of_one_module_route_in_full(self):
        """Owners are collected as a union, so lightness must be decided per owner across all inputs, in any order.

        Spec: an owner that any unmarked input reaches routes exactly as it would without the marked one.
        """
        def shape(result):
            return [(e.path, e.reason, e.tier) for e in result.entries if e.tier != sf.PROCESS]

        ordinary = self.resolve("crates/helm/src/lib.rs")
        for paths in (["crates/helm/tests/timings.txt", "crates/helm/src/lib.rs"],
                      ["crates/helm/src/lib.rs", "crates/helm/tests/timings.txt"]):
            with self.subTest(paths):
                self.assertEqual(shape(self.resolve(*paths)), shape(ordinary))

    def test_an_ordinary_file_routes_exactly_as_without_marks(self):
        """Marking one file of a module must not change anything for the module's other files."""
        plain = mapping_of(base_files())
        for path in ("crates/helm/src/lib.rs", "crates/proto/src/lib.rs", "crates/helm/store/db.rs"):
            with self.subTest(path):
                marked, unmarked = self.resolve(path), sf.resolve(plain, [path])
                self.assertEqual([(e.path, e.reason, e.tier, e.also) for e in marked.entries],
                                 [(e.path, e.reason, e.tier, e.also) for e in unmarked.entries])
                self.assertEqual(marked.notes, [])

    def test_a_spec_file_is_never_bookkeeping(self):
        """A directory mark may cover a module's own spec files; a changed contract must still reach its dependents.

        Spec: a spec file under a mark is resolved as an ordinary path, blast radius included.
        """
        files = bookkeeping_files()
        files["crates/proto/CONTRACT.md"] = files["crates/proto/CONTRACT.md"].replace(
            'path = "crates/proto/src/gen.txt"', 'path = "crates/proto/"')
        self.assertEqual(check_errors(files), "", "premise: a module may mark its own directory")
        mapping = mapping_of(files)
        self.assertNotIn("CONTRACT/sessions.md", paths_of(sf.resolve(mapping, ["crates/proto/src/lib.rs"])), "premise")
        changed = sf.resolve(mapping, ["crates/proto/CONTRACT.md"])
        self.assertEqual(entry(changed, "crates/helm/CONTRACT.md").reason, "depends on changed crates/proto")
        self.assertEqual(changed.notes, [])
        # A planned spec file is not in the mapping yet; it is recognized by name.
        self.assertEqual(sf.resolve(mapping, ["crates/proto/sub/CONTRACT.md"]).notes, [])

    def test_a_directory_mark_matches_whatever_trailing_slashes_it_was_written_with(self):
        """`dir//` passes the existence check, so it must not then quietly match nothing."""
        files = bookkeeping_files()
        files["crates/helm/CONTRACT.md"] = files["crates/helm/CONTRACT.md"].replace(
            'path = "crates/helm/fragments/"', 'path = "crates/helm/fragments//"')
        self.assertEqual(check_errors(files), "", "premise")
        result = sf.resolve(mapping_of(files), ["crates/helm/fragments/one.md"])
        self.assertEqual(
            [e.path for e in result.entries if e.tier == sf.SUMMARY and not e.every_shard],
            ["crates/helm/CONTRACT.md", "crates/helm/INTERNALS.md"],
        )

    def test_a_marked_claimed_file_skips_its_physical_location(self):
        """Step 10 brings in the INTERNALS of the directory a claimed file sits in; that is routing a mark drops."""
        files = base_files()
        files["crates/ntfy/CONTRACT.md"] = files["crates/ntfy/CONTRACT.md"].replace(
            'implements = ["alerts"]', 'implements = ["alerts"]\n\n[[bookkeeping]]\npath = "crates/helm/src/ntfy.rs"\n'
            'reason = "x"')
        self.assertEqual(check_errors(files), "", "premise: the claimer may mark the file it claims")
        unmarked = sf.resolve(mapping_of(base_files()), ["crates/helm/src/ntfy.rs"])
        self.assertIn("crates/helm/INTERNALS.md", paths_of(unmarked), "premise: the fixture without the mark")
        result = sf.resolve(mapping_of(files), ["crates/helm/src/ntfy.rs"])
        self.assertEqual(result.claimed, ["crates/helm/src/ntfy.rs"], "premise: still a claimed file")
        self.assertEqual(
            [e.path for e in result.entries if e.tier == sf.SUMMARY and not e.every_shard],
            ["crates/ntfy/CONTRACT.md", "crates/ntfy/INTERNALS.md"],
        )

    def test_diff_header_paths(self):
        """Lines are keyed by the file their patch header names; a name git quoted is left unkeyed on purpose.

        Spec: `/dev/null` and quoted names give None; the `a/`/`b/` prefix and the tab git adds after a name holding
        a space are dropped.
        """
        self.assertEqual(sf.diff_header_path("a/crates/x.md", "a/"), "crates/x.md")
        self.assertEqual(sf.diff_header_path("b/with space.md\t", "b/"), "with space.md")
        self.assertIsNone(sf.diff_header_path("/dev/null", "a/"))
        self.assertIsNone(sf.diff_header_path('"b/tab\\there.md"', "b/"))


# ---------------------------------------------------------------------------------------------------------------------
# --part, --map, --json
# ---------------------------------------------------------------------------------------------------------------------


class PartAndMapTest(unittest.TestCase):
    """Planning entry points: a part's reading list before paths are known, and the generated index."""

    def test_part_lists_root_files_part_implementers_shared_and_docs(self):
        """Spec: --part lists step 1, the part, implementers' CONTRACTs, every SHARED contract whose front matter
        `parts` names the part, and the docs pages mapped to it. Prose that merely mentions the part does not count:
        the link is declared, so a contract that never spells out the part's name is still found."""
        files = base_files()
        files["SHARED/bundle.md"] = files["SHARED/bundle.md"].replace(
            'participants = ["crates/helm", "crates/gui"]',
            'participants = ["crates/helm", "crates/gui"]\nparts = ["sessions"]',
        )
        files["SHARED/notes.md"] = spec("Notes", None, 'participants = ["crates/helm", "crates/gui"]',
                                        intro="Mentions sessions and alerts in prose only.\n\n")
        mapping = mapping_of(files)
        self.assertEqual(sf.run_checks(mapping).errors, [], "premise: the parts link is valid")
        result = sf.resolve_part(mapping, "sessions")
        self.assertEqual([e.path for e in result.entries if e.every_shard], ["INTERNALS.md", "CONTRACT/global.md"])
        self.assertEqual(paths_of(result, sf.SUMMARY), [
            "INTERNALS.md", "CONTRACT/global.md", "CONTRACT/sessions.md", "SHARED/bundle.md",
        ])
        self.assertEqual(paths_of(result, sf.INDEX), ["crates/helm/CONTRACT.md"])
        self.assertEqual(paths_of(result, sf.DOCS), ["website/docs/sessions.mdx"])
        unrelated = sf.resolve_part(mapping, "alerts")
        self.assertNotIn("SHARED/bundle.md", paths_of(unrelated), "a SHARED file not linked to the part is skipped")
        self.assertNotIn("SHARED/notes.md", paths_of(unrelated), "prose mentions do not link")
        with self.assertRaises(sf.ToolError):
            sf.resolve_part(mapping, "nope")

    def test_part_binds_the_legacy_spec_of_an_implementer(self):
        """Planning work on a part the terminal host implements must surface its binding legacy spec too.

        Spec: --part runs the same legacy binding step as path resolution, so an implementer's CONTRACT listed under
        crates/terminal-host brings crates/terminal-host/SPEC.md into the legacy tier; a part it does not implement
        does not.
        """
        files = base_files()
        files["crates/terminal-host/CONTRACT.md"] = spec(
            "Terminal host", None, 'summary = "Hosts."\nimplements = ["sessions"]')
        mapping = mapping_of(files)
        sessions = sf.resolve_part(mapping, "sessions")
        self.assertIn("crates/terminal-host/CONTRACT.md", paths_of(sessions, sf.INDEX), "premise")
        legacy = entry(sessions, "crates/terminal-host/SPEC.md")
        self.assertEqual(legacy.tier, sf.LEGACY)
        self.assertTrue(legacy.reason.startswith("implements sessions (nested legacy spec"), legacy.reason)
        self.assertNotIn("crates/terminal-host/SPEC.md", paths_of(sf.resolve_part(mapping, "alerts")))

    def test_map_survives_a_non_string_part_kind(self):
        """A malformed `kind` is a check error; the map must still render, filing the part under "no kind"."""
        repo = GitRepo(self)
        files = base_files()
        files["CONTRACT/global.md"] = files["CONTRACT/global.md"].replace('kind = "global"', 'kind = ["area"]')
        repo.write(files)
        code, out, err = repo.cli("--map")
        self.assertEqual((code, err), (0, ""))
        self.assertIn("### no kind (3)\n\n- alerts\n- global: all\n- sessions\n", out)
        self.assertEqual(repo.cli("check")[0], 1)

    def test_map_lists_modules_parts_and_shared_and_warns_over_ten_kb(self):
        """The map is the compliance reviewer's overview; it must stay small enough to read whole.

        Spec: one line per module (path, summary), part (name, scope, under its kind's heading) and
        shared contract (path, participant count); the relations are in `--map --json`, which the text says; over
        10 KB warns on stderr.
        """
        repo = GitRepo(self)
        repo.write(base_files())
        code, out, err = repo.cli("--map")
        self.assertEqual((code, err), (0, ""))
        self.assertIn("- crates/helm: The helm.\n", out)
        self.assertIn("### global (1)\n\n- global: all\n", out)
        self.assertIn("### no kind (2)\n\n- alerts\n- sessions\n", out)
        self.assertIn("- SHARED/bundle.md: 2 participants\n", out)
        self.assertIn("are in `--map --json`", out)
        code, out, err = repo.cli("--map", "--json")
        data = json.loads(out)
        helm = next(m for m in data["modules"] if m["path"] == "crates/helm")
        self.assertEqual((helm["implements"], helm["depends"]), (["sessions"], ["crates/proto"]))
        alerts = next(p for p in data["parts"] if p["name"] == "alerts")
        self.assertEqual(alerts["implementers"], ["crates/gui", "crates/ntfy"])
        self.assertEqual(data["shared"], {"SHARED/bundle.md": ["crates/helm", "crates/gui"]})
        # Far beyond the real tree: even at the shortest cuts this cannot fit, so the warning must fire.
        big = {
            f"crates/farhelm-component-{i:03d}/src/subsystem/CONTRACT.md": spec("M", None, 'summary = "x"')
            for i in range(250)
        }
        big.update({path.replace("CONTRACT.md", "INTERNALS.md"): spec("M") for path in big})
        repo.write(big)
        code, out, err = repo.cli("--map")
        self.assertEqual(code, 0)
        self.assertIn("warning: the map is", err)

    def test_map_of_a_tree_the_size_of_the_real_one_stays_under_ten_kb(self):
        """The cutover tree has about 75 modules and 62 parts; the map must still fit 10 KB with realistic text.

        Built with margin (80 modules, 65 parts), real-looking paths and summaries and scopes longer than the cuts,
        so the test fails if the format grows back toward one long line per relation.
        """
        files = base_files()
        areas = ["farhelm-helm/src", "farhelm-supervisor/src", "gui/farhelm-gui/src", "farhelm-proto/src"]
        summary = "Owns the {} subsystem: its state machine, persistence and the wire messages it sends to peers."
        for i in range(80):
            module = f"crates/{areas[i % 4]}/subsystem-{i:02d}"
            files[f"{module}/CONTRACT.md"] = spec("M", None, f'summary = "{summary.format(i)}"')
            files[f"{module}/INTERNALS.md"] = spec("M")
        scope = "Promises about part {} as users see them in the session list, the launcher and the settings."
        for i in range(65):
            files[f"CONTRACT/product-area-{i:02d}.md"] = spec(
                "P", None, f'kind = "area"\nscope = "{scope.format(i)}"')
        mapping = mapping_of(files)
        self.assertGreaterEqual(len(mapping.modules), 80, "premise: module count")
        self.assertGreaterEqual(len(mapping.parts), 65, "premise: part count")
        text = sf.render_map(mapping)
        self.assertLess(len(text.encode()), sf.MAP_LIMIT)
        self.assertEqual(text.count("\n- crates/"), len([m for m in mapping.modules if m.startswith("crates/")]))
        self.assertEqual(text.count("\n- product-area-"), 65)
        self.assertIn("...", text, "premise: the summaries were long enough to be cut")

    def test_json_output(self):
        """Flows and delegates consume --json; every entry carries path, reason, tier, bytes and summary_bytes."""
        repo = GitRepo(self)
        repo.write(base_files())
        code, out, err = repo.cli("--json", "crates/helm/src/lib.rs")
        self.assertEqual(code, 0, err)
        data = json.loads(out)
        self.assertEqual(data["modules"], ["crates/helm"])
        first = data["entries"][0]
        self.assertEqual(
            set(first),
            {"path", "reason", "tier", "bytes", "summary_bytes", "index_bytes", "pinned_rules", "every_shard",
             "mapping", "also_reasons"},
        )
        self.assertEqual(first["tier"], "summary")
        self.assertTrue(first["every_shard"])
        self.assertEqual(data["errors"], [])
        self.assertEqual(data["every_shard"], ["INTERNALS.md", "CONTRACT/global.md"])
        self.assertEqual(data["shard_target_tokens"], sf.SHARD_TARGET_TOKENS)
        shard_keys = {"number", "bytes", "legacy_bytes", "over_target", "concerns", "paths"}
        self.assertEqual(set(data["shards"][0]), shard_keys)
        self.assertIsNone(data["shard"])
        code, out, _ = repo.cli("--json", "--part", "sessions")
        self.assertEqual(json.loads(out)["modules"], ["crates/helm"])


# ---------------------------------------------------------------------------------------------------------------------
# Sharding
# ---------------------------------------------------------------------------------------------------------------------


def sharding_files() -> dict[str, str]:
    """`base_files` with summaries large enough to shard on a small target.

    The helm area (the helm, its child module `crates/helm/store` and part `sessions`, which only the helm implements)
    is the largest concern, and is split into its components when it does not fit one shard. Part `alerts` (gui and
    ntfy) and the SHARED bundle (helm and gui) are tied between two areas, which the name that sorts first breaks.
    """
    files = base_files()
    files["crates/helm/CONTRACT.md"] = files["crates/helm/CONTRACT.md"].replace("The helm owns sessions.", "h" * 3000)
    files["crates/helm/store/CONTRACT.md"] = spec("Store", {"R-B5T0R": "s" * 3000}, 'summary = "Store."')
    files["crates/gui/CONTRACT.md"] = files["crates/gui/CONTRACT.md"].replace("One window per helm.", "g" * 3500)
    files["CONTRACT/alerts.md"] = spec("Alerts", {"R-2A1RT": "a" * 1500})
    files["CONTRACT/sessions.md"] = spec("Sessions", {"R-1SE55": "r" * 1000})
    return files


SHARDING_PATHS = ["crates/helm/src/lib.rs", "crates/helm/store/db.rs", "crates/gui/src/main.rs"]


class ShardingTest(unittest.TestCase):
    """Splitting a must-read set too large for one reviewer ("Sharding" in the module docstring).

    Past a size threshold the old listing told reviewers to fall back to searching the rest, and in a 2026-12-08
    experiment reviewers under that fallback read only a third to two thirds of the listed text. The maintainer replaced
    the fallback with sharding: several reviewers of about 45,000 tokens each, each reading the root files and one
    coherent share in full. These tests pin that the shares cover everything exactly once, never cut a concern, and keep
    related rules together.
    """

    def setUp(self):
        self.mapping = mapping_of(sharding_files())
        listing = sf.resolve(self.mapping, SHARDING_PATHS)
        self.root_bytes = sum(e.must_read_bytes() for e in listing.entries if e.every_shard)

    def shard(self, capacity: int | None = None, paths=SHARDING_PATHS):
        """Resolve and shard with room for `capacity` bytes besides the root files (the default target if None)."""
        tokens = sf.SHARD_TARGET_TOKENS if capacity is None else (self.root_bytes + capacity) // sf.BYTES_PER_TOKEN
        return sf.finish(self.mapping, sf.resolve(self.mapping, list(paths)), tokens)

    @staticmethod
    def shard_of(result, path):
        return next(s.number for s in result.shards if path in s.paths)

    def test_within_the_target_everything_is_one_shard(self):
        """A listing one reviewer can read is not split, and nothing is said about size.

        Spec: one shard holding every summary, never over the target; no size warning; the human listing has no SHARDS
        block; JSON still carries the one shard and the root files read with it.
        """
        result = self.shard()
        self.assertEqual(len(result.shards), 1)
        shardable = [e.path for e in result.entries if e.tier in (sf.SUMMARY, sf.INDEX) and not e.every_shard]
        self.assertEqual(result.shards[0].paths, sorted(shardable))
        self.assertEqual(result.shards[0].bytes, result.must_read_bytes())
        self.assertFalse(result.shards[0].over_target)
        self.assertEqual(result.warnings, [])
        out = io.StringIO()
        sf.render(result, out)
        self.assertNotIn("SHARDS", out.getvalue())
        data = sf.resolution_json(result)
        self.assertEqual(len(data["shards"]), 1)
        self.assertEqual(data["every_shard"], ["INTERNALS.md", "CONTRACT/global.md"])
        self.assertEqual(data["shard_target_bytes"], sf.SHARD_TARGET_TOKENS * sf.BYTES_PER_TOKEN)
        self.assertEqual(data["shard_target_tokens"], sf.SHARD_TARGET_TOKENS)
        self.assertIsNone(data["shard"])

    def test_shards_cover_every_summary_once_and_stay_within_the_target(self):
        """A file in no shard is a rule nobody reads; a file in two is read twice and judged twice.

        Spec: over the target, every summary and nested legacy spec is in exactly one shard; root files, process
        instructions and history are in none (the root files go with every shard); no shard of several concerns
        exceeds the target, and each shard's size counts the root files. The terminal host's path routes its nested
        legacy spec, so the legacy half of this is exercised, not vacuous.
        """
        result = self.shard(capacity=4500, paths=[*SHARDING_PATHS, "crates/terminal-host/src/lib.rs"])
        self.assertGreater(len(result.shards), 1, "premise: the listing does not fit one shard")
        self.assertEqual(paths_of(result, sf.LEGACY), ["crates/terminal-host/SPEC.md"], "premise: a legacy spec")
        listed = [p for s in result.shards for p in s.paths]
        expected_shardable = [
            e.path for e in result.entries if e.tier in (sf.SUMMARY, sf.INDEX, sf.LEGACY) and not e.every_shard
        ]
        self.assertEqual(sorted(listed), sorted(expected_shardable))
        self.assertEqual(len(listed), len(set(listed)))
        for path in [e.path for e in result.entries if e.every_shard] + paths_of(result, sf.HISTORY):
            self.assertNotIn(path, listed)
        for shard in result.shards:
            self.assertFalse(shard.over_target)
            self.assertLessEqual(shard.bytes, result.shard_target_bytes)
            sizes = sum(entry(result, p).must_read_bytes() for p in shard.paths)
            self.assertEqual(shard.bytes, self.root_bytes + sizes)

    def test_a_concern_is_never_cut_and_related_rules_stay_together(self):
        """Cutting at the byte limit would hand a reviewer an arbitrary slice; the maintainer asked for coherent
        buckets in which one functional concern always lands in a single shard.

        Spec: a module's CONTRACT and INTERNALS share a shard; a part goes with the area that implements most of it
        (`sessions`, implemented only by the helm, with the helm), and a tie goes to the area that sorts first (part
        `alerts`, gui and ntfy, and the SHARED bundle, helm and gui, both to `crates/gui`); an area too large for one
        shard splits into its components (`crates/helm/store` apart from `crates/helm`), each still whole.
        """
        implementers = sorted(m.path for m in self.mapping.modules.values() if "alerts" in m.implements)
        self.assertEqual(implementers, ["crates/gui", "crates/ntfy"], "premise: part alerts is a tie of two areas")
        result = self.shard(capacity=4500)
        concerns = {name for s in result.shards for name, _ in s.concerns}
        self.assertIn("crates/helm", concerns)
        self.assertIn("crates/helm/store", concerns, "the helm area was split into its components")

        def shard_of(path: str) -> int:
            return self.shard_of(result, path)

        self.assertEqual(shard_of("crates/helm/CONTRACT.md"), shard_of("crates/helm/INTERNALS.md"))
        self.assertEqual(shard_of("crates/helm/store/CONTRACT.md"), shard_of("crates/helm/store/INTERNALS.md"))
        self.assertEqual(shard_of("CONTRACT/sessions.md"), shard_of("crates/helm/CONTRACT.md"))
        self.assertEqual(shard_of("CONTRACT/alerts.md"), shard_of("crates/gui/CONTRACT.md"))
        self.assertEqual(shard_of("SHARED/bundle.md"), shard_of("crates/gui/CONTRACT.md"))
        # With room for the whole area, it is not split.
        whole = self.shard(capacity=8000)
        self.assertNotIn("crates/helm/store", {name for s in whole.shards for name, _ in s.concerns})
        self.assertEqual(self.shard_of(whole, "crates/helm/store/CONTRACT.md"),
                         self.shard_of(whole, "crates/helm/CONTRACT.md"))

    def test_a_files_area_depends_on_the_tree_not_on_the_listing(self):
        """A rule that moved between areas depending on which change routed it would make shard reviews hard to
        compare, and its placement would look arbitrary.

        Spec: part `alerts` belongs to the area `crates/gui`, by its implementers across the whole tree, even when only
        ntfy routed it; a file the head mapping does not know (a deleted module's CONTRACT, from a diff's base) belongs
        with the nearest module the head mapping has. Only the area is fixed by the tree: which piece of a split area
        a file lands in depends on how much of the area the listing holds.
        """
        result = self.shard(paths=["crates/ntfy/CONTRACT.md"])
        self.assertEqual(
            [e.path for e in result.entries if e.tier in (sf.SUMMARY, sf.INDEX) and not e.every_shard],
            ["crates/ntfy/CONTRACT.md", "crates/ntfy/INTERNALS.md", "CONTRACT/alerts.md"],
            "premise: only ntfy and the part are routed, not the gui",
        )
        alerts = entry(result, "CONTRACT/alerts.md").must_read_bytes()
        self.assertIn(("crates/gui", alerts), result.shards[0].concerns)
        gone = sf.Entry("crates/helm/old/CONTRACT.md", "owner", sf.SUMMARY, 10, 5, mapping="base")
        self.assertEqual(sf.file_anchors(self.mapping, sf.shard_anchors(self.mapping), gone), ["crates/helm"])

    def test_a_concern_larger_than_the_target_is_a_shard_of_its_own_and_reported(self):
        """One module whose summaries alone exceed a reviewer's budget cannot be split without cutting a concern;
        the tool must still give it a reviewer and say that its size is the problem.

        Spec: such a concern is a shard of its own, marked over the target, and a warning names the shard, its
        concern and that it is read whole.
        """
        files = sharding_files()
        files["crates/gui/CONTRACT.md"] = files["crates/gui/CONTRACT.md"].replace("g" * 3500, "g" * 20000)
        self.mapping = mapping_of(files)
        result = self.shard(capacity=4500)
        over = [s for s in result.shards if s.over_target]
        self.assertEqual([s.concerns[0][0] for s in over], ["crates/gui"])
        self.assertEqual(len(over[0].concerns), 1, "nothing else is packed into an oversized shard")
        warning = next(w for w in result.warnings if w.startswith(f"shard {over[0].number} "))
        self.assertIn("its one concern, crates/gui (", warning)
        self.assertIn("is never split, so its reviewer reads all of it", warning)

    def test_the_human_listing_names_the_shards(self):
        """The caller fans out from the listing, so it must say how many reviewers, what each covers and how to get
        one reviewer's list.

        Spec: a SHARDS block after the totals, one line per shard with its size, then its concerns with their sizes,
        and the `--shard N` hint.
        """
        result = self.shard(capacity=4500)
        out = io.StringIO()
        sf.render(result, out)
        text = out.getvalue()
        self.assertIn(f"SHARDS: over one reviewer's target, so {len(result.shards)} reviewers each read the root "
                      "files and one shard's files in full; add `--shard N` to this command", text)
        self.assertGreater(text.index("SHARDS:"), text.index("TOTAL ALL-IN"))
        for shard in result.shards:
            self.assertIn(f"\n  shard {shard.number}: {sf.kb(shard.bytes)} with the root files", text)
            for name, size in shard.concerns:
                self.assertRegex(text, rf"\n    {re.escape(name)} +{re.escape(sf.kb(size))}\n")

    def test_one_shards_reading_list_from_the_command_line(self):
        """Each reviewer runs its own routing command, so one shard's list must come from the tool, not be pasted.

        Spec: `--shard N` keeps the root files, shard N's files and the unsharded entries, drops the other shards'
        files, and says which shard it is; JSON gives `shard` and the same entries; a shard number the listing does not
        have, `--shard` with `--map`, and a target below one token are usage errors.
        """
        repo = GitRepo(self)
        repo.write(sharding_files())
        tokens = str((self.root_bytes + 4500) // sf.BYTES_PER_TOKEN)
        code, out, err = repo.cli("--shard-target", tokens, *SHARDING_PATHS)
        self.assertEqual(code, 0, err)
        self.assertIn("SHARDS:", out)
        code, out, err = repo.cli("--json", "--shard-target", tokens, *SHARDING_PATHS)
        whole = json.loads(out)
        self.assertGreater(len(whole["shards"]), 1, "premise")
        second = whole["shards"][1]
        code, out, err = repo.cli("--json", "--shard-target", tokens, "--shard", "2", *SHARDING_PATHS)
        self.assertEqual(code, 0, err)
        data = json.loads(out)
        self.assertEqual(data["shard"], 2)
        others = {p for s in whole["shards"] if s["number"] != 2 for p in s["paths"]}
        expected = [e["path"] for e in whole["entries"] if e["path"] not in others]
        self.assertEqual([e["path"] for e in data["entries"]], expected)
        self.assertEqual(
            sorted(e["path"] for e in data["entries"] if e["tier"] in ("summary", "index") and not e["every_shard"]),
            second["paths"],
        )
        self.assertTrue({"INTERNALS.md", "CONTRACT/global.md", "spec-lore/HISTORY.md"} <= set(expected))
        code, out, err = repo.cli("--shard-target", tokens, "--shard", "2", *SHARDING_PATHS)
        self.assertEqual(code, 0, err)
        names = ", ".join(c["name"] for c in second["concerns"])
        self.assertIn(f"SHARD 2 of {len(whole['shards'])} (concerns: {names}): the root files and this shard's files",
                      out)
        self.assertNotIn("SHARDS:", out)
        for path in others:
            self.assertNotIn(path, out)
        code, _, err = repo.cli("--shard-target", tokens, "--shard", "9", *SHARDING_PATHS)
        self.assertEqual(code, 2)
        self.assertIn(f"--shard 9: this listing has {len(whole['shards'])} shard(s)", err)
        self.assertEqual(repo.cli("--map", "--shard", "1")[0], 2)
        self.assertEqual(repo.cli("--shard-target", "0", *SHARDING_PATHS)[0], 2)

    def test_the_same_paths_in_any_order_shard_the_same_way(self):
        """Reviewers are told which shard they cover by number; if the shards changed with the order the paths were
        given in, a rerun of the same review (or a caller and its reviewers running the command separately) could
        hand two reviewers the same rules and nobody the rest.

        Spec: the same set of paths, in any order, gives the same shards: the same concerns in the same order and the
        same files in each shard, in the same order, so the JSON `shards` are byte for byte the same.
        """
        def layout(paths):
            return json.dumps(sf.resolution_json(self.shard(capacity=4500, paths=paths))["shards"])

        paths = [*SHARDING_PATHS, "crates/terminal-host/src/lib.rs", "crates/ntfy/CONTRACT.md"]
        expected = layout(paths)
        self.assertGreater(len(json.loads(expected)), 1, "premise: the listing is sharded")
        self.assertEqual(layout(list(reversed(paths))), expected)
        self.assertEqual(layout(paths[2:] + paths[:2]), expected)

    def test_a_split_areas_pieces_are_packed_one_after_another(self):
        """Sorting the pieces of a split area only by size scattered them among other areas' concerns, so the
        helm's rules on the real tree reached three reviewers instead of two.

        Spec: concerns are packed areas largest first (by everything of the area the listing holds), an area's pieces
        one after another, largest first; so here the helm's two pieces fill shards 1 and 2, and the gui, a smaller
        area whose single concern is larger than the helm's smaller piece, comes after them.
        """
        result = self.shard(capacity=4500)
        sizes = {name: size for s in result.shards for name, size in s.concerns}
        self.assertGreater(sizes["crates/gui"], sizes["crates/helm/store"], "premise: size alone would put gui first")
        placed = ("crates/helm/CONTRACT.md", "crates/helm/store/CONTRACT.md", "crates/gui/CONTRACT.md")
        self.assertEqual([self.shard_of(result, p) for p in placed], [1, 2, 3])

    def test_a_split_areas_pieces_fill_consecutive_shards_and_whole_areas_fill_gaps(self):
        """Plain first-fit let a split area's small pieces drop back into any earlier shard with a gap, so on the real
        tree, at a small target, one GUI change's rules reached all four reviewers when two would do.

        Spec: with two split areas (the helm: `crates/helm` and `crates/helm/store`; the gui: `crates/gui` and its
        focus module), a piece goes only into a shard already holding its area or the newest shard, else a new one:
        the focus piece opens shard 4 rather than joining the store's shard 2, which has room for it, so the gui's
        pieces fill shards 3 and 4. A whole area (proto) still goes into the first shard with room.
        """
        files = sharding_files()
        files["crates/gui/src/focus/CONTRACT.md"] = files["crates/gui/src/focus/CONTRACT.md"].replace(
            "No rules yet.", "- R-F0CU5: " + "f" * 1300)
        self.mapping = mapping_of(files)
        result = self.shard(capacity=4500, paths=[*SHARDING_PATHS, "crates/gui/src/focus/ring.rs",
                                                  "crates/proto/src/lib.rs"])
        concerns = {name: size for s in result.shards for name, size in s.concerns}
        self.assertTrue({"crates/helm/store", "crates/gui/src/focus"} <= set(concerns), "premise: both areas split")
        self.assertEqual(paths_of(result, sf.LEGACY), [], "premise: spec bytes are the packing sizes here")
        store = next(s for s in result.shards if "crates/helm/store/CONTRACT.md" in s.paths)
        self.assertLessEqual(store.bytes - self.root_bytes + concerns["crates/gui/src/focus"],
                             result.shard_target_bytes - self.root_bytes, "premise: first-fit would use the gap")
        placed = ("crates/helm/CONTRACT.md", "crates/helm/store/CONTRACT.md", "crates/gui/CONTRACT.md",
                  "crates/gui/src/focus/CONTRACT.md", "crates/proto/CONTRACT.md")
        self.assertEqual([self.shard_of(result, p) for p in placed], [1, 2, 3, 4, 1])

    def test_a_split_areas_piece_may_join_its_areas_shards_or_the_newest(self):
        """The rule for placing a split area's piece has two allowances, and each keeps reviewers' shares compact: a
        piece may go back into any shard its area already has, and a new area's first piece may join the previous
        area's last shard instead of opening another.

        Spec: the helm splits into `crates/helm` (shard 1), `crates/helm/store` (too large for shard 1's gap, so shard
        2) and a small `crates/helm/cache`, which goes back into shard 1, the first of its area's shards with room,
        though shard 2 is newer and has room too. The gui then splits; its first piece, `crates/gui`, joins shard 2,
        the newest, which holds no gui yet, and its focus piece, too large for shard 2, opens shard 3.
        """
        files = sharding_files()
        files["crates/helm/store/CONTRACT.md"] = spec("Store", {"R-B5T0R": "s" * 1700}, 'summary = "Store."')
        files["crates/helm/cache/CONTRACT.md"] = spec("Cache", {"R-CAC4E": "c" * 250}, 'summary = "Cache."')
        files["crates/helm/cache/INTERNALS.md"] = spec("Cache internals")
        files["crates/helm/cache/lru.rs"] = "// lru\n"
        files["crates/gui/CONTRACT.md"] = files["crates/gui/CONTRACT.md"].replace("g" * 3500, "g" * 2400)
        files["crates/gui/src/focus/CONTRACT.md"] = files["crates/gui/src/focus/CONTRACT.md"].replace(
            "No rules yet.", "- R-F0CU5: " + "f" * 2400)
        self.mapping = mapping_of(files)
        result = self.shard(capacity=4500, paths=[*SHARDING_PATHS, "crates/helm/cache/lru.rs",
                                                  "crates/gui/src/focus/ring.rs"])
        concerns = {name for s in result.shards for name, _ in s.concerns}
        self.assertTrue({"crates/helm/cache", "crates/gui/src/focus"} <= concerns, "premise: both areas split")
        self.assertEqual(paths_of(result, sf.LEGACY), [], "premise: spec bytes are the packing sizes here")
        placed = ("crates/helm/CONTRACT.md", "crates/helm/store/CONTRACT.md", "crates/helm/cache/CONTRACT.md",
                  "crates/gui/CONTRACT.md", "crates/gui/src/focus/CONTRACT.md")
        self.assertEqual([self.shard_of(result, p) for p in placed], [1, 2, 1, 2, 3])

    def test_packing_leaves_room_for_nested_legacy_specs(self):
        """A shard's reviewer reads its nested legacy specs whole; packed as if they were free, the terminal host's
        legacy spec (about 41 KB on the real tree) would ride on top of an already full shard.

        Spec: once a listing shards, packing counts each concern's nested legacy specs, so no shard of several concerns
        holds more than the target in summaries and legacy specs together; whether to shard still counts summaries
        only (`test_totals_are_split_and_the_shard_target_counts_specs_only`).
        """
        files = sharding_files()
        files["crates/terminal-host/SPEC.md"] = "# Terminal host spec\n\n" + "t" * 4000 + "\n"
        self.mapping = mapping_of(files)
        result = self.shard(capacity=4500, paths=[*SHARDING_PATHS, "crates/terminal-host/src/lib.rs"])
        holding = [s for s in result.shards if "crates/terminal-host/SPEC.md" in s.paths]
        self.assertEqual(len(holding), 1)
        self.assertGreater(holding[0].legacy_bytes, 4000, "premise: the legacy spec is most of a shard's room")
        for shard in result.shards:
            if len(shard.concerns) > 1:
                self.assertLessEqual(shard.bytes + shard.legacy_bytes, result.shard_target_bytes, shard)

    def test_an_area_splits_recursively_until_its_pieces_fit(self):
        """A component that is itself too large after one split must split again, or a reviewer gets more than its
        budget when a smaller coherent piece was available.

        Spec: when a piece of a split area still exceeds the capacity, it splits into the components below it in turn
        (`crates/helm/store/blob` apart from `crates/helm/store`), and each final piece keeps its module's CONTRACT and
        INTERNALS together.
        """
        files = sharding_files()
        files["crates/helm/store/blob/CONTRACT.md"] = spec("Blob", {"R-B10B1": "b" * 3000}, 'summary = "Blob."')
        files["crates/helm/store/blob/INTERNALS.md"] = spec("Blob internals", {"R-B10B2": "Blobs are immutable."})
        files["crates/helm/store/blob/put.rs"] = "// put\n"
        self.mapping = mapping_of(files)
        result = self.shard(capacity=4500, paths=[*SHARDING_PATHS, "crates/helm/store/blob/put.rs"])
        concerns = {name for s in result.shards for name, _ in s.concerns}
        self.assertTrue({"crates/helm", "crates/helm/store", "crates/helm/store/blob"} <= concerns, concerns)
        self.assertEqual(self.shard_of(result, "crates/helm/store/blob/CONTRACT.md"),
                         self.shard_of(result, "crates/helm/store/blob/INTERNALS.md"))
        self.assertFalse(any(s.over_target for s in result.shards))

    def test_a_file_no_module_anchors_is_a_concern_named_by_its_path(self):
        """A product part nobody implements (or a base-only root file) has no area to join; it must still reach
        exactly one reviewer rather than none.

        Spec: such a file is a concern of its own, named by its path, packed like any other concern into one shard.
        """
        files = sharding_files()
        files["CONTRACT/orphan.md"] = spec("Orphan", {"R-0RPH1": "o" * 1200})
        files["CONTRACT/index.md"] = files["CONTRACT/index.md"].replace(
            'open = ["crates/proto", "sessions"]', 'open = ["crates/proto", "sessions", "orphan"]')
        self.mapping = mapping_of(files)
        self.assertFalse(any("orphan" in m.implements for m in self.mapping.modules.values()), "premise")
        result = self.shard(capacity=4500, paths=[*SHARDING_PATHS, "crates/proto/src/lib.rs"])
        self.assertIn("CONTRACT/orphan.md", paths_of(result, sf.SUMMARY), "premise: the trigger routes the part")
        self.assertGreater(len(result.shards), 1, "premise: the listing is sharded")
        holding = [s for s in result.shards if "CONTRACT/orphan.md" in s.paths]
        self.assertEqual(len(holding), 1)
        size = entry(result, "CONTRACT/orphan.md").must_read_bytes()
        self.assertIn(("CONTRACT/orphan.md", size), holding[0].concerns)

    def test_a_grouping_module_travels_with_its_main_child_area(self):
        """A module that only groups others (like `crates/gui` over the GUI's crates) holds a few general rules about
        them; as an area of its own it was packed into whichever shard had room, away from the code it describes.

        Spec: a module that implements nothing and has no implementing module above it joins the child area holding
        most of the modules below it (`apps/viewer`, with two child modules, over `apps/cli`), so its files share that
        area's concern, and so its shard, when the area is not split; it is never a concern of its own.
        """
        files = sharding_files()
        files.update({
            "CONTRACT/viewing.md": spec("Viewing", {"R-V1EW0": "Views refresh."}),
            "CONTRACT/commands.md": spec("Commands", {"R-C0MD0": "Commands are scriptable."}),
            "apps/CONTRACT.md": spec("Apps", {"R-APPS1": "Apps share one config."}, 'summary = "Apps."'),
            "apps/INTERNALS.md": spec("Apps internals"),
            "apps/config.rs": "// config\n",
            "apps/viewer/CONTRACT.md": spec(
                "Viewer", {"R-V1EW1": "v" * 3000}, 'summary = "Viewer."\nimplements = ["viewing"]'),
            "apps/viewer/INTERNALS.md": spec("Viewer internals"),
            "apps/viewer/view.rs": "// view\n",
            "apps/viewer/a/CONTRACT.md": spec("A", None, 'summary = "A."'),
            "apps/viewer/a/INTERNALS.md": spec("A internals"),
            "apps/viewer/b/CONTRACT.md": spec("B", None, 'summary = "B."'),
            "apps/viewer/b/INTERNALS.md": spec("B internals"),
            "apps/cli/CONTRACT.md": spec("Cli", {"R-C11A1": "c" * 3000}, 'summary = "Cli."\nimplements = ["commands"]'),
            "apps/cli/INTERNALS.md": spec("Cli internals"),
            "apps/cli/main.rs": "// cli\n",
        })
        self.mapping = mapping_of(files)
        self.assertEqual(sf.module_area(self.mapping, "apps"), "apps", "premise: by area alone, apps stands apart")
        result = self.shard(capacity=4500, paths=["apps/config.rs", "apps/viewer/view.rs", "apps/cli/main.rs"])
        self.assertGreater(len(result.shards), 1, "premise: the listing is sharded")
        concerns = {name for s in result.shards for name, _ in s.concerns}
        self.assertNotIn("apps", concerns)
        self.assertEqual(self.shard_of(result, "apps/CONTRACT.md"), self.shard_of(result, "apps/viewer/CONTRACT.md"))
        self.assertNotEqual(self.shard_of(result, "apps/CONTRACT.md"), self.shard_of(result, "apps/cli/CONTRACT.md"))

    def test_a_single_concern_over_the_target_is_one_shard_marked_over(self):
        """A listing of one concern too large to split cannot be sharded, and the tool must still say that its one
        reviewer reads more than the target, rather than reporting a split into one shard.

        Spec: the listing is one shard, marked over the target; the size warning says it is a single concern read by
        one reviewer, not a split; the shard's own warning names its concern.
        """
        files = sharding_files()
        files["crates/gui/CONTRACT.md"] = files["crates/gui/CONTRACT.md"].replace("g" * 3500, "g" * 20000)
        self.mapping = mapping_of(files)
        result = self.shard(capacity=4500, paths=["crates/gui/src/main.rs"])
        self.assertEqual([[name for name, _ in s.concerns] for s in result.shards], [["crates/gui"]], "premise")
        self.assertTrue(result.shards[0].over_target)
        size = next(w for w in result.warnings if w.startswith("must-read total"))
        self.assertIn("but it is a single concern, which is never split, so one reviewer reads all of it", size)
        self.assertNotIn("split into", size)
        self.assertTrue(any(w.startswith("shard 1 ") and "its one concern, crates/gui (" in w for w in result.warnings))

    def test_a_target_with_no_room_beside_the_root_files_is_a_usage_error(self):
        """With a target below the root files, every shard is over before it holds a rule, and the old result (one
        shard per concern, each marked over) hid the cause.

        Spec: when a listing over the target leaves no room beside the root files, the run fails with exit status 2
        and a message naming the root files' size and `--shard-target`.
        """
        repo = GitRepo(self)
        repo.write(sharding_files())
        tokens = str(self.root_bytes // sf.BYTES_PER_TOKEN)
        code, _, err = repo.cli("--shard-target", tokens, *SHARDING_PATHS)
        self.assertEqual(code, 2)
        self.assertIn("leaves no room beside the root files every shard reads", err)
        self.assertIn("give a larger --shard-target", err)

    def test_shard_options_are_refused_without_a_reading_list_even_at_the_default(self):
        """`--shard-target` means nothing for `--map` or `--old`; accepting it there only when it happened to equal
        the default would make the refusal depend on the number.

        Spec: `--shard-target` with `--map` is a usage error whatever its value, the default included.
        """
        repo = GitRepo(self)
        repo.write(sharding_files())
        code, _, err = repo.cli("--map", "--shard-target", str(sf.SHARD_TARGET_TOKENS))
        self.assertEqual(code, 2)
        self.assertIn("--shard, --shard-target, --summaries and --index apply to a reading list", err)

    def test_a_diffs_listing_shards_and_gives_one_shards_list(self):
        """The executor and the landing monitor route a diff, not paths, so `--shard` must work on `--diff` too, with
        the shards computed after the base and head listings are merged.

        Spec: `--diff BASE..HEAD` over the target is sharded; `--shard N` added keeps the root files and shard N's
        files, drops every other shard's, and names the shard.
        """
        repo = GitRepo(self)
        files = sharding_files()
        repo.write(files)
        base = repo.commit("base")
        repo.write({path: files[path] + "// changed\n" for path in SHARDING_PATHS})
        head = repo.commit("head")
        tokens = str((self.root_bytes + 4500) // sf.BYTES_PER_TOKEN)
        code, out, err = repo.cli("--json", "--shard-target", tokens, "--diff", f"{base}..{head}")
        self.assertEqual(code, 0, err)
        whole = json.loads(out)
        self.assertEqual(sorted(whole["paths"]), sorted(SHARDING_PATHS), "premise: the diff routes the three paths")
        self.assertGreater(len(whole["shards"]), 1, "premise: the diff's listing is sharded")
        code, out, err = repo.cli("--json", "--shard-target", tokens, "--shard", "2", "--diff", f"{base}..{head}")
        self.assertEqual(code, 0, err)
        data = json.loads(out)
        self.assertEqual(data["shard"], 2)
        others = {p for s in whole["shards"] if s["number"] != 2 for p in s["paths"]}
        self.assertEqual([e["path"] for e in data["entries"]],
                         [e["path"] for e in whole["entries"] if e["path"] not in others])
        code, out, err = repo.cli("--shard-target", tokens, "--shard", "2", "--diff", f"{base}..{head}")
        self.assertEqual(code, 0, err)
        self.assertIn(f"SHARD 2 of {len(whole['shards'])} (concerns: ", out)


# ---------------------------------------------------------------------------------------------------------------------
# Checks
# ---------------------------------------------------------------------------------------------------------------------


class ValidFixtureTest(unittest.TestCase):
    """The base fixture is check-clean, so every other check test's single injected fault is what it reports."""

    def test_base_fixture_passes_every_check(self):
        """Fixture premise: zero errors and zero warnings, so a fault injected elsewhere is the only one reported."""
        result = sf.run_checks(mapping_of(base_files()))
        self.assertEqual(result.errors, [])
        self.assertEqual(result.warnings, [])

    def test_no_root_module_is_one_clear_error(self):
        """Before the cutover the repository has no module specs; check says so once instead of crashing."""
        result = sf.run_checks(mapping_of({"AGENTS.md": SYNTHETIC_AGENTS, "src/x.rs": "", "SPEC_impl.md": "old"}))
        self.assertEqual(len(result.errors), 1)
        self.assertIn("no root module", result.errors[0])


def check_errors(files: dict[str, str]) -> str:
    return "\n".join(sf.run_checks(mapping_of(files)).errors)


class ShapeAndManifestTest(unittest.TestCase):
    """Checks 1, 2 and 7: module shape, manifests, and every part implemented."""

    def test_module_shape(self):
        """CONTRACT needs INTERNALS, file and directory never both, parts directories non-empty, root has global."""
        files = base_files()
        del files["crates/proto/INTERNALS.md"]
        files["crates/helm/INTERNALS/x.md"] = spec("X")
        del files["CONTRACT/global.md"]
        files["crates/gui/INTERNALS/notes.txt"] = "x"
        errors = check_errors(files)
        self.assertIn("crates/proto: module has a CONTRACT but no INTERNALS", errors)
        self.assertIn("module crates/helm has both INTERNALS.md and INTERNALS/", errors)
        self.assertIn("the root module has no global product part", errors)
        self.assertIn("crates/gui/INTERNALS/notes.txt: a parts directory holds only <part>.md files", errors)

    def test_manifest_references(self):
        """Every name in a manifest must resolve; a misspelled key must not silently drop a declaration."""
        files = base_files()
        files["crates/helm/CONTRACT.md"] = files["crates/helm/CONTRACT.md"].replace(
            'depends = ["crates/proto"]', 'depends = ["crates/nope"]\ndepend = ["x"]\nmixed = ["crates/helm/gone"]'
        ).replace('implements = ["sessions"]', 'implements = ["sessions", "teleport"]')
        files["crates/ntfy/CONTRACT.md"] = files["crates/ntfy/CONTRACT.md"].replace(
            'path = "crates/helm/src/ntfy.rs"\ntag = "move"', 'path = "crates/helm/src/gone.rs"\ntag = "later"')
        errors = check_errors(files)
        self.assertIn("depends names crates/nope, which is not a module", errors)
        self.assertIn("unknown key `depend` in the manifest", errors)
        self.assertIn("implements names 'teleport', which is not a root product part", errors)
        self.assertIn("[[owns]] crates/helm/src/gone.rs needs tag \"move\" or \"permanent\"", errors)
        self.assertIn("[[owns]] path crates/helm/src/gone.rs is not a tracked file", errors)
        self.assertIn("mixed names crates/helm/gone, which is not an existing directory", errors)

    def test_missing_summary_and_unimplemented_part(self):
        """`summary` is required (the map needs it); a part nobody implements is a promise nobody keeps."""
        files = base_files()
        files["crates/proto/CONTRACT.md"] = files["crates/proto/CONTRACT.md"].replace('summary = "Wire."', "")
        files["CONTRACT/orphan.md"] = spec("Orphan")
        errors = check_errors(files)
        self.assertIn("crates/proto/CONTRACT.md: `summary` must be a non-empty string", errors)
        self.assertIn("product part orphan has no implementer", errors)


class ManifestFaultTest(unittest.TestCase):
    """Check 2, fault by fault: each manifest mistake is injected alone into the clean fixture and must be reported.

    `check` is the gate before landing, so a manifest check that silently stopped firing would let routing drift
    without anyone noticing; one row per error message keeps every one of them pinned.
    """

    @staticmethod
    def edit(path: str, old: str, new: str):
        def apply(files):
            assert old in files[path], (path, old)
            files[path] = files[path].replace(old, new, 1)
        return apply

    @staticmethod
    def add(path: str, text: str):
        def apply(files):
            files[path] = text
        return apply

    def test_each_manifest_fault_is_reported(self):
        root_trigger_open = 'open = ["crates/proto", "sessions"]'
        helm_head = 'summary = "The helm."'
        # The helm manifest's last top-level key: a table appended after it cannot capture another key.
        helm_tail = 'exports = ["crates/helm/store"]'

        def bookkeeping(path: str) -> str:
            return f'\n\n[[bookkeeping]]\npath = "{path}"\nreason = "x"'

        ntfy_reason = 'reason = "moves to crates/ntfy later"'
        website_docs = 'page = "website/docs/sessions.mdx"\nparts = ["sessions"]'
        cases = [
            ("trigger opens nothing real", self.edit("CONTRACT/index.md", root_trigger_open,
                                                     'open = ["crates/nothing"]'),
             "trigger wire-format: open names 'crates/nothing', which is no module, part or spec file"),
            ("trigger with an empty open", self.edit("CONTRACT/index.md", root_trigger_open, "open = []"),
             "[[trigger]] wire-format opens nothing"),
            ("trigger without paths or content", self.edit(
                "CONTRACT/index.md",
                'paths = ["crates/proto/src/**"]\ncontent = [\'#\\[derive\\([^)]*Serialize\']\n',
                "",
            ),
             "[[trigger]] wire-format needs `paths` or `content`"),
            ("trigger regex that does not compile", self.edit(
                "CONTRACT/index.md", "content = ['", "content = ['(unclosed', '"), "does not compile"),
            ("trigger outside the root", self.edit(
                "crates/proto/CONTRACT.md", 'summary = "Wire."',
                'summary = "Wire."\n\n[[trigger]]\nname = "x"\nquestion = "q"\npaths = ["a"]\nopen = ["sessions"]'),
             "[[trigger]] belongs only in the root manifest"),
            ("docs page missing", self.edit("website/CONTRACT.md", website_docs,
                                            'page = "website/docs/gone.mdx"\nparts = ["sessions"]'),
             "page website/docs/gone.mdx does not exist"),
            ("docs part missing", self.edit("website/CONTRACT.md", website_docs,
                                            'page = "website/docs/sessions.mdx"\nparts = ["nope"]'),
             "names part 'nope', which does not exist"),
            ("docs outside website", self.edit(
                "crates/proto/CONTRACT.md", 'summary = "Wire."',
                'summary = "Wire."\n\n[[docs]]\npage = "website/docs/sessions.mdx"\nparts = ["sessions"]'),
             "[[docs]] belongs only in the website module's manifest"),
            ("exports a non-child", self.edit("crates/helm/CONTRACT.md", 'exports = ["crates/helm/store"]',
                                              'exports = ["crates/proto"]'),
             "exports names crates/proto, which is not a child module of crates/helm"),
            ("wire_depends on a non-module", self.edit("crates/helm/CONTRACT.md", helm_head,
                                                       helm_head + '\nwire_depends = ["crates/ghost"]'),
             "wire_depends names crates/ghost, which is not a module"),
            ("shared_with a non-module", self.edit("crates/ntfy/CONTRACT.md", ntfy_reason,
                                                   ntfy_reason + '\nshared_with = ["crates/ghost"]'),
             "shared_with names crates/ghost, which is not a module"),
            ("pattern claim", self.edit("crates/ntfy/CONTRACT.md", 'path = "crates/helm/src/ntfy.rs"',
                                        'path = "crates/helm/src/*.rs"'),
             "[[owns]] path crates/helm/src/*.rs is a pattern"),
            ("unknown key in a claim", self.edit("crates/ntfy/CONTRACT.md", ntfy_reason, ntfy_reason + '\nwhy = "x"'),
             "unknown key `why` in [[owns]]"),
            ("empty claim reason", self.edit("crates/ntfy/CONTRACT.md", ntfy_reason, 'reason = ""'),
             "`reason` must be a non-empty string"),
            ("allowance for a missing file", self.edit(
                "crates/helm/CONTRACT.md", 'exports = ["crates/helm/store"]',
                'exports = ["crates/helm/store"]\n\n[[allowance]]\nfile = "GONE.md"\nkind = "size"\nreason = "x"'),
             "[[allowance]] file GONE.md does not exist in crates/helm"),
            ("duplicate allowance for one file and kind", self.edit(
                "crates/helm/CONTRACT.md", 'exports = ["crates/helm/store"]',
                'exports = ["crates/helm/store"]\n\n[[allowance]]\nfile = "INTERNALS.md"\nkind = "size"\nreason = "a"'
                '\n\n[[allowance]]\nfile = "INTERNALS.md"\nkind = "size"\nreason = "b"'),
             "duplicate [[allowance]] for INTERNALS.md kind 'size'"),
            ("allowance without a kind", self.edit(
                "crates/helm/CONTRACT.md", 'exports = ["crates/helm/store"]',
                'exports = ["crates/helm/store"]\n\n[[allowance]]\nfile = "INTERNALS.md"\nreason = "x"'),
             "[[allowance]] INTERNALS.md needs kind \"size\" or \"summary\", has None"),
            # The 15% summary share and its `share` allowances were replaced by the summary caps; a leftover one must
            # fail rather than sit in a manifest looking like it waived something.
            ("allowance of the retired share kind", self.edit(
                "crates/helm/CONTRACT.md", 'exports = ["crates/helm/store"]',
                'exports = ["crates/helm/store"]\n\n[[allowance]]\nfile = "INTERNALS.md"\nkind = "share"\n'
                'reason = "x"'),
             "[[allowance]] INTERNALS.md needs kind \"size\" or \"summary\", has 'share'"),
            ("bookkeeping mark on a missing file", self.edit(
                "crates/helm/CONTRACT.md", helm_tail, helm_tail + bookkeeping("crates/helm/src/gone.txt")),
             "[[bookkeeping]] path crates/helm/src/gone.txt is not a tracked file"),
            ("bookkeeping mark on a missing directory", self.edit(
                "crates/helm/CONTRACT.md", helm_tail, helm_tail + bookkeeping("crates/helm/gone/")),
             "[[bookkeeping]] path crates/helm/gone/ is not an existing directory"),
            ("bookkeeping mark on another module's file", self.edit(
                "crates/helm/CONTRACT.md", helm_tail, helm_tail + bookkeeping("crates/proto/src/lib.rs")),
             "[[bookkeeping]] path crates/proto/src/lib.rs falls to crates/proto, not crates/helm"),
            ("bookkeeping mark on a file another module claims", self.edit(
                "crates/helm/CONTRACT.md", helm_tail, helm_tail + bookkeeping("crates/helm/src/ntfy.rs")),
             "[[bookkeeping]] path crates/helm/src/ntfy.rs falls to crates/ntfy, not crates/helm"),
            ("bookkeeping mark on a child module's directory", self.edit(
                "crates/helm/CONTRACT.md", helm_tail, helm_tail + bookkeeping("crates/helm/store/")),
             "[[bookkeeping]] path crates/helm/store/ falls to module crates/helm/store, not crates/helm"),
            ("bookkeeping mark with an unknown key", self.edit(
                "crates/helm/CONTRACT.md", helm_tail,
                helm_tail + bookkeeping("crates/helm/src/lib.rs") + '\nwhy = "x"'),
             "unknown key `why` in [[bookkeeping]]"),
            ("bookkeeping mark without a reason", self.edit(
                "crates/helm/CONTRACT.md", helm_tail,
                helm_tail + '\n\n[[bookkeeping]]\npath = "crates/helm/src/lib.rs"'),
             "[[bookkeeping]] crates/helm/src/lib.rs `reason` must be a non-empty string"),
            ("duplicate bookkeeping mark", self.edit(
                "crates/helm/CONTRACT.md", helm_tail,
                helm_tail + bookkeeping("crates/helm/src/lib.rs") + bookkeeping("crates/helm/src/lib.rs")),
             "duplicate [[bookkeeping]] for crates/helm/src/lib.rs"),
            ("front matter in an INTERNALS", self.add(
                "crates/helm/INTERNALS.md", spec("Helm internals", {"R-8HE1M": "x"}, 'summary = "no"')),
             "crates/helm/INTERNALS.md: front matter belongs only in"),
            ("front matter in a non-root CONTRACT part", lambda files: files.update({
                "crates/parts/CONTRACT/index.md": spec("Parts", None, 'summary = "Parts."').split("## Summary")[0],
                "crates/parts/CONTRACT/a.md": spec("A", None, 'summary = "no"'),
                "crates/parts/INTERNALS.md": spec("Parts internals"),
            }), "crates/parts/CONTRACT/a.md: front matter belongs only in"),
            ("root part with an unknown kind", self.edit("CONTRACT/global.md", 'kind = "global"', 'kind = "weird"'),
             "kind `weird` is not one of"),
            # A list is unhashable; the check must report it, not crash on the membership test.
            ("root part with a non-string kind", self.edit("CONTRACT/global.md", 'kind = "global"', 'kind = ["area"]'),
             "kind `['area']` is not one of"),
            ("claim with a non-string tag", self.edit("crates/ntfy/CONTRACT.md", 'tag = "move"', 'tag = ["move"]'),
             "needs tag \"move\" or \"permanent\", has ['move']"),
            ("root part with an unknown key", self.edit("CONTRACT/global.md", 'scope = "all"', 'owner = "x"'),
             "unknown front matter key `owner` (root parts take kind, scope)"),
            ("SHARED without participants", self.edit(
                "SHARED/bundle.md", 'participants = ["crates/helm", "crates/gui"]', 'members = ["crates/helm"]'),
             "SHARED/bundle.md: front matter needs `participants"),
            ("SHARED parts naming a missing part", self.edit(
                "SHARED/bundle.md", 'participants = ["crates/helm", "crates/gui"]',
                'participants = ["crates/helm", "crates/gui"]\nparts = ["teleport"]'),
             "SHARED/bundle.md: parts names 'teleport', which is not a root product part"),
            ("SHARED parts that is not a list", self.edit(
                "SHARED/bundle.md", 'participants = ["crates/helm", "crates/gui"]',
                'participants = ["crates/helm", "crates/gui"]\nparts = "sessions"'),
             "SHARED/bundle.md: front matter `parts` must be a list of part names"),
            ("manifest that is not TOML", self.edit("crates/proto/CONTRACT.md", 'summary = "Wire."', "summary = "),
             "crates/proto/CONTRACT.md: front matter is not valid TOML"),
            ("module without a manifest", self.add("crates/proto/CONTRACT.md", spec("Proto", {"R-5PR0T": "x"})),
             "module crates/proto has no manifest"),
        ]
        clean = base_files()
        self.assertEqual(check_errors(clean), "", "premise: the fixture is clean before each injection")
        for name, mutate, expected in cases:
            with self.subTest(name):
                files = base_files()
                mutate(files)
                self.assertIn(expected, check_errors(files))


class VisibilityTest(unittest.TestCase):
    """Check 3: dependencies follow the tree like Rust visibility, so no module reaches into another's internals."""

    def setUp(self):
        files = {"AGENTS.md": SYNTHETIC_AGENTS, "SPEC_impl.md": "x"}
        files["CONTRACT/index.md"] = '+++\nsummary = "r"\n+++\n\n# R\n'
        files["CONTRACT/global.md"] = spec("G")
        files["INTERNALS.md"] = spec("I")
        layout = {"a": "", "a/x": "", "a/y": "", "b": 'exports = ["b/open"]', "b/open": "", "b/closed": ""}
        for path, extra in layout.items():
            files[f"{path}/CONTRACT.md"] = spec(path, None, f'summary = "{path}"\n{extra}')
            files[f"{path}/INTERNALS.md"] = spec(path)
        self.mapping = mapping_of(files)

    def test_visibility_rules(self):
        """Sibling, ancestor's sibling and own descendant are fine; a cousin needs its parent to export it."""
        allowed = [("a/x", "a/y"), ("a/x", "b"), ("a", "a/x"), ("a/x", "b/open")]
        for module, dependency in allowed:
            self.assertIsNone(sf.visibility_error(self.mapping, module, dependency), (module, dependency))
        self.assertEqual(sf.visibility_error(self.mapping, "a/x", "b/closed"),
                         "a/x depends on b/closed, but b does not export b/closed")

    def test_wire_dependencies_are_exempt(self):
        """Wire-level dependencies cross subtrees by nature (supervisor and helm), so they skip visibility."""
        files = {p: self.mapping.tree.read(p) for p in self.mapping.tree.paths}
        files["a/x/CONTRACT.md"] = spec("ax", None, 'summary = "ax"\nwire_depends = ["b/closed"]')
        self.assertEqual(sf.run_checks(mapping_of(files)).errors, [])
        files["a/x/CONTRACT.md"] = spec("ax", None, 'summary = "ax"\ndepends = ["b/closed"]')
        self.assertIn("b does not export b/closed", check_errors(files))


class BudgetTest(unittest.TestCase):
    """Check 8: budgets keep files readable whole; an allowance records an accepted overflow instead of a redesign."""

    def test_internals_budget_and_allowance(self):
        """INTERNALS over 20 KB below the root fails; an `[[allowance]]` for the file in the manifest waives it."""
        files = base_files()
        long_detail = "y" * (sf.INTERNALS_BUDGET + 10)
        files["crates/helm/INTERNALS.md"] = spec("Helm internals", {"R-8HE1M": "One actor."},
                                                 details={"R-8HE1M": long_detail})
        self.assertIn("crates/helm/INTERNALS.md: INTERNALS is", check_errors(files))
        files["crates/helm/CONTRACT.md"] = files["crates/helm/CONTRACT.md"].replace(
            'exports = ["crates/helm/store"]',
            'exports = ["crates/helm/store"]\n\n[[allowance]]\nfile = "INTERNALS.md"\nkind = "size"\n'
            'reason = "split pending"')
        self.assertEqual(check_errors(files), "")

    @staticmethod
    def with_summary(rule_id: str, size: int, manifest: str | None = None) -> str:
        """A spec file with the one rule `rule_id` whose `## Summary` section measures exactly `size` bytes.

        The cap counts the section's bytes, not the rule text's, so the filler is sized against a measurement of the
        same file rather than computed from the grammar. Callers pass the rule ID the replaced fixture file had, so
        the fixture's IDs stay unique.
        """
        def render(filler: int) -> str:
            return spec("T", {rule_id: "z" * filler}, manifest)

        measured = sf.parse_spec("x.md", render(100), "internals").summary_bytes
        text = render(100 + size - measured)
        assert sf.parse_spec("x.md", text, "internals").summary_bytes == size
        return text

    def test_a_summary_over_its_cap_fails_and_one_at_it_passes(self):
        """The caps bound what every listing asks to be read in full, so each kind's boundary is pinned to the byte.

        Spec: a module CONTRACT's summary may hold 2.5 KB, a module INTERNALS's 3 KB and a product part's 5 KB; one
        byte more fails with the unit, its size and the bytes over, however small the rest of the file is.
        """
        cases = [
            ("crates/proto/CONTRACT.md", "R-5PR0T", sf.CONTRACT_SUMMARY_CAP, 'summary = "Wire."',
             "CONTRACT summary is", "2.5 KB"),
            ("crates/proto/INTERNALS.md", "R-6PR0T", sf.INTERNALS_SUMMARY_CAP, None, "INTERNALS summary is", "3.0 KB"),
            ("CONTRACT/sessions.md", "R-1SE55", sf.PART_SUMMARY_CAP, None, "product part sessions summary is",
             "5.0 KB"),
        ]
        for path, rule_id, cap, manifest, what, cap_text in cases:
            with self.subTest(path):
                files = base_files()
                files[path] = self.with_summary(rule_id, cap, manifest)
                self.assertEqual(check_errors(files), "")
                files[path] = self.with_summary(rule_id, cap + 1, manifest)
                self.assertIn(
                    f"{path}: {what} {sf.kb(cap + 1)}, 1 bytes over its {cap_text} summary cap; shorten summary "
                    f"lines or record a [[allowance]] with kind = \"summary\"", check_errors(files))

    def test_files_everyone_reads_in_full_and_shared_contracts_have_no_summary_cap(self):
        """Capping what everyone reads whole anyway would only collect allowances.

        Spec: root INTERNALS and the global part have no summary cap (only their byte budgets), and neither has a
        SHARED contract.
        """
        files = base_files()
        files["INTERNALS.md"] = self.with_summary("R-3PR1N", 20 * sf.KB)
        files["CONTRACT/global.md"] = self.with_summary("R-0G10B", 15 * sf.KB, 'kind = "global"\nscope = "all"')
        files["SHARED/bundle.md"] = self.with_summary(
            "R-4BND1", 10 * sf.KB, 'participants = ["crates/helm", "crates/gui"]')
        self.assertEqual(check_errors(files), "")

    def test_a_module_split_into_parts_is_capped_as_a_whole(self):
        """A listing that names a module asks for every part of its CONTRACT, so the cap counts them together.

        Spec: the summaries of a module's CONTRACT parts and its index's intro add up against one 2.5 KB cap, reported
        and waived under the unit name `CONTRACT`.
        """
        files = base_files()
        manifest = 'summary = "Parts."'
        files.update({
            "crates/parts/CONTRACT/index.md": spec("Parts", None, manifest).split("## Summary")[0],
            "crates/parts/CONTRACT/a.md": spec("A", {"R-AAAA1": "a" * 1300}),
            "crates/parts/CONTRACT/b.md": spec("B", {"R-BBBB1": "b" * 1300}),
            "crates/parts/INTERNALS.md": spec("Parts internals"),
        })
        mapping = mapping_of(files)
        each = [mapping.specs[f"crates/parts/CONTRACT/{n}.md"].summary_bytes for n in ("index", "a", "b")]
        self.assertTrue(all(size < sf.CONTRACT_SUMMARY_CAP for size in each), "premise: every file is under the cap")
        self.assertGreater(sum(each), sf.CONTRACT_SUMMARY_CAP, "premise: together they are over it")
        self.assertIn("crates/parts/CONTRACT: CONTRACT summary is", check_errors(files))
        files["crates/parts/CONTRACT/index.md"] = spec(
            "Parts", None, manifest + '\n\n[[allowance]]\nfile = "CONTRACT/"\nkind = "summary"\nreason = "x"',
        ).split("## Summary")[0]
        self.assertEqual(check_errors(files), "")

    def test_each_allowance_kind_waives_only_its_own_dimension(self):
        """An oversized file and a bloated summary have different fixes, so one allowance must not hide the other.

        Spec: `kind = "size"` waives only the byte budget, `kind = "summary"` only the summary cap; each message says
        which limit is over and by how many bytes.
        """
        files = base_files()
        files["crates/helm/INTERNALS.md"] = spec(
            "Helm internals", {"R-8HE1M": "z" * 4000}, details={"R-8HE1M": "d" * (sf.INTERNALS_BUDGET)})
        size = len(files["crates/helm/INTERNALS.md"].encode())
        summary = mapping_of(files).specs["crates/helm/INTERNALS.md"].summary_bytes
        errors = check_errors(files)
        self.assertIn(f"INTERNALS is {sf.kb(size)}, {size - sf.INTERNALS_BUDGET} bytes over its 20.0 KB size budget",
                      errors)
        self.assertIn(f"INTERNALS summary is {sf.kb(summary)}, {summary - sf.INTERNALS_SUMMARY_CAP} bytes over its "
                      "3.0 KB summary cap", errors)

        def allow(kind):
            changed = dict(files)
            changed["crates/helm/CONTRACT.md"] = files["crates/helm/CONTRACT.md"].replace(
                'exports = ["crates/helm/store"]',
                f'exports = ["crates/helm/store"]\n\n[[allowance]]\nfile = "INTERNALS.md"\nkind = "{kind}"\n'
                'reason = "accepted"')
            return check_errors(changed)

        size_only = allow("size")
        self.assertNotIn("size budget", size_only)
        self.assertIn("summary cap", size_only)
        summary_only = allow("summary")
        self.assertIn("size budget", summary_only)
        self.assertNotIn("summary cap", summary_only)
        both = dict(files)
        both["crates/helm/CONTRACT.md"] = files["crates/helm/CONTRACT.md"].replace(
            'exports = ["crates/helm/store"]',
            'exports = ["crates/helm/store"]\n\n[[allowance]]\nfile = "INTERNALS.md"\nkind = "size"\nreason = "a"'
            '\n\n[[allowance]]\nfile = "INTERNALS.md"\nkind = "summary"\nreason = "b"')
        self.assertEqual(check_errors(both), "", "one allowance of each kind for one file is not a duplicate")

    def test_an_allowance_that_waives_nothing_fails(self):
        """A `summary` allowance records no ceiling, so one left behind after its summary shrank would waive the next
        overflow of any size; a stale `size` allowance would hide a regrowth the same way.

        Spec: an allowance fails `check`, saying why and to remove it, when its unit is within that limit (to the
        byte: at the limit is within), when the unit has no such limit (a summary cap on root INTERNALS or the global
        part), or when `file` names no unit check 8 measures (one part of a module split into parts). The same
        allowances on units over their limits pass.
        """
        def allow(files, manifest: str, anchor: str, file: str, kind: str) -> None:
            files[manifest] = files[manifest].replace(
                anchor, f'{anchor}\n\n[[allowance]]\nfile = "{file}"\nkind = "{kind}"\nreason = "x"', 1)

        helm, helm_tail = "crates/helm/CONTRACT.md", 'exports = ["crates/helm/store"]'
        root, root_tail = "CONTRACT/index.md", 'open = ["crates/proto", "sessions"]'
        parts_manifest = 'summary = "Parts."'

        def with_parts(files) -> None:
            files.update({
                "crates/parts/CONTRACT/index.md": spec("Parts", None, parts_manifest).split("## Summary")[0],
                "crates/parts/CONTRACT/a.md": spec("A", {"R-AAAA1": "a"}),
                "crates/parts/INTERNALS.md": spec("Parts internals"),
            })

        def at_cap(files) -> None:
            files["crates/helm/INTERNALS.md"] = self.with_summary("R-8HE1M", sf.INTERNALS_SUMMARY_CAP)

        def at_budget(files) -> None:
            text = spec("Helm internals", {"R-8HE1M": "One actor per host."}, details={"R-8HE1M": "d"})
            files["crates/helm/INTERNALS.md"] = text.replace("\nd\n", "\n" + "d" * (sf.INTERNALS_BUDGET - len(text) + 1)
                                                             + "\n")

        cases = [
            ("summary within its cap", at_cap, (helm, helm_tail, "INTERNALS.md", "summary"),
             f"{helm}: [[allowance]] INTERNALS.md kind 'summary' waives nothing: INTERNALS summary is 3.0 KB, within "
             "its 3.0 KB summary cap; remove the allowance"),
            ("size within its budget", at_budget, (helm, helm_tail, "INTERNALS.md", "size"),
             f"{helm}: [[allowance]] INTERNALS.md kind 'size' waives nothing: INTERNALS is 20.0 KB, within its 20.0 KB "
             "size budget; remove the allowance"),
            ("summary on root INTERNALS", None, (root, root_tail, "INTERNALS.md", "summary"),
             f"{root}: [[allowance]] INTERNALS.md kind 'summary' waives nothing: root INTERNALS has no summary cap; "
             "remove the allowance"),
            ("summary on the global part", None, (root, root_tail, "CONTRACT/global.md", "summary"),
             "waives nothing: product part global has no summary cap"),
            ("one part of a split module", with_parts,
             ("crates/parts/CONTRACT/index.md", parts_manifest, "CONTRACT/a.md", "summary"),
             "crates/parts/CONTRACT/index.md: [[allowance]] CONTRACT/a.md kind 'summary' waives nothing: it names no "
             "unit check 8 measures"),
        ]
        for name, prepare, (manifest, anchor, file, kind), expected in cases:
            with self.subTest(name):
                files = base_files()
                if prepare:
                    prepare(files)
                self.assertEqual(check_errors(files), "", "premise: the unit itself needs no allowance")
                allow(files, manifest, anchor, file, kind)
                self.assertIn(expected, check_errors(files))

        over = base_files()
        over["crates/helm/INTERNALS.md"] = self.with_summary("R-8HE1M", sf.INTERNALS_SUMMARY_CAP + 1)
        allow(over, helm, helm_tail, "INTERNALS.md", "summary")
        self.assertEqual(check_errors(over), "", "an allowance that waives an overflow is no error")

    def test_budgets_and_listing_sizes_exclude_front_matter(self):
        """Exact claims make manifests long; the manifest is routing data, so it must not count as spec text.

        Spec: byte budgets, summary caps, must-read and DETAILS measure a spec file without its TOML front matter. A
        CONTRACT whose front matter alone is over its byte budget and its summary cap passes; one whose body is over
        fails.
        """
        files = base_files()
        claims = "".join(
            f'\n[[owns]]\npath = "crates/helm/src/claimed/f{i:03d}.rs"\ntag = "move"\nreason = "moves to proto"\n'
            for i in range(250))
        files.update({f"crates/helm/src/claimed/f{i:03d}.rs": "// x\n" for i in range(250)})
        files["crates/proto/CONTRACT.md"] = spec("Proto", {"R-5PR0T": "Frames are length prefixed."},
                                                 'summary = "Wire."\n' + claims)
        whole = len(files["crates/proto/CONTRACT.md"].encode())
        self.assertGreater(len(claims.encode()), sf.CONTRACT_BUDGET, "premise: the front matter alone is over budget")
        mapping = mapping_of(files)
        self.assertEqual(sf.run_checks(mapping).errors, [])
        body = mapping.specs["crates/proto/CONTRACT.md"].bytes
        self.assertLess(body, 1024)
        self.assertGreater(whole, sf.CONTRACT_BUDGET, "premise: the file as a whole is over budget")
        listed = entry(sf.resolve(mapping, ["crates/helm/src/lib.rs"]), "crates/proto/CONTRACT.md")
        self.assertEqual(listed.bytes, body)
        self.assertEqual(listed.detail_bytes, body - listed.index_bytes)

        files["crates/proto/CONTRACT.md"] = spec(
            "Proto", {"R-5PR0T": "Frames are length prefixed."}, 'summary = "Wire."\n' + claims,
            details={"R-5PR0T": "d" * sf.CONTRACT_BUDGET})
        self.assertIn("crates/proto/CONTRACT.md: CONTRACT is", check_errors(files))

    def test_root_part_budget(self):
        """Root parts have their own budgets; the global part's is tighter because everyone reads it whole."""
        files = base_files()
        files["CONTRACT/global.md"] = spec(
            "Global", {"R-0G10B": "Never."}, details={"R-0G10B": "g" * sf.GLOBAL_PART_BUDGET}
        )
        self.assertIn("CONTRACT/global.md: product part global is", check_errors(files))

    def test_root_internals_and_an_ordinary_part_have_their_own_budgets(self):
        """Only the global part's budget was pinned, so the root INTERNALS and every other product part could stop
        being measured without a test noticing.

        Spec: root INTERNALS over 25 KB fails as `root INTERNALS`, and a non-global part over 25 KB fails as
        `product part <name>`; each passes at exactly its budget and fails one byte over it.
        """
        cases = [
            ("INTERNALS.md", "Principles", "R-3PR1N", sf.ROOT_INTERNALS_BUDGET, "INTERNALS.md: root INTERNALS is"),
            ("CONTRACT/sessions.md", "Sessions", "R-1SE55", sf.ROOT_PART_BUDGET,
             "CONTRACT/sessions.md: product part sessions is"),
        ]
        for path, title, rule_id, budget, error in cases:
            with self.subTest(path):
                files = base_files()

                def sized(size: int) -> str:
                    text = spec(title, {rule_id: "x"}, details={rule_id: ""})
                    return spec(title, {rule_id: "x"}, details={rule_id: "d" * (size - len(text.encode()))})

                files[path] = sized(budget)
                self.assertEqual(len(files[path].encode()), budget, "premise: exactly at the budget")
                self.assertNotIn(error, check_errors(files))
                files[path] = sized(budget + 1)
                self.assertIn(f"{error} {sf.kb(budget + 1)}, 1 bytes over", check_errors(files))

    def test_a_module_split_into_parts_is_budgeted_as_a_whole(self):
        """A listing that names a split module asks for every part, so measuring each part alone would let the module
        grow far past its budget in parts that each look small.

        Spec: below the root, the bytes of a module's CONTRACT parts add up against the 15 KB CONTRACT budget, and of
        its INTERNALS parts against the 20 KB INTERNALS budget, each reported under the unit name `CONTRACT` or
        `INTERNALS`; a `size` allowance for that directory waives it.
        """
        manifest = 'summary = "Parts."'

        def parts_files(kind: str, budget: int, allowance: str = "") -> dict[str, str]:
            files = base_files()
            half = budget // 2 + 100
            # The split side is `kind`; the other side is one file. A CONTRACT split keeps its manifest in the index.
            if kind == "CONTRACT":
                files["crates/parts/CONTRACT/index.md"] = spec(
                    "Parts", None, manifest + allowance).split("## Summary")[0]
                files["crates/parts/INTERNALS.md"] = spec("Parts internals")
            else:
                files["crates/parts/CONTRACT.md"] = spec("Parts", None, manifest + allowance)
            files.update({
                f"crates/parts/{kind}/a.md": spec("A", {"R-AAAA1": "a"}, details={"R-AAAA1": "a" * half}),
                f"crates/parts/{kind}/b.md": spec("B", {"R-BBBB1": "b"}, details={"R-BBBB1": "b" * half}),
            })
            return files

        for kind, budget in (("CONTRACT", sf.CONTRACT_BUDGET), ("INTERNALS", sf.INTERNALS_BUDGET)):
            with self.subTest(kind):
                files = parts_files(kind, budget)
                specs = mapping_of(files).specs
                parts = [specs[f"crates/parts/{kind}/{n}.md"].bytes for n in ("a", "b")]
                self.assertTrue(all(size < budget for size in parts), "premise: every part is under the budget")
                self.assertGreater(sum(parts), budget, "premise: together they are over it")
                self.assertIn(f"crates/parts/{kind}: {kind} is", check_errors(files))
                waived = parts_files(kind, budget, f'\n\n[[allowance]]\nfile = "{kind}/"\nkind = "size"\nreason = "x"')
                self.assertEqual(check_errors(waived), "")


class ReferenceChecksTest(unittest.TestCase):
    """Checks 5, 6, 9, 10 and 12: everything a spec names must exist, and every citation must resolve."""

    def test_paired_citations_check_each_live_id_in_the_named_file(self):
        """A move can leave both the ID and the old file valid. Check their relationship in both directions.

        Like the journal's two-ID citation, one path can govern several rules. The diagnostic belongs on the
        offending ID's line, even when the path is in a previous comment or the target no longer exists.
        """
        files = base_files()
        path = "crates/helm/src/lib.rs"
        files[path] = (
            "//! (`crates/helm/CONTRACT.md`, R-7HE1M)\n"
            "/// (INTERNALS.md, R-8HE1M and\n"
            "/// `R-7HE1M`)\n"
            "// R-8HE1M in `../CONTRACT.md`\n"
            "// R-7HE1M (`crates/gone/CONTRACT.md`)\n"
            "// `crates/proto/CONTRACT.md` (`R-7HE1M`)\n"
            "// (`R-7HE1M`, `crates/helm/INTERNALS.md`)\n"
            "// R-5PR0T and R-7HE1M (`crates/helm/CONTRACT.md`)\n"
            "// (R-5PR0T, R-7HE1M in `crates/helm/CONTRACT.md`)\n"
            "// R-5PR0T in CONTRACT.md, R-7HE1M in CONTRACT.md.\n"
            "// CONTRACT.md, R-5PR0T, INTERNALS.md, R-8HE1M.\n"
        )
        self.assertEqual(sf.run_checks(mapping_of(files)).errors, [
            f"{path}:3: cites R-7HE1M in INTERNALS.md (crates/helm/INTERNALS.md), defined in crates/helm/CONTRACT.md",
            f"{path}:4: cites R-8HE1M in ../CONTRACT.md (crates/helm/CONTRACT.md), defined in crates/helm/INTERNALS.md",
            f"{path}:5: cites R-7HE1M in crates/gone/CONTRACT.md, defined in crates/helm/CONTRACT.md",
            f"{path}:6: cites R-7HE1M in crates/proto/CONTRACT.md, defined in crates/helm/CONTRACT.md",
            f"{path}:7: cites R-7HE1M in crates/helm/INTERNALS.md, defined in crates/helm/CONTRACT.md",
            f"{path}:8: cites R-5PR0T in crates/helm/CONTRACT.md, defined in crates/proto/CONTRACT.md",
            f"{path}:9: cites R-5PR0T in crates/helm/CONTRACT.md, defined in crates/proto/CONTRACT.md",
            f"{path}:10: cites R-5PR0T in CONTRACT.md (crates/helm/CONTRACT.md), defined in crates/proto/CONTRACT.md",
            f"{path}:11: cites R-5PR0T in CONTRACT.md (crates/helm/CONTRACT.md), defined in crates/proto/CONTRACT.md",
        ])

    def test_comment_citations_follow_the_claim_even_outside_the_owner(self):
        """A source file can live in a sibling's directory. Local names follow its owner in the checked tree.

        Comment markers in string literals are data. A real citation after a nested block comment still counts.
        """
        files = base_files()
        path = "crates/helm/src/ntfy.rs"
        files[path] = (
            'let a = "// CONTRACT.md, R-7HE1M";\n'
            'let b = br##"quoted "# /* CONTRACT.md, R-7HE1M */"##;\n'
            '/* outer /* inner */ CONTRACT.md, R-7HE1M */\n'
        )
        self.assertEqual(check_errors(files), f"{path}:3: cites R-7HE1M in CONTRACT.md (crates/ntfy/CONTRACT.md), "
                         "defined in crates/helm/CONTRACT.md")

    def test_live_rule_pairs_stop_at_another_clause_or_qualifier(self):
        """The sweep contract uses a semicolon to switch subjects. Neither that ID nor an independently
        qualified ID belongs to the preceding path. Examples in fences and historical prose are outside check 6's
        path check, but an adjacent backticked citation in the current rule must still be checked.
        """
        files = base_files()
        path = "crates/helm/INTERNALS.md"
        files["notes.md"] = "CONTRACT.md, R-8HE1M\n"
        files[path] = spec("HI", {"R-8HE1M": "(CONTRACT.md, R-7HE1M; R-5PR0T)"}, details={"R-8HE1M": (
            "`CONTRACT.md`, R-7HE1M and `R-5PR0T` in `crates/proto/CONTRACT.md`.\n"
            "R-5PR0T, `CONTRACT.md` R-7HE1M. Also `CONTRACT.md` discusses R-5PR0T.\n"
            "```\nCONTRACT.md, R-5PR0T\n```\n"
            "`CONTRACT.md` `R-5PR0T`"
        )})
        self.assertEqual(check_errors(files), f"{path}:16: cites R-5PR0T in CONTRACT.md (crates/helm/CONTRACT.md), "
                         "defined in crates/proto/CONTRACT.md")

    def test_script_fixtures_do_not_count_as_comments(self):
        """Installer tests embed scripts and review tools embed Markdown. Only the enclosing program's real
        comments should be diagnosed, including after a multi-line literal that looks like another program.
        """
        for extension, literal, marker in [
            ("sh", "cat <<'END'\n# CONTRACT.md, R-8HE1M\nEND", "#"),
            ("sh", "echo 'output\n# CONTRACT.md, R-8HE1M\n'", "#"),
            ("py", 'text = """\n# CONTRACT.md, R-8HE1M\n"""', "#"),
            ("ts", "const text = `\n// CONTRACT.md, R-8HE1M\n`;", "//"),
            ("js", "x.replace(/'/g, '');\n\n", "//"),
            ("yml", "run: |\n  # CONTRACT.md, R-8HE1M\n  echo done", "#"),
            ("toml", 'text = """\n# CONTRACT.md, R-8HE1M\n"""', "#"),
        ]:
            with self.subTest(literal=literal):
                files = base_files()
                path = f"crates/helm/example.{extension}"
                files[path] = f"{literal}\n{marker} CONTRACT.md, R-8HE1M\n"
                self.assertEqual(check_errors(files), f"{path}:4: cites R-8HE1M in CONTRACT.md (crates/helm/CONTRACT.md), "
                                 "defined in crates/helm/INTERNALS.md")

    def test_citation_paths_do_not_guess_between_competing_readings(self):
        """A path that exists at both the root and the module, a list of sources and a bare neighboring ID
        give too little evidence. An ID with its own qualifier still points to the named file.
        """
        files = base_files()
        files["store/CONTRACT.md"] = spec("Local", manifest='summary = "Local."')
        files["store/INTERNALS.md"] = spec("Local internals")
        files["crates/helm/src/lib.rs"] = (
            "// (store/CONTRACT.md, R-7HE1M)\n"
            "// The sources are `CONTRACT.md`, R-5PR0T (frames), this module's `INTERNALS.md` and the tests.\n"
            "// R-7HE1M, `CONTRACT/alerts.md` and `CONTRACT/sessions.md`.\n"
            "// (CONTRACT.md, R-7HE1M and `R-5PR0T` in `CONTRACT/alerts.md`)\n"
            "// The root `INTERNALS.md` (R-3PR1N) and proto's `CONTRACT.md` (R-5PR0T).\n"
            "// The sources are `CONTRACT.md`, R-5PR0T, `INTERNALS.md` and the tests.\n"
        )
        self.assertEqual(check_errors(files), "crates/helm/src/lib.rs:4: cites R-5PR0T in CONTRACT/alerts.md, "
                         "defined in crates/proto/CONTRACT.md")

    def test_a_test_name_must_appear_as_a_whole_word(self):
        """A substring match let `test:...::restart` pass against a file that only holds `restart_keeps_conversation`,
        so a rule could name a test that does not exist and still pass check 5.

        Spec: a `test:` or `lint:` name is found only as a whole word (word characters do not continue it on either
        side); a name that starts or ends in punctuation still matches where it stands.
        """
        files = base_files()
        files["crates/helm/tests/basic.rs"] = "fn restart_keeps_conversation() {}\nit('keeps it: twice', () => {})\n"
        files["crates/helm/INTERNALS.md"] = spec("HI", {"R-8HE1M": "x"}, enforced="test:tests/basic.rs::restart")
        self.assertIn("crates/helm/tests/basic.rs does not contain restart", check_errors(files))
        whole = "test:tests/basic.rs::restart_keeps_conversation, test:tests/basic.rs::'keeps it: twice'"
        files["crates/helm/INTERNALS.md"] = spec("HI", {"R-8HE1M": "x"}, enforced=whole)
        self.assertEqual(check_errors(files), "")
        self.assertFalse(sf.names_symbol("xrestart restart_x", "restart"))
        self.assertTrue(sf.names_symbol("fn restart() {}", "restart"))
        # A real whole-word occurrence after an earlier substring-only hit must still be found, and Unicode word
        # characters must bound symbols just like regex `\\w`.
        self.assertTrue(sf.names_symbol("restart_keeps_conversation\nfn restart() {}", "restart"))
        self.assertFalse(sf.names_symbol("caférestart restarté", "restart"))
        self.assertTrue(sf.names_symbol("café restart é", "restart"))
        self.assertTrue(sf.names_symbol("", ""))
        self.assertFalse(sf.names_symbol("ab", ""))

    def test_rule_citation_fast_scan_preserves_line_numbers_and_word_boundaries(self):
        """Check 6 scans whole files without splitting lines; it must still report exact 1-based line numbers for
        every unresolved citation and honor Unicode word boundaries identically to `\\bR-...\\b`.

        Spec: multiple unresolved citations across lines and on the same line carry exact line numbers; citations
        abutting ASCII or Unicode word characters are not treated as rule citations.
        """
        files = base_files()
        files["crates/helm/src/lib.rs"] = (
            "// line 1 ok\n"
            "// xR-ZZZZ1 and R-ZZZZ2x and éR-ZZZZ3 and R-ZZZZ4é are not citations\n"
            "// real misses: R-ZZZZ5 and R-ZZZZ6\n"
            "// another miss on line 4: R-ZZZZ7 (plus placeholder R-XXXXX)\n"
        )
        errors = sf.run_checks(sf.load_mapping(sf.Tree.from_dict(files))).errors
        citation_errors = [e for e in errors if "crates/helm/src/lib.rs:" in e]
        self.assertEqual(
            citation_errors,
            [
                "crates/helm/src/lib.rs:3: cites R-ZZZZ5, which is no rule and not retired",
                "crates/helm/src/lib.rs:3: cites R-ZZZZ6, which is no rule and not retired",
                "crates/helm/src/lib.rs:4: cites R-ZZZZ7, which is no rule and not retired",
            ],
        )

    def test_history_word_fast_filter_preserves_overlapping_matches(self):
        """Check 13 pre-filters rules before running its regexes; overlapping version patterns (such as `0.1.2`
        matching both `\\d+.\\d+.\\d+` and `0.\\d+`) must still report every matching hit.

        Spec: `_history_word_hits` returns the exact same sorted match set as running every pattern in
        `HISTORY_WORDS` directly.
        """
        samples = [
            "Updated on 2026-01-02 in Protocol 99 adds foo.",
            "Since 0.1.2 and v1.2.3 this no longer uses the old app or reference commit.",
            "Plain rule with 200 ms timeout and versionless prose.",
        ]
        for sample in samples:
            expected = sorted({m.group() for p in sf.HISTORY_WORDS for m in p.finditer(sample)})
            self.assertEqual(sf._history_word_hits(sample), expected)

    def test_enforced_by_targets_exist(self):
        """An enforced_by link to a deleted test is a rule nobody enforces any more."""
        files = base_files()
        files["crates/helm/tests/basic.rs"] = "fn restart_keeps() {}\n"
        good = "test:crates/helm/tests/basic.rs::restart_keeps, check:deflake/run.py --all"
        files["crates/helm/INTERNALS.md"] = spec("HI", {"R-8HE1M": "x"}, enforced=good)
        self.assertEqual(check_errors(files), "")
        bad = "test:crates/helm/tests/basic.rs::missing_test, lint:gone.toml::X, check:scripts/gone.py"
        files["crates/helm/INTERNALS.md"] = spec("HI", {"R-8HE1M": "x"}, enforced=bad)
        errors = check_errors(files)
        self.assertIn("does not contain missing_test", errors)
        self.assertIn("gone.toml does not exist", errors)
        self.assertIn("scripts/gone.py does not exist", errors)

    def test_enforced_by_paths_are_module_relative_first(self):
        """A module's rules name its own tests briefly; the root fallback keeps repo-wide scripts working.

        Spec: test:/lint:/check: paths resolve relative to the spec's module directory first, then the
        repository root; a path that exists both ways is ambiguous and an error.
        """
        files = base_files()
        files["crates/helm/tests/basic.rs"] = "fn restart_keeps() {}\n"
        files["crates/helm/check.py"] = "# check\n"
        enforced = "test:tests/basic.rs::restart_keeps, check:check.py --strict, check:deflake/run.py"
        files["crates/helm/INTERNALS.md"] = spec("HI", {"R-8HE1M": "x"}, enforced=enforced)
        self.assertEqual(check_errors(files), "")
        files["tests/basic.rs"] = "fn restart_keeps() {}\n"
        files["check.py"] = "# root check\n"
        errors = check_errors(files)
        self.assertIn("tests/basic.rs is ambiguous: both crates/helm/tests/basic.rs (module-relative) and "
                      "tests/basic.rs (from the root) exist", errors)
        self.assertIn("check.py is ambiguous", errors)
        self.assertIn("write /tests/basic.rs for the root file", errors)
        # A leading / names the root file explicitly, which resolves the ambiguity; it never falls back to
        # the module directory, so a missing root file is an error even when the module has one.
        rooted = "test:/tests/basic.rs::restart_keeps, check:/check.py, test:tests/basic.rs::restart_keeps"
        files["tests/basic.rs"] = "fn other() {}\n"
        files["crates/helm/INTERNALS.md"] = spec("HI", {"R-8HE1M": "x"}, enforced=rooted)
        errors = check_errors(files)
        self.assertIn("/tests/basic.rs::restart_keeps: tests/basic.rs does not contain restart_keeps", errors)
        self.assertNotIn("/check.py", errors)
        del files["check.py"]
        files["crates/helm/INTERNALS.md"] = spec("HI", {"R-8HE1M": "x"}, enforced="check:/check.py")
        self.assertIn("/check.py does not exist from the repository root", check_errors(files))
        files["crates/helm/INTERNALS.md"] = spec("HI", {"R-8HE1M": "x"}, enforced="test:tests/gone.rs::x")
        self.assertIn("tests/gone.rs does not exist (relative to crates/helm/ or from the repository root)",
                      check_errors(files))

    def test_rule_citations_resolve_including_retired_ids(self):
        """A grep for an ID must land on a rule; a retired ID resolves through its history file instead."""
        files = base_files()
        files["crates/helm/src/lib.rs"] = "// R-7HE1M and retired R-ZZZZ9 and placeholder R-XXXXX\n"
        self.assertEqual(check_errors(files), "")
        files["crates/helm/src/lib.rs"] += "// R-QQQQ1 is unknown; XR-QQQQ2 and R-QQQQ33 are not citations\n"
        files["spec-lore/frozen/SPEC.md"] = "R-QQQQ7 in frozen text\n"
        # The migration ledger records pre-minted IDs that were merged away and never became rules (provenance data,
        # not citations); without the exemption every such ID would fail the check forever.
        files["spec-lore/ledger/ledger.jsonl"] = '{"ob": "I0001.1", "detail": "merged; pre-minted R-QQQQ8 unused"}\n'
        errors = check_errors(files)
        self.assertIn("crates/helm/src/lib.rs:2: cites R-QQQQ1, which is no rule", errors)
        self.assertNotIn("QQQQ2", errors)
        self.assertNotIn("QQQQ3", errors)
        self.assertNotIn("QQQQ7", errors)
        self.assertNotIn("QQQQ8", errors)

    def test_unlanded_plan_reports_exempt_from_rule_citations_until_landed(self):
        """A delivered plan report lands on main before its PRs do (and stays on main if landing bounces the plan
        back to pending), so citing a rule ID minted in those unlanded PRs must not fail `spec-for check` on main.

        Spec: `plans/reports/<slug>.report.md` is exempt from check 6 while `<slug>.md` has a `- [<state>] ` entry in
        `plans/queue/INDEX.md`; once `<slug>.md` leaves `INDEX.md` (landed), its report is checked like any other file.
        Plan instructions and reports only mentioned in `INDEX.md` prose are never exempt.
        """
        files = base_files()
        files["plans/queue/INDEX.md"] = (
            "# Queue\n\n"
            "Prose mentioning `prose-only.md` is not an entry.\n"
            "- [complete] `alpha.md` — delivered, awaiting landing\n"
            "- [pending] `beta.md` — bounced back from landing\n"
            "- [in-flight abc123] `gamma.md` — resumed after answer\n"
        )
        files["plans/reports/alpha.report.md"] = "New rule R-QQQ11 defined in PR 1.\n"
        files["plans/reports/beta.report.md"] = "New rule R-QQQ12 defined in PR 1.\n"
        files["plans/reports/gamma.report.md"] = "New rule R-QQQ13 defined in PR 1.\n"
        files["plans/reports/landed.report.md"] = "Typo R-QQQ14 in an already-landed report.\n"
        files["plans/reports/prose-only.report.md"] = "Typo R-QQQ15 in an unlisted report.\n"
        files["plans/queue/beta.md"] = "Plan file citing mistyped R-QQQ16.\n"
        errors = check_errors(files)
        self.assertNotIn("R-QQQ11", errors)
        self.assertNotIn("R-QQQ12", errors)
        self.assertNotIn("R-QQQ13", errors)
        self.assertIn("plans/reports/landed.report.md:1: cites R-QQQ14, which is no rule", errors)
        self.assertIn("plans/reports/prose-only.report.md:1: cites R-QQQ15, which is no rule", errors)
        self.assertIn("plans/queue/beta.md:1: cites R-QQQ16, which is no rule", errors)
        # Once alpha lands and leaves INDEX.md, its report is no longer exempt.
        files["plans/queue/INDEX.md"] = files["plans/queue/INDEX.md"].replace(
            "- [complete] `alpha.md` — delivered, awaiting landing\n", ""
        )
        errors_after = check_errors(files)
        self.assertIn("plans/reports/alpha.report.md:1: cites R-QQQ11, which is no rule", errors_after)

    def test_blocked_question_can_name_a_draft_rule_until_landing(self):
        """A question reaches main before the rule it discusses, and answering preserves it verbatim.

        Defer that citation in both forms. Keep checking the goal and the answer at their original lines,
        including other quotes. Once the queue drops the plan, even the question must resolve.
        """
        index = "plans/queue/INDEX.md"
        path = "plans/queue/alpha.md"
        files = base_files()
        files[index] = "- [blocked] `alpha.md` — awaiting an answer\n"
        goal = "Goal R-QQQ11\n\n"
        question = "Blocked while landing on 2026-12-29 (claim abc123).\n\n### Retry\n\nChange R-QQQ12?"
        files[path] = goal + "## Blocked\n\n" + question + "\n\n## More\nR-QQQ13\n"
        errors = check_errors(files)
        self.assertIn(f"{path}:1: cites R-QQQ11", errors)
        self.assertNotIn("R-QQQ12", errors)
        self.assertIn(f"{path}:12: cites R-QQQ13", errors)

        files[index] = "- [in-flight def456] `alpha.md` — resumed\n"
        quoted = "\n".join(("> " + line).rstrip() for line in question.splitlines())
        files[path] = (
            goal + "## Decisions\n\n### 2026-12-29: answer to a blocked question\n\n"
            "The question, as the executor put it:\n\n"
            f"{quoted}\n\nThe maintainer's answer:\n\nKeep R-QQQ14.\n\n> Also R-QQQ15.\n"
        )
        errors = check_errors(files)
        self.assertNotIn("R-QQQ12", errors)
        self.assertIn(f"{path}:17: cites R-QQQ14", errors)
        self.assertIn(f"{path}:19: cites R-QQQ15", errors)
        files[index] = "Formerly `alpha.md`.\n"
        self.assertIn(f"{path}:13: cites R-QQQ12", check_errors(files))

    def test_other_plans_can_record_a_failure_on_a_still_queued_question(self):
        """Landing the observer first must not turn its account of a failed check into another failure.

        Only the ID in the queued question gets that latitude, and only in reports and questions.
        A goal or answer still needs a real rule, and the last landing ends the deferral everywhere.
        """
        files = base_files()
        index = "plans/queue/INDEX.md"
        files[index] = "- [blocked] `alpha.md` — awaiting an answer\n"
        files["plans/queue/alpha.md"] = "## Blocked\n\nChange R-QQQ12?\n"
        report = "plans/reports/beta.report.md"
        files[report] = "## Checks\nFailed on R-QQQ12. Typo R-QQQ13.\n"
        goal = "plans/queue/beta.md"
        files[goal] = (
            "Goal R-QQQ12\n\n## Decisions\n\nThe question, as the executor put it:\n\n"
            "> Failed on R-QQQ12.\n\nThe maintainer's answer:\n\nKeep R-QQQ12.\n"
        )
        errors = check_errors(files)
        self.assertNotIn(f"{report}:2: cites R-QQQ12", errors)
        self.assertIn(f"{report}:2: cites R-QQQ13", errors)
        self.assertNotIn(f"{goal}:7: cites R-QQQ12", errors)
        for line in (1, 11):
            self.assertIn(f"{goal}:{line}: cites R-QQQ12", errors)
        files[index] = ""
        errors = check_errors(files)
        self.assertIn(f"{report}:2: cites R-QQQ12", errors)
        self.assertIn(f"{goal}:7: cites R-QQQ12", errors)

    def test_duplicate_ids_across_files(self):
        """IDs are global: one ID, one rule, or a grep for it lands in two places."""
        files = base_files()
        files["crates/proto/INTERNALS.md"] = spec("PI", {"R-8HE1M": "dup"})
        self.assertIn("R-8HE1M is defined in more than one place", check_errors(files))

    def test_backticked_paths_exist(self):
        """Stale paths were among the old specs' known errors; a spec naming a missing file fails."""
        files = base_files()
        detail = ("See `crates/helm/src/lib.rs`, `src/lib.rs`, `.agents/validation.md`, `crates/helm/src/lib.rs::run`, "
                  "`crates/*/src`, `<module>/CONTRACT.md`, `https://x.invalid/a.md`, `.md`, `basic.rs`, and "
                  "`crates/helm/src/gone.rs`; refs and types like `origin/main`, `text/html` and `and/or` are not "
                  "paths, but `crates/hlem/src` (a typo below a real top-level directory) is.")
        files["crates/helm/INTERNALS.md"] = spec("HI", {"R-8HE1M": "x"}, details={"R-8HE1M": detail})
        errors = check_errors(files)
        self.assertEqual(errors.count("does not exist"), 2, errors)
        self.assertIn("names `crates/helm/src/gone.rs`, which does not exist", errors)
        self.assertIn("names `crates/hlem/src`, which does not exist", errors)

    def test_shared_contract_placement(self):
        """A SHARED file sits at its participants' nearest common module, so it loads for exactly them."""
        files = base_files()
        files["crates/helm/SHARED/misplaced.md"] = spec("M", None, 'participants = ["crates/helm", "crates/gui"]')
        files["SHARED/ghost.md"] = spec("G", None, 'participants = ["crates/helm", "crates/ghost"]')
        errors = check_errors(files)
        self.assertIn("crates/helm/SHARED/misplaced.md: belongs in SHARED/", errors)
        self.assertIn("SHARED/ghost.md: participants crates/ghost are not modules", errors)

    def test_part_citations_from_code_warn_when_undeclared(self):
        """Check 14: code citing a part's rules without implementing the part hints at an under-declared manifest."""
        files = base_files()
        files["crates/proto/src/lib.rs"] = "// keeps R-1SE55\n"
        result = sf.run_checks(mapping_of(files))
        self.assertEqual(result.errors, [])
        self.assertEqual(result.warnings, [
            "crates/proto/src/lib.rs (owned by crates/proto) cites rules of part sessions, which crates/proto does not "
            "implement (crates/proto/CONTRACT.md)"
        ])

    def test_bookkeeping_paths_are_exempt_from_check_14_but_still_checked_by_check_6(self):
        """Check 14 must not warn on `[[bookkeeping]]` notes that cite rules from other product parts.

        Why: cross-cutting pointer notes (such as `website/docs-notes.d/` or `releasing/changelog.d/`) legitimately cite
        product rule IDs outside their owning module; an undeclared-part warning there would falsely block Tier 0/1a
        spec-compliance closes. Check 6 must still reject unknown IDs, and a shared file marked bookkeeping by only one
        owner still warns.
        """
        files = bookkeeping_files()
        self.assertEqual(check_errors(files), "", "premise: bookkeeping fixture is check-clean")
        # Marked bookkeeping in crates/proto (does not implement `sessions`).
        files["crates/proto/src/gen.txt"] = "// pointer to R-1SE55\n"
        result = sf.run_checks(mapping_of(files))
        self.assertEqual(result.errors, [])
        self.assertEqual(result.warnings, [])
        # Typos / unknown rule IDs in bookkeeping files still fail Check 6.
        bad = dict(files)
        bad["crates/proto/src/gen.txt"] = "// broken R-9BAD9\n"
        bad_result = sf.run_checks(mapping_of(bad))
        self.assertTrue(
            any("crates/proto/src/gen.txt:1: cites R-9BAD9" in e for e in bad_result.errors),
            bad_result.errors,
        )
        # Shared file marked bookkeeping by only one of its two owners is NOT bookkeeping and still warns.
        shared = base_files()
        shared["crates/proto/CONTRACT.md"] = shared["crates/proto/CONTRACT.md"].replace(
            'summary = "Wire."',
            'summary = "Wire."'
            '\n\n[[owns]]\npath = "crates/helm/src/shared.rs"\ntag = "permanent"\nreason = "shared"\n'
            'shared_with = ["crates/helm"]'
            '\n\n[[bookkeeping]]\npath = "crates/helm/src/shared.rs"\nreason = "bookkeeping in proto only"',
        )
        shared["crates/helm/CONTRACT.md"] = shared["crates/helm/CONTRACT.md"].replace(
            'exports = ["crates/helm/store"]',
            'exports = ["crates/helm/store"]'
            '\n\n[[owns]]\npath = "crates/helm/src/shared.rs"\ntag = "permanent"\nreason = "shared"\n'
            'shared_with = ["crates/proto"]',
        )
        shared["crates/helm/src/shared.rs"] = "// cites R-2A1RT (alerts)\n"
        shared_result = sf.run_checks(mapping_of(shared))
        self.assertEqual(shared_result.errors, [])
        self.assertIn(
            "crates/helm/src/shared.rs (owned by crates/proto) cites rules of part alerts, which crates/proto does "
            "not implement (crates/proto/CONTRACT.md)",
            shared_result.warnings,
        )

    def test_history_words_and_open_questions(self):
        """Checks 13 and 15 inform the reviewer without failing: a version number can be a live rule."""
        files = base_files()
        files["crates/helm/INTERNALS.md"] = spec(
            "HI", {"R-8HE1M": "Since 2026-11-12 the helm no longer retries."},
            details={"R-8HE1M": "x\n\nopen-question: should it?"})
        result = sf.run_checks(mapping_of(files))
        self.assertEqual(result.errors, [])
        self.assertEqual(len(result.warnings), 1)
        self.assertIn("2026-11-12, no longer", result.warnings[0])
        self.assertEqual(result.open_questions, ["crates/helm/INTERNALS.md: R-8HE1M: should it?"])
        # Compatibility phrased against a past state: each of these is its own history-word hit.
        files["crates/helm/INTERNALS.md"] = spec(
            "HI", {"R-8HE1M": "The old app, an Old Client and the old browser match the reference commit."})
        warning = sf.run_checks(mapping_of(files)).warnings[0]
        self.assertIn("Old Client, old app, old browser, reference commit", warning)


class UnroutedRulePathTest(unittest.TestCase):
    """Check 16: a file a rule names must route to that rule, or the change the rule governs never reads it.

    Whoever edits a file reads what `spec-for <file>` lists. A rule naming the file that its routing does not list is
    invisible at exactly that moment, which is how a `[[bookkeeping]]` mark once hid the rule about the very list it
    marked. The check is advisory (exit 0), like check 14: it finds under-declared manifests for the review to judge.
    """

    def test_a_named_file_must_route_to_the_rule_that_names_it(self):
        """Spec: a named file whose resolution lists the rule's spec file at the full, summary or index tier is fine
        (an owner's own spec, or a dependency's CONTRACT at the index tier); one whose resolution does not list it
        warns, naming the spec file, the rule and the named file. Tokens in the summary bullet and the title count as
        well as detail prose. A module-relative token resolves under the spec's module, and a bare basename resolves
        when exactly one tracked file carries it.
        """
        files = base_files()
        files["crates/helm/INTERNALS.md"] = spec("HI", {"R-8HE1M": "x"}, details={"R-8HE1M": (
            "Reads `crates/helm/src/lib.rs`, `crates/proto/src/lib.rs` and `ring.rs`."
        )})
        # Module-relative: the helm's `src/ntfy.rs` is claimed by crates/ntfy, whose routing lists the helm's
        # INTERNALS (physical location) but not its CONTRACT.
        files["crates/helm/CONTRACT.md"] = files["crates/helm/CONTRACT.md"].replace(
            "Detail.", "Alerts go out through `src/ntfy.rs`.", 1)
        files["crates/gui/INTERNALS.md"] = spec("GI", {"R-AGV1B": "Draws `crates/proto/src/lib.rs` frames."}).replace(
            "### R-AGV1B: title", "### R-AGV1B: Uses `crates/helm/src/ntfy.rs`")
        files["crates/proto/CONTRACT.md"] = spec(
            "Proto", {"R-5PR0T": "Frames are length prefixed."}, 'summary = "Wire."',
            details={"R-5PR0T": "The helm frames them in `crates/helm/src/lib.rs`."},
        )
        result = sf.run_checks(mapping_of(files))
        self.assertEqual(result.errors, [])
        self.assertEqual(result.warnings, [
            "crates/gui/INTERNALS.md: R-AGV1B names crates/proto/src/lib.rs, but routing crates/proto/src/lib.rs does "
            "not list crates/gui/INTERNALS.md",
            "crates/gui/INTERNALS.md: R-AGV1B names crates/helm/src/ntfy.rs, but routing crates/helm/src/ntfy.rs does "
            "not list crates/gui/INTERNALS.md",
            "crates/helm/CONTRACT.md: R-7HE1M names crates/helm/src/ntfy.rs, but routing crates/helm/src/ntfy.rs does "
            "not list crates/helm/CONTRACT.md",
            "crates/helm/INTERNALS.md: R-8HE1M names crates/proto/src/lib.rs, but routing crates/proto/src/lib.rs does "
            "not list crates/helm/INTERNALS.md",
            "crates/helm/INTERNALS.md: R-8HE1M names crates/gui/src/focus/ring.rs, but routing "
            "crates/gui/src/focus/ring.rs does not list crates/helm/INTERNALS.md",
        ])

    def test_paths_that_name_no_routable_file_are_skipped(self):
        """Spec: spec files, nested legacy specs, `spec-lore/` and `lore/` files, directories, ambiguous tokens (a bare
        basename several files carry, a path that exists both at the root and under the spec's module), and tokens
        inside code blocks never warn, even when the named file's routing would miss the rule. Neither does a file
        whose routing fails (an unclaimed file in a mixed directory), which check 2 already reports as an error.
        """
        files = base_files()
        files["lore/notes.md"] = "notes\n"
        files["src/lib.rs"] = "// a root crate\n"
        files["crates/gui/src/stray.rs"] = "// unclaimed in a mixed directory\n"
        files["crates/gui/INTERNALS.md"] = spec("GI", {"R-AGV1B": "x"}, details={"R-AGV1B": (
            "See `crates/proto/CONTRACT.md` and `crates/terminal-host/SPEC.md`; also `spec-lore/HISTORY.md` and "
            "`lore/notes.md`, `crates/proto/src` and `lib.rs`.\n\n```text\n`crates/proto/src/lib.rs`\n```"
        )})
        files["crates/helm/INTERNALS.md"] = spec("HI", {"R-8HE1M": "x"}, details={"R-8HE1M": (
            "Both `src/lib.rs` files, and `crates/gui/src/stray.rs`."
        )})
        result = sf.run_checks(mapping_of(files))
        self.assertEqual(result.errors, [
            "crates/gui/src/stray.rs: file in mixed directory crates/gui/src (declared by crates/gui) is not claimed"
        ], "premise: the stray file's routing fails")
        self.assertEqual(result.warnings, [])

    def test_a_bare_name_at_the_root_names_the_root_file(self):
        """Specs write "the root `Cargo.toml`" meaning that file, though every crate has one.

        Spec: a bare token that exists at the repository root names the root file whatever other files share its
        name, and warns when that file's routing misses the rule.
        """
        files = base_files()
        files["Cargo.toml"] = "[workspace]\n"
        files["crates/helm/Cargo.toml"] = "[package]\n"
        files["crates/helm/INTERNALS.md"] = spec("HI", {"R-8HE1M": "x"}, details={"R-8HE1M": "Pins `Cargo.toml`."})
        files["crates/gui/INTERNALS.md"] = spec("GI", {"R-AGV1B": "x"}, details={"R-AGV1B": "Pins `Cargo.toml`."})
        self.assertEqual(sf.run_checks(mapping_of(files)).warnings, [
            "crates/gui/INTERNALS.md: R-AGV1B names Cargo.toml, but routing Cargo.toml does not list "
            "crates/gui/INTERNALS.md",
        ])

    def test_a_bare_name_never_means_configuration_records_or_fixtures(self):
        """Rules about a user's `config.toml` were reported as naming `.cargo/config.toml`, because that was the only
        file of that name here; such false warnings hide the true ones. A fixture did the opposite: its copy of
        `install.sh` made the name ambiguous, so rules about the real script were never checked.

        Spec: a bare name whose only files are excluded ones names nothing; an excluded file beside one real file does
        not make the name ambiguous; an excluded file written with its path is still checked. Check 9, which reports a
        name that exists nowhere, still accepts all of them.
        """
        files = base_files()
        files.update({
            ".cargo/config.toml": "[build]\n",
            "review_feedback_queue/records/one/manifest.json": "{}\n",
            "crates/helm/tests/fixtures/ring.rs": "// a copy of the real ring.rs\n",
        })
        files["crates/helm/INTERNALS.md"] = spec("HI", {"R-8HE1M": "x"}, details={"R-8HE1M": (
            "Reads the user's `config.toml` and a `manifest.json`; draws like `ring.rs`."
        )})
        files["crates/gui/INTERNALS.md"] = spec("GI", {"R-AGV1B": "Built with `.cargo/config.toml`."})
        result = sf.run_checks(mapping_of(files))
        self.assertEqual(result.errors, [])
        self.assertEqual(result.warnings, [
            "crates/gui/INTERNALS.md: R-AGV1B names .cargo/config.toml, but routing .cargo/config.toml does not list "
            "crates/gui/INTERNALS.md",
            "crates/helm/INTERNALS.md: R-8HE1M names crates/gui/src/focus/ring.rs, but routing "
            "crates/gui/src/focus/ring.rs does not list crates/helm/INTERNALS.md",
        ])

    def test_a_bookkeeping_mark_that_hides_a_named_file_warns(self):
        """The regression this check exists for: a part's rule names a list a script writes, and the module that owns
        the list marks it as bookkeeping, so editing the list no longer routes to the part that governs it.

        Spec: the marked file's routing drops the owner's implemented parts, so the part's rule naming it warns, while
        the same rule naming an unmarked file of the same owner does not.
        """
        files = bookkeeping_files()
        files["CONTRACT/sessions.md"] = spec("Sessions", {"R-1SE55": "Restart keeps the conversation."}, details={
            "R-1SE55": "Timings live in `crates/helm/tests/timings.txt`; the code in `crates/helm/src/lib.rs`."
        })
        result = sf.run_checks(mapping_of(files))
        self.assertEqual(result.errors, [])
        self.assertEqual(result.warnings, [
            "CONTRACT/sessions.md: R-1SE55 names crates/helm/tests/timings.txt, but routing "
            "crates/helm/tests/timings.txt does not list CONTRACT/sessions.md",
        ])

    def test_a_pinned_index_listing_reaches_only_the_pinned_rules(self):
        """`implements_rules` lists a part at the index tier with only the pinned rules' lines, so a reviewer of the
        pinning module's files sees those rules and no others.

        Spec: a pinned rule naming the pinning module's file is reached; an unpinned sibling rule of the same part
        naming the same file warns that routing does not list this rule.
        """
        files = base_files()
        files["CONTRACT/sessions.md"] = spec(
            "Sessions",
            {"R-1SE55": "Sessions survive reconnect.", "R-2SE55": "Sessions expire after idle timeout."},
            details={"R-1SE55": "See `crates/pin_a/src/lib.rs`.", "R-2SE55": "See `crates/pin_a/src/lib.rs`."},
        )
        files["crates/pin_a/CONTRACT.md"] = spec(
            "PinA", {"R-9P1NA": "Honors reconnect."}, 'summary = "Pin A."\nimplements_rules = ["R-1SE55"]'
        )
        files["crates/pin_a/INTERNALS.md"] = spec("PinA internals", {"R-9P1NB": "Internal A."})
        files["crates/pin_a/src/lib.rs"] = "// pin a\n"
        result = sf.run_checks(mapping_of(files))
        self.assertEqual(result.errors, [])
        self.assertEqual(result.warnings, [
            "CONTRACT/sessions.md: R-2SE55 names crates/pin_a/src/lib.rs, but routing crates/pin_a/src/lib.rs does not "
            "list this rule",
        ])

    def test_warnings_filter_by_either_named_file(self):
        """A reviewer filters `check --warnings` by the paths a change touches, and editing either the rule or the
        file it names is when the gap matters.

        Spec: `check --warnings <spec file>` and `check --warnings <named file>` both show the warning; a path naming
        neither does not.
        """
        repo = GitRepo(self)
        files = base_files()
        files["crates/helm/INTERNALS.md"] = spec("HI", {"R-8HE1M": "x"}, details={"R-8HE1M": (
            "Reads `crates/proto/src/lib.rs`."
        )})
        repo.write(files)
        for path in ("crates/helm/INTERNALS.md", "crates/proto/src/lib.rs"):
            code, out, err = repo.cli("check", "--warnings", path)
            self.assertEqual(code, 0, err)
            self.assertIn("R-8HE1M names crates/proto/src/lib.rs", err, path)
        code, out, err = repo.cli("check", "--warnings", "crates/gui")
        self.assertEqual(code, 0, err)
        self.assertNotIn("R-8HE1M", err)
        repo.write({"crates/helm/INTERNALS.md": files["crates/helm/INTERNALS.md"] + "\n"})
        base = repo.commit("base")
        repo.write({"crates/proto/src/lib.rs": "pub struct Frame; // edited\n"})
        head = repo.commit("edit the named file only")
        code, out, err = repo.cli("check", "--warnings", "--diff", f"{base}..{head}")
        self.assertEqual(code, 0, err)
        self.assertIn("R-8HE1M names crates/proto/src/lib.rs", err)


def rust_workspace_files() -> dict[str, str]:
    """`base_files` as a Cargo workspace: proto (library), the helm (library `farhelm_helm`, depending on proto) and
    the GUI (a library named `gui` by `[lib] name`, rooted at `crates/gui/src/main.rs` by `[lib] path`), with every
    Rust file free of uses, so a check 17 test adds exactly the uses it asserts on. The ntfy module's claim on the helm's `ntfy.rs` is shared with the helm, giving a
    file two owners."""
    files = base_files()
    files.update({
        "Cargo.toml": '[workspace]\nmembers = ["crates/proto", "crates/helm", "crates/gui", "crates/*"]\n',
        "crates/proto/Cargo.toml": '[package]\nname = "proto"\n',
        "crates/helm/Cargo.toml": '[package]\nname = "farhelm-helm"\n',
        "crates/gui/Cargo.toml": '[package]\nname = "farhelm-gui-app"\n\n[lib]\nname = "gui"\npath = "src/main.rs"\n',
    })
    files["crates/ntfy/CONTRACT.md"] = files["crates/ntfy/CONTRACT.md"].replace(
        'reason = "moves to crates/ntfy later"\n', 'reason = "moves to crates/ntfy later"\nshared_with = ["crates/helm"]\n')
    files["crates/helm/CONTRACT.md"] = files["crates/helm/CONTRACT.md"].replace(
        'exports = ["crates/helm/store"]',
        'exports = ["crates/helm/store"]\n\n[[owns]]\npath = "crates/helm/src/ntfy.rs"\ntag = "permanent"\n'
        'reason = "the helm keeps building it"\nshared_with = ["crates/ntfy"]',
    )
    return files


class UndeclaredDependencyTest(unittest.TestCase):
    """Check 17: a module's Rust code using a module its manifest does not declare.

    Routing a change lists the CONTRACT of every module the changed file's owner declares in `depends` or
    `wire_depends`. A module the code uses without that declaration is a contract nobody changing this code is shown.
    The check is advisory (exit 0): it points the spec-compliance review at manifests that under-declare.
    """

    def check(self, files: dict[str, str]):
        result = sf.run_checks(mapping_of(files))
        self.assertEqual(result.errors, [])
        return result.warnings

    def test_the_workspace_fixture_is_clean(self):
        """Fixture premise: the workspace fixture passes every check with no warning."""
        self.assertEqual(self.check(rust_workspace_files()), [])

    def test_uses_of_undeclared_modules_warn_and_declared_ones_do_not(self):
        """Spec: a use of the module itself, of an ancestor (through `crate::` or `super::`) or of a declared
        dependency is fine; any other module warns, a descendant included (its CONTRACT is not routed for the parent's
        files either). Workspace crates resolve by their library name (`farhelm-helm` as `farhelm_helm`), a `use`
        tree's braces, `self` and `as` are followed, and a qualified path outside `use` counts too.
        """
        files = rust_workspace_files()
        files["crates/helm/src/lib.rs"] = "use proto::Frame;\nuse {proto::Frame as F, gui::{self, Window as W}};\n"
        files["crates/gui/src/main.rs"] = "use crate::focus::Ring;\nfn f() { proto::Frame::new(); }\n"
        files["crates/gui/src/focus/ring.rs"] = "use super::super::App;\nuse crate::Frame;\n"
        files["crates/proto/src/lib.rs"] = "pub struct Frame;\nfn f() { farhelm_helm::Helm::new(); }\n"
        self.assertEqual(self.check(files), [
            "crates/gui/src/main.rs (owned by crates/gui) uses crates/gui/src/focus, which crates/gui does not "
            "declare in depends or wire_depends",
            "crates/gui/src/main.rs (owned by crates/gui) uses crates/proto, which crates/gui does not declare in "
            "depends or wire_depends",
            "crates/helm/src/lib.rs (owned by crates/helm) uses crates/gui, which crates/helm does not declare in "
            "depends or wire_depends",
            "crates/proto/src/lib.rs (owned by crates/proto) uses crates/helm, which crates/proto does not declare in "
            "depends or wire_depends",
        ])

    def test_comments_literals_and_test_code_are_not_uses(self):
        """A path in a doc comment, a string or a test module is not a dependency of the module's shipped code.

        Spec: line, doc and nested block comments, string, raw string, byte and character literals, `#[cfg(test)]`
        items (a `mod` body, a `use`) and a `#![cfg(test)]` file are skipped; a lifetime is not mistaken for a
        character literal, so the use after it still counts.
        """
        files = rust_workspace_files()
        files["crates/helm/src/lib.rs"] = (
            "// gui::A\n/// gui::B\n/* outer /* gui::C */ gui::D */\n"
            'const S: &str = "gui::E \\" gui::F";\nconst R: &str = r#"gui::"G""#;\nconst B: &[u8] = b"gui::H";\n'
            "const Q: char = '\"'; const T: char = '\\'';\n"
            "#[cfg(test)]\n#[allow(unused)]\nmod tests {\n    use gui::I;\n    fn f() { if true { gui::J; } }\n}\n"
            "#[cfg(test)]\nuse gui::K;\n"
            "#[cfg(test)]\nfn bytes() -> [u8; 4] { gui::N::new() }\n"
            "#[cfg(all(unix, test))]\nmod unix_tests { use gui::O; }\n"
            "struct Helm {\n    #[cfg(test)]\n    turns: std::collections::HashMap<u8, Box<dyn Fn() -> u8>>,\n"
            "    #[cfg(test)]\n    last: gui::P\n}\n"
            "fn capture<'a>(x: &'a str) -> impl Sized + use<'a> { x }\n"
            "fn g<'a>(x: &'a str) -> &'a str { proto::Frame; x }\n"
        )
        files["crates/helm/src/harness.rs"] = "#![cfg(all(test, unix))]\nuse gui::L;\n"
        self.assertEqual(self.check(files), [])
        # Shipped code after each skipped item is still read: a use right after the struct whose last field is
        # test-only, and inside the function whose return type says `use<'a>`, both warn.
        files["crates/helm/src/lib.rs"] = files["crates/helm/src/lib.rs"].replace(
            "    last: gui::P\n}\n", "    last: gui::P\n}\nfn shipped() { gui::M::new(); }\n").replace(
            "use<'a> { x }", "use<'a> { gui::Q::new(); x }")
        self.assertEqual(self.check(files), [
            "crates/helm/src/lib.rs (owned by crates/helm) uses crates/gui, which crates/helm does not declare in "
            "depends or wire_depends",
        ])
        files["crates/helm/src/lib.rs"] = files["crates/helm/src/lib.rs"].replace("gui::M::new();", "")
        self.assertEqual(len(self.check(files)), 1, "the use inside the `use<'a>` function alone warns")
        files["crates/helm/src/harness.rs"] = "#![cfg(any(test, unix))]\nuse proto::Frame;\nuse gui::L;\n"
        self.assertEqual(len(self.check(files)), 2, "`any(test, ...)` code ships, so it is read")

    def test_test_and_fixture_paths_are_not_scanned(self):
        """Spec: `tests/` files and the other test paths, `test_support.rs`, anything under a `goldens/` directory,
        the test fixture crates and `vendor/` are not module code, whatever they use."""
        files = rust_workspace_files()
        for path in ("crates/helm/tests/basic.rs", "crates/helm/src/test_support.rs",
                     "crates/helm/src/goldens/frames.rs", "crates/helm/src/store_tests.rs", "vendor/v/src/lib.rs",
                     "crates/farhelm-fixtures/src/lib.rs", "crates/farhelm-teststate/src/lib.rs"):
            files[path] = "use gui::Window;\n"
        self.assertEqual(self.check(files), [])
        files["crates/helm/src/scanned.rs"] = "use gui::Window;\n"
        self.assertEqual(len(self.check(files)), 1, "premise: the same use in a scanned helm file warns")

    def test_declaring_a_module_in_wire_depends_covers_its_use(self):
        """Spec: a module named in `wire_depends` may be used without a warning, like one in `depends`."""
        files = rust_workspace_files()
        files["crates/helm/src/lib.rs"] = "use gui::Window;\n"
        self.assertEqual(len(self.check(files)), 1, "premise: the use warns while undeclared")
        files["crates/helm/CONTRACT.md"] = files["crates/helm/CONTRACT.md"].replace(
            'depends = ["crates/proto"]', 'depends = ["crates/proto"]\nwire_depends = ["crates/gui"]')
        self.assertEqual(self.check(files), [])

    def test_crate_roots_names_and_paths_outside_the_root(self):
        """Only a library's name heads another crate's paths, glob workspace members are not expanded, and a file
        outside its crate's root directory (a `src/bin/` target, a build script) cannot place `crate::` or `super::`.

        Spec: a binary-only member's package name and a crate reached only through a glob member are not followed;
        `crate::` in `src/bin/` and in `build.rs` names nothing, while the same files' workspace-crate uses still warn.
        """
        files = rust_workspace_files()
        files["crates/terminal-host/Cargo.toml"] = '[package]\nname = "host"\n'
        files["crates/ntfy/Cargo.toml"] = '[package]\nname = "ntfy"\n'
        files["crates/ntfy/src/main.rs"] = "fn main() {}\n"
        files["Cargo.toml"] = files["Cargo.toml"].replace('"crates/*"', '"crates/ntfy", "crates/*"')
        files["crates/helm/src/lib.rs"] = "use host::Pty;\nuse ntfy::Alert;\n"
        files["crates/gui/src/bin/tool.rs"] = "use crate::focus::Ring;\nuse super::focus::Ring as R;\n"
        files["crates/gui/build.rs"] = "use crate::focus::Ring;\n"
        self.assertEqual(self.check(files), [])
        files["crates/gui/src/bin/tool.rs"] += "use proto::Frame;\n"
        files["crates/gui/build.rs"] += "use proto::Frame;\n"
        self.assertEqual(self.check(files), [
            "crates/gui/build.rs (owned by crates/gui) uses crates/proto, which crates/gui does not declare in "
            "depends or wire_depends",
            "crates/gui/src/bin/tool.rs (owned by crates/gui) uses crates/proto, which crates/gui does not declare in "
            "depends or wire_depends",
        ])

    def test_a_shared_file_warns_only_when_no_owner_may_use_the_module(self):
        """A file several modules own is routed through all of them, so one owner's declaration covers it.

        Spec: the helm declares proto and ntfy does not, so their shared `ntfy.rs` using proto is fine; neither
        declares the GUI, so using it warns once per owner.
        """
        files = rust_workspace_files()
        files["crates/helm/src/ntfy.rs"] = "use proto::Frame;\nuse gui::Window;\n"
        self.assertEqual(self.check(files), [
            "crates/helm/src/ntfy.rs (owned by crates/helm) uses crates/gui, which crates/helm does not declare in "
            "depends or wire_depends",
            "crates/helm/src/ntfy.rs (owned by crates/ntfy) uses crates/gui, which crates/ntfy does not declare in "
            "depends or wire_depends",
        ])

    def test_a_use_reaching_into_another_subtree_names_the_missing_export(self):
        """Declaring a dependency on another module's unexported child fails check 3, so the warning says so up front.

        Spec: proto using the GUI's focus module (a child the GUI does not export) warns and names the export check
        3 would require.
        """
        files = rust_workspace_files()
        files["crates/proto/src/lib.rs"] = "use gui::focus::Ring;\n"
        self.assertEqual(self.check(files), [
            "crates/proto/src/lib.rs (owned by crates/proto) uses crates/gui/src/focus, which crates/proto does not "
            "declare in depends or wire_depends; declaring it in depends also needs an export (crates/proto depends on "
            "crates/gui/src/focus, but crates/gui does not export crates/gui/src/focus)",
        ])

    def test_warnings_filter_by_the_using_file_or_the_used_module(self):
        """Spec: `check --warnings` filtered by the using file or by the used module's directory shows the warning."""
        repo = GitRepo(self)
        files = rust_workspace_files()
        files["crates/gui/src/main.rs"] = "use proto::Frame;\n"
        repo.write(files)
        for path in ("crates/gui/src/main.rs", "crates/proto"):
            code, out, err = repo.cli("check", "--warnings", path)
            self.assertEqual(code, 0, err)
            self.assertIn("crates/gui/src/main.rs (owned by crates/gui) uses crates/proto", err, path)
        code, out, err = repo.cli("check", "--warnings", "crates/helm")
        self.assertNotIn("uses crates/proto", err)
        base = repo.commit("base")
        repo.write({"crates/gui/src/main.rs": "use proto::Frame;\nfn main() {}\n"})
        head = repo.commit("edit the using file only")
        code, out, err = repo.cli("check", "--warnings", "--diff", f"{base}..{head}")
        self.assertEqual(code, 0, err)
        self.assertIn("crates/gui/src/main.rs (owned by crates/gui) uses crates/proto", err)


class OldCitationCheckTest(unittest.TestCase):
    """Check 12: after the cutover nothing live may cite the deleted root specs; frozen material keeps its citations."""

    def files_after_cutover(self) -> dict[str, str]:
        files = base_files()
        del files["SPEC_impl.md"]
        return files

    def test_inactive_before_the_cutover(self):
        """While SPEC_impl.md exists the old specs are authoritative and citing them is correct."""
        files = base_files()
        files["crates/helm/src/lib.rs"] = "// SPEC_impl.md, \"Helm\"\n"
        self.assertEqual(check_errors(files), "")

    def test_active_after_the_cutover_with_each_exemption(self):
        """Each exemption class passes; a live citation, including a ./-relative one, fails."""
        files = self.files_after_cutover()
        files["plans/queue/INDEX.md"] = "# Plans queue\n\n- [pending] `open-plan.md` — open\n"
        exempt = {
            "lore/2026-01-01-decision.md": "see SPEC_impl.md",
            "TRIAGE_OUTCOMES.md": "SPEC.md, \"Status\"",
            "plans/queue/landed-plan.md": "SPEC_impl.md, \"Drafts\"",
            "deflake/notes.md": "read SPEC.md first",
            "crates/helm/src/other.rs": "// see docs/readme-hero/SPEC.md and MYSPEC.md",
            "scripts/fixtures/old.txt": "SPEC_impl.md",
        }
        files.update(exempt)
        self.assertEqual(check_errors(files), "")
        files["plans/queue/open-plan.md"] = "Honor SPEC_impl.md, \"Drafts\".\n"
        files["crates/helm/src/lib.rs"] = "// ./SPEC.md\n"
        files["deflake/run.py"] = "# SPEC_impl.md is the old root spec, not deflake's own\n"
        errors = check_errors(files)
        self.assertIn("plans/queue/open-plan.md:1: cites the old SPEC_impl.md", errors)
        self.assertIn("crates/helm/src/lib.rs:1: cites the old SPEC.md", errors)
        self.assertIn("deflake/run.py:1: cites the old SPEC_impl.md", errors)

    def test_citations_of_old_units_by_id_are_not_flagged(self):
        """Citing a ledger unit by ID names no old file, so after the cutover it is the right form, not a violation."""
        files = self.files_after_cutover()
        files["crates/helm/src/lib.rs"] = "// keeps old unit P0379 and obligation I0138.4 (see spec-for --old)\n"
        self.assertEqual(check_errors(files), "")

    def test_allowlist_exempts_one_exact_line(self):
        """A literal non-citation (a string that names the file) is allowlisted by path and exact line text."""
        files = self.files_after_cutover()
        files["crates/helm/src/lib.rs"] = 'let name = "SPEC.md";\n'
        self.assertIn("cites the old SPEC.md", check_errors(files))
        allow = frozenset({("crates/helm/src/lib.rs", 'let name = "SPEC.md";')})
        with mock.patch.object(sf, "OLD_CITATION_ALLOWLIST", allow):
            self.assertEqual(check_errors(files), "")

    def test_an_allowlist_entry_whose_line_is_gone_is_a_warning(self):
        """Nothing prompted removing an allowlist entry once its line was reworded or deleted, so the table could only
        grow, and a stale entry would quietly excuse the same text if it ever came back.

        Spec: after the cutover, each allowlist pair whose file (missing or not) holds no line equal to its text is a
        `check` warning naming the file and the entry, never an error; an entry whose line exists gives none; before
        the cutover the allowlist is not checked.
        """
        files = self.files_after_cutover()
        files["crates/helm/src/lib.rs"] = 'let name = "SPEC.md";\n'
        allow = frozenset({
            ("crates/helm/src/lib.rs", 'let name = "SPEC.md";'),
            ("crates/helm/src/lib.rs", 'let old = "SPEC.md";'),
            ("crates/gone.rs", "// SPEC.md"),
        })
        with mock.patch.object(sf, "OLD_CITATION_ALLOWLIST", allow):
            result = sf.run_checks(mapping_of(files))
            before = sf.run_checks(mapping_of(base_files()))
        self.assertEqual(result.errors, [])
        self.assertEqual(result.warnings, [
            "crates/gone.rs: the old-citation allowlist entry '// SPEC.md' matches no line of the file; remove it from "
            "OLD_CITATION_ALLOWLIST in scripts/spec-for",
            "crates/helm/src/lib.rs: the old-citation allowlist entry 'let old = \"SPEC.md\";' matches no line of the "
            "file; remove it from OLD_CITATION_ALLOWLIST in scripts/spec-for",
        ])
        self.assertEqual(before.warnings, [], "the allowlist is checked only after the cutover")

    def test_the_bare_word_spec_impl_is_a_citation_with_the_same_exemptions(self):
        """Prose cited the implementation spec as "SPEC_impl" about as often as by file name; matching only the file
        name let those citations outlive the cutover unnoticed.

        Spec: a bare `SPEC_impl` (end of word, possessive, sentence end) is reported like `SPEC_impl.md`; a longer
        identifier or another extension (`SPEC_impl.rs`, `SPEC_impl.md.bak`) is not a mention; the exemptions for
        SPEC_impl.md (frozen paths, the allowlist, a path prefix naming another document) cover it, and an exemption
        for SPEC.md alone does not.
        """
        files = self.files_after_cutover()
        files["crates/helm/src/lib.rs"] = "// recorded in SPEC_impl.\n// SPEC_impl's admission ordering\n"
        files["deflake/run.py"] = "# see SPEC_impl\n"
        errors = check_errors(files)
        self.assertIn("crates/helm/src/lib.rs:1: cites the old SPEC_impl;", errors)
        self.assertIn("crates/helm/src/lib.rs:2: cites the old SPEC_impl;", errors)
        self.assertIn("deflake/run.py:1: cites the old SPEC_impl;", errors, "deflake/ exempts only its own SPEC.md")

        files = self.files_after_cutover()
        files.update({
            "crates/helm/src/lib.rs":
                "// xSPEC_impl SPEC_impll SPEC_impl_foo SPEC_impl.rs docs/SPEC_impl SPEC_impl.md.bak\n",
            "lore/2026-01-01-decision.md": "recorded in SPEC_impl\n",
            "crates/helm/src/other.rs": "// allowed SPEC_impl\n",
        })
        self.assertIn("crates/helm/src/other.rs:1: cites the old SPEC_impl;", check_errors(files))
        allow = frozenset({("crates/helm/src/other.rs", "// allowed SPEC_impl")})
        with mock.patch.object(sf, "OLD_CITATION_ALLOWLIST", allow):
            self.assertEqual(check_errors(files), "")

    def test_only_a_slash_makes_a_prefix_another_document(self):
        """Any prefix used to excuse a mention, so `pre-SPEC_impl` and `non-SPEC_impl` prose passed the check; only
        a directory path names another document.

        Spec: a mention joined to a word without a slash (`pre-SPEC_impl`, `x-SPEC.md`) is reported; one under a
        directory (`docs/readme-hero/SPEC.md`, `../docs/SPEC_impl`) is not; a sentence's closing period after the
        file name still leaves a mention.
        """
        files = self.files_after_cutover()
        files["crates/helm/src/lib.rs"] = "// the pre-SPEC_impl ordering\n// see x-SPEC.md\n// end of SPEC.md.\n"
        files["crates/helm/src/other.rs"] = "// docs/readme-hero/SPEC.md and ../docs/SPEC_impl\n"
        errors = check_errors(files)
        for number, name in ((1, "SPEC_impl;"), (2, "SPEC.md;"), (3, "SPEC.md;")):
            self.assertIn(f"crates/helm/src/lib.rs:{number}: cites the old {name}", errors)
        self.assertNotIn("other.rs", errors)

    def test_the_frozen_copys_path_is_a_citation(self):
        """Every slash prefix used to excuse a mention, so `spec-lore/frozen/SPEC_impl.md, "Drafts"` passed the check
        although it cites exactly the retired text the check keeps out of live code and docs.

        Spec: a mention under `spec-lore/frozen/`, bare or after `./` and `../` segments, is reported like a bare
        mention; under any other directory (one that merely ends in that path included) it still names another
        document; exempt material keeps the frozen spelling. A directory with a legacy SPEC.md of its own may mention
        that file, but not the frozen one.
        """
        files = self.files_after_cutover()
        files["crates/helm/src/lib.rs"] = (
            '// spec-lore/frozen/SPEC_impl.md, "Drafts"\n// ../../spec-lore/frozen/SPEC.md:123\n'
            "// ./spec-lore/frozen/SPEC_impl\n"
        )
        files["crates/helm/src/other.rs"] = "// docs/spec-lore/frozen/SPEC.md\n"
        files["lore/2026-01-01-decision.md"] = "see spec-lore/frozen/SPEC_impl.md\n"
        files["TRIAGE_OUTCOMES.md"] = "spec-lore/frozen/SPEC.md, \"Status\"\n"
        files["crates/terminal-host/src/lib.rs"] = "// SPEC.md, \"Frames\"\n// spec-lore/frozen/SPEC.md, \"Status\"\n"
        errors = check_errors(files)
        self.assertIn("crates/terminal-host/src/lib.rs:2: cites the old SPEC.md;", errors)
        self.assertNotIn("crates/terminal-host/src/lib.rs:1:", errors)
        for number, name in ((1, "SPEC_impl.md;"), (2, "SPEC.md;"), (3, "SPEC_impl;")):
            self.assertIn(f"crates/helm/src/lib.rs:{number}: cites the old {name}", errors)
        for path in ("other.rs", "lore/", "TRIAGE_OUTCOMES.md"):
            self.assertNotIn(path, errors)

    def test_queued_feedback_files_are_exempt_but_the_queue_instructions_are_not(self):
        """Queued review feedback files are reviewers' records copied verbatim, and many name the old specs by their
        frozen paths, the spelling this check accepted until it treated that path as a citation; they drain as their
        outcomes are executed. The queue's own instructions are live text.

        Spec: a file an entry of `review_feedback_queue/INDEX.md` links to is exempt whole; an unlisted file there,
        the queue's AGENTS.md and FILTER.md (even when the index's prose links to them), INDEX.md itself and its
        `.agents/` procedures are checked.
        """
        files = self.files_after_cutover()
        cite = 'Reviewed against spec-lore/frozen/SPEC_impl.md, "Drafts", and SPEC.md.\n'
        files.update({
            "review_feedback_queue/INDEX.md": (
                "# Index\n\nSee [the filter](FILTER.md) and [the rules](AGENTS.md).\n\n"
                "- [`item.md`](item.md) — an item\n"
            ),
            "review_feedback_queue/item.md": cite,
        })
        self.assertEqual(check_errors(files), "")
        for path in ("review_feedback_queue/unlisted.md", "review_feedback_queue/AGENTS.md",
                     "review_feedback_queue/FILTER.md", "review_feedback_queue/.agents/triage.md"):
            files[path] = cite
        files["review_feedback_queue/INDEX.md"] += cite
        errors = check_errors(files)
        for path in ("unlisted.md:1", "AGENTS.md:1", "FILTER.md:1", ".agents/triage.md:1", "INDEX.md:6"):
            self.assertIn(f"review_feedback_queue/{path}: cites the old SPEC_impl.md", errors)
        self.assertNotIn("review_feedback_queue/item.md", errors)

    def test_a_queued_plan_may_name_the_frozen_copy_but_never_cite_bare(self):
        """A queued plan quotes its triage records verbatim, and they name the old specs by their frozen paths; a plan
        written by a planner must still cite rule IDs.

        Spec: in a plan file `plans/queue/INDEX.md` lists, a mention under `spec-lore/frozen/` is accepted and a bare
        one is reported; a landed plan stays exempt whole.
        """
        files = self.files_after_cutover()
        files["plans/queue/INDEX.md"] = "# Plans queue\n\n- [pending] `open-plan.md` — open\n"
        files["plans/queue/open-plan.md"] = 'Quoted: spec-lore/frozen/SPEC_impl.md, "Drafts".\n'
        files["plans/queue/landed-plan.md"] = "Honor SPEC_impl.md.\n"
        self.assertEqual(check_errors(files), "")
        files["plans/queue/open-plan.md"] += "Honor SPEC.md.\n"
        errors = check_errors(files)
        self.assertIn("plans/queue/open-plan.md:2: cites the old SPEC.md", errors)
        self.assertNotIn("open-plan.md:1", errors)

    def test_vendor_exempts_only_the_upstream_trees(self):
        """The whole of vendor/ was exempt as "upstream code", which also exempted vendor/README.md, Farhelm's own
        text about the vendored crates, and let a bare SPEC_impl there outlive the cutover.

        Spec: the upstream trees and the patch files that record Farhelm's changes to them keep their mentions;
        vendor/README.md (and anything else directly under vendor/ or in a Farhelm-written crate there) is checked.
        """
        files = self.files_after_cutover()
        files.update({
            "vendor/vte/src/lib.rs": "// SPEC.md\n",
            "vendor/alacritty_terminal/src/term.rs": "// SPEC_impl.md\n",
            "vendor/patches/vte-0.15.0.diff": "+// SPEC_impl\n",
        })
        self.assertEqual(check_errors(files), "")
        files["vendor/README.md"] = "Recorded in SPEC_impl.\n"
        files["vendor/pair-tests/src/lib.rs"] = "// SPEC.md\n"
        errors = check_errors(files)
        self.assertIn("vendor/README.md:1: cites the old SPEC_impl;", errors)
        self.assertIn("vendor/pair-tests/src/lib.rs:1: cites the old SPEC.md;", errors)


class DirectoryInputTest(unittest.TestCase):
    """spec-for routes files. A directory given as a path used to fail as an unclaimed new file whenever its parent
    was declared `mixed` (every top-level directory, since the real root is mixed), sending the reader to write a claim
    for something neither new nor a file, and elsewhere it quietly routed to one module."""

    def test_an_existing_directory_is_refused_with_what_to_give_instead(self):
        """Spec: an existing directory (inside a mixed directory, a plain one, or a module directory) is exactly one
        error naming it as a directory and pointing at file paths, `--diff` and `--part`, never the mixed-directory
        claim error, and routes to no module; a path that does not exist yet is still a planned file; a diff never
        refuses, since it names only files.
        """
        files = base_files()
        files["crates/gui/src/widgets/button.rs"] = "// button\n"
        mapping = mapping_of(files)
        self.assertEqual(sf.run_checks(mapping).errors, [], "premise: the fixture with a widgets directory is clean")
        self.assertIn("new file in mixed directory crates/gui/src must be claimed",
                      sf.resolve(mapping, ["crates/gui/src/planned.rs"]).errors[0], "premise: crates/gui/src is mixed")
        for path in ("crates/gui/src/widgets", "crates/helm/src", "crates/helm", "."):
            with self.subTest(path):
                result = sf.resolve(mapping, [path])
                self.assertEqual(result.errors, [sf.directory_input_error(path)])
                self.assertEqual(result.owners, [])
        message = sf.directory_input_error("crates/helm")
        for hint in ("crates/helm is a directory", "the paths of the files", "--diff <base>", "--part <part>"):
            self.assertIn(hint, message)
        planned = sf.resolve(mapping, ["crates/helm/newdir"])
        self.assertEqual((planned.errors, planned.owners), ([], ["crates/helm"]))
        self.assertEqual(sf.resolve(mapping, ["crates/helm/src"], diff_mode=True).errors, [])

    def test_the_command_line_refuses_a_directory_with_or_without_a_trailing_slash(self):
        """The reviewer's reproduction was `spec-for crates/farhelm-helm/src/ssh/`; the command line strips the slash.

        Spec: exit 1 with the directory error on stderr and no mixed-directory claim error.
        """
        repo = GitRepo(self)
        repo.write(base_files())
        for raw in ("crates/helm/src", "crates/helm/src/"):
            with self.subTest(raw):
                code, _, err = repo.cli(raw)
                self.assertEqual(code, 1)
                self.assertIn("crates/helm/src is a directory", err)
                self.assertNotIn("must be claimed", err)


class RetiredRootSpecTest(unittest.TestCase):
    """Routing an old root spec by path after the cutover: point at its frozen copy and --old, not at a claim."""

    def files_after_cutover(self) -> dict[str, str]:
        """The base fixture after the cutover, with a mixed root that claims the SPEC.md stub, as the real tree does."""
        files = base_files()
        del files["SPEC_impl.md"]
        files["CONTRACT/index.md"] = files["CONTRACT/index.md"].replace(
            'summary = "Farhelm."\n',
            'summary = "Farhelm."\nmixed = ["."]\n\n[[owns]]\npath = "SPEC.md"\ntag = "permanent"\nreason = "stub"\n',
        )
        return files

    def test_a_deleted_root_spec_is_reported_as_retired(self):
        """Before this, `spec-for SPEC_impl.md` told the reader to claim a new file in the mixed root, an instruction
        to recreate a document that must stay gone.

        Spec: a path naming SPEC_impl.md (or SPEC.md) absent from the tree is one error naming the retired root spec,
        its frozen copy and `spec-for --old`, instead of the mixed-directory error; in a diff the deletion is an
        ordinary vanished path with no error.
        """
        mapping = mapping_of(self.files_after_cutover())
        premise = sf.resolve(mapping, ["NEW.md"])
        self.assertIn("new file in mixed directory . must be claimed", premise.errors[0], "premise: a mixed root")
        result = sf.resolve(mapping, ["SPEC_impl.md"])
        self.assertEqual(len(result.errors), 1, result.errors)
        self.assertIn("SPEC_impl.md is the retired root spec, frozen in spec-lore/frozen/SPEC_impl.md", result.errors[0])
        self.assertIn("spec-for --old '<citation>'", result.errors[0])
        self.assertEqual(sf.resolve(mapping, ["SPEC_impl.md"], diff_mode=True).errors, [])
        files = self.files_after_cutover()
        del files["SPEC.md"]
        files["CONTRACT/index.md"] = files["CONTRACT/index.md"].replace(
            '[[owns]]\npath = "SPEC.md"\ntag = "permanent"\nreason = "stub"\n', "")
        gone = sf.resolve(mapping_of(files), ["SPEC.md"])
        self.assertEqual(len(gone.errors), 1, gone.errors)
        self.assertIn("SPEC.md is the retired root spec", gone.errors[0])

    def test_the_stub_routes_with_a_note(self):
        """The stub is a real file someone may edit, so it routes normally; the note stops a reader taking it for the
        old product spec.

        Spec: after the cutover, routing SPEC.md gives no error and a note naming the stub and `--old`, which the
        human listing prints once even when SPEC.md is given twice; before the cutover, when SPEC.md is still the
        product spec, there is no note.
        """
        result = sf.resolve(mapping_of(self.files_after_cutover()), ["SPEC.md", "SPEC.md"])
        self.assertEqual((result.errors, result.owners), ([], ["."]))
        self.assertEqual(len(result.notes), 1)
        self.assertIn("SPEC.md is the stub", result.notes[0])
        out = io.StringIO()
        sf.render(result, out)
        self.assertTrue(out.getvalue().startswith("note: SPEC.md is the stub"), out.getvalue())
        self.assertEqual(sf.resolve(mapping_of(base_files()), ["SPEC.md"]).notes, [])

    def test_cli_exit_status_and_message(self):
        """The error reaches stderr with exit 1, as an agent running the command sees it."""
        repo = GitRepo(self)
        repo.write(self.files_after_cutover())
        code, out, err = repo.cli("SPEC_impl.md")
        self.assertEqual(code, 1)
        self.assertIn("spec-for: error: SPEC_impl.md is the retired root spec", err)
        self.assertNotIn("mixed directory", err)


# ---------------------------------------------------------------------------------------------------------------------
# --old and new-id
# ---------------------------------------------------------------------------------------------------------------------


LEDGER = [
    {"unit": "P0379", "source": "SPEC.md", "obligations": [{"ob": "P0379.1", "rule": "R-1SE55"}],
     "headings": ["Sessions", "Status"], "lines": [10, 20],
     "sentences": ["A session shows its status in the list."], "destinations": [{"rule": "R-1SE55",
                                                                                "file": "CONTRACT/sessions.md"}],
     "retired": None},
    {"unit": "u2", "source": "SPEC.md", "headings": ["Hosts", "Status"], "lines": [30, 40],
     "sentences": ["A host shows   its status."], "destinations": [], "retired": "superseded by the hosts page"},
    {"unit": "u3", "source": "SPEC_impl.md", "headings": ["GUI architecture", "Drafts"], "lines": [5, 9],
     "sentences": ["Drafts are saved per session."],
     "destinations": [{"rule": "R-9GV1A", "file": "crates/gui/CONTRACT.md"}],
     "retired": None},
    {"unit": "u4", "source": "SPEC_impl.md", "headings": ["GUI architecture", "Drafts", "Undo"], "lines": [10, 12],
     "sentences": ["Undo is per draft."], "destinations": [{"rule": "R-AGV1B", "file": "crates/gui/INTERNALS.md"}],
     "retired": None},
]


class OldTest(unittest.TestCase):
    """--old keeps frozen material's citations of the old specs useful after the cutover."""

    def old(self, citation):
        return sf.resolve_old(LEDGER, citation)

    def test_heading_and_heading_path(self):
        """A single heading may match several sections; a source plus a heading path narrows it to one section.

        Spec: matching is exact heading text, in order; the matched section includes its subsections' units.
        """
        status = self.old('"Status"')
        self.assertEqual([g["title"] for g in status["groups"]],
                         ['SPEC.md, "Sessions", "Status"', 'SPEC.md, "Hosts", "Status"'])
        narrowed = self.old('SPEC.md, "Sessions", "Status"')
        self.assertEqual([u["unit"] for g in narrowed["groups"] for u in g["units"]], ["P0379"])
        drafts = self.old('SPEC_impl.md, "GUI architecture", "Drafts"')
        self.assertEqual(len(drafts["groups"]), 1)
        self.assertEqual([u["unit"] for u in drafts["groups"][0]["units"]], ["u3", "u4"])

    def test_sentence_fragment_line_and_bare_filename(self):
        """Quoted prose matches by whitespace-normalized substring; line references and filenames resolve too."""
        self.assertEqual(self.old('"host shows its"')["groups"][0]["units"][0]["unit"], "u2")
        self.assertEqual(self.old("SPEC_impl.md:11")["groups"][0]["units"][0]["unit"], "u4")
        self.assertEqual(self.old("SPEC.md")["frozen"], "spec-lore/frozen/SPEC.md")
        out = io.StringIO()
        sf.render_old(self.old('"host shows its"'), out)
        self.assertIn("lines 30-40: retired: superseded by the hosts page", out.getvalue())

    def test_unit_and_obligation_ids(self):
        """Ledger IDs are the precise citation form for frozen material; they resolve without heading guesswork.

        Spec: `--old P0379` resolves the unit; `--old P0379.1` resolves an obligation from the unit's
        `obligations` list to its rule (and the rule's file); an unknown ID-shaped citation is a no-match error.
        """
        unit = self.old("P0379")
        self.assertEqual([u["unit"] for g in unit["groups"] for u in g["units"]], ["P0379"])
        self.assertIn("(unit P0379)", unit["groups"][0]["title"])
        obligation = self.old("P0379.1")
        self.assertEqual(obligation["groups"][0]["obligation"], {"ob": "P0379.1", "rule": "R-1SE55"})
        out = io.StringIO()
        sf.render_old(obligation, out)
        self.assertIn("obligation P0379.1: R-1SE55 in CONTRACT/sessions.md", out.getvalue())
        self.assertIn("no ledger unit matches", self.old("I0138.4")["error"])

    def test_an_obligation_without_a_rule_shows_its_disposition(self):
        """About 300 real obligations went to history or were dropped; printing "?" for them read as a broken ledger.

        Spec: an obligation with no rule prints its disposition (`disp`) and, when recorded, the file it went to.
        """
        unit = {"unit": "P0015", "source": "SPEC.md", "headings": ["Topology"], "lines": [91, 97],
                "obligations": [{"ob": "P0015.4", "disp": "history", "rule": None, "file": "spec-lore/HISTORY.md"},
                                {"ob": "P0015.5", "disp": "dropped", "rule": None}],
                "destinations": [{"rule": "history", "file": "spec-lore/HISTORY.md"}], "retired": None}
        for ob, expected in (("P0015.4", "obligation P0015.4: history in spec-lore/HISTORY.md\n"),
                             ("P0015.5", "obligation P0015.5: dropped\n")):
            out = io.StringIO()
            sf.render_old(sf.resolve_old(LEDGER + [unit], ob), out)
            self.assertTrue(out.getvalue().endswith(expected), out.getvalue())
            self.assertNotIn("?", out.getvalue())

    def test_a_retired_unit_lists_its_obligations_pointers(self):
        """A unit with no live rule printed only "retired: no live rule: enforcement", so someone citing an old
        acceptance case by unit (P0408) never learned which rule now enforces it, though `--old P0408.1` knew.

        Spec: a retired unit's line is followed by one indented line per obligation, the same text `--old <ob>`
        prints after "obligation <ob>: " (the enforcing rule, the placement file, the dropped obligation's code
        pointer); a dropped obligation's pointer object prints as `symbol: "excerpt"`, with its file only when it is
        not the obligation's own, and its `also` after; a unit with a live rule lists no obligation lines.
        """
        pointer = {"file": "crates/helm/src/lib.rs", "symbol": "module docs", "excerpt": "Hosts are read once."}
        elsewhere = {"file": "crates/proto/src/lib.rs", "symbol": "enum Frame", "excerpt": "One frame per write.",
                     "also": "vendor/README.md lines 7-9"}
        unit = {
            "unit": "P0408", "source": "SPEC.md", "headings": ["Acceptance"], "lines": [90, 92],
            "sentences": ["Tab moves focus."],
            "obligations": [
                {"ob": "P0408.1", "disp": "enforcement", "rule": None, "file": "CONTRACT/focus.md",
                 "detail": "R-1SE55"},
                {"ob": "P0408.2", "disp": "dropped", "rule": None, "file": "crates/helm/src/lib.rs", "detail": pointer},
                {"ob": "P0408.3", "disp": "dropped", "rule": None, "file": "crates/helm/src/lib.rs",
                 "detail": elsewhere},
            ],
            "destinations": [], "retired": "no live rule: dropped, enforcement",
        }
        ledger = LEDGER + [unit]
        expected = [
            "  lines 90-92: retired: no live rule: dropped, enforcement",
            "    obligation P0408.1: enforcement in CONTRACT/focus.md (R-1SE55)",
            '    obligation P0408.2: dropped in crates/helm/src/lib.rs (module docs: "Hosts are read once.")',
            "    obligation P0408.3: dropped in crates/helm/src/lib.rs (crates/proto/src/lib.rs, enum Frame: "
            '"One frame per write."; also vendor/README.md lines 7-9)',
        ]
        out = io.StringIO()
        sf.render_old(sf.resolve_old(ledger, "P0408"), out)
        self.assertEqual(out.getvalue().splitlines()[1:], expected)
        # The obligation view and the unit view say the same thing about one obligation.
        out = io.StringIO()
        sf.render_old(sf.resolve_old(ledger, "P0408.2"), out)
        self.assertEqual(out.getvalue().splitlines()[1], expected[2].replace("    ", "  ", 1))
        out = io.StringIO()
        sf.render_old(sf.resolve_old(ledger, "P0379"), out)
        self.assertNotIn("obligation", out.getvalue())

    def test_a_rule_id_lists_the_old_units_that_went_to_it(self):
        """Before changing a rule, its author needs the old text it came from; the ledger answered only the forward
        question, so this took a grep of the index.

        Spec: `--old R-XXXXX` lists each unit with an obligation naming the rule (or a destination naming it, with
        no obligation IDs then): source, line span, headings, unit ID and the obligation IDs; JSON carries them as
        `sources`; an ID that no unit went to and the module tree does not define is a no-match error, exit 1.
        """
        by_obligation = self.old("R-1SE55")
        self.assertEqual(by_obligation["sources"], [{
            "unit": "P0379", "source": "SPEC.md", "lines": [10, 20], "headings": ["Sessions", "Status"],
            "obligations": ["P0379.1"],
        }])
        out = io.StringIO()
        sf.render_old(by_obligation, out)
        self.assertEqual(out.getvalue(), "old units whose obligations went to R-1SE55:\n"
                                         '  SPEC.md lines 10-20, "Sessions", "Status" (unit P0379): P0379.1\n')
        by_destination = self.old("R-AGV1B")
        self.assertEqual([(s["unit"], s["obligations"]) for s in by_destination["sources"]], [("u4", [])])
        self.assertIn("no old unit's obligations went to R-QQQQ1", self.old("R-QQQQ1")["error"])
        repo = GitRepo(self)
        repo.write({**base_files(), sf.LEDGER_INDEX: "\n".join(json.dumps(u) for u in LEDGER) + "\n"})
        code, out, err = repo.cli("--old", "R-9GV1A")
        self.assertEqual(code, 0, err)
        self.assertIn('SPEC_impl.md lines 5-9, "GUI architecture", "Drafts" (unit u3)', out)
        code, out, err = repo.cli("--json", "--old", "R-QQQQ1")
        self.assertEqual((code, json.loads(out)["sources"]), (1, []))

    def test_a_split_obligation_shows_every_rule_in_both_directions(self):
        """Two real obligations (I0045.7, I0570.3) were split after the migration, one sentence becoming two rules in
        different modules. With only one rule on the obligation, `--old` sent a reviewer to half of it, and the
        reverse lookup found the new rule's unit but not which obligation it came from.

        Spec: an obligation's optional `also` lists the rules it went to beyond `rule`. Looking up the obligation
        shows every one with its file (`rules` in JSON); the unit and a citation of its section show both through
        the destinations; `--old` with either rule ID, backticked or not, names the obligation, and an unrelated
        obligation of the same unit is named only for its own rule.
        """
        unit = {
            "unit": "I0001", "source": "SPEC_impl.md", "headings": ["Settings", "SSH keys"], "lines": [50, 60],
            "sentences": ["A timed-out key creation is read once, never polled."],
            "obligations": [
                {"ob": "I0001.1", "disp": "rule", "rule": "R-8HE1M"},
                {"ob": "I0001.2", "disp": "partial", "rule": "R-7HE1M", "also": ["R-5PR0T"], "detail": "cites R-1SE55"},
            ],
            "destinations": [{"rule": "R-8HE1M", "file": "crates/helm/INTERNALS.md"},
                             {"rule": "R-7HE1M", "file": "crates/helm/CONTRACT.md"},
                             {"rule": "R-5PR0T", "file": "crates/proto/CONTRACT.md"}],
            "retired": None,
        }
        ledger = LEDGER + [unit]
        both = "R-7HE1M in crates/helm/CONTRACT.md; R-5PR0T in crates/proto/CONTRACT.md"

        obligation = sf.resolve_old(ledger, "I0001.2")
        self.assertEqual([(r["rule"], r["file"]) for r in obligation["groups"][0]["rules"]], [
            ("R-7HE1M", "crates/helm/CONTRACT.md"), ("R-5PR0T", "crates/proto/CONTRACT.md"),
        ])
        out = io.StringIO()
        sf.render_old(obligation, out)
        self.assertTrue(out.getvalue().endswith(f"  obligation I0001.2: {both} (partial: cites R-1SE55)\n"),
                        out.getvalue())
        out = io.StringIO()
        sf.render_old(sf.resolve_old(ledger, "I0001.1"), out)
        self.assertTrue(out.getvalue().endswith("  obligation I0001.1: R-8HE1M in crates/helm/INTERNALS.md\n"),
                        out.getvalue())
        for citation in ("I0001", 'SPEC_impl.md, "Settings", "SSH keys"', '"read once, never polled"'):
            out = io.StringIO()
            sf.render_old(sf.resolve_old(ledger, citation), out)
            self.assertIn(both, out.getvalue(), citation)

        for rule_id in ("R-7HE1M", "R-5PR0T", "`R-5PR0T`"):
            sources = sf.resolve_old(ledger, rule_id)["sources"]
            self.assertEqual([(s["unit"], s["obligations"]) for s in sources], [("I0001", ["I0001.2"])], rule_id)
        self.assertEqual(sf.resolve_old(ledger, "R-8HE1M")["sources"][0]["obligations"], ["I0001.1"])

        repo = GitRepo(self)
        repo.write({**base_files(), sf.LEDGER_INDEX: "\n".join(json.dumps(u) for u in ledger) + "\n"})
        code, out, err = repo.cli("--json", "--old", "I0001.2")
        self.assertEqual(code, 0, err)
        group = json.loads(out)["groups"][0]
        self.assertEqual([r["rule"] for r in group["rules"]], ["R-7HE1M", "R-5PR0T"])
        self.assertEqual(group["obligation"]["also"], ["R-5PR0T"])
        code, out, err = repo.cli("--json", "--old", "R-5PR0T")
        self.assertEqual((code, json.loads(out)["sources"][0]["obligations"]), (0, ["I0001.2"]), err)
        code, out, err = repo.cli("--old", "R-5PR0T")
        self.assertIn('"Settings", "SSH keys" (unit I0001): I0001.2', out)

    def test_rules_are_shown_in_their_current_file_not_the_recorded_one(self):
        """The ledger is frozen once the migration lands, so the files its destinations record go stale as rules
        move; before this, 14 real destinations already pointed at files their rules had left, and `--old` sent
        readers there.

        Spec: `--old` shows each rule in the spec file that defines it now, by unit, by citation and by obligation
        (JSON: `file` is current, `recorded_file` the ledger's, `defined` True); a rule defined nowhere any more
        prints "R-X, no longer defined; recorded in <file>" (`defined` False); the `history` destination and an
        obligation that went to history keep the recorded file.
        """
        unit = {
            "unit": "P0002", "source": "SPEC.md", "headings": ["Helm"], "lines": [70, 80],
            "sentences": ["The helm owns sessions."],
            "obligations": [{"ob": "P0002.1", "disp": "rule", "rule": "R-7HE1M"},
                            {"ob": "P0002.2", "disp": "rule", "rule": "R-ZZZZ9"},
                            {"ob": "P0002.3", "disp": "history", "rule": None, "file": "spec-lore/HISTORY.md"}],
            "destinations": [{"rule": "R-7HE1M", "file": "crates/old-helm/CONTRACT.md"},
                             {"rule": "R-ZZZZ9", "file": "crates/gone/CONTRACT.md"},
                             {"rule": "history", "file": "spec-lore/HISTORY.md"}],
            "retired": None,
        }
        files = base_files()
        self.assertIn("### R-7HE1M:", files["crates/helm/CONTRACT.md"], "premise: the rule moved to the helm")
        self.assertNotIn("crates/old-helm/CONTRACT.md", files, "premise: its recorded file is gone")
        self.assertFalse(any("### R-ZZZZ9:" in text for text in files.values()), "premise: R-ZZZZ9 is defined nowhere")
        repo = GitRepo(self)
        repo.write({**files, sf.LEDGER_INDEX: json.dumps(unit) + "\n"})

        moved = "R-7HE1M in crates/helm/CONTRACT.md"
        gone = "R-ZZZZ9, no longer defined; recorded in crates/gone/CONTRACT.md"
        for citation in ("P0002", '"The helm owns"'):
            code, out, err = repo.cli("--old", citation)
            self.assertEqual(code, 0, err)
            self.assertIn(f"  lines 70-80: {moved}; {gone}; history in spec-lore/HISTORY.md\n", out, citation)
        for ob, expected in (("P0002.1", moved), ("P0002.2", gone), ("P0002.3", "history in spec-lore/HISTORY.md")):
            code, out, err = repo.cli("--old", ob)
            self.assertTrue(out.endswith(f"  obligation {ob}: {expected}\n"), out)
        code, out, err = repo.cli("--json", "--old", "P0002.1")
        self.assertEqual(json.loads(out)["groups"][0]["rules"], [{
            "rule": "R-7HE1M", "file": "crates/helm/CONTRACT.md", "recorded_file": "crates/old-helm/CONTRACT.md",
            "defined": True,
        }])
        code, out, err = repo.cli("--json", "--old", "P0002")
        located = json.loads(out)["groups"][0]["units"][0]["located"]
        self.assertEqual([(l["file"], l["defined"]) for l in located], [
            ("crates/helm/CONTRACT.md", True), ("crates/gone/CONTRACT.md", False), ("spec-lore/HISTORY.md", None),
        ])

    def test_a_live_rule_without_an_old_source_is_an_answer(self):
        """Rules written after the cutover (concern triggers, for instance) have no old source. Exiting 1 with an
        error made that valid answer look like a failed lookup, while a mistyped ID needs to stay an error.

        Spec: `--old R-XXXXX` for a rule defined in the module tree that no ledger unit went to exits 0 and says it
        has no source in the old root specs (JSON: empty `sources`, no `error`); an ID defined nowhere is a no-match
        error, exit 1.
        """
        repo = GitRepo(self)
        repo.write({**base_files(), sf.LEDGER_INDEX: "\n".join(json.dumps(u) for u in LEDGER) + "\n"})
        self.assertEqual(self.old("R-7HE1M")["sources"], [], "premise: no fixture unit went to the helm's rule")
        code, out, err = repo.cli("--old", "R-7HE1M")
        self.assertEqual((code, err), (0, ""))
        self.assertEqual(out, "R-7HE1M has no source in the old root specs: no ledger unit went to it\n")
        code, out, err = repo.cli("--json", "--old", "R-7HE1M")
        self.assertEqual((code, json.loads(out)["sources"], json.loads(out)["error"]), (0, [], None))
        code, out, err = repo.cli("--old", "R-QQQQ1")
        self.assertEqual(code, 1)
        self.assertIn("no old unit's obligations went to R-QQQQ1", err)

    def test_no_match_suggests_headings(self):
        """A citation that matches nothing is an error that points at the nearest real headings, not silence."""
        result = self.old('"Statuss"')
        self.assertIn("no ledger unit matches", result["error"])
        self.assertIn("'Status'", result["error"])

    def test_cli_without_and_with_the_ledger(self):
        """Before the cutover there is no ledger; that must be a clear error, not a crash or an empty answer."""
        repo = GitRepo(self)
        repo.write(base_files())
        code, out, err = repo.cli("--old", "SPEC.md")
        self.assertEqual(code, 1)
        self.assertIn("no ledger index at spec-lore/ledger/old-index.jsonl", err)
        repo.write({sf.LEDGER_INDEX: "\n".join(json.dumps(u) for u in LEDGER) + "\n"})
        code, out, err = repo.cli("--old", 'SPEC_impl.md, "GUI architecture", "Drafts"')
        self.assertEqual(code, 0, err)
        self.assertIn("R-9GV1A in crates/gui/CONTRACT.md", out)
        code, out, err = repo.cli("--old", '"Nothing like it"')
        self.assertEqual(code, 1)

    def test_sentences_come_from_the_frozen_copy_when_the_index_omits_them(self):
        """The index may leave out each unit's text, so it does not store the frozen specs a second time.

        Spec: a unit without `sentences` is matched against its `lines` span of `spec-lore/frozen/<source>`.
        """
        repo = GitRepo(self)
        files = base_files()
        files["spec-lore/frozen/SPEC.md"] = "# Hosts\n\nA host shows a mark beside its name.\nUnrelated.\n"
        unit = {"unit": "P0001", "source": "SPEC.md", "headings": ["Hosts"], "lines": [3, 3],
                "destinations": [{"rule": "R-7HE1M", "file": "crates/helm/CONTRACT.md"}], "retired": None}
        files[sf.LEDGER_INDEX] = json.dumps(unit) + "\n"
        repo.write(files)
        code, out, err = repo.cli("--old", '"shows a mark beside"')
        self.assertEqual(code, 0, err)
        self.assertIn("R-7HE1M in crates/helm/CONTRACT.md", out)
        code, out, err = repo.cli("--old", '"Unrelated"')
        self.assertEqual(code, 1)


class NewIdTest(unittest.TestCase):
    """new-id mints IDs no spec, history, ledger or extra file uses, so concurrent agents do not collide by reuse."""

    def test_minted_ids_are_well_formed_and_distinct(self):
        """Real draws from the minter are rule IDs; whether it skips taken ones is pinned with forced draws below."""
        minted = sf.new_ids(set(), 50)
        self.assertEqual(len(set(minted)), 50)
        self.assertTrue(all(sf.RULE_ID.fullmatch(i) for i in minted))

    def test_minted_ids_skip_used_ones_repeats_and_the_placeholder(self):
        """A minter that handed out a used ID would let a new rule reuse a retired one, which `check` cannot see; with
        random draws over 33.5 million IDs the skips were almost never exercised, so the draws are forced here.

        Spec: a candidate already in `used`, one already minted in this call, and the placeholder `R-XXXXX` are each
        drawn again; every character comes from the rule-ID alphabet.
        """
        candidates = ["R-AAAAA", "R-BBBBB", "R-BBBBB", sf.PLACEHOLDER_ID, "R-CCCCC"]
        draws = iter("".join(c[2:] for c in candidates))
        alphabets = []

        def choose(alphabet):
            alphabets.append(alphabet)
            return next(draws)

        with mock.patch.object(sf.secrets, "choice", side_effect=choose):
            minted = sf.new_ids({"R-AAAAA"}, 2)
        self.assertEqual(minted, ["R-BBBBB", "R-CCCCC"])
        self.assertEqual(len(alphabets), 5 * len(candidates), "every forced candidate was drawn")
        self.assertEqual(set(alphabets), {sf.RULE_ID_ALPHABET})

    def test_used_ids_come_from_specs_spec_lore_and_also_files(self):
        """Taken IDs include spec files, history, the ledger index and `--also` files; the CLI prints N IDs."""
        repo = GitRepo(self)
        repo.write(base_files())
        repo.write({"spec-lore/ledger/old-index.jsonl": '{"destinations": [{"rule": "R-1EDG1"}]}\n',
                    "notes.txt": "R-A1S01\n"})
        mapping = sf.load_mapping(sf.worktree(repo.root))
        used = sf.used_ids(mapping, [str(repo.root / "notes.txt")])
        self.assertTrue({"R-7HE1M", "R-ZZZZ9", "R-1EDG1", "R-A1S01"} <= used)
        code, out, _ = repo.cli("new-id", "--count", "3")
        self.assertEqual(code, 0)
        self.assertEqual(len(out.split()), 3)


# ---------------------------------------------------------------------------------------------------------------------
# Base and head
# ---------------------------------------------------------------------------------------------------------------------


class BaseHeadTest(unittest.TestCase):
    """A diff resolves under both mappings, so a manifest edit or a move cannot silently drop obligations."""

    def setUp(self):
        self.repo = GitRepo(self)
        self.repo.write(base_files())
        self.base = self.repo.commit("base")

    def diff(self, spec_arg):
        code, out, err = self.repo.cli("--json", "--diff", spec_arg)
        return code, json.loads(out), err

    def test_a_manifest_edit_dropping_a_claim_keeps_the_old_obligations(self):
        """Dropping a claim (and the part it implemented) still lists what the old owner was bound to.

        The claimer stays an owner under head (its manifest changed), so the base mapping's contribution shows up as
        the obligation head no longer has: the alerts part, marked as coming from the base mapping.
        """
        ntfy = base_files()["crates/ntfy/CONTRACT.md"]
        start, end = ntfy.index("[[owns]]"), ntfy.index("+++", 4)
        self.repo.write({
            "crates/ntfy/CONTRACT.md": (ntfy[:start] + ntfy[end:]).replace('implements = ["alerts"]', ""),
            "crates/helm/src/ntfy.rs": "// changed\n",
            "crates/gui/CONTRACT.md": base_files()["crates/gui/CONTRACT.md"].replace('implements = ["alerts"]', ""),
        })
        head = self.repo.commit("drop claim")
        code, data, err = self.diff(f"{self.base}..{head}")
        by_path = {e["path"]: e for e in data["entries"]}
        self.assertIn("crates/ntfy", data["modules"])
        self.assertIn("crates/helm", data["modules"], "under head the helm owns ntfy.rs again")
        self.assertEqual(by_path["CONTRACT/alerts.md"]["mapping"], "base")
        self.assertEqual(by_path["crates/helm/CONTRACT.md"]["mapping"], "head")

    def test_a_file_move_lists_both_modules(self):
        """A move's old and new names both resolve, so the module losing the file is listed too."""
        self.repo.git("mv", "crates/helm/src/lib.rs", "crates/proto/src/moved.rs")
        head = self.repo.commit("move")
        code, data, err = self.diff(f"{self.base}..{head}")
        self.assertEqual(code, 0, err)
        self.assertEqual(sorted(data["modules"]), ["crates/helm", "crates/proto"])

    def test_a_module_removed_in_head_is_listed_from_the_base_mapping(self):
        """A module deleted by the change still lists its own files, marked as base mapping, and in the header."""
        self.repo.remove("crates/ntfy/CONTRACT.md", "crates/ntfy/INTERNALS.md")
        self.repo.write({"crates/ntfy/README.md": "gone\n"})
        head = self.repo.commit("remove module")
        code, out, err = self.repo.cli("--diff", f"{self.base}..{head}")
        self.assertIn("crates/ntfy (base mapping)", out)
        self.assertRegex(out, r"crates/ntfy/INTERNALS.md +owner \(base mapping\)")

    def test_a_changed_contract_lists_dependents(self):
        """The blast radius of a changed CONTRACT reaches every dependent's CONTRACT."""
        self.repo.write({"crates/proto/CONTRACT.md": base_files()["crates/proto/CONTRACT.md"].replace(
            "Frames are length prefixed.", "Frames are length prefixed, big endian.")})
        code, data, err = self.diff(self.base)
        self.assertEqual(code, 0, err)
        reasons = {e["path"]: e["reason"] for e in data["entries"]}
        self.assertEqual(reasons["crates/helm/CONTRACT.md"], "depends on changed crates/proto")

    def test_working_tree_diff_includes_untracked_files_and_content_triggers(self):
        """`--diff <base>` sees new untracked files (jj's new files look like that) and their lines for triggers."""
        self.repo.write({"crates/gui/src/focus/new.rs": "#[derive(Clone, Serialize)]\nstruct S;\n"})
        code, data, err = self.diff(self.base)
        self.assertEqual(data["paths"], ["crates/gui/src/focus/new.rs"])
        self.assertTrue(any(e["reason"].startswith("trigger wire-format") for e in data["entries"]))

    def test_a_bookkeeping_paths_changed_lines_fire_no_content_trigger(self):
        """A changelog fragment that mentions a watched name (`get.farhelm.io`, say) must not open that concern.

        Spec: in a diff, changed lines are attributed to their file through the patch headers, for modified, added,
        deleted, space-named and untracked files alike, and a bookkeeping file's lines are not searched; the same
        line in an ordinary file still fires the trigger.
        """
        line = "#[derive(Clone, Serialize)]\n"
        repo = GitRepo(self)
        repo.write(bookkeeping_files())
        # old.md shares nothing with the files added beside it, so git reports a deletion rather than a rename.
        repo.write({"crates/helm/fragments/one.md": line,
                    "crates/helm/fragments/old.md": "an older note\nwith more lines\nthan the others\n" + line})
        base = repo.commit("base")
        repo.remove("crates/helm/fragments/old.md")
        # git quotes a non-ASCII name in patch headers unless told not to, which would leave its lines unattributed.
        repo.write({"crates/helm/fragments/one.md": line + line, "crates/helm/fragments/with space.md": line,
                    "crates/helm/fragments/café.md": line})
        head = repo.commit("notes")
        self.assertIn("D\tcrates/helm/fragments/old.md", repo.git("diff", "--name-status", "-M", base, head),
                      "premise: git reports old.md deleted, not renamed")
        repo.write({"crates/helm/fragments/untracked.md": line})

        def fired(spec_arg):
            code, out, err = repo.cli("--json", "--diff", spec_arg)
            self.assertEqual(code, 0, err)
            data = json.loads(out)
            return data, any(e["reason"].startswith("trigger wire-format") for e in data["entries"])

        data, trigger = fired(f"{base}..{head}")
        self.assertEqual(sorted(data["paths"]), [
            "crates/helm/fragments/café.md", "crates/helm/fragments/old.md", "crates/helm/fragments/one.md",
            "crates/helm/fragments/with space.md",
        ], "premise: modified, deleted, space-named and non-ASCII notes are all in the diff")
        self.assertFalse(trigger)
        data, trigger = fired(base)
        self.assertIn("crates/helm/fragments/untracked.md", data["paths"], "premise")
        self.assertFalse(trigger)
        repo.write({"crates/gui/src/main.rs": line})
        self.assertTrue(fired(base)[1])

    def test_a_base_without_module_specs_resolves_against_head_with_a_note(self):
        """The cutover commit's base has no module specs; the old root specs were authoritative there."""
        repo = GitRepo(self)
        repo.write({"AGENTS.md": SYNTHETIC_AGENTS, "crates/helm/src/lib.rs": "// old\n"})
        base = repo.commit("pre-cutover")
        repo.write(base_files())
        head = repo.commit("cutover")
        code, out, err = repo.cli("--diff", f"{base}..{head}", "--json")
        data = json.loads(out)
        self.assertEqual(code, 0, err)
        self.assertEqual(data["notes"], [
            "base revision predates the module specs; resolved against head only; the old root specs were "
            "authoritative at base, see spec-lore/frozen/"
        ])
        # Head resolution actually happened (an empty listing would also have no base entries).
        by_path = {e["path"]: e for e in data["entries"]}
        self.assertEqual(by_path["crates/helm/CONTRACT.md"]["mapping"], "head")
        self.assertFalse([e for e in data["entries"] if e["mapping"] == "base"])

    def claim_in_mixed_directory(self) -> tuple[str, str]:
        """Commit a file in the mixed directory crates/gui/src claimed by crates/ntfy; return (revision, manifest).

        The returned manifest is crates/ntfy's without that claim, which a change removing the file must restore,
        because check requires every claim to name an existing file.
        """
        ntfy = base_files()["crates/ntfy/CONTRACT.md"]
        old_reason = 'reason = "moves to crates/ntfy later"\n'
        claim = '\n[[owns]]\npath = "crates/gui/src/extra.rs"\ntag = "move"\nreason = "moves to crates/ntfy"\n'
        self.repo.write({"crates/gui/src/extra.rs": "// extra\n", "crates/ntfy/CONTRACT.md": ntfy.replace(
            old_reason, old_reason + claim)})
        revision = self.repo.commit("claim a file in a mixed directory")
        self.assertEqual(sf.run_checks(sf.load_mapping(sf.worktree(self.repo.root))).errors, [], "premise")
        return revision, ntfy

    def test_deleting_a_claimed_file_in_a_mixed_directory_is_not_an_unclaimed_new_file(self):
        """The deletion and its claim removal are both check-clean, so the diff must resolve without error.

        Spec: a path absent from the head tree is not "new" and falls through to its nearest module under head; the
        claimer is still listed. Path mode keeps the error for a planned file there.
        """
        base, ntfy = self.claim_in_mixed_directory()
        self.repo.remove("crates/gui/src/extra.rs")
        self.repo.write({"crates/ntfy/CONTRACT.md": ntfy})
        head = self.repo.commit("delete it")
        self.assertEqual(sf.run_checks(sf.load_mapping(sf.worktree(self.repo.root))).errors, [], "premise")
        code, data, err = self.diff(f"{base}..{head}")
        self.assertEqual((code, data["errors"]), (0, []), err)
        self.assertIn("crates/gui", data["modules"])
        self.assertIn("crates/ntfy", data["modules"])
        self.assertEqual(self.repo.cli("crates/gui/src/planned.rs")[0], 1)

    def test_moving_a_claimed_file_out_of_a_mixed_directory_resolves(self):
        """The move PR shape (move the file, retire its claim) is the backlog of moves; it must not fail."""
        base, ntfy = self.claim_in_mixed_directory()
        self.repo.git("mv", "crates/gui/src/extra.rs", "crates/gui/extra.rs")
        self.repo.write({"crates/ntfy/CONTRACT.md": ntfy})
        head = self.repo.commit("move it")
        code, data, err = self.diff(f"{base}..{head}")
        self.assertEqual((code, data["errors"]), (0, []), err)
        self.assertIn("crates/gui/src/extra.rs", data["paths"])
        self.assertIn("crates/gui/extra.rs", data["paths"])

    def test_deleting_fixtures_under_a_directory_claim_resolves(self):
        """A deleted fixture is no longer in the tree, so its claim comes only from the directory above it; losing
        that, or failing on it, would drop the claimer's obligations from the very change that retires fixtures.

        Spec: a vanished file under a directory claim that still stands is claimed by the claimer under both
        mappings, without error. When the whole set goes with its claim, head gives the vanished files to the module
        holding the directory, and the base mapping still lists the claimer.
        """
        repo = GitRepo(self)
        files = directory_claim_files()
        repo.write(files)
        base = repo.commit("fixtures")
        fixture = DirectoryClaimTest.FIXTURES + "sub/b.json"
        repo.remove(fixture)
        head = repo.commit("drop one fixture")
        self.assertEqual(sf.run_checks(sf.load_mapping(sf.worktree(repo.root))).errors, [], "premise")
        code, out, err = repo.cli("--json", "--diff", f"{base}..{head}")
        data = json.loads(out)
        self.assertEqual((code, data["errors"]), (0, []), err)
        self.assertEqual((data["paths"], data["modules"], data["claimed"]), ([fixture], ["crates/proto"], [fixture]))

        repo.remove(DirectoryClaimTest.FIXTURES + "a.json")
        repo.write({"crates/proto/CONTRACT.md": base_files()["crates/proto/CONTRACT.md"]})
        gone = repo.commit("drop the set and its claim")
        self.assertEqual(sf.run_checks(sf.load_mapping(sf.worktree(repo.root))).errors, [], "premise")
        code, out, err = repo.cli("--json", "--diff", f"{base}..{gone}")
        data = json.loads(out)
        self.assertEqual((code, data["errors"]), (0, []), err)
        self.assertEqual(sorted(data["modules"]), ["crates/helm", "crates/proto"])

    def test_replacing_per_file_claims_by_a_directory_claim_resolves(self):
        """Converting a fixture set's per-file claims to one directory claim is this tool's own transition, and a
        fixture added in the same change has no claim at all under the base mapping, in a directory declared mixed.

        Spec: with the set's directory declared mixed, base claiming each fixture by exact path and head claiming the
        directory instead, a diff that edits one fixture and adds another resolves without error. Head gives both
        fixtures to the claimer, as claimed paths. Base agrees on the edited one; the added one is not in the base
        tree, so base gives it to the module holding its directory, listed as a base-only module, rather than failing
        it as an unclaimed new file.
        """
        repo = GitRepo(self)
        fixtures = DirectoryClaimTest.FIXTURES
        mixed = 'summary = "The helm."\nmixed = ["crates/helm/tests/fixtures/sub"]'
        files = directory_claim_files()
        files["crates/helm/CONTRACT.md"] = files["crates/helm/CONTRACT.md"].replace('summary = "The helm."', mixed)
        per_file = dict(files)
        per_file["crates/proto/CONTRACT.md"] = base_files()["crates/proto/CONTRACT.md"].replace(
            'summary = "Wire."', 'summary = "Wire."' + owns(fixtures + "a.json", "golden frames proto replays")
            + owns(fixtures + "sub/b.json", "golden frames proto replays"))
        repo.write(per_file)
        self.assertEqual(sf.run_checks(sf.load_mapping(sf.worktree(repo.root))).errors, [], "premise")
        base = repo.commit("per-file claims")
        edited, new = fixtures + "sub/b.json", fixtures + "sub/c.json"
        repo.write({"crates/proto/CONTRACT.md": files["crates/proto/CONTRACT.md"], edited: "[]\n", new: "{}\n"})
        head = repo.commit("one directory claim")
        self.assertEqual(sf.run_checks(sf.load_mapping(sf.worktree(repo.root))).errors, [], "premise")
        code, out, err = repo.cli("--json", "--diff", f"{base}..{head}")
        data = json.loads(out)
        self.assertEqual((code, data["errors"]), (0, []), err)
        self.assertEqual(sorted(data["paths"]), [edited, new, "crates/proto/CONTRACT.md"])
        self.assertEqual((data["modules"], data["base_only_modules"]), (["crates/proto"], ["crates/helm"]))
        self.assertEqual(sorted(data["claimed"]), [edited, new])

    def test_a_base_legacy_binding_outranks_a_head_process_listing(self):
        """If only the base mapping binds the terminal-host spec, the merge keeps the binding listing.

        Base: the helm depends on the terminal-host module. Head: the terminal-host module specs are removed and a
        host file changes, so head lists the SPEC.md only as a process instruction (the real AGENTS.md routes
        crates/terminal-host/ to it). The merged entry is the legacy one, marked base, and counted as legacy; the
        head's process reason survives as an alternate, in JSON and in the human listing.
        """
        repo = GitRepo(self)
        files = base_files()
        files["AGENTS.md"] = "# Agents\n\n" + REAL_AGENTS_SECTION
        files["crates/terminal-host/SPEC.md"] = "# Terminal host\n"
        files["crates/helm/CONTRACT.md"] = files["crates/helm/CONTRACT.md"].replace(
            'depends = ["crates/proto"]', 'depends = ["crates/proto", "crates/terminal-host"]')
        repo.write(files)
        base = repo.commit("base")
        repo.remove("crates/terminal-host/CONTRACT.md", "crates/terminal-host/INTERNALS.md")
        repo.write({
            "crates/helm/CONTRACT.md": files["crates/helm/CONTRACT.md"].replace(
                ', "crates/terminal-host"]', "]"),
            "crates/terminal-host/src/lib.rs": "// changed\n",
        })
        head = repo.commit("head")
        code, out, err = repo.cli("--json", "--diff", f"{base}..{head}")
        data = json.loads(out)
        self.assertEqual(code, 0, err)
        legacy = next(e for e in data["entries"] if e["path"] == "crates/terminal-host/SPEC.md")
        self.assertEqual((legacy["tier"], legacy["mapping"]), ("legacy", "base"))
        self.assertEqual(data["legacy_bytes"], legacy["bytes"])
        self.assertEqual([e["path"] for e in data["entries"]].count("crates/terminal-host/SPEC.md"), 1)
        process = "process instructions for crates/terminal-host/"
        self.assertIn(process, legacy["also_reasons"])
        code, out, err = repo.cli("--diff", f"{base}..{head}")
        self.assertEqual(code, 0, err)
        lines = out.split("\n")
        index = next(i for i, line in enumerate(lines) if line.lstrip().startswith("crates/terminal-host/SPEC.md "))
        self.assertIn("(base mapping)", lines[index])
        self.assertIn(f"    also: {process}", lines[index + 1:index + 1 + len(legacy["also_reasons"])])

    def test_content_triggers_ignore_the_unchanged_text_of_a_moved_file(self):
        """The patch that content triggers search inherited `diff.renames`, so with renames off a moved file's every
        line counted as changed and fired triggers on text the change never touched: the same diff routed
        differently on two machines.

        Spec: the patch forces rename detection, so a pure move of a file holding a trigger's content does not fire
        that trigger, even with `diff.renames = false` in the repository's configuration; the move's two paths are
        still both inputs.
        """
        self.repo.write({"crates/helm/src/wire.rs": "#[derive(Debug, Serialize)]\nstruct Frame;\n"})
        base = self.repo.commit("add a serializable type")
        self.repo.git("config", "diff.renames", "false")
        self.repo.git("mv", "crates/helm/src/wire.rs", "crates/helm/src/frame.rs")
        head = self.repo.commit("move it")
        unforced = self.repo.git("diff", "-U0", "--no-color", f"{base}..{head}")
        self.assertIn("+#[derive(Debug, Serialize)]", unforced, "premise: without -M the move is a delete and an add")
        code, data, err = self.diff(f"{base}..{head}")
        self.assertEqual(code, 0, err)
        self.assertEqual(data["paths"], ["crates/helm/src/wire.rs", "crates/helm/src/frame.rs"])
        self.assertFalse([e for e in data["entries"] if e["reason"].startswith("trigger wire-format")], data["entries"])

    def test_revision_files_are_read_through_one_batch_process(self):
        """A diff reads hundreds of files from two revisions; one `git show` per file was most of a `--diff` run.

        Spec: a revision tree reads every file, an unusual name included, through one `git cat-file --batch`
        process per tree, by object ID; a path absent from the revision reads as None; after `close` the process is
        gone, and a later read starts a new one rather than failing.
        """
        odd = "crates/helm/src/tab\tand space.rs"
        self.repo.write({odd: "// odd\n"})
        revision = self.repo.commit("odd name")
        tree, reader = sf.revision_tree(self.repo.root, revision)
        self.addCleanup(reader.close)
        self.assertEqual(tree.read("crates/helm/src/lib.rs"), "// helm\n")
        process = reader.process
        self.assertIsNotNone(process, "premise: the first read started the batch process")
        self.assertEqual(tree.read(odd), "// odd\n")
        self.assertEqual(tree.read("crates/proto/src/lib.rs"), "pub struct Frame;\n")
        self.assertIs(reader.process, process, "every read goes through the same process")
        self.assertIsNone(tree.read("no/such/file.rs"))
        reader.close()
        self.assertIsNone(reader.process)
        self.assertIsNotNone(process.poll(), "close waits for the process to exit")
        self.assertEqual(tree.read("crates/helm/INTERNALS.md"), base_files()["crates/helm/INTERNALS.md"])

    def test_bad_revision_is_a_usage_error(self):
        """A revision git cannot read is the caller's mistake (exit 2), reported with git's own message."""
        code, out, err = self.repo.cli("--diff", "no-such-rev")
        self.assertEqual(code, 2)
        self.assertIn("cannot read revision 'no-such-rev'", err)


# ---------------------------------------------------------------------------------------------------------------------
# Command line
# ---------------------------------------------------------------------------------------------------------------------


class CliTest(unittest.TestCase):
    """The executable itself: help, usage errors, exit codes, and the pre-cutover repository shape."""

    def test_help_runs_as_a_script(self):
        """The file runs as a standalone script under this interpreter; `--help` documents the modes and path rule.

        It runs under `sys.executable`, not through the shebang, so the result does not depend on which python3 is
        first on PATH; the Python 3.11 floor is covered by running this whole suite under 3.11.
        """
        result = subprocess.run([sys.executable, "-B", str(SCRIPT), "--help"], capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("--diff", result.stdout)
        self.assertIn("relative to the current directory", " ".join(result.stdout.split()))
        self.assertIn("a leading / means from the repository root only", " ".join(result.stdout.split()))

    def test_git_children_ignore_inherited_repository_variables(self):
        """Run from a git hook or another tool that exports GIT_DIR and friends, the tool's git children would read
        that repository instead of the one `--root` names, since those variables override `-C`.

        Spec: `git_env` copies an environment without the variables `git rev-parse --local-env-vars` names and keeps
        everything else; with it, a child git pointed at one repository by `-C` reports that repository even when the
        environment it was built from names another. Only the copy handed to the child changes.
        """
        repo, decoy = GitRepo(self), GitRepo(self)
        inherited = {**GIT_ENV, "GIT_DIR": str(decoy.root / ".git"), "GIT_WORK_TREE": str(decoy.root),
                     "GIT_INDEX_FILE": str(decoy.root / ".git/index"), "GIT_AUTHOR_NAME": "kept"}
        cleaned = sf.git_env(inherited)
        self.assertEqual(set(inherited) - set(cleaned), {"GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"})
        self.assertEqual(cleaned["GIT_AUTHOR_NAME"], "kept")
        self.assertEqual(cleaned.get("PATH"), inherited.get("PATH"))

        def git_dir(env):
            command = ["git", "-C", str(repo.root), "rev-parse", "--absolute-git-dir"]
            return pathlib.Path(subprocess.run(command, capture_output=True, text=True, env=env).stdout.strip())

        self.assertEqual(git_dir(inherited).resolve(), (decoy.root / ".git").resolve(),
                         "premise: the inherited GIT_DIR overrides -C")
        self.assertEqual(git_dir(cleaned).resolve(), (repo.root / ".git").resolve())

    def test_usage_errors_exit_2(self):
        """No mode, two modes, a nonsense count and the unsupported three-dot range are usage errors (exit 2)."""
        repo = GitRepo(self)
        repo.write(base_files())
        self.assertEqual(repo.cli()[0], 2)
        self.assertEqual(repo.cli("--map", "crates/x.rs")[0], 2)
        self.assertEqual(repo.cli("new-id", "--count", "0")[0], 2)
        self.assertEqual(repo.cli("--diff", "a...b")[0], 2)

    def test_check_exit_codes_and_flags(self):
        """check exits 1 on errors only; warnings are counted, and printed with --warnings."""
        repo = GitRepo(self)
        files = base_files()
        files["crates/proto/src/lib.rs"] = "// R-1SE55\n"
        repo.write(files)
        code, out, err = repo.cli("check")
        self.assertEqual((code, err), (0, ""))
        self.assertIn("0 errors, 1 warnings", out)
        code, out, err = repo.cli("check", "--warnings")
        self.assertIn("warning: crates/proto/src/lib.rs", err)
        repo.write({"crates/helm/src/lib.rs": "// R-QQQQ1\n"})
        self.assertEqual(repo.cli("check")[0], 1)

    def test_check_warnings_can_be_narrowed_to_paths(self):
        """The real tree has hundreds of warnings; a reviewer of one change needs the ones about its files.

        Spec: `check --warnings PATH...` prints only the warnings naming one of the paths or a file under it (paths
        relative to the current directory inside the checkout), then how many others there are; a namesake
        (`crates/proto` against `crates/proto-old`) does not match; without paths every warning is printed.
        """
        repo = GitRepo(self)
        files = base_files()
        files["crates/proto/src/lib.rs"] = "// R-1SE55\n"
        files["crates/gui/src/main.rs"] = "// R-1SE55\n"
        repo.write(files)
        code, out, err = repo.cli("check", "--warnings")
        self.assertIn("0 errors, 2 warnings", out, "premise: one warning about each file")
        self.assertEqual(err.count("warning:"), 2, err)
        code, out, err = repo.cli("check", "--warnings", "proto", cwd=repo.root / "crates")
        self.assertEqual(code, 0, err)
        self.assertIn("warning: crates/proto/src/lib.rs", err)
        self.assertNotIn("crates/gui", err)
        self.assertIn("spec-for: 1 other warnings name none of crates/proto", err)
        self.assertIn("0 errors, 2 warnings", out)
        self.assertTrue(sf.names_path("crates/helm/src/x.rs:3: cites", "crates/helm"))
        self.assertTrue(sf.names_path("see crates/helm/src/x.rs.", "crates/helm/src/x.rs"))
        self.assertFalse(sf.names_path("crates/proto-old/lib.rs: cites", "crates/proto"))
        self.assertFalse(sf.names_path("other/crates/proto/lib.rs: cites", "crates/proto"))
        self.assertFalse(sf.names_path("crates/helm/src/x.rs.bak: cites", "crates/helm/src/x.rs"))

    def test_check_warnings_for_the_repository_root_show_every_warning(self):
        """`.` is the whole repository, yet as a path token no warning contains it, so `check --warnings .` printed
        nothing and claimed every warning named none of `.`.

        Spec: a path that normalizes to the repository root (`.` from the root, `..` from a subdirectory, the
        absolute root) filters nothing: every warning is printed and there is no count of others, in any position
        among other paths.
        """
        repo = GitRepo(self)
        files = base_files()
        files["crates/proto/src/lib.rs"] = "// R-1SE55\n"
        files["INTERNALS.md"] = spec("Principles", {"R-3PR1N": "No logging to stdout; it was changed in v1.2."})
        repo.write(files)
        code, out, err = repo.cli("check", "--warnings")
        self.assertEqual(err.count("warning:"), 2, f"premise: two warnings, one at the root: {err}")
        for args, cwd in (((".",), repo.root), (("..",), repo.root / "crates"), ((str(repo.root),), pathlib.Path("/")),
                          (("crates/proto", "."), repo.root)):
            code, out, err = repo.cli("check", "--warnings", *args, cwd=cwd)
            self.assertEqual(code, 0, err)
            self.assertEqual(err.count("warning:"), 2, (args, err))
            self.assertNotIn("other warnings", err, args)
        self.assertTrue(sf.names_path("INTERNALS.md: R-3PR1N has history words", "."))

    def test_check_warnings_paths_filter_the_json_too(self):
        """`--json` used to ignore `--warnings PATH` without a word, neither filtering nor validating the path, so a
        flow asking for one module's warnings got all of them.

        Spec: with paths, JSON `warnings` holds only the warnings naming them and `other_warnings` counts the rest;
        without paths JSON is unchanged (every warning, no `other_warnings`); a path outside the repository is a usage
        error (exit 2) in JSON mode as well.
        """
        repo = GitRepo(self)
        files = base_files()
        files["crates/proto/src/lib.rs"] = "// R-1SE55\n"
        files["crates/gui/src/main.rs"] = "// R-1SE55\n"
        repo.write(files)
        code, out, err = repo.cli("check", "--json", "--warnings")
        data = json.loads(out)
        self.assertEqual((code, len(data["warnings"])), (0, 2), err)
        self.assertNotIn("other_warnings", data)
        code, out, err = repo.cli("check", "--json", "--warnings", "crates/proto")
        data = json.loads(out)
        self.assertEqual(code, 0, err)
        self.assertEqual(len(data["warnings"]), 1)
        self.assertTrue(data["warnings"][0].startswith("crates/proto/src/lib.rs"), data["warnings"])
        self.assertEqual(data["other_warnings"], 1)
        self.assertEqual(repo.cli("check", "--json", "--warnings", "../outside")[0], 2)

    def test_relative_paths_follow_the_current_directory_inside_the_checkout(self):
        """From a subdirectory, `src/lib.rs` means that directory's file, as with git, not a root-level path.

        Spec: relative to the cwd when it is inside the checkout, else to the root; a path whose directory does not
        exist either gets a warning, since it would otherwise route silently to an ancestor.
        """
        repo = GitRepo(self)
        repo.write(base_files())
        helm = repo.root / "crates/helm"
        code, out, err = repo.cli("--json", "src/lib.rs", "../proto/src/lib.rs", cwd=helm)
        data = json.loads(out)
        self.assertEqual((code, data["paths"]), (0, ["crates/helm/src/lib.rs", "crates/proto/src/lib.rs"]), err)
        self.assertEqual(data["warnings"], [])
        code, out, err = repo.cli("--json", "src/lib.rs")
        data = json.loads(out)
        self.assertEqual(data["modules"], ["."])
        self.assertTrue(any("src/lib.rs does not exist and neither does its directory" in w for w in data["warnings"]))
        self.assertEqual(repo.cli("../../../outside.rs", cwd=helm)[0], 2)

    def test_absolute_paths_through_a_symlink_resolve(self):
        """A checkout reached through a symlinked directory is still the checkout; the path must not be refused.

        Spec: the directory part of an absolute path is resolved before comparing with the resolved root; the file
        name is kept, so a planned file that does not exist yet still resolves.
        """
        repo = GitRepo(self)
        repo.write(base_files())
        links = tempfile.TemporaryDirectory()
        self.addCleanup(links.cleanup)
        link = pathlib.Path(links.name) / "checkout"
        link.symlink_to(repo.root, target_is_directory=True)
        self.assertTrue((link / "crates/helm/src/lib.rs").exists(), "premise: the symlink reaches the checkout")
        code, out, err = repo.cli("--json", str(link / "crates/helm/src/lib.rs"), str(link / "crates/helm/new.rs"))
        data = json.loads(out)
        self.assertEqual((code, data["paths"]), (0, ["crates/helm/src/lib.rs", "crates/helm/new.rs"]), err)
        self.assertEqual(data["modules"], ["crates/helm"])

    def test_missing_target_warnings_reach_stderr_and_json_without_failing(self):
        """Warnings for unwritten declared targets go to stderr and JSON `warnings`; the exit status stays 0."""
        repo = GitRepo(self)
        files = base_files()
        files["crates/helm/CONTRACT.md"] = files["crates/helm/CONTRACT.md"].replace(
            'implements = ["sessions"]', 'implements = ["sessions", "restart"]')
        repo.write(files)
        code, out, err = repo.cli("crates/helm/src/lib.rs")
        self.assertEqual(code, 0)
        self.assertIn("spec-for: warning: crates/helm (crates/helm/CONTRACT.md) implements part 'restart'", err)
        self.assertNotIn("error:", err)
        code, out, err = repo.cli("--json", "crates/helm/src/lib.rs")
        self.assertEqual(code, 0)
        self.assertEqual(len(json.loads(out)["warnings"]), 1)

    def test_pre_cutover_repository(self):
        """The real repository today: no module specs. Resolution and check each give one clear error, no crash."""
        repo = GitRepo(self)
        repo.write({"AGENTS.md": SYNTHETIC_AGENTS, "SPEC.md": "x", "SPEC_impl.md": "y", "scripts/x.py": ""})
        code, out, err = repo.cli("scripts/x.py")
        self.assertEqual(code, 1)
        self.assertEqual(err.count("error:"), 1)
        self.assertIn("no root module", err)
        code, out, err = repo.cli("check")
        self.assertEqual((code, err.count("error:")), (1, 1))


# ---------------------------------------------------------------------------------------------------------------------
# Diff delta routing (--since)
# ---------------------------------------------------------------------------------------------------------------------


class DiffSinceTest(unittest.TestCase):
    """`--diff <base>[..<head>] --since <prev>` computes the minimal delta reading list for follow-up fixes."""

    def setUp(self):
        self.repo = GitRepo(self)
        self.repo.write(base_files())
        self.base = self.repo.commit("base")

    def diff_since(self, spec_arg: str, since: str, *extra: str) -> tuple[int, dict, str]:
        code, out, err = self.repo.cli("--json", "--diff", spec_arg, "--since", since, *extra)
        return code, json.loads(out), err

    def test_front_matter_only_manifest_edit_routes_only_manifest_and_newly_added_part(self):
        """Adding an `implements` entry in a follow-up must check only the manifest and the newly added product part.

        Why: a one-line manifest addition after a completed review otherwise re-reads every unchanged dependency,
        implemented part, and shared contract of the module across all shards. Spec: when the spec body after `+++` is
        identical between `<prev>` and `<head>`, `--since` lists the root files, the edited manifest itself, and the
        newly routed part marked `(newly routed since <prev>)`, omitting the module's unchanged deps and other parts.
        """
        self.repo.write({"crates/helm/src/lib.rs": "// edited in pass 1\n"})
        prev = self.repo.commit("pass 1")
        self.repo.write({
            "crates/helm/CONTRACT.md": base_files()["crates/helm/CONTRACT.md"].replace(
                'implements = ["sessions"]', 'implements = ["sessions", "alerts"]'
            ),
        })
        head = self.repo.commit("add implements alerts")
        code, data, err = self.diff_since(f"{self.base}..{head}", prev)
        self.assertEqual(code, 0, err)
        self.assertEqual(data["since"], prev)
        self.assertEqual(data["newly_routed"], ["CONTRACT/alerts.md"])
        by_path = {e["path"]: e for e in data["entries"]}
        self.assertIn("CONTRACT/alerts.md", by_path)
        self.assertIn(f"(newly routed since {prev[:12]})", by_path["CONTRACT/alerts.md"]["reason"])
        self.assertIn("crates/helm/CONTRACT.md", by_path)
        self.assertTrue(by_path["crates/helm/CONTRACT.md"]["reason"].startswith("manifest edited since "))
        # Unchanged deps, previously reviewed parts, shared contracts, and INTERNALS stay out of the delta.
        self.assertNotIn("crates/proto/CONTRACT.md", by_path)
        self.assertNotIn("CONTRACT/sessions.md", by_path)
        self.assertNotIn("SHARED/bundle.md", by_path)
        self.assertNotIn("crates/helm/INTERNALS.md", by_path)
        # Human output reports the delta note and newly routed suffix.
        code_h, out_h, err_h = self.repo.cli("--diff", f"{self.base}..{head}", "--since", prev)
        self.assertEqual(code_h, 0, err_h)
        self.assertIn("newly routed path beyond", out_h)
        self.assertIn("CONTRACT/alerts.md", out_h)

    def test_front_matter_only_edit_on_untouched_contract_does_not_pull_spurious_dependents(self):
        """A front-matter-only edit to a CONTRACT not touched in `<base>..<prev>` must not pull all its dependents.

        Why: normal `--diff` sees the CONTRACT path in the diff and adds `depends on changed <mod>` blast radius for
        every dependent even when zero rule text changed. Spec: `--since` excludes new `depends on changed <mod>`
        entries when `<mod>`'s CONTRACT rule bodies are unchanged between `<prev>` and `<head>`.
        """
        self.repo.write({"crates/proto/src/lib.rs": "pub struct Frame(u8);\n"})
        prev = self.repo.commit("pass 1 proto code")
        self.repo.write({
            "crates/proto/CONTRACT.md": base_files()["crates/proto/CONTRACT.md"].replace(
                'summary = "Wire."', 'summary = "Wire."\nimplements = ["alerts"]'
            ),
        })
        head = self.repo.commit("proto manifest only")
        code, data, err = self.diff_since(f"{self.base}..{head}", prev)
        self.assertEqual(code, 0, err)
        self.assertEqual(data["newly_routed"], ["CONTRACT/alerts.md"])
        paths = {e["path"] for e in data["entries"]}
        self.assertIn("crates/proto/CONTRACT.md", paths)
        self.assertIn("CONTRACT/alerts.md", paths)
        self.assertNotIn("crates/helm/CONTRACT.md", paths)

    def test_front_matter_only_edit_dropping_an_obligation_still_routes_removed_part(self):
        """Dropping an `implements` entry in a follow-up must still surface the dropped part via base mapping.

        Why: removing a manifest obligation cannot quietly vanish from review. Spec: when `<prev>..<head>` removes an
        `implements` entry that `<base>` held, the part shifts from head to base mapping and appears in `newly_routed`
        and the delta entries marked `mapping == "base"`.
        """
        self.repo.write({"crates/helm/src/ntfy.rs": "// pass 1\n"})
        prev = self.repo.commit("pass 1 ntfy")
        self.repo.write({
            "crates/ntfy/CONTRACT.md": base_files()["crates/ntfy/CONTRACT.md"].replace(
                'implements = ["alerts"]\n', ""
            ),
        })
        head = self.repo.commit("drop alerts")
        code, data, err = self.diff_since(f"{self.base}..{head}", prev)
        self.assertEqual(code, 0, err)
        self.assertIn("CONTRACT/alerts.md", data["newly_routed"])
        by_path = {e["path"]: e for e in data["entries"]}
        self.assertEqual(by_path["CONTRACT/alerts.md"]["mapping"], "base")
        self.assertIn(f"(newly routed since {prev[:12]})", by_path["CONTRACT/alerts.md"]["reason"])

    def test_history_only_edit_routes_root_owning_module_and_history_only(self):
        """A `HISTORY.md`-only follow-up must check the owning module's live rules without pulling unrelated areas.

        Why: adding a maintainer confirmation or `retired:` ID in `HISTORY.md` used to trigger a full all-shard rerun
        even though `HISTORY.md` changes no live rule or routing. Spec: a `spec-lore/<mod>/HISTORY.md` edit routes
        root files, `<mod>`'s CONTRACT and INTERNALS, and the history file itself, with `newly_routed == []`.
        """
        self.repo.write({"crates/helm/src/lib.rs": "// pass 1\n", "crates/gui/src/main.rs": "// pass 1\n"})
        prev = self.repo.commit("pass 1 helm and gui")
        self.repo.write({"spec-lore/crates/helm/HISTORY.md": "# Helm history\n\nConfirmed decision.\n"})
        head = self.repo.commit("history confirmation")
        code, data, err = self.diff_since(f"{self.base}..{head}", prev)
        self.assertEqual(code, 0, err)
        self.assertEqual(data["newly_routed"], [])
        paths = {e["path"] for e in data["entries"]}
        self.assertEqual(
            paths,
            {
                "INTERNALS.md",
                "CONTRACT/global.md",
                "crates/helm/CONTRACT.md",
                "crates/helm/INTERNALS.md",
                "spec-lore/crates/helm/HISTORY.md",
            },
        )

    def test_spec_body_edit_routes_its_dependents_and_drops_unrelated_areas(self):
        """A spec-body follow-up routes its own blast radius and excludes unrelated areas from `<base>..<prev>`.

        Why: editing a module's CONTRACT body in a follow-up must still check that module's dependents without
        re-reading unrelated areas touched earlier in the PR. Spec: when `<base>..<prev>` touched `crates/gui` and
        `CONTRACT/sessions.md` and `<prev>..<head>` edits `crates/proto/CONTRACT.md`'s rule body, the delta includes
        `crates/proto/CONTRACT.md` and its dependent `crates/helm/CONTRACT.md`, while excluding `crates/gui/INTERNALS.md`
        and `CONTRACT/alerts.md`.
        """
        self.repo.write({
            "crates/gui/src/main.rs": "// pass 1\n",
            "CONTRACT/sessions.md": base_files()["CONTRACT/sessions.md"].replace(
                "Restart keeps the conversation.", "Restart keeps the conversation and scrollback."
            ),
        })
        prev = self.repo.commit("pass 1 gui and sessions")
        self.repo.write({
            "crates/proto/CONTRACT.md": base_files()["crates/proto/CONTRACT.md"].replace(
                "Frames are length prefixed.", "Frames are length prefixed, big endian."
            ),
        })
        head = self.repo.commit("edit proto contract body")
        code, data, err = self.diff_since(f"{self.base}..{head}", prev)
        self.assertEqual(code, 0, err)
        paths = {e["path"] for e in data["entries"]}
        self.assertIn("crates/proto/CONTRACT.md", paths)
        self.assertIn("crates/helm/CONTRACT.md", paths)
        self.assertNotIn("crates/gui/INTERNALS.md", paths)
        self.assertNotIn("CONTRACT/alerts.md", paths)

    def test_spec_body_edit_whose_dependents_were_already_routed_reports_no_newly_routed_paths(self):
        """Editing a CONTRACT body when its owner and dependents were already in `<base>..<prev>` leaves `newly_routed` empty.

        Why: this is the Tier 1a vs Tier 1b discriminator on intermediate PRs (matching `clear-and-restart` PR 02 r2,
        where pass 1 edited `INTERNALS.md` + a product part and pass 2 edited the same module's `CONTRACT.md`). Spec:
        when `<base>..<prev>` already routed the owner's CONTRACT, INTERNALS, and dependents, a follow-up body edit to
        that CONTRACT reports `newly_routed == []` while still listing the CONTRACT and its dependents in the delta;
        conversely, editing a CONTRACT whose module was only a dependency in `<base>..<prev>` flags its newly routed
        `INTERNALS.md` in `newly_routed`.
        """
        # Case 1: proto was already an owner (via INTERNALS.md) and helm was already routed (via CONTRACT/sessions.md).
        self.repo.write({
            "crates/proto/INTERNALS.md": base_files()["crates/proto/INTERNALS.md"].replace(
                "Encoding is hand written.", "Encoding is hand written and zero-copy."
            ),
            "CONTRACT/sessions.md": base_files()["CONTRACT/sessions.md"].replace(
                "Restart keeps the conversation.", "Restart keeps the conversation and scrollback."
            ),
        })
        prev = self.repo.commit("pass 1 proto internals and sessions")
        self.repo.write({
            "crates/proto/CONTRACT.md": base_files()["crates/proto/CONTRACT.md"].replace(
                "Frames are length prefixed.", "Frames are length prefixed, big endian."
            ),
        })
        head = self.repo.commit("proto contract body tweak")
        code, data, err = self.diff_since(f"{self.base}..{head}", prev)
        self.assertEqual(code, 0, err)
        self.assertEqual(data["newly_routed"], [])
        paths = {e["path"] for e in data["entries"]}
        self.assertIn("crates/proto/CONTRACT.md", paths)
        self.assertIn("crates/helm/CONTRACT.md", paths)

        # Case 2: proto was only a dependency in pass 1 (helm code only, so proto/CONTRACT was INDEX), so editing
        # proto's CONTRACT escalates proto/CONTRACT to SUMMARY and newly routes proto's INTERNALS.md.
        self.repo.git("checkout", "--detach", self.base)
        self.repo.write({"crates/helm/src/lib.rs": "// pass 1 helm\n"})
        prev2 = self.repo.commit("pass 1 helm only")
        self.repo.write({
            "crates/proto/CONTRACT.md": base_files()["crates/proto/CONTRACT.md"].replace(
                "Frames are length prefixed.", "Frames are length prefixed, big endian."
            ),
        })
        head2 = self.repo.commit("pass 2 proto contract")
        code2, data2, err2 = self.diff_since(f"{self.base}..{head2}", prev2)
        self.assertEqual(code2, 0, err2)
        self.assertEqual(data2["newly_routed"], ["crates/proto/CONTRACT.md", "crates/proto/INTERNALS.md"])

    def test_jj_rewritten_sibling_commits_compute_interdiff_accurately(self):
        """Amending a PR in `jj` produces sibling commits on the same base; `--since` diffs siblings directly.

        Why: `jjstack` amends commits in place rather than stacking fixup commits, so `<prev>` is rarely an ancestor
        of `<head>`. Spec: `--diff <base>..<head> --since <prev>` resolves the exact interdiff between two sibling
        commits sharing `<base>`.
        """
        self.repo.write({"crates/helm/src/lib.rs": "// v1\n"})
        prev = self.repo.commit("pr v1")
        # Reset back to base to simulate a jj rewrite creating a sibling commit with the same code plus manifest fix.
        self.repo.git("checkout", "--detach", self.base)
        self.repo.write({
            "crates/helm/src/lib.rs": "// v1\n",
            "crates/helm/CONTRACT.md": base_files()["crates/helm/CONTRACT.md"].replace(
                'implements = ["sessions"]', 'implements = ["sessions", "alerts"]'
            ),
        })
        head = self.repo.commit("pr v2 rewritten")
        code, data, err = self.diff_since(f"{self.base}..{head}", prev)
        self.assertEqual(code, 0, err)
        self.assertEqual(data["paths"], ["crates/helm/CONTRACT.md"])
        self.assertEqual(data["newly_routed"], ["CONTRACT/alerts.md"])
        paths = {e["path"] for e in data["entries"]}
        self.assertNotIn("crates/proto/CONTRACT.md", paths)

    def test_working_tree_delta_and_newly_fired_content_trigger(self):
        """`--diff <base> --since <prev>` diffs against the working tree and flags newly fired content triggers.

        Why: executors run `spec-for` before committing and a follow-up code edit can trip a content trigger that did
        not fire at `<prev>`. Spec: omitting `<head>` reads the working tree and marks trigger targets in `newly_routed`.
        """
        self.repo.write({"crates/gui/src/main.rs": "// pass 1\n"})
        prev = self.repo.commit("pass 1 gui")
        self.repo.write({"crates/gui/src/main.rs": "#[derive(Clone, Serialize)]\nstruct Msg;\n"})
        code, data, err = self.diff_since(self.base, prev)
        self.assertEqual(code, 0, err)
        self.assertIn("crates/proto/CONTRACT.md", data["newly_routed"])
        self.assertIn("CONTRACT/sessions.md", data["newly_routed"])

    def test_process_only_follow_up_does_not_mark_spec_routing_expanded(self):
        """A newly listed PROCESS instruction must not populate `newly_routed` and falsely block Tier 1a deferral.

        Why: `AGENTS.md` process instructions (such as `.agents/validation.md` or `plans/AGENTS.md`) are not spec
        must-read rules; adding a test or process file in a follow-up still shows the process entry in the listing
        without flagging spec routing as expanded.
        """
        self.repo.write({"crates/helm/src/lib.rs": "// pass 1\n"})
        prev = self.repo.commit("pass 1 helm")
        self.repo.write({"plans/queue/note.md": "note\n"})
        head = self.repo.commit("touch plans")
        code, data, err = self.diff_since(f"{self.base}..{head}", prev)
        self.assertEqual(code, 0, err)
        self.assertEqual(data["newly_routed"], [])
        paths = {e["path"] for e in data["entries"]}
        self.assertIn("plans/AGENTS.md", paths)

    def test_bookkeeping_only_follow_up_does_not_mark_spec_routing_expanded(self):
        """Adding a `[[bookkeeping]]` file after `<prev>` must not populate `newly_routed` for its owner's specs.

        Why: leaving a docs-refresh pointer note (`website/docs-notes.d/`) or changelog fragment after a spec-compliance
        review pulls in its bookkeeping-only owner's `CONTRACT.md`/`INTERNALS.md` at `SUMMARY` tier; treating that as
        `newly_routed` would falsely block Tier 0 local close and Tier 1a deferral. Editing a real file in that same
        module must still surface its specs in `newly_routed`.
        """
        repo = GitRepo(self)
        files = bookkeeping_files()
        files["website/CONTRACT.md"] = files["website/CONTRACT.md"].replace(
            'reason = "an example"\n',
            'reason = "an example"\n\n[[bookkeeping]]\npath = "website/docs-notes.d/"\n'
            'reason = "docs-refresh pointer notes"\n',
        )
        files["website/docs-notes.d/README.md"] = "# Notes\n"
        self.assertEqual(check_errors(files), "", "premise: bookkeeping fixture with docs-notes.d is check-clean")
        repo.write(files)
        base = repo.commit("base with bookkeeping")
        # Pass 1 touches crates/helm (which depends on crates/proto at INDEX, and does not touch website).
        repo.write({"crates/helm/src/lib.rs": "// pass 1\n"})
        prev = repo.commit("pass 1 helm")
        # Follow-up adds a bookkeeping note in unseen `website` AND a bookkeeping file in `crates/proto` (already INDEX).
        repo.write({
            "website/docs-notes.d/gotcha.md": "See R-1SE55.\n",
            "crates/proto/src/gen.txt": "updated generated\n",
        })
        head_bk = repo.commit("add bookkeeping follow-ups")
        code, out, err = repo.cli("--json", "--diff", f"{base}..{head_bk}", "--since", prev)
        self.assertEqual(code, 0, err)
        data = json.loads(out)
        self.assertEqual(data["newly_routed"], [])
        entries_by_path = {e["path"]: e for e in data["entries"]}
        self.assertIn("website/CONTRACT.md", entries_by_path)
        self.assertIn("website/INTERNALS.md", entries_by_path)
        self.assertNotIn("newly routed since", entries_by_path["website/CONTRACT.md"]["reason"])
        # Editing a non-bookkeeping file in `website` DOES promote `website` to a full owner and flags `newly_routed`.
        repo.write({"website/src/app.ts": "// real website code\n"})
        head_real = repo.commit("edit real website code")
        code, out, err = repo.cli("--json", "--diff", f"{base}..{head_real}", "--since", prev)
        self.assertEqual(code, 0, err)
        data_real = json.loads(out)
        self.assertIn("website/CONTRACT.md", data_real["newly_routed"])
        self.assertIn("website/INTERNALS.md", data_real["newly_routed"])

    NOTED_RULES = {"R-1SE55": "Restart keeps the conversation.", "R-2SE55": "Sessions expire."}

    def noted_website(self, contract_rules: dict[str, str] | None, part: str) -> tuple[str, str]:
        """Commit a `website` that implements sessions and marks `website/notes/` as bookkeeping, then an edit of the
        part's second rule, which `website` neither cites nor enforces. Returns the two commits, `<base>` and `<prev>`.

        `part` is the sessions part (built from NOTED_RULES) and `contract_rules` the rules of the website's CONTRACT.
        Checks the premise of the tests below: the review at `<prev>` listed that CONTRACT by its rule titles only,
        and because of the part.
        """
        files = base_files()
        files["CONTRACT/sessions.md"] = part
        files["website/CONTRACT.md"] = spec(
            "Website", contract_rules,
            'summary = "Docs site."\nimplements = ["sessions"]\n\n[[bookkeeping]]\npath = "website/notes/"\n'
            'reason = "notes"\n\n[[docs]]\npage = "website/docs/sessions.mdx"\nparts = ["sessions"]',
        )
        files["website/notes/README.md"] = "# Notes\n"
        files["website/check.py"] = "def test_restart(): pass\n"
        self.assertEqual(check_errors(files), "", "premise: the fixture is check-clean")
        self.repo.write(files)
        base = self.repo.commit("a website that keeps notes")
        self.repo.write({"CONTRACT/sessions.md": part.replace("Expiry detail.", "Revised.")})
        prev = self.repo.commit("edit the other rule")
        code, out, err = self.repo.cli("--json", "--diff", f"{base}..{prev}")
        self.assertEqual(code, 0, err)
        reviewed = {e["path"]: e for e in json.loads(out)["entries"]}["website/CONTRACT.md"]
        self.assertEqual((reviewed["tier"], reviewed["reason"]), ("index", "implements changed part sessions"))
        return base, prev

    def test_bookkeeping_follow_up_does_not_hide_a_module_that_needs_heavier_reading(self):
        """A bookkeeping file in the same follow-up does not hide that a changed rule makes a module required reading.

        Why: `newly_routed` decides whether the follow-up review may be put off until the final one. A changed rule
        makes the module's CONTRACT heavier under the reason it already had, so the only new reason was the note's
        "owner", and the module passed for a bookkeeping addition. Spec: `website` cites the first rule of a part it
        implements. A follow-up that adds a note there leaves `newly_routed` empty, although the note makes the
        CONTRACT heavier too. One that also edits the first rule reports the CONTRACT, and not the INTERNALS, which
        only the note brought in.
        """
        part = spec("Sessions", self.NOTED_RULES, details={"R-1SE55": "Restart detail.", "R-2SE55": "Expiry detail."})
        base, prev = self.noted_website({"R-9WEB1": "Explains R-1SE55."}, part)
        self.repo.write({"website/notes/one.md": "a note\n"})
        note = self.repo.commit("add a note")
        code, data, err = self.diff_since(f"{base}..{note}", prev)
        self.assertEqual(code, 0, err)
        self.assertEqual(data["newly_routed"], [])
        self.assertEqual({e["path"]: e for e in data["entries"]}["website/CONTRACT.md"]["tier"], "summary")

        part = part.replace("Expiry detail.", "Revised.").replace("Restart detail.", "Revised too.")
        self.repo.write({"CONTRACT/sessions.md": part})
        head = self.repo.commit("edit the rule it cites")
        code, data, err = self.diff_since(f"{base}..{head}", prev)
        self.assertEqual(code, 0, err)
        self.assertEqual(data["newly_routed"], ["website/CONTRACT.md"])
        contract = {e["path"]: e for e in data["entries"]}["website/CONTRACT.md"]
        self.assertIn("(newly routed since ", " ".join([contract["reason"], *contract["also_reasons"]]))

    def test_bookkeeping_follow_up_does_not_hide_heavier_reading_only_the_older_mapping_asks_for(self):
        """The same holds when the follow-up removes what made the module's CONTRACT required reading.

        Why: a listing under the older manifests and rules exists so that an edit cannot take the affected module out
        of its own review, and a note beside that edit must not do it either. Spec: the first rule is enforced by a
        test in `website`, whose CONTRACT does not cite it. A follow-up takes the test out of the rule and adds a
        note. Only the older rule text makes the CONTRACT required reading, and it is reported as newly routed.
        """
        enforced = "enforced_by: test:website/check.py::test_restart"
        part = spec("Sessions", self.NOTED_RULES, details={"R-2SE55": "Expiry detail."}).replace(
            "enforced_by: review", enforced, 1
        )
        base, prev = self.noted_website(None, part)
        self.repo.write({
            "CONTRACT/sessions.md": part.replace("Expiry detail.", "Revised.").replace(enforced, "enforced_by: review"),
            "website/notes/one.md": "a note\n",
        })
        head = self.repo.commit("drop the enforcing test, add a note")
        code, data, err = self.diff_since(f"{base}..{head}", prev)
        self.assertEqual(code, 0, err)
        self.assertEqual(data["newly_routed"], ["website/CONTRACT.md"])

    def test_empty_interdiff_and_shard_composition_and_usage_errors(self):
        """No-op interdiffs, `--shard` composition, error handling, and backward compatibility without `--since`.

        Spec: identical `<prev>` and `<head>` lists root files with a "no changes" note; `--shard 1` preserves `since`
        and `newly_routed`; `--since` without `--diff` or with a bad revision exits 2; omitting `--since` leaves JSON
        free of `since` and `newly_routed`.
        """
        self.repo.write({"crates/helm/src/lib.rs": "// v1\n"})
        prev = self.repo.commit("v1")
        # Identical prev and head -> root files only, no changes note.
        code, data, err = self.diff_since(f"{self.base}..{prev}", prev)
        self.assertEqual(code, 0, err)
        self.assertEqual(data["paths"], [])
        self.assertEqual(data["newly_routed"], [])
        self.assertEqual({e["path"] for e in data["entries"]}, {"INTERNALS.md", "CONTRACT/global.md"})
        self.assertTrue(any("no changes since" in n for n in data["notes"]), data["notes"])
        # --shard 1 composes cleanly and preserves since/newly_routed.
        code, sharded, err = self.diff_since(f"{self.base}..{prev}", prev, "--shard", "1")
        self.assertEqual(code, 0, err)
        self.assertEqual((sharded["shard"], sharded["since"], sharded["newly_routed"]), (1, prev, []))
        # Omitting --since keeps JSON backward-compatible (no since / newly_routed keys).
        code, plain_out, err = self.repo.cli("--json", "--diff", f"{self.base}..{prev}")
        self.assertEqual(code, 0, err)
        plain = json.loads(plain_out)
        self.assertNotIn("since", plain)
        self.assertNotIn("newly_routed", plain)
        # Usage errors.
        for bad_args in (
            ("crates/helm/src/lib.rs", "--since", prev),
            ("--part", "sessions", "--since", prev),
            ("--map", "--since", prev),
            ("--diff", f"{self.base}..{prev}", "--since", "nonexistent-rev-deadbeef"),
        ):
            code, _, err = self.repo.cli(*bad_args)
            self.assertEqual(code, 2, (bad_args, err))

    def test_since_keeps_new_dependent_of_prev_changed_contract_and_binds_legacy_and_part_front_matter(self):
        """Regression tests for three `--since` edge cases: (1) a module newly depending on a CONTRACT that changed in
        `base..prev` must not be dropped as spurious; (2) a `HISTORY.md`-only or manifest-only edit on a nested legacy
        spec module must still bind its legacy spec; (3) editing a root product part's front matter (`scope`) must
        route its blast radius rather than being treated as a module manifest edit.

        Spec: `unchanged_contract_modules` compares `base..head`; `fm_listing` and `hist_*_listing` run
        `bind_legacy_specs`; `is_front_matter_only` excludes `kind == "part"`.
        """
        # 1. CONTRACT rule body changed in base..prev; another module adds depends in prev..head.
        proto_v2 = base_files()["crates/proto/CONTRACT.md"].replace(
            "Frames are length prefixed.", "Frames are length prefixed, big endian."
        )
        self.repo.write({"crates/proto/CONTRACT.md": proto_v2})
        prev = self.repo.commit("pass 1: edit proto contract body")
        ntfy_v2 = base_files()["crates/ntfy/CONTRACT.md"].replace(
            'summary = "Alerts."', 'summary = "Alerts."\ndepends = ["crates/proto"]'
        )
        self.repo.write({"crates/ntfy/CONTRACT.md": ntfy_v2})
        head = self.repo.commit("pass 2: ntfy depends on proto")
        code, data, err = self.diff_since(f"{self.base}..{head}", prev)
        self.assertEqual(code, 0, err)
        self.assertIn("crates/ntfy/CONTRACT.md", data["newly_routed"])
        by_path = {e["path"]: e for e in data["entries"]}
        self.assertTrue(
            any("depends on changed crates/proto" in r for r in (by_path["crates/ntfy/CONTRACT.md"]["reason"], *by_path["crates/ntfy/CONTRACT.md"]["also_reasons"])),
            by_path["crates/ntfy/CONTRACT.md"],
        )

        # 2. HISTORY.md-only edit on nested legacy spec module crates/terminal-host binds crates/terminal-host/SPEC.md.
        self.repo.write({
            "crates/terminal-host/CONTRACT.md": spec("TH", {"R-7TH01": "TH rule."}, 'summary = "TH."'),
            "crates/terminal-host/INTERNALS.md": spec("TH internals", {"R-7TH02": "TH internal."}),
            "crates/terminal-host/SPEC.md": "# Legacy terminal host spec\n",
            "crates/terminal-host/src/lib.rs": "// v1\n",
            "spec-lore/crates/terminal-host/HISTORY.md": "# History\n",
        })
        th_base = self.repo.commit("add terminal-host")
        self.repo.write({"crates/terminal-host/src/lib.rs": "// v2\n"})
        th_prev = self.repo.commit("pass 1: edit terminal-host code")
        self.repo.write({"spec-lore/crates/terminal-host/HISTORY.md": "# History\n- noted.\n"})
        th_head = self.repo.commit("pass 2: edit terminal-host history")
        code, data, err = self.diff_since(f"{th_base}..{th_head}", th_prev)
        self.assertEqual(code, 0, err)
        by_path = {e["path"]: e for e in data["entries"]}
        self.assertIn("crates/terminal-host/SPEC.md", by_path)
        self.assertEqual(by_path["crates/terminal-host/SPEC.md"]["tier"], "legacy")

        # 3. Root product-part front matter edit (scope) must still route implementers (blast radius).
        self.repo.write({
            "CONTRACT/sessions.md": spec(
                "Sessions", {"R-1SE55": "Restart keeps the conversation."}, 'kind = "area"\nscope = "session lifecycle"'
            )
        })
        part_prev = self.repo.commit("add sessions part front matter")
        self.repo.write({
            "CONTRACT/sessions.md": spec(
                "Sessions", {"R-1SE55": "Restart keeps the conversation."}, 'kind = "area"\nscope = "all session behavior"'
            )
        })
        part_head = self.repo.commit("edit sessions part scope")
        code, data, err = self.diff_since(f"{part_prev}..{part_head}", part_prev)
        self.assertEqual(code, 0, err)
        self.assertIn("crates/helm/CONTRACT.md", {e["path"] for e in data["entries"]})


class ProgressiveDisclosureTest(unittest.TestCase):
    """Progressive disclosure: root files read as summaries, secondary dependencies/parts as a rule-title index
    (`--index`), and on-demand rule/spec expansion (`expand`)."""

    def test_root_files_count_summary_bytes_not_full_body(self):
        """Reading root INTERNALS and global CONTRACT as summaries saves the root detail prose on every shard.

        Spec: both root files sit in SUMMARY with `every_shard=True`, count only `summary_bytes` in `must_read_bytes`,
        and list their detail prose under `DETAILS`.
        """
        files = base_files()
        files["INTERNALS.md"] = spec("Root", {"R-3PR1N": "Short summary."}, details={"R-3PR1N": "d" * 4000})
        files["CONTRACT/global.md"] = spec(
            "Global", {"R-0G10B": "Short global."}, 'kind = "global"\nscope = "all"', details={"R-0G10B": "g" * 4000},
        )
        mapping = mapping_of(files)
        result = sf.resolve(mapping, ["crates/proto/src/lib.rs"])
        for root_path in ("INTERNALS.md", "CONTRACT/global.md"):
            e = entry(result, root_path)
            self.assertEqual(e.tier, sf.SUMMARY)
            self.assertTrue(e.every_shard)
            self.assertEqual(e.must_read_bytes(), e.summary_bytes)
            self.assertGreater(e.detail_bytes, 3500)

    def test_index_tier_promotes_to_summary_when_also_owned_or_triggered(self):
        """A file pulled in as an INDEX-tier dependency or part must upgrade to SUMMARY when another reason binds it
        directly (ownership, trigger, or base mapping in a diff).

        Spec: tier precedence FULL > SUMMARY > INDEX holds across `Listing.add`, owner promotion, and `merge_base`,
        preserving `detail_bytes` even on small files whose index header is at least as long as the file body.
        """
        files = base_files()
        mapping = mapping_of(files)
        # crates/helm depends on crates/proto (INDEX), while crates/proto owns crates/proto/src/lib.rs (SUMMARY).
        both = sf.resolve(mapping, ["crates/helm/src/lib.rs", "crates/proto/src/lib.rs"])
        proto = entry(both, "crates/proto/CONTRACT.md")
        self.assertEqual(proto.tier, sf.SUMMARY)
        self.assertEqual(proto.reason, "owner")
        self.assertEqual(proto.index_text, "")
        # Trigger opens CONTRACT/sessions.md at SUMMARY even though crates/helm also lists it via implements (INDEX).
        triggered = sf.resolve(mapping, ["crates/helm/src/lib.rs", "crates/proto/src/codec.rs"])
        self.assertEqual(entry(triggered, "CONTRACT/sessions.md").tier, sf.SUMMARY)
        # merge_base promotes INDEX to SUMMARY when base listed the file at SUMMARY, preserving detail_bytes.
        head_res = sf.resolve(mapping, ["crates/helm/src/lib.rs"])
        self.assertEqual(entry(head_res, "crates/proto/CONTRACT.md").tier, sf.INDEX, "premise")
        base_res = sf.resolve(mapping, ["crates/proto/src/lib.rs"])
        merged = sf.merge_base(head_res, base_res)
        promoted = entry(merged, "crates/proto/CONTRACT.md")
        self.assertEqual(promoted.tier, sf.SUMMARY)
        self.assertEqual(promoted.detail_bytes, promoted.bytes - promoted.summary_bytes)

    def test_index_flag_prints_compact_rule_titles_for_listing_and_shard(self):
        """Reviewers scan index-tier files in one call instead of opening dozens of files on disk.

        Spec: `--index` prints every INDEX-tier file's header and `- R-XXXXX: <title>` lines (respecting `--shard N`
        and marking base-only diff entries), and `--index --json` emits structured `entries`.
        """
        repo = GitRepo(self)
        repo.write(base_files())
        code, out, err = repo.cli("--index", "crates/helm/src/lib.rs")
        self.assertEqual(code, 0, err)
        self.assertIn("## crates/proto/CONTRACT.md — Wire.", out)
        self.assertIn("- R-5PR0T: title", out)
        self.assertIn("## CONTRACT/sessions.md", out)
        self.assertIn("- R-1SE55: title", out)
        self.assertNotIn("## crates/helm/CONTRACT.md", out, "owner stays in SUMMARY, not INDEX")
        code, out, err = repo.cli("--index", "--json", "crates/helm/src/lib.rs")
        self.assertEqual(code, 0, err)
        data = json.loads(out)
        self.assertEqual([e["path"] for e in data["entries"]], ["crates/proto/CONTRACT.md", "CONTRACT/sessions.md"])
        self.assertEqual(repo.cli("--map", "--index")[0], 2)

    def test_expand_subcommand_fetches_rules_and_specs_including_historical_revisions(self):
        """After scanning `--index`, a reviewer expands only the rules or spec files its change plausibly touches.

        Spec: `spec-for expand` prints summary + detail for rule IDs, `## Summary` (or full body with `--full`) for
        spec paths, honors `--rev`, emits JSON with `--json`, and exits 1 on unknown or retired targets.
        """
        repo = GitRepo(self)
        files = base_files()
        files["CONTRACT/sessions.md"] = spec(
            "Sessions", {"R-1SE55": "Sessions survive reconnect."}, details={"R-1SE55": "Old detail body."},
        )
        repo.write(files)
        rev1 = repo.commit("v1")
        files["CONTRACT/sessions.md"] = spec(
            "Sessions", {"R-1SE55": "Sessions survive reconnect."}, details={"R-1SE55": "New detail body."},
        )
        repo.write(files)
        repo.commit("v2")

        code, out, err = repo.cli("expand", "R-1SE55", "crates/proto/CONTRACT.md")
        self.assertEqual(code, 0, err)
        self.assertIn("# CONTRACT/sessions.md — R-1SE55", out)
        self.assertIn("Summary: Sessions survive reconnect.", out)
        self.assertIn("New detail body.", out)
        self.assertIn("# crates/proto/CONTRACT.md", out)
        self.assertIn("## Summary", out)
        self.assertNotIn("### R-5PR0T:", out, "default spec expand prints Summary only")

        code, out, err = repo.cli("expand", "--full", "crates/proto/CONTRACT.md")
        self.assertEqual(code, 0, err)
        self.assertIn("### R-5PR0T:", out)

        code, out, err = repo.cli("expand", "--rev", rev1, "R-1SE55")
        self.assertEqual(code, 0, err)
        self.assertIn("Old detail body.", out)

        code, out, err = repo.cli("expand", "--json", "R-1SE55")
        self.assertEqual(code, 0, err)
        self.assertEqual(json.loads(out)["items"][0]["path"], "CONTRACT/sessions.md")

        code, _, err = repo.cli("expand", "R-ZZZZZ")
        self.assertEqual(code, 1)
        self.assertIn("R-ZZZZZ is not a defined rule", err)

    def test_since_detects_index_to_summary_escalation_and_newly_routed_index_entries(self):
        """`--diff --since` must treat INDEX entries as real spec routing and detect INDEX -> SUMMARY escalation.

        Spec: adding a new `implements` entry surfaces the new INDEX-tier part in `newly_routed`, and promoting an
        already-routed INDEX dependency to SUMMARY (via ownership or trigger) surfaces it in `newly_routed` at SUMMARY.
        """
        repo = GitRepo(self)
        repo.write(base_files())
        base = repo.commit("base")
        repo.write({"crates/helm/src/lib.rs": "// pass 1\n"})
        prev = repo.commit("pass 1 helm")
        # Pass 2 touches crates/proto/src/lib.rs, promoting crates/proto/CONTRACT.md from INDEX to SUMMARY.
        repo.write({"crates/proto/src/lib.rs": "pub struct Frame(u8);\n"})
        head = repo.commit("pass 2 proto owned")
        code, out, err = repo.cli("--json", "--diff", f"{base}..{head}", "--since", prev)
        self.assertEqual(code, 0, err)
        data = json.loads(out)
        self.assertIn("crates/proto/CONTRACT.md", data["newly_routed"])
        by_path = {e["path"]: e for e in data["entries"]}
        self.assertEqual(by_path["crates/proto/CONTRACT.md"]["tier"], "summary")


class PinnedRulesAndScopedBlastRadiusTest(unittest.TestCase):
    """Rule-pinned `implements_rules` manifest declarations and rule-ID-scoped `--diff` blast radius."""

    def _two_rule_sessions_files(self) -> dict[str, str]:
        files = base_files()
        files["CONTRACT/sessions.md"] = spec(
            "Sessions",
            {"R-1SE55": "Sessions survive reconnect.", "R-2SE55": "Sessions expire after idle timeout."},
            'kind = "area"\nscope = "session lifecycle"',
            details={"R-1SE55": "Reconnect detail.", "R-2SE55": "Expiry detail."},
        )
        return files

    def _pinning_files(self) -> dict[str, str]:
        """The two-rule sessions part with `crates/pin_a` pinning its first rule and `crates/pin_b` its second."""
        files = self._two_rule_sessions_files()
        for name, rule_id in (("pin_a", "R-1SE55"), ("pin_b", "R-2SE55")):
            files[f"crates/{name}/CONTRACT.md"] = spec(
                name, None, f'summary = "Pins a rule."\nimplements_rules = ["{rule_id}"]'
            )
            files[f"crates/{name}/INTERNALS.md"] = spec(f"{name} internals")
            files[f"crates/{name}/src/lib.rs"] = "// v1\n"
        return files

    def test_enforcing_tests_supplement_manifest_pins_without_following_mentions(self):
        """Only a declared test in the input file adds a pin. A comment can mention unrelated rules,
        and even the same test file may be listed as a lint or a check for another obligation.
        """
        files = self._pinning_files()
        path = "crates/pin_a/src/lib.rs"
        part = "CONTRACT/sessions.md"
        files[path] = "// R-3SE55\n"
        files[part] = spec(
            "Sessions", {"R-1SE55": "First.", "R-2SE55": "Second.", "R-3SE55": "Unrelated."},
            'kind = "area"\nscope = "sessions"',
        )
        # One pin already comes from the manifest. Only the second rule has a test in this file.
        for enforcement in (
            "test:crates/pin_b/src/lib.rs::other",
            f"test:/{path}::one, test:{path}::two",
            f"lint:{path}::two, check:{path}",
        ):
            files[part] = files[part].replace("enforced_by: review", f"enforced_by: {enforcement}", 1)
        mapping = mapping_of(files)
        result = sf.finish(mapping, sf.resolve(mapping, [path]), 50)
        self.assertGreater(len(result.shards), 1)
        listed = entry(result, part)
        self.assertEqual(listed.pinned_rules, ("R-1SE55", "R-2SE55"))
        self.assertEqual(listed.index_text.count("R-2SE55"), 1)
        self.assertNotIn("R-3SE55", listed.index_text)
        self.assertEqual(listed.also.count(f"enforced by tests in {path} (R-2SE55)"), 1)
        self.assertEqual(listed.index_bytes, len(listed.index_text.encode()))
        self.assertEqual(sum(part in shard.paths for shard in result.shards), 1)
        wide = entry(sf.resolve(mapping, [path, "crates/helm/src/lib.rs"]), part)
        self.assertEqual((wide.tier, wide.pinned_rules), (sf.INDEX, ()))
        self.assertIn("R-3SE55", wide.index_text)
        self.assertEqual(entry(sf.resolve(mapping, [path, part]), part).tier, sf.SUMMARY)

    def test_module_relative_test_in_a_child_routes_only_its_rule(self):
        """The child owns the test. Resolve its path relative to the declaring module, including
        the checker's ambiguity rule when a second file exists at the root.
        """
        files = base_files()
        source = "crates/helm/store/db.rs"
        part = "crates/helm/SHARED/other.md"
        files[part] = spec("Other", {"R-90THR": "One."}, 'participants = ["crates/proto"]',
                           enforced="test:store/db.rs::one")
        mapping = mapping_of(files)
        self.assertEqual(entry(sf.resolve(mapping, [source]), part).pinned_rules, ("R-90THR",))
        files["store/db.rs"] = "// ambiguous\n"
        self.assertNotIn(part, [e.path for e in sf.resolve(mapping_of(files), [source]).entries])
        files[part] = files[part].replace("test:store/", "test:/store/")
        rooted = mapping_of(files)
        self.assertNotIn(part, [e.path for e in sf.resolve(rooted, [source]).entries])
        self.assertEqual(entry(sf.resolve(rooted, ["store/db.rs"]), part).pinned_rules, ("R-90THR",))

    def test_an_external_test_does_not_bind_the_whole_legacy_spec(self):
        """A pin reaches one rule, not the terminal host implementation. Only an independent
        reason to read that module should add the full compatibility contract.
        """
        files = base_files()
        path = "crates/helm/tests/basic.rs"
        contract = "crates/terminal-host/CONTRACT.md"
        legacy = "crates/terminal-host/SPEC.md"
        files[contract] = spec("Host", {"R-10HST": "Keep."}, enforced=f"test:{path}::one")
        mapping = mapping_of(files)
        result = sf.resolve(mapping, [path])
        self.assertEqual(entry(result, contract).pinned_rules, ("R-10HST",))
        self.assertNotIn(legacy, [e.path for e in result.entries])
        wider = sf.resolve(mapping, [path, "crates/terminal-host/src/lib.rs"])
        self.assertEqual(entry(wider, legacy).tier, sf.LEGACY)

    def test_a_new_test_edge_counts_even_when_the_part_was_already_read(self):
        """Reviewers of the first edit saw the part but never checked the test that changed later.
        The new reason must reach the delta even though the whole index was already required.
        """
        repo = GitRepo(self)
        files = base_files()
        path = "crates/helm/tests/basic.rs"
        part = "CONTRACT/sessions.md"
        files[part] = spec("Sessions", {"R-1SE55": "First."}, enforced=f"test:{path}::first")
        repo.write(files)
        base = repo.commit("base")
        repo.write({"crates/helm/src/lib.rs": "// changed\n"})
        prev = repo.commit("edit the implementing module")
        repo.write({path: "fn first() {}\n"})
        head = repo.commit("edit the enforcing test")
        code, out, err = repo.cli("--json", "--diff", f"{base}..{head}", "--since", prev)
        self.assertEqual(code, 0, err)
        self.assertIn(part, json.loads(out)["newly_routed"])

    def test_renamed_and_deleted_tests_route_from_the_revision_that_still_has_them(self):
        """A test can disappear without its rule changing. The base must still supply that pin,
        and a later deletion must widen the same file in the review delta.
        """
        repo = GitRepo(self)
        files = base_files()
        part = "CONTRACT/sessions.md"
        old, new, gone = ("crates/proto/" + name + ".rs" for name in ("old", "new", "gone"))
        files[part] = spec(
            "Sessions", {"R-1SE55": "First.", "R-2SE55": "Second."}, 'kind = "area"\nscope = "sessions"',
            enforced=f"test:{gone}::second",
        ).replace(f"test:{gone}::second", f"test:{old}::first", 1)
        files.update({old: "fn first() {}\n", gone: "fn second() {}\n"})
        repo.write(files)
        base = repo.commit("both tests")
        repo.git("mv", old, new)
        prev = repo.commit("rename the first test")
        code, out, err = repo.cli("--json", "--diff", f"{base}..{prev}")
        self.assertEqual(code, 0, err)
        first = next(e for e in json.loads(out)["entries"] if e["path"] == part)
        self.assertEqual((first["mapping"], first["pinned_rules"]), ("base", ["R-1SE55"]))
        repo.remove(gone)
        head = repo.commit("remove the other test")
        code, out, err = repo.cli("--json", "--diff", f"{base}..{head}", "--since", prev)
        self.assertEqual(code, 0, err)
        data = json.loads(out)
        self.assertIn(part, data["newly_routed"])
        both = next(e for e in data["entries"] if e["path"] == part)
        self.assertCountEqual(both["pinned_rules"], ["R-1SE55", "R-2SE55"])

    def test_implements_rules_routes_pinned_summaries_and_widens_cleanly(self):
        """Pinning individual root-part rules pulls only those rules' summary lines, unioning across pinning modules
        and widening to full index or SUMMARY whenever another reason requests the whole part.

        Spec: `implements_rules` lists the part at `INDEX` with `pinned_rules`, renders only the pinned rules' full
        summary bullets under `--index`, unions distinct pins across modules/mappings, and widens to unpinned `INDEX`
        or `SUMMARY` when combined with `implements`, a trigger, or a broader base-mapping entry.
        """
        files = self._two_rule_sessions_files()
        files["crates/pin_a/CONTRACT.md"] = spec(
            "PinA", {"R-9P1NA": "Honors reconnect."},
            'summary = "Pin A."\nimplements_rules = ["R-1SE55"]',
        )
        files["crates/pin_a/INTERNALS.md"] = spec("PinA internals", {"R-9P1NB": "Internal A."})
        files["crates/pin_a/src/lib.rs"] = "// R-1SE55\n"
        files["crates/pin_b/CONTRACT.md"] = spec(
            "PinB", {"R-9P2NA": "Honors expiry."},
            'summary = "Pin B."\nimplements_rules = ["R-2SE55"]',
        )
        files["crates/pin_b/INTERNALS.md"] = spec("PinB internals", {"R-9P2NB": "Internal B."})
        files["crates/pin_b/src/lib.rs"] = "// R-2SE55\n"
        mapping = mapping_of(files)

        single = sf.resolve(mapping, ["crates/pin_a/src/lib.rs"])
        sess = entry(single, "CONTRACT/sessions.md")
        self.assertEqual(sess.tier, sf.INDEX)
        self.assertEqual(sess.pinned_rules, ("R-1SE55",))
        self.assertIn("- R-1SE55: Sessions survive reconnect.", sess.index_text)
        self.assertNotIn("R-2SE55", sess.index_text)

        both_pins = sf.resolve(mapping, ["crates/pin_a/src/lib.rs", "crates/pin_b/src/lib.rs"])
        sess_both = entry(both_pins, "CONTRACT/sessions.md")
        self.assertEqual(sess_both.tier, sf.INDEX)
        self.assertEqual(sess_both.pinned_rules, ("R-1SE55", "R-2SE55"))
        self.assertIn("R-1SE55", sess_both.index_text)
        self.assertIn("R-2SE55", sess_both.index_text)

        widened = sf.resolve(mapping, ["crates/pin_a/src/lib.rs", "crates/helm/src/lib.rs"])
        sess_wide = entry(widened, "CONTRACT/sessions.md")
        self.assertEqual(sess_wide.tier, sf.INDEX)
        self.assertEqual(sess_wide.pinned_rules, ())
        self.assertIn("R-2SE55", sess_wide.index_text)

        # merge_base unions distinct pinned sets and widens when base had whole-part INDEX.
        pin_b_only = sf.resolve(mapping, ["crates/pin_b/src/lib.rs"])
        merged_pins = sf.merge_base(single, pin_b_only, head_mapping=mapping)
        self.assertEqual(entry(merged_pins, "CONTRACT/sessions.md").pinned_rules, ("R-1SE55", "R-2SE55"))
        helm_only = sf.resolve(mapping, ["crates/helm/src/lib.rs"])
        merged_wide = sf.merge_base(single, helm_only, head_mapping=mapping)
        self.assertEqual(entry(merged_wide, "CONTRACT/sessions.md").pinned_rules, ())

    def test_implements_rules_validation_check_14_check_7_and_part_map(self):
        """`implements_rules` must validate strictly in check 2, satisfy check 14 only for pinned rules, count as an
        implementer in check 7 / `--part` / `--map`, and warn on unknown rules during resolution.

        Spec: malformed, duplicate, undefined, non-part, global-part, and already-implemented-part entries fail check
        2; citing a pinned rule emits no check-14 warning while citing an unpinned sibling rule in the same part still
        warns; `--part` and `--map --json` expose pinned implementers.
        """
        files = self._two_rule_sessions_files()
        files["crates/pin_a/CONTRACT.md"] = spec(
            "PinA", {"R-9P1NA": "Honors reconnect."},
            'summary = "Pin A."\nimplements_rules = ["R-1SE55"]',
        )
        files["crates/pin_a/INTERNALS.md"] = spec("PinA internals", {"R-9P1NB": "Internal A."})
        files["crates/pin_a/src/lib.rs"] = "// R-1SE55\n"
        # Check 14 stays silent when only the pinned rule is cited.
        clean = sf.run_checks(mapping_of(files))
        self.assertEqual(clean.errors, [])
        self.assertFalse([w for w in clean.warnings if "crates/pin_a" in w])

        # Citing the unpinned sibling rule R-2SE55 in the same part still triggers check 14.
        files_unpinned_cite = dict(files)
        files_unpinned_cite["crates/pin_a/src/lib.rs"] = "// R-1SE55 and R-2SE55\n"
        unpinned_check = sf.run_checks(mapping_of(files_unpinned_cite))
        self.assertTrue(any("crates/pin_a" in w and "sessions" in w for w in unpinned_check.warnings))

        # Check 7 accepts a part whose only implementer pins rules via implements_rules, and --part / --map see it.
        files_only_pin = dict(files)
        files_only_pin["crates/helm/CONTRACT.md"] = files_only_pin["crates/helm/CONTRACT.md"].replace(
            'implements = ["sessions"]\n', ""
        )
        m_only_pin = mapping_of(files_only_pin)
        self.assertFalse([e for e in sf.run_checks(m_only_pin).errors if "has no implementer" in e])
        part_res = sf.resolve_part(m_only_pin, "sessions")
        self.assertIn("crates/pin_a/CONTRACT.md", paths_of(part_res))
        mjson = sf.map_json(m_only_pin, sf.render_map(m_only_pin))
        sess_part = next(p for p in mjson["parts"] if p["name"] == "sessions")
        self.assertEqual(sess_part["pinned_implementers"], ["crates/pin_a"])

        # Check 2 rejects every invalid form of implements_rules, and resolve warns on unknown rule IDs.
        bad_cases = [
            ('["not-a-rule"]', "not a rule ID"),
            ('["R-1SE55", "R-1SE55"]', "duplicate implements_rules"),
            ('["R-ZZZZZ"]', "not a defined rule"),
            ('["R-5PR0T"]', "not a rule in a root product part"),
            ('["R-0G10B"]', "already read everywhere"),
        ]
        for raw_list, expected in bad_cases:
            bad = dict(files)
            bad["crates/pin_a/CONTRACT.md"] = spec(
                "PinA", {"R-9P1NA": "Honors reconnect."},
                f'summary = "Pin A."\nimplements_rules = {raw_list}',
            )
            errs = sf.run_checks(mapping_of(bad)).errors
            self.assertTrue(any(expected in e for e in errs), f"{raw_list}: {errs}")
        # Also reject pinning a rule whose part is already in implements.
        redundant = dict(files)
        redundant["crates/helm/CONTRACT.md"] = redundant["crates/helm/CONTRACT.md"].replace(
            'implements = ["sessions"]', 'implements = ["sessions"]\nimplements_rules = ["R-1SE55"]'
        )
        self.assertTrue(any("already lists in implements" in e for e in sf.run_checks(mapping_of(redundant)).errors))
        # Resolution warns on an unknown rule in implements_rules.
        unknown = dict(files)
        unknown["crates/pin_a/CONTRACT.md"] = spec(
            "PinA", {"R-9P1NA": "Honors reconnect."},
            'summary = "Pin A."\nimplements_rules = ["R-ZZZZZ"]',
        )
        res_unknown = sf.resolve(mapping_of(unknown), ["crates/pin_a/src/lib.rs"])
        self.assertTrue(any("R-ZZZZZ" in w for w in res_unknown.warnings))

    def test_rule_id_scoped_diff_blast_radius_skips_unrelated_pins_and_promotes_direct_hits(self):
        """When a `--diff` edits specific rules in a product part or CONTRACT, unrelated `implements_rules` modules
        are skipped while directly pinning or citing modules promote to `SUMMARY` and coarse `implements` stay at
        `INDEX` for zero false negatives.

        Spec: editing `R-1SE55` alone in `CONTRACT/sessions.md` promotes pinning/citing modules to `SUMMARY`, keeps
        non-citing coarse `implements` at `INDEX`, and skips a module pinning only `R-2SE55`; editing front matter
        `scope` falls back to unscoped blast radius; deleting `R-1SE55` still routes its pinning module.
        """
        repo = GitRepo(self)
        files = self._two_rule_sessions_files()
        files["crates/pin_a/CONTRACT.md"] = spec(
            "PinA", {"R-9P1NA": "Honors reconnect."},
            'summary = "Pin A."\nimplements_rules = ["R-1SE55"]',
        )
        files["crates/pin_a/INTERNALS.md"] = spec("PinA internals", {"R-9P1NB": "Internal A."})
        files["crates/pin_b/CONTRACT.md"] = spec(
            "PinB", {"R-9P2NA": "Honors expiry."},
            'summary = "Pin B."\nimplements_rules = ["R-2SE55"]',
        )
        files["crates/pin_b/INTERNALS.md"] = spec("PinB internals", {"R-9P2NB": "Internal B."})
        files["crates/citing/CONTRACT.md"] = spec(
            "Citing", {"R-9C1TE": "Implements R-1SE55 directly."},
            'summary = "Citing."\nimplements = ["sessions"]\ndepends = ["crates/proto"]',
            details={"R-9C1TE": "Cites R-1SE55 and R-5PR0T."},
        )
        files["crates/citing/INTERNALS.md"] = spec("Citing internals", {"R-9C1TF": "Internal C."})
        repo.write(files)
        base = repo.commit("base")

        # 1. Edit only R-1SE55 in CONTRACT/sessions.md.
        edited = dict(files)
        edited["CONTRACT/sessions.md"] = files["CONTRACT/sessions.md"].replace(
            "Reconnect detail.", "Reconnect detail updated."
        )
        repo.write(edited)
        code, out, err = repo.cli("--json", "--diff", base)
        self.assertEqual(code, 0, err)
        by_path = {e["path"]: e for e in json.loads(out)["entries"]}
        self.assertEqual(by_path["crates/pin_a/CONTRACT.md"]["tier"], "summary")
        self.assertNotIn("crates/pin_b/CONTRACT.md", by_path, "unrelated pinned rule must be skipped")
        self.assertEqual(by_path["crates/citing/CONTRACT.md"]["tier"], "summary")
        self.assertEqual(by_path["crates/helm/CONTRACT.md"]["tier"], "index", "coarse non-citing stays at INDEX")

        # 2. Edit scope front matter in CONTRACT/sessions.md: unscoped fallback includes pin_b at INDEX.
        scope_edit = dict(files)
        scope_edit["CONTRACT/sessions.md"] = files["CONTRACT/sessions.md"].replace(
            'scope = "session lifecycle"', 'scope = "all session behavior"'
        )
        repo.write(scope_edit)
        code, out, err = repo.cli("--json", "--diff", base)
        self.assertEqual(code, 0, err)
        by_path = {e["path"]: e for e in json.loads(out)["entries"]}
        self.assertEqual(by_path["crates/pin_b/CONTRACT.md"]["tier"], "index")

        # 3. Edit a rule in crates/proto/CONTRACT.md cited by crates/citing but not by crates/helm.
        repo.write(files)
        proto_edit = dict(files)
        proto_edit["crates/proto/CONTRACT.md"] = files["crates/proto/CONTRACT.md"].replace(
            "Frames are length prefixed.", "Frames are length prefixed, big endian."
        )
        repo.write(proto_edit)
        code, out, err = repo.cli("--json", "--diff", base)
        self.assertEqual(code, 0, err)
        by_path = {e["path"]: e for e in json.loads(out)["entries"]}
        self.assertEqual(by_path["crates/citing/CONTRACT.md"]["tier"], "summary")
        self.assertEqual(by_path["crates/helm/CONTRACT.md"]["tier"], "index")
        self.assertEqual(by_path["crates/helm/CONTRACT.md"]["reason"], "depends on changed crates/proto")

        # 4. Delete R-1SE55 from CONTRACT/sessions.md: pin_a still routes via base mapping's changed_spec_rules.
        deleted = dict(files)
        deleted["CONTRACT/sessions.md"] = spec(
            "Sessions",
            {"R-2SE55": "Sessions expire after idle timeout."},
            'kind = "area"\nscope = "session lifecycle"',
            details={"R-2SE55": "Expiry detail."},
        )
        deleted["crates/pin_a/CONTRACT.md"] = spec(
            "PinA", {"R-9P1NA": "Honors reconnect."}, 'summary = "Pin A."'
        )
        repo.write(deleted)
        code, out, err = repo.cli("--json", "--diff", base)
        self.assertEqual(code, 0, err)
        by_path = {e["path"]: e for e in json.loads(out)["entries"]}
        self.assertIn("crates/pin_a/CONTRACT.md", by_path)

    def test_since_detects_pinned_rules_widening_and_respects_rule_id_scoped_blast_radius(self):
        """`--diff --since` must flag `pinned_rules` widening in `newly_routed` and compose with rule-ID-scoped blast
        radius so unrelated pinned-rule modules stay excluded.

        Spec: widening `implements_rules` from `["R-1SE55"]` to `["R-1SE55", "R-2SE55"]` or to whole-part `implements`
        surfaces `CONTRACT/sessions.md` in `newly_routed` with updated `pinned_rules`; editing only `R-1SE55` in a
        follow-up keeps a module pinning only `R-2SE55` out of the `--since` delta.
        """
        repo = GitRepo(self)
        files = self._two_rule_sessions_files()
        files["crates/pin_a/CONTRACT.md"] = spec(
            "PinA", {"R-9P1NA": "Honors reconnect."},
            'summary = "Pin A."\nimplements_rules = ["R-1SE55"]',
        )
        files["crates/pin_a/INTERNALS.md"] = spec("PinA internals", {"R-9P1NB": "Internal A."})
        files["crates/pin_a/src/lib.rs"] = "// R-1SE55\n"
        files["crates/pin_b/CONTRACT.md"] = spec(
            "PinB", {"R-9P2NA": "Honors expiry."},
            'summary = "Pin B."\nimplements_rules = ["R-2SE55"]',
        )
        files["crates/pin_b/INTERNALS.md"] = spec("PinB internals", {"R-9P2NB": "Internal B."})
        repo.write(files)
        base = repo.commit("base")

        # Pass 1 edits crates/pin_a code (routes CONTRACT/sessions.md with pinned_rules=["R-1SE55"]).
        repo.write({"crates/pin_a/src/lib.rs": "// R-1SE55 v2\n"})
        prev = repo.commit("pass 1 pin_a")

        # Pass 2 widens pin_a's implements_rules to add R-2SE55.
        repo.write({
            "crates/pin_a/CONTRACT.md": spec(
                "PinA", {"R-9P1NA": "Honors reconnect."},
                'summary = "Pin A."\nimplements_rules = ["R-1SE55", "R-2SE55"]',
            )
        })
        head_pin = repo.commit("pass 2 add second pin")
        code, out, err = repo.cli("--json", "--diff", f"{base}..{head_pin}", "--since", prev)
        self.assertEqual(code, 0, err)
        data = json.loads(out)
        self.assertIn("CONTRACT/sessions.md", data["newly_routed"])
        by_path = {e["path"]: e for e in data["entries"]}
        self.assertEqual(by_path["CONTRACT/sessions.md"]["pinned_rules"], ["R-1SE55", "R-2SE55"])

        # Pass 3 widens pin_a from implements_rules to full implements = ["sessions"].
        repo.write({
            "crates/pin_a/CONTRACT.md": spec(
                "PinA", {"R-9P1NA": "Honors reconnect."},
                'summary = "Pin A."\nimplements = ["sessions"]',
            )
        })
        head_full = repo.commit("pass 3 widen to full implements")
        code, out, err = repo.cli("--json", "--diff", f"{base}..{head_full}", "--since", head_pin)
        self.assertEqual(code, 0, err)
        data_full = json.loads(out)
        self.assertIn("CONTRACT/sessions.md", data_full["newly_routed"])
        by_path_full = {e["path"]: e for e in data_full["entries"]}
        self.assertEqual(by_path_full["CONTRACT/sessions.md"]["pinned_rules"], [])

        # Follow-up editing only R-1SE55 in CONTRACT/sessions.md excludes pin_b (which pins only R-2SE55).
        repo.git("checkout", "--detach", prev)
        repo.write({
            "CONTRACT/sessions.md": files["CONTRACT/sessions.md"].replace(
                "Reconnect detail.", "Reconnect detail v2."
            )
        })
        head_rule = repo.commit("pass 2 edit R-1SE55 only")
        code, out, err = repo.cli("--json", "--diff", f"{base}..{head_rule}", "--since", prev)
        self.assertEqual(code, 0, err)
        by_path_rule = {e["path"]: e for e in json.loads(out)["entries"]}
        self.assertIn("crates/pin_a/CONTRACT.md", by_path_rule)
        self.assertEqual(by_path_rule["crates/pin_a/CONTRACT.md"]["tier"], "summary")
        self.assertNotIn("crates/pin_b/CONTRACT.md", by_path_rule)

    def test_summaries_flag_prints_routing_manifest_and_summaries_without_owns_or_allowances(self):
        """`--summaries` lets reviewers read all SUMMARY-tier specs inline without dragging bulky `[[owns]]` or
        `[[allowance]]` tables into context or writing ad-hoc extraction scripts.

        Spec: `--summaries` prints routing manifest keys (`summary`, `implements`, `depends`, etc.) plus `## Summary`
        for every SUMMARY entry (including root files), omits `[[owns]]` blocks and INDEX-tier entries, honors
        `--shard`, `--diff`, `--since`, and `--json`, and refuses `--index`, `--map`, or `--old` with exit 2.
        """
        repo = GitRepo(self)
        repo.write(base_files())
        base = repo.commit("base")

        code, out, err = repo.cli("--summaries", "crates/gui/src/main.rs")
        self.assertEqual(code, 0, err)
        self.assertIn("## INTERNALS.md", out)
        self.assertIn("## CONTRACT/global.md", out)
        self.assertIn("## crates/gui/CONTRACT.md", out)
        self.assertIn("  implements: alerts", out)
        self.assertIn("- R-9GV1A: One window per helm.", out)
        self.assertNotIn("[[owns]]", out, "bulky file-claim tables must stay out of --summaries")
        self.assertNotIn("stays in crates/gui/src", out)
        self.assertNotIn("## CONTRACT/alerts.md", out, "INDEX-tier part stays out of --summaries")

        # JSON output carries structured entries plus --since metadata.
        repo.write({"crates/gui/src/main.rs": "// v1\n"})
        prev = repo.commit("v1")
        repo.write({"crates/proto/src/lib.rs": "pub struct Frame(u8);\n"})
        head = repo.commit("v2")
        code, out, err = repo.cli("--summaries", "--json", "--diff", f"{base}..{head}", "--since", prev)
        self.assertEqual(code, 0, err)
        data = json.loads(out)
        self.assertEqual(data["since"], prev)
        self.assertIn("crates/proto/CONTRACT.md", data["newly_routed"])
        by_path = {e["path"]: e for e in data["entries"]}
        self.assertIn("crates/proto/CONTRACT.md", by_path)
        self.assertIn("summary: Wire.", by_path["crates/proto/CONTRACT.md"]["summary_text"])

        # Usage refusals.
        self.assertEqual(repo.cli("--summaries", "--index", "crates/gui/src/main.rs")[0], 2)
        self.assertEqual(repo.cli("--map", "--summaries")[0], 2)

    def test_check_warnings_diff_filters_to_changed_paths_and_preserves_open_questions(self):
        """Lead reviewers must be able to scope `check --warnings` to a diff's changed paths instead of dumping
        hundreds of unrelated repo-wide warnings into context.

        Spec: `check --warnings --diff <base>..<head> --list-open-questions` prints only warnings naming a path touched
        by the diff, reports the count of other warnings, keeps all open questions unfiltered, prints 0 warnings on an
        empty diff (never falling back to all warnings), and exits 2 when `--diff` is used without `--warnings` or with
        anything but revisions. A file name or an option used to pass as "no changed paths", so a slip read as "no
        warnings".
        """
        repo = GitRepo(self)
        files = base_files()
        # Two check-14 warnings in separate modules plus an open-question.
        files["crates/helm/src/lib.rs"] = "// cites R-2A1RT from alerts\n"
        files["crates/gui/src/main.rs"] = "// cites R-1SE55 from sessions\n"
        files["crates/proto/CONTRACT.md"] = (
            files["crates/proto/CONTRACT.md"].rstrip() + "\n\nopen-question: Should frames be little endian?\n"
        )
        repo.write(files)
        base = repo.commit("base")

        # Edit only crates/helm/src/lib.rs.
        repo.write({"crates/helm/src/lib.rs": "// cites R-2A1RT from alerts (updated)\n"})
        head = repo.commit("edit helm only")

        code, out, err = repo.cli("check", "--warnings", "--diff", f"{base}..{head}", "--list-open-questions")
        self.assertEqual(code, 0, err)
        self.assertIn("crates/helm/src/lib.rs", err)
        self.assertNotIn("crates/gui/src/main.rs", err)
        self.assertIn("1 other warnings name none of crates/helm/src/lib.rs", err)
        self.assertIn("open-question: crates/proto/CONTRACT.md: R-5PR0T:", out)

        # JSON mode carries filtered warnings and other_warnings.
        code, out, err = repo.cli("check", "--json", "--warnings", "--diff", f"{base}..{head}")
        self.assertEqual(code, 0, err)
        data = json.loads(out)
        self.assertEqual(len(data["warnings"]), 1)
        self.assertEqual(data["other_warnings"], 1)

        # Empty diff shows 0 warnings and counts all warnings in other_warnings (no fallback to dumping all).
        code, out, err = repo.cli("check", "--json", "--warnings", "--diff", f"{base}..{base}")
        self.assertEqual(code, 0, err)
        empty = json.loads(out)
        self.assertEqual(empty["warnings"], [])
        self.assertEqual(empty["other_warnings"], 2)

        # Usage errors: --diff without --warnings, or bad revision.
        self.assertEqual(repo.cli("check", "--diff", f"{base}..{head}")[0], 2)
        self.assertEqual(repo.cli("check", "--warnings", "--diff", "nonexistent-rev-deadbeef")[0], 2)
        for bad in ("crates/helm/src/lib.rs", "--stat", f"{base}..crates/helm"):
            code, _, err = repo.cli("check", "--warnings", f"--diff={bad}")
            self.assertEqual(code, 2, bad)
            self.assertIn(f"cannot diff {bad!r}", err)
        # A branch named like a folder is still a revision.
        repo.git("branch", "crates", base)
        code, _, err = repo.cli("check", "--warnings", "--diff", f"crates..{head}")
        self.assertEqual(code, 0, err)
        self.assertIn("1 other warnings name none of crates/helm/src/lib.rs", err)

    def test_narrowing_a_manifest_shows_the_code_left_without_its_rules(self):
        """Dropping a part from a module's manifest takes that part's rules away from everyone who later edits the
        module's code. The reviewer of that edit sees only the warnings of its changed paths, and the code citing the
        part is not among them.

        Spec: after an edit that only removes a part from `implements`, `check --warnings --diff` shows the check-14
        warning about the module's unchanged code citing the part, and only counts the one about another module.
        """
        repo = GitRepo(self)
        files = base_files()
        files["crates/helm/src/lib.rs"] = "// keeps R-1SE55\n"
        files["crates/proto/src/lib.rs"] = "// cites R-2A1RT from alerts\n"
        # A second implementer, or the part would be left with none, which is an error of its own (check 7).
        files["crates/gui/CONTRACT.md"] = files["crates/gui/CONTRACT.md"].replace(
            'implements = ["alerts"]', 'implements = ["alerts", "sessions"]')
        repo.write(files)
        base = repo.commit("base")
        manifest = files["crates/helm/CONTRACT.md"]
        repo.write({"crates/helm/CONTRACT.md": manifest.replace('implements = ["sessions"]\n', "")})
        head = repo.commit("narrow the manifest")

        code, _, err = repo.cli("check", "--warnings", "--diff", f"{base}..{head}")
        self.assertEqual(code, 0, err)
        self.assertIn("crates/helm/src/lib.rs (owned by crates/helm) cites rules of part sessions", err)
        self.assertNotIn("crates/proto/src/lib.rs", err)
        self.assertIn("1 other warnings name none of crates/helm/CONTRACT.md", err)

    def test_since_marks_a_file_that_only_needs_heavier_reading(self):
        """A follow-up that turns a module from "scan the titles" into "read the summary" marks that module's own line.

        Why: the reviewer works from the lines. The note at the top named the module as newly routed, but its entry
        looked like one the earlier review had covered, because its reason had not changed. Spec: with `crates/citing`
        implementing sessions and citing only its first rule, a review of an edit to the second rule and a follow-up
        editing the first gives its CONTRACT the same reason at a heavier tier, and that reason carries
        `(newly routed since <prev>)` in the JSON entry and in the listing.
        """
        repo = GitRepo(self)
        files = self._two_rule_sessions_files()
        files["crates/citing/CONTRACT.md"] = spec(
            "Citing", {"R-9C1TE": "Implements R-1SE55 directly."}, 'summary = "Citing."\nimplements = ["sessions"]',
        )
        files["crates/citing/INTERNALS.md"] = spec("Citing internals")
        repo.write(files)
        base = repo.commit("base")
        part = files["CONTRACT/sessions.md"].replace("Expiry detail.", "Expiry detail, revised.")
        repo.write({"CONTRACT/sessions.md": part})
        prev = repo.commit("edit the rule it does not cite")
        _, out, _ = repo.cli("--json", "--diff", f"{base}..{prev}")
        before = {e["path"]: e for e in json.loads(out)["entries"]}["crates/citing/CONTRACT.md"]
        repo.write({"CONTRACT/sessions.md": part.replace("Reconnect detail.", "Reconnect detail, revised.")})
        head = repo.commit("edit the rule it cites")

        code, out, err = repo.cli("--json", "--diff", f"{base}..{head}", "--since", prev)
        self.assertEqual(code, 0, err)
        after = {e["path"]: e for e in json.loads(out)["entries"]}["crates/citing/CONTRACT.md"]
        self.assertEqual((before["tier"], after["tier"]), ("index", "summary"))
        marked = f"{before['reason']} (newly routed since {prev[:12]})"
        self.assertEqual(after["reason"], marked)
        self.assertEqual(after["also_reasons"], [])
        code, listing, err = repo.cli("--diff", f"{base}..{head}", "--since", prev)
        self.assertEqual(code, 0, err)
        self.assertTrue(
            any("crates/citing/CONTRACT.md" in line and marked in line for line in listing.splitlines()), listing
        )

    def test_since_lists_every_pinned_rule_the_whole_change_needs(self):
        """A follow-up that gives a part a new reason lists every rule of it the whole change pins, not just its own.

        Why: the follow-up's own files can pin fewer rules than the whole change. Listing only those told the reviewer
        of the new reason nothing about the rule it was for. Spec: after a review of edits under both pinning modules,
        a follow-up edits `crates/pin_a` (first rule) and makes `crates/ntfy` pin the second rule in its manifest. The
        sessions part is listed with both rules, in `pinned_rules` and in its text.
        """
        repo = GitRepo(self)
        files = self._pinning_files()
        repo.write(files)
        base = repo.commit("base")
        repo.write({"crates/pin_a/src/lib.rs": "// v2\n", "crates/pin_b/src/lib.rs": "// v2\n"})
        prev = repo.commit("edit both")
        code, out, err = repo.cli("--json", "--diff", f"{base}..{prev}")
        self.assertEqual(code, 0, err)
        reviewed = {e["path"]: e for e in json.loads(out)["entries"]}["CONTRACT/sessions.md"]
        self.assertEqual(sorted(reviewed["pinned_rules"]), ["R-1SE55", "R-2SE55"], "premise: reviewed with both")
        repo.write({
            "crates/pin_a/src/lib.rs": "// v3\n",
            "crates/ntfy/CONTRACT.md": files["crates/ntfy/CONTRACT.md"].replace(
                'implements = ["alerts"]', 'implements = ["alerts"]\nimplements_rules = ["R-2SE55"]'
            ),
        })
        head = repo.commit("edit one, pin the other rule elsewhere")
        code, out, err = repo.cli("--json", "crates/pin_a/src/lib.rs")
        self.assertEqual(code, 0, err)
        alone = {e["path"]: e for e in json.loads(out)["entries"]}["CONTRACT/sessions.md"]
        self.assertEqual(alone["pinned_rules"], ["R-1SE55"], "premise: the edited code alone pins one")
        since = ("--json", "--diff", f"{base}..{head}", "--since", prev)
        code, out, err = repo.cli(*since)
        self.assertEqual(code, 0, err)
        part = {e["path"]: e for e in json.loads(out)["entries"]}["CONTRACT/sessions.md"]
        self.assertEqual(sorted(part["pinned_rules"]), ["R-1SE55", "R-2SE55"])
        code, out, err = repo.cli("--index", *since)
        self.assertEqual(code, 0, err)
        text = {e["path"]: e for e in json.loads(out)["entries"]}["CONTRACT/sessions.md"]["index_text"]
        self.assertIn("- R-1SE55: ", text)
        self.assertIn("- R-2SE55: ", text)
        self.assertTrue(
            any("crates/ntfy" in r and "(newly routed since " in r for r in (part["reason"], *part["also_reasons"])),
            part,
        )

    def test_since_gives_each_reason_once(self):
        """A follow-up that pins more rules of a part than the review saw lists each reason once, marked if it is new.

        Why: the follow-up's own listing and the comparison with the reviewed change both produce the reasons, one
        unmarked and one marked. Showing both makes a new reason look like an old one as well. Spec: after a review of
        an edit under `crates/pin_a`, a follow-up that edits both pinning modules lists the sessions part with one
        reason per module and no other, and the one of `crates/pin_b` is marked.
        """
        repo = GitRepo(self)
        repo.write(self._pinning_files())
        base = repo.commit("base")
        repo.write({"crates/pin_a/src/lib.rs": "// v2\n"})
        prev = repo.commit("edit one")
        repo.write({"crates/pin_a/src/lib.rs": "// v3\n", "crates/pin_b/src/lib.rs": "// v2\n"})
        head = repo.commit("edit both")
        code, out, err = repo.cli("--json", "--diff", f"{base}..{head}", "--since", prev)
        self.assertEqual(code, 0, err)
        part = {e["path"]: e for e in json.loads(out)["entries"]}["CONTRACT/sessions.md"]
        reasons = [part["reason"], *part["also_reasons"]]
        self.assertEqual(len([r for r in reasons if "crates/pin_a" in r]), 1, reasons)
        of_b = [r for r in reasons if "crates/pin_b" in r]
        self.assertEqual(len(of_b), 1, reasons)
        self.assertTrue(of_b[0].endswith(f" (newly routed since {prev[:12]})"), reasons)
        self.assertEqual(len(reasons), 2, reasons)

    def test_since_shows_the_manifest_as_the_follow_up_left_it(self):
        """A follow-up that moves a file away from a module and edits that module's manifest shows the new manifest.

        Why: the file still leads to the module that claimed it before, through the older mapping, and that listing
        came first and kept its text. The reviewer of the manifest edit then read the manifest without the edit. Spec:
        a follow-up edits a file `crates/ntfy` claims, drops the claim and adds an `implements` entry. The module's
        CONTRACT is listed from the head mapping with the new manifest. Its reasons are the manifest edit and "owner",
        once: the manifest edit alone makes the module an owner at head, so "(base mapping)" would be untrue.
        """
        repo = GitRepo(self)
        files = base_files()
        repo.write(files)
        base = repo.commit("base")
        repo.write({"crates/proto/src/lib.rs": "pub struct Frame(u8);\n"})
        prev = repo.commit("unrelated edit")
        repo.write({
            "crates/helm/src/ntfy.rs": "// ntfy v2\n",
            "crates/ntfy/CONTRACT.md": spec("Ntfy", None, 'summary = "Alerts."\nimplements = ["alerts", "sessions"]'),
        })
        head = repo.commit("move the file, edit the manifest")
        since = ("--json", "--diff", f"{base}..{head}", "--since", prev)
        code, out, err = repo.cli("--summaries", *since)
        self.assertEqual(code, 0, err)
        shown = {e["path"]: e for e in json.loads(out)["entries"]}["crates/ntfy/CONTRACT.md"]
        self.assertEqual(shown["mapping"], "head")
        self.assertIn("implements: alerts, sessions\n", shown["summary_text"])
        code, out, err = repo.cli(*since)
        self.assertEqual(code, 0, err)
        contract = {e["path"]: e for e in json.loads(out)["entries"]}["crates/ntfy/CONTRACT.md"]
        reasons = [contract["reason"], *contract["also_reasons"]]
        self.assertEqual(
            reasons, [f"manifest edited since {prev[:12]}", f"owner (newly routed since {prev[:12]})"]
        )

    def test_since_marks_a_reason_only_the_older_mapping_gives(self):
        """A dependency that a follow-up drops stays among the reasons, marked as coming from the older mapping.

        Why: the edit that drops it must still be checked against the module it no longer names, and the reader has to
        be able to tell that the reason is gone. The mark is easy to lose here, because the dropped dependency listed
        the file first and something else then asks for more of it. Spec: a follow-up edits code of `crates/helm`,
        drops its dependency on `crates/proto`, and edits proto's manifest. Proto's CONTRACT is listed from the head
        mapping with its summary, and "dependency of crates/helm" is there once, marked `(base mapping)`.
        """
        repo = GitRepo(self)
        files = base_files()
        repo.write(files)
        base = repo.commit("base")
        repo.write({"website/docs/sessions.mdx": "# Sessions, edited\n"})
        prev = repo.commit("unrelated edit")
        repo.write({
            "crates/helm/src/lib.rs": "// helm v2\n",
            "crates/helm/CONTRACT.md": files["crates/helm/CONTRACT.md"].replace('depends = ["crates/proto"]\n', ""),
            "crates/proto/CONTRACT.md": files["crates/proto/CONTRACT.md"].replace("Wire.", "The wire."),
        })
        head = repo.commit("drop the dependency, edit both modules")
        code, out, err = repo.cli("--json", "--diff", f"{base}..{head}", "--since", prev)
        self.assertEqual(code, 0, err)
        contract = {e["path"]: e for e in json.loads(out)["entries"]}["crates/proto/CONTRACT.md"]
        self.assertEqual((contract["mapping"], contract["tier"]), ("head", "summary"))
        of_helm = [r for r in (contract["reason"], *contract["also_reasons"]) if "dependency of crates/helm" in r]
        self.assertEqual(of_helm, [f"dependency of crates/helm (base mapping) (newly routed since {prev[:12]})"])

    def test_widening_pins_keeps_the_text_of_a_rule_missing_at_head(self):
        """Two pinned listings of a part merge to the rules of both, also when one of those rules is gone at head.

        Why: this is the one place both kinds of diff listing merge pins, and a part's text at head cannot supply a
        deleted rule. The command line does not lead here today (deleting a rule changes the part, which is then
        listed with its summary), so only this test covers it. Spec: the merged entry pins both rules, shows the rule
        head has with head's text and the deleted one with the text of the entry that pins it, whichever of the two
        entries is kept, and counts both in its first line.
        """
        files = self._pinning_files()
        old = mapping_of(files)
        files["CONTRACT/sessions.md"] = spec(
            "Sessions", {"R-1SE55": "Sessions survive everything.", "R-3SE55": "Sessions have names."}
        )
        head_spec = mapping_of(files).specs["CONTRACT/sessions.md"]
        first = entry(sf.resolve(old, ["crates/pin_a/src/lib.rs"]), "CONTRACT/sessions.md")
        gone = entry(sf.resolve(old, ["crates/pin_b/src/lib.rs"]), "CONTRACT/sessions.md")
        for kept, other in ((first, gone), (gone, first)):
            with self.subTest(kept=kept.pinned_rules):
                merged = sf.widen_index(kept, other, head_spec)
                self.assertEqual(set(merged.pinned_rules), {"R-1SE55", "R-2SE55"})
                lines = merged.index_text.splitlines()
                self.assertIn("(pinned: 2 of ", lines[0])
                self.assertIn("- R-1SE55: Sessions survive everything.", lines)
                self.assertIn("- R-2SE55: Sessions expire after idle timeout.", lines)
                self.assertNotIn("R-3SE55", merged.index_text)
                self.assertEqual(merged.index_bytes, len(merged.index_text.encode()))


if __name__ == "__main__":
    unittest.main()
