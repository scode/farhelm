#!/usr/bin/env python3
"""Tests for the plans queue script: its grammar, transitions, invariants, and the compare-and-swap loop.

Several executors rely on this script as the only thing that keeps two of them from building the same plan, and on
its invariants to keep a planning PR or a bad splice from corrupting the queue. These tests run without the network:
`FakeGitHub` is a small in-memory stand-in for the Git Data API that enforces the one property the lock depends on,
that a non-forced ref update succeeds only when the new commit's parent is the branch's current head. Hooks on it
inject the concurrent writers and lost responses that cannot be produced on demand against the real service.

The formatter is stubbed except in one round trip that runs real dprint when it is on PATH, because nothing else
proves that dprint's output still parses the way the script expects.
"""

from __future__ import annotations

import datetime
import hashlib
import importlib.util
import io
import json
import pathlib
import shutil
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout

SCRIPT = pathlib.Path(__file__).with_name("plans-queue.py").resolve()
REPO_ROOT = SCRIPT.parent.parent


def load_queue():
    """Import plans-queue.py, whose hyphenated name rules out a plain import."""
    spec = importlib.util.spec_from_file_location("plans_queue", SCRIPT)
    module = importlib.util.module_from_spec(spec)
    sys.modules["plans_queue"] = module
    spec.loader.exec_module(module)
    return module


pq = load_queue()

HEADER = "# Plans queue\n\nOne line per plan.\n\n"
DPRINT_JSON = '{"markdown": {"lineWidth": 120, "textWrap": "always"}}\n'


def index(*lines: str) -> str:
    return HEADER + "".join(line + "\n" for line in lines)


def plan(title: str = "A plan") -> str:
    return f"# {title}\n\nSome goal.\n\n## Done criterion\n\nDone when done.\n"


def line(state: str, slug: str, summary: str = "does a thing", deps: tuple[str, ...] = ()) -> str:
    text = f"- [{state}] `{slug}.md` — {summary}"
    if deps:
        text += " (after " + ", ".join(f"`{d}.md`" for d in deps) + ")"
    return text


def reports(*lines: str) -> str:
    return pq.REPORTS_HEADER + "".join(line + "\n" for line in lines)


def landed(slug: str, prs: tuple[int, ...] = (1,), summary: str = "does a thing", date: str = "2026-10-04") -> str:
    """A REPORTS.md line, written out by hand so the tests pin the grammar rather than echo the script's renderer."""
    numbers = ", ".join(f"#{n}" for n in prs)
    return f"- [`{slug}`](reports/{slug}.report.md) landed {date} in {numbers}: {summary}"


# --- A fake GitHub -------------------------------------------------------------------------------------------------


class FakeGitHub:
    """An in-memory repository with just enough of the Git Data API for the script.

    Commits hold whole file maps. Tree and blob ids are derived from content so identical files share ids, which is
    what `wake_check` compares. `update_ref` refuses anything but a fast-forward from the current head, exactly the
    property the script's lock rests on.

    Hooks:
      before_update(fake, branch): runs just before each ref update decision, to land a concurrent commit.
      update_failure: an exception to raise from update_ref instead of updating (after applying it, if
        `update_failure_lands` is set, to model a response lost on the way back).
    """

    def __init__(self, files: dict[str, str]):
        # PR entries in `pulls` and `closed` come from this repository unless they name another head `repo`.
        self.repo = "owner/name"
        self.commits: dict[str, dict] = {}
        self.trees: dict[str, dict[str, str]] = {}
        self.blobs: dict[str, str] = {}
        self.refs: dict[str, str] = {}
        self.pulls: list[dict] = []
        self.closed: dict[int, dict] = {}
        self.stale_heads: list[str] = []
        self.counter = 0
        self.updates = 0
        self.before_update = None
        self.update_failure: Exception | None = None
        self.update_failure_lands = False
        root = self._commit(dict(files), None, "initial")
        self.refs["main"] = root

    # Construction helpers used by tests as well as by the fake itself.

    def _id(self, prefix: str, payload: str) -> str:
        return hashlib.sha1((prefix + payload).encode()).hexdigest()

    def _commit(self, files: dict[str, str], parent: str | None, message: str) -> str:
        self.counter += 1
        sha = self._id("commit", f"{self.counter}")
        self.commits[sha] = {"files": files, "parent": parent, "message": message, "date": "2026-10-02T10:00:00Z"}
        return sha

    def land(self, branch: str, change: dict[str, str | None], message: str = "concurrent") -> str:
        """Commit directly on a branch, as another writer would."""
        files = dict(self.commits[self.refs[branch]]["files"])
        for path, content in change.items():
            if content is None:
                files.pop(path, None)
            else:
                files[path] = content
        sha = self._commit(files, self.refs[branch], message)
        self.refs[branch] = sha
        return sha

    def files(self, branch: str = "main") -> dict[str, str]:
        return self.commits[self.refs[branch]]["files"]

    # The GitHub protocol.

    def head(self, branch: str) -> str:
        # A queued stale value models a read served from a replica that has not seen the latest update yet.
        if self.stale_heads:
            return self.stale_heads.pop(0)
        return self.refs[branch]

    def commit(self, sha: str) -> dict:
        return {"tree": {"sha": "root:" + sha}, "message": self.commits[sha]["message"]}

    def _blob_id(self, content: str) -> str:
        sha = self._id("blob", content)
        self.blobs[sha] = content
        return sha

    def tree(self, sha: str, recursive: bool = False) -> list[dict]:
        kind, commit = sha.split(":", 1)
        files = self.commits[commit]["files"] if commit in self.commits else self.trees[commit]
        if kind == "root":
            entries = []
            plans = {p: c for p, c in files.items() if p.startswith("plans/")}
            if plans:
                entries.append({"path": "plans", "type": "tree", "sha": "plans:" + commit})
            for path, content in files.items():
                if "/" not in path:
                    entries.append({"path": path, "type": "blob", "sha": self._blob_id(content)})
            return entries
        assert kind == "plans" and recursive
        return [
            {"path": path[len("plans/") :], "type": "blob", "sha": self._blob_id(content)}
            for path, content in sorted(files.items())
            if path.startswith("plans/")
        ]

    def blob(self, sha: str) -> str:
        return self.blobs[sha]

    def file(self, commit_sha: str, path: str) -> str:
        return self.commits[commit_sha]["files"][path]

    def create_tree(self, base_tree: str, entries: list[dict]) -> str:
        _, commit = base_tree.split(":", 1)
        files = dict(self.commits[commit]["files"])
        for entry in entries:
            if entry.get("sha", "x") is None:
                files.pop(entry["path"], None)
            else:
                files[entry["path"]] = entry["content"]
        tree_id = self._id("tree", json.dumps(files, sort_keys=True) + str(self.counter))
        self.trees[tree_id] = files
        return "root:" + tree_id

    def create_commit(self, message: str, tree: str, parent: str) -> str:
        _, tree_id = tree.split(":", 1)
        return self._commit(dict(self.trees[tree_id]), parent, message)

    def update_ref(self, branch: str, sha: str) -> None:
        self.updates += 1
        if self.before_update:
            self.before_update(self, branch)
        if self.update_failure is not None:
            failure = self.update_failure
            if self.update_failure_lands and self.commits[sha]["parent"] == self.refs[branch]:
                self.refs[branch] = sha
            raise failure
        if self.commits[sha]["parent"] != self.refs[branch]:
            raise pq.NotFastForward("Update is not a fast forward")
        self.refs[branch] = sha

    def is_ancestor_or_same(self, ancestor: str, descendant: str) -> bool:
        node: str | None = descendant
        while node is not None:
            if node == ancestor:
                return True
            node = self.commits[node]["parent"]
        return False

    def open_pulls(self) -> list[dict]:
        return [{"repo": self.repo, "base": self.repo, **item} for item in self.pulls]

    def pull(self, number: int) -> dict:
        for item in self.pulls:
            if item["number"] == number:
                return {"repo": self.repo, "base": self.repo, **item, "merged": False}
        return {"repo": self.repo, "base": self.repo, "number": number, **self.closed[number]}

    def merged_pulls(self, prefix: str) -> list[dict]:
        return [
            {"repo": self.repo, "base": self.repo, "number": n, **info}
            for n, info in sorted(self.closed.items())
            if info["merged"] and info["ref"].startswith(prefix)
        ]

    def path_history(self, branch: str, path: str, limit: int, page: int = 1) -> list[dict]:
        """Commits that changed `path`, newest first, `limit` to a page. Like GitHub's, a directory path matches any
        file under it."""

        def under(files: dict[str, str]) -> dict[str, str]:
            return {p: c for p, c in files.items() if p == path or p.startswith(path + "/")}

        out = []
        node = self.refs[branch]
        while node is not None and len(out) < limit * page:
            commit = self.commits[node]
            parent = commit["parent"]
            before = under(self.commits[parent]["files"]) if parent else {}
            if under(commit["files"]) != before:
                out.append(
                    {"sha": node, "commit": {"message": commit["message"], "committer": {"date": commit["date"]}}}
                )
            node = parent
        return out[limit * (page - 1) :]


def base_files(index_text: str, **plans: str) -> dict[str, str]:
    files = {"dprint.json": DPRINT_JSON, "plans/AGENTS.md": "rules\n", pq.INDEX_PATH: index_text}
    for slug, text in plans.items():
        files[pq.plan_path(slug.replace("_", "-"))] = text
    return files


class Harness:
    """Runs the script's command line against one FakeGitHub, capturing output and exit status."""

    def __init__(self, fake: FakeGitHub, scratch: pathlib.Path):
        self.fake = fake
        self.scratch = scratch
        self.sleeps: list[float] = []

    def run(self, *argv: str) -> tuple[int, str, str]:
        out, err = io.StringIO(), io.StringIO()
        with redirect_stdout(out), redirect_stderr(err):
            code = pq.main(
                ["--repo", "owner/name", *argv],
                gh_factory=lambda repo: self.fake,
                formatter=lambda text, path, config: text,
                sleep=self.sleeps.append,
            )
        return code, out.getvalue(), err.getvalue()

    def text_file(self, name: str, text: str) -> str:
        path = self.scratch / name
        path.write_text(text, encoding="utf-8")
        return str(path)

    @property
    def today(self) -> str:
        """The date the script stamps on what it writes: UTC, like the script."""
        return datetime.datetime.now(datetime.timezone.utc).date().isoformat()

    def state(self, slug: str) -> str:
        parsed, problems = pq.parse_index(self.fake.files()[pq.INDEX_PATH])
        assert not problems, problems
        entry = parsed.find(slug)
        return "gone" if entry is None else entry.state_text()


