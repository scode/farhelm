/**
 * The boat pool: the one layer every use of boat sandboxes in this repository goes through, so that the budget, the
 * cost rules and the claim locks hold whatever the work is. `boat-tests.ts` is its command line and holds the workloads
 * (Rust archive shards, GPUI suites, docs captures, and `exec` on a leased member); `.agents/boat.md` says when and how
 * to use them.
 *
 * Here's the TLDR of the state, all of it in the caller's `--scratch` directory (one scratch is one pool; agents that
 * should share boats share a scratch):
 *
 * - `pool.json`: every sandbox this pool created, `<prefix><n>`. A sandbox it does not list is never touched.
 * - `leases/<id>.json`: explicit, time-bounded holds on members, taken with `lease` and ended by expiry or `release`.
 * - `locks/<member>.flock`: a kernel lock held by a process for as long as it uses that member (a whole `rust`, `gui` or
 *   `docs` run, or one `exec`). Its contents are only a holder line for `status`.
 * - `pool.flock`: a kernel lock held around every read-modify-write of the files above and around claim decisions.
 * - `trees.json`: which members hold a warm `exec` tree, for which checkout, and which belong to disposable leases.
 * - `rust-stage.json`: which members hold each checkout's last staged nextest archive (`rust --reuse-stage`).
 *
 * Why kernel locks rather than files holding a pid: the kernel releases a `flock` when its holder dies, however it
 * dies, while a stored pid has to be judged alive later through `/proc`, which a reused pid fools and which R-JZ3D1 and
 * R-AZJV7 do not accept across runs. The lock files are never unlinked: with `flock`, unlinking a lock file lets two
 * processes each lock a different inode under the same name. The pool lock is not reentrant (a second handle in the same
 * process blocks forever), which is why every helper that touches the records takes a `PoolHeld` token instead of
 * locking for itself: only the top-level operations lock, and only once. The maintainer asked for these locks and leases
 * (December 2026), so that agents sharing a scratch can share boats without fighting over them.
 *
 * An older harness version used `pool.lock` and `locks/<member>` holding pids. The new names keep the two from unlinking
 * or misreading each other's files, but running both versions on one scratch is unsupported: start a fresh scratch.
 */
import $ from "jsr:@david/dax@0.50.1";
import { assertEquals, assertThrows } from "jsr:@std/assert@1.0.19";

const HERE = import.meta.dirname!;
/** The sandbox account's home. Every path the harness writes on a member lives under it, except the tree itself. */
export const H = "/home/user";
/** A run that starts with less than this left before a member's hard deadline first pushes the deadline out to it. A
 * sandbox stops at its deadline even mid-command, and with snapshots off that loses its disk. */
export const MIN_TTL_S = 3 * 3600;
/** The longest a lease can be taken or renewed for at once. A forgotten lease then holds a `large` boat for at most
 * four hours, about 30 cents, before another claim can have it. */
export const MAX_LEASE_MINUTES = 240;
/** States in which boat still runs (and bills) a sandbox; `boat limits` calls them `activeStates`. */
const LIVE_STATES = ["provisioned", "cloning", "ready", "idle", "running"];
/** States that mean a member is gone for good: deleted, or stopped (pool members have snapshots off, so a stop at the
 * deadline loses the disk). Any state in neither list (a transient one, an error, one boat adds later) proves nothing
 * either way, so such a member stays in the pool, where `down` still deletes it, but no claim offers it. */
const END_STATES = ["deleted", "stopped", "archived"];
/** The sandbox scripts every member gets in `<H>/bin` before anything runs there, refreshed on every claim so they stay
 * in step with the checkout. `env.sh` is the SSH test worker's, shared so that both remote harnesses use one disk
 * guard and one toolchain setup. */
const SANDBOX_SCRIPTS: [string, string][] = [
  ...[
    "bootstrap.sh",
    "reset.sh",
    "run-rust-shard.sh",
    "run-gui.sh",
    "run-docs.sh",
    "in-scope.sh",
    "sync-tree.sh",
    "run-exec.sh",
  ].map((f): [string, string] => [`${HERE}/sandbox/${f}`, f]),
  [`${HERE}/../test-worker/remote/env.sh`, "env.sh"],
];

// --- configuration

/** What the command line decides about the pool. Set once, before any other function here runs. */
export const config = { scratch: "", prefix: "", budget: 4 };

/** The default name prefix: `farhelm-boat-<checkout>-`, the checkout directory's name lowercased with everything
 * outside [a-z0-9] turned into `-`, so two checkouts' pools never share names. */
export function defaultPrefix(repo: string): string {
  const base = repo.split("/").filter(Boolean).pop() ?? "checkout";
  return `farhelm-boat-${base.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "")}-`;
}

// --- boat CLI helpers

/** A pool member. `dirty` marks one whose delete failed: it stays listed, so `down` and the caller's report can still
 * name it, but no claim ever offers it. */
export type Member = { name: string; id: string; type: string; created: string; dirty?: boolean };

export type ExecResult = { code: number; out: string; sawExit: boolean };

/** Reads the JSON-line frames `boat exec --timeout 0` prints: the command's output, its exit code, and whether the
 * stream ended with an exit frame at all. Without one the remote command may still be running, so the result is a
 * failure even when the local client exited 0: a caller that checks only the code must not take it for a pass. */
export function readFrames(stdout: string, localCode: number): ExecResult {
  let out = "";
  let code = localCode;
  let sawExit = false;
  for (const line of stdout.split("\n")) {
    if (!line.trim()) continue;
    try {
      const f = JSON.parse(line);
      if (f.type === "stdout" || f.type === "stderr") out += f.data;
      if (f.type === "exit") {
        sawExit = true;
        code = f.exitCode ?? (f.signal ? 128 : code);
      }
    } catch {
      out += line + "\n";
    }
  }
  if (!sawExit && code === 0) code = 1;
  return { code, out, sawExit };
}

