#!/usr/bin/env python3
"""Extract unplanned TODO entries and show efforts across planning, landing and review.

`check` validates references. `efforts` prints the same board's effort summaries, including open efforts with
no active TODO, queued plan or unapproved report. The latter need a decision even if there is no report left to
review. See efforts/AGENTS.md.
Only a final Plan assignment after all nested bullets takes an item out of selection. "From plan" records
history. With a queue next to TODO.md, discovery warns about stale assignments and still skips those items.
For standalone --todo copies only the syntax is available. Run check in the checkout to verify the links.
If the effort list cannot be trusted, skeleton still offers ordinary work in well-formed buckets.

The "todo planning flow" in `plans/AGENTS.md` uses `skeleton` and `efforts`. Its page and submissions use the
`interactive-artifact` skill; do not run this script's legacy `serve` command for that flow. The remaining description
covers the standalone server retained here.

The maintainer ticks entries from one TODO.md bucket, clicks "Copy code", and pastes a line like
`todo-plan near-term: pin-rust-toolchain, upgrade-epochs` back into the agent session, which then plans those entries.
The page exists because choosing from a long bucket by typing entry names back is slow and error prone, while ticking
boxes is not.

Each entry also has a comment box, so the maintainer can say what they want from an entry while choosing it rather than
waiting for the planning questions. A ticked entry's comment follows the first line of the code as a `<slug>: <comment>`
paragraph, with any further lines of the comment indented by two spaces; comments on unticked entries are left out, and
typing a comment ticks its entry. Here's what a pasted code with one comment looks like:

    todo-plan near-term: pin-rust-toolchain, upgrade-epochs

    upgrade-epochs: start with the desktop app
      and leave supervisors for a second plan

NOTE: This script does not write the summaries. An agent reads each entry and writes a short label and a one-to-two
sentence summary, in product terms, into a JSON file. The script only guarantees that the file covers exactly the
bucket's entries, renders it, and serves it. Here's the TLDR of the two steps:

- `skeleton --bucket <name>` prints a JSON file listing every entry in the bucket that does not already reference a plan
  (`Plan: plans/queue/<slug>.md`), in file order, with empty `label` and `tldr` fields for the agent to fill in.
  Entries that already have a plan are left out, because `plans/AGENTS.md` never plans an entry twice, and reported on
  stderr.
- `serve --summaries <file>` re-reads TODO.md, refuses a summaries file that no longer matches the bucket's unplanned
  entries exactly (an entry added, removed, reworded at its key, or planned since the skeleton), and serves the page on
  `127.0.0.1` until killed.

An entry's key is its bold handle (`- **Handle.** ...`) when it has one, and otherwise its whole first physical line,
since several buckets hold entries without handles. Keys only need to be stable between `skeleton` and `serve`.

The port defaults to 14003 because the maintainer asked for a fixed, memorable URL to keep open in a browser. That is
the same exception `website/scripts/preview.sh` makes; it is not a test harness, so the root AGENTS.md rule against fixed
ports in harnesses does not apply. When the port is taken the script refuses rather than picking another one, because a
silently different URL would leave the maintainer looking at a stale page. It binds loopback only and serves nothing but
the one page.

Stdlib only, so it runs with any Python 3.9+ without a virtualenv. `scripts/test-todo-picker.py` covers the parsing,
validation and rendering.
"""

from __future__ import annotations

import argparse
import html
import http.server
import importlib.util
import json
import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

DEFAULT_BUCKET = "Near term"
DEFAULT_PORT = 14003
REPO_ROOT = Path(__file__).resolve().parent.parent

# Reuse the queue's line grammars and fence-aware section parsing. The hyphen in the script name
# rules out a plain import. Importing it performs no queue operation.
_spec = importlib.util.spec_from_file_location("plans_queue", Path(__file__).with_name("plans-queue.py"))
plans_queue = importlib.util.module_from_spec(_spec)
sys.modules[_spec.name] = plans_queue
_spec.loader.exec_module(plans_queue)

