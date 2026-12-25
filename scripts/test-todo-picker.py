#!/usr/bin/env python3
"""Tests for scripts/todo-picker.py, the checklist page behind the "todo planning flow".

The page is only useful if the code the maintainer pastes back names exactly the entries they ticked, and if it never
offers an entry that is gone or already planned. These tests pin the parts that decide that: how TODO.md buckets and
entries are read, how a stale or incomplete summaries file is refused, and how summaries are escaped into the page.
Serving and the browser-side clipboard code are not covered; they are small and checked by opening the page.

Run with `python3 scripts/test-todo-picker.py`; stdlib only, no network.
"""

from __future__ import annotations

import contextlib
import importlib.util
import io
import json
import pathlib
import sys
import tempfile
import unittest

SCRIPT = pathlib.Path(__file__).resolve().parent / "todo-picker.py"


def load_picker():
    """Import todo-picker.py, whose hyphenated name rules out a plain import."""
    spec = importlib.util.spec_from_file_location("todo_picker", SCRIPT)
    module = importlib.util.module_from_spec(spec)
    # dataclasses resolves string annotations through sys.modules, so the module must be registered before it runs.
    sys.modules["todo_picker"] = module
    spec.loader.exec_module(module)
    return module


picker = load_picker()

# A TODO.md shaped like the real one: an intro, a bucket with a wrapped plan reference, a bucket with subheadings and an
# entry without a bold handle, and a nested bullet that belongs to its parent.
TODO = """# TODO

Intro paragraph.

## Near term

- **Alpha thing.** Do the alpha thing, which needs `code` and
  wraps onto a second line.

- **Planned thing.** Already has a plan. Plan:
  `plans/queue/planned-thing.md`.

- **Beta thing.** Short.
  - a nested bullet that is part of beta

## Maybe later

### Small

- An entry without a handle.

### Large

- **Gamma.** Big.
"""


def filled(doc: dict) -> dict:
    """Fill a skeleton's labels and summaries the way an agent would, deriving each label from its key."""
    for entry in doc["entries"]:
        entry["label"] = entry["key"].rstrip(".")
        entry["tldr"] = "Summary of " + entry["key"]
    return doc