/** Runs a command on a sandbox in one attached exec with no time limit (boat's default kills a command after 30 s, and
 * any bound would end a slow run on a clock). A member whose exec ended without an exit frame must not be reused
 * (`markDirty`). */
export async function bexec(id: string, cmd: string[]): Promise<ExecResult> {
  const r = await $`boat exec --timeout 0 ${id} -- ${cmd}`.noThrow().stdout("piped").stderr("piped");
  const res = readFrames(r.stdout, r.code);
  if (!res.sawExit) {
    res.out += `\n[boat exec ended without an exit frame; local code ${r.code}]\n${r.stderr.slice(-2000)}`;
  }
  return res;
}

/** `bexec` that throws on a nonzero exit, and deletes the member first when the exit frame never came. */
export async function bexecOk(m: Member, cmd: string[]): Promise<string> {
  const r = await bexec(m.id, cmd);
  if (!r.sawExit) await markDirty(m);
  if (r.code !== 0) throw new Error(`${m.name}: ${cmd.join(" ")} exited ${r.code}\n${r.out.slice(-3000)}`);
  return r.out;
}

export async function put(m: Member, local: string, remote: string) {
  await $`boat scp ${local} ${m.id}:${remote}`.quiet();
}

/** Copies one file back. Never throws: a missing file is the caller's to notice (and report) by its absence. */
export async function get(m: Member, remote: string, local: string) {
  await $`boat scp ${m.id}:${remote} ${local}`.noThrow().quiet();
}

/** What `boat info` says about a sandbox: its record, `missing` when boat answered that it does not exist (a deleted
 * sandbox answers that too), or `unknown` when the request itself failed, which says nothing about the sandbox. */
export type InfoResult = { record: Record<string, unknown> } | "missing" | "unknown";

async function infoOf(id: string): Promise<InfoResult> {
  const r = await $`boat info ${id} --json`.noThrow().stdout("piped").stderr("piped");
  try {
    // `boat info --json` wraps the record: {"sandbox": {...}}. A missing sandbox exits 1 with
    // {"code":"not_found","status":404,...} on stdout (observed 2026-12-10 for a deleted one and a made-up id).
    const j = JSON.parse(r.stdout);
    if (r.code === 0) return { record: j.sandbox ?? j };
    if (j.code === "not_found" || j.status === 404) return "missing";
  } catch { /* not JSON: unknown */ }
  return "unknown";
}

export async function info(id: string): Promise<Record<string, unknown> | null> {
  const r = await infoOf(id);
  return typeof r === "object" ? r.record : null;
}

/** Pushes a member's hard deadline out to at least `seconds` from now when less is left. A deadline that cannot be read
 * is pushed anyway, since a stop at the deadline loses the member's disk. */
export async function ensureTtl(m: Member, seconds = MIN_TTL_S) {
  const i = await info(m.id);
  const left = (Date.parse(String(i?.archiveAfter ?? 0)) - Date.now()) / 1000;
  if (!(left >= seconds)) await $`boat extend ${m.id} --ttl ${String(Math.ceil(seconds))}`.quiet();
}

// --- record files

const scratchPath = (name: string) => `${config.scratch}/${name}`;

/** Proof, at the type level, that the caller holds the pool lock. Only `withPoolLock` makes one. */
export type PoolHeld = { readonly poolLockHeld: true };

/** Writes a record file atomically (a temporary file renamed over it), so a reader never sees half of one. */
function writeJson(path: string, value: unknown) {
  const temporary = `${path}.${Deno.pid}.tmp`;
  Deno.writeTextFileSync(temporary, JSON.stringify(value, null, 1));
  Deno.renameSync(temporary, path);
}

function readText(path: string): string | null {
  try {
    return Deno.readTextFileSync(path);
  } catch (e) {
    if (e instanceof Deno.errors.NotFound) return null;
    throw e;
  }
}

export function readPool(): Member[] {
  const text = readText(scratchPath("pool.json"));
  return text === null ? [] : JSON.parse(text);
}

export function writePool(_: PoolHeld, pool: Member[]) {
  writeJson(scratchPath("pool.json"), pool);
}

/** Which members hold each checkout's staged Rust tree (`--reuse-stage`), by checkout path: the members of that
 * checkout's last Rust run, minus any a later run (from any checkout, of any kind) replaced. One scratch, and so one
 * record, serves every checkout using the pool, hence the key. A member is listed under at most one checkout. */
export type RustStage = Record<string, string[]>;

/** Reads the record. Anything else, including the shapes earlier versions wrote (a bare list of names, or one
 * checkout's `{repo, members}`), reads as empty: those named no checkout, or one whose tree a later run may since have
 * replaced without saying so. */
export function parseRustStage(text: string): RustStage {
  try {
    const record = JSON.parse(text);
    if (record === null || typeof record !== "object" || Array.isArray(record) || "members" in record) return {};
    return Object.fromEntries(
      Object.entries(record).filter(([, names]) => Array.isArray(names) && names.every((nm) => typeof nm === "string")),
    ) as RustStage;
  } catch {
    return {};
  }
}

/** The members a `--reuse-stage` run from `repo` may rerun on; refused when that checkout staged nothing. */
export function stagedMembers(stage: RustStage, repo: string): string[] {
  const names = stage[repo];
  if (!names?.length) throw new Error(`no staged tree from ${repo} is recorded; run with --archive instead`);
  return names;
}

/** The record after `names` were staged for `repo` (they replace whatever those members held before), or after another
 * run replaced their trees (`repo` null). */
export function restage(stage: RustStage, repo: string | null, names: string[]): RustStage {
  const next: RustStage = {};
  for (const [r, held] of Object.entries(stage)) {
    const kept = held.filter((nm) => !names.includes(nm));
    if (r !== repo && kept.length) next[r] = kept;
  }
  if (repo !== null) next[repo] = names;
  return next;
}

export function readRustStage(): RustStage {
  return parseRustStage(readText(scratchPath("rust-stage.json")) ?? "");
}

