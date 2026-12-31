#!/usr/bin/env python3
"""Tests for the landing monitor's round tooling (`scripts/plans-landing/landing.py`).

These cover the parts that can be wrong without any jj or GitHub call failing: the monitor log edits a resume relies
on, the round files every later step reads, where both live in the agent records, the records pushes that must come
before each GitHub-changing step (and stop the command when they fail), the claim check that guards every merge, the
landing notes' assembly rules and the review page's escaping. The jj and gh sequences themselves are exercised only by
real landings; a fake of either would test the fake. Seconds, no network.

The records tool and the queue script are replaced by small stand-ins written into a temporary directory: the records
command is injected through `landing.main`'s `records` argument, and the queue stand-in sits at the temporary
checkout's `scripts/plans-queue.py`, where `landing.py` runs the queue from. Both append one line per call to a shared
calls file, which is how the tests see the order of pushes and queue verbs. No test runs cargo, jj or gh against real
state, and none changes the test process's environment.
"""

from __future__ import annotations

import argparse
import contextlib
import importlib.util
import io
import json
import pathlib
import re
import subprocess
import sys
import tempfile
import unittest

_spec = importlib.util.spec_from_file_location("landing", pathlib.Path(__file__).with_name("landing.py"))
landing = importlib.util.module_from_spec(_spec)
# Dataclass processing can resolve postponed annotations through the module registry during import.
sys.modules[_spec.name] = landing
_spec.loader.exec_module(landing)

LOG = """## Status

running, last checked 2026-01-01T00:00Z

## Monitor state

- Landing claim in progress: none.

## History

- 2026-01-01T00:00Z: started."""


# A stand-in for `cargo xtask records`: `path <name>` prints `<root>/<name>` (created), `push` prints a commit line and
# copies the monitor log as it is at that moment to `<root>/pushed-log-<k>.md` (k counts pushes from 1), which is what
# the push would have carried. A `fail-path` or `fail-push` file in the root makes that command exit 1, as the real
# tool does on a refusal, and a `say` file's text goes to stderr before anything else.
RECORDS_STUB = """
import pathlib, sys
root = pathlib.Path(sys.argv[1])
args = sys.argv[2:]
with (root.parent / "calls.txt").open("a", encoding="utf-8") as f:
    f.write("records " + " ".join(args) + "\\n")
if (root / "say").exists():
    print((root / "say").read_text(encoding="utf-8"), file=sys.stderr)
if args[0] == "path":
    if (root / "fail-path").exists():
        print("refusing: local edits overlap remote changes", file=sys.stderr)
        sys.exit(1)
    d = root / args[1]
    d.mkdir(parents=True, exist_ok=True)
    print(d)
elif args[0] == "push":
    if (root / "fail-push").exists():
        print("push rejected", file=sys.stderr)
        sys.exit(1)
    k = len(list(root.glob("pushed-log-*.md"))) + 1
    log = root / "landing" / "log.md"
    if log.exists():
        (root / f"pushed-log-{k}.md").write_text(log.read_text(encoding="utf-8"), encoding="utf-8")
    print("pushed 0123abcd")
"""

# A stand-in for the checkout's queue script: records the verb and its arguments (after `--repo o/n`), prints a commit
# id, and exits with the code in `queue-exit` (default 0).
QUEUE_STUB = """
import pathlib, sys
top = pathlib.Path(__file__).resolve().parents[2]
with (top / "calls.txt").open("a", encoding="utf-8") as f:
    f.write("queue " + " ".join(sys.argv[3:]) + "\\n")
exit_file = top / "queue-exit"
print("c0ffee0011223344")
sys.exit(int(exit_file.read_text()) if exit_file.exists() else 0)
"""


class RecordsCase(unittest.TestCase):
    """A temporary checkout with the queue stand-in, a records stand-in, and the monitor log in its `landing` record.

    Layout under the temporary directory: `checkout/` (with `scripts/plans-queue.py`), `records/<name>/` for each
    record the stand-in has been asked for, `calls.txt` (one line per records or queue call, in order) and
    `records-stub.py`.
    """

    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.top = pathlib.Path(self._tmp.name)
        self.checkout = self.top / "checkout"
        (self.checkout / "scripts").mkdir(parents=True)
        (self.checkout / "scripts" / "plans-queue.py").write_text(QUEUE_STUB, encoding="utf-8")
        self.records_root = self.top / "records"
        self.records_root.mkdir()
        stub = self.top / "records-stub.py"
        stub.write_text(RECORDS_STUB, encoding="utf-8")
        self.records = [sys.executable, str(stub), str(self.records_root)]
        self.log = self.records_root / "landing" / "log.md"
        self.log.parent.mkdir()
        self.log.write_text(LOG + "\n", encoding="utf-8")

    def tearDown(self):
        self._tmp.cleanup()

    def round_dir(self, number: int = 1) -> pathlib.Path:
        d = self.records_root / "round" / str(number)
        d.mkdir(parents=True, exist_ok=True)
        return d

    def run_landing(self, *argv: str, stdin: str = "") -> tuple[int, str, str]:
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            saved, sys.stdin = sys.stdin, io.StringIO(stdin)
            try:
                code = landing.main(["--checkout", str(self.checkout), "--repo", "o/n", *argv], records=self.records)
            finally:
                sys.stdin = saved
        return code, out.getvalue(), err.getvalue()

    def calls(self) -> list[str]:
        path = self.top / "calls.txt"
        return path.read_text(encoding="utf-8").splitlines() if path.exists() else []

    def make_fail(self, what: str) -> None:
        """Make every later records `path` or `push` (`what`) exit 1. Not named `fail`: that is unittest's own."""
        (self.records_root / f"fail-{what}").write_text("", encoding="utf-8")


class MonitorLog(RecordsCase):
    """The monitor log is the only state a resumed monitor has, so its edits must land on the right lines or refuse."""

    def test_status_and_entry_share_one_stamp(self):
        text = landing.with_history_entry(landing.with_status_refreshed(LOG, "T"), "two\n  lines", "T")
        self.assertIn("running, last checked T\n", text)
        self.assertTrue(text.endswith("- 2026-01-01T00:00Z: started.\n- T: two lines\n"))

    def test_stopped_monitor_and_empty_entry_are_refused(self):
        """A stopped monitor's Status must not be silently flipped back to running by a log entry."""
        with self.assertRaises(landing.Refusal):
            landing.with_status_refreshed(LOG.replace("running, last checked", "stopped"), "T")
        with self.assertRaises(landing.Refusal):
            landing.with_history_entry(LOG, " \n", "T")

    def test_claim_line_is_replaced_once_or_refused(self):
        text = landing.with_claim_line(LOG, "slug abc123 starting.")
        self.assertIn("- Landing claim in progress: slug abc123 starting.\n", text)
        self.assertNotIn("none.", text)
        with self.assertRaises(landing.Refusal):
            landing.with_claim_line("## Status\n", "none.")

    def test_what_the_records_tool_says_reaches_the_monitor(self):
        """The records tool's stderr is passed on even when the command succeeds. It announces waits of many minutes
        there, and names local edits it set aside, which the monitor must log; both were once silently dropped."""
        (self.records_root / "say").write_text("records: set aside local edits to x", encoding="utf-8")
        code, _, err = self.run_landing("log", stdin="note")
        self.assertEqual(code, 0, err)
        self.assertIn("records: set aside local edits to x", err)

    def test_log_command_writes_the_landing_record_and_pushes_nothing(self):
        """The log is `log.md` in the directory `records path landing` prints, never the old file beside the checkout,
        and `log` only writes it locally: a push belongs before a GitHub change, and a log entry is not one.
        Specified: `log` appends stdin and exits 0, leaves a file with the old name beside the checkout untouched and
        calls the records tool for `path landing` alone; on a log without a running Status line it exits 1 and writes
        nothing."""
        decoy = self.top / "farhelm-plans-monitor-log.md"
        decoy.write_text(LOG, encoding="utf-8")
        code, out, _ = self.run_landing("log", stdin="an entry")
        self.assertEqual(code, 0)
        self.assertTrue(self.log.read_text(encoding="utf-8").endswith(": an entry\n"))
        self.assertEqual(decoy.read_text(encoding="utf-8"), LOG)
        self.assertEqual(self.calls(), ["records path landing"])
        self.log.write_text("## Status\n\nstopped x\n", encoding="utf-8")
        code, _, _ = self.run_landing("log", stdin="another")
        self.assertEqual(code, 1)
        self.assertEqual(self.log.read_text(encoding="utf-8"), "## Status\n\nstopped x\n")

    def test_missing_log_and_failed_path_are_refusals(self):
        """A records `path` that fails (local edits overlapping remote ones, say) or a landing record with no log must
        stop the command with exit 1 and the tool's message, not a traceback, and never create a log from nothing."""
        self.log.unlink()
        code, _, err = self.run_landing("log", stdin="x")
        self.assertEqual(code, 1)
        self.assertIn("does not exist", err)
        self.assertFalse(self.log.exists())
        self.make_fail("path")
        code, _, err = self.run_landing("log", stdin="x")
        self.assertEqual(code, 1)
        self.assertIn("records path landing failed", err)
        self.assertIn("local edits overlap", err)