class ParsingTest(unittest.TestCase):
    """How buckets and entries are read; the keys tie the skeleton to the served page."""

    def test_provenance_survives_a_second_assignment(self):
        """A decision from an earlier plan stays selectable until a plan actually takes it on."""
        source = "## Immediate\n- **Revisit.** From plan `old`."
        doc, _ = picker.skeleton(source, "Immediate")
        self.assertEqual([item["key"] for item in doc["entries"]], ["Revisit."])
        assigned = source + " Plan:\n  `plans/queue/new.md`."
        self.assertEqual(picker.parse_bucket(assigned, "Immediate")[0].plan, "new")
        with self.assertRaisesRegex(picker.PickerError, "one final"):
            picker.parse_bucket(assigned + " Plan: `plans/queue/another.md`.", "Immediate")
        with self.assertRaisesRegex(picker.PickerError, "nested"):
            picker.parse_bucket(assigned + "\n  - more work", "Immediate")
        for broken in ("(Plan: `plans/queue/x.md`.)", "**Plan:** `plans/queue/x.md`.", "**Plan**: `plans/queue/x.md`."):
            with self.assertRaisesRegex(picker.PickerError, "one final"):
                picker.parse_bucket(source + " " + broken, "Immediate")
        for broken in ("**Effort:** `efforts/x.md`.", "**Effort**: `efforts/x.md`."):
            with self.assertRaisesRegex(picker.PickerError, "one Effort"):
                picker.parse_bucket(source + " " + broken, "Immediate")

    def test_a_line_of_spaces_after_a_plan_link_is_blank(self):
        """An invisible trailing line must not turn a well-placed assignment into a refusal.

        Specified: a line of only spaces, at an entry's indentation, changes nothing about the entry before it.
        """
        assigned = "## Immediate\n- **Taken.** Do it. Plan: `plans/queue/new.md`.\n"
        entries = picker.parse_bucket(assigned + "  \n- **Next.** More.\n", "Immediate")
        self.assertEqual([(entry.key, entry.plan) for entry in entries], [("Taken.", "new"), ("Next.", None)])

    def test_a_file_left_for_review_does_not_count_as_a_queued_plan(self):
        """Checking file existence alone would hide a leftover from landing until report approval."""
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            queue = root / "plans/queue"
            queue.mkdir(parents=True)
            index = queue / "INDEX.md"
            index.write_text("- [held] `planned-thing.md` — later\n", encoding="utf-8")
            with self.assertRaisesRegex(picker.PickerError, "no queued plan planned-thing"):
                picker.check_board(root, TODO)
            (queue / "planned-thing.md").touch()
            picker.check_board(root, TODO)
            index.write_text("", encoding="utf-8")
            with self.assertRaisesRegex(picker.PickerError, "no queued plan planned-thing"):
                picker.check_board(root, TODO)

    def test_bucket_names_match_loosely(self):
        """The maintainer names buckets from memory, so case and punctuation must not matter."""
        self.assertEqual(picker.resolve_bucket(TODO, "near-term"), "Near term")
        self.assertEqual(picker.resolve_bucket(TODO, "MAYBE LATER"), "Maybe later")
        with self.assertRaises(picker.PickerError):
            picker.resolve_bucket(TODO, "someday")

    def test_entries_keys_plans_and_groups(self):
        """Bold handles are keys, wrapped plan references are found, nested bullets stay inside their parent."""
        entries = picker.parse_bucket(TODO, "Near term")
        self.assertEqual([e.key for e in entries], ["Alpha thing.", "Planned thing.", "Beta thing."])
        self.assertEqual([e.plan for e in entries], [None, "planned-thing", None])
        self.assertIn("wraps onto a second line", entries[0].text)
        self.assertIn("nested bullet", entries[2].text)

        later = picker.parse_bucket(TODO, "Maybe later")
        self.assertEqual([(e.key, e.group) for e in later], [("An entry without a handle.", "Small"), ("Gamma.", "Large")])

    def test_skeleton_leaves_out_planned_entries(self):
        """plans/AGENTS.md never plans an entry twice, so the page must not offer one that already has a plan."""
        doc, planned = picker.skeleton(TODO, "near term")
        self.assertEqual([e["key"] for e in doc["entries"]], ["Alpha thing.", "Beta thing."])
        self.assertEqual([e.key for e in planned], ["Planned thing."])


