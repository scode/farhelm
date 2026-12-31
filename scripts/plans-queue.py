#!/usr/bin/env python3
"""Own the plans queue's format and move its states with compare-and-swap commits on main.

Several executors can work through `plans/` at once, and one monitor lands what they finish (plans/AGENTS.md). What
keeps them from building or landing the same plan twice is that each plan's state lives on its line in
`plans/queue/INDEX.md` on main, and every state change is a commit made directly on main by this script, never by
hand. A landed plan leaves INDEX.md for `plans/REPORTS.md`, where it waits for the maintainer to read its report.

A commit is built on top of the main the script just read and published with a non-forced ref update, which GitHub
refuses unless it is a fast-forward. So if anyone else moved main in between, the update fails, the script reads main
again and re-checks its precondition. That makes the commit itself the lock: of two executors claiming the same plan at
the same moment, exactly one commit lands, and the other sees the line already claimed and exits 10.

NOTE: This script deliberately does very little. It knows the line grammar, the legal transitions, the invariants
between a state and the files it requires, and how to publish a commit safely. Everything that needs judgment (which
plan to pick, what a report says, whether a resumed plan is consistent) stays with the agents and the rules in
plans/AGENTS.md. It never touches the local checkout or jj state: it reads and writes the remote through `gh api`,
using the existing `gh` login, so it behaves the same from a colocated checkout or a jj workspace.

It only ever writes `plans/REPORTS.md` and paths under `plans/queue/` and `plans/reports/`, and it never
force-updates a ref.

Exit status:
  0   done (for `check` and `check-slug`: no violations)
  1   `check` found violations, or `check-slug` found the slug in history
  2   usage error
  3   error: a request failed, the result is ambiguous, or main stayed contended through every attempt
  10  the precondition does not hold (the line is not in the state the verb needs, or carries another claim id); the
      caller must re-decide rather than retry blindly

Run `scripts/test-plans-queue.py` after changing this file.
"""

from __future__ import annotations

import argparse
import base64
import dataclasses
import datetime
import hashlib
import json
import pathlib
import random
import re
import secrets
import signal
import socket
import subprocess
import sys
import tempfile
import time
from typing import Callable, Iterable, Protocol

QUEUE_DIR = "plans/queue"
REPORTS_DIR = "plans/reports"
INDEX_PATH = f"{QUEUE_DIR}/INDEX.md"
REPORTS_PATH = "plans/REPORTS.md"


def queue_owned(path: str) -> bool:
    """Whether the script owns `path`: the only files it reads into a snapshot and the only ones it may write."""
    return path == REPORTS_PATH or path.startswith((f"{QUEUE_DIR}/", f"{REPORTS_DIR}/"))


EXIT_OK = 0
EXIT_VIOLATIONS = 1
EXIT_USAGE = 2
EXIT_ERROR = 3
EXIT_PRECONDITION = 10

SLUG_RE = re.compile(r"^[a-z0-9][a-z0-9-]*$")
CLAIM_RE = re.compile(r"^[0-9a-f]{6}$")
OBJECT_ID_RE = re.compile(r"^(?:[0-9a-f]{40}|[0-9a-f]{64})$")
BRANCH_RE = re.compile(r"^[A-Za-z0-9._][A-Za-z0-9._-]*$")
REPO_RE = re.compile(r"^[A-Za-z0-9._-]+/[A-Za-z0-9._-]+$")

# One plan per physical line. INDEX.md is excluded from dprint so nothing ever rewraps it; a state change then edits
# exactly one line, which keeps its textual conflicts with planning PRs to that line.
LINE_RE = re.compile(r"^- \[(?P<state>[^\]]+)\] `(?P<slug>[^`]+)\.md` — (?P<rest>.+)$")
DEPS_RE = re.compile(r"^(?P<summary>.*?) \(after (?P<deps>`[^`]+\.md`(?:, `[^`]+\.md`)*)\)$")
DEP_ITEM_RE = re.compile(r"`([^`]+)\.md`")

# `in-flight` is an executor's claim on a plan it builds; `landing` is the monitor's claim on a complete plan it merges.
# Both carry the claim id of whoever holds them, and only that holder may move the plan on.
#
# `held` is a plan that is fully planned but that the maintainer does not want built yet. It exists so planning can
# happen whenever the maintainer has the time for it, decoupled from when the work should run: no executor ever picks a
# held plan, and only the maintainer's `unhold` makes it pending again.
SIMPLE_STATES = ("pending", "held", "blocked", "complete")

# How the script opens a Blocked section it writes for a held plan. `answer` reads it to send such a plan back on hold
# rather than to an executor: the landing monitor answers most blocks on the maintainer's behalf, and an answer that
# made a held plan pending would schedule work the maintainer had parked.
HELD_BLOCK_PREFIX = "Blocked while on hold"
CLAIM_STATES = ("in-flight", "landing")

# A landed plan's line in REPORTS.md. The link makes the file browsable on GitHub; it must name the plan's own report.
REPORT_LINE_RE = re.compile(
    r"^- \[`(?P<slug>[^`]+)`\]\(reports/(?P<link>[^)]+)\.report\.md\) landed (?P<date>\d{4}-\d{2}-\d{2}) "
    r"in (?P<prs>#\d+(?:, #\d+)*): (?P<summary>.+)$"
)
REPORTS_HEADER = (
    "# Plan reports to review\n\n"
    "One line per landed plan whose report the maintainer has not reviewed yet, oldest first. `plans/AGENTS.md` "
    "describes the review; only `scripts/plans-queue.py` changes this file. It is excluded from dprint so a line is "
    "never rewrapped.\n\n"
)


class Usage(Exception):
    """A caller mistake: bad arguments or a request the verb can never satisfy. Exit 2."""


class Precondition(Exception):
    """The queue is not in the state the verb needs. Exit 10: the caller must look again and re-decide."""


class Failure(Exception):
    """Something went wrong that the caller cannot fix by re-deciding: a request error, an ambiguous result. Exit 3."""


# --- The index ------------------------------------------------------------------------------------------------------


@dataclasses.dataclass
class Entry:
    """One plan's line in INDEX.md.

    `state` is one of SIMPLE_STATES or CLAIM_STATES; `claim` is the six-hex claim id and is set exactly when the state
    is a claim state. `deps` lists the slugs from a trailing `(after ...)` clause, in written order.
    """

    state: str
    slug: str
    summary: str
    deps: list[str]
    claim: str | None = None

    def state_text(self) -> str:
        return f"{self.state} {self.claim}" if self.claim else self.state

    def render(self) -> str:
        line = f"- [{self.state_text()}] `{self.slug}.md` — {self.summary}"
        if self.deps:
            line += " (after " + ", ".join(f"`{d}.md`" for d in self.deps) + ")"
        return line


@dataclasses.dataclass
class Landed:
    """One landed plan's line in REPORTS.md: when it landed, the PRs that landed it, and the summary it had in INDEX.md.

    The summary travels with the plan so that a follow-up can put the plan back into INDEX.md as it was described.
    The `(after ...)` clause does not travel: once a plan has landed, what it waited for is on main.
    """

    slug: str
    date: str
    prs: list[int]
    summary: str

    def render(self) -> str:
        prs = ", ".join(f"#{n}" for n in self.prs)
        return f"- [`{self.slug}`](reports/{self.slug}.report.md) landed {self.date} in {prs}: {self.summary}"


@dataclasses.dataclass
class LineFile:
    """A one-line-per-plan file (INDEX.md or REPORTS.md) split into its free-text header and its lines, in order.

    Everything before the first `- [` line is the header. Only Index's priority line is managed. After that, each
    non-blank line must follow the file's grammar. A line that does not is reported by its parser and kept
    verbatim, in place, as a string among the parsed entries, so that moving some other plan never silently deletes or
    reorders it: the problem stays visible until a person fixes it, and the line may be a plan someone mistyped.
    """

    header: str
    items: list

    @property
    def entries(self) -> list:
        return [item for item in self.items if not isinstance(item, str)]

    def find(self, slug: str):
        for entry in self.entries:
            if entry.slug == slug:
                return entry
        return None

    def remove(self, slug: str) -> None:
        self.items = [item for item in self.items if isinstance(item, str) or item.slug != slug]

    def render(self) -> str:
        lines = [item if isinstance(item, str) else item.render() for item in self.items]
        return self.header + self.metadata() + "".join(line + "\n" for line in lines)

    def metadata(self) -> str:
        """Only the queue tracks scheduling metadata. Reports keep the original summary."""
        return ""


@dataclasses.dataclass(frozen=True)
class Expedite:
    """One maintainer request. The ticket identifies one uninterrupted wait across a landing round."""

    slug: str
    mode: str = "expedited"
    ticket: str = dataclasses.field(default_factory=lambda: secrets.token_hex(8))
    stalled: bool = False


@dataclasses.dataclass
class Index(LineFile):
    """INDEX.md: every plan that has not landed (or been abandoned), with its state. `items` holds Entry lines."""

    priority: Expedite | None = None

    def waiting(self) -> Expedite | None:
        """A parked plan must never prevent its prerequisites or other runnable work from starting."""
        if self.priority:
            entry = self.find(self.priority.slug)
            if entry and entry.state == "pending" and not any(self.find(d) for d in entry.deps):
                return self.priority
        return None

    def metadata(self) -> str:
        """Older queue readers preserve the marker as free text above the first plan."""
        if self.priority:
            p = self.priority
            suffix = " stalled" if p.stalled else ""
            return f"Priority: {p.slug} {p.mode} {p.ticket}{suffix}\n"
        return ""


class Reports(LineFile):
    """REPORTS.md: every landed plan whose report the maintainer has not reviewed yet. `items` holds Landed lines."""


def parse_state(text: str) -> tuple[str, str | None]:
    """Split a bracketed state into (state, claim id). Raises ValueError for anything outside the grammar."""
    if text in SIMPLE_STATES:
        return text, None
    parts = text.split(" ")
    if len(parts) == 2 and parts[0] in CLAIM_STATES and CLAIM_RE.match(parts[1]):
        return parts[0], parts[1]
    raise ValueError(f"unknown state [{text}]")


def _split_header(text: str) -> tuple[str, list[str], int]:
    """Split a line file into its header and the raw lines after it, with the line number of the first of those."""
    lines = text.splitlines(keepends=True)
    header_end = len(lines)
    for i, line in enumerate(lines):
        if line.startswith("- ["):
            header_end = i
            break
    return "".join(lines[:header_end]), lines[header_end:], header_end + 1