export function writeRustStage(_: PoolHeld, stage: RustStage) {
  writeJson(scratchPath("rust-stage.json"), stage);
}

/** A member holding a warm `exec` tree for `checkout`, or belonging to a disposable lease (whose tree, if any, is
 * never offered to anyone). Keyed by member name; `id` pins the sandbox, so an entry outlived by its sandbox (and a new
 * one later given the same name) never matches. */
export type TreeEntry = { id: string; checkout: string; disposable: boolean };
export type Trees = Record<string, TreeEntry>;

/** Reads `trees.json`. A missing or malformed file, or a malformed entry, reads as nothing recorded: the record is only
 * a hint for claim preference, and `exec` verifies the member's own record of its tree before building in it. */
export function parseTrees(text: string | null): Trees {
  try {
    const record = JSON.parse(text ?? "");
    if (record === null || typeof record !== "object" || Array.isArray(record)) return {};
    return Object.fromEntries(
      Object.entries(record).filter(([, e]) => {
        const entry = e as Partial<TreeEntry>;
        return typeof entry?.id === "string" && typeof entry.checkout === "string" &&
          typeof entry.disposable === "boolean";
      }),
    ) as Trees;
  } catch {
    return {};
  }
}

export function readTrees(): Trees {
  return parseTrees(readText(scratchPath("trees.json")));
}

export function writeTrees(_: PoolHeld, trees: Trees) {
  writeJson(scratchPath("trees.json"), trees);
}

/** Forgets what the records say `names` hold, because a run is about to replace their trees or they are gone. */
export function forgetTrees(held: PoolHeld, names: string[]) {
  writeRustStage(held, restage(readRustStage(), null, names));
  const trees = readTrees();
  for (const n of names) delete trees[n];
  writeTrees(held, trees);
}

// --- leases

/** An explicit hold on members, from `lease` until it expires or is released. Members are bound by sandbox id, so a
 * deleted member's name given to a new sandbox is not covered. `checkout` is the only checkout whose `exec` may use
 * it: a tree belongs to one checkout, and sharing a lease across checkouts would wipe it on every alternation. */
export type Lease = {
  id: string;
  checkout: string;
  label: string;
  members: { name: string; id: string }[];
  expires: string;
  disposable: boolean;
  created: string;
};

const leasePath = (id: string) => `${config.scratch}/leases/${id}.json`;

export function readLeases(): Lease[] {
  const leases: Lease[] = [];
  let entries: Deno.DirEntry[];
  try {
    entries = [...Deno.readDirSync(scratchPath("leases"))];
  } catch (e) {
    if (e instanceof Deno.errors.NotFound) return [];
    throw e;
  }
  for (const entry of entries) {
    if (!entry.isFile || !entry.name.endsWith(".json")) continue;
    try {
      leases.push(JSON.parse(Deno.readTextFileSync(scratchPath(`leases/${entry.name}`))));
    } catch { /* a temporary or foreign file: not a lease */ }
  }
  return leases;
}

export function readLease(id: string): Lease | null {
  if (!/^[0-9a-f-]{36}$/.test(id)) throw new Error(`malformed lease id ${id}`);
  const text = readText(leasePath(id));
  return text === null ? null : JSON.parse(text);
}

export function writeLease(_: PoolHeld, lease: Lease) {
  Deno.mkdirSync(scratchPath("leases"), { recursive: true });
  writeJson(leasePath(lease.id), lease);
}

export function removeLease(_: PoolHeld, id: string) {
  try {
    Deno.removeSync(leasePath(id));
  } catch (e) {
    if (!(e instanceof Deno.errors.NotFound)) throw e;
  }
}

/** An unexpired lease holds its members; an expired one holds nothing and can no longer be renewed. */
export function leaseLive(lease: Lease, now: number): boolean {
  return Date.parse(lease.expires) > now;
}

/** The lease duration a `--minutes` value asks for: a whole number of minutes from 1 to `MAX_LEASE_MINUTES`. There is
 * no default on purpose: the agent states how long it expects to need the boats. */
export function leaseMinutes(value: string | undefined): number {
  const minutes = Number(value);
  if (value === undefined || !Number.isSafeInteger(minutes) || minutes < 1 || minutes > MAX_LEASE_MINUTES) {
    throw new Error(`--minutes must be a whole number from 1 to ${MAX_LEASE_MINUTES}`);
  }
  return minutes;
}

/** The hard deadline a lease's member needs: past its expiry with half an hour of margin, and never below the
 * three hours every run starts with. */
export function leaseTtlSeconds(expires: number, now: number): number {
  return Math.max(MIN_TTL_S, (expires - now) / 1000 + 1800);
}

/** Sandbox ids no claim may take: those an unexpired lease lists, and every disposable lease's member until it is
 * deleted, expired lease or not (a disposable member's system may have been changed outside its tree). */
export function takenIds(leases: Lease[], trees: Trees, now: number): Set<string> {
  const ids = new Set<string>();
  for (const lease of leases) if (leaseLive(lease, now)) { for (const m of lease.members) ids.add(m.id); }
  for (const entry of Object.values(trees)) if (entry.disposable) ids.add(entry.id);
  return ids;
}

/** The order a lease from `checkout` tries free members in: those holding this checkout's warm tree first (no cold
 * build), then those with no recorded tree, then those holding another checkout's warm tree or a staged Rust archive
 * (taking them throws that work away). A disposable lease has no use for a warm tree and deletes its members on
 * release, so for it this checkout's warm tree comes last of all. Stable within each rank. */
export function leaseOrder(
  candidates: Member[],
  trees: Trees,
  stage: RustStage,
  checkout: string,
  disposable = false,
): Member[] {
  const staged = new Set(Object.values(stage).flat());
  const rank = (m: Member) => {
    const entry = trees[m.name];
    if (entry?.id === m.id && entry.checkout === checkout) return disposable ? 3 : 0;
    return (entry?.id === m.id || staged.has(m.name)) ? 2 : 1;
  };
  return candidates.map((m, i) => ({ m, i })).sort((a, b) => rank(a.m) - rank(b.m) || a.i - b.i).map((x) => x.m);
}

