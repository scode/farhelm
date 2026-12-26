#!/usr/bin/env -S deno run -A
/**
 * Measure a completed native reviewer, including its tool turns. The caller supplies the assignment and disposition,
 * the harness supplies the counters. Only the small accounting record travels with a plan or round. In particular
 * parsing a broken transcript must never print a piece of the offending line.
 *
 * scripts/spec-review-cost.ts record DIR STAGE SUBJECT PASS SCOPE ID=RESULT ...
 * scripts/spec-review-cost.ts summary DIR_OR_FILE ...
 * See .agents/spec-review-measurement.md for the recording protocol and the limits of the totals.
 */
type Usage = { input: number; cached: number; written: number | null; output: number };
// Old v1 rows have no trace. Keep them in token totals without treating them as uncompacted reviews.
type Trace = { compactions: number; afterChars: number; repeatedChars: number; peakInput: number | null };
type Sample = { model: string; start: number; end: number; usage: Usage; trace?: Trace };
const stages = ["planning", "execution", "landing", "cross"];
const scopes = ["full", "delta", "packed", "single", "targeted", "audit", "retry", "skip"];
const results = ["clean", "fix", "decision", "incomplete", "failed", "skipped"];
const uuid = /^[\da-f]{8}-(?:[\da-f]{4}-){3}[\da-f]{12}$/i;
const claudeId = /^a[\da-f]{6,40}$/i;
const label = /^[a-z0-9][a-z0-9._-]{0,119}$/;

/** Cached reads and writes are subsets of input. Some Codex versions don't expose cache writes. */
function checked(u: Usage): Usage {
  if (
    ![u.input, u.cached, u.written ?? 0, u.output].every((n) => Number.isSafeInteger(n) && n >= 0) ||
    u.cached + (u.written ?? 0) > u.input || !u.input
  ) throw Error("invalid counters");
  return u;
}

/** Leave cache writes unknown for mixed cohorts if even one harness didn't expose the counter. */
function total(rows: Usage[]): Usage {
  const sum: Usage = { input: 0, cached: 0, written: 0, output: 0 };
  for (const u of rows) {
    sum.input += u.input;
    sum.cached += u.cached;
    sum.output += u.output;
    sum.written = sum.written === null || u.written === null ? null : sum.written + u.written;
  }
  return sum;
}

/**
 * Estimate rereading across context resets. Match long lines exactly, counting each later occurrence. A line first
 * seen twice in the same context doesn't count until it crosses a boundary. This measures repeated tool text, not
 * token charges or whether reading the line again was necessary. Only the counters leave this function's caller.
 */
function observer() {
  const trace: Trace = { compactions: 0, afterChars: 0, repeatedChars: 0, peakInput: null };
  const first = new Map<string, number>();
  function read(value: unknown) {
    if (Array.isArray(value)) {
      for (const block of value) read(block?.text);
    } else if (typeof value === "string") {
      for (const line of value.split("\n")) {
        if (line.length < 40) continue;
        if (!first.has(line)) first.set(line, trace.compactions);
        if (trace.compactions) trace.afterChars += line.length;
        if (first.get(line)! < trace.compactions) trace.repeatedChars += line.length;
      }
    }
  }
  return { trace, read };
}