def parse_reports(text: str) -> tuple[Reports, list[str]]:
    """Parse REPORTS.md as `parse_index` parses INDEX.md: well-formed lines become entries, others stay verbatim."""
    header, lines, first = _split_header(text)
    items: list[Landed | str] = []
    problems: list[str] = []
    for number, raw in enumerate(lines, start=first):
        line = raw.rstrip("\n")
        if not line.strip():
            continue
        match = REPORT_LINE_RE.match(line)
        if not match or not SLUG_RE.match(match["slug"]):
            problems.append(f"REPORTS.md line {number}: not a landed-plan line: {line[:80]}")
            items.append(line)
            continue
        if match["link"] != match["slug"]:
            problems.append(f"REPORTS.md line {number}: {match['slug']} links another plan's report")
            items.append(line)
            continue
        prs = [int(n) for n in re.findall(r"#(\d+)", match["prs"])]
        items.append(Landed(slug=match["slug"], date=match["date"], prs=prs, summary=match["summary"]))
    return Reports(header=header, items=items), problems


def read_reports(snap: "Snapshot") -> tuple[Reports, list[str]]:
    """REPORTS.md from a snapshot. A tree without one (one from before the file existed) reads as an empty file."""
    if REPORTS_PATH not in snap.files:
        return Reports(header=REPORTS_HEADER, items=[]), []
    return parse_reports(snap.read(REPORTS_PATH))


def parse_index(text: str) -> tuple[Index, list[str]]:
    """Parse INDEX.md, returning the index and a list of grammar problems (empty when the file is well formed).

    A malformed plan line is reported and kept in place as a plain string, so callers can still reason about the
    well-formed lines while rendering keeps the malformed one. The mutating verbs refuse to publish a tree whose index
    has problems that the tree they started from did not already have; see `new_violations`.
    """
    header, lines, first = _split_header(text)
    items: list[Entry | str] = []
    problems: list[str] = []
    keep = items.append

    for number, raw in enumerate(lines, start=first):
        line = raw.rstrip("\n")
        if not line.strip():
            continue
        match = LINE_RE.match(line)
        if not match:
            problems.append(f"INDEX.md line {number}: not a plan line: {line[:80]}")
            keep(line)
            continue
        try:
            state, claim = parse_state(match["state"])
        except ValueError as err:
            problems.append(f"INDEX.md line {number}: {err}")
            keep(line)
            continue
        slug = match["slug"]
        if not SLUG_RE.match(slug):
            problems.append(f"INDEX.md line {number}: bad slug {slug!r}")
            keep(line)
            continue
        summary, deps = match["rest"], []
        dep_match = DEPS_RE.match(match["rest"])
        if dep_match:
            summary = dep_match["summary"]
            deps = DEP_ITEM_RE.findall(dep_match["deps"])
        elif "(after" in match["rest"]:
            # Read as plain summary text, a mistyped clause would silently drop the dependency and let the plan start
            # before the work it was written on top of has landed.
            problems.append(f"INDEX.md line {number}: malformed (after ...) clause in {slug}")
            keep(line)
            continue
        items.append(Entry(state=state, slug=slug, summary=summary, deps=deps, claim=claim))
    priority = None
    for raw in header.splitlines(keepends=True):
        if raw.startswith("Priority:"):
            match = re.fullmatch(
                r"Priority: ([a-z0-9][a-z0-9-]*) (expedited|reserved) ([0-9a-f]{16})( stalled)?\n", raw
            )
            if not match or priority:
                problems.append("INDEX.md: malformed or duplicate priority")
                continue
            priority = Expedite(match[1], match[2], match[3], bool(match[4]))
            header = header.replace(raw, "", 1)
    index = Index(header, items, priority)
    if priority and not index.find(priority.slug):
        problems.append("INDEX.md: priority names a missing plan")
    return index, problems


# --- Plan file sections -------------------------------------------------------------------------------------------
#
# The script edits plan files only by whole `## ` sections: it appends or removes `## Blocked`, and appends dated
# entries to `## Decisions`. Headings inside fenced code blocks are not headings, which matters because plan files
# quote shell snippets and Markdown.


_FENCE_RE = re.compile(r"^ {0,3}(`{3,}|~{3,})(.*)$")


def _scan_fences(text: str) -> tuple[list[tuple[str, bool]], bool]:
    """Pair every line (with its newline) with whether it is inside fenced code; also say whether a fence is left open.

    Follows CommonMark closely enough for plan files: a fence opens with three or more backticks or tildes, and only a
    bare run of the same character at least as long closes it. So a quoted ```` ```bash ```` inside a four-backtick
    fence does not end it, and neither does an info-string line.
    """
    out: list[tuple[str, bool]] = []
    fence: str | None = None
    for line in text.splitlines(keepends=True):
        match = _FENCE_RE.match(line.rstrip("\n"))
        if fence is None and match and not (match[1][0] == "`" and "`" in match[2]):
            fence = match[1]
            out.append((line, True))
        elif (
            fence is not None
            and match
            and match[1][0] == fence[0]
            and len(match[1]) >= len(fence)
            and not match[2].strip()
        ):
            fence = None
            out.append((line, True))
        else:
            out.append((line, fence is not None))
    return out, fence is not None


def _section_spans(text: str) -> list[tuple[str, int, int]]:
    """Return (heading text, start offset, end offset) for every level-two section, ignoring fenced code."""
    spans: list[tuple[str, int, int]] = []
    offset = 0
    current: tuple[str, int] | None = None
    for line, fenced in _scan_fences(text)[0]:
        if not fenced and line.startswith("## "):
            if current is not None:
                spans.append((current[0], current[1], offset))
            current = (line[3:].strip(), offset)
        offset += len(line)
    if current is not None:
        spans.append((current[0], current[1], offset))
    return spans


def blocked_sections(text: str) -> list[tuple[int, int]]:
    return [(start, end) for heading, start, end in _section_spans(text) if heading == "Blocked"]


def remove_blocked(text: str) -> tuple[str, str]:
    """Remove the one `## Blocked` section; return (new text, the section's body without its heading)."""
    spans = blocked_sections(text)
    if len(spans) != 1:
        raise Precondition(f"expected exactly one ## Blocked section, found {len(spans)}")
    start, end = spans[0]
    section = text[start:end]
    body = section.split("\n", 1)[1] if "\n" in section else ""
    tail = text[end:]
    remaining = text[:start].rstrip("\n") + "\n" + ("\n" + tail if tail else "")
    return remaining, body.strip("\n")


def append_section(text: str, heading: str, body: str, level: int = 2) -> str:
    """Append a section with the given heading at the end of `text`. Plan files use level two (`## Blocked`); reports
    keep their own sections at level three, so the Landing section a lander adds is `### Landing`."""
    return text.rstrip("\n") + f"\n\n{'#' * level} {heading}\n\n" + body.strip("\n") + "\n"


def append_decision(text: str, entry: str) -> str:
    """Append a dated entry to `## Decisions`, creating the section at the end of the file on first use.

    Decisions are append-only: an existing entry is never rewritten, because a later executor reads the whole history
    to know what the maintainer decided and in which order.
    """
    spans = [(start, end) for heading, start, end in _section_spans(text) if heading == "Decisions"]
    if not spans:
        return append_section(text, "Decisions", entry)
    if len(spans) > 1:
        raise Failure("plan file has more than one ## Decisions section")
    _, end = spans[0]
    head = text[:end].rstrip("\n") + "\n\n" + entry.strip("\n") + "\n"
    tail = text[end:]
    return head + ("\n" + tail if tail else "")


def splice_problems(text: str, section_level: int = 2) -> list[str]:
    """Why text cannot be spliced in as the body of a section at `section_level`: a heading at that level or higher,
    or an open fence.

    Text the script splices into a plan file (a blocked question, a decision) goes under a `##` heading: a `## Options`
    heading inside a question would end the `## Blocked` section early, and answering it would then remove only half
    the question and leave the rest stranded in the plan body. Landing notes go under a report's `### Landing`, so
    there `###` is refused too: it would split the Landing section into siblings. An unclosed fence hides every later
    heading the same way, so the next `block` could not find its own section.
    """
    lines, open_fence = _scan_fences(text)
    deeper = "#" * (section_level + 1)
    found = []
    for position, (line, fenced) in enumerate(lines):
        if fenced:
            continue
        # Formatting can normalize indented ATX and setext headings into
        # sibling sections. An underline after text can end our section;
        # a separator after a blank line cannot and remains permitted.
        atx = re.match(r"^ {0,3}(#{1,6})(?:[ \t]|$)", line.rstrip("\n"))
        setext = re.match(r"^ {0,3}(=+|-+)[ \t]*$", line.rstrip("\n"))
        setext_level = 1 if setext and setext[1].startswith("=") else 2
        follows_text = position > 0 and not lines[position - 1][1] and bool(lines[position - 1][0].strip())
        if (atx and len(atx[1]) <= section_level) or (setext and follows_text and setext_level <= section_level):
            found.append(f"heading too high for a spliced section (use {deeper} or deeper): {line.strip()}")
    if open_fence:
        # An unclosed fence would swallow every heading after it once spliced, including a later ## Blocked.
        found.append("a code fence that is never closed")
    return found


def quote(body: str) -> str:
    return "\n".join(("> " + line) if line.strip() else ">" for line in body.strip("\n").splitlines())


# --- Content checks -----------------------------------------------------------------------------------------------

_HYGIENE_PATTERNS = ("/home/", "/Users/", "/tmp/", "/private/")


def hygiene_problems(text: str, hostnames: Iterable[str]) -> list[str]:
    """Find text that would leak local environment details into the public repository.

    This is a backstop, not the rule: plans/AGENTS.md asks for reports and questions without local paths or host
    names, and the cold readers check for it. The script refuses content that matches so a slip cannot land on main
    unreviewed (bookkeeping commits skip PR review). It cannot see a user name, because the repository's own owner
    name appears legitimately in URLs.
    """
    problems = []
    names = [h for h in hostnames if len(h) >= 4]
    for number, line in enumerate(text.splitlines(), start=1):
        for pattern in _HYGIENE_PATTERNS:
            if pattern in line:
                problems.append(f"line {number} contains {pattern!r}: {line.strip()[:100]}")
        for name in names:
            if re.search(rf"(?<![A-Za-z0-9_-]){re.escape(name)}(?![A-Za-z0-9_-])", line, re.IGNORECASE):
                problems.append(f"line {number} contains the host name: {line.strip()[:100]}")
    return problems


def local_hostnames() -> list[str]:
    full = socket.gethostname()
    return sorted({full, full.split(".")[0]})


# --- Snapshots and invariants ---------------------------------------------------------------------------------------


@dataclasses.dataclass
class Snapshot:
    """The queue's files at one point: a local tree, or a commit on the remote.

    `files` maps plans/REPORTS.md and every path under plans/queue/ and plans/reports/ to an opaque version token (the
    blob id for a remote snapshot, the content hash for a local one); `read` returns a file's text. Reads are lazy
    because a remote read is one API call per file and most checks need only the index.
    """

    files: dict[str, str]
    read: Callable[[str], str]


def plan_path(slug: str) -> str:
    return f"{QUEUE_DIR}/{slug}.md"


def report_path(slug: str) -> str:
    return f"{REPORTS_DIR}/{slug}.report.md"


