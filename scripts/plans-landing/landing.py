#!/usr/bin/env python3
"""The landing monitor's round tooling: one command per mechanical step of a landing round.

NOTE: This does not decide anything. `plans/.agents/landing.md` owns the rules (which plans a round holds, when to
block, what the landing notes say, when to notify), and wins over anything here. These commands only carry out the
steps those rules leave mechanical, the same way every round, so that a monitor does not retype long jj and gh
sequences and cannot forget a guard. `scripts/plans-landing/README.md` lists the commands in the order a round uses
them.

The tooling used to be a set of ad hoc helpers in the monitor's scratch directory, with the checkout, the log, the
repository and the round number written into each file and rewritten by text substitution at every round start. A
reboot wiped them once already, and the substitution silently stopped updating the round base of the post-landing
comparison, which went on naming an earlier round's. Everything that varies is an argument now:

- `--checkout`: the monitor's checkout (default: the checkout this script lives in). Every jj, queue and records
  command runs there, one at a time; jj is never run concurrently.
- `--repo OWNER/NAME`: default from the checkout's `origin` remote.
- `--round N`: the round's number. Its text files live directly in the agent records' `round/N` record, in the
  directory `cargo xtask records path round/N` prints, so that they are pushed with the monitor log and a resumed or
  replacement monitor finds them there without any restore step: `plans.txt` (one line per plan: slug, then its
  bookmarks bottom to top), `base.txt` (the main commit `queue status` printed at the round's start), `prs.txt` (slug,
  then `pr:bookmark` pairs bottom to top), `tested_commits.txt` (`commit bookmark` per bookmark, as the round's checks
  tested it), optional `expedite.txt` (slug and ticket at round start) and `notes/`.
  `plans.txt` marks a round as started, so `round-start` refuses a number whose record
  already holds one.
- `--scratch DIR` (on `diffs` only): the round's scratch directory, for the bulky outputs (`diffs/`) that never go
  into a record. It must not be inside the record's directory.

The monitor log is `log.md` in the directory `cargo xtask records path landing` prints (the `landing` record). The
commands that write it rely on two lines the monitor keeps there: `running, last checked <time>` in `## Status`, and
`- Landing claim in progress: <text>`. History entries are appended at the end of the file; `round-start` and
`round-end` append the round's own (`r<n> started, head <short sha>`, `r<n> ended`), which are the source of the next
round's number. Writing the log is local; it reaches the records repository only when a command pushes.

Pushes follow the records rule (`plans/.agents/landing.md`): the records are pushed right before every step here that
changes GitHub, so the remote copy of the monitor's reasoning never lags what GitHub shows. `claim` and `claim-land`
push before `queue start-landing`, `land` before it rebases and pushes the stack,
`record` before `queue landed`, `land-docs-prs` before each PR it pushes, opens and lands (the `landing` record alone,
since no round applies), and `round-end` before any reservation and at the end. Every other command pushes nothing.
A failed push stops the command with exit 1 before the GitHub step it guards: Cloudflare is assumed available, so there is no
fallback, and the flow stops and notifies instead. The records command is `cargo xtask records` unless a caller injects
another (tests do; see `main`).

Exit status: 0 done; 1 a step failed or refused (the message says which, and nothing after it ran); 2 usage error; 10
`claim` or `claim-land` found the plan no longer complete (`queue start-landing` exit 10), so the plan is skipped.

Run `scripts/plans-landing/test-landing.py` after changing this file.
"""

from __future__ import annotations

import argparse
import dataclasses
import datetime
import html
import json
import pathlib
import re
import secrets
import subprocess
import sys
import tempfile
import threading
import time

SCRIPT_CHECKOUT = pathlib.Path(__file__).resolve().parents[2]

# The agent records tool, run from the checkout so that it finds this checkout's slot and builds this checkout's own
# version of the tool (`.agents/agent-records.md`). Tests inject a stand-in instead of running cargo.
DEFAULT_RECORDS = ("cargo", "xtask", "records")
LANDING_RECORD = "landing"
MONITOR_LOG_NAME = "log.md"

EXIT_FAIL = 1
EXIT_USAGE = 2
EXIT_SKIP = 10

# Limits a revset to commits that are more than queue bookkeeping. The queue script's state commits are not landed work,
# so the cross-plan review and the post-landing comparison leave them out when listing what main gained, and `land`
# rebases over them without asking. Goes by the files a commit touches (the queue script writes only these), because
# `chore(plans):` is also the title of PRs that change the planning scripts.
NOT_BOOKKEEPING = '& files(~(root:"plans/queue" | root:"plans/reports" | root-file:"plans/REPORTS.md"))'

# Fetches keep commits whose remote branch is gone (a merged PR's head) instead of abandoning them silently, so that
# `round-end` can abandon exactly the landed heads it can name and nothing that belongs to someone else.
FETCH = ["git", "fetch", "--remote", "origin", "--config", "git.abandon-unreachable-commits=false"]

# How often, and for how long, `land` looks at GitHub while waiting for it to notice a push. It usually takes seconds.
# The limit only decides when to give up and report, and a rerun of `land` picks up from whatever GitHub shows then.
POLL_SECONDS = 2.0
POLL_LIMIT_SECONDS = 300.0

# Pull requests per GraphQL request. One request for many PRs is what keeps a long stack from costing a round trip each.
PULLS_PER_REQUEST = 25

# jj's editor when `land` rewords several commits at once (`reword`). jj hands it one file with a `JJ: describe <commit>`
# line per commit; argv is the wanted messages by full commit id, as JSON, then that file.
REWORD_EDITOR = """
import json, re, sys
want = json.load(open(sys.argv[1], encoding="utf-8"))
out = []
for line in open(sys.argv[2], encoding="utf-8"):
    m = re.match(r"JJ: describe ([0-9a-f]+) ", line)
    if m:
        [message] = [text for commit, text in want.items() if commit.startswith(m[1])]
        out.append(line + message + "\\n")
open(sys.argv[2], "w", encoding="utf-8").write("".join(out))
"""

STATUS_RE = re.compile(r"^running, last checked .*$", re.M)
CLAIM_LINE_RE = re.compile(r"^- Landing claim in progress: .*$", re.M)


class Refusal(Exception):
    """A step failed or a guard refused; the message is printed and the command exits 1."""


class ClaimLost(Refusal):
    """The landing claim is no longer this monitor's, so the plan is to be treated as released."""


# --- Paths, repository and monitor log ------------------------------------------------------------------------------


def round_record(number: int) -> str:
    """The records name of a round's text files: `round/<n>`, a positive decimal without leading zeros."""
    if number < 1:
        raise Refusal(f"round numbers start at 1, got {number}")
    return f"round/{number}"


def parse_github_repo(url: str) -> str | None:
    """`OWNER/NAME` from an https or ssh GitHub remote URL, or None when the URL is not a GitHub repository."""
    m = re.match(r"^(?:https://github\.com/|git@github\.com:|ssh://git@github\.com/)([\w.-]+/[\w.-]+?)(?:\.git)?/?$", url)
    return m.group(1) if m else None


def default_repo(checkout: pathlib.Path) -> str:
    """The `origin` remote's repository, read through git or, in a jj workspace without `.git`, through jj."""
    for cmd in (["git", "-C", str(checkout), "remote", "get-url", "origin"],
                ["jj", "-R", str(checkout), "git", "remote", "list"]):
        try:
            out = subprocess.run(cmd, capture_output=True, text=True, cwd=checkout).stdout
        except FileNotFoundError:
            continue
        for line in out.splitlines():
            parts = line.split()
            url = parts[-1] if parts and (len(parts) == 1 or parts[0] == "origin") else None
            if url and (repo := parse_github_repo(url)):
                return repo
    raise Refusal("cannot tell the repository from the origin remote; pass --repo OWNER/NAME")


def utc_minute() -> str:
    """The current UTC time to the minute, as every monitor log entry is stamped."""
    return datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%MZ")


def with_status_refreshed(text: str, now: str) -> str:
    """The log with its `running, last checked` line set to `now`; refuses a log that has none (a stopped monitor)."""
    text, n = STATUS_RE.subn(f"running, last checked {now}", text, count=1)
    if n != 1:
        raise Refusal("the monitor log has no 'running, last checked' line in its Status section")
    return text


def with_history_entry(text: str, entry: str, now: str) -> str:
    """The log with one History entry appended; the entry is joined onto one line so the file never holds a stray
    continuation that dprint or a later edit would misread."""
    entry = " ".join(entry.split())
    if not entry:
        raise Refusal("empty log entry")
    if text and not text.endswith("\n"):
        text += "\n"
    return text + f"- {now}: {entry}\n"


def with_claim_line(text: str, claim: str) -> str:
    """The log with its `- Landing claim in progress:` line replaced; refuses a log that has none."""
    text, n = CLAIM_LINE_RE.subn(lambda _: f"- Landing claim in progress: {claim}", text, count=1)
    if n != 1:
        raise Refusal("the monitor log has no '- Landing claim in progress:' line")
    return text


def round_entry(number: int, event: str, head: str | None = None) -> str:
    """The History entry that marks a round's start or end: `r<n> started, head <short sha>` or `r<n> ended`.

    These entries are the defined source of the round number (the next round is one more than the newest `r<n> started` entry), and the
    plan-status skill parses them to tell which round is under way, so their shape must not drift. `round-start` and
    `round-end` write them, so the monitor never has to type one.
    """
    if event == "started":
        if not head:
            raise Refusal("a round's start entry needs the status head")
        return f"r{number} started, head {head[:8]}"
    if event == "ended":
        return f"r{number} ended"
    raise ValueError(f"unknown round event {event!r}")


def read_log(log: pathlib.Path) -> str:
    """The monitor log's text. A missing log is refused rather than created: the commands only edit lines the monitor
    already keeps, and a fresh empty file would have neither of them."""
    try:
        return log.read_text(encoding="utf-8")
    except FileNotFoundError as err:
        raise Refusal(f"the monitor log {log} does not exist") from err


def append_history(log: pathlib.Path, entry: str, refresh_status: bool = True) -> str:
    """Append a History entry stamped with the real current time, and by default refresh the Status line in the same
    write, so the two never disagree and no time is ever typed by hand. Returns the stamp."""
    now = utc_minute()
    text = read_log(log)
    if refresh_status:
        text = with_status_refreshed(text, now)
    log.write_text(with_history_entry(text, entry, now), encoding="utf-8")
    return now


def set_claim_line(log: pathlib.Path, claim: str) -> None:
    """Rewrite the log's landing claim line, which a resume reads to settle a claim (landing.md, "Starting and
    resuming")."""
    log.write_text(with_claim_line(read_log(log), claim), encoding="utf-8")


# --- Round files ----------------------------------------------------------------------------------------------------


def read_plans(path: pathlib.Path) -> list[tuple[str, list[str]]]:
    """`plans.txt`: (slug, bookmarks bottom to top) per plan, in queue order. A plan with no bookmarks is refused,
    since every later step needs its bottom and top."""
    plans = []
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line.strip():
            continue
        slug, *bookmarks = line.split()
        if not bookmarks:
            raise Refusal(f"{path}: plan {slug} has no bookmarks")
        plans.append((slug, bookmarks))
    return plans


def read_pairs(path: pathlib.Path) -> dict[str, list[tuple[str, str]]]:
    """`prs.txt`: slug to its (PR number, bookmark) pairs, bottom to top."""
    pairs = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.strip():
            slug, *items = line.split()
            pairs[slug] = [tuple(item.split(":", 1)) for item in items]
    return pairs


def tested_commit(path: pathlib.Path, bookmark: str) -> str:
    """The commit `tested_commits.txt` records for a bookmark. A trailing `*` (jj's mark for a bookmark that moved
    since its last push) is accepted, since that is how a list copied from `jj log` names it."""
    for line in path.read_text(encoding="utf-8").splitlines():
        commit, *names = line.split()
        if bookmark in (n.rstrip("*") for n in names):
            return commit
    raise Refusal(f"{path} records no tested commit for {bookmark}")


def batches(items: list[str]) -> list[list[str]]:
    return [items[i:i + PULLS_PER_REQUEST] for i in range(0, len(items), PULLS_PER_REQUEST)]