/** Only a completed child is a measurement. A cancelled child still counts as an assignment in the denominator. */
function measure(id: string, lines: Iterable<string>): Sample {
  const codex = uuid.test(id);
  const { trace, read } = observer();
  let start = Infinity, end = -Infinity, model = "", complete = false, matched = false;
  let latest: Usage | undefined;
  const messages = new Map<string, Usage>();
  for (const line of lines) {
    if (!line.trim()) continue;
    const e = JSON.parse(line), p = e.payload;
    const t = Date.parse(e.timestamp);
    if (Number.isFinite(t)) {
      start = Math.min(start, t);
      end = Math.max(end, t);
    }
    if (codex) {
      if (e.type === "compacted") trace.compactions++;
      if (e.type === "response_item" && ["custom_tool_call_output", "function_call_output"].includes(p.type)) {
        read(p.output);
      }
      if (e.type === "session_meta") {
        if (p.id !== id || !p.parent_thread_id) throw Error("wrong thread");
        matched = true;
      }
      if (e.type === "turn_context") model = p.model;
      if (e.type === "event_msg" && p.type === "task_started") complete = false;
      if (e.type === "event_msg" && p.type === "task_complete") complete = true;
      // The per-turn events also carry cumulative counts. The last thread total includes every earlier request.
      if (e.type === "token_usage_record" && p.thread_id === id) {
        const input = p.usage?.input_tokens;
        if (Number.isSafeInteger(input) && input > 0) trace.peakInput = Math.max(trace.peakInput ?? 0, input);
        const u = p.thread_token_usage;
        model = p.model;
        latest = checked({
          input: u.input_tokens,
          cached: u.cached_input_tokens,
          written: u.cache_write_input_tokens ?? null,
          output: u.output_tokens,
        });
      }
    } else if (e.type === "system" && e.subtype === "compact_boundary") {
      trace.compactions++;
    } else if (e.type === "user" && Array.isArray(e.message?.content)) {
      // API request snapshots can contain the entire history again. Count only actual tool replies.
      for (const block of e.message.content) if (block?.type === "tool_result") read(block.content);
    } else if (e.type === "assistant") {
      const m = e.message, u = m.usage;
      if (e.agentId !== id || !m.id || !m.model || m.model === "<synthetic>") throw Error("unknown message");
      matched = true;
      model = m.model;
      // Each content block can repeat the entire message's usage. Count the final copy once.
      messages.set(
        m.id,
        checked({
          input: u.input_tokens + u.cache_creation_input_tokens + u.cache_read_input_tokens,
          cached: u.cache_read_input_tokens,
          written: u.cache_creation_input_tokens,
          output: u.output_tokens,
        }),
      );
      complete = m.stop_reason === "end_turn";
    }
  }
  if (!matched || !complete || !model || !(start <= end) || (codex && !latest)) throw Error("missing terminal usage");
  if (!codex) { for (const u of messages.values()) trace.peakInput = Math.max(trace.peakInput ?? 0, u.input); }
  return { model, start, end, usage: latest ?? total([...messages.values()]), trace };
}

/** Restrict reads to exact child IDs. Never guess from which session is newest on a shared host. */
async function lookup(id: string): Promise<Sample | null> {
  const home = Deno.env.get("HOME");
  const paths: string[] = [];
  try {
    if (uuid.test(id)) {
      const root = (Deno.env.get("CODEX_HOME") || home + "/.codex") + "/sessions";
      const dates = new Set<string>();
      for (let h = -72; h <= 24; h += 12) {
        dates.add(new Date(Date.now() + h * 3600000).toISOString().slice(0, 10).replaceAll("-", "/"));
      }
      for (const day of dates) {
        try {
          for await (const f of Deno.readDir(root + "/" + day)) {
            if (f.isFile && f.name.endsWith("-" + id + ".jsonl")) paths.push(root + "/" + day + "/" + f.name);
          }
        } catch (e) {
          if (!(e instanceof Deno.errors.NotFound)) throw e;
        }
      }
    } else if (claudeId.test(id)) {
      const root = home + "/.claude/projects/" + Deno.cwd().replace(/[^a-zA-Z0-9]/g, "-");
      for await (const dir of Deno.readDir(root)) {
        if (!dir.isDirectory || !uuid.test(dir.name)) continue;
        const file = root + "/" + dir.name + "/subagents/agent-" + id + ".jsonl";
        try {
          if ((await Deno.lstat(file)).isFile) paths.push(file);
        } catch (e) {
          if (!(e instanceof Deno.errors.NotFound)) throw e;
        }
      }
    }
    if (paths.length === 1) return measure(id, (await Deno.readTextFile(paths[0])).split("\n"));
  } catch {
    // The caller can record an unavailable sample even when a transcript is partial, inaccessible or malformed.
  }
  return null;
}

type Row = {
  stage: string;
  subject: string;
  pass: string;
  scope: string;
  shard: number;
  result: string;
  id: string;
  sample: Sample | null;
};