def violations(snapshot: Snapshot, content_for: set[str] | None = None) -> list[str]:
    """List every invariant the snapshot breaks.

    `content_for` limits the content-dependent checks (the Blocked section) to the named plan slugs; None checks all.
    The mutating verbs pass only the plans they touch, since every other plan file was checked when it was written and
    reading them all would cost one request each.

    Invariants: both line files parse; no slug is listed twice, in one file or across both; every line has a plan file
    and every plan file has a line in one of them; a report exists for `complete` and `landing` plans and for every
    landed plan, and for no plan that is not listed; a plan has a `## Blocked` section exactly when it is blocked
    (never more than one, and never once landed); dependencies name neither the plan itself nor form a cycle among
    listed plans. A dependency on a slug not in INDEX.md is allowed: that is how a satisfied dependency looks.
    """
    if INDEX_PATH not in snapshot.files:
        return [f"{INDEX_PATH} is missing"]
    index, problems = parse_index(snapshot.read(INDEX_PATH))
    reports, report_problems = read_reports(snapshot)
    found = list(problems) + report_problems
    seen: set[str] = set()
    for entry in index.entries:
        if entry.slug in seen:
            found.append(f"{entry.slug}: listed more than once")
        seen.add(entry.slug)
        if plan_path(entry.slug) not in snapshot.files:
            found.append(f"{entry.slug}: listed, but {plan_path(entry.slug)} does not exist")
        if entry.state in ("complete", "landing") and report_path(entry.slug) not in snapshot.files:
            found.append(f"{entry.slug}: [{entry.state}] needs {report_path(entry.slug)}")
        if entry.slug in entry.deps:
            found.append(f"{entry.slug}: depends on itself")
        if (content_for is None or entry.slug in content_for) and plan_path(entry.slug) in snapshot.files:
            count = len(blocked_sections(snapshot.read(plan_path(entry.slug))))
            if entry.state == "blocked" and count != 1:
                found.append(f"{entry.slug}: [blocked] needs exactly one ## Blocked section, found {count}")
            if entry.state != "blocked" and count:
                found.append(f"{entry.slug}: has a ## Blocked section but is [{entry.state}]")
    landed: set[str] = set()
    for item in reports.entries:
        if item.slug in seen:
            found.append(f"{item.slug}: listed in both INDEX.md and REPORTS.md")
        elif item.slug in landed:
            found.append(f"{item.slug}: listed more than once in REPORTS.md")
        landed.add(item.slug)
        if plan_path(item.slug) not in snapshot.files:
            found.append(f"{item.slug}: landed, but {plan_path(item.slug)} does not exist")
        if report_path(item.slug) not in snapshot.files:
            found.append(f"{item.slug}: landed, but {report_path(item.slug)} does not exist")
        if (content_for is None or item.slug in content_for) and plan_path(item.slug) in snapshot.files:
            if blocked_sections(snapshot.read(plan_path(item.slug))):
                found.append(f"{item.slug}: has a ## Blocked section but has landed")
    listed = seen | landed
    for path in snapshot.files:
        if path in (INDEX_PATH, REPORTS_PATH):
            continue
        if path.startswith(f"{QUEUE_DIR}/"):
            name = path[len(QUEUE_DIR) + 1 :]
            if "/" in name or not name.endswith(".md"):
                found.append(f"{path}: unexpected file in {QUEUE_DIR}/")
            elif name[:-3] not in listed:
                found.append(f"{path}: plan file without a line in INDEX.md or REPORTS.md")
        elif path.startswith(f"{REPORTS_DIR}/"):
            name = path[len(REPORTS_DIR) + 1 :]
            if "/" in name or not name.endswith(".report.md"):
                found.append(f"{path}: unexpected file in {REPORTS_DIR}/")
            elif name[: -len(".report.md")] not in listed:
                found.append(f"{path}: report for a plan that is not listed")
    found.extend(_cycles(index))
    return found


def _cycles(index: Index) -> list[str]:
    graph = {e.slug: [d for d in e.deps if index.find(d)] for e in index.entries}
    found = []
    state: dict[str, int] = {}

    def visit(node: str, path: list[str]) -> None:
        state[node] = 1
        for dep in graph.get(node, []):
            if state.get(dep) == 1:
                found.append("dependency cycle: " + " -> ".join(path[path.index(dep) :] + [dep]))
            elif dep not in state:
                visit(dep, path + [dep])
        state[node] = 2

    for slug in graph:
        if slug not in state:
            visit(slug, [slug])
    return found


def new_violations(before: Snapshot, after: Snapshot, touched: set[str]) -> tuple[list[str], list[str]]:
    """Split the violations of `after` into (new ones, ones `before` already had).

    The mutating verbs refuse only new violations. If a planning PR merged a malformed line, every executor would
    otherwise be stuck unable to block or deliver until someone fixed it; reporting it as a warning keeps the queue
    moving while still making the problem visible.
    """
    # Parse problems carry line numbers, which shift when a transition removes a line; compare without them.
    def key(problem: str) -> str:
        return re.sub(r"^(INDEX|REPORTS)\.md line \d+: ", r"\1.md: ", problem)

    old = {key(v) for v in violations(before, touched)}
    new = violations(after, touched)
    return [v for v in new if key(v) not in old], [v for v in new if key(v) in old]


def base_violations(base: Snapshot, tree: Snapshot) -> list[str]:
    """What a planning PR must not do to the queue that `base` (main) already holds.

    A planning PR may add plan files with new `[pending]` or `[held]` lines, reorder lines, reword a summary, and
    revise the plan file of a plan that is pending, held or blocked on main. It must not change any line's state or
    dependencies, drop a line, add a line in any other state, or touch a report, REPORTS.md, or the file of a plan in
    any other state (including a landed one). Without this a planning agent resolving a textual conflict by taking its
    own side could turn a claim back into `[pending]`, and a second executor would build the same plan.

    Holding or unholding a plan that is already on main is a state change like any other, so it goes through the
    script's `hold` and `unhold` verbs, never a planning PR: a stale side of a conflict could otherwise silently undo
    the maintainer's latest hold or unhold.
    """
    # A base without a queue (before the queue existed) constrains nothing.
    base_index, _ = parse_index(base.read(INDEX_PATH)) if INDEX_PATH in base.files else (Index("", []), [])
    tree_index, _ = parse_index(tree.read(INDEX_PATH)) if INDEX_PATH in tree.files else (Index("", []), [])
    found = []
    if base_index.priority != tree_index.priority:
        found.append("only the queue script may change priority")
    for old in base_index.entries:
        new = tree_index.find(old.slug)
        if new is None:
            found.append(f"{old.slug}: line removed (only the queue script removes lines)")
            continue
        if (new.state, new.claim) != (old.state, old.claim):
            found.append(f"{old.slug}: state changed from [{old.state_text()}] (only the queue script moves states)")
        if new.deps != old.deps:
            found.append(f"{old.slug}: dependencies changed")
        if old.state not in ("pending", "held", "blocked") and tree.files.get(plan_path(old.slug)) != base.files.get(
            plan_path(old.slug)
        ):
            if tree.read(plan_path(old.slug)) != base.read(plan_path(old.slug)):
                found.append(f"{old.slug}: plan file changed while [{old.state}] on main")
    for new in tree_index.entries:
        if base_index.find(new.slug) is None and new.state not in ("pending", "held"):
            found.append(f"{new.slug}: new line must be [pending] or [held]")
    base_landed, _ = read_reports(base)
    for old in base_landed.entries:
        path = plan_path(old.slug)
        if path in base.files and (path not in tree.files or base.read(path) != tree.read(path)):
            found.append(f"{old.slug}: plan file changed after it landed")
    report_paths = {p for p in set(base.files) | set(tree.files) if p.startswith(f"{REPORTS_DIR}/")}
    for path in sorted(report_paths | {REPORTS_PATH}):
        if (path in base.files) != (path in tree.files) or (path in base.files and base.read(path) != tree.read(path)):
            found.append(f"{path}: reports are written only by the queue script")
    return found


def local_snapshot(root: pathlib.Path) -> Snapshot:
    files: dict[str, str] = {}
    for directory in (QUEUE_DIR, REPORTS_DIR):
        base = root / directory
        if not base.is_dir():
            continue
        for path in sorted(base.rglob("*")):
            if path.is_file():
                rel = path.relative_to(root).as_posix()
                files[rel] = hashlib.sha256(path.read_bytes()).hexdigest()
    if (root / REPORTS_PATH).is_file():
        files[REPORTS_PATH] = hashlib.sha256((root / REPORTS_PATH).read_bytes()).hexdigest()
    return Snapshot(files=files, read=lambda rel: (root / rel).read_text(encoding="utf-8"))


# --- GitHub ---------------------------------------------------------------------------------------------------------


class NotFastForward(Exception):
    """GitHub refused a non-forced ref update because the branch moved, or was moving, since it was read.

    GitHub reports this two ways. "Update is not a fast forward" is the plain case. Under truly concurrent updates of
    the same ref it often answers 422 "Reference cannot be updated" instead (seen in the smoke test against the real
    service, 2026-10-02, in most racing rounds). Both mean the same thing to the loop: re-read and try again.
    """


class GitHub(Protocol):
    """The handful of GitHub operations the script needs. The real one shells out to `gh api`; tests inject a fake.

    PRs come back as dicts with `number`, `ref` (the head branch), `repo` (the head branch's repository as
    `owner/name`, or None when that repository is gone) and `base` (the repository the PR targets), so `plan_pulls`
    can tell this repository's PRs from a fork's.
    """

    def head(self, branch: str) -> str: ...

    def commit(self, sha: str) -> dict: ...

    def tree(self, sha: str, recursive: bool = False) -> list[dict]: ...

    def blob(self, sha: str) -> str: ...

    # One file's text at a commit id. Give it a commit id, not a branch name, so what it answers is as fresh as `head`.
    def file(self, commit_sha: str, path: str) -> str: ...

    def create_tree(self, base_tree: str, entries: list[dict]) -> str: ...

    def create_commit(self, message: str, tree: str, parent: str) -> str: ...

    def update_ref(self, branch: str, sha: str) -> None: ...

    def is_ancestor_or_same(self, ancestor: str, descendant: str) -> bool: ...

    def open_pulls(self) -> list[dict]: ...

    def pull(self, number: int) -> dict: ...

    def merged_pulls(self, prefix: str) -> list[dict]: ...

    # Newest first, `limit` per page (at most 100 on GitHub); `page` counts from 1. Each item carries the commit's
    # `sha` and its `commit.message` and `commit.committer.date`.
    def path_history(self, branch: str, path: str, limit: int, page: int = 1) -> list[dict]: ...


