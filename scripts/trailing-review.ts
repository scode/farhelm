#!/usr/bin/env -S deno run -A
/**
 * The mechanical steps of a trailing code review, so the agent running one neither rewrites them nor reads their data.
 *
 * `review_feedback_queue/.agents/trailing-review.md` is the procedure and says when each command runs. The script never
 * decides anything: which changes form a group, whether a turn was good enough, what a finding is worth and what gets
 * queued all stay with the agent. It exists because one review (through 02a74e95, 2026-12-22) spent much of the
 * coordinating session's context on writing about twenty throwaway scripts and on output that printed whole records and
 * files. Every command here therefore prints short lines and names the file that holds the rest.
 *
 *     scripts/trailing-review.ts start <run> --skill <persistent-review dir> --model <id> --effort <level>
 *                                [--include <path prefix>]... [--exclude <path prefix>]... [--max <reviewers>]
 *     scripts/trailing-review.ts groups <run> <groups.json>
 *     scripts/trailing-review.ts turn <run> <group> initial|synthesis|discovery|record [--extra <file>]
 *     scripts/trailing-review.ts status <run> [<group>...]
 *     scripts/trailing-review.ts record <run> <group>/<id>...
 *     scripts/trailing-review.ts dispose <run> <decisions.json>
 *     scripts/trailing-review.ts usage <run>
 *     scripts/trailing-review.ts publish <run> <items.json> <record.md>
 *
 * `<run>` is a directory in the caller's own scratch space. It holds everything the review produces; only `publish`
 * writes into the checkout. The `persistent-review` skill's `evidence` and `schedule` tools do the delivery audits and
 * run the turns, and the caller starts the `schedule run` daemon itself, because its lifetime belongs to the harness.
 *
 * NOTE: only Claude Code reviewers (`claude -p`) are supported. For another backend, `turn` is not usable: write that
 * turn's launch script from the shellout skill's harness file. The other commands do not care who reviewed.
 */

import $ from "jsr:@david/dax@0.50.1";
import { parseArgs } from "jsr:@std/cli@1.0.32/parse-args";
import { assertEquals, assertThrows } from "jsr:@std/assert@1.0.19";
import { dirname, fromFileUrl, resolve } from "jsr:@std/path@1.1.6";

const REPO = dirname(dirname(fromFileUrl(import.meta.url)));
const QUEUE = `${REPO}/review_feedback_queue`;

/** What `start` pins for the whole run, in `<run>/config.json`. Later commands read it and take no overrides. */
type Config = { base: string; tip: string; skill: string; model: string; effort: string };
/** One in-scope commit. `lines` is the size of its in-scope patch, for sizing groups. */
type Commit = { commit: string; subject: string; lines: number; paths: string[] };
/** `changes` entries are `<PR number or commit prefix>`, optionally `:<path prefix>[,<path prefix>]` to split a commit. */
type Group = { name: string; purpose: string; interfaces: string; changes: string[] };
type Event = { kind: string; id: string; state: string; summary: string; location: string; detail: string };
type Item = { name: string; bucket: keyof typeof HEADINGS; index: string };

const HEADINGS = {
  highest: "## Highest priority: security or data loss",
  high: "## High priority: material UX degradation",
  other: "## Other: correctness, diagnostics, cleanup, or convenience",
};

const readJson = async (path: string) => JSON.parse(await Deno.readTextFile(path));
const config = (run: string): Promise<Config> => readJson(`${run}/config.json`);
const exists = (path: string) => Deno.stat(path).then(() => true, () => false);

// ---------------------------------------------------------------------------------------------------------------------
// Scope: which changed paths are review targets
// ---------------------------------------------------------------------------------------------------------------------

/**
 * The path rules of `trailing-review.md`, "Review scope"; the first match wins.
 *
 * That section classifies by purpose, so these are only its usual consequences. A path no rule knows is `unclassified`,
 * which stops `groups` until the caller has decided with `--include` or `--exclude`: a new top-level directory must not
 * drop out of review silently.
 */