class PushesBeforeGitHub(RecordsCase):
    """The records rule: push right before every GitHub-changing step, and stop the command if the push fails.

    Pushing first is what keeps the remote copy of the monitor's reasoning from ever lagging what GitHub shows, and a
    failed push must stop the flow before the step it guards (the design's "a failed push stops the flow"). These
    tests check the order of records and queue calls, and that a failing push leaves the queue untouched and the log's
    claim line where a resume can settle it.
    """

    def setUp(self):
        super().setUp()
        rd = self.round_dir(1)
        (rd / "prs.txt").write_text("a 11:plan/a/01-x 12:plan/a/02-y\n", encoding="utf-8")
        (rd / "notes").mkdir()
        (rd / "notes" / "a.final.md").write_text("Landed.\n", encoding="utf-8")

    def claim_line(self) -> str:
        return next(line for line in self.log.read_text(encoding="utf-8").splitlines()
                    if line.startswith("- Landing claim in progress:"))

    def test_claim_pushes_the_log_and_round_before_start_landing(self):
        """Specified: the `starting` line is written, then `landing` and `round/1` are pushed together (the pushed log
        already holds that line), then `queue start-landing` runs, and only then is the line rewritten to `landing`."""
        code, out, err = self.run_landing("claim", "--round", "1", "a")
        self.assertEqual(code, 0, err)
        calls = self.calls()
        push = next(i for i, c in enumerate(calls) if c.startswith("records push"))
        start = next(i for i, c in enumerate(calls) if c.startswith("queue start-landing a --claim"))
        self.assertLess(push, start)
        self.assertTrue(calls[push].startswith("records push landing round/1 -m "), calls[push])
        claim = out.split("CLAIM a ")[1].split()[0]
        # What the push carried: the log as it was before start-landing, already naming the claim as `starting`.
        pushed = (self.records_root / "pushed-log-1.md").read_text(encoding="utf-8")
        self.assertIn(f"- Landing claim in progress: a {claim} starting.\n", pushed)
        self.assertIn(f"a {claim} (landing; claim commit c0ffee00)", self.claim_line())

    def test_a_failed_push_stops_claim_before_the_queue(self):
        """A failed push must not be followed by `start-landing`. The line keeps `starting` with a claim id main never
        saw, which the resume rule clears (landing.md, "Starting and resuming")."""
        self.make_fail("push")
        code, _, err = self.run_landing("claim", "--round", "1", "a")
        self.assertEqual(code, 1)
        self.assertIn("records push landing round/1 failed", err)
        self.assertFalse(any(c.startswith("queue") for c in self.calls()), self.calls())
        self.assertTrue(self.claim_line().endswith(" starting."), self.claim_line())

    def test_a_plan_no_longer_complete_is_skipped_after_the_push(self):
        """Exit 10 from `start-landing` clears the claim line and exits 10. The push still came first: the claim verb is
        a GitHub change whatever its outcome, so its reasoning must reach the records before it runs."""
        (self.top / "queue-exit").write_text("10", encoding="utf-8")
        code, _, _ = self.run_landing("claim", "--round", "1", "a")
        self.assertEqual(code, landing.EXIT_SKIP)
        calls = self.calls()
        push = next(i for i, c in enumerate(calls) if c.startswith("records push landing round/1"))
        start = next(i for i, c in enumerate(calls) if c.startswith("queue start-landing a --claim"))
        self.assertLess(push, start, calls)
        self.assertEqual(self.claim_line(), "- Landing claim in progress: none.")

    def test_record_pushes_before_queue_landed(self):
        """Specified: `recording` is written and pushed before `queue landed`, and a failed push leaves `recording` on
        the line and the queue uncalled, so a resume settles it from `queue history`."""
        code, _, err = self.run_landing("record", "--round", "1", "a", "abc123", "11,12")
        self.assertEqual(code, 0, err)
        calls = self.calls()
        push = next(i for i, c in enumerate(calls) if c.startswith("records push landing round/1"))
        landed = next(i for i, c in enumerate(calls) if c.startswith("queue landed a --claim abc123"))
        self.assertLess(push, landed)
        self.assertEqual(self.claim_line(), "- Landing claim in progress: none.")
        (self.top / "calls.txt").unlink()
        self.make_fail("push")
        code, _, err = self.run_landing("record", "--round", "1", "a", "abc123", "11,12")
        self.assertEqual(code, 1)
        self.assertFalse(any(c.startswith("queue") for c in self.calls()), self.calls())
        self.assertIn("abc123 recording.", self.claim_line())

    def test_land_pushes_before_touching_the_first_pr(self):
        """`land` opens each PR's turn with a push. With the push failing, the command stops naming the records push
        (not a jj or gh failure, which is what a later step failing would show) and says the claim is still held."""
        self.make_fail("push")
        code, _, err = self.run_landing("land", "--round", "1", "a", "abc123")
        self.assertEqual(code, 1)
        self.assertIn("records push landing round/1 failed", err)
        self.assertIn("claim abc123 still held", err)
        self.assertEqual([c for c in self.calls() if c.startswith("records push")][0].split(" -m ")[1],
                         "round 1: land a #11")

    def test_land_docs_prs_pushes_the_landing_record_first(self):
        """`land-docs-prs` changes GitHub from its first step on, so it pushes the `landing` record (no round applies)
        before anything else, and a failed push stops it there."""
        msg = self.top / "msg.txt"
        msg.write_text("docs: x\n", encoding="utf-8")
        self.make_fail("push")
        code, _, err = self.run_landing("land-docs-prs", "--jjstack", str(self.top / "jjstack"), f"todo-x={msg}")
        self.assertEqual(code, 1)
        self.assertIn("records push landing failed", err)
        pushes = [c for c in self.calls() if c.startswith("records push")]
        self.assertEqual(pushes, ["records push landing -m landing: open and land todo-x"])