# A plan reference as plans/AGENTS.md has TODO entries spell it. dprint can wrap the line before the backticked path,
# but never inside it, so matching the joined entry text is enough.
PLAN_REF = re.compile(r"(?<!\S)Plan:\s+`plans/queue/([a-z0-9][a-z0-9-]*)\.md`\.")
EFFORT_REF = re.compile(r"(?<!\S)Effort:\s+`efforts/([a-z0-9][a-z0-9-]*)\.md`\.")
BOLD_HANDLE = re.compile(r"^\*\*(.+?)\*\*")


class PickerError(Exception):
    """A problem the agent running the flow has to fix (wrong bucket name, stale summaries); printed without a trace."""


@dataclass
class Entry:
    """One top-level bullet of a TODO.md bucket.

    `group` is the `###` subheading the entry sits under, or None directly under the bucket heading. `plan` is the
    referenced plan's slug when the entry already has one. `effort` names the brief, if any, independently of
    whether this step has been planned. `text` is the entry's physical lines joined with single
    spaces, which is all the parsing needs; it is not a faithful copy of the Markdown.
    """

    key: str
    group: str | None
    text: str
    plan: str | None
    effort: str | None = None


# ---- Parsing TODO.md --------------------------------------------------------------------------------------------------


def kebab(text: str) -> str:
    """Lowercase ASCII words joined by hyphens: the form bucket names and entry labels take in the pasted code."""
    return "-".join(re.findall(r"[a-z0-9]+", text.lower()))


def bucket_names(todo_text: str) -> list[str]:
    """Every `## ` heading in TODO.md, in file order."""
    return [line[3:].strip() for line in todo_text.splitlines() if line.startswith("## ")]


def resolve_bucket(todo_text: str, requested: str) -> str:
    """Map a requested bucket name to its exact heading, matching case-insensitively and ignoring punctuation.

    "near term", "Near term" and "near-term" all name the same bucket. An unknown name is an error that lists the real
    ones, since the maintainer names buckets from memory.
    """
    names = bucket_names(todo_text)
    for name in names:
        if kebab(name) == kebab(requested):
            return name
    raise PickerError(f"no bucket named {requested!r} in TODO.md; buckets are: {', '.join(names)}")


def parse_bucket(todo_text: str, bucket: str, *, require_keys: bool = True) -> list[Entry]:
    """Return the top-level entries of one bucket, in file order, including ones that already have a plan.

    The bucket runs from its `## ` heading to the next `## ` heading; `###` subheadings inside it become the entries'
    groups. An entry starts at a `- ` line in column 0 and continues over the indented lines below it. Anything else
    (the bucket's intro paragraphs, blank lines) is ignored, and so are nested bullets, which belong to their parent.
    """
    entries: list[Entry] = []
    in_bucket = False
    group: str | None = None
    current: list[str] | None = None
    current_group: str | None = None

    def flush() -> None:
        nonlocal current
        if current is None:
            return
        text = " ".join(part.strip() for part in current)
        first = current[0].strip()
        handle = BOLD_HANDLE.match(first)
        key = handle.group(1) if handle else first
        # A source can have one current assignment. A previous plan is provenance ("From plan `slug`.").
        # Never let a reference buried in an example or an old paragraph silently hide the rest of an entry.
        plan = PLAN_REF.search(text)
        # Emphasis can close on either side of the colon (`**Plan:**`, `**Plan**:`). Both spellings have to be seen
        # here, or the entry would be offered as unplanned work.
        assignments = re.findall(r"\bPlan[*]*:[*]*\s*`?plans/queue/", text)
        if assignments and (not plan or text[plan.end():] or len(assignments) != 1):
            raise PickerError(f"{bucket}: {key}: expected one final Plan reference after all nested bullets")
        effort = EFFORT_REF.search(text)
        links = re.findall(r"\bEffort[*]*:[*]*\s*`?efforts/", text)
        if links and (not effort or len(links) != 1
                      or text[effort.end():].strip() != (plan.group() if plan else "")):
            raise PickerError(f"{bucket}: {key}: expected one Effort reference before any Plan assignment")
        entries.append(Entry(key, current_group, text, plan[1] if plan else None, effort[1] if effort else None))
        current = None

    for line in todo_text.splitlines():
        if line.startswith("## "):
            flush()
            in_bucket = line[3:].strip() == bucket
            group = None
            continue
        if not in_bucket:
            continue
        if line.startswith("### "):
            flush()
            group = line[4:].strip()
        elif line.startswith("- "):
            flush()
            current = [line[2:]]
            current_group = group
        elif current is not None and line.strip() == "":
            # Before the indentation test: a line of only spaces is blank too, not text after a final Plan reference.
            continue
        elif current is not None and line.startswith("  "):
            current.append(line)
        else:
            # A non-indented, non-bullet line (an intro paragraph after the entries, say) ends the entry.
            flush()
    flush()

    keys = [entry.key for entry in entries]
    duplicates = sorted({key for key in keys if keys.count(key) > 1})
    if require_keys and duplicates:
        raise PickerError(f"bucket {bucket!r} has entries sharing a key, so they cannot be told apart: {duplicates}")
    return entries


