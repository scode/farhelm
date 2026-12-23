#!/usr/bin/env -S deno run -A
/**
 * Runs the product council's members, checks decision records, and lists the decision log.
 *
 *     scripts/product-council.ts round <run-dir> [--commit <rev>]
 *     scripts/product-council.ts draft <run-dir> <question>[,<question>...] <short-name>
 *     scripts/product-council.ts check
 *     scripts/product-council.ts list [--all]
 *
 * `product-council/.agents/convening.md` is the procedure. The script never settles an outcome: it compares option
 * letters so the chair can see where questions stand, and the chair reads what the members meant. It exists because the
 * council depends on properties an improvised launch would get wrong without anyone noticing: the first answers are
 * independent, a later round reaches the same three sessions, members don't learn which model wrote what, and a
 * missing or replaced model stops everything.
 *
 * `<run-dir>` is in the chair's own scratch space and is the only state. `brief.md` and `debate-<n>.md` come from the
 * chair. `round-<n>-<seat>.md` is a usable answer; its presence is what marks a seat as done, so rerunning after a
 * failure asks only the seats that have not answered. There is no time limit here. The chair watches the run.
 */

import { parseArgs } from "jsr:@std/cli@1.0.32/parse-args";
import { assertEquals } from "jsr:@std/assert@1.0.19";
import { dirname, fromFileUrl, resolve } from "jsr:@std/path@1.1.6";

const REPO = dirname(dirname(fromFileUrl(import.meta.url)));
const COUNCIL = `${REPO}/product-council`;
/** One independent round plus at most two debates (`product-council/.agents/convening.md`, "Running the rounds"). */
const MAX_ROUNDS = 3;

type Seat = { seat: string; harness: "claude" | "codex" | "agy"; model: string; effort: string };
/**
 * One member's answer to one question. `text` is the whole section, heading included. `avoidable` is set only for an
 * avoidable limit that matters: one the member called `small` stays in the text and does not hold up a decision.
 */
type Answer = { text: string; option: string; confident: boolean; avoidable: boolean };
type Answers = Map<string, Answer>;

const read = (path: string) => Deno.readTextFile(path);
const exists = (path: string) => Deno.stat(path).then(() => true, () => false);

// ---------------------------------------------------------------------------------------------------------------------
// Questions and answers
// ---------------------------------------------------------------------------------------------------------------------