# --- Running jj, gh and the queue -----------------------------------------------------------------------------------


@dataclasses.dataclass
class Ctx:
    """The checkout, repository and records command every command works against. Every subprocess runs to completion
    before the next starts, which is what keeps jj commands from ever running concurrently in one repository.

    `records` is the argv prefix of the agent records tool. Record directories are asked for once per command and
    cached: `path` fetches, and a directory never moves within one slot's clone, so asking again would only cost a
    round trip and give the tool another chance to fail mid-command.
    """

    checkout: pathlib.Path
    repo: str
    records: list[str] = dataclasses.field(default_factory=lambda: list(DEFAULT_RECORDS))
    _record_dirs: dict[str, pathlib.Path] = dataclasses.field(default_factory=dict, repr=False)

    def record_dir(self, name: str) -> pathlib.Path:
        """The local directory of record `name`, from the records tool's `path`, which also brings it up to date."""
        if name not in self._record_dirs:
            r = self._records("path", name)
            lines = r.stdout.strip().splitlines()
            path = pathlib.Path(lines[0]) if len(lines) == 1 else None
            if path is None or not path.is_absolute() or not path.is_dir():
                raise Refusal(f"records path {name} printed no usable directory: {r.stdout.strip()[-300:]!r}")
            self._record_dirs[name] = path
        return self._record_dirs[name]

    @property
    def log(self) -> pathlib.Path:
        """The monitor log, `log.md` in the `landing` record."""
        return self.record_dir(LANDING_RECORD) / MONITOR_LOG_NAME

    def round_dir(self, number: int) -> pathlib.Path:
        """The directory of round `number`'s text files, the `round/<n>` record."""
        return self.record_dir(round_record(number))

    def push_records(self, message: str, number: int | None = None) -> None:
        """Push the monitor log, and round `number`'s files when a round applies, as one records commit.

        Called right before a GitHub-changing step. A failure raises Refusal, which stops the command before that
        step: the records tool leaves its clone as it was, so the same command can simply be run again once the cause
        is fixed.
        """
        names = [LANDING_RECORD] + ([round_record(number)] if number is not None else [])
        r = self._records("push", *names, "-m", message)
        print(r.stdout.strip(), flush=True)

    def _records(self, *args: str) -> subprocess.CompletedProcess:
        cmd = [*self.records, *args]
        try:
            proc = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, cwd=self.checkout)
        except FileNotFoundError as err:
            raise Refusal(f"records {args[0]} failed: {cmd[0]} not found") from err
        # Stderr is passed on as it comes as well as kept: the tool announces a wait of up to 15 minutes there, and names
        # local edits it set aside, which the monitor has to see even when the command then succeeds.
        said: list[str] = []

        def pass_on() -> None:
            for line in proc.stderr:
                said.append(line)
                print(line, end="", file=sys.stderr, flush=True)

        reader = threading.Thread(target=pass_on)
        reader.start()
        with proc:
            out = proc.stdout.read()
            reader.join()
        r = subprocess.CompletedProcess(cmd, proc.returncode, out, "".join(said))
        if r.returncode != 0:
            # The whole of stderr: a records error starts with what failed and lists every attempt with the request ids
            # Cloudflare needs, and the tool already bounds what it quotes.
            raise Refusal(f"records {' '.join(args[:-2] if args[0] == 'push' else args)} failed ({r.returncode}); "
                          f"stopping before the next step\n{r.stdout[-800:]}{r.stderr}")
        return r

    def run(self, cmd: list[str], check: bool = True, stdin: str | None = None) -> subprocess.CompletedProcess:
        r = subprocess.run(cmd, capture_output=True, text=True, cwd=self.checkout, input=stdin)
        if check and r.returncode != 0:
            raise Refusal(f"failed ({r.returncode}): {' '.join(cmd[:5])}\n{r.stdout[-800:]}{r.stderr[-800:]}")
        return r

    def jj(self, *args: str, check: bool = True) -> str:
        return self.run(["jj", "-R", str(self.checkout), *args], check=check).stdout

    def gh_json(self, *args: str):
        return json.loads(self.run(["gh", *args]).stdout)

    def graphql(self, query: str) -> dict:
        r = json.loads(self.run(["gh", "api", "graphql", "-f", f"query={query}"]).stdout)
        if r.get("errors"):
            raise Refusal(f"GitHub refused a request: {json.dumps(r['errors'])[:800]}")
        return r["data"]

    def pulls(self, numbers: list[str]) -> dict[str, dict]:
        """The PRs by number, with what `land` needs to know of each. Asks for many in one request."""
        owner, name = self.repo.split("/")
        found = {}
        for some in batches(numbers):
            fields = "id state title body headRefName headRefOid baseRefName mergeCommit { oid }"
            asks = " ".join(f"p{n}: pullRequest(number: {int(n)}) {{ {fields} }}" for n in some)
            data = self.graphql(f'{{ repository(owner: "{owner}", name: "{name}") {{ {asks} }} }}')
            found.update({n: data["repository"][f"p{n}"] for n in some})
        return found

    def retarget(self, bases: dict[str, str]) -> None:
        """Set the base branch of each PR, given by its GraphQL id."""
        for some in batches(list(bases)):
            asks = " ".join(f"r{i}: updatePullRequest(input: {{pullRequestId: {json.dumps(pull)}, "
                            f"baseRefName: {json.dumps(bases[pull])}}}) {{ clientMutationId }}"
                            for i, pull in enumerate(some))
            self.graphql(f"mutation {{ {asks} }}")

    def advance_main(self, steps: list[tuple[str, str]]) -> None:
        """Move main up one PR at a time: for each (PR's GraphQL id, commit), base the PR on main, and move main to the
        commit only once GitHub answered that the PR is open, on main and at that commit. A PR closed or pushed to in the
        second or so between that answer and the move still lands, at the commit that was prepared; GitHub has no
        operation that checks and moves at once. Moves are never forced, so after a commit by anyone
        else they fail. Raises at the first failure; the caller has to look at how far main got.

        One request moves main to a PR's commit and then bases the next PR on main. Never put a PR's own two changes in
        one request to save time: GitHub carries on after a failed one, so its commit could land while the PR is still
        based on the PR below, and such a PR can never be merged."""
        owner, name = self.repo.split("/")
        data = self.graphql(f'{{ repository(owner: "{owner}", name: "{name}") '
                            '{ ref(qualifiedName: "refs/heads/main") { id } } }')
        ref = json.dumps(data["repository"]["ref"]["id"])

        def base(pull: str) -> str:
            return (f'base: updatePullRequest(input: {{pullRequestId: {json.dumps(pull)}, baseRefName: "main"}}) '
                    "{ pullRequest { number state baseRefName headRefOid } }")

        answer = self.graphql(f"mutation {{ {base(steps[0][0])} }}")
        for i, (_, commit) in enumerate(steps):
            pull = answer["base"]["pullRequest"]
            if (pull["state"], pull["baseRefName"], pull["headRefOid"]) != ("OPEN", "main", commit):
                raise Refusal(f"#{pull['number']} is {pull['state']} on {pull['baseRefName']} at {pull['headRefOid']}, "
                              f"expected OPEN on main at {commit}")
            move = (f"move: updateRef(input: {{refId: {ref}, oid: {json.dumps(commit)}, force: false}}) "
                    "{ clientMutationId }")
            answer = self.graphql(f"mutation {{ {move} {base(steps[i + 1][0]) if i + 1 < len(steps) else ''} }}")

    def queue(self, *args: str) -> subprocess.CompletedProcess:
        """`queue <verb>` from this checkout's own copy of the queue script, never raising: callers act on its exit."""
        return self.run([sys.executable, str(self.checkout / "scripts/plans-queue.py"), "--repo", self.repo, *args],
                        check=False)

    def status(self) -> dict:
        r = self.queue("status", "--json")
        if r.returncode != 0:
            raise Refusal(f"queue status failed ({r.returncode}): {r.stderr.strip()[-400:]}")
        return json.loads(r.stdout)

    def claim_held(self, slug: str, claim: str) -> bool:
        """Whether main shows this plan in `landing` under exactly this claim id. Checked before every push and merge:
        the maintainer may release a landing claim at any moment, and a released plan must not merge.

        Uses `queue claim-check`, not `queue status`, which takes about ten seconds. A check
        that could not be made raises: only exit 10 says the claim is gone."""
        r = self.queue("claim-check", slug, "--claim", claim)
        if r.returncode == 0:
            # An `in-flight` line under this id would be an executor's claim, not a landing.
            return r.stdout.strip() == f"landing {claim}"
        if r.returncode == EXIT_SKIP:
            return False
        raise Refusal(f"queue claim-check failed ({r.returncode}): {r.stderr.strip()[-400:]}")

    def fetch(self) -> None:
        self.jj(*FETCH)


# --- Round start and the cross-plan review's inputs -----------------------------------------------------------------


def cmd_round_start(ctx: Ctx, args) -> None:
    """Fix the round's plans: every `[complete]` plan the round's `queue status` shows, in queue order, with its
    bookmarks tracked locally so the stack can be rebased, written to the `round/<n>` record. Prints that record's
    directory first, since the monitor writes the round's notes there.

    Appends `r<n> started, head <short sha>` to the monitor log (`round_entry`), which is what makes the log's `rN`
    entries the source of the next round's number.

    Refuses a round whose record already holds `plans.txt` (each round gets a new number, and a resumed round carries on
    from its files rather than starting again), and a dirty working copy: the clean-main boundary comes first, and its
    judgment about whose changes those are is not this tool's. Pushes nothing; nothing here changes GitHub."""
    rd = ctx.round_dir(args.round)
    if (rd / "plans.txt").exists():
        raise Refusal(f"round {args.round} was already started: its record {rd} holds plans.txt. Resume that round "
                      "from its record rather than starting it again; a new round takes the next number.")
    if ctx.jj("diff", "--summary", "-r", "@").strip():
        raise Refusal("the working copy has changes; apply the clean-main boundary first")
    ctx.fetch()
    status = ctx.status()
    lines = []
    for plan in status["plans"]:
        if plan["state"] != "complete":
            continue
        slug = plan["slug"]
        ctx.jj("bookmark", "track", f"plan/{slug}/*", "--remote", "origin", check=False)
        names = sorted(set(ctx.jj("bookmark", "list", "-a", f"plan/{slug}/*", "-T", 'name ++ "\\n"').split()))
        if not names:
            # A complete plan with nothing open is one of `queue status`'s flags, handled per landing.md, not stacked.
            print(f"{slug}: complete with no plan bookmarks; act on its status flag instead", file=sys.stderr)
            continue
        lines.append(f"{slug} {' '.join(names)}")
    waiting = next((p for p in status["plans"] if p.get("priority") == "expedited" and "ticket" in p), None)
    write_round_start(ctx, args.round, status["head"], lines, waiting)
    print(f"round {args.round} record {rd}")
    print(f"head {status['head']}")
    print("\n".join(lines) if lines else "no [complete] plans: the round is over")


def write_round_start(ctx: Ctx, number: int, head: str, lines: list[str], waiting: dict | None = None) -> None:
    """Record the round snapshot, including any expedited wait, before publishing the start marker `plans.txt`.

    Called only once the fetch and status succeeded, so a failure before it leaves nothing behind. The log entry comes
    before `plans.txt` on purpose: a crash in between leaves an entry without a started round, and rerunning the same
    number then just adds a second entry, while the other order could leave a started round without its entry, and the
    next round's number (one more than the newest `r<n> started` entry) would collide with it.
    """
    rd = ctx.round_dir(number)
    append_history(ctx.log, round_entry(number, "started", head), refresh_status=False)
    (rd / "notes").mkdir(exist_ok=True)
    (rd / "base.txt").write_text(head + "\n", encoding="utf-8")
    # A block alone can wake the monitor. An empty round gives no time for independent work.
    # A retry after a partial start may have a different queue snapshot. Never inherit its ticket.
    ticket = rd / "expedite.txt"
    if waiting and lines:
        ticket.write_text(f"{waiting['slug']} {waiting['ticket']}\n", encoding="utf-8")
    else:
        ticket.unlink(missing_ok=True)
    (rd / "plans.txt").write_text("".join(f"{line}\n" for line in lines), encoding="utf-8")