@dataclass
class Effort:
    """The brief owns the disposition. The board derives active TODOs, plans, reports and stale sources from links.

    An effort may have multiple linked TODOs and plans in flight at once. Without any linked TODO, queued plan or
    unapproved report, an open effort needs reassessment. Paused and finished efforts keep their disposition, though
    any plan still awaiting review takes precedence in `state` until approval.
    """

    title: str
    disposition: str
    unplanned_todos: list[dict[str, str]] = field(default_factory=list)
    plans: list[dict[str, str]] = field(default_factory=list)
    review_plans: list[str] = field(default_factory=list)
    stale_todos: list[dict[str, str]] = field(default_factory=list)
    state: str = "reassess"


def read_efforts(root: Path, selected: set[str] | None = None) -> dict[str, Effort]:
    """Discover even a paused effort with no incoming links. Never guess that a malformed brief is finished.

    Only a `Status: ` line outside code blocks is the brief's own. A quoted log or example may contain one, and it
    neither conflicts with the real status nor stands in for a missing one.
    """
    efforts = {}
    for path in sorted((root / "efforts").glob("*.md")):
        if path.name == "AGENTS.md" or (selected is not None and path.stem not in selected):
            continue
        text = path.read_text(encoding="utf-8")
        title = re.match(r"# (.+)", text)
        statuses = [line.rstrip("\n").removeprefix("Status: ") for line, fenced in plans_queue._scan_fences(text)[0]
                    if not fenced and line.startswith("Status: ")]
        if (not re.fullmatch(r"[a-z0-9][a-z0-9-]*", path.stem) or not title or not title[1].strip()
                or len(statuses) != 1 or statuses[0] not in ("open", "paused", "finished")):
            raise PickerError(f"invalid effort {path.name}: check slug, title and Status per efforts/AGENTS.md")
        effort = Effort(title[1], statuses[0])
        if effort.disposition != "open":
            effort.state = effort.disposition
        efforts[path.stem] = effort
    return efforts


def plan_links(queue: Path, selected: set[str] | None) -> dict[str, str]:
    """The last code PR removes the TODO. Its plan carries the link through landing and follow-up.

    A quoted TODO or example inside a goal is never an assignment. Read only the requested plans during
    review so problems with unrelated plans cannot strand a batch of otherwise reviewable reports.

    A plan with a code block that is never closed is refused. Everything below the opening fence counts as quoted, so
    its effort link would silently be missing, and review would approve the plan without the effort's record.
    """
    links = {}
    for path in sorted(queue.glob("*.md")):
        if path.name == "INDEX.md" or (selected is not None and path.stem not in selected):
            continue
        text = path.read_text(encoding="utf-8")
        if plans_queue._scan_fences(text)[1]:
            raise PickerError(f"{path.name}: unclosed code block")
        sections = [text[start:end].partition("\n")[2].strip()
                    for name, start, end in plans_queue._section_spans(text) if name == "Effort"]
        if not sections:
            continue
        link = re.fullmatch(r"`efforts/([a-z0-9][a-z0-9-]*)\.md`", sections[0])
        if len(sections) != 1 or not link:
            raise PickerError(f"{path.name}: invalid or missing effort")
        links[path.stem] = link[1]
    return links