/** The question ids a brief or debate file opens sections for. */
const questionIds = (text: string) => [...text.matchAll(/^## (Q\d+)\b/gm)].map((m) => m[1]);

/**
 * Splits a member's reply into answers, or throws saying what is missing.
 *
 * Strict on purpose: a reply that skips a question or its verdict is a member that did not answer, and the council must
 * stop on that instead of counting two votes as three.
 */
function parseAnswers(reply: string, expected: string[], debating: boolean): Answers {
  const answers: Answers = new Map();
  // The filter drops any preamble. There may be none, so the first piece can't be dropped by position.
  for (const section of reply.split(/^(?=## Q\d+\b)/m).filter((s) => /^## Q\d/.test(s))) {
    const id = section.match(/^## (Q\d+)/)![1];
    if (answers.has(id)) throw new Error(`${id} is answered twice`);
    const parts = ["As the user", "Decision", "Why", "What the user would still run into", "Doubts"];
    for (const part of [...parts, ...(debating ? ["What changed"] : [])]) {
      if (!new RegExp(`^### ${part}\\s*$`, "m").test(section)) throw new Error(`${id} has no "${part}" section`);
    }
    const option = section.match(/^\**Option:\**\s*(other|[A-Z])\b/mi)?.[1];
    const confidence = section.match(/^\**Confidence:\**\s*(confident|unsure)\b/mi)?.[1];
    const limits = section.match(/^\**Limits:\**\s*(none|necessary|small|avoidable)\b/mi)?.[1];
    if (!option || !confidence || !limits) throw new Error(`${id} has no readable Option, Confidence and Limits lines`);
    answers.set(id, {
      text: section.trim(),
      option: option.length === 1 ? option.toUpperCase() : "other",
      confident: confidence.toLowerCase() === "confident",
      avoidable: limits.toLowerCase() === "avoidable",
    });
  }
  const got = [...answers.keys()].sort().join(" "), want = [...expected].sort().join(" ");
  if (got !== want) throw new Error(`answered [${got}], expected [${want}]`);
  return answers;
}

/**
 * Where a question stands, going by the verdict lines alone. `other` never counts as agreement: it can mean anything.
 * One member seeing an avoidable limit that matters is enough to say so, because the usual failure is that everybody accepts it.
 */
function standing(answers: Answer[]): string {
  const counts = new Map<string, number>();
  for (const { option } of answers) if (option !== "other") counts.set(option, (counts.get(option) ?? 0) + 1);
  const top = Math.max(0, ...counts.values());
  if (top === answers.length) {
    const doubts = [
      ...(answers.every((a) => a.confident) ? [] : ["not all sure"]),
      ...(answers.some((a) => a.avoidable) ? ["with an avoidable limit"] : []),
    ];
    return `agreed, ${doubts.join(", ") || "all confident"}`;
  }
  const others = answers.some((a) => a.option === "other") ? " (compare the `other` answers yourself)" : "";
  return (top > 1 ? "majority" : "no majority") + others;
}

/** What a debating member receives: the chair's note, then each other member's latest answers to the open questions. */
function debatePrompt(note: string, seat: string, latest: Map<string, Answers>): string {
  const others = [...latest].filter(([s]) => s !== seat).map(([s, answers]) =>
    `# Member ${s}'s latest answers\n\n${questionIds(note).map((q) => answers.get(q)!.text).join("\n\n")}`
  );
  return [
    `This is a debate round. You are member ${seat}. Answer only the questions the chair lists below, in the same form ` +
    `as before plus the "What changed" section, as your instructions under "Debating" say.`,
    `# From the chair\n\n${note.trim()}`,
    ...others,
  ].join("\n\n");
}

// ---------------------------------------------------------------------------------------------------------------------
// Running the members
// ---------------------------------------------------------------------------------------------------------------------

/** Every child runs under this, so a killed script doesn't leave paid model runs behind. */
const abort = new AbortController();

async function run(cmd: string, args: string[], cwd: string, env: Record<string, string> = {}) {
  const out = await new Deno.Command(cmd, {
    args,
    cwd,
    env,
    stdin: "null",
    stdout: "piped",
    stderr: "piped",
    signal: abort.signal,
  }).output();
  const text = (bytes: Uint8Array) => new TextDecoder().decode(bytes);
  return { code: out.code, stdout: text(out.stdout), stderr: text(out.stderr) };
}

async function git(cwd: string, ...args: string[]): Promise<string> {
  const { code, stdout, stderr } = await run("git", args, cwd);
  if (code !== 0) throw new Error(`git ${args[0]} failed: ${stderr.trim()}`);
  return stdout.trim();
}

const jsonLines = (text: string) => text.split("\n").filter((l) => l.startsWith("{")).map((l) => JSON.parse(l));

/**
 * Asks one member and returns its reply and session id, resuming `session` when given.
 *
 * The flags follow the `scode-harness-shellout` skill's harness files. Each branch checks that the reply came from the
 * session it meant to reach, because `agy` answers an unknown session id by quietly starting a new conversation, and a
 * member that has forgotten its own first answer is not debating. Raw output is kept in the run directory.
 */
async function ask(seat: Seat, prompt: string, tree: string, base: string, session?: string) {
  const { model, effort } = seat;
  let args: string[], env = {};
  const lastMessage = `${base}.last`;
  if (seat.harness === "claude") {
    env = { CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS: "0" };
    const which = session ? ["--resume", session] : ["--session-id", crypto.randomUUID()];
    args = ["-p", "--model", model, "--effort", effort, ...which, "--dangerously-skip-permissions"];
    args.push("--output-format", "json", prompt);
  } else if (seat.harness === "codex") {
    args = ["-c", `model_reasoning_effort=${effort}`, "exec", "--yolo", "-m", model, "--json", "-C", tree];
    args.push(...(session ? ["resume", session] : []), "-o", lastMessage, prompt);
  } else {
    args = ["--model", model, "--effort", effort, "--dangerously-skip-permissions", "--output-format", "stream-json"];
    args.push(...(session ? ["--conversation", session] : []), `-p=${prompt}`);
  }
  const { code, stdout, stderr } = await run(seat.harness, args, tree, env);
  await Deno.writeTextFile(`${base}.log`, `exit ${code}\n--- stdout\n${stdout}\n--- stderr\n${stderr}`);
  if (code !== 0) throw new Error(`exit ${code}`);

  let reply: string | undefined, id: string | undefined;
  if (seat.harness === "claude") {
    const result = JSON.parse(stdout);
    if (result.is_error) throw new Error("the run reported an error");
    // Claude Code can fall back to another model. A different model's answer is not this seat's answer.
    const used = Object.keys(result.modelUsage ?? {});
    if (!used.some((m) => m.startsWith(model))) throw new Error(`answered by ${used.join(", ") || "an unknown model"}`);
    [reply, id] = [result.result, result.session_id];
  } else if (seat.harness === "codex") {
    id = jsonLines(stdout).find((e) => e.type === "thread.started")?.thread_id;
    reply = await read(lastMessage);
  } else {
    const result = jsonLines(stdout).findLast((e) => e.event === "result")?.result;
    if (result?.status !== "SUCCESS") throw new Error(`status ${result?.status ?? "missing"}`);
    [reply, id] = [result.response, result.conversation_id];
  }
  if (!id || (session && id !== session)) throw new Error(`expected session ${session ?? "id"}, got ${id ?? "none"}`);
  return { reply: reply ?? "", id };
}

/**
 * Makes the members' private copy of the repository.
 *
 * They run without permission prompts, so they must not share the chair's checkout. The log in the copy holds only
 * decisions the maintainer has reviewed: a council that could read its own unreviewed decisions would cite itself until
 * a guess became policy. It comes from the chair's checkout, since the commit under discussion may be older.
 */
async function makeTree(tree: string, commit: string) {
  await git(REPO, "clone", "--quiet", "--shared", "--no-checkout", REPO, tree);
  await git(tree, "checkout", "--quiet", "--detach", commit);
  // Other branches can hold unreviewed records too, so only the commit under discussion and its history stay.
  await git(tree, "remote", "remove", "origin");
  const branches = await git(tree, "for-each-ref", "--format=%(refname:short)", "refs/heads");
  if (branches) await git(tree, "branch", "--quiet", "-D", ...branches.split("\n"));
  const log = `${tree}/product-council/decisions`;
  await Deno.remove(log, { recursive: true }).catch((e) => {
    if (!(e instanceof Deno.errors.NotFound)) throw e;
  });
  await Deno.mkdir(log, { recursive: true });
  for (const { name, text } of await records()) {
    if (reviewState(text) !== "not reviewed") await Deno.writeTextFile(`${log}/${name}`, text);
  }
}

/** The copy's commit and changed files. A difference after a round means a member wrote to it. */
const fingerprint = async (tree: string) =>
  `${await git(tree, "rev-parse", "HEAD")}\n${await git(tree, "status", "--porcelain", "--untracked-files=all")}`;

async function round(dir: string, rev?: string) {
  const seats: Seat[] = JSON.parse(await read(`${COUNCIL}/seats.json`));
  const brief = await read(`${dir}/brief.md`);
  const tree = `${dir}/tree`;
  if (questionIds(brief).length === 0) throw new Error("brief.md has no `## Q1: ...` sections");

  // The copy is moved into place only when complete, so an interrupted setup is never mistaken for a finished one.
  if (!(await exists(tree))) {
    if (!rev) throw new Error("the first round needs --commit <rev>");
    const commit = await git(REPO, "rev-parse", "--verify", `${rev}^{commit}`);
    const partial = await Deno.makeTempDir({ dir, prefix: "tree-" });
    await makeTree(partial, commit);
    await Deno.writeTextFile(`${dir}/fingerprint`, await fingerprint(partial));
    await Deno.rename(partial, tree);
  } else if (rev && await git(REPO, "rev-parse", `${rev}^{commit}`) !== await git(tree, "rev-parse", "HEAD")) {
    throw new Error("this run already reads another commit; start a new run directory");
  }

  // Replay the finished rounds to find the current one and everybody's latest answers.
  const latest = new Map<string, Answers>(seats.map((s) => [s.seat, new Map()]));
  let n = 1, open = questionIds(brief), note = "";
  for (;; n++) {
    if (n > MAX_ROUNDS) throw new Error(`all ${MAX_ROUNDS} rounds are done; settle the outcome from the final answers`);
    if (n > 1) {
      const path = `${dir}/debate-${n}.md`;
      if (!(await exists(path))) throw new Error(`round ${n - 1} is done; write debate-${n}.md to start round ${n}`);
      note = await read(path);
      open = questionIds(note);
      const unknown = open.filter((q) => !questionIds(brief).includes(q));
      if (open.length === 0 || unknown.length) {
        throw new Error(`debate-${n}.md must list questions as \`## Q1\` sections`);
      }
    }
    const files = seats.map((s) => `${dir}/round-${n}-${s.seat}.md`);
    if (!(await Promise.all(files.map(exists))).every(Boolean)) break;
    for (const [i, s] of seats.entries()) {
      for (const [q, a] of parseAnswers(await read(files[i]), open, n > 1)) latest.get(s.seat)!.set(q, a);
    }
  }

  const rules = `${await read(`${COUNCIL}/.agents/member.md`)}\n\n${await read(`${COUNCIL}/PRINCIPLES.md`)}`;
  const failures: string[] = [];
  const answered = await Promise.all(seats.map(async (s) => {
    const base = `${dir}/round-${n}-${s.seat}`;
    if (await exists(`${base}.md`)) return parseAnswers(await read(`${base}.md`), open, n > 1);
    try {
      const prompt = n === 1
        ? `You are member ${s.seat}.\n\n${rules}\n\n# The questions\n\n${brief}`
        : debatePrompt(note, s.seat, latest);
      const session = n === 1 ? undefined : (await read(`${dir}/session-${s.seat}`)).trim();
      const { reply, id } = await ask(s, prompt, tree, base, session);
      await Deno.writeTextFile(`${base}.reply`, reply);
      const answers = parseAnswers(reply, open, n > 1);
      await Deno.writeTextFile(`${dir}/session-${s.seat}`, id);
      await Deno.writeTextFile(`${base}.md`, reply);
      return answers;
    } catch (e) {
      failures.push(`member ${s.seat} (${s.model}, ${s.harness}): ${(e as Error).message}; see ${base}.log`);
    }
  }));
  if (await fingerprint(tree) !== await read(`${dir}/fingerprint`)) {
    failures.push(`a member changed the repository copy in ${tree}; it can no longer be trusted, so start a new run`);
  }
  if (failures.length) {
    console.error(`THE COUNCIL STOPS: round ${n} is incomplete. Do not go on without every member.`);
    for (const f of failures) console.error(`- ${f}`);
    Deno.exit(1);
  }

  console.log(`round ${n} done at ${await git(tree, "rev-parse", "HEAD")}; answers: ${dir}/round-${n}-<seat>.md`);
  for (const q of open) {
    const votes = answered.map((a) => a!.get(q)!);
    const shown = votes.map((v, i) => `${seats[i].seat}=${v.option}${v.confident ? "" : "?"}${v.avoidable ? "!" : ""}`)
      .join(" ");
    console.log(`${q}: ${shown}  ${standing(votes)}`);
  }
}

// ---------------------------------------------------------------------------------------------------------------------
// The decision log
// ---------------------------------------------------------------------------------------------------------------------

/** Every decision record, oldest first, since names start with the date. */
async function records(): Promise<{ name: string; text: string }[]> {
  const names: string[] = [];
  for await (const e of Deno.readDir(`${COUNCIL}/decisions`)) if (/^\d{4}-.*\.md$/.test(e.name)) names.push(e.name);
  return Promise.all(names.sort().map(async (name) => ({ name, text: await read(`${COUNCIL}/decisions/${name}`) })));
}

const field = (text: string, name: string) => text.match(new RegExp(`^- ${name}: (.+)$`, "m"))?.[1].trim();
const reviewState = (text: string) => field(text, "Maintainer review")?.match(/^(not reviewed|\w+)/)?.[1];

/** The parts that must make sense to someone who has never seen the code. */
const PLAIN = ["The question", "As the user", "Decision"];
const SECTIONS = [...PLAIN, "Why", "Where the members differed", "Members' answers"];

/** A member's answer as a record holds it: word for word, without its question heading, two heading levels down. */
const quoted = (answer: Answer) => answer.text.replace(/^## .*\n+/, "").replaceAll(/^### /gm, "#### ");

/**
 * Starts a record with everything that is copied rather than written: the header and the members' exact answers.
 *
 * The chair writes the rest. Its sections are left empty, which `check` refuses, so an unfinished record can't land.
 *
 * Several questions share a record when they are judged as one, such as everything left over from one landed plan.
 * Their answers are grouped by question, so a reader can compare the members on each.
 */
async function draft(dir: string, questions: string[], short: string) {
  const seats: Seat[] = JSON.parse(await read(`${COUNCIL}/seats.json`));
  const answers: string[] = [];
  for (const [question, { seat }] of questions.flatMap((q) => seats.map((s) => [q, s] as const))) {
    const label = questions.length > 1 ? `${question}: ${seat}` : seat;
    const given: Answer[] = [];
    for (let n = 1; n <= MAX_ROUNDS && await exists(`${dir}/round-${n}-${seat}.md`); n++) {
      const asked = questionIds(await read(n === 1 ? `${dir}/brief.md` : `${dir}/debate-${n}.md`));
      const answer = parseAnswers(await read(`${dir}/round-${n}-${seat}.md`), asked, n > 1).get(question);
      if (answer) given.push(answer);
    }
    if (given.length === 0) throw new Error(`member ${seat} has no answer to ${question}`);
    answers.push(`### ${label}, first answer\n\n${quoted(given[0])}`);
    if (given.length > 1) answers.push(`### ${label}, final answer\n\n${quoted(given.at(-1)!)}`);
  }
  const now = new Date();
  const today = [now.getFullYear(), now.getMonth() + 1, now.getDate()].map((n) => String(n).padStart(2, "0")).join("-");
  const path = `${COUNCIL}/decisions/${today}-${short}.md`;
  const members = seats.map((s) => `${s.seat} ${s.model} ${s.effort}`).join("; ");
  const text = [
    `# `,
    `- Outcome:\n- Reserved:\n- Asked by:\n- Commit: ${await git(`${dir}/tree`, "rev-parse", "HEAD")}\n` +
    `- Members: ${members}\n- Maintainer review: not reviewed`,
    ...SECTIONS.map((s) => `## ${s}`),
    ...answers,
  ].join("\n\n");
  await Deno.writeTextFile(path, `${text}\n`, { createNew: true });
  console.log(path);
}

/**
 * What is wrong with a record. The jargon patterns catch only what is certain to be internal (rule IDs, source paths,
 * code symbols). Passing them does not make text readable; that is what the cold reader is for.
 */
function problems(name: string, text: string): string[] {
  const found: string[] = [];
  if (!/^\d{4}-\d{2}-\d{2}-[a-z0-9-]+\.md$/.test(name)) found.push("name is not <YYYY-MM-DD>-<short-name>.md");
  const allowed: [string, RegExp][] = [
    ["Outcome", /^(confident|tentative|deadlocked)$/],
    ["Reserved", /^(no|yes, .+)$/],
    ["Asked by", /./],
    ["Commit", /^[0-9a-f]{7,40}$/],
    ["Members", /./],
    ["Maintainer review", /^(not reviewed|(agree|disagree|partly|decided)\b.*\d{4}-\d{2}-\d{2}.*)$/],
  ];
  for (const [key, ok] of allowed) if (!ok.test(field(text, key) ?? "")) found.push(`bad or missing "${key}" line`);

  const sections = new Map(
    text.split(/^## /m).slice(1).map((s): [string, string] => {
      const end = s.indexOf("\n");
      return end < 0 ? [s.trim(), ""] : [s.slice(0, end).trim(), s.slice(end).trim()];
    }),
  );
  const reviewed = reviewState(text) !== "not reviewed";
  for (const s of [...SECTIONS, ...(reviewed ? ["Maintainer review"] : [])]) {
    if (!sections.get(s)) found.push(`"${s}" is missing or empty`);
  }
  const jargon: [string, RegExp][] = [
    ["a rule ID", /\bR-[A-Z0-9]{5}\b/],
    ["a source file", /\b[\w/-]+\.(rs|ts|py|js|toml|sql)\b/],
    ["a code symbol", /\w::\w|\b[a-z]+_[a-z_]+\b|\b\w+\(\)/],
  ];
  const title = text.match(/^# (.+)$/m)?.[1] ?? "";
  if (!title) found.push("no title");
  for (const [where, body] of [["the title", title], ...PLAIN.map((s) => [`"${s}"`, sections.get(s) ?? ""])]) {
    for (const [what, pattern] of jargon) {
      const hit = body.match(pattern)?.[0];
      if (hit) found.push(`${where} names ${what} (${hit}); say it in product terms`);
    }
  }
  return found;
}

async function check() {
  const all = await records();
  const bad = all.flatMap(({ name, text }) => problems(name, text).map((p) => `${name}: ${p}`));
  bad.forEach((b) => console.error(b));
  console.log(`product-council check: ${all.length} records, ${bad.length} problems`);
  if (bad.length) Deno.exit(1);
}

/** Prints the log for a spot check. Confident decisions are sampled at random so that shared mistakes can surface. */
async function list(everything: boolean) {
  const show = (r: { name: string; text: string }) =>
    console.log(
      `${r.name}  ${field(r.text, "Outcome")}, ${field(r.text, "Maintainer review")}: ${
        r.text.match(/^# (.+)$/m)?.[1]
      }`,
    );
  const all = await records();
  if (everything) return all.forEach(show);
  const waiting = all.filter((r) => reviewState(r.text) === "not reviewed");
  const confident = waiting.filter((r) => field(r.text, "Outcome") === "confident");
  const sample = confident.map((r) => ({ r, key: Math.random() })).sort((a, b) => a.key - b.key).slice(0, 5);
  waiting.filter((r) => !confident.includes(r)).forEach(show);
  sample.forEach(({ r }) => show(r));
  console.log(
    `${waiting.length} not reviewed, ${confident.length} of them confident (${sample.length} picked at random)`,
  );
}

if (import.meta.main) {
  for (const sig of ["SIGINT", "SIGTERM"] as const) {
    Deno.addSignalListener(sig, () => {
      abort.abort();
      Deno.exit(130);
    });
  }
  const args = parseArgs(Deno.args, { string: ["commit"], boolean: ["all"] });
  const [command, dir] = args._.map(String);
  if (command === "round" && dir) await round(resolve(dir), args.commit);
  else if (command === "draft" && args._.length === 4) {
    await draft(resolve(dir), String(args._[2]).split(","), String(args._[3]));
  }
  else if (command === "check") await check();
  else if (command === "list") await list(args.all);
  else {
    console.error(
      "usage: product-council.ts round <run-dir> [--commit <rev>] | draft <run-dir> <question>[,<question>...] <short-name> | check | list [--all]",
    );
    Deno.exit(2);
  }
}

// ---------------------------------------------------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------------------------------------------------

const reply = (q: string, option: string, confidence: string, extra = "") =>
  `## ${q}\n\n### As the user\n\nu${q}\n\n### Decision\n\nd\n\n### Why\n\nw\n\n` +
  `### What the user would still run into\n\nNone\n\n### Doubts\n\nNone\n${extra}\n` +
  `Option: ${option}\nConfidence: ${confidence}\nLimits: none\n`;

const failure = (f: () => unknown): string => {
  try {
    f();
  } catch (e) {
    return (e as Error).message;
  }
  return "";
};

/** A partial reply must stop the council, never pass as a vote; the bold form is a harmless habit some models have. */
Deno.test("an answer counts only when every question has all its parts", () => {
  const both = parseAnswers(
    `${reply("Q1", "a", "confident")}\n${reply("Q2", "**other**", "unsure")}`
      .replace("Option: **other**", "**Option:** other"),
    ["Q1", "Q2"],
    false,
  );
  assertEquals([...both].map(([q, a]) => [q, a.option, a.confident]), [["Q1", "A", true], ["Q2", "other", false]]);
  const one = reply("Q1", "A", "confident");
  assertEquals(failure(() => parseAnswers(one, ["Q1", "Q2"], false)), "answered [Q1], expected [Q1 Q2]");
  const limited = (l: string) => parseAnswers(one.replace("Limits: none", `Limits: ${l}`), ["Q1"], false).get("Q1")!;
  assertEquals(["necessary", "small", "avoidable"].map((l) => limited(l).avoidable), [false, false, true]);
  assertEquals(failure(() => parseAnswers(one, ["Q1"], true)), 'Q1 has no "What changed" section');
  assertEquals(
    failure(() => parseAnswers(one.replace("confident", "fairly"), ["Q1"], false)).includes("readable"),
    true,
  );
});

/** `other` can hide disagreement and an avoidable limit can hide in agreement, so neither may read as consensus. */
Deno.test("standing compares letters and never treats `other` as agreement", () => {
  const votes = (...v: [string, boolean][]) =>
    standing(v.map(([option, confident]) => ({ text: "", option, confident, avoidable: false })));
  assertEquals(votes(["A", true], ["A", true], ["A", true]), "agreed, all confident");
  const one = (avoidable: boolean) => ({ text: "", option: "A", confident: true, avoidable });
  assertEquals(standing([one(false), one(true), one(false)]), "agreed, with an avoidable limit");
  assertEquals(votes(["A", true], ["A", false], ["A", true]), "agreed, not all sure");
  assertEquals(votes(["A", true], ["B", true], ["A", true]), "majority");
  assertEquals(votes(["A", true], ["B", true], ["C", true]), "no majority");
  assertEquals(votes(["other", true], ["other", true], ["other", true]).startsWith("no majority"), true);
});

/** Members debate arguments, so a prompt carries the others' answers to open questions only and no model names. */
Deno.test("a debate prompt shows the other members' open answers", () => {
  const given = (tag: string) =>
    parseAnswers(
      `${reply("Q1", "A", "confident")}${reply("Q2", "B", "confident")}`.replaceAll("\nd\n", `\n${tag}\n`),
      ["Q1", "Q2"],
      false,
    );
  const prompt = debatePrompt("## Q2\n\nfact", "B", new Map([["A", given("fromA")], ["B", given("fromB")]]));
  assertEquals(["fromA", "fact", "uQ2"].every((s) => prompt.includes(s)), true);
  assertEquals(["fromB", "uQ1"].some((s) => prompt.includes(s)), false);
});

/** Audits rely on the log holding what members really said, so quoting may change only heading depth. */
Deno.test("quoting an answer keeps its words", () => {
  const answer = parseAnswers(reply("Q1", "A", "confident"), ["Q1"], false).get("Q1")!;
  assertEquals(
    quoted(answer),
    "#### As the user\n\nuQ1\n\n#### Decision\n\nd\n\n#### Why\n\nw\n\n" +
      "#### What the user would still run into\n\nNone\n\n#### Doubts\n\nNone\n\n" +
      "Option: A\nConfidence: confident\nLimits: none",
  );
});

/** The maintainer judges records without the code, so internals in the opening sections are refused, not just advised. */
Deno.test("a record needs every part, and its opening sections stay free of internals", () => {
  const record = (question: string, review = "not reviewed") =>
    `# Should closing ask first?\n\n- Outcome: confident\n- Reserved: no\n- Asked by: a request\n- Commit: abcdef1\n` +
    `- Members: A x high\n- Maintainer review: ${review}\n\n` +
    SECTIONS.map((s) => `## ${s}\n\n${s === "The question" ? question : "See `close_tab` in tabs.rs."}\n`)
      .join("\n").replaceAll(/(## (?:As the user|Decision)\n\n).*/g, "$1Run `farhelm agent notify`.");
  assertEquals(problems("2026-12-23-close.md", record("Closing a tab ends its work.")), []);
  assertEquals(problems("2026-12-23-close.md", record(`Per ${"R-" + "ABC12"}, \`close_tab\` does.`)).length, 2);
  assertEquals(problems("2026-12-23-close.md", record("Fine.", "agree (2026-12-24)")), [
    '"Maintainer review" is missing or empty',
  ]);
});