def cmd_bases(ctx: Ctx, args) -> None:
    """Per plan: its pushed base, the non-bookkeeping main commits since then (landed work it has not seen), and any
    path under `plans/` its stack touches (landing.md step 3: no plan PR may touch `plans/`)."""
    for slug, bms in read_plans(ctx.round_dir(args.round) / "plans.txt"):
        base = ctx.jj("log", "--no-graph", "-r", f"{bms[0]}@origin-", "-T", "commit_id.short(8)").strip()
        since = ctx.jj("log", "--no-graph", "-r", f"{base}..main@origin {NOT_BOOKKEEPING}",
                       "-T", 'description.first_line() ++ "\\n"').splitlines()
        touched = [line for bm in bms for line in ctx.jj("diff", "--summary", "-r", bm).splitlines()]
        plans_touch = [t for t in touched if t.split()[-1].startswith("plans/")]
        print(f"{slug} base {base}; main since: {len(since)}; plans/ touched: {plans_touch or 'none'}")
        for subject in since:
            print("   ", subject)


def cmd_stack(ctx: Ctx, args) -> None:
    """Stack the round's plans in queue order on main@origin (each plan's bottom onto the previous plan's top) and
    list every conflicted commit with its files, so bookkeeping-only conflicts can be told from real ones before
    anything is resolved."""
    plans = read_plans(ctx.round_dir(args.round) / "plans.txt")
    if not plans:
        raise Refusal("plans.txt is empty")
    for slug, bms in plans:
        # The rebases below start at each plan's bottom bookmark, so a commit under it would be dropped without a word.
        # Another plan's commits may be there: one that is stacked below this one in the round, or was in an earlier one.
        of_plans = 'bookmarks(glob:"plan/*") | remote_bookmarks(glob:"plan/*")'
        stray = ctx.jj("log", "--no-graph", "-r", f"main@origin..{bms[-1]} ~ ({of_plans})",
                       "-T", 'commit_id.short(12) ++ " " ++ description.first_line() ++ "\\n"').strip()
        if stray:
            raise Refusal(f"{slug} sits on commits that are in no plan's PR:\n{stray}\nIf they have landed in another "
                          f"form or belong to another plan, rebase {bms[0]} onto main@origin and run this again. "
                          "Otherwise they need a PR")
    onto = "main@origin"
    for _slug, bms in plans:
        ctx.jj("rebase", "-s", bms[0], "-d", onto)
        onto = bms[-1]
    top = plans[-1][1][-1]
    out = ctx.jj("log", "--no-graph", "-r", f"main@origin::{top} & conflicts()", "-T", 'bookmarks ++ "\\n"')
    for bm in out.split():
        bm = bm.rstrip("*")
        files = ctx.jj("resolve", "--list", "-r", bm, check=False).splitlines()
        print(bm, "|", " ".join(f.split()[0] for f in files if f.strip()))
    print("TOP", top)


def cmd_diffs(ctx: Ctx, args) -> None:
    """Write the cross-plan review's inputs to `<scratch>/diffs/`: each plan's diff as stacked locally (so it includes
    the landing's resolutions and fixes), and main's landed work since the oldest base, without `plans/`.

    The diffs are bulk, and only this host's review reads them, so they go to the
    round's scratch directory and never into the round's record, which every push would otherwise carry. A scratch
    directory inside the record's directory is refused for that reason."""
    rd = ctx.round_dir(args.round)
    scratch = args.scratch.resolve()
    if scratch == rd.resolve() or rd.resolve() in scratch.parents:
        raise Refusal(f"--scratch {scratch} is inside the round's record {rd}; diffs never go into a record")
    out = scratch / "diffs"
    out.mkdir(parents=True, exist_ok=True)
    for slug, bms in read_plans(rd / "plans.txt"):
        text = ctx.jj("diff", "--git", "--from", f"{bms[0]}-", "--to", bms[-1])
        (out / f"{slug}.diff").write_text(text, encoding="utf-8")
        print(slug, len(text.splitlines()))
    landed = ctx.jj("diff", "--git", "--from", args.oldest_base, "--to", "main@origin", "~plans/")
    (out / "landed-since-bases.diff").write_text(landed, encoding="utf-8")
    print("landed-since-bases", len(landed.splitlines()))


def cmd_pr_map(ctx: Ctx, args) -> None:
    """Write `prs.txt`: each bookmark's open PR. Refuses a bookmark with no open PR or more than one, because a
    landing must name exactly the plan's own PRs."""
    rd = ctx.round_dir(args.round)
    lines = []
    for slug, bms in read_plans(rd / "plans.txt"):
        pairs = []
        for bm in bms:
            found = ctx.gh_json("pr", "list", "-R", ctx.repo, "--head", bm, "--state", "open", "--json", "number")
            numbers = [p["number"] for p in found]
            if len(numbers) != 1:
                raise Refusal(f"{bm}: expected one open PR, found {numbers}")
            pairs.append(f"{numbers[0]}:{bm}")
        lines.append(f"{slug} {' '.join(pairs)}")
    (rd / "prs.txt").write_text("".join(f"{line}\n" for line in lines), encoding="utf-8")
    print("\n".join(lines))


def cmd_tested(ctx: Ctx, args) -> None:
    """Write `tested_commits.txt`: every bookmark's current commit. Run it when the round's combined checks start, so
    `verify` can later compare main with the tree the checks actually saw."""
    rd = ctx.round_dir(args.round)
    lines = []
    for _slug, bms in read_plans(rd / "plans.txt"):
        for bm in bms:
            lines.append(f"{ctx.jj('log', '--no-graph', '-r', bm, '-T', 'commit_id').strip()} {bm}")
    (rd / "tested_commits.txt").write_text("".join(f"{line}\n" for line in lines), encoding="utf-8")
    print("\n".join(lines))


# --- Landing one plan -----------------------------------------------------------------------------------------------


# How a stack lands. The branches are rebased and pushed once, all together, and then main is moved up over their commits,
# instead of squash-merging PR by PR, where each next PR had to be rebased, pushed and rechecked by GitHub first. GitHub
# marks a PR merged when its head turns up on its base branch. Tried against real PRs on 2026-12-30:
#
# - A PR based on main whose head GitHub has registered shows as merged, a draft included, with its own commit as the
#   merge commit, and its branch is deleted as for any merge.
# - A PR still based on the PR below it when its commit lands stays open, and can no longer be moved to main ("no new
#   commits").
# - A PR whose new head reaches GitHub together with main is CLOSED, not merged, and nothing reopens it. Hence
#   `wait_for_heads`, which must never be skipped to save time.
# - The diff a merged PR shows is taken from where main was when the PR was based on it. Basing the whole stack on main
#   first and then moving main once gives every PR the diffs of all PRs below it. So each PR is based on main only when
#   main is at the commit right below it (`Ctx.advance_main`).
#
# The commits on main are the PRs' own, so they have to look like the squash commits everything else expects:
# `<PR title> (#<n>)`, which is how the release tooling knows which PRs a release holds, then the PR's description.


def landed_message(pr: str, info: dict) -> str:
    """The commit message a squash merge of this PR would get: its title with `(#<n>)`, then its description."""
    title = info["title"].strip()
    suffix = f"(#{pr})"
    if not title.endswith(suffix):
        title = f"{title} {suffix}"
    body = "\n".join(line.rstrip() for line in (info["body"] or "").splitlines()).strip()
    return f"{title}\n\n{body}" if body else title


def stack_commits(ctx: Ctx, pairs: list[tuple[str, str]]) -> list[tuple[str, str]]:
    """(commit id, message) for each PR, bottom to top, after checking that what sits between main and the top bookmark
    is one straight line of exactly one clean commit per PR. All of it is about to be on main, so anything else has to
    stop the landing."""
    template = ('commit_id ++ "\\t" ++ parents.map(|c| c.commit_id()).join(" ") ++ "\\t" ++ '
                'if(conflict, "conflict", "") ++ "\\t" ++ local_bookmarks.map(|b| b.name()).join(" ") ++ "\\t" ++ '
                'description.escape_json() ++ "\\n"')
    out = ctx.jj("log", "--no-graph", "--reversed", "-r", f"main@origin..{pairs[-1][1]}", "-T", template)
    rows = [line.split("\t", 4) for line in out.splitlines()]
    conflicts = [names or commit[:12] for commit, _, conflict, names, _ in rows if conflict]
    if conflicts:
        raise Refusal(f"conflict at {', '.join(conflicts)}")
    below = [main_commit(ctx), *(row[0] for row in rows)]
    if (len(rows) != len(pairs) or any(bm not in row[3].split() for (_, bm), row in zip(pairs, rows))
            or any(row[1] != parent for row, parent in zip(rows, below))):
        listed = "\n".join(f"  {commit[:12]} {names or '(no bookmark)'}" for commit, _, _, names, _ in rows)
        raise Refusal(f"expected exactly one commit per PR, in a line, between main and {pairs[-1][1]}, found:\n"
                      f"{listed}\nsquash or remove the extra commits, then run this again")
    return [(commit, "\n".join(line.rstrip() for line in json.loads(text).splitlines()).strip())
            for commit, _, _, _, text in rows]


def reword(ctx: Ctx, wanted: dict[str, str]) -> None:
    """Give each commit (by id) its message, in one jj operation, since each one rewrites every commit above it."""
    if len(wanted) == 1:
        [(commit, message)] = wanted.items()
        ctx.run(["jj", "-R", str(ctx.checkout), "describe", "-r", commit, "--stdin"], stdin=message)
        return
    with tempfile.TemporaryDirectory() as tmp:
        messages = pathlib.Path(tmp) / "messages.json"
        messages.write_text(json.dumps(wanted), encoding="utf-8")
        editor = json.dumps([sys.executable, "-c", REWORD_EDITOR, str(messages)])
        ctx.jj("--config", f"ui.editor={editor}", "describe", "-r", " | ".join(wanted))


def prepare_stack(ctx: Ctx, pairs: list[tuple[str, str]], infos: dict[str, dict]) -> dict[str, str]:
    """Rebase the stack onto main@origin and reword it, and return the commit to land for each PR."""
    rebase = ctx.run(["jj", "-R", str(ctx.checkout), "rebase", "-s", pairs[0][1], "-d", "main@origin"])
    print(rebase.stderr.strip()[-300:])
    messages = [landed_message(pr, infos[pr]) for pr, _ in pairs]
    commits = stack_commits(ctx, pairs)
    wanted = {commit: message for (commit, now), message in zip(commits, messages) if now != message}
    if wanted:
        reword(ctx, wanted)
        commits = stack_commits(ctx, pairs)
        # `reword` relies on the layout of the file jj hands its editor, which jj says may change.
        wrong = [pr for (pr, _), (_, now), message in zip(pairs, commits, messages) if now != message]
        if wrong:
            raise Refusal(f"rewording the commits did not work for {numbers_text(wrong)}")
    return {pr: commit for (pr, _), (commit, _) in zip(pairs, commits)}


def numbers_text(prs: list[str]) -> str:
    return ", ".join(f"#{pr}" for pr in prs)


def wait_for_pulls(ctx: Ctx, prs: list[str], done, what: str) -> None:
    """Poll until `done(pr, info)` holds for every PR. A PR that GitHub closed without merging stops it at once."""
    deadline = time.monotonic() + POLL_LIMIT_SECONDS
    while True:
        try:
            infos = ctx.pulls(prs)
        except Refusal:
            # One failed read says nothing about the PRs, and stopping here could leave a landing half recorded.
            if time.monotonic() > deadline:
                raise
            time.sleep(POLL_SECONDS)
            continue
        closed = [pr for pr in prs if infos[pr]["state"] == "CLOSED"]
        if closed:
            raise Refusal(f"GitHub closed {numbers_text(closed)} without merging, while waiting for {what}")
        waiting = [pr for pr in prs if not done(pr, infos[pr])]
        if not waiting:
            return
        if time.monotonic() > deadline:
            raise Refusal(f"gave up waiting for {what}; still missing for {numbers_text(waiting)}. Run `land` again to "
                          "go on from here")
        time.sleep(POLL_SECONDS)