def check_board(root: Path, todo_text: str, *, strict: bool = True,
                review: set[str] | None = None) -> dict[str, Effort]:
    """Validate TODO assignments and effort links against the plans queue and reports, returning every effort's state.

    A landed plan still has a file until review, so only INDEX membership means it can still address a TODO. Between
    abandonment and the source PR an assignment can legitimately dangle: discovery (`strict=False`) warns and keeps the
    source out of selection, while `check` (`strict=True`) fails so the problem stays visible.

    An effort may hold multiple linked TODOs, queued plans and unapproved reports at once, as long as its brief is open
    for active work and every TODO assigned to a plan agrees with that plan's `## Effort` link. `state` summarizes the
    highest-attention condition (`check source` > `review` > paused/finished disposition > `queued` > `todo` >
    `reassess`); callers that need all unplanned TODOs or review plans read those lists directly rather than filtering
    by `state`.
    """
    queue = root / "plans/queue"
    index = (queue / "INDEX.md").read_text(encoding="utf-8")
    active = {m["slug"]: m["state"].partition(" ")[0] for line in index.splitlines()
              if (m := plans_queue.LINE_RE.match(line))}
    linked_plans = plan_links(queue, review)
    efforts = read_efforts(root, None if review is None else set(linked_plans.values()))
    reports = (root / "plans/REPORTS.md").read_text(encoding="utf-8") if efforts else ""
    landed = {m["slug"] for line in reports.splitlines() if (m := plans_queue.REPORT_LINE_RE.match(line))}
    for plan, slug in linked_plans.items():
        if slug not in efforts:
            raise PickerError(f"{plan}: missing effort {slug}")
        effort = efforts[slug]
        if plan not in active and plan not in landed:
            raise PickerError(f"{plan}: missing queue or report entry")
        if plan in active and effort.disposition != "open":
            raise PickerError(f"{plan}: queued plan needs an open effort")
        if plan in active:
            effort.plans.append({"slug": plan, "queue_state": active[plan]})
        else:
            effort.review_plans.append(plan)

    stale = []
    for bucket in bucket_names(todo_text):
        for entry in parse_bucket(todo_text, bucket, require_keys=strict):
            dangling = entry.plan and (entry.plan not in active or not (queue / f"{entry.plan}.md").is_file())
            if dangling:
                stale.append(f"{bucket}: {entry.key}: no queued plan {entry.plan}. Check the source before replanning.")
            if entry.plan in linked_plans and not entry.effort:
                raise PickerError(f"{entry.key}: missing effort link for {entry.plan}")
            if entry.effort:
                if entry.effort not in efforts:
                    raise PickerError(f"{entry.key}: missing effort {entry.effort}")
                effort = efforts[entry.effort]
                if effort.disposition != "open":
                    raise PickerError(f"{entry.key}: {entry.effort} is {effort.disposition}")
                if entry.plan and not dangling:
                    plan_effort = linked_plans.get(entry.plan)
                    if plan_effort != entry.effort:
                        raise PickerError(
                            f"{entry.key}: plan {entry.plan} does not link to effort {entry.effort} ({plan_effort})"
                        )
                if dangling:
                    effort.stale_todos.append({"bucket": bucket, "key": entry.key, "plan": entry.plan})
                elif not entry.plan:
                    effort.unplanned_todos.append({"bucket": bucket, "key": entry.key})

    for effort in efforts.values():
        if effort.stale_todos:
            effort.state = "check source"
        elif effort.review_plans:
            effort.state = "review"
        elif effort.disposition != "open":
            effort.state = effort.disposition
        elif effort.plans:
            effort.state = "queued"
        elif effort.unplanned_todos:
            effort.state = "todo"
        else:
            effort.state = "reassess"

    if stale and strict:
        raise PickerError("\n".join(stale))
    for warning in stale:
        print(warning, file=sys.stderr)
    return efforts