class RoundRecord(RecordsCase):
    """The round's text files live in its `round/<n>` record; bulk stays out of it."""

    def test_round_start_refuses_a_round_already_started(self):
        """A record that already holds `plans.txt` is a started round; starting it again would replace the plans a
        resumed round carries on from. The refusal comes before the working copy is even looked at, says to resume the
        round from its record, and writes no `r3 started` entry (which would make the log claim a second start)."""
        (self.round_dir(3) / "plans.txt").write_text("a plan/a/01-x\n", encoding="utf-8")
        before = self.log.read_text(encoding="utf-8")
        code, _, err = self.run_landing("round-start", "--round", "3")
        self.assertEqual(code, 1)
        self.assertIn("round 3 was already started", err)
        self.assertIn("Resume that round from its record", err)
        self.assertEqual(self.calls(), ["records path round/3"])
        self.assertEqual(self.log.read_text(encoding="utf-8"), before)

    def test_reservation_survives_a_monitor_restart(self):
        """Only a full round counts. A replacement monitor uses the saved ticket and tolerates an obsolete wait."""
        ctx = landing.Ctx(self.checkout, "o/n", self.records)
        waiting = {"slug": "a", "ticket": "b" * 16}
        landing.write_round_start(ctx, 4, "a" * 40, ["c plan/c/01-x"], waiting)
        (self.top / "queue-exit").write_text("10", encoding="utf-8")
        landing.reserve_after_round(landing.Ctx(self.checkout, "o/n", self.records), 4)
        self.assertTrue(self.calls()[-2].startswith("records push landing round/4"))
        self.assertEqual(self.calls()[-1], "queue reserve a --ticket " + "b" * 16)
        (self.top / "queue-exit").write_text("3", encoding="utf-8")
        with self.assertRaises(landing.Refusal):
            landing.reserve_after_round(ctx, 4)
        (self.round_dir(5) / "expedite.txt").write_text("stale ticket\n", encoding="utf-8")
        landing.write_round_start(ctx, 5, "a" * 40, [], waiting)
        landing.reserve_after_round(ctx, 5)
        self.assertEqual(sum(c.startswith("queue reserve") for c in self.calls()), 2)

    def test_commands_reserve_before_logging_the_end(self):
        """A failed reservation must leave the round resumable, including its original ticket."""
        class RoundContext(landing.Ctx):
            """Only the queue snapshot and available bookmarks matter to this round."""

            def jj(self, *args, check=True):
                return "plan/c/01-x" if args[:2] == ("bookmark", "list") else ""

            def status(self):
                return {"head": "a" * 40, "plans": [
                    {"state": "complete", "slug": "c"},
                    {"state": "pending", "slug": "b", "priority": "expedited", "ticket": "f" * 16},
                ]}

        ctx = RoundContext(self.checkout, "o/n", self.records)
        args = argparse.Namespace(round=6)
        landing.cmd_round_start(ctx, args)
        (self.top / "queue-exit").write_text("3", encoding="utf-8")
        with self.assertRaises(landing.Refusal):
            landing.cmd_round_end(ctx, args)
        self.assertNotIn("r6 ended", self.log.read_text(encoding="utf-8"))
        (self.top / "queue-exit").unlink()
        landing.cmd_round_end(ctx, args)
        self.assertEqual(self.calls().count("queue reserve b --ticket " + "f" * 16), 2)
        self.assertIn("r6 ended", self.log.read_text(encoding="utf-8"))

    def test_round_start_writes_its_entry_then_the_files(self):
        """The `r<n> started, head <short sha>` entry is the round number's source (next round = newest rN + 1), so it
        must exist whenever the round's `plans.txt` does. Specified: after `write_round_start` the log ends with that
        entry (eight characters of the head), `base.txt` holds the full head, `plans.txt` the plan lines, `notes/`
        exists; and with a log that cannot take the entry (missing), nothing is written to the record at all."""
        ctx = landing.Ctx(self.checkout, "o/n", self.records)
        head = "0123456789abcdef0123456789abcdef01234567"
        landing.write_round_start(ctx, 4, head, ["a plan/a/01-x"])
        self.assertRegex(self.log.read_text(encoding="utf-8"),
                         r"\n- \d{4}-\d\d-\d\dT\d\d:\d\dZ: r4 started, head 01234567\n$")
        rd = self.records_root / "round" / "4"
        self.assertEqual((rd / "base.txt").read_text(encoding="utf-8"), head + "\n")
        self.assertEqual((rd / "plans.txt").read_text(encoding="utf-8"), "a plan/a/01-x\n")
        self.assertTrue((rd / "notes").is_dir())
        self.log.unlink()
        with self.assertRaises(landing.Refusal):
            landing.write_round_start(ctx, 5, head, [])
        self.assertEqual(sorted(p.name for p in (self.records_root / "round" / "5").iterdir()), [])

    def test_round_entries_keep_the_shape_readers_parse(self):
        """The plan-status skill finds the round and whether it is under way with
        `^- (\\S+): (?:- )?r(\\d+) (start|started|end|ended|done)\\b`; both entries must match it once written into
        the log (the start as under way, the end as finished), and both keep their exact text, which the landing
        instructions name."""
        parser = re.compile(r"^- (\S+): (?:- )?r(\d+) (start|started|end|ended|done)\b")
        start = landing.with_history_entry("", landing.round_entry(12, "started", "abcdef0123"), "T").strip()
        self.assertEqual(start, "- T: r12 started, head abcdef01")
        self.assertEqual(parser.match(start).group(2, 3), ("12", "started"))
        self.assertEqual(landing.round_entry(12, "ended"), "r12 ended")
        end = landing.with_history_entry("", landing.round_entry(12, "ended"), "T").strip()
        self.assertEqual(parser.match(end).group(2, 3), ("12", "ended"))
        with self.assertRaises(landing.Refusal):
            landing.round_entry(12, "started")

    def test_diffs_refuse_a_scratch_directory_inside_the_record(self):
        """Diffs are bulk that every push would carry; `--scratch` inside the record is refused before any diff."""
        rd = self.round_dir(2)
        (rd / "plans.txt").write_text("a plan/a/01-x\n", encoding="utf-8")
        for scratch in (rd, rd / "sub"):
            code, _, err = self.run_landing("diffs", "--round", "2", "--oldest-base", "x", "--scratch", str(scratch))
            self.assertEqual(code, 1)
            self.assertIn("never go into a record", err)
        self.assertFalse((rd / "diffs").exists())

    def test_round_numbers_are_what_the_records_tool_accepts(self):
        """`round/<n>` takes a positive decimal without leading zeros; anything else is a usage error (exit 2)."""
        for bad in ("0", "01", "-1", "x"):
            with self.assertRaises(argparse.ArgumentTypeError):
                landing.round_number(bad)
        self.assertEqual(landing.round_number("412"), 412)
        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as caught:
            landing.build_parser().parse_args(["verify", "--round", "01", "top"])
        self.assertEqual(caught.exception.code, 2)


class RoundFiles(unittest.TestCase):
    """Every step after `round-start` reads these files back, often in a resumed session."""

    def write(self, name: str, text: str) -> pathlib.Path:
        path = pathlib.Path(self.tmp.name, name)
        path.write_text(text, encoding="utf-8")
        return path

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()

    def tearDown(self):
        self.tmp.cleanup()

    def test_plans_keep_queue_and_stack_order(self):
        path = self.write("plans.txt", "b plan/b/01-x plan/b/02-y\n\na plan/a/01-z\n")
        self.assertEqual(landing.read_plans(path), [("b", ["plan/b/01-x", "plan/b/02-y"]), ("a", ["plan/a/01-z"])])

    def test_plan_without_bookmarks_is_refused(self):
        with self.assertRaises(landing.Refusal):
            landing.read_plans(self.write("plans.txt", "a\n"))

    def test_pairs_and_tested_commits(self):
        pairs = landing.read_pairs(self.write("prs.txt", "a 11:plan/a/01-x 12:plan/a/02-y\n"))
        self.assertEqual(pairs, {"a": [("11", "plan/a/01-x"), ("12", "plan/a/02-y")]})
        tested = self.write("tested_commits.txt", "c1 plan/a/01-x*\nc2 plan/a/02-y\n")
        self.assertEqual(landing.tested_commit(tested, "plan/a/01-x"), "c1")
        self.assertEqual(landing.tested_commit(tested, "plan/a/02-y"), "c2")
        with self.assertRaises(landing.Refusal):
            landing.tested_commit(tested, "plan/a/01")