/** Why `down` must not delete the pool now (unexpired leases, members a process is using), or an empty list. */
export function downBlockers(leases: Lease[], busy: string[], now: number): string[] {
  return [
    ...leases.filter((l) => leaseLive(l, now)).map((l) =>
      `lease ${l.id} (${l.label || "no label"}) until ${l.expires}`
    ),
    ...busy.map((name) => `${name} is in use by a running command`),
  ];
}

/** The members `release` deletes for a lease: none for an ordinary lease without `--delete`, and none for an expired
 * ordinary one either (another claim may have them by now). Otherwise its members still in the pool, minus any that
 * another unexpired lease lists. */
export function releaseDeletions(lease: Lease, others: Lease[], pool: Member[], del: boolean, now: number): Member[] {
  if (!lease.disposable && (!del || !leaseLive(lease, now))) return [];
  const elsewhere = takenIds(others.filter((l) => l.id !== lease.id), {}, now);
  const ids = new Set(lease.members.map((m) => m.id));
  return pool.filter((m) => ids.has(m.id) && !elsewhere.has(m.id));
}

// --- locks

async function openLock(path: string): Promise<Deno.FsFile> {
  Deno.mkdirSync(path.slice(0, path.lastIndexOf("/")), { recursive: true });
  // Never truncate on open: another process may hold this lock and its holder line is what `status` shows.
  return await Deno.open(path, { read: true, write: true, create: true });
}

/** Runs `f` holding the pool lock. Not reentrant: `f` and everything it calls must take the `PoolHeld` token rather
 * than call this again, or the process waits on itself forever. Keep `f` to decisions and record writes (and, in
 * `claim`, the rare `boat new`); bootstraps, uploads and runs happen outside it with member locks held. */
export async function withPoolLock<T>(f: (held: PoolHeld) => Promise<T> | T): Promise<T> {
  const file = await openLock(scratchPath("pool.flock"));
  try {
    await file.lock(true);
    return await f({ poolLockHeld: true });
  } finally {
    file.close();
  }
}

/** A member lock this process holds. Closing the file (or the process dying) releases it. */
export type MemberLock = { member: Member; file: Deno.FsFile };

const memberLockPath = (m: Member) => `${config.scratch}/locks/${m.name}.flock`;

/** Takes `m`'s member lock without waiting, writing `holder` for `status`; null when another process holds it. */
export async function tryMemberLock(m: Member, holder: string): Promise<MemberLock | null> {
  const file = await openLock(memberLockPath(m));
  if (!(await file.tryLock(true))) {
    file.close();
    return null;
  }
  await file.truncate(0);
  await file.write(new TextEncoder().encode(`${holder} (pid ${Deno.pid}, since ${new Date().toISOString()})\n`));
  return { member: m, file };
}

export function releaseMemberLock(lock: MemberLock) {
  try {
    lock.file.truncateSync(0);
  } catch { /* the lock goes with the close either way */ }
  lock.file.close();
}

/** The holder line of `m`'s member lock while some process holds it, or null when it is free. Probes by taking the
 * lock, so it reports this process's own held locks as held too; call it with the pool lock held, or the probe can make
 * a concurrent claim or `exec` find the member busy. */
export async function memberLockHolder(m: Member): Promise<string | null> {
  const file = await openLock(memberLockPath(m));
  try {
    if (await file.tryLock(true)) return null;
    return (readText(memberLockPath(m)) ?? "").trim() || "held";
  } finally {
    file.close();
  }
}

// --- members: creation, bootstrap, deletion

/** The JSON frames `boat new --json` printed, and the lines that were not JSON. A line that does not parse (a warning,
 * or a frame cut short) must not hide the frames around it: one of them may carry the id of a sandbox that already
 * exists and bills, which the pool has to record so it can delete it. */
export function parseNewFrames(stdout: string): { frames: Record<string, unknown>[]; other: string[] } {
  const frames: Record<string, unknown>[] = [];
  const other: string[] = [];
  for (const line of stdout.split("\n")) {
    if (!line.trim()) continue;
    try {
      const f = JSON.parse(line);
      if (f && typeof f === "object" && !Array.isArray(f)) frames.push(f);
      else other.push(line);
    } catch {
      other.push(line);
    }
  }
  return { frames, other };
}

/** Creates `count` members after checking that every start is free. Never retries a refused or paid start. Called with
 * the pool lock held, so concurrent claims cannot both spend the same room in the budget or the start window; boat
 * returns once a sandbox is ready, so this holds the lock for about half a minute, which is acceptable because the pool
 * exists to make creation rare. Members created before a failure stay in the pool (free for later claims). */