def wait_for_heads(ctx: Ctx, heads: dict[str, str]) -> None:
    """Wait until GitHub shows every PR open and at the commit about to land. Moving main any earlier makes GitHub close
    PRs instead of merging them (see the comment at the start of this section)."""
    wait_for_pulls(ctx, list(heads), lambda pr, info: (info["state"], info["headRefOid"]) == ("OPEN", heads[pr]),
                   "GitHub to show the pushed heads")


def main_commit(ctx: Ctx) -> str:
    return ctx.jj("log", "--no-graph", "-r", "main@origin", "-T", "commit_id").strip()


def on_main(ctx: Ctx, commit: str) -> bool:
    """Whether `commit` is in main as last fetched."""
    return bool(ctx.jj("log", "--no-graph", "-r", f"present({commit}) & ::main@origin", "-T", "commit_id").strip())


def bookmark_commits(ctx: Ctx, pairs: list[tuple[str, str]]) -> dict[str, str]:
    """What each PR's local bookmark points at, or every candidate when a fetch left it conflicted."""
    return {pr: " ".join(ctx.jj("log", "--no-graph", "-r", f'bookmarks(exact:"{bm}")', "-T",
                                'commit_id ++ "\\n"').split()) for pr, bm in pairs}


def moved_prs(ctx: Ctx, pairs: list[tuple[str, str]], expected: dict[str, str]) -> list[str]:
    """What to say when a fetch moved a PR's bookmark, else nothing. A fetch takes over what someone pushed to the
    branch, and the landing would then put that on main as if it had been reviewed and tested."""
    now = bookmark_commits(ctx, pairs)
    moved = [pr for pr, _ in pairs if now[pr] != expected[pr]]
    return [f"someone pushed to {numbers_text(moved)} meanwhile. Look at what changed"] if moved else []


def new_code(ctx: Ctx, since: str, own: list[str]) -> list[str]:
    """What to say when main gained anything but bookkeeping since the commit `since`, else nothing. A clean rebase onto
    it can still be wrong, and judging that is the monitor's job. `own` holds the plan's own commits that are on main,
    which an earlier run may have put there without getting as far as a fetch."""
    mine = "".join(f" ~ present({commit})" for commit in own)
    others = ctx.jj("log", "--no-graph", "-r", f"(({since}..main@origin){mine}) {NOT_BOOKKEEPING}",
                    "-T", 'commit_id.short(8) ++ " " ++ description.first_line() ++ "\\n"').strip()
    return [f"main gained:\n{others}\nCheck that against the rest of the stack (landing.md, step 5)"] if others else []


def stop_for(problems: list[str], landed: int) -> None:
    """Refuse with every one of `problems`, or go on when there are none.

    All at once, and before anything else can fail, because a fetch reports each change only once: the next run compares
    with what this fetch brought in, and so takes whatever this run kept to itself as seen and judged."""
    if problems:
        raise Refusal(f"landing stopped after {landed} PRs, because {'; also, '.join(problems)}.\nRunning `land` again "
                      "counts as having judged all of this, and lands whatever the bookmarks point at then")


def log_landed(ctx: Ctx, slug: str, prs: list[str]) -> None:
    """Make sure the monitor log names each of these landed PRs, in one entry for those it does not name yet. Called as
    soon as they are known to be on main, since anything after that can still fail, and again on a rerun."""
    said = " ".join(re.findall(rf"^- \S+ {re.escape(slug)} merged (.*)$", read_log(ctx.log), re.M))
    new = [pr for pr in prs if f"#{pr}" not in re.findall(r"#\d+", said)]
    if new:
        # Not refreshing Status: the PRs have landed, so nothing after this may depend on the log's Status line.
        append_history(ctx.log, f"{slug} merged {numbers_text(new)}", refresh_status=False)


def publish(ctx: Ctx, slug: str, claim: str, pairs: list[tuple[str, str]], infos: dict[str, dict]) -> None:
    """Get the stack's commits onto main: rebase, reword, push the branches with each PR based on the one below it, wait
    for GitHub to show the new heads, and move main up over them.

    Main only ever moves from a commit to its descendant, so if anyone else's commit gets in, the rest of the stack stays
    off main. Bookkeeping commits do that about ten times an hour, and the next attempt simply rebases onto them. After
    any other commit it stops (`new_code`). The same holds for the claim: releasing it is a commit on main, so after a
    release nothing more of the plan can land, and the next attempt's claim check sees it. A release has to win a race
    for that, since main moves every second or two here, so it often gets through only after the last PR.
    """
    for attempt in range(1, 7):
        before = main_commit(ctx)
        heads = prepare_stack(ctx, pairs, infos)
        if not ctx.claim_held(slug, claim):
            raise ClaimLost(f"claim {claim} lost before pushing {slug}")
        # Usually no PR needs moving, unless an earlier attempt already based it on main.
        stacked = dict(zip([pr for pr, _ in pairs], ["main", *(bm for _, bm in pairs)]))
        moves = {infos[pr]["id"]: base for pr, base in stacked.items() if infos[pr]["baseRefName"] != base}
        if moves:
            ctx.retarget(moves)
        names = [arg for _, bm in pairs for arg in ("--bookmark", f"exact:{bm}")]
        push = ctx.run(["jj", "-R", str(ctx.checkout), "git", "push", *names])
        print(push.stderr.strip()[-600:], flush=True)
        wait_for_heads(ctx, heads)
        if not ctx.claim_held(slug, claim):
            raise ClaimLost(f"claim {claim} lost before landing {slug}")
        failure = None
        try:
            ctx.advance_main([(infos[pr]["id"], heads[pr]) for pr, _ in pairs])
        except Refusal as err:
            failure = err
        ctx.fetch()
        # Asked of main itself, whatever GitHub answered: a response may have been lost after the fact.
        landed = [pr for pr, _ in pairs if on_main(ctx, heads[pr])]
        print(f"{len(landed)} of {len(pairs)} PRs of {slug} are on main", flush=True)
        log_landed(ctx, slug, landed)
        if len(landed) == len(pairs):
            return
        reached = heads[landed[-1]] if landed else before
        pairs = pairs[len(landed):]
        stuck = [f"a step failed though nobody else moved main: {failure}"] if main_commit(ctx) == reached else []
        stop_for([*stuck, *new_code(ctx, reached, []), *moved_prs(ctx, pairs, heads)], len(landed))
        print(f"attempt {attempt}: main moved meanwhile; rebasing the rest onto it", flush=True)
        infos = ctx.pulls([pr for pr, _ in pairs])
    raise Refusal(f"giving up on {slug}: main moved during every attempt")


def land_plan(ctx: Ctx, number: int, slug: str, claim: str, pairs: list[tuple[str, str]]) -> None:
    """Land one claimed plan's PRs: push the records, `publish` the whole stack to main, and wait until GitHub shows
    every PR merged. Leaves the plan in `landing`; notes and `queue landed` are the caller's.

    Can be run again after any failure. PRs whose commit is on main already are skipped, whether this or a merge by hand
    put it there, and only waited for."""
    prs = [pr for pr, _ in pairs]
    # Finding the log can need the records server. Failing at that after a fetch would hide what the fetch brought in.
    ctx.log
    # Both as the monitor last saw them, before anything here fetches.
    seen_main, seen_heads = main_commit(ctx), bookmark_commits(ctx, pairs)
    infos = ctx.pulls(prs)
    ctx.fetch()
    commits = {pr: (infos[pr]["mergeCommit"] or {}).get("oid") or infos[pr]["headRefOid"] for pr in prs}
    landed = [pr for pr in prs if on_main(ctx, commits[pr])]
    log_landed(ctx, slug, landed)
    problems = []
    odd = [pr for pr, bm in pairs if infos[pr]["state"] == "CLOSED" or infos[pr]["headRefName"] != bm]
    if odd:
        problems.append(f"{numbers_text(odd)} closed without merging, or not for the bookmark in prs.txt")
    elsewhere = [pr for pr in prs if infos[pr]["state"] == "MERGED" and pr not in landed]
    if elsewhere:
        problems.append(f"{numbers_text(elsewhere)} merged, but not into main")
    if landed != prs[:len(landed)]:
        problems.append(f"{numbers_text(landed)} are on main without the PRs below them")
    left = [(pr, bm) for pr, bm in pairs if pr not in landed]

    def news() -> list[str]:
        """What fetching brought in since the monitor last looked. A landed PR is only the plan's own if its head is the
        one the monitor had: someone may have pushed to it before merging it by hand. The PRs reported above have often
        lost their branch, which is no push."""
        own = [commits[pr] for pr in landed if infos[pr]["headRefOid"] == seen_heads[pr]]
        now = bookmark_commits(ctx, left)
        present = [(pr, bm) for pr, bm in left if now[pr] or pr not in (*odd, *elsewhere)]
        return [*new_code(ctx, seen_main, own), *moved_prs(ctx, present, seen_heads)]

    # With nothing left to land, news is no reason to stop, only the PRs themselves are.
    stop_for([*problems, *(news() if left else [])], len(landed))
    if left:
        ctx.push_records(f"round {number}: land {slug} {numbers_text([pr for pr, _ in left])}", number)
        # The records push can wait for over half an hour while their repository is failing.
        ctx.fetch()
        stop_for(news(), len(landed))
        publish(ctx, slug, claim, left, infos)
    wait_for_pulls(ctx, prs, lambda _, info: info["state"] == "MERGED",
                   "GitHub to show the PRs merged (their commits are on main)")
    print("ALL-MERGED")


def verify_landed(ctx: Ctx, rd: pathlib.Path, top: str) -> None:
    """Compare main with the tree the round's checks tested at a plan's top bookmark. Once a plan's PRs have all
    merged, main should equal that commit apart from `plans/` and whatever unrelated commits main gained since the
    round's base, which are listed by subject so each difference can be attributed."""
    tested = tested_commit(rd / "tested_commits.txt", top)
    base = (rd / "base.txt").read_text(encoding="utf-8").strip()
    diff = [line for line in ctx.jj("diff", "--summary", "--from", tested, "--to", "main@origin").splitlines()
            if line.strip() and not line.split()[-1].startswith("plans/")]
    print(f"main@origin vs tested {tested[:12]} ({top}), outside plans/: {len(diff)} file(s)")
    for line in diff:
        print("  ", line)
    others = ctx.jj("log", "--no-graph", "-r", f"{base}..main@origin {NOT_BOOKKEEPING}",
                    "-T", 'commit_id.short(8) ++ " " ++ description.first_line() ++ "\\n"')
    print("non-bookkeeping main commits since the round base:")
    print(others, end="")


def round_pairs(rd: pathlib.Path, slug: str) -> list[tuple[str, str]]:
    """A plan's PRs from `prs.txt`; a plan that is not there is refused before anything is claimed."""
    pairs = read_pairs(rd / "prs.txt").get(slug)
    if not pairs:
        raise Refusal(f"{rd / 'prs.txt'} has no PRs for {slug}")
    return pairs


def claim_plan(ctx: Ctx, number: int, slug: str) -> str | None:
    """Step 1: generate a claim id, write it to the log as `starting`, push the records, run `queue start-landing`,
    and rewrite the log line to `landing`. Returns the claim id, or None when the plan is no longer complete (exit 10:
    skip it)."""
    claim = secrets.token_hex(3)
    # The log names the claim before the queue does, and is pushed before the queue verb, so a crash or a failed push
    # in between leaves a `starting` claim a resume can settle from `queue status` (landing.md, "Starting and
    # resuming"): with no such claim on main, it never landed, and the line is cleared.
    set_claim_line(ctx.log, f"{slug} {claim} starting.")
    ctx.push_records(f"round {number}: claim {slug} ({claim})", number)
    r = ctx.queue("start-landing", slug, "--claim", claim)
    if r.returncode == 10:
        set_claim_line(ctx.log, "none.")
        print(f"SKIP {slug}: no longer complete ({r.stderr.strip()})")
        return None
    if r.returncode != 0:
        raise Refusal(f"start-landing exit {r.returncode}: {r.stderr.strip()} (settle per plans/.agents/queue.md)")
    set_claim_line(ctx.log, f"{slug} {claim} (landing; claim commit {r.stdout.strip()[:8]}). "
                   "PRs merged so far: see History.")
    print(f"CLAIM {slug} {claim}", flush=True)
    return claim