/** The same command after a resume must not bill the same assignment twice. Retries get a new pass name. */
async function record([dir, stage, subject, pass, scope, ...agents]: string[]) {
  if (
    !dir || !stages.includes(stage) || !subject || !label.test(subject) || !pass || !label.test(pass) ||
    !scopes.includes(scope) ||
    !agents.length || agents.some((a) =>
      !/^([a-f0-9-]+|unknown|none)=[a-z]+$/.test(a) ||
      !results.includes(a.split("=")[1]) || ((scope === "skip") !== (a === "none=skipped")) ||
      (scope !== "skip" && (a.startsWith("none=") || a.endsWith("=skipped")))
    )
  ) throw Error("Expected DIR STAGE SUBJECT PASS SCOPE ID=RESULT ...");
  if (scope === "skip" && agents.length !== 1) throw Error("A skipped pass has exactly one marker");
  const rows: Row[] = [];
  for (const a of agents) {
    const [id, result] = a.split("=");
    if (!uuid.test(id) && !claudeId.test(id) && !["unknown", "none"].includes(id)) {
      throw Error("Expected a native reviewer ID or unknown");
    }
    if (id !== "unknown" && rows.some((r) => r.id === id)) throw Error("Duplicate reviewer");
    const sample = await lookup(id);
    rows.push({ stage, subject, pass, scope, shard: rows.length + 1, result, id, sample });
  }
  const file = dir + "/spec-cost-v1." + stage + "." + subject + "." + pass + ".json";
  await Deno.mkdir(dir, { recursive: true, mode: 0o700 });
  const data = JSON.stringify(rows) + "\n";
  try {
    await Deno.writeTextFile(file, data, { createNew: true, mode: 0o600 });
  } catch (e) {
    if (!(e instanceof Deno.errors.AlreadyExists)) throw Error("Cannot save pass");
    // A resumed round may have recorded this exact pass before trace counters shipped. Preserve that original
    // evidence. Only accept an exact match or the same rows with the optional diagnostics entirely absent.
    const saved = await Deno.readTextFile(file);
    if (saved !== data && saved !== JSON.stringify(rows, (k, v) => k === "trace" ? undefined : v) + "\n") {
      throw Error("Cannot save pass or pass name already used");
    }
  }
  console.log(stage, subject, pass, stats(rows));
}

/** Union the intervals. Summing shard durations would count minutes spent in parallel several times. */
function stats(rows: Row[]) {
  const samples = rows.flatMap((r) => r.sample ? [r.sample] : []).sort((a, b) => a.start - b.start);
  let until = 0, ms = 0;
  for (const s of samples) {
    ms += Math.max(0, s.end - Math.max(until, s.start));
    until = Math.max(until, s.end);
  }
  const skipped = rows.filter((r) => r.scope === "skip").length;
  const traces = samples.flatMap((s) => s.trace ? [s.trace] : []);
  const peaks = traces.flatMap((t) => t.peakInput ?? []);
  return {
    assignments: rows.length - skipped,
    skipped,
    missing: rows.length - skipped - samples.length,
    measured: samples.length,
    activeSeconds: ms / 1000,
    tokens: samples.length ? total(samples.map((s) => s.usage)) : null,
    trace: traces.length
      ? {
        measured: traces.length,
        compacted: traces.filter((t) => t.compactions > 0).length,
        compactions: traces.reduce((n, t) => n + t.compactions, 0),
        afterChars: traces.reduce((n, t) => n + t.afterChars, 0),
        repeatedChars: traces.reduce((n, t) => n + t.repeatedChars, 0),
        peakInput: peaks.length ? Math.max(...peaks) : null,
      }
      : null,
  };
}

/** Planning is host-local. Allow picking just the files for the slugs being compared from a shared directory. */
async function* files(paths: string[]) {
  const pattern = /^spec-cost-v1\..+\.json$/;
  for (const path of paths) {
    const info = await Deno.lstat(path);
    if (info.isFile && pattern.test(path.split("/").at(-1)!)) yield path;
    else if (info.isDirectory) {
      for await (const f of Deno.readDir(path)) {
        if (f.isFile && pattern.test(f.name)) yield path + "/" + f.name;
      }
    } else throw Error("Expected review directory or measurement file");
  }
}