class QueueTestCase(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory(prefix="plans-queue-test-")
        self.scratch = pathlib.Path(self._tmp.name)

    def tearDown(self):
        self._tmp.cleanup()

    def harness(self, index_text: str, **plans: str) -> Harness:
        return Harness(FakeGitHub(base_files(index_text, **plans)), self.scratch)


# --- Grammar ---------------------------------------------------------------------------------------------------------


class GrammarTest(QueueTestCase):
    def test_round_trip_preserves_header_states_and_dependencies(self):
        """Every state the queue uses, and multi-dependency clauses, survive parse then render byte for byte.

        The script rewrites INDEX.md on every transition; a lossy round trip would silently corrupt other plans' lines
        while moving one.
        """
        text = index(
            line("pending", "a"),
            line("in-flight 0a1b2c", "b", deps=("a",)),
            line("blocked", "c", "has (parentheses) inside", deps=("a", "b")),
            line("complete", "d"),
            line("landing 3d4e5f", "e"),
            line("held", "f", deps=("a",)),
        )
        parsed, problems = pq.parse_index(text)
        self.assertEqual(problems, [])
        self.assertEqual(parsed.render(), text)
        self.assertEqual(parsed.find("b").claim, "0a1b2c")
        self.assertEqual((parsed.find("e").state, parsed.find("e").claim), ("landing", "3d4e5f"))
        self.assertEqual(parsed.find("c").deps, ["a", "b"])
        self.assertEqual(parsed.find("c").summary, "has (parentheses) inside")
        self.assertEqual((parsed.find("f").state, parsed.find("f").claim), ("held", None))

    def test_malformed_lines_are_reported_not_carried(self):
        """A stray line, an unknown state, or a bad claim id is a grammar problem `check` reports."""
        text = index(
            line("pending", "a"),
            "stray text",
            line("done", "b"),
            line("in-flight XYZ", "c"),
            line("in review", "d"),
            line("landing", "e"),
        )
        parsed, problems = pq.parse_index(text)
        self.assertEqual([e.slug for e in parsed.entries], ["a"])
        self.assertEqual(len(problems), 5)
        self.assertEqual(parsed.render(), text)

    def test_reports_round_trip(self):
        """REPORTS.md is rewritten on every landing and review; a lossy round trip would corrupt other plans' lines.
        The summary may hold anything a plan summary holds, including colons and backticks."""
        text = reports(landed("a", (12,)), landed("b", (3, 40, 41), "has: colons and `code` (after `x.md`)"))
        parsed, problems = pq.parse_reports(text)
        self.assertEqual(problems, [])
        self.assertEqual(parsed.render(), text)
        self.assertEqual(parsed.find("b").prs, [3, 40, 41])
        self.assertEqual(parsed.find("b").summary, "has: colons and `code` (after `x.md`)")

    def test_malformed_report_lines_are_kept_and_reported(self):
        """A stray line, a missing PR list, or a link to another plan's report is a problem that stays visible."""
        text = reports(
            landed("a"),
            "stray",
            "- [`b`](reports/b.report.md) landed 2026-10-04 in : nothing",
            "- [`c`](reports/a.report.md) landed 2026-10-04 in #1: points at a's report",
        )
        parsed, problems = pq.parse_reports(text)
        self.assertEqual([e.slug for e in parsed.entries], ["a"])
        self.assertEqual(len(problems), 3)
        self.assertIn("links another plan's report", problems[2])
        self.assertEqual(parsed.render(), text)

    def test_a_mistyped_dependency_clause_is_a_problem(self):
        """Read as summary text, a mistyped `(after ...)` would drop the dependency and let the plan start before the
        work it builds on has landed."""
        for text in ("- [pending] `b.md` — thing (after `a.md` and `c.md`)", "- [pending] `d.md` — thing (after a.md)"):
            with self.subTest(text=text):
                parsed, problems = pq.parse_index(index(text))
                self.assertEqual(parsed.entries, [])
                self.assertEqual(len(problems), 1)
                self.assertIn("malformed (after", problems[0])


# --- Invariants ------------------------------------------------------------------------------------------------------


def snapshot(files: dict[str, str]) -> pq.Snapshot:
    tokens = {path: hashlib.sha1(content.encode()).hexdigest() for path, content in files.items()}
    return pq.Snapshot(files=tokens, read=files.__getitem__)


class InvariantTest(QueueTestCase):
    def test_a_consistent_queue_has_no_violations(self):
        files = {
            pq.INDEX_PATH: index(line("pending", "a"), line("complete", "b", deps=("done",))),
            pq.REPORTS_PATH: reports(landed("done")),
            pq.plan_path("a"): plan(),
            pq.plan_path("b"): plan(),
            pq.plan_path("done"): plan(),
            pq.report_path("b"): "# Report\n",
            pq.report_path("done"): "# Report\n",
        }
        self.assertEqual(pq.violations(snapshot(files)), [])

    def test_each_invariant_fires(self):
        """Each state-to-artifact rule from plans/AGENTS.md is enforced: these are what executors trust without
        re-reading every file."""
        files = {
            pq.INDEX_PATH: index(
                line("pending", "a"),
                line("blocked", "b"),
                line("complete", "c"),
                line("pending", "d", deps=("d",)),
                line("pending", "e", deps=("f",)),
                line("pending", "f", deps=("e",)),
                line("pending", "a"),
                line("pending", "missing"),
            ),
            pq.plan_path("a"): plan() + "\n## Blocked\n\nWhy.\n",
            pq.plan_path("b"): plan(),
            pq.plan_path("c"): plan(),
            pq.plan_path("d"): plan(),
            pq.plan_path("e"): plan(),
            pq.plan_path("f"): plan(),
            pq.plan_path("orphan"): plan(),
            pq.report_path("nobody"): "# Report\n",
            f"{pq.QUEUE_DIR}/notes.txt": "x",
        }
        found = "\n".join(pq.violations(snapshot(files)))
        for expected in (
            "a: has a ## Blocked section but is [pending]",
            "b: [blocked] needs exactly one ## Blocked section, found 0",
            "c: [complete] needs plans/reports/c.report.md",
            "d: depends on itself",
            "dependency cycle",
            "a: listed more than once",
            "missing: listed, but plans/queue/missing.md does not exist",
            "plans/queue/orphan.md: plan file without a line in INDEX.md or REPORTS.md",
            "plans/reports/nobody.report.md: report for a plan that is not listed",
            "plans/queue/notes.txt: unexpected file",
        ):
            self.assertIn(expected, found)

    def test_landed_plan_invariants_fire(self):
        """A landed plan keeps its plan file and report until the maintainer approves it, is never also in the queue,
        and never carries a Blocked section, which nothing could ever answer."""
        files = {
            pq.INDEX_PATH: index(line("pending", "a")),
            pq.REPORTS_PATH: reports(landed("a"), landed("b"), landed("c"), landed("d"), landed("d")),
            pq.plan_path("a"): plan(),
            pq.plan_path("b"): plan() + "\n## Blocked\n\nWhy.\n",
            pq.report_path("b"): "# R\n",
            pq.report_path("c"): "# R\n",
            pq.plan_path("d"): plan(),
            pq.report_path("d"): "# R\n",
        }
        found = "\n".join(pq.violations(snapshot(files)))
        for expected in (
            "a: listed in both INDEX.md and REPORTS.md",
            "a: landed, but plans/reports/a.report.md does not exist",
            "b: has a ## Blocked section but has landed",
            "c: landed, but plans/queue/c.md does not exist",
            "d: listed more than once in REPORTS.md",
        ):
            self.assertIn(expected, found)

    def test_base_rules_refuse_what_a_planning_pr_must_not_change(self):
        """A planning PR that reverts a claim, drops a line, edits a claimed plan, or touches a report is refused.

        This is the guard against a planning agent resolving a textual conflict by taking its own side and silently
        undoing a claim, which would let a second executor build the same plan.
        """
        base = {
            pq.INDEX_PATH: index(line("in-flight 0a1b2c", "a"), line("pending", "b"), line("complete", "c")),
            pq.REPORTS_PATH: reports(landed("l")),
            pq.plan_path("a"): plan(),
            pq.plan_path("b"): plan(),
            pq.plan_path("c"): plan(),
            pq.plan_path("l"): plan(),
            pq.report_path("c"): "# Report\n",
            pq.report_path("l"): "# Report\n",
        }
        bad = dict(base)
        bad[pq.INDEX_PATH] = index(line("pending", "a"), line("blocked", "new"))
        bad[pq.REPORTS_PATH] = reports()
        bad[pq.plan_path("a")] = plan("Revised")
        bad[pq.plan_path("l")] = plan("Revised")
        bad[pq.report_path("c")] = "# Edited\n"
        found = "\n".join(pq.base_violations(snapshot(base), snapshot(bad)))
        for expected in (
            "a: state changed from [in-flight 0a1b2c]",
            "b: line removed",
            "c: line removed",
            "new: new line must be [pending]",
            "a: plan file changed while [in-flight] on main",
            "plans/reports/c.report.md: reports are written only by the queue script",
            "plans/REPORTS.md: reports are written only by the queue script",
            "l: plan file changed after it landed",
        ):
            self.assertIn(expected, found)

    def test_base_rules_keep_holds_with_the_script(self):
        """A planning PR may put a new plan on hold, but holding or unholding a plan already on main is the script's.

        Planning a plan as held is the point of the held state: the maintainer plans now and decides later when it
        runs. Flipping an existing line in a PR is refused because a conflict resolved by taking the PR's stale side
        would silently undo a hold or an unhold that landed on main in the meantime.
        """
        base = {
            pq.INDEX_PATH: index(line("pending", "a"), line("held", "b")),
            pq.plan_path("a"): plan(),
            pq.plan_path("b"): plan(),
        }
        flipped = dict(base)
        flipped[pq.INDEX_PATH] = index(line("held", "a"), line("pending", "b"))
        found = "\n".join(pq.base_violations(snapshot(base), snapshot(flipped)))
        self.assertIn("a: state changed from [pending]", found)
        self.assertIn("b: state changed from [held]", found)

        good = dict(base)
        good[pq.INDEX_PATH] = index(line("pending", "a"), line("held", "b", "reworded"), line("held", "new"))
        good[pq.plan_path("b")] = plan("Revised while held")
        good[pq.plan_path("new")] = plan()
        self.assertEqual(pq.base_violations(snapshot(base), snapshot(good)), [])

    def test_base_rules_allow_ordinary_planning(self):
        """New pending plans, reordering, summary edits and revising a pending plan are what planning PRs do."""
        base = {
            pq.INDEX_PATH: index(line("in-flight 0a1b2c", "a"), line("pending", "b")),
            pq.plan_path("a"): plan(),
            pq.plan_path("b"): plan(),
        }
        good = dict(base)
        good[pq.INDEX_PATH] = index(
            line("pending", "b", "reworded"), line("in-flight 0a1b2c", "a"), line("pending", "new", deps=("a",))
        )
        good[pq.plan_path("b")] = plan("Revised")
        good[pq.plan_path("new")] = plan()
        self.assertEqual(pq.base_violations(snapshot(base), snapshot(good)), [])

    def test_local_check_reads_a_checkout(self):
        """`check` without a ref validates the working copy, which is what a planning PR runs before it lands."""
        root = self.scratch / "checkout"
        (root / pq.QUEUE_DIR).mkdir(parents=True)
        (root / pq.INDEX_PATH).write_text(index(line("pending", "a")), encoding="utf-8")
        (root / pq.plan_path("a")).write_text(plan(), encoding="utf-8")
        with redirect_stdout(io.StringIO()):
            self.assertEqual(pq.main(["check", "--tree", str(root)]), pq.EXIT_OK)
        (root / pq.plan_path("b")).write_text(plan(), encoding="utf-8")
        out = io.StringIO()
        with redirect_stdout(out):
            self.assertEqual(pq.main(["check", "--tree", str(root)]), pq.EXIT_VIOLATIONS)
        self.assertIn("plan file without a line in INDEX.md or REPORTS.md", out.getvalue())


# --- Transitions -----------------------------------------------------------------------------------------------------


class TransitionTest(QueueTestCase):
    def test_full_lifecycle(self):
        """A plan goes pending, in flight, blocked, answered, in flight again, complete, landing, landed; a follow-up
        sends it back for a second round, which lands again and is approved, with every artifact the state table
        requires along the way. Landing alone is what lets the dependent plan start."""
        h = self.harness(index(line("pending", "a"), line("pending", "b", deps=("a",))), a=plan(), b=plan())
        self.assertEqual(h.run("claim", "a", "--claim", "0a1b2c")[0], 0)
        self.assertEqual(h.state("a"), "in-flight 0a1b2c")

        question = h.text_file("q.md", "Which way?\n\n### Options\n\nLeft or right.\n")
        self.assertEqual(h.run("block", "a", "--claim", "0a1b2c", "--question", question)[0], 0)
        self.assertEqual(h.state("a"), "blocked")
        self.assertEqual(len(pq.blocked_sections(h.fake.files()[pq.plan_path("a")])), 1)

        answer = h.text_file("a.md", "Go left.\n")
        self.assertEqual(h.run("answer", "a", "--decision", answer)[0], 0)
        text = h.fake.files()[pq.plan_path("a")]
        self.assertEqual(pq.blocked_sections(text), [])
        self.assertIn("## Decisions", text)
        self.assertIn("> Which way?", text)
        self.assertIn("Go left.", text)
        self.assertEqual(h.state("a"), "pending")

        self.assertEqual(h.run("claim", "a", "--claim", "dddddd")[0], 0)
        report = h.text_file("r.md", "# Report\n\nDone.\n")
        self.assertEqual(h.run("deliver", "a", "--claim", "dddddd", "--report", report)[0], 0)
        self.assertEqual(h.state("a"), "complete")
        self.assertIn(pq.report_path("a"), h.fake.files())

        self.assertEqual(h.run("start-landing", "a", "--claim", "111111")[0], 0)
        self.assertEqual(h.state("a"), "landing 111111")
        h.fake.closed[5] = {"ref": "plan/a/01-thing", "merged": True}
        notes = h.text_file("n.md", "Landed alone; ran the unit tests again after the rebase.\n")
        self.assertEqual(h.run("landed", "a", "--claim", "111111", "--merged", "5", "--notes", notes)[0], 0)
        self.assertEqual(h.state("a"), "gone")
        files = h.fake.files()
        self.assertEqual(files[pq.REPORTS_PATH], reports(landed("a", (5,), date=h.today)))
        self.assertTrue(
            files[pq.report_path("a")].endswith(
                "### Landing\n\nLanded alone; ran the unit tests again after the rebase.\n"
            )
        )
        self.assertIn(pq.plan_path("a"), files)
        # Taking the landed plan out of the queue is what satisfies its dependent; review has not happened yet.
        self.assertEqual(h.run("claim", "b", "--claim", "222222")[0], 0)

        follow = h.text_file("f.md", "Also handle the empty case.\n")
        self.assertEqual(h.run("follow-up", "a", "--decision", follow)[0], 0)
        self.assertEqual(h.state("a"), "pending")
        parsed, _ = pq.parse_index(h.fake.files()[pq.INDEX_PATH])
        self.assertEqual([e.slug for e in parsed.entries], ["a", "b"])
        self.assertEqual(parsed.find("a").summary, "does a thing")
        self.assertEqual(pq.parse_reports(h.fake.files()[pq.REPORTS_PATH])[0].entries, [])
        text = h.fake.files()[pq.plan_path("a")]
        self.assertEqual(text.count("## Decisions"), 1)
        self.assertLess(text.index("Go left."), text.index("Also handle the empty case."))

        self.assertEqual(h.run("claim", "a", "--claim", "eeeeee")[0], 0)
        self.assertEqual(h.run("deliver", "a", "--claim", "eeeeee", "--report", report)[0], 0)
        self.assertEqual(h.run("start-landing", "a", "--claim", "333333")[0], 0)
        h.fake.closed[6] = {"ref": "plan/a/02-empty", "merged": True}
        self.assertEqual(h.run("landed", "a", "--claim", "333333", "--merged", "6", "--notes", notes)[0], 0)
        self.assertEqual(h.run("approve", "a")[0], 0)
        files = h.fake.files()
        self.assertNotIn(pq.plan_path("a"), files)
        self.assertNotIn(pq.report_path("a"), files)
        self.assertEqual(files[pq.REPORTS_PATH], reports())

    def test_a_held_plan_is_never_claimed_until_unheld(self):
        """Holding is how the maintainer plans work without scheduling it: no executor may claim a held plan, and the
        plans that run after it keep waiting, because its work is not on main. Unholding makes it an ordinary pending
        plan again, in the same place in the queue, and `history` lists both commits so a review can see who held it
        when."""
        h = self.harness(
            index(line("pending", "a"), line("pending", "b", deps=("a",)), line("pending", "c")),
            a=plan(),
            b=plan(),
            c=plan(),
        )
        self.assertEqual(h.run("hold", "a")[0], 0)
        self.assertEqual(h.state("a"), "held")
        self.assertEqual(h.fake.commits[h.fake.refs["main"]]["message"], "chore(plans): hold a\n")
        self.assertEqual(h.run("claim", "a", "--claim", "0a1b2c")[0], pq.EXIT_PRECONDITION)
        self.assertEqual(h.run("claim", "b", "--claim", "0a1b2c")[0], pq.EXIT_PRECONDITION)
        self.assertEqual(h.run("hold", "a")[0], pq.EXIT_PRECONDITION)

        self.assertEqual(h.run("unhold", "a")[0], 0)
        self.assertEqual(h.fake.commits[h.fake.refs["main"]]["message"], "chore(plans): unhold a\n")
        parsed, _ = pq.parse_index(h.fake.files()[pq.INDEX_PATH])
        states = [(e.slug, e.state) for e in parsed.entries]
        self.assertEqual(states, [("a", "pending"), ("b", "pending"), ("c", "pending")])
        self.assertEqual(h.run("unhold", "a")[0], pq.EXIT_PRECONDITION)
        self.assertEqual(h.run("claim", "a", "--claim", "0a1b2c")[0], 0)

    def test_only_a_pending_plan_can_be_held(self):
        """A claimed plan has a holder still building it, a blocked one waits on the maintainer's answer, and a
        complete one is finished work; holding any of them would strand that work or its holder."""
        h = self.harness(
            index(
                line("in-flight 0a1b2c", "f"),
                line("blocked", "b"),
                line("complete", "c"),
                line("landing 3d4e5f", "l"),
            ),
            f=plan(),
            b=plan() + "\n## Blocked\n\nWhy?\n",
            c=plan(),
            l=plan(),
        )
        h.fake.land("main", {pq.report_path("c"): "# C\n", pq.report_path("l"): "# L\n"})
        for slug in ("f", "b", "c", "l", "nope"):
            with self.subTest(slug=slug):
                self.assertEqual(h.run("hold", slug)[0], pq.EXIT_PRECONDITION)
                self.assertEqual(h.run("unhold", slug)[0], pq.EXIT_PRECONDITION)

    def test_release_and_answer_can_put_a_plan_straight_on_hold(self):
        """Releasing or answering and then holding would publish the plan as pending in between, and an idle executor
        could claim it before the hold landed. `--hold` makes it one commit. A landing cannot be put on hold: its work
        is finished, and only the monitor lands it."""
        h = self.harness(
            index(line("in-flight 0a1b2c", "f"), line("blocked", "b"), line("landing 3d4e5f", "l")),
            f=plan(),
            b=plan() + "\n## Blocked\n\nBlocked on 2026-11-01 (claim 0a1b2c).\n\nWhich way?\n",
            l=plan(),
        )
        h.fake.land("main", {pq.report_path("l"): "# L\n"})
        self.assertEqual(h.run("release", "f", "--hold")[0], 0)
        self.assertEqual(h.state("f"), "held")
        self.assertIn("put the plan on hold", h.fake.commits[h.fake.refs["main"]]["message"])
        self.assertEqual(h.run("release", "l", "--hold")[0], pq.EXIT_PRECONDITION)
        self.assertEqual(h.state("l"), "landing 3d4e5f")

        decision = h.text_file("d.md", "Go left, but not yet.\n")
        self.assertEqual(h.run("answer", "b", "--decision", decision, "--hold")[0], 0)
        self.assertEqual(h.state("b"), "held")
        text = h.fake.files()[pq.plan_path("b")]
        self.assertEqual(pq.blocked_sections(text), [])
        self.assertIn("Go left, but not yet.", text)

    def test_a_follow_up_can_go_straight_on_hold(self):
        """A follow-up the maintainer wants parked must not be pending even for a moment, or an idle executor could
        claim it before a separate `hold` landed. Found in review. It still goes to the top of the queue, so that
        unholding it later gives it the precedence a follow-up has."""
        h = self.harness(index(line("pending", "b")), a=plan(), b=plan())
        h.fake.land("main", {pq.report_path("a"): "# R\n", pq.REPORTS_PATH: reports(landed("a"))})
        self.assertEqual(h.run("follow-up", "a", "--decision", h.text_file("d.md", "More.\n"), "--hold")[0], 0)
        parsed, _ = pq.parse_index(h.fake.files()[pq.INDEX_PATH])
        self.assertEqual([(e.slug, e.state) for e in parsed.entries], [("a", "held"), ("b", "pending")])
        self.assertEqual(h.run("claim", "a", "--claim", "0a1b2c")[0], pq.EXIT_PRECONDITION)

    def test_a_held_plan_can_be_abandoned(self):
        """A plan put on hold may turn out not to be wanted at all; abandoning it must not require scheduling it first.
        Its dependents are settled the same way as for any abandoned plan."""
        h = self.harness(index(line("held", "a"), line("pending", "b", deps=("a",))), a=plan(), b=plan())
        self.assertEqual(h.run("abandon", "a", "--dependents", "drop-dep")[0], 0)
        self.assertEqual(h.state("a"), "gone")
        self.assertEqual(pq.parse_index(h.fake.files()[pq.INDEX_PATH])[0].find("b").deps, [])

    def test_a_held_dependent_of_an_abandoned_plan_keeps_its_hold(self):
        """A held plan that ran after an abandoned one must face the question of what to do without that work, and
        must not lose its hold over it. Found in review: the first version refused `--dependents block` outright, so
        the maintainer could only drop the dependency or unhold the plan. The landing monitor answers most blocks on
        the maintainer's behalf, so the answer itself must send the plan back on hold rather than to an executor;
        `drop-dep` keeps it held as it was."""
        h = self.harness(
            index(line("pending", "a"), line("held", "b", deps=("a",)), line("pending", "c", deps=("a",))),
            a=plan(),
            b=plan(),
            c=plan(),
        )
        self.assertEqual(h.run("abandon", "a", "--dependents", "block")[0], 0)
        self.assertEqual((h.state("b"), h.state("c")), ("blocked", "blocked"))
        self.assertIn(pq.HELD_BLOCK_PREFIX, h.fake.files()[pq.plan_path("b")])
        self.assertNotIn(pq.HELD_BLOCK_PREFIX, h.fake.files()[pq.plan_path("c")])
        decision = h.text_file("d.md", "Proceed without it.\n")
        self.assertEqual(h.run("answer", "b", "--decision", decision)[0], 0)
        self.assertEqual(h.run("answer", "c", "--decision", decision)[0], 0)
        self.assertEqual((h.state("b"), h.state("c")), ("held", "pending"))

        h = self.harness(index(line("pending", "a"), line("held", "b", deps=("a",))), a=plan(), b=plan())
        self.assertEqual(h.run("abandon", "a", "--dependents", "drop-dep")[0], 0)
        self.assertEqual(h.state("b"), "held")
        self.assertEqual(pq.parse_index(h.fake.files()[pq.INDEX_PATH])[0].find("b").deps, [])

    def test_commit_messages_are_the_fixed_templates(self):
        """Bookkeeping commits skip PR review and the commit-message review, so their wording is pinned here."""
        h = self.harness(index(line("pending", "a")), a=plan())
        h.run("claim", "a", "--claim", "0a1b2c")
        self.assertEqual(h.fake.commits[h.fake.refs["main"]]["message"], "chore(plans): claim a\n\nClaim 0a1b2c.\n")

    def test_illegal_transitions_exit_10(self):
        """Every verb refuses a plan in the wrong state, so a stale caller can never move a plan it does not hold."""
        h = self.harness(
            index(
                line("pending", "p"),
                line("in-flight 0a1b2c", "f"),
                line("complete", "c"),
                line("landing 3d4e5f", "l"),
            ),
            p=plan(),
            f=plan(),
            c=plan(),
            l=plan(),
            d=plan(),
        )
        h.fake.land(
            "main",
            {
                pq.report_path("c"): "# C\n",
                pq.report_path("l"): "# L\n",
                pq.report_path("d"): "# D\n",
                pq.REPORTS_PATH: reports(landed("d")),
            },
        )
        text = h.text_file("t.md", "text\n")
        for argv in (
            ("claim", "f", "--claim", "aaaaaa"),
            ("claim", "c", "--claim", "aaaaaa"),
            ("claim", "d", "--claim", "aaaaaa"),
            ("unclaim", "p", "--claim", "aaaaaa"),
            ("unclaim", "l", "--claim", "3d4e5f"),
            ("block", "p", "--claim", "aaaaaa", "--question", text),
            ("deliver", "c", "--claim", "aaaaaa", "--report", text),
            ("start-landing", "f", "--claim", "aaaaaa"),
            ("start-landing", "l", "--claim", "aaaaaa"),
            ("stop-landing", "c", "--claim", "aaaaaa"),
            ("landed", "c", "--claim", "aaaaaa", "--merged", "1", "--notes", text),
            ("release", "p"),
            ("release", "c"),
            ("answer", "p", "--decision", text),
            ("follow-up", "c", "--decision", text),
            ("approve", "c"),
            ("approve", "p"),
            ("abandon", "f"),
            ("abandon", "l"),
            ("abandon", "d"),
            ("claim", "nope", "--claim", "aaaaaa"),
            ("approve", "nope"),
        ):
            with self.subTest(argv=argv):
                self.assertEqual(h.run(*argv)[0], pq.EXIT_PRECONDITION)

    def test_another_claim_id_cannot_act_on_a_claim(self):
        """Claim holders prove ownership by claim id; a released executor's or monitor's late call is refused."""
        h = self.harness(index(line("in-flight 0a1b2c", "a"), line("landing 3d4e5f", "b")), a=plan(), b=plan())
        h.fake.land("main", {pq.report_path("b"): "# R\n"})
        h.fake.closed[1] = {"ref": "plan/b/01-x", "merged": True}
        text = h.text_file("t.md", "text\n")
        for argv in (
            ("unclaim", "a", "--claim", "ffffff"),
            ("block", "a", "--claim", "ffffff", "--question", text),
            ("deliver", "a", "--claim", "ffffff", "--report", text),
            ("block", "b", "--claim", "ffffff", "--question", text),
            ("stop-landing", "b", "--claim", "ffffff"),
            ("landed", "b", "--claim", "ffffff", "--merged", "1", "--notes", text),
        ):
            with self.subTest(argv=argv):
                code, _, err = h.run(*argv)
                self.assertEqual(code, pq.EXIT_PRECONDITION)
                self.assertIn("carries claim", err)
        self.assertEqual(h.run("unclaim", "a", "--claim", "0a1b2c")[0], 0)
        self.assertEqual(h.state("a"), "pending")
        self.assertEqual(h.run("stop-landing", "b", "--claim", "3d4e5f")[0], 0)
        self.assertEqual(h.state("b"), "complete")

    def test_a_landing_can_block(self):
        """A landing that needs a design decision blocks the plan with a question, as an executor would; the plan's
        report stays, since the answer sends it back to an executor that will deliver a new one."""
        h = self.harness(index(line("landing 3d4e5f", "a")), a=plan())
        h.fake.land("main", {pq.report_path("a"): "# R\n"})
        question = h.text_file("q.md", "The rebase conflicts with the new resume path.\n")
        self.assertEqual(h.run("block", "a", "--claim", "3d4e5f", "--question", question)[0], 0)
        self.assertEqual(h.state("a"), "blocked")
        self.assertIn("Blocked while landing on", h.fake.files()[pq.plan_path("a")])
        self.assertIn(pq.report_path("a"), h.fake.files())

    def test_release_returns_each_claim_to_where_it_came_from(self):
        """A stuck executor's plan goes back to pending; a stuck monitor's goes back to complete, because its work is
        finished and only the landing needs redoing."""
        h = self.harness(index(line("in-flight 0a1b2c", "a"), line("landing 3d4e5f", "b")), a=plan(), b=plan())
        h.fake.land("main", {pq.report_path("b"): "# R\n"})
        self.assertEqual(h.run("release", "a")[0], 0)
        self.assertEqual(h.run("release", "b")[0], 0)
        self.assertEqual((h.state("a"), h.state("b")), ("pending", "complete"))

    def test_claim_refuses_an_unlanded_dependency(self):
        """A dependency is satisfied only once its line is gone; a complete or landing, unlanded one does not count."""
        for state in ("complete", "landing 3d4e5f"):
            with self.subTest(state=state):
                h = self.harness(index(line(state, "a"), line("pending", "b", deps=("a",))), a=plan(), b=plan())
                h.fake.land("main", {pq.report_path("a"): "# R\n"})
                code, _, err = h.run("claim", "b", "--claim", "0a1b2c")
                self.assertEqual(code, pq.EXIT_PRECONDITION)
                self.assertIn("waits on a", err)

    def test_landed_and_abandon_refuse_while_plan_prs_are_open(self):
        """Recording a landing or abandoning a plan whose PRs are still open would lose track of unlanded work. A PR
        of a plan whose slug merely starts the same way (`ab` against `a`) does not count."""
        h = self.harness(index(line("landing 3d4e5f", "a"), line("complete", "c")), a=plan(), c=plan())
        h.fake.land("main", {pq.report_path("a"): "# R\n", pq.report_path("c"): "# R\n"})
        notes = h.text_file("n.md", "Landed.\n")
        h.fake.closed[6] = {"ref": "plan/a/01-thing", "merged": True}
        h.fake.pulls = [
            {"number": 7, "ref": "plan/a/02-more"},
            {"number": 8, "ref": "plan/ab/01-other"},
            {"number": 9, "ref": "plan/c/01-x"},
        ]
        code, _, err = h.run("landed", "a", "--claim", "3d4e5f", "--merged", "6", "--notes", notes)
        self.assertEqual(code, pq.EXIT_PRECONDITION)
        self.assertIn("#7", err)
        self.assertNotIn("#8", err)
        self.assertEqual(h.run("abandon", "c")[0], pq.EXIT_PRECONDITION)
        h.fake.pulls = [{"number": 8, "ref": "plan/ab/01-other"}]
        self.assertEqual(h.run("landed", "a", "--claim", "3d4e5f", "--merged", "6", "--notes", notes)[0], 0)
        self.assertEqual(h.run("abandon", "c")[0], 0)
        self.assertNotIn(pq.report_path("c"), h.fake.files())

    def test_prs_from_forks_are_not_plan_work(self):
        """A fork's PR can name its branch `plan/<slug>/...`, but it is not the plan's work. Counted, it would show
        executors a stranger's commits as unlanded work to build on, and block `landed` and `abandon` until someone
        closed it. Specified: status lists and names as merged only PRs whose head branch lives in the repository they
        target; an open fork PR blocks neither `landed` nor `abandon`; a merged fork PR cannot be named as landed."""
        h = self.harness(index(line("landing 3d4e5f", "a"), line("complete", "c")), a=plan(), c=plan())
        h.fake.land("main", {pq.report_path("a"): "# R\n", pq.report_path("c"): "# R\n"})
        h.fake.closed[5] = {"ref": "plan/a/00-early", "merged": True, "repo": "stranger/name"}
        h.fake.closed[6] = {"ref": "plan/a/01-thing", "merged": True}
        h.fake.closed[7] = {"ref": "plan/c/01-x", "merged": True, "repo": "stranger/name"}
        h.fake.pulls = [
            {"number": 8, "ref": "plan/a/02-more", "repo": "stranger/name"},
            {"number": 9, "ref": "plan/c/02-y", "repo": None},
        ]
        data = pq.status(h.fake, "main")
        by_slug = {p["slug"]: p for p in data["plans"]}
        self.assertEqual(by_slug["a"]["open_prs"], [])
        self.assertIn("landing, no open PRs, merged 6: finish with landed --merged", by_slug["a"]["flags"])
        self.assertTrue(any("none found merged" in f for f in by_slug["c"]["flags"]))
        notes = h.text_file("n.md", "Landed.\n")
        base = ("landed", "a", "--claim", "3d4e5f", "--notes", notes, "--merged")
        code, _, err = h.run(*base, "6,5")
        self.assertEqual(code, pq.EXIT_USAGE)
        self.assertIn("#5 is not one of a's PRs", err)
        self.assertEqual(h.run(*base, "6")[0], 0)
        self.assertEqual(h.run("abandon", "c")[0], 0)

    def test_landed_requires_a_merged_pr_of_this_plan(self):
        """`landed` records the plan's work as on main, so "no open PRs" is not enough: PRs the maintainer closed
        unmerged look the same. The caller names the PRs that landed and each is verified."""
        h = self.harness(index(line("landing 3d4e5f", "a")), a=plan())
        h.fake.land("main", {pq.report_path("a"): "# R\n"})
        notes = h.text_file("n.md", "Landed.\n")
        h.fake.closed[6] = {"ref": "plan/a/01-thing", "merged": False}
        h.fake.closed[9] = {"ref": "plan/other/01-x", "merged": True}
        base = ("landed", "a", "--claim", "3d4e5f", "--notes", notes, "--merged")
        self.assertEqual(h.run(*base, "6")[0], pq.EXIT_PRECONDITION)
        self.assertEqual(h.run(*base, "9")[0], pq.EXIT_USAGE)
        self.assertEqual(h.run(*base, "")[0], pq.EXIT_USAGE)
        self.assertEqual(h.state("a"), "landing 3d4e5f")
        h.fake.closed[6]["merged"] = True
        self.assertEqual(h.run(*base, "#6")[0], 0)

    def test_landing_notes_are_checked_like_spliced_text(self):
        """The notes land under the report's `### Landing` heading on main without review, so a `##` or `###` heading
        (either would end or split that section) and local paths are refused, while `####` is fine."""
        h = self.harness(index(line("landing 3d4e5f", "a")), a=plan())
        h.fake.land("main", {pq.report_path("a"): "# R\n"})
        h.fake.closed[6] = {"ref": "plan/a/01-thing", "merged": True}
        for body in ("Fine.\n\n## Checks\n\nAll.\n", "Fine.\n\n### Checks\n\nAll.\n", "Built in /tmp/x\n"):
            with self.subTest(body=body):
                notes = h.text_file("n.md", body)
                code = h.run("landed", "a", "--claim", "3d4e5f", "--merged", "6", "--notes", notes)[0]
                self.assertEqual(code, pq.EXIT_USAGE)
        notes = h.text_file("n.md", "Fine.\n\n#### Checks\n\nAll.\n")
        self.assertEqual(h.run("landed", "a", "--claim", "3d4e5f", "--merged", "6", "--notes", notes)[0], 0)

    def test_abandon_settles_dependents_explicitly(self):
        """Abandoning must not silently satisfy a dependent's `(after ...)`: the caller says block or drop-dep."""
        h = self.harness(
            index(line("pending", "a"), line("pending", "b", deps=("a",)), line("pending", "c", deps=("a", "z"))),
            a=plan(),
            b=plan(),
            c=plan(),
        )
        self.assertEqual(h.run("abandon", "a")[0], pq.EXIT_USAGE)
        self.assertEqual(h.run("abandon", "a", "--dependents", "block")[0], 0)
        self.assertEqual(h.state("b"), "blocked")
        self.assertIn("was abandoned", h.fake.files()[pq.plan_path("b")])
        parsed, _ = pq.parse_index(h.fake.files()[pq.INDEX_PATH])
        self.assertEqual(parsed.find("c").deps, ["z"])

        h = self.harness(index(line("pending", "a"), line("pending", "b", deps=("a",))), a=plan(), b=plan())
        self.assertEqual(h.run("abandon", "a", "--dependents", "drop-dep")[0], 0)
        self.assertEqual(h.state("b"), "pending")
        self.assertEqual(pq.parse_index(h.fake.files()[pq.INDEX_PATH])[0].find("b").deps, [])

    def test_spliced_text_rejects_high_headings_and_local_details(self):
        """A `##` heading would split the Blocked section; a home path or temp path must not reach the public main."""
        h = self.harness(index(line("in-flight 0a1b2c", "a")), a=plan())
        for body in ("Why?\n\n## Options\n\nA.\n", "See /home/someone/log.md\n", "Ran in /tmp/x\n"):
            with self.subTest(body=body):
                question = h.text_file("q.md", body)
                self.assertEqual(h.run("block", "a", "--claim", "0a1b2c", "--question", question)[0], pq.EXIT_USAGE)
        fenced = h.text_file("q.md", "Why?\n\n```md\n## Not a heading\n```\n")
        self.assertEqual(h.run("block", "a", "--claim", "0a1b2c", "--question", fenced)[0], 0)
        self.assertEqual(len(pq.blocked_sections(h.fake.files()[pq.plan_path("a")])), 1)

    def test_fences_follow_commonmark_closing_rules(self):
        """A quoted inner fence or an info-string line must not end a fence, or a `##` line inside quoted Markdown
        would be taken for a section heading of the plan file."""
        text = "intro\n\n````markdown\n```bash\n## not a heading\n```\n````\n\n## Real\n\nbody\n"
        self.assertEqual([heading for heading, _, _ in pq._section_spans(text)], ["Real"])
        self.assertEqual(pq.splice_problems("````md\n```bash\n## x\n```\n````\n"), [])

    def test_heading_spellings_cannot_strand_a_blocked_question(self):
        """Refuse formatter-normalized sibling headings before a block can lose its suffix.

        Deeper headings and fenced examples still round-trip through block
        and answer, so the guard cannot solve corruption by refusing Markdown.
        """
        h = self.harness(index(line("in-flight 0a1b2c", "a")), a=plan())
        original = h.fake.files()[pq.plan_path("a")]
        for heading in (" ## Options", "   #\tOptions", "##", "Options\n---", "Options\n  ==="):
            with self.subTest(heading=heading):
                question = h.text_file("q.md", f"Why?\n\n{heading}\n\nKeep this suffix.\n")
                self.assertEqual(h.run("block", "a", "--claim", "0a1b2c", "--question", question)[0], pq.EXIT_USAGE)
                self.assertEqual(h.fake.files()[pq.plan_path("a")], original)
                self.assertEqual(h.state("a"), "in-flight 0a1b2c")
        body = "Why?\n\n### Options\n\n```md\n  ## Example\nOptions\n---\n```\n\nKeep this suffix.\n"
        question = h.text_file("q.md", body)
        self.assertEqual(h.run("block", "a", "--claim", "0a1b2c", "--question", question)[0], 0)
        decision = h.text_file("d.md", "Keep the existing choice.\n")
        self.assertEqual(h.run("answer", "a", "--decision", decision)[0], 0)
        archived = h.fake.files()[pq.plan_path("a")]
        self.assertEqual(pq.blocked_sections(archived), [])
        self.assertIn("> Keep this suffix.", archived)
        self.assertEqual(pq.splice_problems("Paragraph.\n\n---\n"), [])

    def test_unclosed_fence_is_refused_in_spliced_text(self):
        """An unclosed fence in a decision would hide the next `## Blocked` heading, so the next block would fail."""
        h = self.harness(index(line("blocked", "a")), a=plan() + "\n## Blocked\n\nWhy?\n")
        decision = h.text_file("d.md", "Go left.\n\n```sh\nmake\n")
        self.assertEqual(h.run("answer", "a", "--decision", decision)[0], pq.EXIT_USAGE)
        self.assertEqual(h.state("a"), "blocked")

    def test_hostname_is_matched_as_a_word(self):
        """The host name check must catch the name itself without refusing every word that merely contains it."""
        self.assertTrue(pq.hygiene_problems("built on buildbox today", ["buildbox"]))
        self.assertFalse(pq.hygiene_problems("buildboxes are fine", ["buildbox"]))

    def test_removing_a_line_keeps_stray_lines_in_place_and_unblocked(self):
        """Removing a line shifts the line numbers in every parse problem below it. Those must still count as the
        same, already-present problems, or one malformed line would stop every landing; and the stray line must stay
        between the neighbors it had."""
        h = self.harness(
            index(line("landing 3d4e5f", "a"), line("pending", "b"), "stray mid", line("pending", "c"), "stray end"),
            a=plan(),
            b=plan(),
            c=plan(),
        )
        h.fake.land("main", {pq.report_path("a"): "# R\n"})
        h.fake.closed[1] = {"ref": "plan/a/01-x", "merged": True}
        notes = h.text_file("n.md", "Landed.\n")
        code, _, err = h.run("landed", "a", "--claim", "3d4e5f", "--merged", "1", "--notes", notes)
        self.assertEqual(code, 0, err)
        self.assertEqual(
            h.fake.files()[pq.INDEX_PATH],
            index(line("pending", "b"), "stray mid", line("pending", "c"), "stray end"),
        )

    def test_a_follow_up_does_not_hold_back_dependents(self):
        """A plan that waits on another waited for its work to reach main. A follow-up puts that other plan back in
        the queue, but its first round is still on main, so the maintainer chose to let dependents proceed rather than
        wait for the follow-up to land too. Other dependencies are kept."""
        h = self.harness(
            index(line("pending", "y", deps=("x", "z")), line("pending", "z")), x=plan(), y=plan(), z=plan()
        )
        h.fake.land("main", {pq.report_path("x"): "# R\n", pq.REPORTS_PATH: reports(landed("x"))})
        self.assertEqual(h.run("follow-up", "x", "--decision", h.text_file("d.md", "More.\n"))[0], 0)
        parsed, _ = pq.parse_index(h.fake.files()[pq.INDEX_PATH])
        self.assertEqual([e.slug for e in parsed.entries], ["x", "y", "z"])
        self.assertEqual(parsed.find("y").deps, ["z"])

    def test_review_verbs_leave_index_untouched(self):
        """Approving a landed plan changes REPORTS.md and deletes the plan's files, nothing else. Rewriting INDEX.md
        would put every review commit in textual conflict with whatever planning PR is open."""
        h = self.harness(index(line("pending", "b"), "", line("pending", "c")), a=plan(), b=plan(), c=plan())
        h.fake.land("main", {pq.report_path("a"): "# R\n", pq.REPORTS_PATH: reports(landed("a"))})
        before = h.fake.files()[pq.INDEX_PATH]
        self.assertEqual(h.run("approve", "a")[0], 0)
        self.assertEqual(h.fake.files()[pq.INDEX_PATH], before)

    def test_existing_violations_warn_but_new_ones_refuse(self):
        """One malformed line merged by a planning PR must not stop every executor from blocking or delivering."""
        h = self.harness(index("stray first", line("pending", "a"), "stray line", "another"), a=plan())
        code, _, err = h.run("claim", "a", "--claim", "0a1b2c")
        self.assertEqual(code, 0)
        self.assertIn("warning: already on main", err)
        # The malformed lines stay where they were rather than being dropped by the rewrite.
        self.assertEqual(
            h.fake.files()[pq.INDEX_PATH],
            index("stray first", line("in-flight 0a1b2c", "a"), "stray line", "another"),
        )

    def test_writes_outside_the_queue_are_refused(self):
        req = pq.Request(verb="claim", slug="a", claim="0a1b2c")
        fake = FakeGitHub(base_files(index(line("pending", "a")), a=plan()))
        original = pq.plan_transition

        def sneaky(*args, **kwargs):
            change = original(*args, **kwargs)
            change.writes["TODO.md"] = "x\n"
            return change

        pq.plan_transition = sneaky
        try:
            with self.assertRaises(pq.Failure):
                pq.apply(fake, req, "main", lambda t, p, c: t, sleep=lambda s: None, log=lambda s: None)
        finally:
            pq.plan_transition = original


# --- The compare-and-swap loop -------------------------------------------------------------------------------------


class CasTest(QueueTestCase):
    def setUp(self):
        super().setUp()
        self.fake = FakeGitHub(base_files(index(line("pending", "a"), line("pending", "b")), a=plan(), b=plan()))

    def claim(self, slug="a", claim="0a1b2c", attempts=8):
        req = pq.Request(verb="claim", slug=slug, claim=claim)
        return pq.apply(
            self.fake, req, "main", lambda t, p, c: t, attempts=attempts, sleep=lambda s: None, log=lambda s: None
        )

    def state(self, slug):
        return pq.parse_index(self.fake.files()[pq.INDEX_PATH])[0].find(slug).state_text()

    def test_plain_success(self):
        """With main not moving, a transition is one read and one ref update."""
        self.assertEqual(self.claim(), self.fake.refs["main"])
        self.assertEqual(self.state("a"), "in-flight 0a1b2c")

    def test_unrelated_concurrent_commit_retries_and_keeps_both(self):
        """Main moving under the script is the normal case with several executors; the claim retries on the new head
        and the other writer's change survives."""
        fired = []

        def other_claims_b(fake, branch):
            if not fired:
                fired.append(1)
                text = fake.files()[pq.INDEX_PATH].replace("[pending] `b.md`", "[in-flight ffffff] `b.md`")
                fake.land(branch, {pq.INDEX_PATH: text})

        self.fake.before_update = other_claims_b
        self.claim()
        self.assertEqual(self.state("a"), "in-flight 0a1b2c")
        self.assertEqual(self.state("b"), "in-flight ffffff")
        self.assertEqual(self.fake.updates, 2)

    def test_racing_claim_on_the_same_line_loses_with_exit_10(self):
        """Two executors claiming one plan: the one whose update is refused re-reads, sees the line taken, and gets
        Precondition (exit 10), never a second claim over the first."""

        def other_claims_a(fake, branch):
            if "0a1b2c" not in fake.files()[pq.INDEX_PATH] and "ffffff" not in fake.files()[pq.INDEX_PATH]:
                text = fake.files()[pq.INDEX_PATH].replace("[pending] `a.md`", "[in-flight ffffff] `a.md`")
                fake.land(branch, {pq.INDEX_PATH: text})

        self.fake.before_update = other_claims_a
        with self.assertRaises(pq.Precondition):
            self.claim()
        self.assertEqual(self.state("a"), "in-flight ffffff")

    def test_endless_contention_is_an_error(self):
        """A branch that never stops moving must end in an error after the attempt budget, not loop forever."""

        def always_moves(fake, branch):
            fake.land(branch, {"plans/queue/noise.md": None, "dprint.json": DPRINT_JSON + " " * fake.counter})

        self.fake.before_update = always_moves
        with self.assertRaises(pq.Failure) as caught:
            self.claim(attempts=3)
        self.assertIn("contended", str(caught.exception))
        self.assertEqual(self.fake.updates, 3)

    def test_refusal_that_landed_anyway_is_success(self):
        """GitHub can refuse a racing update as "cannot be updated"; if our commit is on the branch regardless, the
        claim is ours, and retrying would misread our own claim as another executor's and report exit 10."""
        self.fake.update_failure = pq.NotFastForward("Reference cannot be updated")
        self.fake.update_failure_lands = True
        commit = self.claim()
        self.assertEqual(self.fake.refs["main"], commit)
        self.assertEqual(self.fake.updates, 1)

    def test_lost_response_after_landing_is_success(self):
        """A ref update whose response never came back but which landed must not be reported as a failure: the
        executor would otherwise believe it holds no claim while main says it does."""
        self.fake.update_failure = pq.Failure("connection reset")
        self.fake.update_failure_lands = True
        commit = self.claim()
        self.assertEqual(self.fake.refs["main"], commit)
        self.assertEqual(self.state("a"), "in-flight 0a1b2c")

    def test_a_stale_read_is_checked_again_before_reporting_lost(self):
        """Exit 10 makes an executor drop its work, so a precondition failure seen on a possibly stale read is
        re-checked once after a pause before it is believed."""
        self.fake.stale_heads = [
            self.fake.land("main", {pq.INDEX_PATH: index(line("in-flight ffffff", "a"), line("pending", "b"))})
        ]
        self.fake.land("main", {pq.INDEX_PATH: index(line("pending", "a"), line("pending", "b"))})
        sleeps = []
        req = pq.Request(verb="claim", slug="a", claim="0a1b2c")
        pq.apply(self.fake, req, "main", lambda t, p, c: t, sleep=sleeps.append, log=lambda s: None)
        self.assertIn(2.0, sleeps)
        self.assertEqual(self.state("a"), "in-flight 0a1b2c")

    def test_cli_exit_codes(self):
        """plans/AGENTS.md tells agents what to do by exit code: 10 for a lost race, 3 for contention or anything
        unexpected. Those are the contract, so they are checked through the command line, not just as exceptions."""
        h = Harness(self.fake, self.scratch)

        def other_claims_a(fake, branch):
            if "ffffff" not in fake.files()[pq.INDEX_PATH]:
                text = fake.files()[pq.INDEX_PATH].replace("[pending] `a.md`", "[in-flight ffffff] `a.md`")
                fake.land(branch, {pq.INDEX_PATH: text})

        self.fake.before_update = other_claims_a
        self.assertEqual(h.run("claim", "a", "--claim", "0a1b2c")[0], pq.EXIT_PRECONDITION)

        def always_moves(fake, branch):
            fake.land(branch, {"dprint.json": DPRINT_JSON + str(fake.counter)})

        self.fake.before_update = always_moves
        code, _, err = h.run("claim", "b", "--claim", "0a1b2c")
        self.assertEqual(code, pq.EXIT_ERROR)
        self.assertIn("contended", err)

        self.fake.before_update = None
        self.fake.head = lambda branch: {}["boom"]
        code, _, err = h.run("claim", "b", "--claim", "0a1b2c")
        self.assertEqual(code, pq.EXIT_ERROR)
        self.assertIn("unexpected KeyError", err)

    def test_other_update_failures_are_not_retried(self):
        """A protection change or missing object is not contention; retrying would only hide it."""
        self.fake.update_failure = pq.Failure("Protected branch update failed (HTTP 422)")
        with self.assertRaises(pq.Failure):
            self.claim()
        self.assertEqual(self.fake.updates, 1)
        self.assertEqual(self.state("a"), "pending")


class GhApiErrorTest(QueueTestCase):
    """The real client's error classification, against a stub `gh` executable passed by path.

    Which refusals count as contention decides whether a losing executor retries and cleanly reports "lost" or stops
    with an error. The texts are what `gh api` prints for GitHub's responses.
    """

    def stub(self, stderr: str) -> str:
        path = self.scratch / "gh"
        path.write_text(f"#!/bin/sh\nprintf '%s\\n' '{stderr}' >&2\nexit 1\n", encoding="utf-8")
        path.chmod(0o755)
        return str(path)

    def test_contention_refusals(self):
        for text in ("gh: Update is not a fast forward (HTTP 422)", "gh: Reference cannot be updated (HTTP 422)"):
            with self.subTest(text=text):
                with self.assertRaises(pq.NotFastForward):
                    pq.GhApi("owner/name", gh=self.stub(text)).update_ref("main", "0" * 40)

    def test_other_refusals_are_failures(self):
        api = pq.GhApi("owner/name", gh=self.stub("gh: Protected branch update failed (HTTP 422)"))
        with self.assertRaises(pq.Failure):
            api.update_ref("main", "0" * 40)


# --- Wake check ------------------------------------------------------------------------------------------------------


class WakeCheckTest(QueueTestCase):
    """The watcher's filter: an idle executor wakes only for work it could pick, the monitor only for finished or
    blocked plans, and the monitor's watcher during a round only for blocked ones."""

    def setUp(self):
        super().setUp()
        self.fake = FakeGitHub(
            base_files(
                index(line("pending", "a"), line("in-flight 0a1b2c", "b"), line("pending", "w", deps=("b",))),
                a=plan(),
                b=plan(),
                w=plan(),
            )
        )
        self.baseline = self.fake.refs["main"]

    def set_index(self, *lines):
        self.fake.land("main", {pq.INDEX_PATH: index(*lines)})

    def wakes(self, role="executor"):
        return pq.wake_check(self.fake, self.baseline, "main", role)

    def test_claims_are_ignored(self):
        """Claims are the most frequent commits and never create work for an idle executor."""
        self.set_index(line("in-flight 111111", "a"), line("in-flight 0a1b2c", "b"), line("pending", "w", deps=("b",)))
        self.assertFalse(self.wakes())

    def test_a_claim_replaced_by_another_is_ignored(self):
        """A release followed by a new claim nets out to no new work."""
        self.set_index(line("pending", "a"), line("in-flight 222222", "b"), line("pending", "w", deps=("b",)))
        self.assertFalse(self.wakes())

    def test_a_claim_given_back_wakes(self):
        """A claim given back makes a plan pending again, which is work; a digest of one state could not see it."""
        self.set_index(line("pending", "a"), line("pending", "b"), line("pending", "w", deps=("b",)))
        self.assertTrue(self.wakes())

    def test_claim_then_release_nets_to_nothing(self):
        """A plan claimed and given back between two polls is where it started."""
        self.set_index(line("in-flight 111111", "a"), line("in-flight 0a1b2c", "b"), line("pending", "w", deps=("b",)))
        self.set_index(line("pending", "a"), line("in-flight 0a1b2c", "b"), line("pending", "w", deps=("b",)))
        self.assertFalse(self.wakes())

    def test_delivering_or_landing_does_not_wake_executors(self):
        """Deliveries and landing claims leave a plan with open PRs, so it still counts as unlanded work and frees
        nothing an idle executor could pick. Before the monitor existed every state change woke every executor, which
        wasted a model round each time."""
        for changed in (line("complete", "b"), line("landing 3d4e5f", "b")):
            with self.subTest(changed):
                self.fake.refs["main"] = self.baseline
                files = {pq.report_path("b"): "# R\n"}
                files[pq.INDEX_PATH] = index(line("pending", "a"), changed, line("pending", "w", deps=("b",)))
                self.fake.land("main", files)
                self.assertFalse(self.wakes())

    def test_a_block_wakes_executors(self):
        """A plan that blocks before opening any PR stops being unlanded work, so a plan an executor skipped for
        conflicting with it may now be picked. The filter cannot see PRs, so every block wakes. Found in review: the
        first version ignored blocks, and the skipped plan sat until something unrelated changed."""
        self.fake.land(
            "main",
            {
                pq.plan_path("b"): plan() + "\n## Blocked\n\nWhy?\n",
                pq.INDEX_PATH: index(line("pending", "a"), line("blocked", "b"), line("pending", "w", deps=("b",))),
            },
        )
        self.assertTrue(self.wakes())

    def test_work_that_becomes_pickable_wakes(self):
        """A new plan, an answered or followed-up one, and a dropped dependency all make a plan eligible."""
        cases = {
            "new line": (
                line("pending", "a"),
                line("in-flight 0a1b2c", "b"),
                line("pending", "w", deps=("b",)),
                line("pending", "c"),
            ),
            "dependency dropped": (line("pending", "a"), line("in-flight 0a1b2c", "b"), line("pending", "w")),
        }
        for name, lines in cases.items():
            with self.subTest(name):
                self.fake.refs["main"] = self.baseline
                self.fake.land("main", {pq.INDEX_PATH: index(*lines), pq.plan_path("c"): plan()})
                self.assertTrue(self.wakes())

    def test_reordering_eligible_plans_wakes(self):
        """Picking prefers the oldest eligible plan, so swapping two eligible plans can change what an idle executor
        would take. The same plans with the same files in a new order must wake it."""
        self.fake.land(
            "main",
            {pq.INDEX_PATH: index(line("pending", "a"), line("pending", "c")), pq.plan_path("c"): plan()},
        )
        self.baseline = self.fake.refs["main"]
        self.set_index(line("pending", "c"), line("pending", "a"))
        self.assertTrue(self.wakes())

    def test_a_plan_leaving_the_queue_wakes(self):
        """A plan that landed or was abandoned can satisfy a dependency or end a conflict an executor skipped for."""
        self.fake.land(
            "main",
            {
                pq.INDEX_PATH: index(line("pending", "a"), line("pending", "w", deps=("b",))),
                pq.REPORTS_PATH: reports(landed("b")),
                pq.report_path("b"): "# R\n",
            },
        )
        self.assertTrue(self.wakes())

    def test_a_revision_wakes_only_when_the_plan_is_eligible(self):
        """Revising a plan an executor could pick changes what it would do; revising one still waiting does not."""
        self.fake.land("main", {pq.plan_path("w"): plan("Revised")})
        self.assertFalse(self.wakes())
        self.fake.land("main", {pq.plan_path("a"): plan("Revised")})
        self.assertTrue(self.wakes())

    def test_holding_and_unholding_both_wake(self):
        """Holding a pending plan can free a newer one: picking does not start work that conflicts with an overdue
        plan, so once the overdue one is held the plans it held back may be picked. Found in review (back when any
        skipped older plan held back newer conflicting ones): the first version ignored holds of pending plans, and the
        newer plan slept until something unrelated changed. Taking a plan off hold makes it eligible, which must wake an
        executor too. A hold already in place at the baseline does not wake again."""
        self.fake.land(
            "main",
            {
                pq.INDEX_PATH: index(line("pending", "a"), line("in-flight 0a1b2c", "b"), line("pending", "c")),
                pq.plan_path("c"): plan(),
            },
        )
        self.baseline = self.fake.refs["main"]
        self.set_index(line("held", "a"), line("in-flight 0a1b2c", "b"), line("pending", "c"))
        self.assertTrue(self.wakes())
        self.baseline = self.fake.refs["main"]
        self.set_index(line("held", "a"), line("in-flight 1a2b3c", "b"), line("pending", "c"))
        self.assertFalse(self.wakes(), "a hold already at the baseline is not new")
        self.set_index(line("pending", "a"), line("in-flight 1a2b3c", "b"), line("pending", "c"))
        self.assertTrue(self.wakes())

    def test_a_release_onto_hold_wakes(self):
        """An idle executor may have skipped a pending plan for conflicting with an in-flight one. Releasing that plan
        onto hold ends the conflict when it had no PRs, exactly as a block does, so it must wake executors; otherwise
        the skipped plan waits for some unrelated change. Found in review. The transition is the real `release --hold`,
        not a hand-written index."""
        h = Harness(self.fake, self.scratch)
        self.assertEqual(h.run("release", "b", "--hold")[0], 0)
        self.assertEqual(h.state("b"), "held")
        self.assertTrue(self.wakes())

    def test_review_bookkeeping_is_ignored(self):
        """Approving a landed plan touches only REPORTS.md and its own files, none of which give an executor work."""
        self.fake.land("main", {pq.REPORTS_PATH: reports(), "plans/AGENTS.md": "new rules\n"})
        self.assertFalse(self.wakes())

    def test_the_lander_wakes_only_for_newly_complete_plans(self):
        """The monitor lands complete plans, so it sleeps through claims, answers and its own landing claims."""
        self.set_index(line("pending", "a"), line("in-flight 0a1b2c", "b"), line("in-flight 1a2b3c", "w"))
        self.assertFalse(self.wakes("lander"))
        self.fake.land(
            "main",
            {
                pq.INDEX_PATH: index(line("pending", "a"), line("complete", "b"), line("pending", "w")),
                pq.report_path("b"): "# R\n",
            },
        )
        self.assertTrue(self.wakes("lander"))
        self.baseline = self.fake.refs["main"]
        self.set_index(line("pending", "a"), line("landing 3d4e5f", "b"), line("pending", "w"))
        self.assertFalse(self.wakes("lander"))
        self.set_index(line("pending", "a"), line("complete", "b"), line("pending", "w"))
        self.assertFalse(self.wakes("lander"), "complete at the baseline already, so nothing new to land")

    def test_the_lander_wakes_for_newly_blocked_plans(self):
        """The monitor answers blocks on the maintainer's behalf, so a plan that blocks wakes it. A block it left for
        the maintainer is already blocked at its next baseline and must not wake it again, and an answer does not."""
        self.set_index(line("pending", "a"), line("blocked", "b"), line("pending", "w"))
        self.assertTrue(self.wakes("lander"))
        self.baseline = self.fake.refs["main"]
        self.set_index(line("blocked", "a"), line("blocked", "b"), line("pending", "w"))
        self.assertTrue(self.wakes("lander"), "a second plan blocking is new")
        self.set_index(line("pending", "a"), line("blocked", "b"), line("pending", "w"))
        self.assertFalse(self.wakes("lander"), "only the block left at the baseline remains")

    def test_the_round_watcher_wakes_only_for_new_blocks(self):
        """During a landing round the monitor answers blocks but must not take on newly completed plans, which belong
        to the next round (`plans/.agents/landing.md`, "A landing round"). So `lander-blocks` wakes for a plan blocked
        now that was not blocked at the baseline, the same block test as `lander`, and never for a delivery, which
        would hand the monitor work it may not start until the round ends. A block already present at the baseline
        (one left for the maintainer, or one the round is answering) does not wake it again."""
        self.fake.land(
            "main",
            {
                pq.INDEX_PATH: index(line("pending", "a"), line("complete", "b"), line("pending", "w")),
                pq.report_path("b"): "# R\n",
            },
        )
        self.assertTrue(self.wakes("lander"), "the between-rounds role does wake for the delivery")
        self.assertFalse(self.wakes("lander-blocks"), "a completion is the next round's")
        self.set_index(line("pending", "a"), line("complete", "b"), line("blocked", "w"))
        self.assertTrue(self.wakes("lander-blocks"), "a plan that blocked mid-round")
        self.baseline = self.fake.refs["main"]
        self.set_index(line("in-flight 111111", "a"), line("landing 3d4e5f", "b"), line("blocked", "w"))
        self.assertFalse(self.wakes("lander-blocks"), "blocked at the baseline already")
        self.set_index(line("blocked", "a"), line("landing 3d4e5f", "b"), line("blocked", "w"))
        self.assertTrue(self.wakes("lander-blocks"), "a second plan blocking is new")

    def test_the_lander_wakes_for_a_redelivery_complete_at_the_baseline(self):
        """The monitor's baseline can predate the last delivery: a plan complete at the baseline is landed, comes back
        through a follow-up, and is delivered again. It is complete in both snapshots, but with a new report, and
        nothing else would wake the monitor for it. Found in review, reproduced with the real transitions."""
        h = Harness(self.fake, self.scratch)
        self.fake.land(
            "main",
            {
                pq.INDEX_PATH: index(line("complete", "a"), line("in-flight 0a1b2c", "b"), line("pending", "w")),
                pq.report_path("a"): "# Report\n",
            },
        )
        self.baseline = self.fake.refs["main"]
        self.fake.closed[1] = {"ref": "plan/a/01-x", "merged": True}
        notes = h.text_file("n.md", "Landed.\n")
        decision = h.text_file("d.md", "More, please.\n")
        report = h.text_file("r.md", "# Report, second round\n")
        for argv in (
            ("start-landing", "a", "--claim", "3d4e5f"),
            ("landed", "a", "--claim", "3d4e5f", "--merged", "1", "--notes", notes),
            ("follow-up", "a", "--decision", decision),
            ("claim", "a", "--claim", "111111"),
        ):
            self.assertEqual(h.run(*argv)[0], 0, argv)
        self.assertFalse(self.wakes("lander"), "in flight again: nothing to land yet")
        self.assertEqual(h.run("deliver", "a", "--claim", "111111", "--report", report)[0], 0)
        self.assertTrue(self.wakes("lander"))

    def test_the_role_is_passed_through_the_command_line(self):
        """The watcher selects the filter with `--for`; an unknown role is a usage error, not a silent executor."""
        h = Harness(self.fake, self.scratch)
        for role in ("lander", "lander-blocks"):
            argv = ("wake-check", "--baseline", self.baseline, "--ref", "main", "--for", role)
            self.assertEqual(h.run(*argv)[1], "ignore\n", role)
        with redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
            h.run("wake-check", "--baseline", self.baseline, "--ref", "main", "--for", "nobody")


# --- Status ----------------------------------------------------------------------------------------------------------


class ClaimCheckTest(QueueTestCase):
    """`claim-check` is the guard before every push and merge, so it must pass only for the exact claim on main."""

    def test_only_the_exact_claim_on_a_claimed_plan_passes(self):
        """Exit 0 and the state for an executor's or a monitor's own claim. Exit 10 for another id, for a plan that is
        in the queue unclaimed, and for one that is gone. `foo` must not match `foo-bar`'s line."""
        h = self.harness(
            index(line("landing 0a1b2c", "foo-bar"), line("in-flight 3d4e5f", "b"), line("pending", "foo")),
            foo_bar=plan(),
            b=plan(),
            foo=plan(),
        )
        self.assertEqual(h.run("claim-check", "foo-bar", "--claim", "0a1b2c")[:2], (0, "landing 0a1b2c\n"))
        self.assertEqual(h.run("claim-check", "b", "--claim", "3d4e5f")[:2], (0, "in-flight 3d4e5f\n"))
        for slug, claim in (("foo-bar", "0a1b2d"), ("foo", "0a1b2c"), ("gone", "0a1b2c")):
            code, out, err = h.run("claim-check", slug, "--claim", claim)
            self.assertEqual((code, out), (10, ""), slug)
            self.assertIn(f"claim {claim} is no longer held", err)
        self.assertEqual(h.run("claim-check", "foo-bar", "--claim", "nope")[0], 2)

    def test_a_release_on_main_is_seen_by_the_next_check(self):
        """The maintainer releasing the claim between two checks makes the second one fail."""
        h = self.harness(index(line("in-flight 0a1b2c", "a")), a=plan())
        self.assertEqual(h.run("claim-check", "a", "--claim", "0a1b2c")[0], 0)
        self.assertEqual(h.run("release", "a")[0], 0)
        self.assertEqual(h.run("claim-check", "a", "--claim", "0a1b2c")[0], 10)

    def test_a_stale_read_is_checked_again_before_reporting_lost(self):
        """A landing checks its claim right after taking it, so the first read may still show the plan as `complete`.
        That must not be reported as a lost claim."""
        h = self.harness(index(line("complete", "a")), a=plan())
        before = h.fake.refs["main"]
        h.fake.land("main", {pq.INDEX_PATH: index(line("landing 0a1b2c", "a"))})
        h.fake.stale_heads = [before]
        self.assertEqual(h.run("claim-check", "a", "--claim", "0a1b2c")[0], 0)
        self.assertEqual(len(h.sleeps), 1)

    def test_the_index_is_read_at_the_commit_and_never_as_empty(self):
        """The real GitHub client asks for the file at the exact commit, which is what keeps the answer current, and
        refuses a reply that left the content out (GitHub does that for large files)."""

        class Canned(pq.GhApi):
            def _call(self, endpoint, *args, **kwargs):
                self.asked = endpoint
                return json.dumps(self.reply)

        gh = Canned("owner/name")
        gh.reply = {"encoding": "base64", "content": "aGVs\nbG8=\n"}
        self.assertEqual(gh.file("c0ffee", pq.INDEX_PATH), "hello")
        self.assertEqual(gh.asked, f"contents/{pq.INDEX_PATH}?ref=c0ffee")
        gh.reply = {"encoding": "none", "content": ""}
        with self.assertRaises(pq.Failure):
            gh.file("c0ffee", pq.INDEX_PATH)

    def test_an_unreadable_line_is_an_error_not_a_lost_claim(self):
        """Exit 10 makes a holder drop its work as released. A line the parser cannot read says nothing about the
        claim, so it exits 3."""
        h = self.harness(index("- [landing 0a1b2c] a.md, no backticks"), a=plan())
        code, _, err = h.run("claim-check", "a", "--claim", "0a1b2c")
        self.assertEqual(code, 3)
        self.assertIn("cannot tell whether a is claimed", err)


class StatusTest(QueueTestCase):
    def test_flags(self):
        """status names the situations someone must act on: a landing that stopped before `landed` (with the merged
        PRs to pass it), a landing whose PRs closed without merging, a complete plan with nothing left to land,
        unlanded work from an earlier round (on a pending or a held plan), and a pending plan's unmet dependency.
        Landed plans awaiting review are listed after the queue."""
        fake = FakeGitHub(
            base_files(
                index(
                    line("landing 3d4e5f", "a"),
                    line("landing 3d4e5f", "d"),
                    line("complete", "e"),
                    line("pending", "b"),
                    line("pending", "c", deps=("a",)),
                    line("held", "h"),
                ),
                a=plan(),
                b=plan(),
                c=plan(),
                d=plan(),
                e=plan(),
                h=plan(),
                r=plan(),
            )
        )
        fake.land(
            "main",
            {
                pq.report_path("a"): "# R\n",
                pq.report_path("d"): "# R\n",
                pq.report_path("e"): "# R\n",
                pq.report_path("r"): "# R\n",
                pq.REPORTS_PATH: reports(landed("r", (2, 3))),
            },
        )
        fake.pulls = [{"number": 3, "ref": "plan/b/01-x"}, {"number": 7, "ref": "plan/h/01-x"}]
        fake.closed = {4: {"ref": "plan/a/01-x", "merged": True}, 5: {"ref": "plan/d/01-x", "merged": False}}
        data = pq.status(fake, "main")
        by_slug = {p["slug"]: p for p in data["plans"]}
        self.assertIn("landing, no open PRs, merged 4: finish with landed --merged", by_slug["a"]["flags"])
        self.assertTrue(any("ask the maintainer" in f for f in by_slug["d"]["flags"]))
        self.assertTrue(any("none found merged" in f and "ask the maintainer" in f for f in by_slug["e"]["flags"]))
        self.assertIn("unlanded work from an earlier round", by_slug["b"]["flags"])
        self.assertIn("unlanded work from an earlier round", by_slug["h"]["flags"])
        self.assertEqual(by_slug["c"]["deps_waiting"], ["a"])
        self.assertEqual(data["landed"], [{"slug": "r", "landed": "2026-10-04", "prs": [2, 3]}])
        rendered = pq.render_status(data)
        self.assertIn("[landing 3d4e5f] a", rendered)
        self.assertIn("[held] h | PRs #7", rendered)
        self.assertIn("[landed 2026-10-04] r | PRs #2, #3 | report awaiting review", rendered)

    def test_a_released_landing_whose_prs_all_merged_can_be_finished(self):
        """A monitor that merged every PR and died before `landed` leaves, once released, a complete plan with no open
        PRs. That is not the same as PRs closed unmerged: status names the merged PRs so the next landing round can
        record it, instead of leaving it, and every plan waiting on it, for the maintainer. Found in review."""
        fake = FakeGitHub(base_files(index(line("complete", "a")), a=plan()))
        fake.land("main", {pq.report_path("a"): "# R\n"})
        fake.closed = {7: {"ref": "plan/a/01-x", "merged": True}, 8: {"ref": "plan/a/02-y", "merged": True}}
        data = pq.status(fake, "main")
        self.assertIn(
            "complete, no open PRs, merged 7,8: claim with start-landing, finish with landed --merged",
            data["plans"][0]["flags"],
        )

    def test_claim_missing_from_history_is_flagged(self):
        """A claim older than the history status reads gets no age, and a flag says why, so a reader does not take
        the missing `claimed_at` for a fresh claim. The flag is informational only: nothing unattended judges whether
        the holder is alive, so it must not read as, or wake the monitor like, a dead claim."""
        fake = FakeGitHub(base_files(index(line("in-flight 0a1b2c", "a")), a=plan()))
        data = pq.status(fake, "main")
        self.assertIsNone(data["plans"][0]["claimed_at"])
        self.assertEqual(data["plans"][0]["flags"], ["claim commit not in recent history: its age is unknown"])

    def test_history_shows_each_claim_holders_commits(self):
        """An executor or monitor that crashed mid-verb uses history to see whether its own commit landed, so every
        commit a claim holder makes must name its claim id. Review commits touch only REPORTS.md and the plan's own
        files, and must show up too."""
        h = self.harness(index(line("pending", "a"), line("pending", "ab")), a=plan(), ab=plan())
        h.run("claim", "a", "--claim", "0a1b2c")
        h.run("claim", "ab", "--claim", "111111")
        h.run("deliver", "a", "--claim", "0a1b2c", "--report", h.text_file("r.md", "# R\n"))
        h.run("start-landing", "a", "--claim", "3d4e5f")
        h.run("stop-landing", "a", "--claim", "3d4e5f")
        h.run("start-landing", "a", "--claim", "444444")
        h.run("block", "a", "--claim", "444444", "--question", h.text_file("q.md", "Which way?\n"))
        h.run("answer", "a", "--decision", h.text_file("d.md", "Left.\n"))
        h.run("claim", "a", "--claim", "555555")
        h.run("deliver", "a", "--claim", "555555", "--report", h.text_file("r.md", "# R2\n"))
        h.run("start-landing", "a", "--claim", "3d4e5f")
        h.fake.closed[1] = {"ref": "plan/a/01-x", "merged": True}
        h.run("landed", "a", "--claim", "3d4e5f", "--merged", "1", "--notes", h.text_file("n.md", "Landed.\n"))
        h.run("approve", "a")
        lines = pq.history(h.fake, "main", "a", 100)
        expected = [
            "chore(plans): approve a",
            "chore(plans): record the landing of a (claim 3d4e5f)",
            "chore(plans): start landing a (claim 3d4e5f)",
            "chore(plans): deliver the report for a (claim 555555)",
            "chore(plans): claim a (claim 555555)",
            "chore(plans): answer a",
            "chore(plans): block a (claim 444444)",
            "chore(plans): start landing a (claim 444444)",
            "chore(plans): stop landing a (claim 3d4e5f)",
            "chore(plans): start landing a (claim 3d4e5f)",
            "chore(plans): deliver the report for a (claim 0a1b2c)",
            "chore(plans): claim a (claim 0a1b2c)",
        ]
        self.assertEqual([entry.split(" ", 1)[1] for entry in lines], expected)

    def test_old_claims_are_dated_but_never_judged(self):
        """Status reads no logs and raises no "possibly abandoned" flag, for executor and landing claims alike.

        Executors and the monitor may run on other hosts, with their logs in the agent records, and keeping them
        running is the maintainer's job, done out of band; a flag judging a claim dead would make the monitor notify
        about something nothing unattended decides any more. Specified: claims days old carry their claim time and no
        flag at all, and neither the JSON nor the text mentions a log."""
        fake = FakeGitHub(base_files(index(line("pending", "a"), line("complete", "b")), a=plan(), b=plan()))
        fake.land("main", {pq.report_path("b"): "# R\n"})
        for verb, slug, claim in (("claim", "a", "0a1b2c"), ("start-landing", "b", "3d4e5f")):
            req = pq.Request(verb=verb, slug=slug, claim=claim)
            pq.apply(fake, req, "main", lambda t, p, c: t, sleep=lambda s: None, log=lambda s: None)
        # Open PRs on both, so that the only flag either could get is one about its claim.
        fake.pulls = [{"number": 3, "ref": "plan/a/01-x"}, {"number": 4, "ref": "plan/b/01-x"}]
        data = pq.status(fake, "main")
        self.assertEqual(len(data["plans"]), 2)
        for item in data["plans"]:
            self.assertEqual(item["claimed_at"], "2026-10-02T10:00:00Z")
            self.assertEqual(item["flags"], [], item)
            self.assertFalse(any("log" in key for key in item), item)
        rendered = pq.render_status(data)
        self.assertNotIn("log", rendered)
        self.assertIn("[in-flight 0a1b2c] a | PRs #3 | claimed 2026-10-02T10:00:00Z", rendered)


class ExpediteTest(QueueTestCase):
    """Exercise admission through the real command line so every retry sees the current queue."""

    def setUp(self):
        """Put the expedited plan second so the tests cannot rely on queue order."""
        super().setUp()
        self.h = self.harness(index(line("pending", "a"), line("pending", "b")), a=plan(), b=plan())
        self.before = self.h.fake.refs["main"]
        self.assertEqual(self.h.run("expedite", "b")[0], 0)
        priority = pq.status(self.h.fake, "main")["plans"][1]
        self.ticket = priority["ticket"]
        self.checked = priority["independent_of"]

    def test_admission_and_wake(self):
        """Changing priority must wake idle pickers. Only an explicit independence judgment permits a pass."""
        h = self.h
        self.assertTrue(pq.wake_check(h.fake, self.before, "main"))
        self.assertFalse(pq.wake_check(h.fake, self.before, "main", "lander"))
        self.assertEqual(h.run("expedite", "a")[0], 10)
        self.assertIn("expedited", h.run("status")[1])
        self.assertEqual(h.run("claim", "a", "--claim", "111111")[0], 10)
        self.assertEqual(h.run("claim", "a", "--claim", "111111", "--independent-of", self.checked)[0], 0)

    def test_revision_invalidates_independence(self):
        """A changed plan can introduce overlap after the picker reads it, even under the same slug."""
        self.h.fake.land("main", {pq.plan_path("b"): plan("New scope")})
        claim = ("claim", "a", "--claim", "111111", "--independent-of")
        code, _, err = self.h.run(*claim, self.checked)
        self.assertEqual(code, 10)
        self.assertIn("recheck independence", err)
        refreshed = pq.status(self.h.fake, "main")["plans"][1]["independent_of"]
        self.assertEqual(self.h.run(*claim, refreshed)[0], 0)

    def test_one_alert_per_wait(self):
        """A parked PR can stop every executor. Only one should alert, even across promotion to reserved."""
        h = self.h
        before = h.fake.refs["main"]
        self.assertEqual(h.run("flag-stall", "b", "--ticket", self.ticket)[0], 0)
        self.assertFalse(pq.wake_check(h.fake, before, "main"))
        baseline = h.fake.refs["main"]
        self.assertEqual(h.run("reserve", "b", "--ticket", self.ticket)[0], 0)
        self.assertTrue(pq.wake_check(h.fake, baseline, "main"))
        self.assertEqual(h.run("reserve", "b", "--ticket", self.ticket)[0], 10)
        self.assertEqual(h.run("flag-stall", "b", "--ticket", self.ticket)[0], 10)
        self.assertIn("stall reported", h.run("status")[1])
        self.assertEqual(h.run("hold", "b")[0], 0)
        self.assertEqual(h.run("claim", "a", "--claim", "111111")[0], 0)

    def test_stale_header_recovery(self):
        """An old writer may have removed the expedited plan. Keep cancellation available without hand edits."""
        h = self.h
        raw = h.fake.files()[pq.INDEX_PATH]
        self.assertEqual(pq.parse_index(raw)[1], [])
        error = "INDEX.md: malformed or duplicate priority"
        self.assertIn(error, pq.parse_index("Priority: invalid\n" + raw)[1])
        self.assertIn(error, pq.parse_index(f"Priority: b expedited {self.ticket}\n" + raw)[1])
        h.fake.land("main", {pq.INDEX_PATH: raw.replace(line("pending", "b") + "\n", "")})
        self.assertEqual(h.run("unexpedite", "b")[0], 0)
        self.assertEqual(h.run("expedite", "a")[0], 0)

    def test_reservation_wins_a_racing_claim(self):
        """A pass judged safe before round end must lose on retry. Claiming the winner frees sleepers immediately."""
        h = self.h

        def finish_round(fake, branch):
            fake.before_update = None
            pq.apply(fake, pq.Request("reserve", "b", ticket=self.ticket), branch, lambda t, p, c: t)

        h.fake.before_update = finish_round
        self.assertEqual(h.run("claim", "a", "--claim", "111111", "--independent-of", self.checked)[0], 10)
        self.assertEqual(h.state("a"), "pending")
        self.assertIn("reserved", h.run("status")[1])
        baseline = h.fake.refs["main"]
        self.assertEqual(h.run("claim", "b", "--claim", "222222")[0], 0)
        self.assertTrue(pq.wake_check(h.fake, baseline, "main"))
        self.assertEqual(h.run("claim", "a", "--claim", "111111")[0], 0)

    def test_stale_round_cannot_reserve_a_new_wait(self):
        """Even the same slug can mean a new request or a retry. Neither waited out the previous round."""
        h = self.h
        for start, end in [
            (("unexpedite", "b"), ("expedite", "b")),
            (("hold", "b"), ("unhold", "b")),
            (("claim", "b", "--claim", "111111"), ("unclaim", "b", "--claim", "111111")),
        ]:
            ticket = pq.status(h.fake, "main")["plans"][1]["ticket"]
            self.assertEqual(h.run(*start)[0], 0)
            self.assertNotIn("ticket", pq.status(h.fake, "main")["plans"][1])
            self.assertEqual(h.run(*end)[0], 0)
            self.assertEqual(h.run("reserve", "b", "--ticket", ticket)[0], 10)
        self.assertEqual(h.run("abandon", "b")[0], 0)
        self.assertEqual(h.run("expedite", "a")[0], 0)

    def test_block_and_landing(self):
        """A block frees other work. Answering restores priority and landing frees the marker for the next plan."""
        h = self.h
        self.assertEqual(h.run("claim", "b", "--claim", "111111")[0], 0)
        question = h.text_file("q.md", "Which way?\n")
        self.assertEqual(h.run("block", "b", "--claim", "111111", "--question", question)[0], 0)
        self.assertEqual(h.run("claim", "a", "--claim", "222222")[0], 0)
        self.assertEqual(h.run("answer", "b", "--decision", h.text_file("d.md", "Left.\n"))[0], 0)
        self.assertNotEqual(pq.status(h.fake, "main")["plans"][1]["ticket"], self.ticket)
        self.assertEqual(h.run("claim", "b", "--claim", "333333")[0], 0)
        report = h.text_file("r.md", "# Report\n\nDone.\n")
        self.assertEqual(h.run("deliver", "b", "--claim", "333333", "--report", report)[0], 0)
        self.assertEqual(h.run("start-landing", "b", "--claim", "444444")[0], 0)
        h.fake.closed[5] = {"ref": "plan/b/01-thing", "merged": True}
        notes = h.text_file("n.md", "Landed alone.\n")
        self.assertEqual(h.run("landed", "b", "--claim", "444444", "--merged", "5", "--notes", notes)[0], 0)
        self.assertNotIn("Priority:", h.fake.files()[pq.INDEX_PATH])

    def test_planning_cannot_clear_priority(self):
        """A stale planning branch must not erase a reservation while editing the index."""
        files = self.h.fake.files()
        changed = dict(files)
        changed[pq.INDEX_PATH] = index(line("pending", "a"), line("pending", "b"))
        self.assertIn("only the queue script may change priority", pq.base_violations(snapshot(files), snapshot(changed)))


class PassesTest(QueueTestCase):
    """The pass count that bounds how long picking can keep skipping a plan for conflicts.

    Picking skips a plan that conflicts with unlanded work, and a plan that touches a lot conflicts nearly all the
    time; a real plan sat for most of a day that way, passed over while it was blocked and again after. The count is
    what makes that bounded, so these tests pin which stretches of a plan's life count (waiting: eligible or blocked)
    and which do not (held, in flight, waiting on a dependency, an earlier round). They drive the real verbs so the
    walk is tested against the commit subjects the script actually writes.
    """

    def add_plan(self, h: Harness, slug: str, deps: tuple[str, ...] = ()) -> None:
        """Add a pending plan the way a planning PR does: its file and its INDEX.md line in one commit."""
        text = h.fake.files()[pq.INDEX_PATH] + line("pending", slug, deps=deps) + "\n"
        h.fake.land("main", {pq.INDEX_PATH: text, pq.plan_path(slug): plan()}, "docs: plan " + slug)

    def claim(self, h: Harness, slug: str, claim: str = "0a1b2c") -> None:
        code, out, err = h.run("claim", slug, "--claim", claim)
        self.assertEqual(code, 0, err)

    def passes(self, h: Harness, slug: str) -> dict:
        data = pq.status(h.fake, "main")
        return {p["slug"]: p for p in data["plans"]}[slug]

    def test_counts_distinct_claims_since_the_plan_was_added_and_flags_overdue(self):
        """Every other plan claimed while this one waits is a pass, conflicting or not; claims from before the plan
        existed are not, and a plan claimed twice (given back and claimed again) passes it once. At OVERDUE_PASSES it
        is overdue, and status shows both."""
        h = self.harness(index(line("pending", "old")), old=plan())
        self.claim(h, "old")
        self.add_plan(h, "big")
        for slug in ("s1", "s2", "s3"):
            self.add_plan(h, slug)
        self.claim(h, "s1", "111111")
        self.assertEqual(h.run("unclaim", "s1", "--claim", "111111")[0], 0)
        self.claim(h, "s1", "222222")
        self.claim(h, "s2", "333333")
        self.claim(h, "s3", "444444")
        item = self.passes(h, "big")
        self.assertEqual(item["passes"], 3)
        self.assertFalse(item["overdue"])
        self.add_plan(h, "s4")
        self.claim(h, "s4", "555555")
        item = self.passes(h, "big")
        self.assertEqual(item["passes"], pq.OVERDUE_PASSES)
        self.assertTrue(item["overdue"])
        rendered = pq.render_status(pq.status(h.fake, "main"))
        self.assertIn(f"[pending] big | passed over {pq.OVERDUE_PASSES} (overdue)", rendered)

    def test_blocked_time_counts_but_held_and_in_flight_time_does_not(self):
        """The maintainer asked for blocked time to count, so a plan that blocks does not go back to the end of the
        line each time it is answered; a block holds nothing back while it lasts (it is not eligible), so counting it
        stops no work. Time on hold is the maintainer parking the plan, and time in flight is the plan's own turn."""
        h = self.harness(index(line("pending", "big")), big=plan())
        for slug in ("held1", "flight1", "blocked1", "after1"):
            self.add_plan(h, slug)
        self.assertEqual(h.run("hold", "big")[0], 0)
        self.claim(h, "held1", "111111")
        self.assertEqual(h.run("unhold", "big")[0], 0)
        self.claim(h, "big", "999999")
        self.claim(h, "flight1", "222222")
        code, _, err = h.run("block", "big", "--claim", "999999", "--question", h.text_file("q.md", "Which way?\n"))
        self.assertEqual(code, 0, err)
        self.claim(h, "blocked1", "333333")
        self.assertEqual(self.passes(h, "big")["passes"], 1, "a blocked plan reports its count too")
        self.assertEqual(h.run("answer", "big", "--decision", h.text_file("d.md", "Left.\n"))[0], 0)
        self.claim(h, "after1", "444444")
        self.assertEqual(self.passes(h, "big")["passes"], 2)

    def test_only_claims_after_the_last_dependency_landed_count(self):
        """Before what it runs after has landed, a plan is not eligible and nothing is passing it."""
        h = self.harness(index(line("pending", "dep")), dep=plan())
        self.add_plan(h, "big", deps=("dep",))
        self.add_plan(h, "early")
        self.add_plan(h, "late")
        self.claim(h, "dep", "111111")
        self.claim(h, "early", "222222")
        self.assertNotIn("passes", self.passes(h, "big"), "no count while a dependency is listed")
        h.run("deliver", "dep", "--claim", "111111", "--report", h.text_file("r.md", "# R\n"))
        h.run("start-landing", "dep", "--claim", "333333")
        h.fake.closed[1] = {"ref": "plan/dep/01-x", "merged": True}
        notes = h.text_file("n.md", "L\n")
        code, _, err = h.run("landed", "dep", "--claim", "333333", "--merged", "1", "--notes", notes)
        self.assertEqual(code, 0, err)
        self.claim(h, "late", "444444")
        self.assertEqual(self.passes(h, "big")["passes"], 1)

    def test_a_follow_up_starts_a_new_count(self):
        """A follow-up puts a landed plan back first in line; what passed it in its earlier round was its own work
        going through, not starvation, so the count starts again from the follow-up."""
        h = self.harness(index(line("pending", "big")), big=plan())
        self.add_plan(h, "before")
        self.add_plan(h, "after")
        self.claim(h, "before", "111111")
        self.claim(h, "big", "222222")
        h.run("deliver", "big", "--claim", "222222", "--report", h.text_file("r.md", "# R\n"))
        h.run("start-landing", "big", "--claim", "333333")
        h.fake.closed[1] = {"ref": "plan/big/01-x", "merged": True}
        h.run("landed", "big", "--claim", "333333", "--merged", "1", "--notes", h.text_file("n.md", "L\n"))
        code, _, err = h.run("follow-up", "big", "--decision", h.text_file("d.md", "Also this.\n"))
        self.assertEqual(code, 0, err)
        self.claim(h, "after", "444444")
        self.assertEqual(self.passes(h, "big")["passes"], 1)

    def test_the_count_reads_past_the_first_page_of_history(self):
        """INDEX.md moves several times per plan, so a plan that waited through a busy stretch has its passes spread
        over more than one page of GitHub's commit history; stopping at the first page would undercount it."""
        h = self.harness(index(line("pending", "big")), big=plan())
        self.add_plan(h, "s1")
        self.claim(h, "s1", "111111")
        for n in range(110):
            self.add_plan(h, f"filler{n}")
        self.assertEqual(self.passes(h, "big")["passes"], 1)


# --- Real dprint ----------------------------------------------------------------------------------------------------


@unittest.skipUnless(shutil.which("dprint"), "dprint is not on PATH")
class DprintRoundTripTest(QueueTestCase):
    def test_a_blocked_plan_formatted_by_dprint_still_splices(self):
        """dprint rewraps and normalizes Markdown; the Blocked section must still be found and removed afterwards."""
        config = (REPO_ROOT / "dprint.json").read_text(encoding="utf-8")
        long = " ".join(["word"] * 60)
        text = pq.append_section(plan(), "Blocked", f"Blocked on 2026-10-02.\n\n{long}\n\n* one\n* two\n")
        formatted = pq.dprint_formatter(text, pq.plan_path("a"), config)
        self.assertEqual(len(pq.blocked_sections(formatted)), 1)
        remaining, body = pq.remove_blocked(formatted)
        self.assertEqual(pq.blocked_sections(remaining), [])
        self.assertIn("- one", body)
        self.assertEqual(pq.dprint_formatter(remaining, pq.plan_path("a"), config), remaining)


if __name__ == "__main__":
    unittest.main(verbosity=2)