class GhApi:
    """GitHub through `gh api`, so the existing login is used and no token is ever handled here."""

    def __init__(self, repo: str, timeout: float = 60.0, gh: str = "gh"):
        self.repo = repo
        self.timeout = timeout
        self.gh = gh

    def _call(
        self,
        endpoint: str,
        method: str = "GET",
        body: dict | None = None,
        extra: list[str] | None = None,
        scoped: bool = True,
    ):
        path = f"repos/{self.repo}/{endpoint}" if scoped else endpoint
        argv = [self.gh, "api", "-H", "Accept: application/vnd.github+json", path]
        if method != "GET":
            argv += ["--method", method]
        if body is not None:
            argv += ["--input", "-"]
        argv += extra or []
        try:
            done = subprocess.run(
                argv,
                input=json.dumps(body) if body is not None else None,
                capture_output=True,
                text=True,
                timeout=self.timeout,
            )
        except subprocess.TimeoutExpired as err:
            raise Failure(f"gh api {endpoint} timed out after {self.timeout:.0f}s") from err
        except FileNotFoundError as err:
            raise Failure("gh is not on PATH") from err
        if done.returncode != 0:
            text = (done.stderr + "\n" + done.stdout).strip()
            lowered = text.lower()
            if "422" in text and ("fast forward" in lowered or "reference cannot be updated" in lowered):
                raise NotFastForward(text.splitlines()[0] if text else "")
            last = text.splitlines()[-1] if text else f"exit {done.returncode}"
            raise Failure(f"gh api {method} {endpoint}: {last[:300]}")
        return done.stdout

    def _json(self, *args, **kwargs):
        return json.loads(self._call(*args, **kwargs))

    def head(self, branch: str) -> str:
        # The singular `ref` endpoint matches exactly; the plural one prefix-matches and can answer with an array.
        return self._json(f"git/ref/heads/{branch}")["object"]["sha"]

    def commit(self, sha: str) -> dict:
        return self._json(f"git/commits/{sha}")

    def tree(self, sha: str, recursive: bool = False) -> list[dict]:
        data = self._json(f"git/trees/{sha}" + ("?recursive=1" if recursive else ""))
        if data.get("truncated"):
            raise Failure(f"tree listing {sha} truncated")
        return data["tree"]

    def blob(self, sha: str) -> str:
        data = self._json(f"git/blobs/{sha}")
        return base64.b64decode(data["content"]).decode("utf-8")

    def file(self, commit_sha: str, path: str) -> str:
        data = self._json(f"contents/{path}?ref={commit_sha}")
        # GitHub leaves `content` empty, with another `encoding`, for a file over 1 MB. An empty index would read as "no
        # such plan", so that has to be an error.
        if data.get("encoding") != "base64":
            raise Failure(f"{path} at {commit_sha} came back without its content")
        return base64.b64decode(data["content"]).decode("utf-8")

    def create_tree(self, base_tree: str, entries: list[dict]) -> str:
        return self._json("git/trees", "POST", {"base_tree": base_tree, "tree": entries})["sha"]

    def create_commit(self, message: str, tree: str, parent: str) -> str:
        return self._json("git/commits", "POST", {"message": message, "tree": tree, "parents": [parent]})["sha"]

    def update_ref(self, branch: str, sha: str) -> None:
        self._call(f"git/refs/heads/{branch}", "PATCH", {"sha": sha, "force": False})

    def is_ancestor_or_same(self, ancestor: str, descendant: str) -> bool:
        status = self._json(f"compare/{ancestor}...{descendant}")["status"]
        return status in ("identical", "ahead")

    def open_pulls(self) -> list[dict]:
        out = self._call(
            "pulls?state=open&per_page=100",
            extra=[
                "--paginate",
                "--jq",
                ".[] | {number, ref: .head.ref, repo: .head.repo.full_name, base: .base.repo.full_name, draft,"
                " url: .html_url}",
            ],
        )
        return [json.loads(line) for line in out.splitlines() if line.strip()]

    def path_history(self, branch: str, path: str, limit: int, page: int = 1) -> list[dict]:
        return self._json(f"commits?sha={branch}&path={path}&per_page={limit}&page={page}")

    def pull(self, number: int) -> dict:
        data = self._json(f"pulls/{number}")
        return {
            "number": data["number"],
            "ref": data["head"]["ref"],
            "repo": (data["head"].get("repo") or {}).get("full_name"),
            "base": data["base"]["repo"]["full_name"],
            "merged": bool(data.get("merged_at")),
        }

    def merged_pulls(self, prefix: str) -> list[dict]:
        # Search matches head branches by prefix but is approximate and can lag a fresh merge by a minute or so, so
        # this is only used for hints in `status`; `landed` verifies the PR numbers its caller names one by one.
        query = f"q=repo:{self.repo} is:pr is:merged head:{prefix}"
        data = json.loads(self._call("search/issues", extra=["-X", "GET", "-f", query], scoped=False))
        numbers = [item["number"] for item in data.get("items", [])]
        return [p for p in (self.pull(n) for n in numbers) if p["merged"] and p["ref"].startswith(prefix)]


def remote_snapshot(gh: GitHub, commit_sha: str, cache: dict[str, str]) -> tuple[Snapshot, str]:
    """Snapshot the queue at a commit; also return the commit's root tree id (the base for a new tree).

    `cache` maps blob ids to text across attempts of one invocation, since blobs are immutable.
    """
    root_tree = gh.commit(commit_sha)["tree"]["sha"]
    files: dict[str, str] = {}
    plans = [e for e in gh.tree(root_tree) if e["path"] == "plans" and e["type"] == "tree"]
    if plans:
        for item in gh.tree(plans[0]["sha"], recursive=True):
            full = f"plans/{item['path']}"
            if item["type"] == "blob" and queue_owned(full):
                files[full] = item["sha"]

    def read(path: str) -> str:
        sha = files[path]
        if sha not in cache:
            cache[sha] = gh.blob(sha)
        return cache[sha]

    return Snapshot(files=files, read=read), root_tree


# --- Formatting -----------------------------------------------------------------------------------------------------


Formatter = Callable[[str, str, str], str]


def dprint_formatter(text: str, path: str, config: str) -> str:
    """Format Markdown with dprint using main's own dprint.json (passed as text), not the local checkout's.

    A local config can lag main's, and a file formatted with the wrong one would fail `dprint check` on main. dprint
    runs in a scratch directory so it cannot discover any other config.
    """
    with tempfile.TemporaryDirectory(prefix="plans-queue-") as scratch:
        config_path = pathlib.Path(scratch) / "dprint.json"
        config_path.write_text(config, encoding="utf-8")
        try:
            done = subprocess.run(
                ["dprint", "fmt", "--stdin", path, "--config", str(config_path)],
                input=text,
                capture_output=True,
                text=True,
                cwd=scratch,
                timeout=120,
            )
        except FileNotFoundError as err:
            raise Failure("dprint is not on PATH; it is needed to format plan files and reports") from err
        except subprocess.TimeoutExpired as err:
            raise Failure(f"dprint timed out formatting {path}") from err
    if done.returncode != 0:
        raise Failure(f"dprint could not format {path}: {(done.stderr or done.stdout).strip()[:300]}")
    return done.stdout


# --- Transitions ----------------------------------------------------------------------------------------------------


@dataclasses.dataclass
class Change:
    """What one transition does to the queue: new file contents (None deletes) and the commit message."""

    writes: dict[str, str | None]
    message: str
    touched: set[str]


@dataclasses.dataclass
class Request:
    """A parsed mutating verb with its inputs already read from local files."""

    verb: str
    slug: str
    claim: str | None = None
    text: str | None = None
    dependents: str | None = None
    merged: list[int] = dataclasses.field(default_factory=list)
    hold: bool = False
    today: str = ""
    ticket: str | None = None
    independent_of: str | None = None


def _entry(index: Index, slug: str) -> Entry:
    entry = index.find(slug)
    if entry is None:
        raise Precondition(f"{slug} is not listed in {INDEX_PATH}")
    return entry


def plan_pulls(pulls: list[dict], slug: str) -> list[dict]:
    """The PRs among `pulls` that are `slug`'s own work: head branch under `plan/<slug>/` in the PR's own repository.

    The branch name alone is not enough, because a PR from a fork can name its branch anything. Counted, a fork's PR
    would show a stranger's commits to executors as the plan's unlanded work, and would make `landed` and `abandon`
    refuse until someone closed it. The head repository is compared with the PR's base repository, both from the same
    GitHub response, rather than with `--repo`, so the comparison still holds after a rename or a transfer, when GitHub
    reports the new name for both. A PR whose head repository was deleted has none and does not count.
    """
    prefix = f"plan/{slug}/"
    return [p for p in pulls if p["ref"].startswith(prefix) and p["repo"] is not None and p["repo"] == p["base"]]


def _require(entry: Entry, states: tuple[str, ...], claim: str | None = None) -> None:
    if entry.state not in states:
        raise Precondition(f"lost: {entry.slug} is [{entry.state_text()}], not {' or '.join(states)}")
    if claim is not None and entry.claim != claim:
        raise Precondition(f"lost: {entry.slug} carries claim {entry.claim}, not {claim}")


def _require_merged(req: Request, gh: GitHub) -> None:
    """Refuse to record a plan as landed unless its PRs are all closed and every named one merged.

    "No open PRs" alone would also describe PRs closed without merging, and recording the plan as landed then would
    tell its dependents and the maintainer that work is on main which never reached it. So the caller names the PRs
    that landed, and each is checked.
    """
    open_prs = plan_pulls(gh.open_pulls(), req.slug)
    if open_prs:
        numbers = ", ".join(f"#{p['number']}" for p in open_prs)
        raise Precondition(f"{req.slug} still has open PRs ({numbers}); land or close them first")
    if not req.merged:
        raise Usage(f"{req.verb} needs --merged with the numbers of the plan's PRs that landed")
    for number in req.merged:
        pull = gh.pull(number)
        if not plan_pulls([pull], req.slug):
            raise Usage(f"#{number} is not one of {req.slug}'s PRs (head {pull['repo']}:{pull['ref']})")
        if not pull["merged"]:
            raise Precondition(f"#{number} has not merged")