# ---- Summaries file ---------------------------------------------------------------------------------------------------


def skeleton(todo_text: str, requested_bucket: str) -> tuple[dict, list[Entry]]:
    """Build the summaries file for the agent to fill in, and return the entries left out because they have a plan.

    The `text` field is there so the agent can write each summary from the skeleton alone; `serve` ignores it.
    """
    bucket = resolve_bucket(todo_text, requested_bucket)
    entries = parse_bucket(todo_text, bucket)
    planned = [entry for entry in entries if entry.plan]
    doc = {
        "bucket": bucket,
        "entries": [
            {"key": entry.key, "group": entry.group, "text": entry.text, "label": "", "tldr": "",
             **({"effort": entry.effort} if entry.effort else {})}
            for entry in entries
            if not entry.plan
        ],
    }
    return doc, planned


@dataclass
class Item:
    """One checkbox on the page: a validated summaries entry plus the slug the pasted code uses for it."""

    slug: str
    group: str | None
    label: str
    tldr: str


def validate(todo_text: str, doc: dict) -> tuple[str, list[Item]]:
    """Check a filled-in summaries file against the current TODO.md and return the bucket heading and page items.

    The file must name an existing bucket and list exactly that bucket's unplanned entry keys, in file order, each
    with a non-empty label and summary. Matching exactly is the point: a summaries file written against an older
    TODO.md would otherwise offer entries that were removed or already planned, or silently leave out new ones. Labels
    must produce distinct slugs, because the pasted code names entries by slug.
    """
    bucket = resolve_bucket(todo_text, str(doc.get("bucket", "")))
    expected = [entry for entry in parse_bucket(todo_text, bucket) if not entry.plan]
    got = doc.get("entries")
    if not isinstance(got, list):
        raise PickerError("summaries file has no 'entries' list")

    expected_keys = [entry.key for entry in expected]
    got_keys = [item.get("key") if isinstance(item, dict) else None for item in got]
    if got_keys != expected_keys:
        missing = [key for key in expected_keys if key not in got_keys]
        extra = [key for key in got_keys if key not in expected_keys]
        detail = f"missing {missing}, unexpected {extra}" if missing or extra else "same keys in a different order"
        raise PickerError(
            f"summaries no longer match the {bucket!r} bucket ({detail}); rerun skeleton and fill it in again"
        )

    items: list[Item] = []
    for entry, raw in zip(expected, got):
        label = str(raw.get("label", "")).strip()
        tldr = str(raw.get("tldr", "")).strip()
        if not label or not tldr:
            raise PickerError(f"entry {entry.key!r} needs both a label and a tldr")
        items.append(Item(slug=kebab(label), group=entry.group, label=label, tldr=tldr))

    slugs = [item.slug for item in items]
    clashes = sorted({slug for slug in slugs if slugs.count(slug) > 1 or not slug})
    if clashes:
        raise PickerError(f"labels must give distinct, non-empty slugs; clashing: {clashes}")
    return bucket, items


# ---- Rendering --------------------------------------------------------------------------------------------------------


def inline(text: str) -> str:
    """Escape text for HTML, turning backtick spans into `<code>` so summaries can name paths and commands."""
    parts = text.split("`")
    out = []
    for index, part in enumerate(parts):
        escaped = html.escape(part, quote=False)
        # Odd-indexed parts sit after an opening backtick. Only the last part can lack a closing one (an odd number of
        # backticks), and that stray backtick is kept as literal text rather than opening a code span that never ends.
        if index % 2 == 1 and index < len(parts) - 1:
            out.append(f"<code>{escaped}</code>")
        elif index % 2 == 1:
            out.append("`" + escaped)
        else:
            out.append(escaped)
    return "".join(out)