async function create(held: PoolHeld, count: number, type: string): Promise<Member[]> {
  const lim = JSON.parse(await $`boat limits --json`.text());
  const remaining = Math.min(lim.starts.minute.remaining, lim.starts.hour.remaining, lim.starts.day.remaining);
  if (!lim.canStart || lim.nextStartDollars !== 0 || remaining < count) {
    throw new Error(
      `boat starts are not free for ${count} sandboxes (canStart ${lim.canStart}, next start $${lim.nextStartDollars}, ` +
        `remaining ${remaining}, window frees at ${lim.startWindowFull?.freesAt ?? "n/a"}); not creating`,
    );
  }
  const listing = JSON.parse(await $`boat list --all --json`.text());
  const taken = new Set<string>(listing.sandboxes.map((s: { name: string }) => s.name));
  for (const m of readPool()) taken.add(m.name);
  const names: string[] = [];
  for (let i = 1; names.length < count; i++) if (!taken.has(`${config.prefix}${i}`)) names.push(`${config.prefix}${i}`);
  const results = await Promise.allSettled(names.map(async (name) => {
    const r = await $`boat new --no-env --no-snapshots --no-monitoring --type ${type} --ttl ${
      String(MIN_TTL_S)
    } --name ${name} --json`.noThrow().stdout("piped").stderr("piped");
    const { frames, other } = parseNewFrames(r.stdout);
    const id = frames.map((f) => f.id).find((v): v is string => typeof v === "string" && v !== "");
    const detail = `${r.stderr.slice(-1000)}${other.length ? `\nother output: ${other.join("\n").slice(-1000)}` : ""}`;
    if (!id) throw new Error(`boat new ${name} failed (exit ${r.code}): ${detail}`);
    const m = { name, id, type, created: new Date().toISOString() };
    // Recorded before checking readiness: a sandbox that exists is the pool's to delete, ready or not.
    writePool(held, [...readPool(), m]);
    if (!frames.some((f) => f.event === "ready")) {
      throw new Error(`boat new ${name} (${id}) never reported ready: ${detail}`);
    }
    console.log(`created ${name} ${id} (${type})`);
    return m;
  }));
  const failed = results.find((r): r is PromiseRejectedResult => r.status === "rejected");
  if (failed) throw failed.reason;
  return results.map((r) => (r as PromiseFulfilledResult<Member>).value);
}

export async function pushScripts(m: Member) {
  await bexecOk(m, ["mkdir", "-p", `${H}/bin`]);
  for (const [local, name] of SANDBOX_SCRIPTS) await put(m, local, `${H}/bin/${name}`);
}

async function bootstrap(m: Member) {
  await pushScripts(m);
  const out = await bexecOk(m, ["bash", `${H}/bin/bootstrap.sh`]);
  console.log(`${m.name}: bootstrapped\n${out.trim().split("\n").slice(-6).join("\n")}`);
}

/** Deletes members and drops them from every record. A member boat does not confirm deleted stays in the pool, marked
 * dirty (never claimable), so it can be reported and retried rather than forgotten while it still bills. Returns the
 * names that could not be deleted. */
async function deleteMembers(held: PoolHeld, members: Member[]): Promise<string[]> {
  const results = await Promise.all(members.map(async (m) => {
    const r = await $`boat delete ${m.id} --yes`.noThrow().quiet();
    return { m, ok: r.code === 0 || (await infoOf(m.id)) === "missing" };
  }));
  const gone = new Set(results.filter((r) => r.ok).map((r) => r.m.id));
  const stuck = new Set(results.filter((r) => !r.ok).map((r) => r.m.id));
  writePool(held, readPool().filter((x) => !gone.has(x.id)).map((x) => stuck.has(x.id) ? { ...x, dirty: true } : x));
  forgetTrees(held, results.map((r) => r.m.name));
  return results.filter((r) => !r.ok).map((r) => r.m.name);
}

/** A member whose exec ended without an exit frame may still be running that command: delete it rather than reuse it. */
export async function markDirty(m: Member) {
  console.log(`${m.name}: an exec ended without its exit frame; deleting the sandbox rather than reusing it`);
  const stuck = await withPoolLock((held) => deleteMembers(held, [m]));
  if (stuck.length) console.log(`${m.name}: the delete was not confirmed; it stays in the pool, marked dirty`);
}

/** What `boat info`'s answer means for a member: `live` (usable), `gone` (deleted or stopped for good: drop it), or
 * `unsure` (the request failed, or a state in neither list): keep it, since dropping a sandbox that still exists would
 * leave it billing where no `down` can find it, but do not offer it to a claim either. */
export function infoVerdict(r: InfoResult): "live" | "gone" | "unsure" {
  if (r === "missing") return "gone";
  if (r === "unknown") return "unsure";
  const state = String(r.record.state ?? "");
  return LIVE_STATES.includes(state) ? "live" : END_STATES.includes(state) ? "gone" : "unsure";
}

/** Drops members boat definitively no longer has from the pool (`infoVerdict`), and returns the ids of those whose
 * state proves nothing, which the caller must not hand out this time. */
async function prune(held: PoolHeld): Promise<Set<string>> {
  const pool = readPool();
  const gone: string[] = [];
  const unsure = new Set<string>();
  for (const m of pool) {
    const r = await infoOf(m.id);
    const verdict = infoVerdict(r);
    const state = typeof r === "object" ? String(r.record.state ?? "") : r;
    if (verdict === "gone") {
      console.log(`${m.name} ${m.id}: ${state}; dropped from the pool`);
      gone.push(m.id);
    } else if (verdict === "unsure") {
      console.log(`${m.name} ${m.id}: state ${state}; kept in the pool but not used this time`);
      unsure.add(m.id);
    }
  }
  if (gone.length) {
    writePool(held, readPool().filter((m) => !gone.includes(m.id)));
    forgetTrees(held, pool.filter((m) => gone.includes(m.id)).map((m) => m.name));
  }
  return unsure;
}

// --- claims

/** How a claim picks among free members: `order` sorts them (a lease prefers its own warm tree), `holder` is the line
 * `status` shows for the locks it takes. */
export type ClaimOptions = {
  holder: string;
  order?: (candidates: Member[], trees: Trees, stage: RustStage) => Member[];
};

/** Claims `n` members of `type` and returns their locks, held: free members first (not dirty, not taken by a lease, and
 * whose member lock this process could take), then new ones created within the budget. The choice, the budget check,
 * creation and locking are one critical section under the pool lock, so two claims never pick the same member or both
 * spend the last of the budget. Bootstrap (a no-op once done, rerun after a failure) and the deadline push run outside
 * it; when any of them fails, every one still in flight is waited for before any lock is released, so no other claim
 * starts on a member something here is still writing to. */