def land_and_verify(ctx: Ctx, number: int, slug: str, claim: str, pairs: list[tuple[str, str]]) -> None:
    """Step 5 for a claimed plan, then a fetch and the comparison of main with the tested tree."""
    rd = ctx.round_dir(number)
    try:
        land_plan(ctx, number, slug, claim, pairs)
    except ClaimLost as err:
        raise ClaimLost(f"{err}\nlanding stopped for {slug}; treat it as released") from err
    except Refusal as err:
        raise Refusal(f"{err}\nlanding stopped for {slug}; claim {claim} still held") from err
    ctx.run(["jj", "-R", str(ctx.checkout), *FETCH], check=False)
    # Every PR has merged by now, so a comparison that cannot run (no tested_commits.txt, say) is reported and the
    # landing still counts as done; `verify` can repeat it.
    try:
        verify_landed(ctx, rd, pairs[-1][1])
    except (Refusal, OSError) as err:
        print(f"comparison with the tested tree did not run: {err}")
    print(f"MERGED {slug} claim={claim} prs={','.join(pr for pr, _ in pairs)}")


def cmd_claim(ctx: Ctx, args) -> int:
    """Step 1 alone, for a round that claims a plan before rebasing and checking it, as landing.md's numbering does."""
    round_pairs(ctx.round_dir(args.round), args.slug)
    return 0 if claim_plan(ctx, args.round, args.slug) else EXIT_SKIP


def cmd_land(ctx: Ctx, args) -> None:
    """Step 5 for a plan `claim` claimed, with the claim id it printed."""
    pairs = round_pairs(ctx.round_dir(args.round), args.slug)
    land_and_verify(ctx, args.round, args.slug, args.claim, pairs)


def cmd_claim_land(ctx: Ctx, args) -> int:
    """`claim` and `land` back to back, for a round whose rebase and checks already ran on the stacked plans."""
    pairs = round_pairs(ctx.round_dir(args.round), args.slug)
    claim = claim_plan(ctx, args.round, args.slug)
    if claim is None:
        return EXIT_SKIP
    land_and_verify(ctx, args.round, args.slug, claim, pairs)
    return 0


def cmd_verify(ctx: Ctx, args) -> None:
    """`verify_landed` on its own, for a plan landed by hand or a comparison repeated after a later fetch."""
    verify_landed(ctx, ctx.round_dir(args.round), args.top)


def cmd_record(ctx: Ctx, args) -> None:
    """Step 7: write `recording` to the log, push the records, run `queue landed` with `notes/<slug>.final.md`, then
    clear the claim. On failure the claim line keeps `recording`, so a resume can settle it from `queue history`."""
    notes = ctx.round_dir(args.round) / "notes" / f"{args.slug}.final.md"
    if not notes.is_file():
        raise Refusal(f"{notes} does not exist; run assemble-notes first")
    set_claim_line(ctx.log, f"{args.slug} {args.claim} recording. PRs merged: {args.merged}.")
    ctx.push_records(f"round {args.round}: record {args.slug} ({args.claim})", args.round)
    r = ctx.queue("landed", args.slug, "--claim", args.claim, "--merged", args.merged, "--notes", str(notes))
    if r.returncode != 0:
        raise Refusal(f"landed exit {r.returncode}: {r.stdout.strip()} {r.stderr.strip()}")
    commit = r.stdout.strip()[:8]
    set_claim_line(ctx.log, "none.")
    append_history(ctx.log, f"{args.slug} recorded ({commit}); merged {args.merged}.", refresh_status=False)
    print(f"RECORDED {args.slug} {commit}")


# --- Landing notes --------------------------------------------------------------------------------------------------

PLACEHOLDER = "CHECKS_PLACEHOLDER"


def fill_checks(body: str, checks: str) -> str:
    """A plan's notes with the round's shared checks paragraph in place of its one placeholder."""
    if body.count(PLACEHOLDER) != 1:
        raise Refusal(f"{PLACEHOLDER} missing or repeated")
    return body.replace(PLACEHOLDER, checks.rstrip("\n"))


def long_lines(text: str) -> list[int]:
    """Line numbers over 120 characters. A line that is a single code span is allowed: dprint never breaks inside a
    code span, and `dprint check` accepts such a line, as it does in the reports themselves."""
    return [i + 1 for i, line in enumerate(text.splitlines())
            if len(line) > 120 and not (line.strip().startswith("`") and line.strip().rstrip(".,;").endswith("`"))]


def cmd_assemble_notes(ctx: Ctx, args) -> None:
    """Write `notes/<slug>.final.md` from `notes/<slug>.md` and the shared `notes/_checks.md`, rewrapped with the
    repository's dprint settings. The queue script inserts the notes as written, so a line the wrap cannot fix is
    refused here rather than landing on main."""
    notes = ctx.round_dir(args.round) / "notes"
    out = fill_checks((notes / f"{args.slug}.md").read_text(encoding="utf-8"),
                      (notes / "_checks.md").read_text(encoding="utf-8"))
    out = ctx.run(["dprint", "fmt", "--stdin", "landing-notes.md"], stdin=out).stdout
    if bad := long_lines(out):
        raise Refusal(f"lines over 120 characters: {bad}")
    final = notes / f"{args.slug}.final.md"
    final.write_text(out, encoding="utf-8")
    print(final)


# --- Round end ------------------------------------------------------------------------------------------------------


def reserve_after_round(ctx: Ctx, number: int) -> None:
    """Reserve only a wait observed at round start. A resumed monitor can safely replay this before logging the end."""
    path = ctx.round_dir(number) / "expedite.txt"
    if not path.exists():
        return
    slug, ticket = path.read_text(encoding="utf-8").split()
    ctx.push_records(f"round {number}: check priority for {slug}", number)
    result = ctx.queue("reserve", slug, "--ticket", ticket)
    # Exit 10 means the original wait ended or a previous attempt already reserved it.
    if result.returncode not in (0, 10):
        raise Refusal(f"queue reserve failed ({result.returncode}): {result.stderr.strip()[-400:]}")


def cmd_round_end(ctx: Ctx, args) -> None:
    """Back to a clean main, abandon the local copies of the round's landed PR heads, append `r<n> ended` to the
    monitor log, push the records once more, and show what the next step needs: `jj status`, the checkout's size
    (landing.md, "Waiting between rounds", prunes over 50 GB) and the queue status whose head is the next watcher's
    baseline.

    The landed heads stay visible after a fetch (see FETCH). Only heads GitHub shows as the head of a MERGED round PR
    are abandoned, and never an ancestor of the working copy. A round PR that is not merged refuses the whole step
    unless `--skip-unmerged` says the round left it open on purpose (a blocked plan); its head is then kept.

    Reserve before logging the end so a failed reservation leaves a resumable round.
    The final push comes after the cleanup, so a refusal there leaves it for the rerun, and before the closing status, so a
    status that fails cannot skip it. It carries what the round recorded after its last GitHub change (the last
    landing's log entries, blocks left for the maintainer, notifications sent), which a replacement monitor would
    otherwise repeat.
    """
    rd = ctx.round_dir(args.round)
    ctx.fetch()
    ctx.jj("new", "main@origin")
    prs = rd / "prs.txt"
    heads = []
    for _slug, pairs in (read_pairs(prs).items() if prs.exists() else []):
        infos = ctx.pulls([pr for pr, _ in pairs])
        for pr, _bm in pairs:
            info = infos[pr]
            if info["state"] != "MERGED":
                if not args.skip_unmerged:
                    raise Refusal(f"#{pr} is {info['state']}, refusing (pass --skip-unmerged to keep its head)")
                print(f"#{pr} is {info['state']}: its head is kept")
                continue
            heads.append(info["headRefOid"])
    if heads:
        revset = "(" + " | ".join(f"present({h})" for h in heads) + ") ~ ::@"
        listed = ctx.jj("log", "--no-graph", "-r", revset, "-T", 'commit_id.short() ++ "\\n"').split()
        print(f"{len(heads)} landed heads; {len(listed)} present locally")
        if listed:
            ctx.jj("abandon", revset)
        print("abandoned", len(listed))
    reserve_after_round(ctx, args.round)
    # The entry goes in before the push so the push carries it. A rerun after a failed push appends it again, which
    # is harmless: readers take the newest `rN` entry.
    append_history(ctx.log, round_entry(args.round, "ended"), refresh_status=False)
    ctx.push_records(f"round {args.round}: end", args.round)
    print(ctx.jj("status"), end="")
    print(ctx.run(["du", "-sh", str(ctx.checkout)]).stdout, end="")
    r = ctx.queue("status")
    print(r.stdout, end="")
    if r.returncode != 0:
        raise Refusal(f"queue status failed ({r.returncode}): {r.stderr.strip()[-400:]}")


# --- Log, TODO PRs and review helpers -------------------------------------------------------------------------------


def cmd_log(ctx: Ctx, _args) -> None:
    """Append stdin as one History entry and refresh the Status line with the same stamp. Local only: the entry
    reaches the records with the next push, which comes before the next GitHub change."""
    print(append_history(ctx.log, sys.stdin.read()))


def cmd_land_docs_prs(ctx: Ctx, args) -> None:
    """Describe, open and land single-commit PRs one at a time with jjstack: for each `bookmark=message-file`, set the
    commit's description, `submit` (push and open a draft PR), `land --plan-only`, then `land --expect <pr>
    --allow-no-checks` (CI runs only on demand), and return to main. Stops at the first failure.

    For the PRs the instructions say to land without waiting for checks: the TODO-only PR of answered blocks
    (landing.md, "Answering blocks", step 4) and others the maintainer has said to merge without asking. Whether a PR
    qualifies is the caller's call, not this command's.

    Each PR's turn opens with a push of the `landing` record (no round applies: these PRs land between or after rounds),
    since everything after it pushes to or merges on GitHub.
    """
    jjstack = str(args.jjstack)
    pairs = [pair.partition("=") for pair in args.pairs]
    for pair, (_bookmark, sep, _msgfile) in zip(args.pairs, pairs):
        if not sep:
            raise Refusal(f"expected bookmark=message-file, got {pair!r}")
    for bookmark, _sep, msgfile in pairs:
        ctx.push_records(f"landing: open and land {bookmark}")
        ctx.fetch()
        ctx.run(["jj", "-R", str(ctx.checkout), "describe", "-r", bookmark, "--stdin"],
                stdin=pathlib.Path(msgfile).read_text(encoding="utf-8"))
        ctx.jj("new", bookmark)
        out = ctx.run([jjstack, "submit", "--dir", str(ctx.checkout), "--repo", ctx.repo])
        m = re.search(r"JJSTACK_SUBMITTED pr=(\d+)", out.stdout + out.stderr)
        if not m:
            raise Refusal(f"submit of {bookmark} printed no JJSTACK_SUBMITTED line")
        pr = m.group(1)
        ctx.run([jjstack, "land", "--dir", str(ctx.checkout), "--repo", ctx.repo, "--plan-only"])
        out = ctx.run([jjstack, "land", "--dir", str(ctx.checkout), "--repo", ctx.repo, "--expect", pr,
                       "--allow-no-checks"])
        text = out.stdout + out.stderr
        landed = [line for line in text.splitlines() if line.startswith("JJSTACK_LANDED")]
        print(bookmark, pr, landed[0] if landed else text[-300:])
        ctx.fetch()
        ctx.jj("new", "main@origin")
    print("DONE")