// deno-fmt-ignore
const SCOPE: [RegExp, "in" | "out", string][] = [
  [/^(lore|spec-lore)\//, "out", "historical records"],
  [/^plans\/.*\.(md|json)$/, "out", "plans and reports"],
  [/^review_feedback_queue\//, "out", "review feedback queue"],
  [/^efforts\//, "out", "effort briefs"],
  [/^(CONTRACT|SHARED)\/|(^|\/)(CONTRACT|INTERNALS|SPEC)(\.md$|\/)|^crates\/SHARED\//, "in", "spec tree"],
  [/^TRIAGE_OUTCOMES(_ARCHIVE)?\.md$/, "out", "decision ledgers"],
  [/^(TODO|FLAKES|FLAKES_ARCHIVE|BUGS|BUGS_BURNDOWN)\.md$/, "out", "TODO, flake and bug records"],
  [/(^|\/)AGENTS\.md$|(^|\/)\.agents\/.*\.md$/, "out", "agent instructions"],
  [/^releasing\/changelog\.d\/|^CHANGELOG\.md$|^releasing\/.*\.md$/, "out", "release prose"],
  [/^docs\/.*\.md$|^README\.md$|^website\/.*\.mdx?$/, "out", "ordinary documentation"],
  [/^(crates|vendor|xtask)\/|^Cargo\.(toml|lock)$/, "in", "product code and tests"],
  [/^(scripts|deflake|releasing|packaging|plans|website|docs|\.github|\.config)\//, "in", "maintainer tooling and configuration"],
];

/** Classify one path. The caller's own prefixes win over the rules. */
export function classify(path: string, include: string[] = [], exclude: string[] = []): [string, string] {
  if (include.some((p) => path.startsWith(p))) return ["in", "included by hand"];
  if (exclude.some((p) => path.startsWith(p))) return ["out", "excluded by hand"];
  const rule = SCOPE.find(([re]) => re.test(path));
  return rule ? [rule[1], rule[2]] : ["unclassified", "?"];
}

/** The per-commit patch of `paths`, never an endpoint diff: a change made and reverted inside the range must show. */
const patchOf = (commit: string, paths: string[]) =>
  $`git -C ${REPO} show --format= --no-renames ${commit} -- ${paths}`.text();

/**
 * Pin the range from the checkpoint on `origin/main` and inventory every commit in it. The caller fetches first.
 *
 * The checkpoint is read from the tip, not the checkout, so a stale checkout cannot supply an older one. The checkout
 * itself has to match the tip, because reviewers read surrounding code from it.
 */
async function start(run: string, flags: Record<string, string>, include: string[], exclude: string[]) {
  const tip = (await $`git -C ${REPO} rev-parse origin/main`.text()).trim();
  const checkpoint = await $`git -C ${REPO} show ${tip}:review_feedback_queue/TRAILING_REVIEW.md`.text();
  const base = checkpoint.match(/^Last reviewed commit: `([0-9a-f]{40})`$/m)?.[1];
  if (!base) throw new Error("no valid `Last reviewed commit:` line in TRAILING_REVIEW.md at origin/main");
  if ((await $`git -C ${REPO} merge-base --is-ancestor ${base} ${tip}`.noThrow()).code !== 0) {
    throw new Error(`checkpoint ${base} is not an ancestor of ${tip}`);
  }
  if (base === tip) return console.log(`nothing new to review: the checkpoint is the tip, ${tip}`);
  if ((await $`git -C ${REPO} diff --quiet ${tip}`.noThrow()).code !== 0) {
    throw new Error(`the checkout's files differ from ${tip}; put a clean working copy on it first`);
  }

  // One log call for the whole range: a git process per commit and path took most of a minute on 200 commits.
  const log = await $`git -C ${REPO} -c core.quotePath=false log --reverse --no-renames --numstat \
    --format=${"%x01%H%x02%P%x02%s"} ${base}..${tip}`.text();
  const rows: string[] = [], inScope: Commit[] = [], counts = new Map<string, number>();
  const entries = log.split("\x01").slice(1);
  for (const entry of entries) {
    const [head, ...stat] = entry.split("\n").filter(Boolean);
    const [commit, parents, subject] = head.split("\x02");
    if (parents.includes(" ")) throw new Error(`${commit} is a merge commit; this inventory cannot show its changes`);
    const paths: string[] = [];
    for (const path of stat.map((s) => s.split("\t")[2])) {
      const [verdict, reason] = classify(path, include, exclude);
      rows.push([commit, verdict, reason, path].join("\t"));
      counts.set(`${verdict}: ${reason}`, (counts.get(`${verdict}: ${reason}`) ?? 0) + 1);
      if (verdict === "in") paths.push(path);
    }
    if (paths.length) inScope.push({ commit, subject, lines: 0, paths });
  }
  for (const c of inScope) c.lines = (await patchOf(c.commit, c.paths)).split("\n").length;

  await Deno.mkdir(run, { recursive: true });
  const { skill, model, effort } = flags;
  const pinned: Config = { base, tip, skill: resolve(skill), model, effort };
  await Deno.writeTextFile(`${run}/config.json`, JSON.stringify(pinned, null, 1), { createNew: true });
  await Deno.writeTextFile(`${run}/inventory.tsv`, rows.join("\n") + "\n");
  await Deno.writeTextFile(`${run}/in-scope.json`, JSON.stringify(inScope, null, 1));
  await Deno.writeTextFile(`${run}/dispositions.jsonl`, "");
  await $`${pinned.skill}/schedule init ${run}/schedule --max ${flags.max ?? "8"}`.quiet();

  console.log(`range ${base}..${tip}\ncommits ${entries.length}, in scope ${inScope.length}; paths ${rows.length}`);
  for (const [k, n] of [...counts].sort()) console.log(`  ${k}: ${n}`);
  for (const r of rows.filter((r) => r.split("\t")[1] === "unclassified")) console.log(`UNCLASSIFIED ${r}`);
  console.log("in-scope commits: hash, patch lines, paths, subject");
  for (const c of inScope) console.log(`  ${c.commit.slice(0, 10)} ${c.lines} ${c.paths.length} ${c.subject}`);
  console.log(`total patch lines ${inScope.reduce((n, c) => n + c.lines, 0)}`);
}

// ---------------------------------------------------------------------------------------------------------------------
// Groups: pinned text, briefs and scheduler identities
// ---------------------------------------------------------------------------------------------------------------------

/**
 * Resolve each group's `changes` to commits and paths, and prove that every in-scope path of every commit has exactly
 * one owner. This is the coverage guarantee of the whole review: the delivery audits only check that a reviewer got
 * what its group holds.
 */
export function assign(commits: Commit[], groups: Group[]): Map<string, { commit: Commit; paths: string[] }[]> {
  const owner = new Map<string, string>(), out = new Map<string, { commit: Commit; paths: string[] }[]>();
  for (const g of groups) {
    if (!/^[a-z0-9-]+$/.test(g.name) || out.has(g.name)) throw new Error(`bad or repeated group name: ${g.name}`);
    const parts = g.changes.map((change) => {
      const [ref, prefixes] = change.split(":");
      const found = commits.filter((c) =>
        c.subject.endsWith(`(#${ref})`) || (ref.length >= 7 && c.commit.startsWith(ref))
      );
      if (found.length !== 1) throw new Error(`${g.name}: ${ref} names ${found.length} in-scope commits`);
      const wanted = prefixes?.split(",");
      const paths = found[0].paths.filter((p) => !wanted || wanted.some((w) => p.startsWith(w)));
      if (!paths.length) throw new Error(`${g.name}: ${change} selects no in-scope path`);
      for (const p of paths) {
        const key = `${found[0].commit} ${p}`;
        if (owner.has(key)) throw new Error(`${key} is in both ${owner.get(key)} and ${g.name}`);
        owner.set(key, g.name);
      }
      return { commit: found[0], paths };
    });
    // Commit order within a group follows history, whatever order the plan listed.
    out.set(g.name, parts.sort((a, b) => commits.indexOf(a.commit) - commits.indexOf(b.commit)));
  }
  const missing = commits.flatMap((c) => c.paths.filter((p) => !owner.has(`${c.commit} ${p}`)).map((p) => [c, p]));
  if (missing.length) {
    const list = missing.slice(0, 20).map(([c, p]) => `${(c as Commit).subject}: ${p}`).join("\n  ");
    throw new Error(`${missing.length} in-scope changes have no group:\n  ${list}`);
  }
  return out;
}

/** The persistent-review ceilings; a group over either is refused rather than handed to a reviewer. */
const MAX_LINES = 8000, MAX_BYTES = 256 * 1024;

async function groups(run: string, planFile: string) {
  const cfg = await config(run), plan: Group[] = await readJson(planFile);
  if ((await Deno.readTextFile(`${run}/inventory.tsv`)).includes("\tunclassified\t")) {
    throw new Error(
      "the inventory has unclassified paths; rerun `start` in a new directory with --include or --exclude",
    );
  }
  const assigned = assign(await readJson(`${run}/in-scope.json`), plan);

  // Everything is sized before anything is written, so a refused plan leaves nothing to clean up.
  const patches = new Map<string, string>();
  for (const [name, parts] of assigned) {
    let patch = "";
    for (const { commit, paths } of parts) {
      patch += `=== COMMIT ${commit.commit} ${commit.subject}\n${await patchOf(commit.commit, paths)}\n`;
    }
    const lines = patch.split("\n").length - 1, bytes = new TextEncoder().encode(patch).length;
    console.log(`${name}: ${parts.length} commits, ${lines} lines, ${bytes} bytes`);
    if (lines > MAX_LINES || bytes > MAX_BYTES) {
      throw new Error(`${name} is over ${MAX_LINES} lines or ${MAX_BYTES} bytes`);
    }
    patches.set(name, patch);
  }
  for (const g of plan) {
    const dir = `${run}/${g.name}`, patch = patches.get(g.name)!;
    await Deno.mkdir(`${dir}/scratch`, { recursive: true });
    await Deno.writeTextFile(`${dir}/source.patch`, patch, { createNew: true });
    await Deno.writeTextFile(`${dir}/session`, crypto.randomUUID());
    await Deno.writeTextFile(`${dir}/findings.jsonl`, "");
    await Deno.writeTextFile(`${dir}/progress.md`, `# ${g.name}\n\nState: not started\n`);
    await Deno.writeTextFile(
      `${dir}/brief.md`,
      brief(cfg, dir, g, assigned.get(g.name)!, patch.split("\n").length - 1),
    );
    await $`${cfg.skill}/evidence manifest ${dir}/manifest.json ${dir}/source.patch`.quiet();
    await $`${cfg.skill}/evidence register ${run}/dispositions.jsonl ${dir}/findings.jsonl`.quiet();
    await $`${cfg.skill}/schedule add ${run}/schedule ${g.name} --findings ${dir}/findings.jsonl`.quiet();
  }
}

/** The persistent-review skill requires this instruction in every initial and continuation prompt. */
const RECORD_NOW = `Your findings log is your complete record. As soon as you have a substantive finding, decide not to
report something you considered, or find a lead you cannot settle yet, append it as a \`finding\`, \`candidate\`, or
\`lead\` before any further analysis or read. Do not buffer records until a batch ends, a turn ends, a checkpoint, a final
response, or anticipated compaction; anything that exists only in your reply is lost. Finish the assigned pass after
recording a finding; finding an issue is not a reason to stop early. Validate findings through source and contract
analysis. Do not reproduce bugs or write reproductions. Existing tests and builds are allowed but not required.
Distinguish conclusions supported by source from behavior observed during execution.`;

/**
 * One reviewer's standing instructions. This carries what `recording.md`, "Running an agent review that feeds this
 * queue", says to tell a reviewer; when that section changes, change this with it.
 */
function brief(
  cfg: Config,
  dir: string,
  g: Group,
  parts: { commit: Commit; paths: string[] }[],
  lines: number,
): string {
  const paths = [...new Set(parts.flatMap((p) => p.paths))];
  return `# Reviewer brief: ${g.name}

You are reviewing changes that already landed on Farhelm's main branch. Farhelm runs and supervises coding-agent sessions.

Check whether each change does what it promises and preserves existing behavior users rely on. Follow the operation
through its callers. If state changes while an action is pending, does it still act on the target the user confirmed?
If the operation fails partway through, what happens to the user's work? Check for contradictions in the spec and
whether tests would catch the failures they claim to cover.

These questions are examples. Report other defects you find even when the spec is silent. Describe the consequences,
including any security impact, and use the usual priority buckets. Skip style issues.
Source inspection only: no exploit or payload construction, no network experiments.

## Scope

- Review range: ${cfg.base}..${cfg.tip} (first hash excluded). The checkout ${REPO} is at the second hash. The range's
  complete commit list is the first column of ${dirname(dir)}/inventory.tsv.
- Your group: ${g.purpose}
- Neighbouring groups, reviewed by others: ${g.interfaces}
- Mandatory text: all ${lines} lines of ${dir}/source.patch. It holds the in-scope per-commit patches of:
${parts.map((p) => `  - ${p.commit.commit} ${p.commit.subject}`).join("\n")}
- A later commit may change what an earlier one introduced. Judge each commit's change, and report a defect only if it is
  still present at the range's end, or say plainly that it was introduced and later removed.
- Read the surrounding code, callers and tests in the checkout as needed to judge the change. That is expected.
- Not targets: plans, queue and ledger files, TODO and flake records, agent instructions, lore, release prose, ordinary
  docs, and user-facing docs pages left stale by these changes.

## Read first

1. \`AGENTS.md\` at the checkout root (normally already in your context). Ignore its session-start and notification habits:
   do not load skills, do not notify anyone, ask nobody anything.
2. \`review_feedback_queue/AGENTS.md\`, "Priority buckets".
3. \`review_feedback_queue/.agents/recording.md\`, "What goes in a feedback file".
4. The spec. Run this from the checkout root and read what it lists as must-read in full, plus the detail sections of the
   rules that govern what you review. If it splits the list into shards, read the entries that govern your changes.

   scripts/spec-for ${paths.join(" ")}

Behavior a rule explicitly accepts is not a bug, but only when the rule's own text says it is accepted and why. A summary
line's "(accepted ...)" label without that in its detail section is not acceptance.

## Reading the mandatory text

Read all of source.patch, in order, with this command, one read per tool call, never piped, redirected or combined:

   ${cfg.skill}/evidence read ${dir}/manifest.json ${dir}/source.patch <first-line> <last-line>

At most 200 lines and 24,000 bytes per read; use about 150 lines and shrink the range if it is refused or clipped. Other
ways of reading that file earn no delivery credit. Read other files however you like, at most about 400 lines per command;
if a result says it was saved to a file, open that file before relying on it.

## Rules

- Create, modify or delete nothing in the checkout, and run no VCS command that changes anything (plain git log, show,
  diff, blame are fine; do not run jj). Scratch files go in ${dir}/scratch/ only.
- Take no action against any running Farhelm, its units or its processes. Do not run installers.
- Do not spawn subagents. Read the source yourself.
- Shell commands contain no globs and no $ expansions.
- Do not search review_feedback_queue/INDEX.md or its queue files, FILTER.md, BUGS.md, TODO.md, plans/ or
  TRIAGE_OUTCOMES.md. If you believe one of those covers a finding, still report it, with what you know in possible_cover.
- Flag a GUI handler that decides what a user-confirmed action acts on by reading live state when it runs instead of using
  what the render the user acted on showed (crates/gui/farhelm-gui/src/prompt/CONTRACT.md, R-CYFE7 and R-DT3YT).

## Recording

${RECORD_NOW}

Write one event to a JSON file in ${dir}/scratch/ (use your file-writing tool), then append it:

   ${cfg.skill}/evidence record ${dir}/findings.jsonl ${dir}/scratch/<event>.json

Event: {"version":1,"kind":"finding|candidate|lead","id":"f1","state":"open","summary":"...","location":"path:line","detail":"..."}
Use ids f1, f2 (findings), c1 (candidates), l1 (leads). Revise a record by appending an event with the same id and the
reason for the change. Close a lead by appending it as a finding or a candidate. "withdrawn" retracts a record. The
summary is one line that a coordinator can decide from without opening the detail; for a candidate that could be in the
highest bucket, it starts "[could be highest]".

A finding's detail contains, labelled:
- Commit: the hash that introduced it.
- TLDR: what goes wrong for the user, in plain terms, without code names.
- Details: exact file:line references at the range's end, why it is wrong, how to verify, what a fix looks like.
- Suggested bucket: highest, high or other, with the reason. Confidence: confirmed, or likely, naming the unverified premise.
- possible_cover: any rule or record you think may cover it, or none.
- proposed_drop: only if you think it should not be queued, with the basis and the exact text it cites, or none. Record
  every proposed drop here, whatever the bucket; a drop mentioned only in prose does not count.
A candidate's detail gives the reason it is set aside (refuted, with file:line; or accepted by a rule, with its ID, file
and quoted text) and whether it could be in the highest bucket. A spec-accepted candidate that could be highest is
recorded as a finding with proposed_drop instead.
A concern you investigated but could not settle is a finding whose summary starts "[unverified after investigation]" and
whose detail lists the checks done, the missing premise and what would settle it.

Keep ${dir}/progress.md current at the end of each turn: state, interface assumptions, next action. What does not fit in
the reply goes there.

## Replies

End each turn with a reply of at most 15 lines: what you checked, the ids appended or revised, ids of leads still open,
anything in scope left unread, and questions for neighbouring groups. Never leave out an unread range or a question to
save space. Do not restate records. In a discovery turn also state explicitly whether you found anything new. If your
context was compacted, reread this brief.
`;
}

// ---------------------------------------------------------------------------------------------------------------------
// Turns
// ---------------------------------------------------------------------------------------------------------------------

/** What each kind of turn asks for. `record` is a continuation that only asks for missing log entries. */
const TURNS = {
  initial: `Start your review. This is the initial turn: read the brief and the reading it names, read all of the
mandatory text through the evidence command, and review it against the surrounding code and the spec.
Synthesis across the group and a further discovery pass follow in later turns, so record leads you do not finish.`,
  synthesis: `Delivery of your mandatory text is verified complete. This is the synthesis turn. Your brief stands.

1. Read any must-read spec summaries you left unread and the detail sections that govern your changes.
2. Revisit your group as a whole under the original charter: how the changes work together in shared code, assumptions
   carried between batches, and each record you made. Correct, extend or withdraw records with reasons.
3. Finish whatever you named as unread that bears on your changes, and judge the soundness of new or changed spec text.
4. For each new or changed test, check whether it could fail for the reason it claims.
5. Settle every open lead as a finding or a candidate.`,
  discovery: `Delivery and synthesis are verified. This is a discovery turn. Your earlier findings are recorded. Reuse
your existing context and review the assigned group again under the original charter, looking beyond the issues already
found. Record new verified findings, things you considered and ruled out, and concrete leads that need investigation in
your findings log as you reach them, and cite their IDs in your reply; do not repeat or rephrase known findings, broaden
the scope, or invent issues to keep producing. An empty result is valid. At the end, briefly identify what you checked
and the IDs of any leads still open. A concern that remains unverified after actual investigation needs that label and a
record of the checks and missing premise; an uninvestigated lead still needs work. Do not provide private reasoning.`,
  record:
    `Your review turns are over. Start no new discovery. Record only what is asked for below, in your findings log.`,
};

const turnsRun = async (dir: string) => {
  let n = 0;
  while (await exists(`${dir}/turn${n + 1}.sh`)) n++;
  return n;
};

/**
 * Write the group's next turn and queue it. The scheduler refuses while the previous turn is queued or running, and the
 * turn's files are then removed again so the numbering stays that of turns that ran.
 */
async function turn(run: string, group: string, kind: string, extraFile?: string) {
  if (!Object.hasOwn(TURNS, kind)) throw new Error(`unknown turn kind ${kind}`);
  const cfg = await config(run), dir = `${run}/${group}`, n = await turnsRun(dir) + 1;
  if ((n === 1) !== (kind === "initial")) throw new Error(`turn ${n} of ${group} cannot be ${kind}`);
  const extra = extraFile ? `\n\n${await Deno.readTextFile(extraFile)}` : "";
  const session = await Deno.readTextFile(`${dir}/session`), t = `${dir}/turn${n}`;
  const streams = Array.from({ length: n }, (_, i) => `${dir}/turn${i + 1}.jsonl`).join(" ");
  await Deno.writeTextFile(
    `${t}.prompt`,
    `${TURNS[kind as keyof typeof TURNS]}${extra}\n\n${RECORD_NOW}\n\nYour brief is ${dir}/brief.md; ${
      n === 1 ? "read it in full before anything else." : "reread it if your context was compacted."
    }\n`,
  );
  // The reviewer's own exit status is the script's, so a failed turn is not reported as its audit's success.
  await Deno.writeTextFile(
    `${t}.sh`,
    `cd ${REPO} || exit 97
CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS=0 claude -p --model ${cfg.model} --effort ${cfg.effort} \\
  ${n === 1 ? "--session-id" : "--resume"} ${session} --dangerously-skip-permissions \\
  --output-format stream-json --verbose "$(cat ${t}.prompt)" < /dev/null > ${t}.jsonl 2> ${t}.err
s=$?
jq -r 'select(.type=="result") | .result // empty' ${t}.jsonl > ${t}.reply
${cfg.skill}/evidence audit claude ${session} ${REPO} ${dir}/manifest.json ${streams} > ${t}.audit.json || exit 98
exit $s
`,
  );
  const queued = await $`${cfg.skill}/schedule ready ${run}/schedule ${group} --script ${t}.sh --label ${kind} \
    --audit ${t}.audit.json`.noThrow().quiet();
  if (queued.code !== 0) {
    await Deno.remove(`${t}.sh`);
    await Deno.remove(`${t}.prompt`);
    throw new Error(`the scheduler refused ${group}: ${queued.stderr.trim()}`);
  }
  console.log(`queued ${group} turn ${n} (${kind})`);
}

/** The first `lines` lines, saying where the rest is; a reviewer that ignores the reply limit must not flood us. */
export function clip(text: string, lines: number, file: string): string {
  const all = text.trimEnd().split("\n");
  return all.length <= lines
    ? all.join("\n")
    : [...all.slice(0, lines), `[+${all.length - lines} lines: ${file}]`].join("\n");
}

const events = async (log: string): Promise<Event[]> =>
  (await Deno.readTextFile(log)).split("\n").filter(Boolean).map((l) => JSON.parse(l));

/** The latest event of each record, with its line in the log. */
export function latest(all: Event[]): Map<string, Event & { line: number }> {
  return new Map(all.map((e, i) => [e.id, { ...e, line: i + 1 }]));
}

/**
 * What the coordinator needs to judge ended turns: per waiting group, exit and audit, the clipped reply, and one line
 * per record the turn added. Record details are left out on purpose; `record` prints the ones a decision needs.
 */
async function status(run: string, only: string[]) {
  const { skill } = await config(run);
  const s = await $`${skill}/schedule status ${run}/schedule`.json();
  console.log(`seq ${s.seq} daemon ${s.daemon} ${JSON.stringify(s.counts)}`);
  if (s.running.length) console.log(`running: ${s.running.map((r: { id: string }) => r.id).join(", ")}`);
  for (const w of s.awaiting_parent) {
    if (only.length && !only.includes(w.id)) continue;
    const dir = `${run}/${w.id}`, reply = `${dir}/turn${w.turn}.reply`;
    console.log(`\n## ${w.id} turn ${w.turn} (${w.label}) exit ${w.exit} audit ${JSON.stringify(w.audit)}`);
    console.log(await exists(reply) ? clip(await Deno.readTextFile(reply), 20, reply) : "NO REPLY FILE");
    (await events(`${dir}/findings.jsonl`)).forEach((e, i) => {
      if (i >= w.findings_start_line) {
        console.log(`L${i + 1} ${e.kind} ${e.id} ${e.state}: ${e.summary} @ ${e.location}`);
      }
    });
  }
}

async function record(run: string, names: string[]) {
  for (const name of names) {
    const [group, id] = name.split("/");
    const e = latest(await events(`${run}/${group}/findings.jsonl`)).get(id);
    if (!e) throw new Error(`no record ${name}`);
    console.log(`\n### ${name} ${e.kind} ${e.state} L${e.line} ${e.location}\n${e.summary}\n${e.detail}`);
  }
}

// ---------------------------------------------------------------------------------------------------------------------
// Finishing: dispositions, usage, queue files and checkpoint
// ---------------------------------------------------------------------------------------------------------------------

const groupNames = async (run: string) => {
  const names: string[] = [];
  for await (const e of Deno.readDir(run)) if (await exists(`${run}/${e.name}/findings.jsonl`)) names.push(e.name);
  return names.sort();
};

/**
 * Record the coordinator's decisions, given as `{"<group>/<id>": [disposition, dedup group, reason]}`, and consolidate.
 *
 * Every open record needs its own entry, candidates included. A default for candidates would mark as accepted a
 * set-aside reason that nobody read, which is how a drop that the independent check should have seen gets lost.
 */
async function dispose(run: string, file: string) {
  const { skill } = await config(run), names = await groupNames(run);
  const decisions = new Map<string, [string, string, string]>(Object.entries(await readJson(file)));
  const open = new Map<string, { log: string; id: string; line: number }>();
  for (const g of names) {
    const log = `${run}/${g}/findings.jsonl`;
    for (const [id, e] of latest(await events(log))) {
      if (e.state === "open") open.set(`${g}/${id}`, { log, id, line: e.line });
    }
  }
  const undecided = [...open.keys()].filter((k) => !decisions.has(k));
  const unknown = [...decisions.keys()].filter((k) => !open.has(k));
  if (undecided.length || unknown.length) {
    throw new Error(
      `no decision for: ${undecided.join(", ") || "none"}; not an open record: ${unknown.join(", ") || "none"}`,
    );
  }
  for (const [key, at] of open) {
    const [disposition, group, reason] = decisions.get(key)!, event = `${run}/disposition-event.json`;
    await Deno.writeTextFile(
      event,
      JSON.stringify({ version: 1, kind: "disposition", ...at, disposition, group, reason }),
    );
    await $`${skill}/evidence dispose ${run}/dispositions.jsonl ${event}`.quiet();
  }
  const logs = names.map((g) => `${run}/${g}/findings.jsonl`);
  const c = await $`${skill}/evidence consolidate ${run}/dispositions.jsonl ${logs}`.json();
  await Deno.writeTextFile(`${run}/consolidated.json`, JSON.stringify(c, null, 1));
  const n = (v?: unknown[]) => v?.length ?? 0;
  console.log(
    `${JSON.stringify(c.counts)} undispositioned ${n(c.undispositioned)} stale ${n(c.stale)} open leads ${
      n(c.open_leads)
    }` +
      ` withdrawn ${n(c.withdrawn)}; details in ${run}/consolidated.json`,
  );
}

/** Session, turns and token use per group, for the completion record. */
async function usage(run: string) {
  const total = { turns: 0, input: 0, cacheRead: 0, output: 0 };
  for (const g of await groupNames(run)) {
    const dir = `${run}/${g}`, sum = { turns: await turnsRun(dir), input: 0, cacheRead: 0, output: 0 };
    for (let n = 1; n <= sum.turns; n++) {
      for (const l of (await Deno.readTextFile(`${dir}/turn${n}.jsonl`)).split("\n")) {
        if (!l.includes('"type":"result"')) continue;
        const u = JSON.parse(l).usage;
        sum.input += u.input_tokens + u.cache_creation_input_tokens;
        sum.cacheRead += u.cache_read_input_tokens;
        sum.output += u.output_tokens;
      }
    }
    for (const k of Object.keys(total) as (keyof typeof total)[]) total[k] += sum[k];
    console.log(g, await Deno.readTextFile(`${dir}/session`), JSON.stringify(sum));
  }
  console.log("total", JSON.stringify(total));
}

/** Append each item's line to the end of its bucket, keeping the order of what is there. */
export function addToIndex(index: string, items: Item[]): string {
  const at = Object.values(HEADINGS).map((h) => {
    if (index.split(`${h}\n`).length !== 2) throw new Error(`INDEX.md does not have exactly one heading "${h}"`);
    return index.indexOf(`${h}\n`);
  });
  const sections = at.map((from, i) => index.slice(from, at[i + 1]).trimEnd());
  for (const { name, bucket, index: text } of items) {
    const i = Object.keys(HEADINGS).indexOf(bucket);
    if (i < 0) throw new Error(`${name}: unknown bucket ${bucket}`);
    if (index.includes(`(${name})`)) throw new Error(`${name} is already in INDEX.md`);
    sections[i] += `\n\n- [\`${name}\`](${name}) — ${text}`;
  }
  return index.slice(0, at[0]) + sections.join("\n\n") + "\n";
}

/** Move the checkpoint and put `record` in place of the previous run's record, which goes to the top of the history. */
export function advance(
  checkpoint: string,
  history: string,
  base: string,
  tip: string,
  record: string,
): [string, string] {
  const at = checkpoint.indexOf("\n## Review through ") + 1, top = history.indexOf("\n## Review through ") + 1;
  const line = `Last reviewed commit: \`${base}\``;
  if (!at || !top || !checkpoint.slice(0, at).includes(line)) {
    throw new Error("the checkout's checkpoint is not this run's base, or a record heading is missing");
  }
  if (!record.startsWith("## Review through ")) {
    throw new Error("the record must start with `## Review through <hash>`");
  }
  return [
    checkpoint.slice(0, at).replace(line, `Last reviewed commit: \`${tip}\``) + record.trimEnd() + "\n",
    history.slice(0, top) + checkpoint.slice(at).trimEnd() + "\n\n" + history.slice(top),
  ];
}

/**
 * Write the review result into the checkout: each item's file from `<run>/drafts/`, its index line, the checkpoint and
 * the history. All of it is worked out before the first write. Neither index nor history is ever printed; they are the
 * two largest files of the queue. Changes to existing queue items are ordinary edits, made by hand.
 */
async function publish(run: string, itemsFile: string, recordFile: string) {
  const { base, tip } = await config(run), items: Item[] = await readJson(itemsFile);
  const files = new Map<string, string>();
  for (const { name } of items) {
    const body = await Deno.readTextFile(`${run}/drafts/${name}`);
    const wrong = !/^[a-z0-9-]+\.md$/.test(name) || !/^Reviewed commit: [0-9a-f]{40}$/m.test(body) ||
      !body.includes("\n## TLDR\n") || !body.includes("\n## Details\n");
    if (wrong || body.includes(run)) {
      throw new Error(`${name} does not follow the template, or names the run directory`);
    }
    if (files.has(name) || await exists(`${QUEUE}/${name}`)) throw new Error(`${name} exists already`);
    files.set(name, body);
  }
  const [checkpoint, history] = advance(
    await Deno.readTextFile(`${QUEUE}/TRAILING_REVIEW.md`),
    await Deno.readTextFile(`${QUEUE}/TRAILING_REVIEW_HISTORY.md`),
    base,
    tip,
    await Deno.readTextFile(recordFile),
  );
  files.set("INDEX.md", addToIndex(await Deno.readTextFile(`${QUEUE}/INDEX.md`), items));
  files.set("TRAILING_REVIEW.md", checkpoint);
  files.set("TRAILING_REVIEW_HISTORY.md", history);
  for (const [name, body] of files) await Deno.writeTextFile(`${QUEUE}/${name}`, body);
  await $`dprint fmt ${[...files.keys()].map((n) => `review_feedback_queue/${n}`)}`.cwd(REPO).quiet();
  console.log(`wrote ${items.length} items, INDEX.md, TRAILING_REVIEW.md and TRAILING_REVIEW_HISTORY.md`);
}

// ---------------------------------------------------------------------------------------------------------------------
// Command line
// ---------------------------------------------------------------------------------------------------------------------

if (import.meta.main) {
  const flags = parseArgs(Deno.args, {
    string: ["skill", "model", "effort", "max", "include", "exclude", "extra"],
    collect: ["include", "exclude"],
    unknown: (arg, key) => {
      if (key) throw new Error(`unknown option ${arg}`);
    },
  });
  const [command, dir, ...rest] = flags._.map(String);
  const need = (n: number, ok = true) => {
    if (!dir || rest.length < n || !ok) throw new Error("bad arguments; see the comment at the top of this script");
  };
  const run = resolve(dir ?? "");
  switch (command) {
    case "start": {
      const { skill, model, effort, max } = flags;
      need(0, Boolean(skill && model && effort));
      await start(
        run,
        { skill: skill!, model: model!, effort: effort!, ...(max ? { max } : {}) },
        flags.include,
        flags.exclude,
      );
      break;
    }
    case "groups":
      need(1);
      await groups(run, rest[0]);
      break;
    case "turn":
      need(2);
      await turn(run, rest[0], rest[1], flags.extra);
      break;
    case "status":
      need(0);
      await status(run, rest);
      break;
    case "record":
      need(1);
      await record(run, rest);
      break;
    case "dispose":
      need(1);
      await dispose(run, rest[0]);
      break;
    case "usage":
      need(0);
      await usage(run);
      break;
    case "publish":
      need(2);
      await publish(run, rest[0], rest[1]);
      break;
    default:
      throw new Error(`unknown command ${command}; see the comment at the top of this script`);
  }
}

// ---------------------------------------------------------------------------------------------------------------------
// Tests: the pure steps whose mistakes would be silent (lost scope, lost coverage, a mangled index or checkpoint)
// ---------------------------------------------------------------------------------------------------------------------

/** Spec files are targets even under directories whose other Markdown is not, and frozen specs are not targets. */
Deno.test("scope rules", () => {
  // deno-fmt-ignore
  const cases: [string, string][] = [
    ["crates/farhelm-helm/src/lib.rs", "in"], ["crates/gui/farhelm-gui/src/prompt/CONTRACT.md", "in"],
    ["CONTRACT/global.md", "in"], ["crates/SHARED/wire.md", "in"], ["website/CONTRACT.md", "in"],
    ["releasing/INTERNALS.md", "in"], ["releasing/mac-vm-test/run.py", "in"], ["scripts/spec-for", "in"],
    ["spec-lore/frozen/old.md", "out"], ["plans/queue/x.md", "out"], ["scripts/x/AGENTS.md", "out"],
    ["releasing/changelog.d/x.md", "out"], ["review_feedback_queue/INDEX.md", "out"], ["newdir/tool.rs", "unclassified"],
  ];
  for (const [path, want] of cases) assertEquals([path, classify(path)[0]], [path, want]);
  assertEquals(classify("newdir/tool.rs", ["newdir/"])[0], "in");
  assertEquals(classify("crates/x.rs", [], ["crates/x"])[0], "out");
});

/** Every in-scope change has exactly one owner, including when one commit is split between groups by path. */
Deno.test("assignment covers every change once", () => {
  const commits: Commit[] = [
    { commit: "a".repeat(40), subject: "feat: one (#1)", lines: 1, paths: ["x/a", "y/b"] },
    { commit: "b".repeat(40), subject: "fix: no pr", lines: 1, paths: ["x/c"] },
  ];
  const g = (name: string, ...changes: string[]): Group => ({ name, purpose: "", interfaces: "", changes });
  const ok = assign(commits, [g("p", "bbbbbbb", "1:x/"), g("q", "1:y/")]);
  assertEquals(ok.get("p")!.map((p) => p.paths), [["x/a"], ["x/c"]]);
  assertThrows(() => assign(commits, [g("p", "1:x/", "bbbbbbb")]), Error, "1 in-scope changes have no group");
  assertThrows(() => assign(commits, [g("p", "1", "bbbbbbb"), g("q", "1:y/")]), Error, "is in both");
  assertThrows(() => assign(commits, [g("p", "1", "2", "bbbbbbb")]), Error, "names 0");
});

/** New lines go to the end of their own bucket and nothing already there moves. */
Deno.test("index insertion", () => {
  const [a, b, c] = Object.values(HEADINGS);
  const index = `# T\n\n${a}\n\n- old1\n\n${b}\n\n- old2\n\n${c}\n\n- old3\n`;
  const item = (name: string, bucket: Item["bucket"]): Item => ({ name, bucket, index: "text" });
  assertEquals(
    addToIndex(index, [item("n1.md", "highest"), item("n3.md", "other")]),
    `# T\n\n${a}\n\n- old1\n\n- [\`n1.md\`](n1.md) — text\n\n${b}\n\n- old2\n\n${c}\n\n- old3\n\n- [\`n3.md\`](n3.md) — text\n`,
  );
  assertEquals(addToIndex(index, []), index);
  assertThrows(() => addToIndex(index.replace(b, "## Else"), []), Error, "exactly one heading");
});

/** The old record moves to the history once, and a checkpoint another run advanced is refused rather than overwritten. */
Deno.test("checkpoint advance", () => {
  const cp = "# C\n\nLast reviewed commit: `aaa`\n\ntext\n\n## Review through aaa\n\nold\n";
  const hist = "# H\n\nNOTE\n\n## Review through 999\n\nolder\n";
  assertEquals(advance(cp, hist, "aaa", "bbb", "## Review through bbb\n\nnew\n\n"), [
    "# C\n\nLast reviewed commit: `bbb`\n\ntext\n\n## Review through bbb\n\nnew\n",
    "# H\n\nNOTE\n\n## Review through aaa\n\nold\n\n## Review through 999\n\nolder\n",
  ]);
  assertThrows(() => advance(cp, hist, "ccc", "bbb", "## Review through bbb\n"), Error, "not this run's base");
});

/** A long reply is cut with a pointer to its file, and the latest event of a record wins with its own line number. */
Deno.test("compact views", () => {
  assertEquals(clip("a\nb\nc\n", 2, "f"), "a\nb\n[+1 lines: f]");
  assertEquals(clip("a\nb\n", 2, "f"), "a\nb");
  const e = (id: string, state: string): Event => ({
    kind: "finding",
    id,
    state,
    summary: "",
    location: "",
    detail: "",
  });
  const got = latest([e("f1", "open"), e("f2", "open"), e("f1", "withdrawn")]);
  assertEquals([got.get("f1")!.state, got.get("f1")!.line, got.get("f2")!.line], ["withdrawn", 3, 2]);
});