def plan_transition(req: Request, snap: Snapshot, gh: GitHub) -> Change:
    """Compute what `req` changes, given the queue at the commit being built on.

    Raises Precondition when the queue does not allow it now (exit 10) and Usage when it never could. `gh` is consulted
    only by `landed` and `abandon`, which must know about the plan's PRs.

    Most verbs move a line within INDEX.md. Three cross between the two line files: `landed` moves a plan from INDEX.md
    to REPORTS.md, `approve` takes it out of REPORTS.md for good, and `follow-up` moves it back to the top of INDEX.md
    as pending, dropping it from the `(after ...)` clauses of the plans that waited on it. Only the files a verb
    changes are written, so an approval never rewrites INDEX.md.
    """
    index, _ = parse_index(snap.read(INDEX_PATH))
    reports, _ = read_reports(snap)
    writes: dict[str, str | None] = {}
    plan = plan_path(req.slug)
    touched = {req.slug}

    # --- Verbs on a landed plan, which lives in REPORTS.md ---------------------------------------------------------
    if req.verb in ("approve", "follow-up"):
        landed = reports.find(req.slug)
        if landed is None:
            entry = _entry(index, req.slug)
            raise Precondition(f"lost: {req.slug} is [{entry.state_text()}] and has not landed")
        reports.remove(req.slug)
        writes[REPORTS_PATH] = reports.render()
        if req.verb == "approve":
            writes[plan] = None
            writes[report_path(req.slug)] = None
            message = f"chore(plans): approve {req.slug}\n"
        else:
            assert req.text is not None
            decision = f"### {req.today}: follow-up after review\n\n{req.text.strip()}"
            writes[plan] = append_decision(snap.read(plan), decision)
            # A follow-up asks for more on work already on main, so it goes ahead of everything waiting to be picked.
            # With `--hold` it goes there parked, in the same commit, for the same reason as `release --hold`.
            state = "held" if req.hold else "pending"
            index.items.insert(0, Entry(state=state, slug=req.slug, summary=landed.summary, deps=[]))
            # Plans that run after this one waited for its work to be on main, and it is. Putting the line back must not
            # hold them up again until the follow-up lands: by the maintainer's choice, changes keep flowing, and a
            # follow-up that would break a dependent is theirs to handle by hand.
            for other in index.entries[1:]:
                if req.slug in other.deps:
                    other.deps = [d for d in other.deps if d != req.slug]
                    touched.add(other.slug)
            writes[INDEX_PATH] = index.render()
            message = f"chore(plans): request a follow-up on {req.slug}\n"
        return Change(writes=writes, message=message, touched=touched)

    # --- Verbs on a plan in INDEX.md -------------------------------------------------------------------------------
    waiting = index.waiting()
    if req.verb == "unexpedite":
        # An older copy of the script can remove a landed plan without clearing the header.
        if not index.priority or index.priority.slug != req.slug:
            raise Precondition(f"{req.slug} does not have priority")
        index.priority = None
        message = f"chore(plans): unexpedite {req.slug}\n"
        return Change(writes={INDEX_PATH: index.render()}, message=message, touched=touched)
    if req.verb in ("reserve", "flag-stall"):
        # Both writers can race cancellation, a retry or a lost response. Neither owns the next wait.
        if not waiting or waiting.slug != req.slug or waiting.ticket != req.ticket:
            raise Precondition("the expedited wait is no longer current")
        if req.verb == "reserve":
            if waiting.mode == "reserved":
                raise Precondition("already reserved")
            index.priority = dataclasses.replace(waiting, mode="reserved")
            message = f"chore(plans): reserve the next claim for {req.slug}\n"
        else:
            # Only the winner notifies. Keep this bit across reservation so one stall generates one alert.
            if waiting.stalled:
                raise Precondition("stall already reported")
            index.priority = dataclasses.replace(waiting, stalled=True)
            message = f"chore(plans): flag a stall for {req.slug}\n"
        return Change(writes={INDEX_PATH: index.render()}, message=message, touched=touched)
    entry = _entry(index, req.slug)
    if req.verb == "expedite":
        _require(entry, ("pending",))
        if index.priority:
            raise Precondition(f"{index.priority.slug} already has priority")
        if any(index.find(d) for d in entry.deps):
            raise Precondition(f"{req.slug} still waits on dependencies")
        index.priority = Expedite(req.slug)
        message = f"chore(plans): expedite {req.slug}\n"
    elif req.verb == "claim":
        if waiting and waiting.slug != req.slug:
            if waiting.mode == "reserved":
                raise Precondition(f"next claim reserved for {waiting.slug}")
            # A planning PR can revise the expedited goal while an executor is comparing it with another plan.
            # Bind that judgment to the goal's blob so unrelated commits do not invalidate it on every retry.
            if req.independent_of != f"{waiting.slug}@{snap.files.get(plan_path(waiting.slug))}":
                raise Precondition(f"recheck independence from expedited {waiting.slug} before claiming")
        _require(entry, ("pending",))
        waiting = [d for d in entry.deps if index.find(d) is not None]
        if waiting:
            raise Precondition(f"{req.slug} waits on {', '.join(waiting)}, which have not landed")
        entry.state, entry.claim = "in-flight", req.claim
        message = f"chore(plans): claim {req.slug}\n\nClaim {req.claim}.\n"
    elif req.verb == "unclaim":
        _require(entry, ("in-flight",), req.claim)
        entry.state, entry.claim = "pending", None
        message = f"chore(plans): give back {req.slug}\n\nClaim {req.claim}.\n"
    elif req.verb == "hold":
        # Only a pending plan: a claimed one has a holder who would keep building it, a blocked one already waits on
        # the maintainer (and its answer is what moves it on), and a complete one is finished work the monitor lands.
        _require(entry, ("pending",))
        entry.state = "held"
        message = f"chore(plans): hold {req.slug}\n"
    elif req.verb == "unhold":
        _require(entry, ("held",))
        entry.state = "pending"
        message = f"chore(plans): unhold {req.slug}\n"
    elif req.verb == "release":
        if req.hold:
            # Releasing straight onto hold is one commit on purpose. A release followed by `hold` would publish the
            # plan as pending in between, and an idle executor woken by that could claim it before the hold landed.
            _require(entry, ("in-flight",))
            message = (
                f"chore(plans): release {req.slug}\n\n"
                f"The maintainer released claim {entry.claim} and put the plan on hold.\n"
            )
            entry.state, entry.claim = "held", None
        else:
            _require(entry, CLAIM_STATES)
            message = f"chore(plans): release {req.slug}\n\nThe maintainer released claim {entry.claim}.\n"
            # A released landing goes back to waiting for a lander, not for an executor: the plan's work is finished.
            entry.state, entry.claim = ("pending" if entry.state == "in-flight" else "complete"), None
    elif req.verb == "block":
        _require(entry, CLAIM_STATES, req.claim)
        assert req.text is not None
        during = " while landing" if entry.state == "landing" else ""
        body = f"Blocked{during} on {req.today} (claim {req.claim}).\n\n{req.text.strip()}"
        writes[plan] = append_section(snap.read(plan), "Blocked", body)
        entry.state, entry.claim = "blocked", None
        message = f"chore(plans): block {req.slug}\n\nClaim {req.claim}.\n"
    elif req.verb == "deliver":
        _require(entry, ("in-flight",), req.claim)
        assert req.text is not None
        writes[report_path(req.slug)] = req.text
        entry.state, entry.claim = "complete", None
        message = f"chore(plans): deliver the report for {req.slug}\n\nClaim {req.claim}.\n"
    elif req.verb == "start-landing":
        _require(entry, ("complete",))
        entry.state, entry.claim = "landing", req.claim
        message = f"chore(plans): start landing {req.slug}\n\nClaim {req.claim}.\n"
    elif req.verb == "stop-landing":
        _require(entry, ("landing",), req.claim)
        entry.state, entry.claim = "complete", None
        message = f"chore(plans): stop landing {req.slug}\n\nClaim {req.claim}.\n"
    elif req.verb == "landed":
        _require(entry, ("landing",), req.claim)
        assert req.text is not None
        _require_merged(req, gh)
        # Taking the line out of INDEX.md is what satisfies every `(after ...)` naming this plan, so dependents become
        # eligible the moment the work is on main, without waiting for the maintainer to read the report.
        index.remove(req.slug)
        reports.items.append(Landed(slug=req.slug, date=req.today, prs=req.merged, summary=entry.summary))
        writes[REPORTS_PATH] = reports.render()
        writes[report_path(req.slug)] = append_section(snap.read(report_path(req.slug)), "Landing", req.text, level=3)
        message = f"chore(plans): record the landing of {req.slug}\n\nClaim {req.claim}.\n"
    elif req.verb == "answer":
        _require(entry, ("blocked",))
        assert req.text is not None
        remaining, question = remove_blocked(snap.read(plan))
        decision = (
            f"### {req.today}: answer to a blocked question\n\nThe question, as the executor put it:\n\n"
            f"{quote(question)}\n\nThe maintainer's answer:\n\n{req.text.strip()}"
        )
        writes[plan] = append_decision(remaining, decision)
        # `--hold` answers and parks the plan in one commit, for the same reason as `release --hold`. A plan that was
        # blocked while on hold goes back on hold whoever answers, so the monitor's answer cannot schedule it.
        entry.state = "held" if req.hold or question.startswith(HELD_BLOCK_PREFIX) else "pending"
        message = f"chore(plans): answer {req.slug}\n"
    elif req.verb == "abandon":
        # A claimed plan has a holder who would keep working on it; that claim is released first, on purpose.
        _require(entry, ("pending", "held", "blocked", "complete"))
        open_prs = plan_pulls(gh.open_pulls(), req.slug)
        if open_prs:
            numbers = ", ".join(f"#{p['number']}" for p in open_prs)
            raise Precondition(f"{req.slug} still has open PRs ({numbers}); close them first")
        dependents = [e for e in index.entries if req.slug in e.deps]
        if dependents:
            touched |= _settle_dependents(req, snap, dependents, writes)
        index.remove(req.slug)
        writes[plan] = None
        if report_path(req.slug) in snap.files:
            writes[report_path(req.slug)] = None
        message = f"chore(plans): abandon {req.slug}\n"
    else:
        raise Usage(f"unknown verb {req.verb}")

    if index.priority and index.priority.slug == req.slug:
        if req.verb in ("landed", "abandon"):
            index.priority = None
        elif req.verb in ("claim", "hold"):
            # Keep the preference on a retry, but a previous round cannot reserve a new wait.
            index.priority = Expedite(req.slug)
    writes[INDEX_PATH] = index.render()
    return Change(writes=writes, message=message, touched=touched)


def _settle_dependents(req: Request, snap: Snapshot, dependents: list[Entry], writes: dict) -> set[str]:
    """Decide what happens to plans that wait on a plan being abandoned.

    Removing the line would silently satisfy their `(after ...)` clause, and they would be built against a main that
    lacks the work they were written on top of. So abandoning refuses until the maintainer says which: `block` puts
    each dependent in front of them with a generated question, `drop-dep` keeps them pending (or held) without the
    dependency. A held dependent that is blocked keeps its hold through the block: its question opens with
    HELD_BLOCK_PREFIX, and answering it puts the plan back on hold.
    """
    names = ", ".join(e.slug for e in dependents)
    if req.dependents is None:
        raise Usage(f"{names} depend on {req.slug}; pass --dependents block or --dependents drop-dep")
    touched = set()
    for dep in dependents:
        touched.add(dep.slug)
        if req.dependents == "drop-dep":
            dep.deps = [d for d in dep.deps if d != req.slug]
            continue
        if dep.state not in ("pending", "held"):
            raise Precondition(
                f"{dep.slug} depends on {req.slug} but is [{dep.state}]; settle it first or use drop-dep"
            )
        opening = f"{HELD_BLOCK_PREFIX} on {req.today}" if dep.state == "held" else f"Blocked on {req.today}"
        question = (
            f"{opening} because the plan it runs after, `{req.slug}.md`, was abandoned before landing. "
            f"This plan was written assuming that work would be on main. Decide whether it should proceed without it, "
            f"be revised, or be abandoned too."
        )
        if dep.state == "held":
            question += " Answering this puts the plan back on hold; it is scheduled only once it is unheld."
        writes[plan_path(dep.slug)] = append_section(snap.read(plan_path(dep.slug)), "Blocked", question)
        dep.state = "blocked"
        dep.deps = [d for d in dep.deps if d != req.slug]
    return touched