class EffortsTest(unittest.TestCase):
    """Exercise the handoff from a TODO to a plan and back to the maintainer using real files."""

    def setUp(self):
        """Start with an empty queue so no sibling test can supply a missing assignment."""
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = pathlib.Path(tmp.name)
        self.queue = self.root / "plans/queue"
        self.queue.mkdir(parents=True)
        self.index = self.queue / "INDEX.md"
        self.index.touch()
        self.reports = self.root / "plans/REPORTS.md"
        self.reports.touch()
        (self.root / "efforts").mkdir()
        self.brief = self.root / "efforts/connect.md"
        self.brief.write_text("# Connect\n\nStatus: open\n", encoding="utf-8")
        self.step = "## Immediate\n- **First.** From plan `old`. Effort:\n  `efforts/connect.md`."
        self.plan = self.queue / "first.md"
        self.queued = "- [pending] `first.md` — connect\n"
        self.assigned = self.step + " Plan: `plans/queue/first.md`."

    def test_abandonment_keeps_only_the_stale_source_out_of_selection(self):
        """A source decision in one bucket must not strand a different bucket or offer duplicate work."""
        path = self.root / "TODO.md"
        path.write_text(self.assigned + "\n## Other\n- **Second.** Still available.", encoding="utf-8")
        args = ["--todo", str(path)]
        with contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(picker.main(args + ["check"]), 1)
        with contextlib.redirect_stderr(io.StringIO()) as err, contextlib.redirect_stdout(io.StringIO()) as out:
            self.assertEqual(picker.main(args + ["skeleton", "--bucket", "Other"]), 0)
        self.assertIn("no queued plan first", err.getvalue())
        self.assertEqual([row["key"] for row in json.loads(out.getvalue())["entries"]], ["Second."])
        with contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(picker.check_board(self.root, self.assigned, strict=False)["connect"].state, "check source")
        self.assertEqual(picker.skeleton(self.assigned, "Immediate")[0]["entries"], [])

    def test_broken_effort_leaves_ordinary_items_selectable(self):
        """Discovery can still offer ordinary work without trusting an ambiguous effort list."""
        path = self.root / "TODO.md"
        path.write_text(self.step + "\n- **Ordinary.** Other work.", encoding="utf-8")
        self.brief.unlink()
        with contextlib.redirect_stderr(io.StringIO()) as err, contextlib.redirect_stdout(io.StringIO()) as out:
            self.assertEqual(picker.main(["--todo", str(path), "skeleton", "--bucket", "Immediate"]), 0)
        self.assertIn("missing effort connect", err.getvalue())
        self.assertEqual([entry["key"] for entry in json.loads(out.getvalue())["entries"]], ["Ordinary."])

    def test_multiple_todos_and_plans_allowed_while_open(self):
        """An effort sizes its horizon by confidence rather than a single-step cap, while still enforcing
        openness and matching links between TODOs and plans.

        Verifies that multiple unplanned TODOs across buckets, multiple queued plans, a merged plan covering
        several linked TODOs, and a mix of in-review, queued and unplanned items all pass check_board and
        report every item accurately, while paused/finished efforts and missing briefs are still refused.
        """
        self.assertEqual(picker.skeleton(self.step, "Immediate")[0]["entries"][0]["effort"], "connect")
        multi_todo = self.step + "\n## Later\n- **Second.** Effort: `efforts/connect.md`."
        effort = picker.check_board(self.root, multi_todo)["connect"]
        self.assertEqual(effort.state, "todo")
        self.assertEqual(
            effort.unplanned_todos,
            [{"bucket": "Immediate", "key": "First."}, {"bucket": "Later", "key": "Second."}],
        )

        # Two queued plans (one covering two linked TODOs), two valid unplanned siblings in one bucket, a third
        # unplanned sibling in another bucket, one report in review, and one dangling sibling.
        self.index.write_text(
            "- [pending] `first.md` — connect part 1\n- [held] `second.md` — connect part 2\n",
            encoding="utf-8",
        )
        (self.queue / "first.md").write_text("## Effort\n\n`efforts/connect.md`\n", encoding="utf-8")
        (self.queue / "second.md").write_text("## Effort\n\n`efforts/connect.md`\n", encoding="utf-8")
        (self.queue / "landed.md").write_text("## Effort\n\n`efforts/connect.md`\n", encoding="utf-8")
        self.reports.write_text("- [`landed`](reports/landed.report.md) landed 2026-10-01 in #1: done\n", encoding="utf-8")
        mixed_todo = (
            self.assigned
            + "\n- **First-b.** Effort: `efforts/connect.md`. Plan: `plans/queue/first.md`."
            + "\n## Later\n- **Third.** Effort: `efforts/connect.md`."
            + "\n- **Fourth.** Effort: `efforts/connect.md`."
        )
        mixed = picker.check_board(self.root, mixed_todo)["connect"]
        self.assertEqual(mixed.state, "review")
        self.assertEqual(mixed.review_plans, ["landed"])
        self.assertEqual(
            mixed.plans,
            [{"slug": "first", "queue_state": "pending"}, {"slug": "second", "queue_state": "held"}],
        )
        self.assertEqual(
            mixed.unplanned_todos,
            [{"bucket": "Later", "key": "Third."}, {"bucket": "Later", "key": "Fourth."}],
        )
        self.assertEqual(mixed.stale_todos, [])

        # Adding a dangling sibling escalates `state` to `check source` while keeping all four lists intact,
        # refuses strict `check`, and still leaves the valid same-bucket siblings selectable in `skeleton`.
        mixed_with_stale = (
            mixed_todo + "\n- **Stale.** Effort: `efforts/connect.md`. Plan: `plans/queue/abandoned.md`."
        )
        with self.assertRaisesRegex(picker.PickerError, "no queued plan abandoned"):
            picker.check_board(self.root, mixed_with_stale, strict=True)
        with contextlib.redirect_stderr(io.StringIO()) as err:
            stale_mixed = picker.check_board(self.root, mixed_with_stale, strict=False)["connect"]
        self.assertIn("no queued plan abandoned", err.getvalue())
        self.assertEqual(stale_mixed.state, "check source")
        self.assertEqual(stale_mixed.review_plans, ["landed"])
        self.assertEqual(
            stale_mixed.plans,
            [{"slug": "first", "queue_state": "pending"}, {"slug": "second", "queue_state": "held"}],
        )
        self.assertEqual(
            stale_mixed.unplanned_todos,
            [{"bucket": "Later", "key": "Third."}, {"bucket": "Later", "key": "Fourth."}],
        )
        self.assertEqual(
            stale_mixed.stale_todos,
            [{"bucket": "Later", "key": "Stale.", "plan": "abandoned"}],
        )
        todo_path = self.root / "TODO.md"
        todo_path.write_text(mixed_with_stale, encoding="utf-8")
        with contextlib.redirect_stderr(io.StringIO()), contextlib.redirect_stdout(io.StringIO()) as out:
            self.assertEqual(picker.main(["--todo", str(todo_path), "skeleton", "--bucket", "Later"]), 0)
        self.assertEqual(
            [row["key"] for row in json.loads(out.getvalue())["entries"]],
            ["Third.", "Fourth."],
        )

        # Reset queue/reports and verify paused/finished/missing rules still hold.
        self.index.write_text("", encoding="utf-8")
        self.reports.write_text("", encoding="utf-8")
        for name in ("first.md", "second.md", "landed.md"):
            (self.queue / name).unlink()
        for status in ("paused", "finished"):
            self.brief.write_text(f"# Connect\n\nStatus: {status}\n", encoding="utf-8")
            self.assertEqual(picker.check_board(self.root, "")["connect"].state, status)
            with self.assertRaisesRegex(picker.PickerError, "is " + status):
                picker.check_board(self.root, self.step)
        self.brief.unlink()
        with self.assertRaisesRegex(picker.PickerError, "missing effort"):
            picker.check_board(self.root, self.step)

    def test_ambiguous_links_and_briefs_are_never_offered_as_ordinary_work(self):
        """Misplacing a link or writing a second status must not sever the step from its constraints."""
        for broken in (self.step[:-1], self.step + " Effort: `efforts/connect.md`.", self.step + "\n  - more"):
            with self.assertRaisesRegex(picker.PickerError, "one Effort"):
                picker.skeleton(broken, "Immediate")
        for broken in ("Status: open", "# Test\nStatus: other", "# Test\nStatus: open\nStatus: paused"):
            self.brief.write_text(broken, encoding="utf-8")
            with self.assertRaisesRegex(picker.PickerError, "invalid effort"):
                picker.check_board(self.root, self.step)

    def test_only_a_status_outside_code_blocks_counts(self):
        """A brief may quote a log or a template without breaking the board or lending it a status.

        Specified: a fenced `Status:` line is ignored beside a real one, and does not make up for a missing one.
        """
        self.brief.write_text("# Connect\n\nStatus: open\n\n```\nStatus: 200 OK\n```\n", encoding="utf-8")
        self.assertEqual(picker.read_efforts(self.root)["connect"].disposition, "open")
        self.brief.write_text("# Connect\n\n```\nStatus: open\n```\n", encoding="utf-8")
        with self.assertRaisesRegex(picker.PickerError, "invalid effort connect.md"):
            picker.read_efforts(self.root)

    def test_a_plan_with_an_open_code_block_is_refused(self):
        """An unclosed fence hides the sections below it, and a hidden link would skip the effort's record at review.

        Specified: the refusal names the plan, also when it is one of the plans selected for review. A plan that was
        not selected is not read.
        """
        self.plan.write_text("```\nexample\n\n## Effort\n\n`efforts/connect.md`\n", encoding="utf-8")
        for selected in (None, {"first"}):
            with self.assertRaisesRegex(picker.PickerError, "first.md: unclosed code block"):
                picker.plan_links(self.queue, selected)
        self.assertEqual(picker.plan_links(self.queue, {"other"}), {})

    def test_examples_never_claim_an_effort(self):
        """A quoted template can appear anywhere in a plan. Only a real, unambiguous section binds."""
        example = "~~~md\n## Effort\n\n`efforts/example.md`\n~~~\n"
        self.index.write_text(self.queued, encoding="utf-8")
        self.plan.write_text(example, encoding="utf-8")
        self.assertEqual(picker.check_board(self.root, self.step)["connect"].plans, [])
        linked = example + "## Effort\n\n`efforts/connect.md`\n"
        self.plan.write_text(linked, encoding="utf-8")
        self.assertEqual(
            picker.check_board(self.root, self.assigned)["connect"].plans,
            [{"slug": "first", "queue_state": "pending"}],
        )
        with self.assertRaisesRegex(picker.PickerError, "missing effort link"):
            picker.check_board(self.root, "## Immediate\n- **First.** Plan: `plans/queue/first.md`.")
        self.plan.write_text(linked + "`efforts/extra.md`\n", encoding="utf-8")
        with self.assertRaisesRegex(picker.PickerError, "invalid or missing effort"):
            picker.check_board(self.root, self.assigned)

    def test_follow_up_and_approval_without_a_todo(self):
        """A plan carries its effort link through review and follow-up even after its TODO is removed,
        while allowing new linked TODOs or sibling plans to exist alongside a plan awaiting review.
        """
        def check(todo=""):
            return picker.check_board(self.root, todo)["connect"]

        self.assertEqual(check(self.step).state, "todo")
        self.index.write_text(self.queued, encoding="utf-8")
        self.plan.touch()
        # A TODO claiming effort `connect` and queued plan `first` must fail when `first` lacks `## Effort`.
        with self.assertRaisesRegex(picker.PickerError, "does not link to effort connect"):
            check(self.assigned)
        # Also refuse when the plan links to a different effort than the TODO.
        (self.root / "efforts/other.md").write_text("# Other\n\nStatus: open\n", encoding="utf-8")
        self.plan.write_text("## Effort\n\n`efforts/other.md`\n", encoding="utf-8")
        with self.assertRaisesRegex(picker.PickerError, "does not link to effort connect"):
            check(self.assigned)
        self.plan.write_text("## Effort\n\n`efforts/connect.md`\n", encoding="utf-8")
        self.assertEqual(check(self.assigned).state, "queued")
        self.assertEqual(check(self.assigned).plans, [{"slug": "first", "queue_state": "pending"}])
        self.index.write_text("", encoding="utf-8")
        self.reports.write_text("- [`first`](reports/first.report.md) landed 2026-10-01 in #1: done\n", encoding="utf-8")
        self.assertEqual(check().state, "review")
        self.assertEqual(check().review_plans, ["first"])
        for status in ("paused", "finished"):
            self.brief.write_text(f"# Connect\n\nStatus: {status}\n", encoding="utf-8")
            self.assertEqual(check().state, "review")
        self.brief.write_text("# Connect\n\nStatus: open\n", encoding="utf-8")
        # An unplanned linked TODO is valid alongside a plan awaiting review.
        with_next = check(self.step)
        self.assertEqual(with_next.state, "review")
        self.assertEqual(with_next.review_plans, ["first"])
        self.assertEqual(with_next.unplanned_todos, [{"bucket": "Immediate", "key": "First."}])
        self.reports.write_text("", encoding="utf-8")
        self.index.write_text(self.queued, encoding="utf-8")
        self.assertEqual(check().state, "queued")
        self.index.write_text("", encoding="utf-8")
        self.plan.unlink()
        self.assertEqual(check().state, "reassess")