/** Refuse duplicate identities across files, even when passed a second copy of a round by mistake. */
async function collect(paths: string[]) {
  const rows: Row[] = [], seen = new Set<string>();
  for await (const file of files(paths)) {
    for (const r of JSON.parse(await Deno.readTextFile(file)) as Row[]) {
      const key = ["none", "unknown"].includes(r.id) ? file.split("/").at(-1) + "/" + r.shard : r.id;
      if (seen.has(key)) throw Error("Duplicate reviewer or pass");
      seen.add(key);
      rows.push(r);
    }
  }
  if (!rows.length) throw Error("No review records found");
  return rows;
}

/** Keep retries and the cross-plan review visible without adding their parallel durations twice. */
async function summary(paths: string[]) {
  const rows = await collect(paths);
  for (const stage of stages) {
    for (const scope of scopes) {
      const group = rows.filter((r) => r.stage === stage && r.scope === scope);
      if (group.length) console.log(stage, scope, JSON.stringify(stats(group)));
    }
  }
  console.log("all", JSON.stringify(stats(rows)));
}

if (import.meta.main) {
  const [cmd, ...args] = Deno.args;
  if (cmd === "record") await record(args);
  else if (cmd === "summary") await summary(args);
  else throw Error("Expected record or summary");
}

/** One answer can have several tool blocks. Counting each block would charge the full answer several times. */
Deno.test("Claude combines distinct messages and includes cache writes once", () => {
  const line = (id: string, stop_reason: string) =>
    JSON.stringify({
      type: "assistant",
      agentId: "a123456",
      timestamp: "2026-12-01T00:00:00Z",
      message: {
        id,
        model: "claude",
        stop_reason,
        usage: { input_tokens: 2, cache_creation_input_tokens: 10, cache_read_input_tokens: 30, output_tokens: 4 },
      },
    });
  const first = line("first", "tool_use");
  const content = "x".repeat(50);
  const reply = JSON.stringify({ type: "user", message: { content: [{ type: "tool_result", content }] } });
  const sample = measure("a123456", [
    first,
    first,
    reply,
    '{"type":"system","subtype":"compact_boundary"}',
    reply,
    line("second", "end_turn"),
  ]);
  const u = sample.usage;
  if (
    sample.trace?.peakInput !== 42 || sample.trace.repeatedChars !== 50 || sample.trace.afterChars !== 50 ||
    sample.trace.compactions !== 1
  ) throw Error("wrong Claude trace");
  if (u.input !== 84 || u.cached !== 60 || u.written !== 20 || u.output !== 8) throw Error("double counting");
});

/** Multiple compactions must preserve earlier matches without counting same-context repetition or leaking text. */
Deno.test("Codex tool output across two resets", () => {
  const id = crypto.randomUUID(), a = "a".repeat(40), b = "b".repeat(41);
  const reset = { type: "compacted" };
  const reply = (text: string) => ({
    type: "response_item",
    payload: { type: "custom_tool_call_output", output: [{ text }] },
  });
  const sample = measure(
    id,
    [
      { type: "session_meta", payload: { id, parent_thread_id: "parent" }, timestamp: "2026-01-02T00:00:00Z" },
      reply(a),
      reset,
      reply(b),
      reply(b),
      reset,
      reply([a, b, "short"].join("\n")),
      {
        type: "token_usage_record",
        payload: {
          thread_id: id,
          model: "codex",
          usage: { input_tokens: 23 },
          thread_token_usage: { input_tokens: 100, cached_input_tokens: 10, output_tokens: 2 },
        },
      },
      {
        type: "token_usage_record",
        payload: {
          thread_id: id,
          model: "codex",
          usage: { input_tokens: 10 },
          thread_token_usage: { input_tokens: 110, cached_input_tokens: 10, output_tokens: 3 },
        },
      },
      { type: "event_msg", payload: { type: "task_complete" } },
    ].map((x) => JSON.stringify(x)),
  );
  const t = sample.trace;
  if (
    t?.compactions !== 2 || t.afterChars !== 163 || t.repeatedChars !== 81 || t.peakInput !== 23 ||
    JSON.stringify(sample).includes(a)
  ) throw Error("wrong Codex trace");
});