def review_efforts(ctx: Ctx, slugs: list[str]) -> dict[str, tuple[str, str]]:
    """Map every requested plan awaiting review to its `(effort_slug, title)` pair.

    Reads the board's own plan parser rather than TODO.md, because the last code PR has normally removed the source TODO
    by the time the report reaches review. Reads `review_plans` directly so an effort with multiple plans awaiting
    review (or another plan still queued) maps every one of them.
    """
    result = ctx.run([sys.executable, "-B", str(SCRIPT_CHECKOUT / "scripts/todo-picker.py"),
                      "--todo", str(ctx.checkout / "TODO.md"), "efforts", "--review", *slugs])
    return {plan: (slug, row["title"]) for slug, row in json.loads(result.stdout).items()
            for plan in row["review_plans"]}


def require_review_record(ctx: Ctx, plan: str) -> None:
    """Catch an accidental batch approval before it deletes a linked plan and report.

    The reviewer still checks the record against the current report. The heading alone cannot establish
    that it describes the latest round or that the maintainer approved anything.
    """
    link = review_efforts(ctx, [plan]).get(plan)
    if link:
        brief = ctx.checkout / f"efforts/{link[0]}.md"
        heading = f"## Review of {plan}"
        if heading not in brief.read_text(encoding="utf-8").splitlines():
            raise Refusal(f"before approving {plan}, land '{heading}' in efforts/{brief.name}")


def cmd_approve(ctx: Ctx, args) -> None:
    """`queue approve` for each slug in order (reviewing.md), each from a freshly fetched origin/main, stopping at the
    first failure so nothing is approved twice or skipped silently. Exit 10 (no longer awaiting review: someone else
    approved or followed it up) is reported and the run goes on.

    The checkout must be a plain git clone of the reviewer's own, since this detaches its HEAD; a jj checkout (such as
    an executor's or the monitor's) is refused.
    """
    if (ctx.checkout / ".jj").exists():
        raise Refusal("approve runs in a plain git clone of the reviewer's own, not a jj checkout")
    for slug in args.slugs:
        ctx.run(["git", "-C", str(ctx.checkout), "fetch", "-q", "origin", "main"])
        ctx.run(["git", "-C", str(ctx.checkout), "checkout", "-q", "--detach", "origin/main"])
        require_review_record(ctx, slug)
        r = ctx.queue("approve", slug)
        print(slug, "exit", r.returncode, r.stdout.strip()[-120:], r.stderr.strip()[-200:])
        if r.returncode not in (0, 10):
            raise Refusal(f"stopped at {slug}")
    print("DONE")


def _group_review_plans(
    plans: list[dict],
    efforts: dict[str, tuple[str, str]],
) -> list[tuple[tuple[str, str] | None, list[dict]]]:
    """Group effort-linked plans under their effort while leaving standalone plans in place.

    Returns `(None, [plan])` for each standalone plan and `((effort_slug, title), [plan, ...])` for each effort group.
    Top-level items keep the order of their oldest plan in `plans` (which follows `REPORTS.md`, oldest first), and
    plans within an effort group keep that same oldest-first order even when interleaved in the input.
    """
    groups: list[tuple[tuple[str, str] | None, list[dict]]] = []
    effort_slots: dict[str, list[dict]] = {}
    for plan in plans:
        effort = efforts.get(plan["slug"])
        if effort is None:
            groups.append((None, [plan]))
            continue
        effort_slug, _title = effort
        bucket = effort_slots.get(effort_slug)
        if bucket is None:
            bucket = []
            effort_slots[effort_slug] = bucket
            groups.append((effort, bucket))
        bucket.append(plan)
    return groups


EFFORT_SUMMARY_KEYS = frozenset({"recommendation", "status", "proposed_todos", "choices"})
EFFORT_ACTIONS = ("leave-as-is", "continue", "reconsider", "pause", "finish")
EFFORT_ACTION_LABELS = {
    "leave-as-is": "Leave as is",
    "continue": "Continue",
    "reconsider": "Reconsider",
    "pause": "Pause",
    "finish": "Finish",
}
EFFORT_CHANGE_ACTIONS = ("continue", "reconsider", "pause", "finish")
PLAN_SUMMARY_KEYS = frozenset({"slug", "prs", "summary", "done", "leftovers"})
LEFTOVER_KEYS = frozenset({"text", "decision_needed"})
COUNCIL_KEYS = frozenset({"record", "items", "why", "differed"})
COUNCIL_ITEM_KEYS = frozenset({"about", "outcome", "opinion"})
COUNCIL_BADGES = {"confident": "green", "tentative": "amber", "deadlocked": "red"}


def _load_json(path: pathlib.Path, label: str) -> object:
    """Read and parse a JSON file, turning I/O and syntax failures into a clean `Refusal`."""
    try:
        text = path.read_text(encoding="utf-8")
    except OSError as err:
        raise Refusal(f"cannot read {label} ({path}): {err}") from err
    try:
        return json.loads(text)
    except json.JSONDecodeError as err:
        raise Refusal(f"invalid JSON in {label} ({path}): {err}") from err


def _validate_plans(plans: object) -> list[dict]:
    """Validate plan summary objects before rendering so malformed input never crashes or misclassifies leftovers.

    In particular, plan slugs must be non-empty and free of `:` (keeping `effort:<effort-slug>` pickers disjoint),
    `prs` must contain positive non-boolean integers, and `decision_needed` must be an actual boolean so strings such
    as `"false"` cannot silently elevate an FYI note into a warning callout.
    """
    if not isinstance(plans, list) or not plans:
        raise Refusal("expected a non-empty list of plan summaries")
    seen_slugs: set[str] = set()
    validated: list[dict] = []
    for index, raw in enumerate(plans):
        if not isinstance(raw, dict):
            raise Refusal(f"plan summary #{index + 1} must be a JSON object")
        slug = raw.get("slug")
        if not isinstance(slug, str) or not slug.strip():
            raise Refusal(f"plan summary #{index + 1}: slug must be a non-empty string")
        slug = slug.strip()
        if ":" in slug:
            raise Refusal(f"{slug}: plan slug may not contain ':'")
        if slug in seen_slugs:
            raise Refusal(f"duplicate plan slug {slug!r}")
        seen_slugs.add(slug)
        if "recommendation" in raw:
            raise Refusal(
                f"{slug}: per-plan 'recommendation' is no longer used; pass one summary per effort via --efforts"
            )
        unknown_keys = sorted(set(raw) - PLAN_SUMMARY_KEYS)
        if unknown_keys:
            raise Refusal(f"{slug}: unknown plan summary field(s): {', '.join(unknown_keys)}")

        prs_raw = raw.get("prs")
        if not isinstance(prs_raw, list) or not prs_raw:
            raise Refusal(f"{slug}: prs must be a non-empty list of positive integers")
        prs: list[int] = []
        for pr in prs_raw:
            if isinstance(pr, bool) or not isinstance(pr, int) or pr <= 0:
                raise Refusal(f"{slug}: each PR number must be a positive integer, got {pr!r}")
            prs.append(pr)

        summary = raw.get("summary")
        if not isinstance(summary, str) or not summary.strip():
            raise Refusal(f"{slug}: summary must be a non-empty string")
        done = raw.get("done")
        if not isinstance(done, str) or not done.strip():
            raise Refusal(f"{slug}: done must be a non-empty string")

        leftovers_raw = raw.get("leftovers")
        if not isinstance(leftovers_raw, list):
            raise Refusal(f"{slug}: leftovers must be a list")
        leftovers: list[dict] = []
        for lo_index, lo in enumerate(leftovers_raw):
            if not isinstance(lo, dict):
                raise Refusal(f"{slug}: leftover #{lo_index + 1} must be a JSON object")
            lo_unknown = sorted(set(lo) - LEFTOVER_KEYS)
            if lo_unknown:
                raise Refusal(f"{slug}: leftover #{lo_index + 1} has unknown field(s): {', '.join(lo_unknown)}")
            text = lo.get("text")
            if not isinstance(text, str) or not text.strip():
                raise Refusal(f"{slug}: leftover #{lo_index + 1} text must be a non-empty string")
            decision_needed = lo.get("decision_needed", False)
            if not isinstance(decision_needed, bool):
                raise Refusal(f"{slug}: leftover #{lo_index + 1} decision_needed must be a boolean")
            leftovers.append({"text": text.strip(), "decision_needed": decision_needed})

        validated.append({
            "slug": slug,
            "prs": prs,
            "summary": summary.strip(),
            "done": done.strip(),
            "leftovers": leftovers,
        })
    return validated


def _validate_effort_summaries(
    efforts_present: dict[str, str],
    effort_summaries: dict[str, dict] | None,
) -> dict[str, dict]:
    """Validate that `--efforts` covers exactly the effort slugs linked to plans on this page.

    Status alone explicitly records that nothing is up for decision. Missing entries and incomplete proposals
    must still fail before replacing a live page, where losing a picker could hide an outstanding answer.
    """
    if effort_summaries is None:
        raw: dict[str, dict] = {}
    elif isinstance(effort_summaries, dict):
        raw = effort_summaries
    else:
        raise Refusal("--efforts must be a JSON object keyed by effort slug")

    extra = sorted(set(raw) - set(efforts_present))
    if extra:
        raise Refusal(f"unknown effort(s) in --efforts not linked to any plan on this page: {', '.join(extra)}")

    validated: dict[str, dict] = {}
    for effort_slug in efforts_present:
        entry = raw.get(effort_slug)
        if not isinstance(entry, dict):
            raise Refusal(f"effort {effort_slug}: include an effort summary via --efforts")
        unknown_keys = sorted(set(entry) - EFFORT_SUMMARY_KEYS)
        if unknown_keys:
            raise Refusal(f"effort {effort_slug}: unknown field(s) in --efforts: {', '.join(unknown_keys)}")
        status_val = entry.get("status")
        if status_val is not None and not isinstance(status_val, str):
            raise Refusal(f"effort {effort_slug}: status must be a string")
        todos_raw = entry.get("proposed_todos")
        todos: list[str] = []
        if todos_raw is not None:
            if not isinstance(todos_raw, list):
                raise Refusal(f"effort {effort_slug}: proposed_todos must be a list of strings")
            for item in todos_raw:
                if not isinstance(item, str) or not item.strip():
                    raise Refusal(f"effort {effort_slug}: each proposed_todos entry must be a non-empty string")
                todos.append(item.strip())
        status = status_val.strip() if status_val else ""
        if set(entry) == {"status"} and status:
            validated[effort_slug] = {"status": status}
            continue

        rec = entry.get("recommendation")
        if not isinstance(rec, str) or not rec.strip():
            raise Refusal(f"effort {effort_slug}: include a non-empty recommendation or status alone via --efforts")
        choices = entry.get("choices")
        if (not isinstance(choices, dict) or "leave-as-is" not in choices or len(choices) < 2
                or set(choices) - set(EFFORT_ACTIONS)
                or any(not isinstance(text, str) or not text.strip() for text in choices.values())):
            raise Refusal(f"effort {effort_slug}: explain leave-as-is and each offered action in choices "
                          "(offer at least one of continue, reconsider, pause, finish)")
        if todos and "continue" not in choices:
            raise Refusal(f"effort {effort_slug}: proposed_todos require a continue choice")
        validated[effort_slug] = {
            "recommendation": rec.strip(),
            "choices": {key: text.strip() for key, text in choices.items()},
            "status": status,
            "proposed_todos": todos,
        }
    return validated