class ValidationTest(unittest.TestCase):
    """A summaries file is served only if it still matches TODO.md exactly."""

    def test_filled_skeleton_validates(self):
        """The happy path: slugs come from labels, and groups carry through for the page's subheadings."""
        doc, _ = picker.skeleton(TODO, "Maybe later")
        bucket, items = picker.validate(TODO, filled(doc))
        self.assertEqual(bucket, "Maybe later")
        self.assertEqual([(i.slug, i.group) for i in items], [("an-entry-without-a-handle", "Small"), ("gamma", "Large")])

    def test_stale_summaries_are_refused(self):
        """An entry added to TODO.md after the skeleton must not silently go missing from the page."""
        doc, _ = picker.skeleton(TODO, "Near term")
        newer = TODO.replace("## Maybe later", "- **Delta.** New.\n\n## Maybe later")
        with self.assertRaisesRegex(picker.PickerError, "missing"):
            picker.validate(newer, filled(doc))

    def test_entry_planned_since_skeleton_is_refused(self):
        """An entry planned after the skeleton was written would otherwise be offered for planning again."""
        doc, _ = picker.skeleton(TODO, "Near term")
        planned = TODO.replace("wraps onto a second line.", "wraps onto a second line. Plan: `plans/queue/alpha.md`.")
        with self.assertRaisesRegex(picker.PickerError, "unexpected"):
            picker.validate(planned, filled(doc))

    def test_empty_summary_is_refused(self):
        """An unfilled entry would render as a bare checkbox the maintainer cannot judge."""
        doc, _ = picker.skeleton(TODO, "Near term")
        filled(doc)["entries"][1]["tldr"] = " "
        with self.assertRaisesRegex(picker.PickerError, "label and a tldr"):
            picker.validate(TODO, doc)

    def test_clashing_slugs_are_refused(self):
        """Two entries with the same slug would make the pasted code ambiguous."""
        doc, _ = picker.skeleton(TODO, "Near term")
        for entry in filled(doc)["entries"]:
            entry["label"] = "Same label"
        with self.assertRaisesRegex(picker.PickerError, "distinct"):
            picker.validate(TODO, doc)