def apply(
    gh: GitHub,
    req: Request,
    branch: str,
    formatter: Formatter,
    *,
    attempts: int = 25,
    sleep: Callable[[float], None] = time.sleep,
    log: Callable[[str], None] = lambda s: print(s, file=sys.stderr),
) -> str:
    """Publish one transition as a commit on `branch`; return the new commit id.

    The loop is the compare-and-swap. Each attempt reads the branch head H, computes the change on top of H, and moves
    the branch to a commit whose only parent is H with a non-forced update. GitHub accepts that only while the branch
    is still at H, so a concurrent writer makes the update fail as not-a-fast-forward and the attempt starts over from
    the new head, where the precondition is checked again. Main is never force-updated.

    An attempt takes several seconds, and while the monitor lands a plan main moves every second or two, for over a
    minute with a long stack. `attempts` therefore allows for a few minutes, so that a claim made meanwhile waits for the
    landing instead of failing.

    A failure other than not-a-fast-forward may still have landed (a response lost on the way back), so before
    reporting an error the head is re-read: if it is the new commit or descends from it, the transition happened.
    """
    cache: dict[str, str] = {}
    for attempt in range(1, attempts + 1):
        head = gh.head(branch)
        snap, root_tree = remote_snapshot(gh, head, cache)
        try:
            change = plan_transition(req, snap, gh)
        except Precondition:
            # A read just after someone else's write can in principle be stale. Look once more before telling the
            # caller it lost, since "lost" makes an executor drop work.
            sleep(2.0)
            head = gh.head(branch)
            snap, root_tree = remote_snapshot(gh, head, cache)
            change = plan_transition(req, snap, gh)
        config = _read_root_file(gh, root_tree, "dprint.json")
        for path, content in list(change.writes.items()):
            # The two line files are excluded from dprint: a rewrap would split a plan's line in two.
            if content is not None and path not in (INDEX_PATH, REPORTS_PATH):
                change.writes[path] = formatter(content, path, config)
        for path in change.writes:
            if not queue_owned(path):
                raise Failure(f"refusing to write {path}: outside {REPORTS_PATH}, {QUEUE_DIR}/ and {REPORTS_DIR}/")
        after_files = dict(snap.files)
        for path, content in change.writes.items():
            if content is None:
                after_files.pop(path, None)
            else:
                after_files[path] = "new:" + hashlib.sha256(content.encode()).hexdigest()
        after = Snapshot(
            files=after_files,
            read=lambda p, w=change.writes, s=snap: w[p] if p in w and w[p] is not None else s.read(p),
        )
        new, old = new_violations(snap, after, change.touched)
        for problem in old:
            log(f"warning: already on {branch}: {problem}")
        if new:
            raise Failure("the change would break the queue: " + "; ".join(new))
        entries = []
        for path, content in sorted(change.writes.items()):
            if content is None:
                entries.append({"path": path, "mode": "100644", "type": "blob", "sha": None})
            else:
                entries.append({"path": path, "mode": "100644", "type": "blob", "content": content})
        tree = gh.create_tree(root_tree, entries)
        commit = gh.create_commit(change.message, tree, head)
        try:
            gh.update_ref(branch, commit)
            return commit
        except NotFastForward:
            # A refused update may still have landed when the refusal came from a concurrent update racing ours; if
            # the branch contains our commit, the next attempt would wrongly see our own change as someone else's.
            if gh.is_ancestor_or_same(commit, gh.head(branch)):
                return commit
            log(f"attempt {attempt}: {branch} moved; reading it again")
            sleep(random.uniform(0.5, 4.0))
            continue
        except Failure as err:
            try:
                if gh.is_ancestor_or_same(commit, gh.head(branch)):
                    return commit
            except Failure:
                pass
            raise Failure(f"updating {branch} failed and it does not contain the new commit: {err}") from err
    raise Failure(f"contended: {branch} kept moving through {attempts} attempts")


def _read_root_file(gh: GitHub, root_tree: str, name: str) -> str:
    for entry in gh.tree(root_tree):
        if entry["path"] == name and entry["type"] == "blob":
            return gh.blob(entry["sha"])
    raise Failure(f"{name} is missing on the branch")


# --- Read-only verbs ------------------------------------------------------------------------------------------------


WAKE_ROLES = ("executor", "lander", "lander-blocks")


def _eligible(snap: Snapshot, index: Index) -> list[tuple[str, str | None]]:
    """The plans an executor could pick, in queue order, each with its plan file's version token.

    Pairing each slug with its file's version means a revision of an eligible plan reads as a different item, which is
    what lets `wake_check` treat a revised plan as new work.
    """
    listed = {e.slug for e in index.entries}
    return [
        (e.slug, snap.files.get(plan_path(e.slug)))
        for e in index.entries
        if e.state == "pending" and not any(d in listed for d in e.deps)
    ]


def _is_subsequence(short: list, long: list) -> bool:
    remaining = iter(long)
    return all(item in remaining for item in short)


def wake_check(gh: GitHub, baseline: str, ref: str, role: str = "executor") -> bool:
    """Whether `ref` holds anything the idle agent of `role` should wake for, compared with the baseline commit.

    The plans watcher (scripts/plans-watch.sh) calls this when the plans/ tree hash changes, and a model wake-up costs
    a full re-read of the agent's conversation, so each role wakes only for what can give it work. This compares with
    the baseline commit rather than digesting one commit, because a claim and the release of a claim look the same to
    any function of a single state.

    An executor wakes when a plan becomes eligible that was not (new, answered, followed up, given back, taken off
    hold, a dependency dropped), when an eligible plan is revised or the eligible plans are reordered, when a plan
    leaves INDEX.md (it landed or was abandoned, which can satisfy a dependency or end a conflict that made an executor
    skip a plan), when an in-flight plan blocks, or when any plan goes on hold. The block case is conservative: a
    plan that blocks before opening any PR stops being unlanded work, so a plan skipped for conflicting with it may now
    be picked; the filter cannot see PRs and wakes for every block, which are rare. A hold wakes for the same reason
    when it comes from a release, and also when it parks a pending plan: picking does not start work that conflicts
    with an overdue plan, so holding an overdue one can free the plans it held back. Holds are the maintainer's
    own actions and rare, so waking for every one costs little. Changing active priority wakes executors, including
    when claiming the preferred plan frees other work. Ordinary claims, deliveries and landing claims do not.

    A lander wakes when a plan is complete now with a report it was not complete with at the baseline. Comparing the
    report, not just the state, matters when the baseline is older than the last delivery: a plan that was complete at
    the baseline, landed, came back through a follow-up and was delivered again is complete in both snapshots, but its
    report is new, and nothing else would wake the monitor for it. It also wakes when a plan is blocked now that was not
    blocked at the baseline, because the monitor answers blocks on the maintainer's behalf
    (`plans/.agents/landing.md`, "Answering blocks"). A block it leaves for the maintainer is blocked at the next
    baseline too, so it does not wake the monitor again.

    A lander-blocks check is the monitor's watcher while a landing round runs: it wakes for exactly the lander's block
    test and never for a completion. A round's plans are fixed when it starts (`plans/.agents/landing.md`, "A landing
    round"), so a plan completing mid-round waits for the next round whatever wakes the monitor, while a block can be
    answered beside the round and would otherwise sit until the round ends.
    """
    if role not in WAKE_ROLES:
        raise Usage(f"unknown wake role {role!r}")
    if not OBJECT_ID_RE.match(ref):
        ref = gh.head(ref)
    cache: dict[str, str] = {}
    before, _ = remote_snapshot(gh, baseline, cache)
    after, _ = remote_snapshot(gh, ref, cache)
    if INDEX_PATH not in after.files:
        # No queue at `ref` gives the monitor nothing to land or answer; an executor wakes when the queue goes away.
        return role == "executor" and INDEX_PATH in before.files
    new, new_problems = parse_index(after.read(INDEX_PATH))
    if INDEX_PATH not in before.files:
        # A queue appearing is a change for the roles that wake on change in general; the block-only role still needs
        # a block in it.
        return role != "lander-blocks" or any(e.state == "blocked" for e in new.entries)
    old, old_problems = parse_index(before.read(INDEX_PATH))
    if role in ("lander", "lander-blocks"):
        was_blocked = {e.slug for e in old.entries if e.state == "blocked"}
        newly_blocked = any(e.state == "blocked" and e.slug not in was_blocked for e in new.entries)
        if role == "lander-blocks":
            return newly_blocked
        was_complete = {(e.slug, before.files.get(report_path(e.slug))) for e in old.entries if e.state == "complete"}
        return newly_blocked or any(
            e.state == "complete" and (e.slug, after.files.get(report_path(e.slug))) not in was_complete
            for e in new.entries
        )

    def admission(index: Index) -> tuple[str, str, str] | None:
        """Reporting a stall changes no pick. Waking every executor to report it again is expensive."""
        p = index.waiting()
        return (p.slug, p.mode, p.ticket) if p else None

    if old_problems != new_problems or admission(old) != admission(new):
        return True
    if {e.slug for e in old.entries} - {e.slug for e in new.entries}:
        return True
    was_in_flight = {e.slug for e in old.entries if e.state == "in-flight"}
    if any(e.state == "blocked" and e.slug in was_in_flight for e in new.entries):
        return True
    was_held = {e.slug for e in old.entries if e.state == "held"}
    if any(e.state == "held" and e.slug not in was_held for e in new.entries):
        return True
    return not _is_subsequence(_eligible(after, new), _eligible(before, old))


def history(gh: GitHub, branch: str, slug: str, limit: int) -> list[str]:
    """One line per queue commit about `slug` among the last `limit` commits under plans/: date, subject, claim id.

    This is how an executor or the monitor, after crashing mid-verb, finds out whether its own `claim`, `block`,
    `deliver`, `unclaim`, `start-landing`, `stop-landing` or `landed` landed: every commit a claim holder makes carries
    `Claim <id>.` in its message. It reads all of plans/ rather than INDEX.md alone because the review verbs change only
    REPORTS.md and the plan's files.
    """
    out = []
    for item in gh.path_history(branch, "plans", limit):
        message = item["commit"]["message"]
        subject = message.split("\n", 1)[0]
        if not subject.startswith("chore(plans): ") or not subject.endswith(f" {slug}"):
            continue
        claim = re.search(r"^Claim ([0-9a-f]{6})\.$", message, re.MULTILINE)
        out.append(f"{item['commit']['committer']['date']} {subject}" + (f" (claim {claim[1]})" if claim else ""))
    return out