def _validate_council(council: object, expected: list[str], records: dict[str, str]) -> dict[str, dict]:
    """Require an opinion for each plan with leftovers and each open effort question only.

    `expected` holds those plan slugs and `effort:<effort-slug>` keys. A clean plan leaves nothing to decide, so the
    council is not asked about it and an entry for one is refused. A plan the council did not get to must say so with
    `{"unavailable": reason}`: leaving it out would look as if the council had nothing to say. Each valid entry gains
    `answers`, the members' own words cut from its decision record, so the page shows them unedited.
    """
    if not isinstance(council, dict):
        raise Refusal("--council must be a JSON object keyed by plan slug or effort:<effort-slug>")
    if set(council) != set(expected):
        missing, extra = sorted(set(expected) - set(council)), sorted(set(council) - set(expected))
        raise Refusal(f"--council does not match this page; missing: {missing}, not expected: {extra}")

    def text(where: str, value: object) -> str:
        if not isinstance(value, str) or not value.strip():
            raise Refusal(f"council {where} must be a non-empty string")
        return value.strip()

    validated: dict[str, dict] = {}
    for key, entry in council.items():
        if not isinstance(entry, dict):
            raise Refusal(f"council {key}: must be a JSON object")
        if set(entry) == {"unavailable"}:
            validated[key] = {"unavailable": text(f"{key}: unavailable", entry["unavailable"])}
            continue
        if set(entry) != COUNCIL_KEYS:
            raise Refusal(f"council {key}: expected the fields {', '.join(sorted(COUNCIL_KEYS))}, or only unavailable")
        items = entry["items"]
        if not isinstance(items, list) or not items:
            raise Refusal(f"council {key}: items must be a non-empty list")
        for item in items:
            if not isinstance(item, dict) or set(item) != COUNCIL_ITEM_KEYS:
                raise Refusal(f"council {key}: each item needs exactly {', '.join(sorted(COUNCIL_ITEM_KEYS))}")
            if item["outcome"] not in COUNCIL_BADGES:
                raise Refusal(f"council {key}: outcome must be one of {', '.join(COUNCIL_BADGES)}")
        record = text(f"{key}: record", entry["record"])
        _, found, answers = records.get(record, "").partition("\n## Members' answers\n")
        if not found or not answers.strip():
            raise Refusal(f"council {key}: no members' answers in the record {record}")
        validated[key] = {
            "items": [{
                "about": text(f"{key}: about", item["about"]),
                "outcome": item["outcome"],
                "opinion": text(f"{key}: opinion", item["opinion"]),
            } for item in items],
            "why": text(f"{key}: why", entry["why"]),
            "differed": text(f"{key}: differed", entry["differed"]),
            "answers": answers.partition("\n## ")[0].strip(),
        }
    return validated


def _council_badge(outcome: str) -> str:
    """Use the same cue for a recommendation and the approval that authorizes it."""
    return f'<span class="badge {COUNCIL_BADGES[outcome]}">{outcome}</span>'


def _render_council(key: str, entry: dict) -> str:
    """Render the product council's opinion on one plan or effort, with a feedback picker of its own.

    This block changes nothing on its own (reviewing.md, "The council's opinion"): only an explicit council-following
    pick on the plan's own picker authorizes adopting the council's recommendations. It comes after the maintainer's own
    picker so that their decision isn't led by it. The `council:` prefix keeps the picker's id apart from plan slugs and
    `effort:` pickers, so agreeing with the council can never be read as an approval or an instruction. "Skip" lets them
    say in one click that they'd rather not judge the opinion, for example because they used it without studying it. It
    counts the same as a blank box: the decision stays unreviewed.
    """
    e = html.escape
    title = '<span class="title">Council\'s opinion</span>'
    if "unavailable" in entry:
        return f'<div class="callout">{title}<p>No opinion on this one: {e(entry["unavailable"])}</p></div>'
    items = "".join(
        f'<li><strong>{e(i["about"])}</strong> {_council_badge(i["outcome"])}'
        f'<br>{e(i["opinion"])}</li>'
        for i in entry["items"]
    )
    name = key.removeprefix("effort:")
    return (
        f'<div class="callout">{title}<ul>{items}</ul>'
        f'<p><strong>Why:</strong> {e(entry["why"])}</p>'
        f'<p><strong>Where the members differed:</strong> {e(entry["differed"])}</p>'
        f'<details><summary>The members\' full answers</summary><pre>{e(entry["answers"])}</pre></details>'
        '<p class="feedback-label"><strong>Rate the advice</strong> · Feedback only. This won’t approve the plan or request work.</p>'
        f'<div data-pick="council:{e(key)}" data-label="Council on {e(name)}" '
        'data-placeholder="What did the council get right or wrong? (optional)">'
        '<span data-value="agree">Agree</span>'
        '<span data-value="partly">Partly</span>'
        '<span data-value="disagree">Disagree</span>'
        '<span data-value="skip">Skip</span></div></div>'
    )


def _split_leftovers(plan: dict) -> tuple[list[dict], list[dict]]:
    """Separate leftovers that require a maintainer decision from routine FYI notes."""
    decisions = [lo for lo in plan["leftovers"] if lo["decision_needed"]]
    fyis = [lo for lo in plan["leftovers"] if not lo["decision_needed"]]
    return decisions, fyis


def _attention_badges(decisions: list[dict], fyis: list[dict]) -> str:
    """Return status badge HTML summarizing whether a plan is clean, has FYI notes, or needs a decision."""
    badges: list[str] = []
    if decisions:
        noun = "decision" if len(decisions) == 1 else "decisions"
        badges.append(f'<span class="badge red">{len(decisions)} {noun}</span>')
    if fyis:
        badges.append(f'<span class="badge amber">{len(fyis)} FYI</span>')
    if not badges:
        badges.append('<span class="badge green">Clean</span>')
    return " ".join(badges)


def _render_overview_table(
    grouped: list[tuple[tuple[str, str] | None, list[dict]]],
) -> list[str]:
    """Render a scannable top-of-page index table in the same grouped order as the detailed sections below."""
    e = html.escape
    rows: list[str] = []
    for effort, group_plans in grouped:
        if effort is None:
            effort_cell = '<span class="muted">Standalone</span>'
        else:
            effort_slug, title = effort
            effort_cell = f'<a href="#effort-{e(effort_slug)}">{e(title)}</a>'
        for plan in group_plans:
            slug = plan["slug"]
            decisions, fyis = _split_leftovers(plan)
            badges = _attention_badges(decisions, fyis)
            rows.append(
                "<tr>"
                f'<td><a href="#plan-{e(slug)}"><code>{e(slug)}</code></a></td>'
                f"<td>{effort_cell}</td>"
                f"<td>{badges}</td>"
                f'<td>{e(plan["summary"])}</td>'
                "</tr>"
            )
    return [
        '<div id="overview"><h2>At a glance</h2>',
        "<table><thead><tr><th>Plan</th><th>Effort</th><th>Attention</th><th>Summary</th></tr></thead>"
        f"<tbody>{''.join(rows)}</tbody></table></div>",
    ]


def _approval_cards(has_opinion: bool) -> str:
    """Keep the submission vocabulary stable even when the visible titles are shortened.

    The artifact saves a choice by value and sends its data-label back to the reviewer. Keep the consequence
    inside the click target so the explanation stays with the right action when the cards stack.
    """
    choices = [
        ("approve", "Approve", "Approve", "Close this plan as it stands."),
    ]
    if has_opinion:
        confident = _council_badge("confident")
        tentative = _council_badge("tentative")
        choices.extend([
            ("approve-follow-council", "Approve and follow the council's recommendation",
             "Approve + follow council", f"{confident} + {tentative}"),
            ("approve-follow-council-confident", "Go with the council's opinion where they are confident",
             "Approve + follow council", f"{confident} only"),
        ])
    return "".join(
        f'<article class="option" data-value="{value}" data-label="{label}">'
        f'<strong>{title}</strong><span>{effect}</span></article>'
        for value, label, title, effect in choices
    )


def _render_plan(
    repo: str,
    plan: dict,
    report_text: str,
    heading: str,
    *,
    position: int,
    count: int,
    has_council_opinion: bool = False,
) -> list[str]:
    """Render one landed plan's summary, decision callout, FYI leftovers, collapsed report and approve picker.

    Headings carry only the literal plan slug so `interactive-artifact` anchors comments cleanly by plan name; status
    badges sit on the metadata line directly below.

    When `has_council_opinion` is true (the plan has an available council opinion, not an `unavailable` placeholder),
    the plan picker adds two council-following buttons alongside `Approve` so the maintainer can explicitly adopt the
    council's recommendations — or only its confident ones — in one click. Clean plans and plans whose council opinion
    was unavailable keep only `Approve`.
    """
    e = html.escape
    slug = plan["slug"]
    decisions, fyis = _split_leftovers(plan)
    badges = _attention_badges(decisions, fyis)
    links = ", ".join(f'<a href="https://github.com/{e(repo)}/pull/{n}/changes">#{n}</a>' for n in plan["prs"])
    back = '<a href="#overview">Back to overview ↑</a>' if count > 1 else ""
    parts = [
        f'<section class="review-plan" aria-labelledby="plan-{e(slug)}">',
        f'<div class="plan-divider"><strong>Plan {position} of {count}</strong>{back}</div>',
        f'<{heading} id="plan-{e(slug)}">{e(slug)}</{heading}>',
        f'<p class="plan-meta">{badges} {links}</p>',
        f'<p class="plan-summary"><strong>{e(plan["summary"])}</strong></p>',
        f"<p>{e(plan['done'])}</p>",
    ]
    if decisions:
        title = "Decision needed" if len(decisions) == 1 else "Decisions needed"
        if len(decisions) == 1:
            body = f"<p>{e(decisions[0]['text'])}</p>"
        else:
            body = "<ul>" + "".join(f"<li>{e(lo['text'])}</li>" for lo in decisions) + "</ul>"
        parts.append(f'<div class="callout warn"><span class="title">{title}</span>{body}</div>')
    if fyis:
        items = "".join(f"<li>{e(lo['text'])}</li>" for lo in fyis)
        parts.append(f"<p><strong>Left over (FYI):</strong></p><ul>{items}</ul>")
    url = f"https://github.com/{e(repo)}/blob/main/plans/reports/{e(slug)}.report.md"
    parts.append(f'<details><summary>Full report (<a href="{url}">on GitHub</a>)</summary>'
                 f"<pre>{e(report_text)}</pre></details>")
    parts.append('<p class="plan-action"><strong>Your decision</strong> · Select one or leave blank for later.</p>')
    parts.append(f'<div data-pick="{e(slug)}" data-label="{e(slug)}" class="options plan-choices" '
                 'data-placeholder="Follow-up, TODO, or question (optional)">'
                 f"{_approval_cards(has_council_opinion)}</div>")
    return parts


def effort_picker(repo: str, effort: str, title: str, summary: dict) -> str:
    """Render one consolidated effort decision block keyed by `effort:<effort-slug>`.

    Only the reviewer knows what work is already scheduled. Keep their explanation inside each click target
    and the submitted value independent of edits to that explanation.
    """
    e = html.escape
    url = f"https://github.com/{e(repo)}/blob/main/efforts/{e(effort)}.md"
    rec_body = f"<p>{e(summary['recommendation'])}</p>"
    if summary["proposed_todos"]:
        todo_items = "".join(f"<li>{e(item)}</li>" for item in summary["proposed_todos"])
        rec_body += f"<p><strong>Proposed TODOs if you pick Continue:</strong></p><ul>{todo_items}</ul>"
    choices = summary["choices"]
    cards = "".join(
        f'<article class="option" data-value="{action}" data-label="{EFFORT_ACTION_LABELS[action]}">'
        f'<strong>{EFFORT_ACTION_LABELS[action]}</strong><span>{e(choices[action])}</span></article>'
        for action in EFFORT_ACTIONS if action in choices
    )
    return "\n".join([
        f'<h3>What next for <a href="{url}">{e(title)}</a>?</h3>',
        f'<div class="callout"><span class="title">Recommendation</span>{rec_body}</div>',
        '<p class="plan-action"><strong>Your decision</strong> · Pick <strong>Leave as is</strong> '
        '(or leave unselected) to keep the effort open with no side effects.</p>',
        f'<div data-pick="effort:{e(effort)}" data-label="Effort: {e(title)}" class="options" '
        f'data-placeholder="Adjust next steps, change direction, or ask a question">{cards}</div>',
    ])