class RenderingTest(unittest.TestCase):
    """Summaries are agent-written text and must not be able to break the page."""

    def test_inline_escapes_and_marks_code(self):
        """HTML is escaped, backtick spans become code, and a stray backtick stays literal."""
        self.assertEqual(picker.inline("a <b> & `x<y>`"), "a &lt;b&gt; &amp; <code>x&lt;y&gt;</code>")
        self.assertEqual(picker.inline("odd ` tick"), "odd ` tick")

    def test_page_carries_prefix_and_every_slug(self):
        """The copied code starts with the bucket's slug, and every item has a checkbox with its slug as value."""
        doc, _ = picker.skeleton(TODO, "Maybe later")
        bucket, items = picker.validate(TODO, filled(doc))
        page = picker.render_page(bucket, items)
        self.assertIn('data-prefix="todo-plan maybe-later:"', page)
        for item in items:
            self.assertIn(f'value="{item.slug}"', page)
        self.assertIn("<h2>Small</h2>", page)

    def test_every_item_has_a_comment_box_tied_to_its_slug(self):
        """The page's script finds an entry's comment by slug, so a missing or mislabeled box would drop a comment."""
        doc, _ = picker.skeleton(TODO, "Near term")
        bucket, items = picker.validate(TODO, filled(doc))
        page = picker.render_page(bucket, items)
        self.assertEqual(page.count("<textarea "), len(items))
        for item in items:
            self.assertIn(f'<textarea data-slug="{item.slug}"', page)


if __name__ == "__main__":
    unittest.main()