export async function claim(n: number, type: string, opts: ClaimOptions): Promise<MemberLock[]> {
  const locks = await withPoolLock(async (held) => {
    const unsure = await prune(held);
    const trees = readTrees();
    const taken = takenIds(readLeases(), trees, Date.now());
    const free = readPool().filter((m) => m.type === type && !m.dirty && !taken.has(m.id) && !unsure.has(m.id));
    const got: MemberLock[] = [];
    for (const m of opts.order ? opts.order(free, trees, readRustStage()) : free) {
      if (got.length === n) break;
      const lock = await tryMemberLock(m, opts.holder);
      if (lock) got.push(lock);
    }
    const missing = n - got.length;
    if (missing > 0) {
      const room = config.budget - readPool().length;
      try {
        // Inverted on purpose: NaN fails every comparison, so `room < missing` would let a malformed budget through.
        if (!(room >= missing)) {
          throw new Error(
            `need ${missing} more ${type} sandboxes, but the budget of ${config.budget} leaves room for ${room}`,
          );
        }
        for (const m of await create(held, missing, type)) {
          const lock = await tryMemberLock(m, opts.holder);
          if (!lock) throw new Error(`${m.name}: could not lock a member this claim just created`);
          got.push(lock);
        }
      } catch (e) {
        got.forEach(releaseMemberLock);
        throw e;
      }
    }
    return got;
  });
  const settled = await Promise.allSettled(locks.map(async ({ member }) => {
    await ensureTtl(member);
    await bootstrap(member);
  }));
  const failed = settled.find((r): r is PromiseRejectedResult => r.status === "rejected");
  if (failed) {
    locks.forEach(releaseMemberLock);
    throw failed.reason;
  }
  return locks;
}

/** Locks exactly the named members for a `--reuse-stage` rerun, refusing when any of them is gone, dirty, leased or in
 * use. All or nothing: on refusal every lock taken here is released. */
export async function lockNamed(names: string[], holder: string): Promise<MemberLock[]> {
  return await withPoolLock(async () => {
    const trees = readTrees();
    const taken = takenIds(readLeases(), trees, Date.now());
    const pool = readPool();
    const got: MemberLock[] = [];
    for (const name of names) {
      const m = pool.find((x) => x.name === name);
      const lock = m && !m.dirty && !taken.has(m.id) ? await tryMemberLock(m, holder) : null;
      if (!lock) {
        got.forEach(releaseMemberLock);
        throw new Error(`the staged members (${names.join(", ")}) are not all free and present`);
      }
      got.push(lock);
    }
    return got;
  });
}

// --- pool management

/** Lists the pool, each member's deadline, holder and warm tree, then the leases. */
export async function status() {
  // Holders are probed by briefly taking each member lock, so under the pool lock: claims and `exec` take member locks
  // only while holding it, and a probe outside it could make one of them find a free member busy.
  const holders = await withPoolLock(async (held) => {
    await prune(held);
    const holders = new Map<string, string | null>();
    for (const m of readPool()) holders.set(m.name, await memberLockHolder(m));
    return holders;
  });
  const trees = readTrees();
  for (const m of readPool()) {
    const i = await info(m.id);
    const holder = holders.get(m.name) ?? null;
    const entry = trees[m.name]?.id === m.id ? trees[m.name] : null;
    const tree = entry ? (entry.disposable ? " disposable" : ` warm tree of ${entry.checkout}`) : "";
    console.log(
      `${m.name} ${m.id} ${m.type} ${i?.state ?? "unknown"} until ${i?.archiveAfter ?? "?"}${m.dirty ? " DIRTY" : ""}` +
        `${tree}${holder ? ` (in use by ${holder})` : ""}`,
    );
  }
  const now = Date.now();
  for (const l of readLeases()) {
    console.log(
      `lease ${l.id} ${l.label ? `"${l.label}" ` : ""}for ${l.checkout}: ${
        leaseLive(l, now) ? `until ${l.expires}` : "expired"
      }${l.disposable ? ", disposable" : ""}; ${l.members.map((m) => m.name).join(", ")}`,
    );
  }
}

/** Deletes every member and every record, refusing while a lease is unexpired or a process is using a member unless
 * `force`. Members whose delete boat does not confirm stay listed and are reported. */
export async function down(force: boolean) {
  // The pool is read under the lock: one read before it could miss a member a concurrent claim created meanwhile, which
  // would be deleted below yet left out of the check and the count afterwards.
  const { stuck, pool } = await withPoolLock(async (held) => {
    const pool = readPool();
    const locks: MemberLock[] = [];
    const busy: string[] = [];
    for (const m of pool) {
      const lock = await tryMemberLock(m, "down");
      if (lock) locks.push(lock);
      else busy.push(m.name);
    }
    try {
      const blockers = downBlockers(readLeases(), busy, Date.now());
      if (blockers.length && !force) {
        throw new Error(`not deleting the pool (pass --force to anyway):\n  ${blockers.join("\n  ")}`);
      }
      const names = await deleteMembers(held, pool);
      for (const l of readLeases()) removeLease(held, l.id);
      writeRustStage(held, {});
      writeTrees(held, {});
      return { stuck: names, pool };
    } finally {
      locks.forEach(releaseMemberLock);
    }
  });
  const listing = JSON.parse(await $`boat list --all --json`.text());
  console.log(downReport(pool, listing.sandboxes, stuck));
}

/** What `down` reports once boat lists what is left: each member of the deleted `pool` that boat still lists as not
 * deleted, plus each one whose delete boat did not confirm (`stuck`), or else how many were deleted. */
export function downReport(
  pool: Member[],
  sandboxes: { name: string; id: string; state: string }[],
  stuck: string[],
): string {
  const ids = new Set(pool.map((m) => m.id));
  const present = sandboxes.filter((s) => ids.has(s.id) && s.state !== "deleted").map((s) => `${s.name} ${s.id}`);
  for (const name of stuck) {
    if (!present.some((p) => p.startsWith(`${name} `))) present.push(`${name} (unconfirmed)`);
  }
  return present.length ? `STILL PRESENT: ${present.join(", ")}` : `deleted ${pool.length}`;
}

/** Deletes members of a released lease (see `releaseDeletions`), refusing, with nothing changed, when a process is
 * using one of them. Returns the names boat did not confirm deleted. */