def review_page(plans: list[dict], reports: dict[str, str], repo: str, status: str, total: str, note: str,
                *, efforts: dict[str, tuple[str, str]],
                effort_summaries: dict[str, dict] | None = None,
                council: dict[str, dict] | None = None,
                council_records: dict[str, str] | None = None) -> str:
    """The review page's body fragment (reviewing.md, "Reviewing the plans").

    Multi-plan pages open with an "At a glance" summary table linking to each plan with Clean / FYI / Decision badges.
    Standalone plans get an `h2`; effort-linked plans are grouped up front under an effort `h2` (with the effort title,
    brief link and status before any plan), then each plan as an `h3`. Only an unresolved effort question gets
    an `effort:<effort-slug>` picker and its own council feedback.

    The reviewer supplies the plan summaries and one effort summary per effort via `--efforts`. The checkout supplies
    the effort links keyed by plan, so omitting an effort summary cannot silently drop a decision from the page.

    `council` holds opinions on plan leftovers and open effort questions, and `council_records` the text
    of the decision records it names. `None` leaves the council off the page; the command line always asks for it. Plans
    with an available opinion (not `unavailable`) get two council-following choices alongside `Approve` in their own
    plan picker.

    Every string from a report, a summary or the council is HTML-escaped; only the page's own markup is not.
    """
    validated_plans = _validate_plans(plans)
    for plan in validated_plans:
        slug = plan["slug"]
        if slug not in reports or not isinstance(reports[slug], str):
            raise Refusal(f"{slug}: missing report text")

    grouped = _group_review_plans(validated_plans, efforts)
    efforts_present = {effort[0]: effort[1] for effort, _ in grouped if effort is not None}
    validated_efforts = _validate_effort_summaries(efforts_present, effort_summaries)
    questions = {slug for slug, summary in validated_efforts.items() if "choices" in summary}
    opinions: dict[str, dict] = {}
    if council is not None:
        keys = [p["slug"] for p in validated_plans if p["leftovers"]] + [f"effort:{slug}" for slug in sorted(questions)]
        opinions = _validate_council(council, keys, council_records or {})

    e = html.escape
    has_efforts = bool(efforts_present)
    order_note = " (effort-linked plans are grouped under their effort)" if has_efforts else ""
    tldr = f"<p><strong>Landing monitor:</strong> {e(status)}</p>"
    if note:
        tldr += f"<p>{e(note)}</p>"
    effort_help = (
        " Effort questions cover separate decisions. Picking Leave as is (or leaving one unselected) leaves the effort "
        "open and keeps any earlier decision in effect with no side effects."
        if questions else ""
    )
    council_help = (
        "<details><summary>How council choices work</summary><p>When a plan has a council opinion, its picker also offers "
        "<strong>Approve and follow the council's recommendation</strong> (approves the plan and carries out the "
        "council's recommendations for it) and <strong>Go with the council's opinion where they are confident</strong> "
        "(approves the plan and acts only on items where the council is confident, leaving tentative and deadlocked "
        "items untouched). Picking <strong>Approve</strong> closes the plan as-is. Anything you write in the plan's "
        "box can still adjust or override any of those (for example, excluding an item).</p>"
        "<p>The separate <strong>Council's opinion</strong> box and its Agree / Partly / Disagree / Skip picker still "
        "change nothing on their own; those answers are only logged to evaluate and improve the council. Pick Skip, or "
        "leave that box blank, if you'd rather not judge one.</p></details>"
        if opinions else ""
    )
    # Embed only our static stylesheet. The artifact serves a fragment and refreshes it in the open tab.
    css = pathlib.Path(__file__).with_name("review.css").read_text(encoding="utf-8")
    parts = [
        f"<style>{css}</style>",
        "<h1>Landed plans to review</h1>",
        f"<p>Showing {len(validated_plans)} of {e(total)} landed plans awaiting review, oldest first{order_note}.</p>",
        f'<div class="tldr">{tldr}'
        "<p>Approval ends tracking. The work stays on main. Use the plan’s text box for questions, follow-ups or exceptions."
        f"{effort_help}</p>{council_help}</div>",
    ]
    if len(validated_plans) > 1:
        parts.extend(_render_overview_table(grouped))
    # Number in display order, including plans brought together under one effort.
    position = 0
    for effort, group_plans in grouped:
        if effort is not None:
            effort_slug, title = effort
            effort_summary = validated_efforts[effort_slug]
            effort_url = f"https://github.com/{e(repo)}/blob/main/efforts/{e(effort_slug)}.md"
            slug_list = ", ".join(f"<code>{e(p['slug'])}</code>" for p in group_plans)
            if len(group_plans) == 1:
                lead = f"1 landed plan: {slug_list}"
            else:
                lead = f"{len(group_plans)} landed plans (oldest first): {slug_list}"
            if effort_summary["status"]:
                lead += f" · {e(effort_summary['status'])}"
            parts.append(
                f'<h2 id="effort-{e(effort_slug)}"><span class="badge blue">Effort</span> '
                f'<a href="{effort_url}">{e(title)}</a></h2>'
            )
            parts.append(f'<p class="muted">{lead}</p>')
        for plan in group_plans:
            position += 1
            opinion = opinions.get(plan["slug"])
            has_opinion = opinion is not None and "unavailable" not in opinion
            parts.extend(_render_plan(repo, plan, reports[plan["slug"]], "h3" if effort else "h2",
                                      position=position, count=len(validated_plans), has_council_opinion=has_opinion))
            if opinion is not None:
                parts.append(_render_council(plan["slug"], opinion))
            parts.append("</section>")
        if effort is not None and effort_slug in questions:
            parts.append(effort_picker(repo, effort_slug, title, effort_summary))
            if opinions:
                parts.append(_render_council(f"effort:{effort_slug}", opinions[f"effort:{effort_slug}"]))
    return "\n".join(parts) + "\n"


def cmd_review_page(ctx: Ctx, args) -> None:
    """Write the review page fragment, reading each report from the checkout (the reviewer's fresh clone of main)."""
    plans: list[dict] = []
    for part in args.parts:
        loaded = _load_json(pathlib.Path(part), "summaries")
        if not isinstance(loaded, list):
            raise Refusal(f"summaries ({part}): expected a JSON array of plan summaries")
        plans.extend(loaded)
    validated_plans = _validate_plans(plans)

    effort_summaries: dict[str, dict] | None = None
    if args.efforts is not None:
        loaded_efforts = _load_json(pathlib.Path(args.efforts), "--efforts")
        if not isinstance(loaded_efforts, dict):
            raise Refusal("--efforts must be a JSON object keyed by effort slug")
        effort_summaries = loaded_efforts

    reports: dict[str, str] = {}
    for p in validated_plans:
        slug = p["slug"]
        report_path = ctx.checkout / "plans/reports" / f"{slug}.report.md"
        try:
            reports[slug] = report_path.read_text(encoding="utf-8")
        except OSError as err:
            raise Refusal(f"{slug}: cannot read report {report_path}: {err}") from err
    efforts = review_efforts(ctx, [p["slug"] for p in validated_plans])

    # Only the records are read here. `review_page` checks the shape, so anything malformed is left for it to refuse.
    council = _load_json(pathlib.Path(args.council), "--council")
    if not isinstance(council, dict):
        raise Refusal("--council must be a JSON object keyed by plan slug or effort:<effort-slug>")
    council_records: dict[str, str] = {}
    for entry in council.values():
        name = entry.get("record") if isinstance(entry, dict) else None
        if isinstance(name, str):
            try:
                council_records[name.strip()] = (ctx.checkout / name.strip()).read_text(encoding="utf-8")
            except OSError as err:
                raise Refusal(f"cannot read the council record {name}: {err}") from err
    args.out.write_text(
        review_page(
            validated_plans, reports, ctx.repo, args.monitor_status, args.total, args.note,
            efforts=efforts, effort_summaries=effort_summaries, council=council, council_records=council_records,
        ),
        encoding="utf-8",
    )
    print(args.out, len(validated_plans))


# --- Command line ---------------------------------------------------------------------------------------------------


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--checkout", type=pathlib.Path, default=SCRIPT_CHECKOUT,
                        help="the checkout to work in (default: the one holding this script)")
    parser.add_argument("--repo", help="OWNER/NAME (default: from the checkout's origin remote)")
    sub = parser.add_subparsers(dest="command", required=True, metavar="COMMAND")
    round_arg = argparse.ArgumentParser(add_help=False)
    round_arg.add_argument("--round", type=round_number, required=True, metavar="N",
                           help="this round's number; its text files are the round/N record")

    def add(name: str, func, help: str, parents=(round_arg,)) -> argparse.ArgumentParser:
        p = sub.add_parser(name, help=help, parents=list(parents))
        p.set_defaults(func=func)
        return p

    add("round-start", cmd_round_start, "fix the round's [complete] plans in its record")
    add("bases", cmd_bases, "each plan's base, main's landed work since it, and any plans/ touch")
    add("stack", cmd_stack, "stack the plans in queue order on main@origin and list conflicts")
    p = add("diffs", cmd_diffs, "write the cross-plan review's diffs to the round's scratch directory")
    p.add_argument("--oldest-base", required=True, help="the oldest plan base, as `bases` prints it")
    p.add_argument("--scratch", type=pathlib.Path, required=True,
                   help="the round's scratch directory (diffs go to its diffs/; never inside the record)")
    add("pr-map", cmd_pr_map, "write prs.txt: each bookmark's one open PR")
    add("tested", cmd_tested, "write tested_commits.txt as the combined checks start")
    add("claim", cmd_claim, "step 1: claim one plan for landing").add_argument("slug")
    p = add("land", cmd_land, "step 5: land a claimed plan's PRs bottom-up, then compare main")
    p.add_argument("slug")
    p.add_argument("claim")
    add("claim-land", cmd_claim_land, "claim and land one plan back to back").add_argument("slug")
    add("verify", cmd_verify, "compare main with the tested tree at a top bookmark").add_argument("top")
    p = add("record", cmd_record, "run queue landed with the plan's final notes and clear the claim")
    p.add_argument("slug")
    p.add_argument("claim")
    p.add_argument("merged", help="comma-separated PR numbers that merged")
    add("assemble-notes", cmd_assemble_notes, "fill the shared checks into a plan's notes and rewrap").add_argument(
        "slug")
    p = add("round-end", cmd_round_end, "back to main, abandon landed heads, push the records, show size and status")
    p.add_argument("--skip-unmerged", action="store_true", help="keep the heads of round PRs that did not merge")
    add("log", cmd_log, "append stdin to the monitor log's History and refresh its Status", parents=())
    p = add("land-docs-prs", cmd_land_docs_prs, "open and land single-commit PRs that need no checks", parents=())
    p.add_argument("--jjstack", type=pathlib.Path, required=True, help="the jjstack skill's scripts/jjstack")
    p.add_argument("pairs", nargs="+", metavar="BOOKMARK=MESSAGE_FILE")
    add("approve", cmd_approve, "queue approve each slug from a fresh origin/main", parents=()).add_argument(
        "slugs", nargs="+", metavar="SLUG")
    p = add("review-page", cmd_review_page, "build the review page's body fragment", parents=())
    p.add_argument("--out", type=pathlib.Path, required=True)
    p.add_argument("--monitor-status", required=True, help="the monitor log's Status line")
    p.add_argument("--total", required=True, help="how many landed plans await review in all")
    p.add_argument("--note", default="", help="one more sentence for the page's summary box")
    p.add_argument("--efforts", type=pathlib.Path,
                   help="Per effort, supply {status} or {recommendation, choices, status?, proposed_todos?}")
    p.add_argument("--council", type=pathlib.Path, required=True,
                   help="JSON object keyed by each plan with leftovers and effort:<slug> for open questions, with "
                        "{record, items, why, differed} or {unavailable}; records are paths in the checkout")
    p.add_argument("parts", nargs="+", metavar="SUMMARIES_JSON")
    return parser


def round_number(text: str) -> int:
    """argparse type for `--round`: a positive decimal without leading zeros, the form the records tool accepts."""
    if not re.fullmatch(r"[1-9][0-9]*", text):
        raise argparse.ArgumentTypeError(f"expected a positive round number without leading zeros, got {text!r}")
    return int(text)


def main(argv: list[str], records: list[str] | None = None) -> int:
    """Run one command. `records` replaces the records tool's argv prefix (`cargo xtask records`); tests pass a
    stand-in so that no test builds or runs the real tool."""
    args = build_parser().parse_args(argv)
    try:
        checkout = args.checkout.resolve()
        ctx = Ctx(checkout, args.repo or default_repo(checkout), list(records or DEFAULT_RECORDS))
        return args.func(ctx, args) or 0
    except Refusal as err:
        print(err, file=sys.stderr)
        return EXIT_FAIL


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