class ClaimCheck(RecordsCase):
    """The guard before every push and merge: a released or foreign claim must never pass."""

    def held(self, stdout: str, code: int = 0) -> bool:
        """`claim_held` for plan `foo` and claim `abc123`, with the queue script answering `stdout` and `code`."""
        (self.checkout / "scripts" / "plans-queue.py").write_text(
            f"import sys\nassert sys.argv[3:] == ['claim-check', 'foo', '--claim', 'abc123'], sys.argv\n"
            f"print({stdout!r})\nsys.exit({code})\n", encoding="utf-8")
        return landing.Ctx(self.checkout, "o/n", self.records).claim_held("foo", "abc123")

    def test_only_a_landing_under_this_claim_is_held(self):
        """An executor's `in-flight` line is not a landing even under the same id, and exit 10 is a lost claim."""
        self.assertTrue(self.held("landing abc123"))
        self.assertFalse(self.held("in-flight abc123"))
        self.assertFalse(self.held("", code=10))

    def test_a_lost_claim_stops_before_the_push_and_before_the_merge(self):
        """With the claim released, `land_plan` stops without pushing or marking the PR ready, `merge_one` stops before
        its first `gh` call, and the command says the plan is released rather than that the claim is still held."""

        class LostClaim(landing.Ctx):
            def run(self, cmd, check=True, stdin=None):
                ran.append(cmd)
                return subprocess.CompletedProcess(cmd, 0, "", "")

            def claim_held(self, slug, claim):
                return False

        ran = []
        ctx = LostClaim(self.checkout, "o/n", self.records)
        with self.assertRaisesRegex(landing.ClaimLost, "treat it as released"):
            landing.land_and_verify(ctx, 1, "foo", "abc123", [("7", "plan/foo/01-x")])
        self.assertTrue(ran)
        self.assertFalse([c for c in ran if "push" in c or "ready" in c], ran)
        ran.clear()
        with self.assertRaises(landing.ClaimLost):
            landing.merge_one(ctx, "foo", "abc123", "7", "plan/foo/01-x", "c0ffee")
        self.assertEqual(ran, [])

    def test_a_check_that_could_not_be_made_stops_the_landing(self):
        """A GitHub error, or a queue script without the verb (exit 2), neither passes nor reads as a release."""
        for code in (2, 3):
            with self.assertRaisesRegex(landing.Refusal, f"claim-check failed \\({code}\\)"):
                self.held("", code=code)


class Notes(unittest.TestCase):
    """The queue script inserts landing notes as written, so these rules are the last check before main."""

    def test_one_placeholder_exactly(self):
        self.assertEqual(landing.fill_checks("a\nCHECKS_PLACEHOLDER\nb\n", "checks\n"), "a\nchecks\nb\n")
        for body in ("no placeholder", "CHECKS_PLACEHOLDER CHECKS_PLACEHOLDER"):
            with self.assertRaises(landing.Refusal):
                landing.fill_checks(body, "checks")

    def test_long_lines_except_lone_code_spans(self):
        long_prose = "x " * 61
        long_span = "`" + "y" * 130 + "`."
        self.assertEqual(landing.long_lines(f"short\n{long_prose}\n{long_span}\n"), [2])