export async function deleteForRelease(held: PoolHeld, members: Member[]): Promise<string[]> {
  const locks: MemberLock[] = [];
  const busy: string[] = [];
  for (const m of members) {
    const lock = await tryMemberLock(m, "release");
    if (lock) locks.push(lock);
    else busy.push(m.name);
  }
  try {
    if (busy.length) throw new Error(`in use by a running command: ${busy.join(", ")}; release again once it ends`);
    return await deleteMembers(held, members);
  } finally {
    locks.forEach(releaseMemberLock);
  }
}

// --- tests

const member = (name: string, id = `bx_${name}`): Member => ({ name, id, type: "large", created: "" });
const lease = (id: string, members: Member[], expires: number, extra: Partial<Lease> = {}): Lease => ({
  id,
  checkout: "/w/a",
  label: "",
  members: members.map((m) => ({ name: m.name, id: m.id })),
  expires: new Date(expires).toISOString(),
  disposable: false,
  created: "",
  ...extra,
});

/** A lease is the only thing that keeps other claims off a member between an agent's commands, so whether it holds
 * must follow its expiry exactly, and a disposable member must stay out of reach until deleted, whatever its lease
 * did, since its system may have been changed outside its tree. */
Deno.test("an unexpired lease takes its members, an expired one does not, and disposable members stay taken", () => {
  const now = 1_000_000;
  const [a, b, c] = [member("a"), member("b"), member("c")];
  const leases = [lease("l1", [a], now + 1), lease("l2", [b], now)];
  const trees: Trees = { c: { id: c.id, checkout: "/w/a", disposable: true } };
  assertEquals([...takenIds(leases, trees, now)].sort(), [a.id, c.id]);
  assertEquals(leaseLive(leases[0], now), true);
  assertEquals(leaseLive(leases[1], now), false);
});

/** The duration is the agent's own estimate of the work, so a missing value is refused rather than defaulted, and the
 * cap bounds what a forgotten lease can hold. */
Deno.test("lease durations are whole minutes from 1 to the cap, with no default", () => {
  assertEquals(leaseMinutes("1"), 1);
  assertEquals(leaseMinutes(String(MAX_LEASE_MINUTES)), MAX_LEASE_MINUTES);
  for (const bad of [undefined, "0", String(MAX_LEASE_MINUTES + 1), "1.5", "soon", ""]) {
    assertThrows(() => leaseMinutes(bad), Error, "--minutes must be");
  }
  assertEquals(leaseTtlSeconds(60_000, 0), MIN_TTL_S);
  assertEquals(leaseTtlSeconds(4 * 3600_000, 0), 4 * 3600 + 1800);
});

/** The point of a warm tree is not building cold: a lease must find the member holding its own checkout's tree first,
 * and must spend an empty member before throwing away another checkout's tree or a staged archive. */
Deno.test("a lease prefers its own warm tree, then an empty member, then one holding other work", () => {
  const [a, b, c, d, e] = ["a", "b", "c", "d", "e"].map((n) => member(n));
  const trees: Trees = {
    b: { id: b.id, checkout: "/w/other", disposable: false },
    d: { id: d.id, checkout: "/w/mine", disposable: false },
    // An entry whose sandbox was replaced under the same name is no tree at all.
    e: { id: "bx_old", checkout: "/w/mine", disposable: false },
  };
  const stage: RustStage = { "/w/mine": ["a"] };
  assertEquals(leaseOrder([a, b, c, d, e], trees, stage, "/w/mine").map((m) => m.name), ["d", "c", "e", "a", "b"]);
  assertEquals(leaseOrder([a, b, c, d, e], trees, stage, "/w/mine", true).map((m) => m.name), [
    "c",
    "e",
    "a",
    "b",
    "d",
  ]);
});

/** Dropping a member from the pool is what makes it invisible to `down`, so it must happen only on proof that boat no
 * longer has it; a failed request or a state the harness does not know keeps it (and keeps claims off it). */
Deno.test("only a missing sandbox or a known end state drops a member", () => {
  const at = (state: string) => ({ record: { state } });
  assertEquals(infoVerdict("missing"), "gone");
  assertEquals(infoVerdict(at("deleted")), "gone");
  assertEquals(infoVerdict(at("stopped")), "gone");
  assertEquals(infoVerdict(at("running")), "live");
  assertEquals(infoVerdict(at("idle")), "live");
  for (const r of ["unknown" as const, at("stopping"), at("error"), at("something-new"), { record: {} }]) {
    assertEquals(infoVerdict(r), "unsure");
  }
});

/** `down` deletes everything, so it must not pull boats out from under an unexpired lease or a running command unless
 * the caller insists; an expired lease is no reason to keep paying. */
Deno.test("down is blocked by unexpired leases and busy members, not by expired leases", () => {
  const now = 1_000_000;
  const m = member("a");
  assertEquals(downBlockers([lease("l1", [m], now)], [], now), []);
  assertEquals(downBlockers([lease("l1", [m], now + 1, { label: "fix" })], ["b"], now), [
    `lease l1 (fix) until ${new Date(now + 1).toISOString()}`,
    "b is in use by a running command",
  ]);
});

/** Release deletes boats, so it must only ever delete what the releasing lease still owns: nothing for an ordinary
 * lease unless asked, nothing once an ordinary lease expired (another claim may have its members by now), and never a
 * member another unexpired lease holds. A disposable lease's members are deleted even after expiry, since no one else
 * can have been given them. */
Deno.test("release deletes only members the lease still owns", () => {
  const now = 1_000_000;
  const [a, b, c] = [member("a"), member("b"), member("c")];
  const pool = [a, b];
  const mine = lease("l1", [a, b, c], now + 1);
  const other = lease("l2", [b], now + 1);
  assertEquals(releaseDeletions(mine, [mine, other], pool, false, now), []);
  assertEquals(releaseDeletions(mine, [mine, other], pool, true, now).map((m) => m.name), ["a"]);
  const expired = { ...mine, expires: new Date(now).toISOString() };
  assertEquals(releaseDeletions(expired, [expired], pool, true, now), []);
  const disposable = { ...expired, disposable: true };
  assertEquals(releaseDeletions(disposable, [disposable], pool, false, now).map((m) => m.name), ["a", "b"]);
});