# The palette and type scale follow the maintainer's snippet stylepack, so the page reads like the snippets they are
# used to. The fonts are left to the system: the page is ephemeral and local, and vendoring Inter here is not worth it.
PAGE_CSS = """
:root {
  --bg: #f3f5f6; --surface: #ffffff; --fg: #1b2530; --muted: #5a6875; --rule: #d4dbe0;
  --accent: #1f6f8b; --accent-soft: #dcecf2;
  --font-body: system-ui, -apple-system, "Segoe UI", sans-serif;
  --font-mono: ui-monospace, Menlo, Consolas, monospace;
  color-scheme: light;
}
@media (prefers-color-scheme: dark) {
  :root {
    --bg: #0f161d; --surface: #16212b; --fg: #e3e9ee; --muted: #93a3b1; --rule: #2a3a47;
    --accent: #6cc0dc; --accent-soft: #173341;
    color-scheme: dark;
  }
}
*, *::before, *::after { box-sizing: border-box; }
body { margin: 0; padding: 0 16px; background: var(--bg); color: var(--fg); font: 16px/1.65 var(--font-body); }
main { max-width: 102ch; margin: 0 auto; padding-block: 48px 96px; }
h1 { font-size: 2.6rem; line-height: 1.2; letter-spacing: -0.025em; margin: 0; }
h2 { font-size: 1.35rem; margin: 1.6em 0 .4em; }
.eyebrow { font: 600 .75rem/1 var(--font-mono); text-transform: uppercase; letter-spacing: .12em; color: var(--accent); }
.lede { font-size: 1.2rem; color: var(--muted); font-style: italic; }
code, pre { font-family: var(--font-mono); font-size: .86em; }
:not(pre) > code { background: var(--accent-soft); padding: .1em .35em; border-radius: 4px; }
pre { background: var(--surface); border: 1px solid var(--rule); border-radius: 6px; padding: 14px 16px;
  white-space: pre-wrap; overflow-wrap: anywhere; }
ul.tasks { list-style: none; padding-left: .2em; }
ul.tasks li { display: flex; gap: .6em; align-items: flex-start; }
ul.tasks li + li { margin-top: .7em; }
ul.tasks input { accent-color: var(--accent); margin-top: .4em; flex: none; }
ul.tasks .entry { flex: 1; min-width: 0; }
ul.tasks textarea { display: block; width: 100%; margin-top: .3em; font: inherit; font-size: .9em; color: var(--fg);
  background: var(--surface); border: 1px solid var(--rule); border-radius: 6px; padding: .35em .6em; resize: vertical; }
ul.tasks textarea:focus-visible { outline: 2px solid var(--accent); outline-offset: 1px; }
.actions { display: flex; gap: .8em; align-items: center; flex-wrap: wrap; margin-top: 1.5em; }
.actions button { font: inherit; padding: .4em 1em; border-radius: 6px; cursor: pointer;
  border: 1px solid var(--accent); background: var(--accent); color: var(--surface); }
.actions button.secondary { background: transparent; color: var(--accent); }
button:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
#status { color: var(--muted); }
"""