class ReviewPage(unittest.TestCase):
    choices = {
        "blank": "Keep the current <scope>.",
        "continue": "Draft <next> for approval.",
        "reconsider": "Discuss which experiment to run first.",
        "pause": "Defer the study until resumed.",
        "finish": "Close the study and keep the results.",
    }

    def test_settled_effort_is_context_only(self):
        """A prior decision needs no second vote, even when another effort still needs one.

        Both reports keep independent approvals. Only the open question gets council feedback, and the
        consequences of the offered actions stay visible even when their text contains markup.
        """
        plans = [{"slug": s, "prs": [1], "summary": s, "done": "Done", "leftovers": []} for s in ("a", "b")]
        page = landing.review_page(
            plans, {"a": "A", "b": "B"}, "o/n", "ok", "2", "",
            efforts={"a": ("settled", "Settled"), "b": ("open", "Open")},
            effort_summaries={
                "settled": {"status": "Already <queued>"},
                "open": {"recommendation": "Try the next experiment.",
                         "choices": {"continue": self.choices["continue"], "blank": self.choices["blank"]}},
            },
            council={"effort:open": {"unavailable": "seat failed"}},
        )
        self.assertIn('id="effort-settled"', page)
        self.assertIn("Already &lt;queued&gt;", page)
        self.assertEqual(re.findall(r'data-pick="([^"]+)"', page), ["a", "b", "effort:open"])
        self.assertEqual(page.count("<h3>What next for "), 1)
        self.assertEqual(self._picker_choices(page, "effort:open"), [("continue", "Continue")])
        self.assertIn("<strong>Continue</strong><span>Draft &lt;next&gt; for approval.</span>", page)
        self.assertIn("<strong>Leave blank</strong> — Keep the current &lt;scope&gt;.", page)

    def test_unexplained_effort_actions_are_refused(self):
        """A missing explanation must never produce a generic button or silently drop a proposal."""
        for choices in (None, {}, {"blank": "Wait"}, {"continue": "Plan it"},
                        {"blank": "Wait", "other": "Plan it"}, {"blank": "Wait", "continue": " "}):
            with self.subTest(choices=choices), self.assertRaisesRegex(landing.Refusal, "choices"):
                landing._validate_effort_summaries({"e": "E"}, {"e": {"recommendation": "Plan", "choices": choices}})
        with self.assertRaisesRegex(landing.Refusal, "require a continue choice"):
            landing._validate_effort_summaries({"e": "E"}, {"e": {
                "recommendation": "Pause", "choices": {"blank": "Wait", "pause": "Pause work"},
                "proposed_todos": ["New work"],
            }})

    def test_report_and_summary_text_is_escaped(self):
        """Reports and summaries carry untrusted text shown on an interactive page; none of it may become markup.

        Specified: `review_page` HTML-escapes report bodies, plan summaries, `done` text, decision callouts and FYI
        leftovers, separates `decision_needed` items into a warning callout from FYI items, omits the "At a glance"
        table for a single-plan page, and emits no effort picker when no effort is linked.
        """
        plans = [{"slug": "a", "prs": [7], "summary": "<b>s</b>", "done": "d&d",
                  "leftovers": [
                      {"text": "<i>x</i>", "decision_needed": True},
                      {"text": "<em>fyi</em>", "decision_needed": False},
                  ]}]
        page = landing.review_page(plans, {"a": "<script>r</script>"}, "o/n", "running", "1", "", efforts={})
        self.assertNotIn("<script>", page)
        self.assertNotIn("<b>s</b>", page)
        self.assertNotIn("<h2>At a glance</h2>", page)
        self.assertIn("&lt;script&gt;", page)
        self.assertIn('<div class="callout warn"><span class="title">Decision needed</span><p>&lt;i&gt;x&lt;/i&gt;</p></div>', page)
        self.assertIn("<p><strong>Left over (FYI):</strong></p><ul><li>&lt;em&gt;fyi&lt;/em&gt;</li></ul>", page)
        self.assertIn('<span class="badge red">1 decision</span> <span class="badge amber">1 FYI</span>', page)
        self.assertIn('href="https://github.com/o/n/pull/7/changes"', page)
        self.assertIn('data-pick="a"', page)
        self.assertNotIn('data-pick="effort:', page)

    def test_clean_plan_and_multiple_decisions_rendering(self):
        """Clean plans should stay compact without leftover filler, while multiple decisions stay inside one callout.

        Specified: a plan with no leftovers renders a green `Clean` badge and no `Left over` block; a plan with two
        `decision_needed` items groups them into a single `callout warn` titled `Decisions needed` with a `2 decisions`
        badge; and a multi-plan page includes the "At a glance" table with jump links to each plan heading.
        """
        plans = [
            {"slug": "clean-one", "prs": [1], "summary": "all tidy", "done": "did clean work", "leftovers": []},
            {"slug": "two-calls", "prs": [2], "summary": "two choices", "done": "did work", "leftovers": [
                {"text": "First question?", "decision_needed": True},
                {"text": "Second question?", "decision_needed": True},
            ]},
        ]
        reports = {"clean-one": "r1", "two-calls": "r2"}
        page = landing.review_page(plans, reports, "o/n", "ok", "2", "", efforts={})
        self.assertIn("<h2>At a glance</h2>", page)
        self.assertIn('href="#plan-clean-one"', page)
        self.assertIn('href="#plan-two-calls"', page)
        self.assertIn('<h2 id="plan-clean-one">clean-one</h2>', page)
        self.assertIn('<span class="badge green">Clean</span>', page)
        self.assertNotIn("Left over", page)
        self.assertIn(
            '<div class="callout warn"><span class="title">Decisions needed</span>'
            "<ul><li>First question?</li><li>Second question?</li></ul></div>",
            page,
        )
        self.assertIn('<span class="badge red">2 decisions</span>', page)

    def test_review_recovers_the_effort_after_the_source_is_gone(self):
        """An open effort question must survive removal of the source TODO when the work lands.

        Specified: `cmd_review_page` recovers the effort link from the plan file via `todo-picker.py efforts --review`,
        refuses to write the page when `--efforts` omits that effort, renders one `effort:<effort-slug>` picker with
        escaped title, status, recommendation and proposed TODOs after the effort's plan, and `require_review_record`
        enforces a `## Review of <plan-slug>` heading before deleting linked reports.
        """
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            queue = root / "plans/queue"
            queue.mkdir(parents=True)
            (queue / "INDEX.md").touch()
            (queue / "one.md").write_text("## Effort\n\n`efforts/bigger.md`\n", encoding="utf-8")
            (queue / "two.md").write_text("# Ordinary plan\n", encoding="utf-8")
            (root / "efforts").mkdir()
            (root / "efforts/bigger.md").write_text("# A <goal>\n\nStatus: open\n", encoding="utf-8")
            # A broken link outside the selected reports must not block their review or approval.
            (queue / "other.md").write_text("## Effort\n\n`efforts/missing.md`\n", encoding="utf-8")
            (root / "plans/reports").mkdir()
            plans = []
            lines = []
            for n, slug in enumerate(("one", "two"), 1):
                (root / f"plans/reports/{slug}.report.md").write_text("done", encoding="utf-8")
                lines.append(f"- [`{slug}`](reports/{slug}.report.md) landed 2026-10-01 in #{n}: done")
                plans.append(dict(slug=slug, prs=[n], summary="summary", done="done", leftovers=[]))
            (root / "plans/REPORTS.md").write_text("\n".join(lines), encoding="utf-8")
            summaries = root / "summaries.json"
            summaries.write_text(json.dumps(plans), encoding="utf-8")
            efforts_file = root / "efforts.json"
            council = root / "council.json"
            council.write_text(json.dumps({
                key: {"unavailable": "a model failed"} for key in ("effort:bigger",)
            }), encoding="utf-8")
            args = argparse.Namespace(parts=[summaries], efforts=None, out=root / "page.html",
                                      monitor_status="ok", total="2", note="", council=council)
            ctx = landing.Ctx(root, "o/n")
            with self.assertRaisesRegex(landing.Refusal, "effort bigger: include an effort summary via --efforts"):
                landing.cmd_review_page(ctx, args)
            self.assertFalse(args.out.exists())

            efforts_file.write_text(json.dumps({
                "bigger": {
                    "status": "1 in flight (<next>)",
                    "recommendation": "Test <more> next.",
                    "choices": self.choices,
                    "proposed_todos": ["Add <next> step"],
                }
            }), encoding="utf-8")
            args.efforts = efforts_file
            with contextlib.redirect_stdout(io.StringIO()):
                landing.cmd_review_page(ctx, args)
            page = args.out.read_text(encoding="utf-8")
            self.assertEqual(re.findall(r'data-pick="([^"]+)"', page), ["one", "effort:bigger", "two"])
            effort_heading = (
                '<h2 id="effort-bigger"><span class="badge blue">Effort</span> '
                '<a href="https://github.com/o/n/blob/main/efforts/bigger.md">A &lt;goal&gt;</a></h2>'
            )
            self.assertIn(effort_heading, page)
            self.assertIn("1 in flight (&lt;next&gt;)", page)
            self.assertIn("Test &lt;more&gt; next.", page)
            self.assertIn("<li>Add &lt;next&gt; step</li>", page)
            # The effort header and brief link must appear before the linked plan's own heading, details and approve
            # picker, followed by the effort decision; the standalone plan stays a top-level h2.
            self.assertLess(page.index(effort_heading), page.index('<h3 id="plan-one">one</h3>'))
            self.assertLess(page.index('<h3 id="plan-one">one</h3>'), page.index('data-pick="one"'))
            self.assertLess(page.index('data-pick="one"'), page.index("<h3>What next for "))
            self.assertLess(page.index("<h3>What next for "), page.index('data-pick="effort:bigger"'))
            self.assertLess(page.index('data-pick="effort:bigger"'), page.index('<h2 id="plan-two">two</h2>'))
            for choice in ("continue", "reconsider", "pause", "finish"):
                self.assertEqual(page.count(f'data-value="{choice}"'), 1)

            # Only linked reports need a durable record before the batch helper can delete them.
            landing.require_review_record(ctx, "two")
            with self.assertRaisesRegex(landing.Refusal, "Review of one"):
                landing.require_review_record(ctx, "one")
            (root / "efforts/bigger.md").write_text(
                "# A <goal>\n\nStatus: paused\n\n## Review of one\n\nPause here.\n", encoding="utf-8")
            self.assertEqual(landing.review_efforts(ctx, ["one"]), {"one": ("bigger", "A <goal>")})
            landing.require_review_record(ctx, "one")

    def test_multiple_landed_plans_for_one_effort_share_one_effort_decision(self):
        """One open question shared across several reports should only need one answer.

        Specified: two landed plans linked to `bigger` sit together under one up-front effort `h2`, keep independent
        plan approval pickers, and end with exactly one `effort:bigger` picker and one recommendation callout; each
        plan still requires its own `## Review of <plan-slug>` heading in the brief before approval deletes its report.
        """
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            queue = root / "plans/queue"
            queue.mkdir(parents=True)
            (queue / "INDEX.md").touch()
            (root / "efforts").mkdir()
            (root / "efforts/bigger.md").write_text("# Bigger\n\nStatus: open\n", encoding="utf-8")
            (root / "plans/reports").mkdir()
            plans = []
            lines = []
            for n, slug in enumerate(("part-a", "part-b"), 1):
                (queue / f"{slug}.md").write_text("## Effort\n\n`efforts/bigger.md`\n", encoding="utf-8")
                (root / f"plans/reports/{slug}.report.md").write_text("done", encoding="utf-8")
                lines.append(f"- [`{slug}`](reports/{slug}.report.md) landed 2026-10-01 in #{n}: done")
                plans.append(dict(slug=slug, prs=[n], summary="summary", done="done", leftovers=[]))
            (root / "plans/REPORTS.md").write_text("\n".join(lines), encoding="utf-8")
            summaries = root / "summaries.json"
            summaries.write_text(json.dumps(plans), encoding="utf-8")
            efforts_file = root / "efforts.json"
            efforts_file.write_text(json.dumps({
                "bigger": {"recommendation": "Try another experiment.", "choices": self.choices}
            }), encoding="utf-8")
            council = root / "council.json"
            council.write_text(json.dumps({
                key: {"unavailable": "a model failed"} for key in ("effort:bigger",)
            }), encoding="utf-8")
            args = argparse.Namespace(parts=[summaries], efforts=efforts_file, out=root / "page.html",
                                      monitor_status="ok", total="2", note="", council=council)
            ctx = landing.Ctx(root, "o/n")
            self.assertEqual(
                landing.review_efforts(ctx, ["part-a", "part-b"]),
                {"part-a": ("bigger", "Bigger"), "part-b": ("bigger", "Bigger")},
            )
            with contextlib.redirect_stdout(io.StringIO()):
                landing.cmd_review_page(ctx, args)
            page = args.out.read_text(encoding="utf-8")
            effort_heading = (
                '<h2 id="effort-bigger"><span class="badge blue">Effort</span> '
                '<a href="https://github.com/o/n/blob/main/efforts/bigger.md">Bigger</a></h2>'
            )
            self.assertEqual(page.count(effort_heading), 1)
            self.assertIn("2 landed plans (oldest first): <code>part-a</code>, <code>part-b</code>", page)
            self.assertEqual(
                re.findall(r'data-pick="([^"]+)"', page),
                ["part-a", "part-b", "effort:bigger"],
            )
            self.assertEqual(page.count("Try another experiment."), 1)
            self.assertLess(page.index(effort_heading), page.index('<h3 id="plan-part-a">part-a</h3>'))
            self.assertLess(page.index('<h3 id="plan-part-a">part-a</h3>'), page.index('<h3 id="plan-part-b">part-b</h3>'))
            self.assertLess(page.index('data-pick="part-b"'), page.index("<h3>What next for "))
            self.assertLess(page.index("<h3>What next for "), page.index('data-pick="effort:bigger"'))

            # A blank effort recommendation must fail before writing the page.
            efforts_file.write_text(json.dumps({"bigger": {"recommendation": "  "}}), encoding="utf-8")
            args.out.unlink()
            with self.assertRaisesRegex(landing.Refusal, "effort bigger: include a non-empty recommendation"):
                landing.cmd_review_page(ctx, args)
            self.assertFalse(args.out.exists())

            (root / "efforts/bigger.md").write_text(
                "# Bigger\n\nStatus: open\n\n## Review of part-a\n\nRecorded.\n", encoding="utf-8")
            landing.require_review_record(ctx, "part-a")
            with self.assertRaisesRegex(landing.Refusal, "Review of part-b"):
                landing.require_review_record(ctx, "part-b")

    def test_review_page_validation_refuses_legacy_and_malformed_inputs(self):
        """Fail closed with `Refusal` on legacy fields, duplicate slugs, and mistyped plan or effort inputs.

        Specified: `review_page` refuses empty plans, slugs containing `:`, duplicate slugs, legacy per-plan
        `recommendation`, non-boolean `decision_needed` (such as `"false"`), boolean or empty `prs`, malformed
        leftovers, unknown keys, non-dict/unknown `--efforts` entries, non-string `status`, non-list `proposed_todos`,
        and blank `proposed_todos` items; `cmd_review_page` refuses JSON `null` in `--efforts`, invalid JSON, non-list
        summaries and missing report files while accepting an empty `{}` `--efforts` on a standalone-only page.
        """
        base_plan = dict(slug="a", prs=[1], summary="s", done="d", leftovers=[])
        reports = {"a": "report"}
        with self.assertRaisesRegex(landing.Refusal, "non-empty list of plan summaries"):
            landing.review_page([], reports, "o/n", "ok", "0", "", efforts={})
        with self.assertRaisesRegex(landing.Refusal, "may not contain ':'"):
            landing.review_page([{**base_plan, "slug": "effort:a"}], {"effort:a": "r"}, "o/n", "ok", "1", "", efforts={})
        with self.assertRaisesRegex(landing.Refusal, "per-plan 'recommendation' is no longer used"):
            landing.review_page([{**base_plan, "recommendation": "old"}], reports, "o/n", "ok", "1", "", efforts={})
        with self.assertRaisesRegex(landing.Refusal, "unknown plan summary field"):
            landing.review_page([{**base_plan, "leftover": []}], reports, "o/n", "ok", "1", "", efforts={})
        with self.assertRaisesRegex(landing.Refusal, "duplicate plan slug"):
            landing.review_page([base_plan, base_plan], reports, "o/n", "ok", "2", "", efforts={})
        with self.assertRaisesRegex(landing.Refusal, "positive integers"):
            landing.review_page([{**base_plan, "prs": []}], reports, "o/n", "ok", "1", "", efforts={})
        with self.assertRaisesRegex(landing.Refusal, "each PR number must be a positive integer"):
            landing.review_page([{**base_plan, "prs": [True]}], reports, "o/n", "ok", "1", "", efforts={})
        with self.assertRaisesRegex(landing.Refusal, "decision_needed must be a boolean"):
            landing.review_page(
                [{**base_plan, "leftovers": [{"text": "fyi", "decision_needed": "false"}]}],
                reports, "o/n", "ok", "1", "", efforts={},
            )
        # A misspelled `decision_needed` would otherwise read as false and drop the note from the page's decisions.
        with self.assertRaisesRegex(landing.Refusal, "leftover #1 has unknown field"):
            landing.review_page(
                [{**base_plan, "leftovers": [{"text": "fyi", "decision-needed": True}]}],
                reports, "o/n", "ok", "1", "", efforts={},
            )
        with self.assertRaisesRegex(landing.Refusal, "leftover #1 must be a JSON object"):
            landing.review_page(
                [{**base_plan, "leftovers": ["just a string"]}],
                reports, "o/n", "ok", "1", "", efforts={},
            )
        with self.assertRaisesRegex(landing.Refusal, "missing report text"):
            landing.review_page([base_plan], {}, "o/n", "ok", "1", "", efforts={})
        with self.assertRaisesRegex(landing.Refusal, "--efforts must be a JSON object"):
            landing.review_page([base_plan], reports, "o/n", "ok", "1", "", efforts={}, effort_summaries=[])  # type: ignore[arg-type]
        with self.assertRaisesRegex(landing.Refusal, "unknown effort"):
            landing.review_page(
                [base_plan], reports, "o/n", "ok", "1", "",
                efforts={}, effort_summaries={"typo": {"recommendation": "x"}},
            )
        with self.assertRaisesRegex(landing.Refusal, "include an effort summary via --efforts"):
            landing.review_page(
                [base_plan], reports, "o/n", "ok", "1", "",
                efforts={"a": ("eff", "Eff")}, effort_summaries={"eff": "not a dict"},  # type: ignore[dict-item]
            )
        with self.assertRaisesRegex(landing.Refusal, "unknown field"):
            landing.review_page(
                [base_plan], reports, "o/n", "ok", "1", "",
                efforts={"a": ("eff", "Eff")},
                effort_summaries={"eff": {"recommendation": "x", "todos": ["y"]}},
            )
        with self.assertRaisesRegex(landing.Refusal, "status must be a string"):
            landing.review_page(
                [base_plan], reports, "o/n", "ok", "1", "",
                efforts={"a": ("eff", "Eff")},
                effort_summaries={"eff": {"recommendation": "x", "status": 123}},
            )
        with self.assertRaisesRegex(landing.Refusal, "proposed_todos must be a list of strings"):
            landing.review_page(
                [base_plan], reports, "o/n", "ok", "1", "",
                efforts={"a": ("eff", "Eff")},
                effort_summaries={"eff": {"recommendation": "x", "proposed_todos": "one"}},
            )
        with self.assertRaisesRegex(landing.Refusal, "must be a non-empty string"):
            landing.review_page(
                [base_plan], reports, "o/n", "ok", "1", "",
                efforts={"a": ("eff", "Eff")},
                effort_summaries={"eff": {"recommendation": "x", "proposed_todos": ["  "]}},
            )

        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            queue = root / "plans/queue"
            queue.mkdir(parents=True)
            (queue / "INDEX.md").touch()
            (queue / "solo.md").write_text("# Solo\n", encoding="utf-8")
            (root / "plans/reports").mkdir()
            (root / "plans/REPORTS.md").write_text(
                "- [`solo`](reports/solo.report.md) landed 2026-10-01 in #1: done\n", encoding="utf-8",
            )
            ctx = landing.Ctx(root, "o/n")
            summaries = root / "summaries.json"
            efforts_file = root / "efforts.json"
            out = root / "page.html"

            summaries.write_text("{not valid json", encoding="utf-8")
            council = root / "council.json"
            council.write_text("{}", encoding="utf-8")
            args = argparse.Namespace(parts=[summaries], efforts=None, out=out, monitor_status="ok", total="1", note="",
                                      council=council)
            with self.assertRaisesRegex(landing.Refusal, "invalid JSON in summaries"):
                landing.cmd_review_page(ctx, args)

            summaries.write_text('{"slug": "solo"}', encoding="utf-8")
            with self.assertRaisesRegex(landing.Refusal, "expected a JSON array"):
                landing.cmd_review_page(ctx, args)

            summaries.write_text(json.dumps([dict(slug="solo", prs=[1], summary="s", done="d", leftovers=[])]),
                                 encoding="utf-8")
            efforts_file.write_text("null", encoding="utf-8")
            args.efforts = efforts_file
            with self.assertRaisesRegex(landing.Refusal, "--efforts must be a JSON object"):
                landing.cmd_review_page(ctx, args)

            efforts_file.write_text("{}", encoding="utf-8")
            with self.assertRaisesRegex(landing.Refusal, "cannot read report"):
                landing.cmd_review_page(ctx, args)

            (root / "plans/reports/solo.report.md").write_text("report body", encoding="utf-8")
            with contextlib.redirect_stdout(io.StringIO()):
                landing.cmd_review_page(ctx, args)
            self.assertTrue(out.is_file())

    def _picker_choices(self, page: str, pick_id: str) -> list[tuple[str, str]]:
        """Read the submitted labels, which can differ from the short titles on approval cards."""
        match = re.search(rf'<div data-pick="{re.escape(pick_id)}"[^>]*>(.*?)</div>', page)
        self.assertIsNotNone(match, f"missing picker {pick_id!r}")
        choices = match.group(1)
        cards = re.findall(r'<article class="option" data-value="([^"]+)" data-label="([^"]+)">', choices)
        return cards or re.findall(r'<span data-value="([^"]+)">([^<]+)</span>', choices)

    def test_the_council_opinion_has_its_own_picker_after_each_decision(self):
        """The council's feedback box stays separate from plan decisions, while plans with an available council opinion
        expose explicit council-following buttons on the plan's own picker.

        Specified: `cmd_review_page` puts one council block after the plan picker of each plan that has leftovers and
        after the effort picker, with its own `council:` picker offering only `agree`, `partly`, `disagree` and `skip`
        (never `approve` or any follow-council choice); shows each item's outcome; copies the members' answers from the
        decision record, without the review section after them; escapes all of it; and shows an entry without an opinion
        as such, with nothing to pick. On the plan's own picker, a plan with an available opinion offers `approve`,
        `approve-follow-council` and `approve-follow-council-confident` with their labels, while a clean plan and a plan
        with `{"unavailable": ...}` offer only `approve`. A clean plan gets no council block, and an entry for one is
        refused, since the council must not be run for it. Also refused: a plan with leftovers or an open effort question without an
        entry, an unknown outcome, and a record that cannot be read or holds no answers.
        """
        opinion = {
            "record": "record.md",
            "items": [{"about": "The <gap>", "outcome": "tentative", "opinion": "Leave <it>."}],
            "why": "Rare & mild.",
            "differed": "They didn't.",
        }
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            (root / "plans/queue").mkdir(parents=True)
            (root / "plans/queue/INDEX.md").touch()
            (root / "plans/queue/a.md").write_text("## Effort\n\n`efforts/big.md`\n", encoding="utf-8")
            (root / "plans/queue/b.md").write_text("# B\n", encoding="utf-8")
            (root / "efforts").mkdir()
            (root / "efforts/big.md").write_text("# Big\n\nStatus: open\n", encoding="utf-8")
            (root / "plans/reports").mkdir()
            for slug in ("a", "b", "clean"):
                (root / f"plans/reports/{slug}.report.md").write_text("r", encoding="utf-8")
            (root / "plans/REPORTS.md").write_text(
                "".join(f"- [`{s}`](reports/{s}.report.md) landed 2026-10-01 in #1: done\n" for s in ("a", "b", "clean")),
                encoding="utf-8",
            )
            (root / "record.md").write_text(
                "# T\n\n## Why\n\nw\n\n## Members' answers\n\n### Q1: A, first answer\n\n<said>\n\n"
                "## Maintainer review\n\nafterword\n", encoding="utf-8")
            (root / "s.json").write_text(json.dumps(
                [dict(slug=s, prs=[1], summary="s", done="d", leftovers=[{"text": t} for t in texts])
                 for s, texts in (("a", ["x"]), ("b", ["y"]), ("clean", []))]), encoding="utf-8")
            (root / "e.json").write_text(json.dumps({
                "big": {"recommendation": "Try another experiment.", "choices": self.choices},
            }), encoding="utf-8")
            args = argparse.Namespace(parts=[root / "s.json"], efforts=root / "e.json", out=root / "page.html",
                                      monitor_status="ok", total="2", note="", council=root / "c.json")

            def build(council: object) -> str:
                args.council.write_text(json.dumps(council), encoding="utf-8")
                args.out.unlink(missing_ok=True)
                with contextlib.redirect_stdout(io.StringIO()):
                    landing.cmd_review_page(landing.Ctx(root, "o/n"), args)
                return args.out.read_text(encoding="utf-8")

            good = {"a": opinion, "b": {"unavailable": "seat <C> failed"}, "effort:big": opinion}
            page = build(good)
            self.assertEqual(re.findall(r'data-pick="([^"]+)"', page),
                             ["a", "council:a", "effort:big", "council:effort:big", "b", "clean"])
            self.assertEqual(
                self._picker_choices(page, "a"),
                [
                    ("approve", "Approve"),
                    ("approve-follow-council", "Approve and follow the council's recommendation"),
                    ("approve-follow-council-confident", "Go with the council's opinion where they are confident"),
                ],
            )
            self.assertEqual(self._picker_choices(page, "b"), [("approve", "Approve")])
            self.assertEqual(self._picker_choices(page, "clean"), [("approve", "Approve")])
            self.assertEqual(
                [v for v, _ in self._picker_choices(page, "council:a")],
                ["agree", "partly", "disagree", "skip"],
            )
            self.assertEqual(
                [v for v, _ in self._picker_choices(page, "council:effort:big")],
                ["agree", "partly", "disagree", "skip"],
            )
            self.assertEqual(
                [v for v, _ in self._picker_choices(page, "effort:big")],
                ["continue", "reconsider", "pause", "finish"],
            )
            self.assertEqual(page.count('data-value="approve"'), 3)
            for text in ("The &lt;gap&gt;", "Leave &lt;it&gt;.", "Rare &amp; mild.", "&lt;said&gt;",
                         '<span class="badge amber">tentative</span>', "seat &lt;C&gt; failed",
                         "Approve and follow the council's recommendation",
                         "Go with the council's opinion where they are confident"):
                self.assertIn(text, page)
            self.assertNotIn("afterword", page)

            (root / "empty.md").write_text("# T\n", encoding="utf-8")
            bad_item = {**opinion, "items": [{**opinion["items"][0], "outcome": "sure"}]}
            for council, message in (
                (None, "--council must be a JSON object"),
                ({"a": opinion, "b": opinion}, r"missing: \['effort:big'\]"),
                ({**good, "zed": opinion}, r"not expected: \['zed'\]"),
                ({**good, "clean": opinion}, r"not expected: \['clean'\]"),
                ({**good, "a": bad_item}, "outcome must be one of"),
                ({**good, "a": {**opinion, "items": []}}, "items must be a non-empty list"),
                ({**good, "a": {"items": opinion["items"]}}, "expected the fields"),
                ({**good, "a": {**opinion, "record": "gone.md"}}, "cannot read the council record"),
                ({**good, "a": {**opinion, "record": "empty.md"}}, "no members' answers"),
            ):
                with self.subTest(message), self.assertRaisesRegex(landing.Refusal, message):
                    build(council)
                self.assertFalse(args.out.exists())

    def test_standalone_plan_with_available_council_opinion_gets_council_buttons_and_tldr(self):
        """The visible action and submitted choice must agree. A mislabeled card could authorize unintended work.

        Specified: for a standalone plan with an available council opinion alongside a clean plan, `review_page` adds
        `approve-follow-council` and `approve-follow-council-confident` to the opinionated plan's picker only, keeps
        `council:<slug>` limited to `agree`/`partly`/`disagree`/`skip`, and includes TL;DR text explaining all three
        plan choices and the separate feedback box; when `council` is empty (all plans clean), that council TL;DR block
        is omitted.
        """
        plans = [
            dict(slug="solo-with-leftover", prs=[1], summary="s1", done="d1",
                 leftovers=[{"text": "minor gap", "decision_needed": False}]),
            dict(slug="solo-clean", prs=[2], summary="s2", done="d2", leftovers=[]),
        ]
        reports = {"solo-with-leftover": "r1", "solo-clean": "r2"}
        opinion = {
            "record": "rec.md",
            "items": [{"about": "gap", "outcome": "confident", "opinion": "Leave it."}],
            "why": "Clear.",
            "differed": "Nowhere.",
        }
        records = {"rec.md": "# R\n\n## Members' answers\n\nAll agreed.\n"}
        page = landing.review_page(
            plans, reports, "o/n", "ok", "2", "",
            efforts={}, council={"solo-with-leftover": opinion}, council_records=records,
        )
        self.assertEqual(
            self._picker_choices(page, "solo-with-leftover"),
            [
                ("approve", "Approve"),
                ("approve-follow-council", "Approve and follow the council's recommendation"),
                ("approve-follow-council-confident", "Go with the council's opinion where they are confident"),
            ],
        )
        # The badges tell the reviewer which recommendations a click authorizes. Check the visible
        # distinction against the action value even when this particular opinion is entirely confident.
        confident = '<span class="badge green">confident</span>'
        tentative = '<span class="badge amber">tentative</span>'
        self.assertIn(f"<strong>gap</strong> {confident}", page)
        self.assertEqual(
            re.findall(
                r'<article class="option" data-value="([^"]+)"[^>]*>'
                r'<strong>([^<]+)</strong><span>(.*?)</span></article>',
                page,
            ),
            [
                ("approve", "Approve", "Close this plan as it stands."),
                ("approve-follow-council", "Approve + follow council", f"{confident} + {tentative}"),
                ("approve-follow-council-confident", "Approve + follow council", f"{confident} only"),
                ("approve", "Approve", "Close this plan as it stands."),
            ],
        )
        self.assertEqual(self._picker_choices(page, "solo-clean"), [("approve", "Approve")])
        self.assertEqual(
            [v for v, _ in self._picker_choices(page, "council:solo-with-leftover")],
            ["agree", "partly", "disagree", "skip"],
        )
        self.assertIn("<strong>Approve and follow the council's recommendation</strong>", page)
        self.assertIn("<strong>Go with the council's opinion where they are confident</strong>", page)
        self.assertIn("still change nothing on their own", page)

        clean_only = landing.review_page(
            [plans[1]], {"solo-clean": "r2"}, "o/n", "ok", "1", "",
            efforts={}, council={}, council_records={},
        )
        self.assertEqual(self._picker_choices(clean_only, "solo-clean"), [("approve", "Approve")])
        self.assertNotIn("Approve and follow the council's recommendation", clean_only)
        self.assertNotIn("Council's opinion", clean_only)

    def test_interleaved_effort_and_standalone_plans_group_by_oldest_plan(self):
        """Landed plans from one effort often interleave with standalone plans or another effort in `REPORTS.md`.

        Specified: `review_page` groups every plan belonging to an effort under one up-front effort `h2` (preserving
        oldest-first order within the effort), orders top-level effort groups and standalone `h2` plans by their oldest
        plan in the input, matches that grouped order in the "At a glance" overview table with escaped effort and
        summary text, places one `effort:<effort-slug>` picker after all plans in each effort with the earlier-decision
        caveat intact, and keeps standalone plans free of effort headings or pickers.
        """
        plans = [
            dict(slug="solo-0", prs=[1], summary="first <solo>", done="d0", leftovers=[]),
            dict(slug="alpha-1", prs=[2], summary="a1", done="da1", leftovers=[]),
            dict(slug="solo-1", prs=[3], summary="mid solo", done="d1", leftovers=[]),
            dict(slug="beta-1", prs=[4], summary="b1", done="db1", leftovers=[]),
            dict(slug="alpha-2", prs=[5], summary="a2", done="da2", leftovers=[]),
            dict(slug="solo-2", prs=[6], summary="last solo", done="d2", leftovers=[]),
            dict(slug="beta-2", prs=[7], summary="b2", done="db2", leftovers=[]),
        ]
        reports = {p["slug"]: f"report for {p['slug']}" for p in plans}
        efforts = {
            "alpha-1": ("alpha", "Alpha & Co"),
            "alpha-2": ("alpha", "Alpha & Co"),
            "beta-1": ("beta", "Beta"),
            "beta-2": ("beta", "Beta"),
        }
        effort_summaries = {
            "alpha": {"recommendation": "Extend Alpha.", "status": "1 in flight", "choices": self.choices},
            "beta": {"recommendation": "Pause Beta for walkthrough.", "choices": self.choices},
        }
        page = landing.review_page(
            plans, reports, "o/n", "ok", "7", "",
            efforts=efforts, effort_summaries=effort_summaries,
        )
        self.assertEqual(
            re.findall(r'data-pick="([^"]+)"', page),
            [
                "solo-0",
                "alpha-1",
                "alpha-2",
                "effort:alpha",
                "solo-1",
                "beta-1",
                "beta-2",
                "effort:beta",
                "solo-2",
            ],
        )
        # The "At a glance" table follows the grouped order (alpha-2 moves beside alpha-1) and escapes cell values.
        table_match = re.search(r"<tbody>(.*?)</tbody>", page)
        self.assertIsNotNone(table_match)
        table_body = table_match.group(1)
        self.assertEqual(
            re.findall(r'href="#plan-([^"]+)"', table_body),
            ["solo-0", "alpha-1", "alpha-2", "solo-1", "beta-1", "beta-2", "solo-2"],
        )
        self.assertIn('<td><a href="#effort-alpha">Alpha &amp; Co</a></td>', table_body)
        self.assertIn('<td><span class="muted">Standalone</span></td>', table_body)
        self.assertIn("<td>first &lt;solo&gt;</td>", table_body)
        # Reopened-review semantics: blank picker copy must keep the earlier-settled-decision caveat.
        self.assertIn("keeps any earlier decision in effect", page)
        # Top-level h2 sections start with "At a glance", then follow each top-level item's oldest plan.
        h2s = re.findall(r"<h2[^>]*>(.*?)</h2>", page)
        self.assertEqual(
            h2s,
            [
                "At a glance",
                "solo-0",
                '<span class="badge blue">Effort</span> <a href="https://github.com/o/n/blob/main/efforts/alpha.md">Alpha &amp; Co</a>',
                "solo-1",
                '<span class="badge blue">Effort</span> <a href="https://github.com/o/n/blob/main/efforts/beta.md">Beta</a>',
                "solo-2",
            ],
        )
        # Each effort's plans and single closing decision picker sit strictly before the next top-level section.
        self.assertLess(page.index('<h2 id="plan-solo-0">solo-0</h2>'), page.index('<h2 id="effort-alpha">'))
        self.assertLess(page.index('<h2 id="effort-alpha">'), page.index('<h3 id="plan-alpha-1">alpha-1</h3>'))
        self.assertLess(page.index('<h3 id="plan-alpha-1">alpha-1</h3>'), page.index('<h3 id="plan-alpha-2">alpha-2</h3>'))
        self.assertLess(page.index('data-pick="alpha-2"'), page.index('data-pick="effort:alpha"'))
        self.assertLess(page.index('data-pick="effort:alpha"'), page.index('<h2 id="plan-solo-1">solo-1</h2>'))
        self.assertLess(page.index('<h2 id="plan-solo-1">solo-1</h2>'), page.index('<h2 id="effort-beta">'))
        self.assertLess(page.index('<h2 id="effort-beta">'), page.index('<h3 id="plan-beta-1">beta-1</h3>'))
        self.assertLess(page.index('<h3 id="plan-beta-1">beta-1</h3>'), page.index('<h3 id="plan-beta-2">beta-2</h3>'))
        self.assertLess(page.index('data-pick="effort:beta"'), page.index('<h2 id="plan-solo-2">solo-2</h2>'))
        self.assertIn('data-pick="effort:alpha" data-label="Effort: Alpha &amp; Co"', page)
        self.assertIn('data-pick="effort:beta" data-label="Effort: Beta"', page)


class Repo(unittest.TestCase):
    def test_github_remotes(self):
        self.assertEqual(landing.parse_github_repo("https://github.com/o/n.git"), "o/n")
        self.assertEqual(landing.parse_github_repo("git@github.com:o/n.x.git"), "o/n.x")
        self.assertIsNone(landing.parse_github_repo("https://example.com/o/n"))


if __name__ == "__main__":
    unittest.main()