/** `trees.json` is only a hint, so anything unreadable must read as nothing recorded rather than fail every claim. */
Deno.test("an unreadable tree record reads as nothing recorded", () => {
  for (const text of [null, "", "not json", "[]", "null", '{"a": {"id": 1}}']) assertEquals(parseTrees(text), {});
  const good = { a: { id: "bx_a", checkout: "/w/a", disposable: false } };
  assertEquals(parseTrees(JSON.stringify({ ...good, b: { id: "bx_b" } })), good);
});

/** Member locks are what keep two processes off one member, so a second taker must be refused while the first holds
 * it, even inside one process (flock locks belong to the open file, not the process), and must succeed once the first
 * lets go. The lock file must survive release, since unlinking it would let two holders lock two inodes. */
Deno.test("a held member lock refuses a second taker until it is released", async () => {
  const saved = config.scratch;
  config.scratch = await Deno.makeTempDir({ prefix: "farhelm-boat-locks-" });
  try {
    const m = member("a");
    const first = await tryMemberLock(m, "first");
    if (!first) throw new Error("the first lock was refused");
    assertEquals(await tryMemberLock(m, "second"), null);
    assertEquals((await memberLockHolder(m))?.startsWith("first (pid "), true);
    releaseMemberLock(first);
    assertEquals(await memberLockHolder(m), null);
    const second = await tryMemberLock(m, "second");
    if (!second) throw new Error("the lock was not free after release");
    releaseMemberLock(second);
    Deno.statSync(memberLockPath(m));
  } finally {
    await Deno.remove(config.scratch, { recursive: true });
    config.scratch = saved;
  }
});

/** Every checkout using a pool shares its scratch and so its one stage record. Pins that a `--reuse-stage` rerun goes
 * only to members holding this checkout's staged tree, that a later run on a member takes it from whichever checkout
 * held it, that the shapes earlier versions wrote (which named no checkout, or one that may be stale) count as nothing
 * staged, and that a malformed record does too. */
Deno.test("a reused stage must be this checkout's", () => {
  let stage = restage({}, "/w/a", ["m1", "m2"]);
  stage = restage(stage, "/w/b", ["m3"]);
  assertEquals(stagedMembers(stage, "/w/a"), ["m1", "m2"]);
  assertThrows(() => stagedMembers(stage, "/w/c"), Error, "no staged tree from /w/c");
  stage = restage(stage, "/w/b", ["m2"]);
  assertEquals(stage, { "/w/a": ["m1"], "/w/b": ["m2"] });
  stage = restage(stage, null, ["m1"]);
  assertEquals(stage, { "/w/b": ["m2"] });
  assertEquals(parseRustStage(JSON.stringify(stage)), stage);
  for (const old of ['["m1"]', '{"repo":"/w/a","members":["m1"]}', '{"/w/a":"m1"}', "null", "not json"]) {
    assertEquals(parseRustStage(old), {});
  }
});

Deno.test("the default prefix is derived from the checkout's directory name", () => {
  assertEquals(defaultPrefix("/home/u/git/Farhelm_Main.2"), "farhelm-boat-farhelm-main-2-");
});

Deno.test("an exec's frames give its output and exit code, and say when the exit frame never came", () => {
  const frames = [
    '{"type":"attached"}',
    '{"type":"stdout","data":"a\\n"}',
    '{"type":"stderr","data":"b\\n"}',
    '{"type":"exit","exitCode":3}',
  ].join("\n");
  assertEquals(readFrames(frames, 3), { code: 3, out: "a\nb\n", sawExit: true });
  assertEquals(readFrames('{"type":"stdout","data":"x"}', 143), { code: 143, out: "x", sawExit: false });
  // The local client can exit 0 without an exit frame; that is still not a pass.
  assertEquals(readFrames('{"type":"stdout","data":"x"}', 0), { code: 1, out: "x", sawExit: false });
});

/** A sandbox boat created bills until deleted, so its id must reach the pool even when other output around it is not
 * JSON. Pins that each line parses on its own, that non-JSON lines (and JSON that is not a frame) are kept for the
 * error, and that nothing is dropped from the frames that did parse. */
Deno.test("boat new's frames survive output lines that are not JSON", () => {
  const out = ['{"id":"sbx-1","name":"p1"}', "warning: something", '{"event":"rea', "[1]", '{"event":"ready"}', ""];
  assertEquals(parseNewFrames(out.join("\n")), {
    frames: [{ id: "sbx-1", name: "p1" }, { event: "ready" }],
    other: ["warning: something", '{"event":"rea', "[1]"],
  });
  assertEquals(parseNewFrames(""), { frames: [], other: [] });
});

/** `down` reports against the pool it read under the lock and deleted, so a member created just before the lock is
 * still accounted for; the lock ordering itself lives in `down` and is not exercised here. Pins that a member boat still lists is reported present, a delete boat did not
 * confirm is reported even when the listing omits it, and otherwise the count is the deleted pool's. */
Deno.test("down reports what is left of the pool it deleted", () => {
  const pool = [member("p1", "id-p1"), member("p2", "id-p2")];
  assertEquals(downReport(pool, [{ name: "p1", id: "id-p1", state: "deleted" }], []), "deleted 2");
  assertEquals(
    downReport(pool, [{ name: "p2", id: "id-p2", state: "running" }, { name: "x", id: "id-x", state: "running" }], []),
    "STILL PRESENT: p2 id-p2",
  );
  assertEquals(downReport(pool, [], ["p1"]), "STILL PRESENT: p1 (unconfirmed)");
});