# The commit subject that takes each kind of claim, so its age can be found in main's history.
_CLAIM_SUBJECTS = {"in-flight": "claim", "landing": "start landing"}


def claim_age(gh: GitHub, branch: str, entry: Entry) -> str | None:
    """The time the entry's claim commit landed, from main's history of INDEX.md, or None if it is not recent."""
    taken = f"chore(plans): {_CLAIM_SUBJECTS[entry.state]} {entry.slug}\n"
    for item in gh.path_history(branch, INDEX_PATH, 100):
        message = item["commit"]["message"]
        if message.startswith(taken) and f"Claim {entry.claim}." in message:
            return item["commit"]["committer"]["date"]
    return None


# --- Passes: how long a waiting plan has waited, in queue progress ---------------------------------------------------
#
# Picking prefers the oldest eligible plan but skips one that conflicts with unlanded work, and a plan that touches a
# lot conflicts with something nearly all the time. Left alone, a steady trickle of small plans can keep a big one
# waiting forever. A pass is another plan claimed while this one waited; once a plan has been passed `OVERDUE_PASSES`
# times it is overdue, and picking stops starting work that conflicts with it (`plans/.agents/executing.md`,
# "Picking: "pick a plan to execute", "execute the next plan""). Counting claims rather than hours ties the bound to
# how much work went past the plan, not to how busy or idle the executors happened to be.
#
# Every pass counts, not only the conflicting ones: which candidates conflict is an executor's judgment that nothing
# records, and an overdue plan only holds back candidates that conflict with it, so counting the harmless passes too
# only makes it overdue a little sooner.

OVERDUE_PASSES = 4

# How many pages of INDEX.md history (100 commits each) a pass count may read before settling for what it saw.
_PASS_HISTORY_PAGES = 3

_QUEUE_SUBJECT_RE = re.compile(
    r"^chore\(plans\): (?P<verb>claim|give back|hold|unhold|release|block|deliver the report for|start landing"
    r"|stop landing|record the landing of|answer|abandon|request a follow-up on|approve) (?P<slug>[a-z0-9][a-z0-9-]*)$"
)

# The plan's own commits whose state just before the commit was pending or blocked, i.e. waiting. Every other verb of
# its own (give back, unhold, release, block, deliver, the landing verbs) started from a state that is not waiting:
# in flight, held, complete or landing.
_WAITING_BEFORE = ("claim", "hold", "answer")


def count_passes(history: Iterable[dict], entry: Entry, created: str | None) -> int:
    """How many distinct other plans were claimed while `entry` waited, from INDEX.md history newest first.

    Waiting means pending and eligible, or blocked: a blocked plan is no one's work, and counting its blocked time is
    what keeps a plan that blocks more than once from going back to the end of the line each time. Time held, in
    flight, complete or landing does not count, and neither does anything before the plan last became eligible.

    The walk runs backward from the plan's current state and reconstructs the state before each of its own commits,
    so it relies on the queue script's own commit subjects. It stops at the commit that created the plan file
    (`created`, when known), a follow-up that put the plan back into INDEX.md (its earlier round was already on main),
    or the landing or abandoning of something it runs after (before that it was not eligible). History that runs out
    first gives a lower bound. A dependency dropped by `abandon --dependents drop-dep` is no longer in the plan's line,
    so the walk does not see that the plan was waiting on it and may count a few passes from before it was eligible.

    Only meaningful for a pending plan whose dependencies have all landed, or a blocked one; callers skip the rest.
    """
    waiting = True
    passed: set[str] = set()
    for item in history:
        if created is not None and item.get("sha") == created:
            break
        match = _QUEUE_SUBJECT_RE.match(item["commit"]["message"].split("\n", 1)[0])
        if not match:
            continue
        verb, slug = match["verb"], match["slug"]
        if slug == entry.slug:
            if verb == "request a follow-up on":
                break
            waiting = verb in _WAITING_BEFORE
        elif slug in entry.deps and verb in ("record the landing of", "abandon"):
            break
        elif verb == "claim" and waiting:
            passed.add(slug)
    return len(passed)


def _plan_created(gh: GitHub, branch: str, slug: str) -> str | None:
    """The commit that added the plan's file, or None if its history is too long to reach it in one page."""
    items = gh.path_history(branch, plan_path(slug), 100)
    return items[-1].get("sha") if items and len(items) < 100 else None


class _IndexHistory:
    """INDEX.md's history newest first, fetched a page at a time and only as far as some caller reads.

    Shared across every plan in one `status` so each page is fetched once however many plans walk it.
    """

    def __init__(self, gh: GitHub, branch: str):
        self.gh, self.branch = gh, branch
        self.items: list[dict] = []
        self.pages = 0
        self.exhausted = False

    def __iter__(self):
        position = 0
        while True:
            while position < len(self.items):
                yield self.items[position]
                position += 1
            if self.exhausted or self.pages >= _PASS_HISTORY_PAGES:
                return
            self.pages += 1
            page = self.gh.path_history(self.branch, INDEX_PATH, 100, page=self.pages)
            self.items.extend(page)
            if len(page) < 100:
                self.exhausted = True


def claim_check(gh: GitHub, branch: str, slug: str, claim: str, sleep: Callable[[float], None] = time.sleep) -> str:
    """Confirm that a plan's line on `branch` still carries this claim, and return its state, such as `landing 0a1b2c`.

    Claim holders ask this before every push and merge, because the maintainer may release a claim at any moment. It
    reads main's head and `INDEX.md` there, two requests, where `status` makes over a dozen to gather PRs, claim ages
    and pass counts. A landing checks twice per PR, so that difference was most of the time a long stack took to merge.

    Raises Precondition when the claim is no longer held, but only after a second read agrees: as in `apply`, a read can
    miss a commit made moments ago, and a holder told its claim is gone gives up its work. When the plan's line is
    missing from an index with malformed lines, that is a Failure instead, since the line may be one of those.
    """
    try:
        return _claim_state(gh, branch, slug, claim)
    except Precondition:
        sleep(2.0)
        return _claim_state(gh, branch, slug, claim)


def _claim_state(gh: GitHub, branch: str, slug: str, claim: str) -> str:
    """One read of `claim_check`, with the same result and errors."""
    index, problems = parse_index(gh.file(gh.head(branch), INDEX_PATH))
    entry = index.find(slug)
    if entry is None and problems:
        raise Failure(f"cannot tell whether {slug} is claimed; {INDEX_PATH} has problems: " + "; ".join(problems))
    if entry is None:
        raise Precondition(f"{slug} is not in {INDEX_PATH}, so claim {claim} is no longer held")
    if entry.state not in ("in-flight", "landing") or entry.claim != claim:
        raise Precondition(f"{slug} is [{entry.state_text()}], so claim {claim} is no longer held")
    return entry.state_text()


def status(gh: GitHub, branch: str) -> dict:
    """The queue as executors, the monitor and review sessions start from it: one snapshot instead of each agent
    deriving its own.

    Everything here comes from GitHub; no log is read. Executors and the monitor may run on other hosts than the one
    asking, with their logs in the agent records rather than beside the checkouts, and nothing unattended judges whether
    another agent is alive: keeping executors and the monitor running is the maintainer's job, done out of band. So a
    claim carries its age (`claimed_at`, from main's history) for a person to judge, and no flag says it looks dead.

    Flags name what a person or the monitor should look at: a landing plan with no open PRs (a landing that stopped
    before `landed`), a complete plan with no open PRs (merged ones mean a landing that was released after its last
    merge and only needs `landed`; none merged means its PRs were closed and the maintainer must decide), a pending or
    held plan that still has open PRs (unlanded work from an earlier round, which conflict judgments must count), and a
    claim whose commit is older than the history read here, so that its missing age is explained rather than silently
    absent. Landed plans awaiting review are listed after the queue.

    Each eligible pending plan and each blocked plan also carries its pass count and whether that makes it overdue
    (`count_passes`), which picking uses to discourage repeated passes. Priority stays visible through execution
    for resolving claim races. Only a plan with a ticket currently restricts admission.
    """
    head = gh.head(branch)
    snap, _ = remote_snapshot(gh, head, {})
    index, problems = parse_index(snap.read(INDEX_PATH)) if INDEX_PATH in snap.files else (Index("", []), [])
    reports, report_problems = read_reports(snap)
    pulls = gh.open_pulls()
    index_history = _IndexHistory(gh, branch)
    plans = []
    for entry in index.entries:
        prs = sorted(
            ({"number": p["number"], "ref": p["ref"]} for p in plan_pulls(pulls, entry.slug)),
            key=lambda p: p["ref"],
        )
        item = {
            "slug": entry.slug,
            "state": entry.state,
            "claim": entry.claim,
            "deps_waiting": [d for d in entry.deps if index.find(d)],
            "open_prs": prs,
            "flags": [],
        }
        if index.priority and index.priority.slug == entry.slug:
            item["priority"] = index.priority.mode
            if index.waiting():
                item["ticket"] = index.priority.ticket
                item["stalled"] = index.priority.stalled
                if index.priority.mode == "expedited":
                    item["independent_of"] = f"{entry.slug}@{snap.files.get(plan_path(entry.slug))}"
        # Passes are reported only for plans that are waiting their turn: eligible pending ones and blocked ones.
        # Overdue is a field, not a flag: flags are for a person or the monitor to look at, and this one is for
        # executors' picking.
        if entry.state == "blocked" or (entry.state == "pending" and not item["deps_waiting"]):
            passes = count_passes(index_history, entry, _plan_created(gh, branch, entry.slug))
            item["passes"] = passes
            item["overdue"] = passes >= OVERDUE_PASSES
        if entry.claim:
            since = claim_age(gh, branch, entry)
            item["claimed_at"] = since
            if since is None:
                # Informational, never acted on unattended: it only says why this claim shows no age. An old claim is
                # not a dead one, and whether its holder is alive is the maintainer's to judge.
                item["flags"].append("claim commit not in recent history: its age is unknown")
        if entry.state == "landing" and not prs:
            merged = plan_pulls(gh.merged_pulls(f"plan/{entry.slug}/"), entry.slug)
            if merged:
                numbers = ",".join(str(p["number"]) for p in merged)
                item["flags"].append(f"landing, no open PRs, merged {numbers}: finish with landed --merged")
            else:
                item["flags"].append(
                    "landing, no open PRs and none found merged (search can lag a minute): ask the maintainer"
                )
        if entry.state == "complete" and not prs:
            # Either a landing merged everything and died before `landed` (and was released), or the PRs were closed.
            # Only the first can be finished without the maintainer.
            merged = plan_pulls(gh.merged_pulls(f"plan/{entry.slug}/"), entry.slug)
            if merged:
                numbers = ",".join(str(p["number"]) for p in merged)
                item["flags"].append(
                    f"complete, no open PRs, merged {numbers}: claim with start-landing, finish with landed --merged"
                )
            else:
                item["flags"].append(
                    "complete, but no open PRs and none found merged (search can lag a minute): ask the maintainer"
                )
        if entry.state in ("pending", "held") and prs:
            item["flags"].append("unlanded work from an earlier round")
        plans.append(item)
    landed = [{"slug": r.slug, "landed": r.date, "prs": r.prs} for r in reports.entries]
    return {"head": head, "problems": problems + report_problems, "plans": plans, "landed": landed}