# The code lists slugs in page order whatever order the boxes were ticked in, so a selection always produces the same
# text. It is shown on the page as well as copied, because the clipboard API can refuse and the maintainer can still
# select the text by hand. The textarea fallback covers browsers that withhold navigator.clipboard outside a secure
# context, which happens when the page is reached through a non-loopback name.
#
# Comments go below the first line, one paragraph per ticked entry in page order, in the shape the module docstring
# shows. Continuation lines are indented so that a comment line which happens to start with another entry's slug and a
# colon cannot be mistaken for that entry's comment. Typing in a comment ticks its entry, because a comment on an entry
# that is not planned would be dropped from the code and the maintainer would not notice.
PAGE_JS = """
const prefix = document.body.dataset.prefix;
const boxes = [...document.querySelectorAll('ul.tasks input[type=checkbox]')];
const notes = new Map([...document.querySelectorAll('ul.tasks textarea')].map(t => [t.dataset.slug, t]));
const codeEl = document.getElementById('code');
const statusEl = document.getElementById('status');
function currentCode() {
  const picked = boxes.filter(b => b.checked).map(b => b.value);
  if (!picked.length) return '';
  const lines = [prefix + ' ' + picked.join(', ')];
  for (const slug of picked) {
    const note = notes.get(slug).value.trim();
    if (!note) continue;
    const [first, ...rest] = note.split(/\\r?\\n/);
    lines.push('', slug + ': ' + first, ...rest.map(l => l.trim() ? '  ' + l : ''));
  }
  return lines.join('\\n');
}
notes.forEach((t, slug) => t.addEventListener('input', () => {
  if (t.value.trim()) document.getElementById(slug).checked = true;
  render();
}));
function render() { codeEl.textContent = currentCode() || '(nothing selected)'; statusEl.textContent = ''; }
async function copy(text) {
  try { await navigator.clipboard.writeText(text); return true; }
  catch (_) {
    const ta = document.createElement('textarea');
    ta.value = text; document.body.appendChild(ta); ta.select();
    const ok = document.execCommand('copy'); ta.remove(); return ok;
  }
}
boxes.forEach(b => b.addEventListener('change', render));
document.getElementById('copy').addEventListener('click', async () => {
  const code = currentCode();
  if (!code) { statusEl.textContent = 'Tick at least one entry first.'; return; }
  statusEl.textContent = (await copy(code)) ? 'Copied.' : 'Copy failed; select the code below by hand.';
});
document.getElementById('clear').addEventListener('click', () => {
  boxes.forEach(b => { b.checked = false; });
  notes.forEach(t => { t.value = ''; });
  render();
});
render();
"""


def render_page(bucket: str, items: list[Item]) -> str:
    """The whole page as one self-contained HTML document; the pasted code starts with `todo-plan <bucket-slug>:`."""
    prefix = f"todo-plan {kebab(bucket)}:"
    body: list[str] = []
    open_group: object = object()  # sentinel that no real group equals, so the first item always opens a list
    for item in items:
        if item.group != open_group:
            if body:
                body.append("</ul>")
            if item.group:
                body.append(f"<h2>{html.escape(item.group)}</h2>")
            body.append('<ul class="tasks">')
            open_group = item.group
        slug = html.escape(item.slug)
        body.append(
            f'<li><input type="checkbox" id="{slug}" value="{slug}"><div class="entry"><label for="{slug}">'
            f"<strong>{inline(item.label)}.</strong> {inline(item.tldr)}</label>"
            f'<textarea data-slug="{slug}" rows="1" aria-label="Comment on {html.escape(item.label)}"'
            ' placeholder="Comment (optional)"></textarea></div></li>'
        )
    if body:
        body.append("</ul>")
    else:
        body.append("<p>Every entry in this bucket already has a plan.</p>")

    return f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>TODO planning picks</title>