/** Only a completed child has a usable thread total. The parent's unrelated work must not enter this sample. */
Deno.test("Codex uses the last cumulative count and refuses partial and parent threads", () => {
  const id = crypto.randomUUID();
  const lines = [
    { type: "session_meta", payload: { id, parent_thread_id: "parent" }, timestamp: "2026-01-02T00:00:00Z" },
    ...[10, 30].map((input_tokens) => ({
      type: "token_usage_record",
      payload: {
        thread_id: id,
        model: "codex",
        thread_token_usage: { input_tokens, cached_input_tokens: 2, output_tokens: 4 },
      },
    })),
    { type: "event_msg", payload: { type: "task_complete" }, timestamp: "2026-01-02T00:00:10Z" },
  ].map((x) => JSON.stringify(x));
  const s = measure(id, lines);
  if (s.usage.input !== 30 || s.usage.written !== null || s.end - s.start !== 10000) throw Error("wrong thread total");
  for (
    const bad of [lines.slice(0, -1), lines.slice(1), [
      JSON.stringify({ type: "session_meta", payload: { id } }),
      ...lines.slice(1),
    ]]
  ) {
    let refused = false;
    try {
      measure(id, bad);
    } catch {
      refused = true;
    }
    if (!refused) throw Error("unverified thread counted");
  }
});

/**
 * Concurrent shards add tokens but share time. Skips, missing samples and old samples without context diagnostics
 * each have their own denominator so the rollout can't make the compaction rate look artificially low.
 */
Deno.test("overlap and missing coverage", () => {
  const row: Row = {
    stage: "landing",
    subject: "a",
    pass: "one",
    scope: "full",
    shard: 1,
    result: "clean",
    id: "unknown",
    sample: null,
  };
  const samples = [[5000, 9000], [1000, 6000], [2000, 3000], [12000, 13000]].map(([start, end]) => ({
    ...row,
    sample: { start, end, model: "m", usage: { input: 1, cached: 0, written: 0, output: 2 } },
  }));
  const s = stats([...samples, row, { ...row, scope: "skip" }]);
  if (
    s.activeSeconds !== 9 || s.tokens?.output !== 8 || s.missing !== 1 || s.skipped !== 1 || s.assignments !== 5 ||
    stats([row]).tokens !== null || s.trace !== null
  ) throw Error("wrong coverage");
  const withTrace = (compactions: number) => ({
    ...row,
    scope: "single",
    sample: {
      ...samples[0].sample,
      trace: { compactions, afterChars: compactions * 80, repeatedChars: compactions * 40, peakInput: 1 },
    },
  });
  const mixed = stats([...samples, withTrace(2), withTrace(0)]);
  const t = mixed.trace;
  if (
    mixed.measured !== 6 || t?.measured !== 2 || t.compacted !== 1 || t.compactions !== 2 || t.afterChars !== 160 ||
    t.repeatedChars !== 80 || t.peakInput !== 1
  ) throw Error("wrong mixed cohort");
});

/** A resume may repeat a command. Counting a different draft or the same pass twice would distort the cohort. */
Deno.test("replay is idempotent and a selected planning file excludes other plans", async () => {
  const dir = await Deno.makeTempDir();
  try {
    const args = [dir, "planning", "first", "draft", "full", "unknown=clean"];
    await record(args);
    await record(args);
    await record([dir, "planning", "other", "draft", "full", "unknown=fix"]);
    const file = dir + "/spec-cost-v1.planning.first.draft.json";
    const selected = await collect([file]);
    if ((await collect([dir])).length !== 2 || selected.length !== 1 || selected[0].subject !== "first") {
      throw Error("wrong cohort");
    }
    try {
      await collect([dir, file]);
    } catch (e) {
      if (e instanceof Error && e.message === "Duplicate reviewer or pass") return;
      throw e;
    }
    throw Error("accepted duplicate");
  } finally {
    await Deno.remove(dir, { recursive: true });
  }
});