def render_status(data: dict) -> str:
    lines = [f"head: {data['head']}"]
    for problem in data["problems"]:
        lines.append(f"PROBLEM: {problem}")
    for plan in data["plans"]:
        state = plan["state"] + (f" {plan['claim']}" if plan["claim"] else "")
        parts = [f"[{state}] {plan['slug']}"]
        if "priority" in plan:
            parts.append(plan["priority"] if "ticket" in plan else "priority suspended")
            if "ticket" in plan:
                parts.append(f"ticket {plan['ticket']}" + (" (stall reported)" if plan["stalled"] else ""))
            if "independent_of" in plan:
                parts.append(f"--independent-of {plan['independent_of']}")
        if plan["deps_waiting"]:
            parts.append("waits on " + ", ".join(plan["deps_waiting"]))
        if "passes" in plan:
            parts.append(f"passed over {plan['passes']}" + (" (overdue)" if plan["overdue"] else ""))
        if plan["open_prs"]:
            parts.append("PRs " + ", ".join(f"#{p['number']}" for p in plan["open_prs"]))
        if plan.get("claimed_at"):
            parts.append(f"claimed {plan['claimed_at']}")
        lines.append(" | ".join(parts))
        for flag in plan["flags"]:
            lines.append(f"    ! {flag}")
    for item in data["landed"]:
        prs = ", ".join(f"#{n}" for n in item["prs"])
        lines.append(f"[landed {item['landed']}] {item['slug']} | PRs {prs} | report awaiting review")
    return "\n".join(lines)


# --- Command line ---------------------------------------------------------------------------------------------------


def _read_input(path: str | None, what: str) -> str:
    if path is None:
        raise Usage(f"{what} is required")
    try:
        text = pathlib.Path(path).read_text(encoding="utf-8")
    except OSError as err:
        raise Usage(f"cannot read {what} {path}: {err}") from err
    if not text.strip():
        raise Usage(f"{what} {path} is empty")
    return text


def _parse_numbers(text: str | None) -> list[int]:
    if text is None:
        return []
    try:
        return [int(part.strip().lstrip("#")) for part in text.split(",") if part.strip()]
    except ValueError as err:
        raise Usage(f"--merged must be PR numbers separated by commas, got {text!r}") from err


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--repo", help="OWNER/NAME of the GitHub repository (required for every remote verb)")
    parser.add_argument("--branch", default="main", help="branch holding the queue (default main; tests only)")
    sub = parser.add_subparsers(dest="verb", required=True)

    st = sub.add_parser("status", help="print the queue with claims, open PRs and flags")
    st.add_argument("--json", action="store_true")

    ck = sub.add_parser("check", help="validate the queue's invariants")
    ck.add_argument("--tree", help="checkout root to check (default: the current directory)")
    ck.add_argument("--ref", help="check a remote commit or branch instead of a local tree")
    ck.add_argument("--base", help="also refuse what a planning PR may not change relative to this remote ref")

    cs = sub.add_parser("check-slug", help="refuse a slug that ever existed under plans/")
    cs.add_argument("slug")

    cc = sub.add_parser("claim-check", help="confirm a plan still carries this claim (exit 10: it does not)")
    cc.add_argument("slug")
    cc.add_argument("--claim", required=True, help="the claim id you hold")

    hs = sub.add_parser("history", help="list the recent queue commits for one plan, newest first")
    hs.add_argument("slug")
    hs.add_argument("--limit", type=int, default=100, help="how many commits under plans/ to look through")

    wk = sub.add_parser("wake-check", help="print wake or ignore (the watcher's change filter)")
    wk.add_argument("--baseline", required=True)
    wk.add_argument("--ref", required=True)
    wk.add_argument("--for", dest="role", choices=WAKE_ROLES, default="executor", help="whose wake-ups to filter")

    for verb, needs_claim, text_flag in (
        ("expedite", False, None),
        ("unexpedite", False, None),
        ("reserve", False, None),
        ("flag-stall", False, None),
        ("claim", True, None),
        ("unclaim", True, None),
        ("block", True, "--question"),
        ("deliver", True, "--report"),
        ("start-landing", True, None),
        ("stop-landing", True, None),
        ("landed", True, "--notes"),
        ("release", False, None),
        ("hold", False, None),
        ("unhold", False, None),
        ("answer", False, "--decision"),
        ("follow-up", False, "--decision"),
        ("approve", False, None),
        ("abandon", False, None),
    ):
        p = sub.add_parser(verb)
        p.add_argument("slug")
        if verb in ("reserve", "flag-stall"):
            p.add_argument("--ticket", required=True)
        if verb == "claim":
            p.add_argument("--independent-of", help="expedited plan judged independent under the picking rules")
        if needs_claim:
            p.add_argument(
                "--claim", required=True, help="six lowercase hex characters, chosen by the executor or the monitor"
            )
        if text_flag:
            p.add_argument(text_flag, dest="text_file", required=True, metavar="FILE")
        if verb == "abandon":
            p.add_argument("--dependents", choices=("block", "drop-dep"))
        if verb in ("release", "answer", "follow-up"):
            p.add_argument(
                "--hold",
                action="store_true",
                help="put the plan on hold in the same commit (release: in-flight only)",
            )
        if verb == "landed":
            p.add_argument(
                "--merged",
                required=True,
                help="comma-separated numbers of the plan's PRs that landed; each must be merged",
            )
    return parser


def _need_repo(args) -> str:
    if not args.repo or not REPO_RE.match(args.repo):
        raise Usage("--repo OWNER/NAME is required (a jj workspace has no .git for gh to infer it from)")
    if not BRANCH_RE.match(args.branch):
        raise Usage(f"--branch must be a plain branch name, got {args.branch!r}")
    return args.repo


def main(
    argv: list[str],
    gh_factory: Callable[[str], GitHub] = GhApi,
    formatter: Formatter = dprint_formatter,
    sleep: Callable[[float], None] = time.sleep,
) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)
    try:
        if args.verb == "check" and not args.ref and not args.base:
            root = pathlib.Path(args.tree or ".")
            found = violations(local_snapshot(root))
            for problem in found:
                print(problem)
            return EXIT_VIOLATIONS if found else EXIT_OK

        repo = _need_repo(args)
        gh = gh_factory(repo)

        if args.verb == "check":
            if args.ref:
                ref = args.ref if OBJECT_ID_RE.match(args.ref) else gh.head(args.ref)
                snap, _ = remote_snapshot(gh, ref, {})
            else:
                snap = local_snapshot(pathlib.Path(args.tree or "."))
            found = violations(snap)
            if args.base:
                base = args.base if OBJECT_ID_RE.match(args.base) else gh.head(args.base)
                base_snap, _ = remote_snapshot(gh, base, {})
                found += base_violations(base_snap, snap)
            for problem in found:
                print(problem)
            return EXIT_VIOLATIONS if found else EXIT_OK
        if args.verb == "check-slug":
            # A slug names more than the plan file: its report, its `plan/<slug>/*` branches and its working log, which
            # lives in the agent records under the slug and outlives the plan. A reused slug would hand the new plan's
            # first claimer the old plan's log and notes as if it were resuming that plan.
            if not SLUG_RE.match(args.slug):
                raise Usage(f"bad slug {args.slug!r}")
            paths = [f"plans/{args.slug}.md", plan_path(args.slug), report_path(args.slug)]
            used = [p for p in paths if gh.path_history(args.branch, p, 1)]
            for path in used:
                print(f"{args.slug}: {path} exists or existed on {args.branch}")
            return EXIT_VIOLATIONS if used else EXIT_OK
        if args.verb == "wake-check":
            if not OBJECT_ID_RE.match(args.baseline):
                raise Usage("--baseline must be a commit id")
            print("wake" if wake_check(gh, args.baseline, args.ref, args.role) else "ignore")
            return EXIT_OK
        if args.verb == "history":
            if not SLUG_RE.match(args.slug):
                raise Usage(f"bad slug {args.slug!r}")
            for line in history(gh, args.branch, args.slug, args.limit):
                print(line)
            return EXIT_OK
        if args.verb == "status":
            data = status(gh, args.branch)
            print(json.dumps(data, indent=2) if args.json else render_status(data))
            return EXIT_OK

        if not SLUG_RE.match(args.slug):
            raise Usage(f"bad slug {args.slug!r}")
        claim = getattr(args, "claim", None)
        if claim is not None and not CLAIM_RE.match(claim):
            raise Usage(f"--claim must be six lowercase hex characters, got {claim!r}")
        if args.verb == "claim-check":
            print(claim_check(gh, args.branch, args.slug, claim, sleep))
            return EXIT_OK
        text = None
        if getattr(args, "text_file", None) is not None:
            text = _read_input(args.text_file, "the input file")
            problems = hygiene_problems(text, local_hostnames())
            # A report is a whole file of its own. Everything else is spliced into a plan file under a `##` heading,
            # or under a report's `### Landing`, where a heading as high as its own would end the section.
            if args.verb == "landed":
                problems += splice_problems(text, section_level=3)
            elif args.verb != "deliver":
                problems += splice_problems(text)
            if problems:
                raise Usage("the text cannot be committed as it is; fix and call again:\n  " + "\n  ".join(problems))
        req = Request(
            verb=args.verb,
            slug=args.slug,
            claim=claim,
            text=text,
            dependents=getattr(args, "dependents", None),
            merged=_parse_numbers(getattr(args, "merged", None)),
            hold=getattr(args, "hold", False),
            today=datetime.datetime.now(datetime.timezone.utc).date().isoformat(),
            ticket=getattr(args, "ticket", None),
            independent_of=getattr(args, "independent_of", None),
        )
        commit = apply(gh, req, args.branch, formatter, sleep=sleep)
        print(commit)
        return EXIT_OK
    except Usage as err:
        print(f"usage: {err}", file=sys.stderr)
        return EXIT_USAGE
    except Precondition as err:
        print(str(err), file=sys.stderr)
        return EXIT_PRECONDITION
    except Failure as err:
        print(f"error: {err}", file=sys.stderr)
        return EXIT_ERROR
    except Exception as err:  # noqa: BLE001 - anything unexpected is "ambiguous", never a check result (exit 1)
        print(f"error: unexpected {type(err).__name__}: {err}", file=sys.stderr)
        return EXIT_ERROR


if __name__ == "__main__":
    # The plans watcher runs `wake-check` under a timeout and stops it with SIGTERM. Turning the signal into an exit
    # lets subprocess.run kill the `gh` request in flight, which Python's default handling would leave running.
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(143))
    sys.exit(main(sys.argv[1:]))