<style>{PAGE_CSS}</style>
</head>
<body data-prefix="{html.escape(prefix)}">
<main>
<p class="eyebrow">Farhelm TODO.md · {html.escape(bucket)}</p>
<h1>What should get planned?</h1>
<p class="lede">Tick the entries to plan, add a comment to any of them if you like, copy the code, and paste it
back into the session. Entries that already have a plan are not listed.</p>
{chr(10).join(body)}
<div class="actions">
<button type="button" id="copy">Copy code</button>
<button type="button" class="secondary" id="clear">Clear</button>
<span id="status" aria-live="polite"></span>
</div>
<p>Code to paste back:</p>
<pre><code id="code"></code></pre>
</main>
<script>{PAGE_JS}</script>
</body>
</html>
"""


# ---- Serving ----------------------------------------------------------------------------------------------------------


def serve(page: str, port: int) -> None:
    """Serve the page at `/` on loopback until interrupted; every other path is a 404."""
    payload = page.encode("utf-8")

    class Handler(http.server.BaseHTTPRequestHandler):
        def do_GET(self) -> None:  # noqa: N802 (http.server's naming)
            if self.path not in ("/", "/index.html"):
                self.send_error(404)
                return
            self.send_response(200)
            self.send_header("Content-Type", "text/html; charset=utf-8")
            self.send_header("Cache-Control", "no-store")
            self.send_header("Content-Length", str(len(payload)))
            self.end_headers()
            self.wfile.write(payload)

        def log_message(self, format: str, *args: object) -> None:  # noqa: A002
            pass

    try:
        server = http.server.HTTPServer(("127.0.0.1", port), Handler)
    except OSError as err:
        raise PickerError(f"cannot listen on 127.0.0.1:{port} ({err.strerror}); something else holds it") from err
    print(f"serving http://127.0.0.1:{port}/", flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        server.server_close()


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--todo", type=Path, default=REPO_ROOT / "TODO.md", help="TODO.md to read (default: the repo's)")
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("check", help="check the board against the plans queue next to TODO.md")
    listing = sub.add_parser("efforts", help="list efforts, including those with no current TODO or plan")
    listing.add_argument("--review", nargs="*", metavar="PLAN",
                         help="look up only the named plans for review without consulting TODO.md")
    sk = sub.add_parser("skeleton", help="print the summaries file to fill in")
    sk.add_argument("--bucket", default=DEFAULT_BUCKET, help=f"bucket heading (default: {DEFAULT_BUCKET!r})")
    sv = sub.add_parser("serve", help="validate a filled-in summaries file and serve the page")
    sv.add_argument("--summaries", type=Path, required=True)
    sv.add_argument("--port", type=int, default=DEFAULT_PORT)
    args = parser.parse_args(argv)

    try:
        # Review must still work while another plan's source is being repaired. Never infer a plan
        # association from a TODO, which usually disappeared in the last PR before the report appeared.
        review = set(args.review) if args.command == "efforts" and args.review is not None else None
        todo_text = "" if review is not None else args.todo.read_text(encoding="utf-8")
        if args.command in ("check", "efforts"):
            efforts = check_board(args.todo.parent, todo_text, strict=args.command == "check", review=review)
            if args.command == "check":
                return 0
            rows = {slug: vars(item) for slug, item in efforts.items()}
            print(json.dumps(rows, indent=2, ensure_ascii=False))
            return 0
        board_available = (args.todo.parent / "plans/queue/INDEX.md").is_file()
        if args.command == "skeleton":
            doc, planned = skeleton(todo_text, args.bucket)
            if board_available:
                try:
                    check_board(args.todo.parent, todo_text, strict=False)
                except PickerError as err:
                    # A malformed brief or link elsewhere makes effort discovery untrustworthy. Don't guess
                    # which effort is safe. The requested bucket itself passed syntax checks above.
                    print(f"skipping effort steps until the board is repaired: {err}", file=sys.stderr)
                    doc["entries"] = [entry for entry in doc["entries"] if "effort" not in entry]
            for entry in planned:
                print(f"skipped, already planned in plans/queue/{entry.plan}.md: {entry.key}", file=sys.stderr)
            json.dump(doc, sys.stdout, indent=2, ensure_ascii=False)
            sys.stdout.write("\n")
        else:
            if board_available:
                check_board(args.todo.parent, todo_text, strict=False)
            doc = json.loads(args.summaries.read_text(encoding="utf-8"))
            bucket, items = validate(todo_text, doc)
            serve(render_page(bucket, items), args.port)
    except (PickerError, OSError, json.JSONDecodeError) as err:
        print(f"todo-picker: {err}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
