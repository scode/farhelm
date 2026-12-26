#!/usr/bin/env -S deno run -A
/**
 * Runs work on a pool of boat sandboxes (https://docs.boat.dev): explicit leases for whatever an agent's bottleneck is
 * (an edit-build-test loop on a warm tree, a clippy run, a narrow test selection, a disposable experiment, the GPUI
 * app's screenshot goldens), and three fixed workloads that predate leases: hash partitions of a locally built Rust
 * nextest archive, the GPUI app's end-to-end suites against locally built binaries, and the docs website's screenshots.
 * `.agents/boat.md` says when to use which, and how; `pool.ts` holds the pool, its locks and its records.
 *
 * Why a pool rather than a sandbox per run: boat charges per sandbox start (the $20 plan includes 12 a minute, 60 an
 * hour and 200 a day; past that each costs 3-7 cents or is refused), while running time is cheap, and boat has no
 * snapshot templates to clone from, so every new sandbox pays half a minute or more of bootstrap. So sandboxes are
 * created once, bootstrapped once (`sandbox/bootstrap.sh`), and reused until `down`; every run resets the member it
 * uses (`sandbox/reset.sh`), keeping only what that run reuses (a warm `exec` tree, or a staged Rust archive).
 *
 * Subcommands (all take `--scratch <dir>`, outside the checkout, plus `--budget`, `--type` and `--prefix`):
 *   lease --minutes <m> [--count <n>] [--label <text>] [--disposable]
 *                                       hold n members for m minutes (at most 240), preferring this checkout's warm
 *                                       trees; prints the lease id
 *   renew --lease <id> --minutes <m>    move an unexpired lease's expiry to m minutes from now
 *   release --lease <id> [--delete]     end a lease; members keep their warm trees unless --delete (or disposable)
 *   exec --lease <id> --out <dir> [--member <name>] [--reset] [--untracked] -- <command...>
 *                                       sync the working copy into the member's tree and run the command there
 *   goldens --lease <id> --out <dir> [--member <name>] [--update] [--scene <pattern>]...
 *                                       the GPUI app's screenshot goldens in the member's tree, as `exec` would run
 *                                       them, with the reference pictures sent along and the pictures brought back
 *   up --count <n>                      make sure n members exist and are bootstrapped
 *   rust --shards <n> --out <dir> (--archive <file> | --reuse-stage) [-- <nextest filter>]
 *                                       hash partitions of a nextest archive over n members
 *   gui --out <dir> [--no-build] [smoke] [lifecycle]
 *                                       the GPUI app's end-to-end smoke and/or Linux lifecycle on one member
 *   docs --out <dir> [--no-build] [--only <page[/shot]>]... [--members <n>] | docs --out <dir> --build-there
 *                                       the docs website's screenshots (`scripts/docs-screenshots.sh`): the whole
 *                                       capture on one member, or the named pages spread over up to n members;
 *                                       --build-there builds on the member, for a publishable capture
 *   status | extend [--ttl <s>] | down [--force]
 *                                       list, push out deadlines, delete every member
 *
 * Sandboxes are created with --no-env (no account secrets reach them), --no-snapshots and --no-monitoring, and only
 * when `boat limits` says the start is free; a refused or paid start is reported, never retried.
 */
import $ from "jsr:@david/dax@0.50.1";
import { parseArgs } from "jsr:@std/cli@1.0.32/parse-args";
import { assertEquals, assertStringIncludes, assertThrows } from "jsr:@std/assert@1.0.19";
import {
  bexec,
  bexecOk,
  claim,
  config,
  defaultPrefix,
  deleteForRelease,
  down,
  ensureTtl,
  type ExecResult,
  forgetTrees,
  get,
  H,
  type Lease,
  leaseLive,
  leaseMinutes,
  leaseOrder,
  leaseTtlSeconds,
  lockNamed,
  markDirty,
  type Member,
  type MemberLock,
  MIN_TTL_S,
  type PoolHeld,
  pushScripts,
  put,
  readLease,
  readLeases,
  readPool,
  readRustStage,
  readTrees,
  releaseDeletions,
  releaseMemberLock,
  removeLease,
  restage,
  stagedMembers,
  status,
  tryMemberLock,
  withPoolLock,
  writeLease,
  writePool,
  writeRustStage,
  writeTrees,
} from "./pool.ts";

const HERE = import.meta.dirname!;
// The checkout whose build is tested; `--repo` overrides it for a copy of this script run from elsewhere.
let REPO = Deno.realPathSync(`${HERE}/../..`);
// The local Cargo target directory, as cargo resolves it for REPO (`targetDir`): set before anything is packed.
let TARGET = "";
// Where the sandbox runners keep their recorder evidence (`--output-root`), relative to H, and where `collect` fetches
// it from. Deliberately outside /tmp/farhelm-tmp, the recorder's default: see run-rust-shard.sh.
const RUNS_IN_HOME = "test-runs";

/** Brings back a run's summary and logs, and for a failed run the recorder's retained run directories. */
async function collect(m: Member, label: string, files: string[], r: ExecResult, out: string) {
  const dir = `${out}/${label}`;
  await $`mkdir -p ${dir}`;
  await Deno.writeTextFile(`${dir}/exec.log`, r.out.slice(-20000));
  for (const f of files) await get(m, `${H}/out/${label}/${f}`, `${dir}/${f}`);
  if (r.code !== 0 && r.sawExit) {
    await bexec(m.id, ["tar", "-czf", `${H}/out/${label}/runs.tar.gz`, "-C", H, RUNS_IN_HOME]);
    await get(m, `${H}/out/${label}/runs.tar.gz`, `${dir}/runs.tar.gz`);
  }
}

/** Forgets what the records say the given members hold, because this run is about to replace their trees. Done before
 * the reset, so no record ever names a tree that is half gone. */
async function replacingTrees(members: Member[]) {
  await withPoolLock((held) => forgetTrees(held, members.map((m) => m.name)));
}

// --- packing the tree

/** The tracked source, and a one-commit clone for the scripts that read git metadata. The tree is unpacked on the
 * sandbox at this checkout's own absolute path, since test binaries have it compiled in. `untracked` adds files git
 * does not track yet but would not ignore, for a docs capture of page modules still being written. `withMain` deepens
 * the clone down to where HEAD leaves main and records main as `origin/main` there, for a docs capture that checks the
 * app code it builds against main's (`scripts/docs-screenshots.sh`). */
async function packSource(out: string, untracked = false, withMain = false) {
  const others = untracked ? ["--others", "--exclude-standard"] : [];
  await $`git ls-files -z --cached ${others} | tar --null -czf ${out}/src.tar.gz -T -`.cwd(REPO).pipefail();
  let depth = "1";
  let main = "";
  if (withMain) {
    main = (await $`git merge-base HEAD refs/remotes/origin/main`.cwd(REPO).text()).trim();
    depth = String(Number((await $`git rev-list --count ${main + "..HEAD"}`.cwd(REPO).text()).trim()) + 1);
  }
  await $`git clone -q --depth ${depth} ${"file://" + REPO} ${out}/shallow`;
  if (withMain) await $`git -C ${out}/shallow update-ref refs/remotes/origin/main ${main}`;
  await $`tar -czf ${out}/git.tar.gz -C ${out}/shallow .git`;
  await $`rm -rf ${out}/shallow`;
}

/** The local Cargo target directory, as cargo resolves it for the checkout (`CARGO_TARGET_DIR` and Cargo config
 * included). Agent workspaces often build outside the checkout, so build output is packed from here, never assumed to
 * be `<REPO>/target`. */
async function targetDir(): Promise<string> {
  const meta = JSON.parse(await $`cargo metadata --format-version 1 --no-deps --locked`.cwd(REPO).text());
  return String(meta.target_directory).replace(/\/+$/, "");
}

/** Why `path` must not be a tree or target path on a sandbox, or null when it may be.
 *
 * The sandbox removes and recreates these paths as root (`unpack`, and reset.sh from `<H>/stage/tree`), so only plain
 * absolute paths are accepted: at least two components, each made of `[A-Za-z0-9._+-]` and none of them `.` or `..`,
 * and nothing that is, lies in or contains the sandbox account's home, which holds the stage, the scripts and the
 * outputs. The character set also means a path never needs quoting in a shell or splits across lines in
 * `<H>/stage/tree`. reset.sh applies the same rule before it removes anything. */
export function treePathProblem(path: string): string | null {
  if (!/^(\/[A-Za-z0-9._+-]+){2,}$/.test(path)) {
    return "it must be absolute, with at least two components of [A-Za-z0-9._+-] only";
  }
  if (path.split("/").some((part) => part === "." || part === "..")) return "it must not contain . or .. components";
  if (path === H || path.startsWith(`${H}/`) || `${H}/`.startsWith(`${path}/`)) {
    return `it must not be, lie in or contain ${H}`;
  }
  return null;
}

/** The path the sandbox must make a symlink to the tree's `target/`, or null when the target directory is the
 * checkout's own `target/`.
 *
 * Packs and archives always land in `<repo>/target` on the sandbox (nextest extracts an archive's target directory
 * there), but test binaries have the local target directory's absolute path compiled in (`env!("CARGO_BIN_EXE_...")`,
 * and the e2e harness finds `farhelm-fixtures` beside that `farhelm`). A target directory elsewhere therefore needs its
 * path to lead to the tree's `target/` on the sandbox. A target directory inside the checkout other than `target/`, or
 * one that contains the checkout, is refused: the symlink would land in the unpacked source, or replace the tree. So
 * is any path `treePathProblem` refuses, since the sandbox replaces it as root. */
export function targetAlias(repo: string, target: string): string | null {
  const t = target.replace(/\/+$/, "");
  if (t === `${repo}/target`) return null;
  const problem = treePathProblem(t) ??
    (`${repo}/`.startsWith(`${t}/`) || t.startsWith(`${repo}/`)
      ? `use ${repo}/target or a directory outside the checkout`
      : null);
  if (problem) throw new Error(`unsupported Cargo target directory ${target} for the checkout ${repo}: ${problem}`);
  return t;
}

/** The shell steps that make an empty tree at `repo` on the sandbox, after listing it (and the target symlink, when
 * there is one) in `<H>/stage/tree` first, before either exists, so that even a half-finished setup is removed by the
 * next reset that does not keep the stage (reset.sh). The tree's missing parents are created owned by root (install's
 * `-d`); nothing on the sandbox writes there, which is why the recorder's evidence goes to `<H>/test-runs` and not to
 * its default under /tmp/farhelm-tmp, a parent of every agent workspace.
 *
 * Both paths pass `treePathProblem` (refused here otherwise), so they hold no quote or other shell syntax; they are
 * single-quoted anyway, so the command stays correct if that rule is ever loosened by mistake. */
function freshTreeSteps(repo: string, alias: string | null): string[] {
  const problem = treePathProblem(repo);
  if (problem) throw new Error(`unsupported checkout path ${repo}: ${problem}`);
  const q = (path: string) => `'${path}'`;
  return [
    `printf '%s\\n' ${[repo, ...(alias ? [alias] : [])].map(q).join(" ")} >${H}/stage/tree`,
    `sudo -n rm -rf ${q(repo)}`,
    `sudo -n install -d -o user -g user ${q(repo)}`,
  ];
}

/** The shell command that replaces the sandbox's tree with the packs in `<H>/stage` (src, git, and the named extra
 * tars, unpacked in the tree's root), and links the local target directory's path to the tree's `target/` when the two
 * differ (`targetAlias`). Any tree an earlier run left at this path goes, whatever made it. */
export function unpackCommand(repo: string, target: string, extra: string[]): string {
  const alias = targetAlias(repo, target);
  const q = (path: string) => `'${path}'`;
  const parent = alias?.slice(0, alias.lastIndexOf("/")) ?? "";
  return [
    ...freshTreeSteps(repo, alias),
    `cd ${q(repo)}`,
    `tar -xzf ${H}/stage/src.tar.gz`,
    `tar -xzf ${H}/stage/git.tar.gz`,
    ...extra.map((f) => `tar -xzf ${H}/stage/${f}`),
    ...(alias
      ? [
        `sudo -n install -d ${q(parent)}`,
        `sudo -n rm -rf ${q(alias)}`,
        `sudo -n ln -s ${q(`${repo}/target`)} ${q(alias)}`,
      ]
      : []),
  ].join(" && ");
}

/** The shell command that makes an empty warm tree for `exec` at `repo`, marked `warm` in `<H>/stage/kind` so the next
 * `exec` from the same checkout can tell it apart from a Rust, GUI or docs tree at the same path (those runs leave no
 * kind file, since a full reset removes the whole stage). Builds there use the tree's own `target/`: nothing is shipped
 * from the local target directory, so no symlink is needed. */
export function warmTreeCommand(repo: string): string {
  return [...freshTreeSteps(repo, null), `printf 'warm\\n' >${H}/stage/kind`].join(" && ");
}

async function unpack(m: Member, extra: string[]) {
  await bexecOk(m, ["sh", "-c", unpackCommand(REPO, TARGET, extra)]);
}

/** Tar arguments that pack files from the local target directory (paths relative to it, such as
 * `debug/farhelm-fixtures`) as `target/...`, where the tree on the sandbox keeps them. Only `debug/` paths are
 * renamed, so files packed from the checkout in the same tar keep their names. */
function fromTarget(paths: string[]): string[] {
  return ["-C", TARGET, "--transform", "s,^debug/,target/debug/,S", ...paths];
}

// --- Rust runs

async function nextestDir() {
  const dir = (await $`python3 scripts/install-pinned-nextest.py`.cwd(REPO).text()).trim();
  if (!dir.startsWith(`${REPO}/`)) throw new Error(`nextest installed outside the checkout: ${dir}`);
  return dir.slice(REPO.length + 1);
}

async function packRust(nextest: string, skipPodman: boolean) {
  // One pack directory per run: concurrent Rust runs from several checkouts share the scratch. The caller removes it
  // once the run is over; a failed pack removes it here.
  const out = `${config.scratch}/rust-pack-${crypto.randomUUID()}`;
  await $`mkdir -p ${out}`;
  try {
    await packSource(out);
    // The e2e tests run the fixture binary beside `farhelm`; nextest's build-fixtures setup builds it locally, but the
    // shards drop that setup (no build there) and an archive does not contain it, so make sure it is built: after a
    // `cargo clean` nothing else has.
    await $`cargo build --locked -p farhelm-fixtures`.cwd(REPO);
    await $`tar -czf ${out}/tools.tar.gz ${nextest} ${fromTarget(["debug/farhelm-fixtures"])}`.cwd(REPO);
    // An opt-out packs an empty directory: the shard then reports the Podman image as SKIPPED.
    let payloads = `${out}/no-payloads`;
    if (skipPodman) await $`mkdir -p ${payloads}`;
    else payloads = (await $`bash scripts/build-podman-test-payloads.sh`.cwd(REPO).text()).trim();
    // Unpacked in the tree's root like the other packs, so the payloads land where the shard script points the setup.
    await $`tar -czf ${out}/payloads.tar.gz --transform ${"s,^\\./,target/podman-test-payloads/,"} -C ${payloads} .`;
  } catch (e) {
    await $`rm -rf ${out}`;
    throw e;
  }
  return out;
}

/** One shard on one member. `staged` says whether this member now holds the archive (its upload and unpack
 * succeeded), which decides whether the run may be recorded for `--reuse-stage`; a failing test does not undo it. */
async function rustShard(
  m: Member,
  pack: string | null,
  archive: string | null,
  nextest: string,
  k: number,
  n: number,
  filter: string[],
  out: string,
  skipPodman: boolean,
): Promise<{ code: number; staged: boolean }> {
  await pushScripts(m);
  await bexecOk(m, ["bash", `${H}/bin/reset.sh`, ...(pack ? [] : ["keep-stage"])]);
  if (pack && archive) {
    for (const f of ["src.tar.gz", "git.tar.gz", "tools.tar.gz", "payloads.tar.gz"]) {
      await put(m, `${pack}/${f}`, `${H}/stage/${f}`);
    }
    const t0 = Date.now();
    await put(m, archive, `${H}/stage/archive.tar.zst`);
    console.log(`shard${k} (${m.name}): archive uploaded in ${Math.round((Date.now() - t0) / 1000)} s`);
    await unpack(m, ["tools.tar.gz", "payloads.tar.gz"]);
  }
  const r = await bexec(m.id, [
    "env",
    `FARHELM_TEST_SKIP_PODMAN=${skipPodman ? "1" : "0"}`,
    "bash",
    `${H}/bin/run-rust-shard.sh`,
    REPO,
    `${H}/stage/archive.tar.zst`,
    `${nextest}/cargo-nextest`,
    String(k),
    String(n),
    ...filter,
  ]);
  await collect(m, `shard${k}`, ["summary.txt", "console.log"], r, out);
  if (!r.sawExit) await markDirty(m);
  console.log(`shard${k} (${m.name}): exit ${r.code}`);
  return { code: r.code, staged: r.sawExit };
}

async function runRust(a: Record<string, string>, filter: string[]) {
  if (a.shards === undefined) throw new Error("--shards <n> is required");
  const n = positiveInt(a.shards, 1, "--shards");
  const skipPodman = Deno.env.get("FARHELM_TEST_SKIP_PODMAN") === "1";
  const nextest = await nextestDir();
  const reuse = Boolean(a["reuse-stage"]);
  if (!reuse && !a.archive) throw new Error("--archive is required unless --reuse-stage");
  const pack = reuse ? null : await packRust(nextest, skipPodman);
  let locks: MemberLock[];
  try {
    if (reuse) {
      // A reused stage must be on the members that hold it: the ones this checkout's previous Rust run used, recorded
      // below. Each member's own record of its tree (`<H>/stage/tree`, first line) must name this checkout too, since
      // that is what the shard will run in.
      const names = stagedMembers(readRustStage(), REPO);
      if (names.length !== n) throw new Error(`the staged members (${names.join(", ")}) are not ${n}`);
      locks = await lockNamed(names, "rust --reuse-stage");
      try {
        for (const { member: m } of locks) {
          const r = await bexec(m.id, ["head", "-n1", `${H}/stage/tree`]);
          const holds = r.code === 0 && r.out.trim() ? r.out.trim() : "no recorded tree";
          if (holds !== REPO) throw new Error(`${m.name} holds ${holds}, not ${REPO}; run with --archive`);
        }
        await Promise.all(locks.map((l) => ensureTtl(l.member)));
      } catch (e) {
        locks.forEach(releaseMemberLock);
        throw e;
      }
    } else {
      locks = await claim(n, a.type ?? "large", { holder: "rust --archive" });
      await replacingTrees(locks.map((l) => l.member));
    }
  } catch (e) {
    if (pack) await $`rm -rf ${pack}`;
    throw e;
  }
  const members = locks.map((l) => l.member);
  try {
    const results = await Promise.all(
      members.map((m, i) =>
        rustShard(m, pack, a.archive ?? null, nextest, i + 1, n, filter, a.out, skipPodman).catch((e) => {
          console.log(`shard${i + 1} (${m.name}): harness error: ${e.message}`);
          return { code: 99, staged: false };
        })
      ),
    );
    // Recorded only when every member holds this archive: a set with a member that failed to stage would rerun one
    // partition against an older archive, or against none.
    if (!reuse && results.every((r) => r.staged)) {
      await withPoolLock((held) => writeRustStage(held, restage(readRustStage(), REPO, members.map((m) => m.name))));
    }
    // `staged` is false when a shard's exec ended without its exit frame: its code then says nothing about the tests.
    console.log(results.every((r) => r.code === 0 && r.staged) ? "ALL SHARDS PASSED" : "SOME SHARDS FAILED");
  } finally {
    locks.forEach(releaseMemberLock);
    if (pack) await $`rm -rf ${pack}`;
  }
}

// --- GPUI app runs

/** The binaries `scripts/gui-agent.py start` uses, built by its own `build` (so the agent feature and the bridge's
 * command line come out exactly as a local run builds them), relative to the target directory. */
const GUI_BINARIES = ["farhelm-desktop", "farhelm", "farhelm-fixtures", "gpui-agent"].map((b) => `debug/${b}`);

async function packGui(build: boolean, untracked = false, buildThere = false) {
  // One pack directory per run: concurrent docs runs from several agents must not repack over each other.
  const out = `${config.scratch}/gui-pack-${crypto.randomUUID()}`;
  await $`mkdir -p ${out}`;
  if (build) {
    const py = "import importlib.util as u, sys; s = u.spec_from_file_location('ga', sys.argv[1]); " +
      "m = u.module_from_spec(s); s.loader.exec_module(m); m.build(m.target_dir())";
    await $`python3 -c ${py} scripts/gui-agent.py`.cwd(REPO);
  }
  await packSource(out, untracked, buildThere);
  // A run that builds on the sandbox gets no binaries from here: what it builds is what it vouches for.
  if (buildThere) await $`tar -czf ${out}/bin.tar.gz --files-from /dev/null`;
  else await $`tar -czf ${out}/bin.tar.gz ${fromTarget(GUI_BINARIES)}`;
  return out;
}

/** Assign all selectors for one page together so one member owns its outputs. Each share supports one app start. */
export function spread(selections: string[], members: number): string[][] {
  const pages = new Map<string, string[]>();
  for (const selection of selections) {
    const page = selection.split("/", 1)[0];
    const group = pages.get(page) ?? [];
    group.push(selection);
    pages.set(page, group);
  }
  const lists: string[][] = Array.from({ length: Math.max(1, Math.min(members, pages.size)) }, () => []);
  [...pages.values()].forEach((page, i) => lists[i % lists.length].push(...page));
  return lists;
}

/** Discard a prior publish record before merging this run's archives. Clear PNGs owned by the accepted selectors
 * so a failed or skipped shot cannot be mistaken for a fresh one. Keep the rest of a draft's previews. */
async function clearDocsOutputs(root: string, selections: string[]) {
  await $`mkdir -p ${root}`;
  await $`rm -f ${root}/capture.json`;
  for (const selection of selections.length ? selections : [""]) {
    const path = `${root}/${selection}`;
    if (selection.includes("/")) await $`rm -f ${path}.png`;
    else if ((await $`test -d ${path}`.noThrow()).code === 0) {
      await $`find ${path} -type f -name "*.png" -delete`;
    }
  }
}

/** Claims up to `n` free members, settling for fewer (at least one) when the rest of the budget is busy: a docs run with
 * several pages runs them on whatever members it can get rather than failing. */
async function claimUpTo(n: number, type: string, holder: string): Promise<MemberLock[]> {
  for (let k = n; k > 1; k--) {
    try {
      return await claim(k, type, { holder });
    } catch { /* fewer */ }
  }
  return await claim(1, type, { holder });
}

/** Each member captures its entire share with one staged app. Logs identify the share by its first page, or "all"
 * for a full capture. The common shots tree can merge archives because a page belongs to exactly one share. */
async function docsOnMember(
  m: Member,
  pack: string,
  selections: string[],
  out: string,
  mode: string,
): Promise<boolean> {
  await pushScripts(m);
  await replacingTrees([m]);
  await bexecOk(m, ["bash", `${H}/bin/reset.sh`]);
  for (const f of ["src.tar.gz", "git.tar.gz", "bin.tar.gz"]) await put(m, `${pack}/${f}`, `${H}/stage/${f}`);
  await unpack(m, ["bin.tar.gz"]);
  const r = await bexec(m.id, ["bash", `${H}/bin/run-docs.sh`, REPO, mode, ...selections]);
  const dir = `${out}/docs/${selections[0]?.split("/", 1)[0] ?? "all"}`;
  await $`rm -rf ${dir}`;
  await $`mkdir -p ${dir} ${out}/docs/shots`;
  await Deno.writeTextFile(`${dir}/exec.log`, r.out.slice(-20000));
  for (const f of ["summary.txt", "docs.log", "shots.tar.gz"]) await get(m, `${H}/out/docs/${f}`, `${dir}/${f}`);
  const extracted = (await $`tar -xzf ${dir}/shots.tar.gz -C ${out}/docs/shots`.noThrow()).code === 0;
  const outcome = r.code !== 0 ? `FAILED (exit ${r.code})` : extracted ? "captured" : "FAILED to collect screenshots";
  console.log(
    `${m.name} ${selections.join(", ") || "all pages"}: ${outcome}`,
  );
  console.log(r.out.trim().split("\n").slice(-12).join("\n"));
  if (!r.sawExit) {
    await markDirty(m);
    return false;
  }
  return r.code === 0 && extracted;
}

/** A count from the command line: a positive safe integer, or `fallback` when the flag is absent. Anything else is
 * refused before it is used: `Number` turns a typo into NaN, and NaN passes a `<` guard such as the pool's budget. */
function positiveInt(value: string | undefined, fallback: number, flag: string): number {
  const n = Number(value ?? fallback);
  if (!Number.isSafeInteger(n) || n < 1) throw new Error(`${flag} must be a positive integer`);
  return n;
}

/** A malformed limit must fail while the previous capture and previews are still intact. */
function docsMemberLimit(value: string | undefined): number {
  return Math.min(positiveInt(value, config.budget, "--members"), config.budget);
}

/** The docs screenshots on the pool: a full capture on one member, or selected pages and shots spread over up to
 * `--members` members (default: one per selected page, within the budget). The PNGs come back into
 * `<out>/docs/shots/<page>/<shot>.png`. A run from shipped binaries is never
 * publishable, since `scripts/docs-screenshots.sh` writes its record only when it built the binaries itself; so
 * `--build-there` (whole capture only) ships no binaries and has the member build them from the shipped source, with
 * main recorded beside it for the capture's check that the app code is main's. Its record comes back as
 * `<out>/docs/shots/capture.json`, ready to publish. */
async function runDocs(a: Record<string, string>, selections: string[]) {
  const want = spread(selections, docsMemberLimit(a.members)).length;
  const buildThere = Boolean(a["build-there"]);
  if (buildThere && (selections.length || a["no-build"])) {
    throw new Error("--build-there takes neither --only nor --no-build");
  }
  if (selections.length) {
    const flags = selections.flatMap((name) => ["--only", name]);
    await $`python3 -B ${REPO}/scripts/docs_shots.py --check-selection ${flags}`;
  }
  await clearDocsOutputs(`${a.out}/docs/shots`, selections);
  const pack = await packGui(!a["no-build"] && !buildThere, true, buildThere);
  let locks: MemberLock[] = [];
  try {
    locks = await claimUpTo(want, a.type ?? "large", "docs");
    const shares = spread(selections, locks.length);
    const mode = buildThere ? "build" : "shipped";
    // A failed transfer must leave the other members their locks and source until their captures finish.
    const results = await Promise.allSettled(
      shares.map((share, i) => docsOnMember(locks[i].member, pack, share, a.out, mode)),
    );
    for (const [i, result] of results.entries()) {
      if (result.status === "rejected") console.error(`${locks[i].member.name}: ${result.reason}`);
    }
    const ok = results.every((result) => result.status === "fulfilled" && result.value);
    console.log(ok ? `DOCS SHOTS CAPTURED into ${a.out}/docs/shots` : "DOCS SHOTS FAILED (see the lines above)");
    if (!ok) Deno.exitCode = 1;
  } finally {
    locks.forEach(releaseMemberLock);
    await $`rm -rf ${pack}`;
  }
}

async function runGui(a: Record<string, string>, suites: string[]) {
  const chosen = suites.length ? suites : ["smoke", "lifecycle"];
  const pack = await packGui(!a["no-build"]);
  let lock: MemberLock | undefined;
  try {
    [lock] = await claim(1, a.type ?? "large", { holder: "gui" });
    const m = lock.member;
    await pushScripts(m);
    // The GUI tree replaces whatever this member held.
    await replacingTrees([m]);
    await bexecOk(m, ["bash", `${H}/bin/reset.sh`]);
    for (const f of ["src.tar.gz", "git.tar.gz", "bin.tar.gz"]) await put(m, `${pack}/${f}`, `${H}/stage/${f}`);
    await unpack(m, ["bin.tar.gz"]);
    const r = await bexec(m.id, ["bash", `${H}/bin/run-gui.sh`, REPO, ...chosen]);
    await collect(m, "gui", ["summary.txt", ...chosen.map((s) => `${s}.log`)], r, a.out);
    if (!r.sawExit) await markDirty(m);
    console.log(r.out.trim().split("\n").slice(-30).join("\n"));
    console.log(r.code === 0 ? "GUI SUITES PASSED" : `GUI SUITES FAILED (exit ${r.code})`);
  } finally {
    if (lock) releaseMemberLock(lock);
    await $`rm -rf ${pack}`;
  }
}

// --- leases

/** `lease`: holds members for the agent's own estimate of the work, preferring the ones that already hold this
 * checkout's warm tree. The lease file is written only once every member is bootstrapped and its deadline pushed past
 * the expiry, and before the member locks are let go, so a failed `lease` leaves no lease behind and a successful one
 * never has a moment where its members are free. */
async function runLease(a: Record<string, string>) {
  const minutes = leaseMinutes(a.minutes);
  const count = positiveInt(a.count, 1, "--count");
  const problem = treePathProblem(REPO);
  if (problem) throw new Error(`unsupported checkout path ${REPO}: ${problem}`);
  const id = crypto.randomUUID();
  const label = a.label ?? "";
  const locks = await claim(count, a.type ?? "large", {
    holder: `lease ${id}${label ? ` "${label}"` : ""}`,
    order: (candidates, trees, stage) => leaseOrder(candidates, trees, stage, REPO, Boolean(a.disposable)),
  });
  try {
    const expires = Date.now() + minutes * 60_000;
    await Promise.all(locks.map((l) => ensureTtl(l.member, leaseTtlSeconds(expires, Date.now()))));
    const disposable = Boolean(a.disposable);
    const lease: Lease = {
      id,
      checkout: REPO,
      label,
      members: locks.map((l) => ({ name: l.member.name, id: l.member.id })),
      expires: new Date(expires).toISOString(),
      disposable,
      created: new Date().toISOString(),
    };
    await withPoolLock((held) => {
      writeLease(held, lease);
      if (disposable) {
        const trees = readTrees();
        for (const { member: m } of locks) trees[m.name] = { id: m.id, checkout: REPO, disposable: true };
        writeTrees(held, trees);
      }
    });
    const trees = readTrees();
    console.log(`lease ${id} expires ${lease.expires}${disposable ? " (disposable)" : ""}`);
    for (const { member: m } of locks) {
      const entry = trees[m.name]?.id === m.id && !trees[m.name].disposable ? trees[m.name] : null;
      console.log(`member ${m.name} ${m.id} ${entry?.checkout === REPO ? "warm tree of this checkout" : "cold"}`);
    }
  } finally {
    locks.forEach(releaseMemberLock);
  }
}

/** The lease after renewing it for `minutes` from `now`. Only while unexpired: an expired lease's members may already be
 * someone else's, so the agent takes a new lease instead, which prefers the members still holding its warm tree. */
export function renewedLease(lease: Lease, minutes: number, now: number): Lease {
  if (!leaseLive(lease, now)) {
    throw new Error(`lease ${lease.id} has expired; take a new lease (it prefers the members holding your warm tree)`);
  }
  return { ...lease, expires: new Date(now + minutes * 60_000).toISOString() };
}

/** The members a renewal pushes deadlines for: the lease's members still in the pool and not dirty (a dirty one is
 * waiting to be deleted). A lease with none left has nothing to renew, so that is refused rather than reported as a
 * renewal. */
function renewMembers(lease: Lease, pool: Member[]): Member[] {
  const ids = new Set(lease.members.map((m) => m.id));
  const usable = pool.filter((m) => ids.has(m.id) && !m.dirty);
  if (!usable.length) throw new Error(`lease ${lease.id} has no usable member left; take a new lease`);
  return usable;
}

/** `renew`: see `renewedLease`; also pushes the members' hard deadlines past the new expiry. The lease file is written
 * only after the deadlines are pushed, as `lease` does, so it never promises members past a deadline boat may stop
 * them at. That happens without the pool lock, so `writeRenewal` looks again before it writes. A renew that fails part
 * way (a member deleted meanwhile, say) leaves the lease at its old expiry, and running it again is safe; deadlines it
 * already pushed stay pushed. */
async function runRenew(a: Record<string, string>) {
  const minutes = leaseMinutes(a.minutes);
  const { renewed, members } = await withPoolLock(() => {
    const found = readLease(a.lease ?? "");
    if (!found) throw new Error(`no lease ${a.lease}`);
    const renewed = renewedLease(found, minutes, Date.now());
    return { renewed, members: renewMembers(renewed, readPool()) };
  });
  const ttl = leaseTtlSeconds(Date.parse(renewed.expires), Date.now());
  await Promise.all(members.map((m) => ensureTtl(m, ttl)));
  const lease = await withPoolLock((held) => writeRenewal(held, renewed, minutes));
  console.log(`lease ${lease.id} expires ${lease.expires}`);
}

/** Writes the lease `renewed` once its members' deadlines are pushed, against the records as they are now. Pushing
 * happened without the pool lock, so the lease may have been released or expired since, and its members may all have
 * been deleted or marked dirty. Each of those is refused with the lease file untouched: a renewal that went through
 * would promise the agent a machine that is gone. */
function writeRenewal(held: PoolHeld, renewed: Lease, minutes: number): Lease {
  const current = readLease(renewed.id);
  if (!current) throw new Error(`lease ${renewed.id} was released while it was being renewed`);
  const lease = renewedLease(current, minutes, Date.now());
  // Called for its refusal alone; the deadlines are already pushed.
  renewMembers(current, readPool());
  // The expiry the deadlines were pushed for, unless another renewal meanwhile set a later one.
  lease.expires = Date.parse(current.expires) > Date.parse(renewed.expires) ? current.expires : renewed.expires;
  writeLease(held, lease);
  return lease;
}

/** What `release` prints: the members it deleted, leaving out any whose delete boat did not confirm (those stay in the
 * pool, dirty, and the caller reports them), and, when `--delete` deleted nothing, the actual reason. */
function releaseReport(lease: Lease, doomed: Member[], stuck: string[], del: boolean, now: number): string[] {
  const deleted = doomed.filter((m) => !stuck.includes(m.name)).map((m) => m.name);
  const lines = [`released ${lease.id}${deleted.length ? `; deleted ${deleted.join(", ")}` : ""}`];
  if (del && !doomed.length && !lease.disposable) {
    const expired = "the lease had expired, so its members may be another run's by now (`down` deletes the pool)";
    const held = "none of its members is still in the pool without another unexpired lease holding it";
    lines.push(`nothing deleted: ${leaseLive(lease, now) ? held : expired}`);
  }
  return lines;
}

/** `release`: ends a lease. Members keep their trees for a later lease from the same checkout unless `--delete` asks
 * for them to be deleted now; a disposable lease's members are always deleted. */
async function runRelease(a: Record<string, string>) {
  const stuck = await withPoolLock(async (held) => {
    const lease = readLease(a.lease ?? "");
    if (!lease) throw new Error(`no lease ${a.lease}`);
    const now = Date.now();
    const doomed = releaseDeletions(lease, readLeases(), readPool(), Boolean(a.delete), now);
    const stuck = doomed.length ? await deleteForRelease(held, doomed) : [];
    removeLease(held, lease.id);
    for (const line of releaseReport(lease, doomed, stuck, Boolean(a.delete), now)) console.log(line);
    return stuck;
  });
  if (stuck.length) throw new Error(`boat did not confirm deleting ${stuck.join(", ")}; they stay in the pool, dirty`);
}

// --- exec

/** The working copy as `exec` ships it: the files `jj file list -r @` names in a jj checkout (jj has already snapshotted
 * every file it does not ignore, new ones included up to its `snapshot.max-new-file-size`, 1 MiB by default), or the
 * files git tracks that exist on disk (a tracked file deleted without `git rm` is not shipped), plus with `untracked`
 * the ones it would not ignore. The source id names what was shipped, as `scripts/test-worker/test-worker.sh` composes
 * it. */
async function packWorkingCopy(untracked: boolean): Promise<{ dir: string; source: string }> {
  const dir = `${config.scratch}/exec-pack-${crypto.randomUUID()}`;
  await $`mkdir -p ${dir}`;
  try {
    let files: string[];
    let source: string;
    if (await $.path(`${REPO}/.jj`).exists()) {
      if (untracked) {
        throw new Error("--untracked is for git checkouts: jj already ships every file it does not ignore");
      }
      files = (await $`jj file list -r @`.cwd(REPO).text()).split("\n").filter(Boolean);
      source = (await $`jj log -r @ --no-graph -T commit_id`.cwd(REPO).text()).trim();
    } else {
      const others = untracked ? ["--others", "--exclude-standard"] : [];
      const listed = (await $`git ls-files -z --cached ${others}`.cwd(REPO).text()).split("\0").filter(Boolean);
      files = [];
      for (const f of listed) if (await $.path(`${REPO}/${f}`).exists()) files.push(f);
      source = `${(await $`git rev-parse HEAD`.cwd(REPO).text()).trim()}-plus-working-tree`;
    }
    await Deno.writeTextFile(`${dir}/files`, files.join("\0") + "\0");
    await $`tar --null -czf ${dir}/src.tar.gz -T ${dir}/files`.cwd(REPO);
    return { dir, source };
  } catch (e) {
    await $`rm -rf ${dir}`;
    throw e;
  }
}

/** The member `exec` runs on and its lease, checked under the pool lock: the lease exists, is unexpired, belongs to
 * `repo` (a tree belongs to one checkout), and still lists a member the pool has. */
function execTarget(
  leaseId: string,
  wanted: string | undefined,
  repo: string,
  now: number,
): { lease: Lease; member: Member } {
  const lease = readLease(leaseId);
  if (!lease) throw new Error(`no lease ${leaseId}`);
  if (!leaseLive(lease, now)) throw new Error(`lease ${lease.id} has expired; take a new lease`);
  if (lease.checkout !== repo) {
    throw new Error(
      `lease ${lease.id} belongs to ${lease.checkout}, not ${repo}: take a lease of your own from the same scratch`,
    );
  }
  const ids = new Set(lease.members.map((m) => m.id));
  const members = readPool().filter((m) => ids.has(m.id) && !m.dirty);
  const member = wanted ? members.find((m) => m.name === wanted) : members.length === 1 ? members[0] : undefined;
  if (!member) {
    throw new Error(
      wanted
        ? `lease ${lease.id} holds no usable member ${wanted} (it holds ${members.map((m) => m.name).join(", ")})`
        : `lease ${lease.id} holds ${members.length} usable members; name one with --member`,
    );
  }
  return { lease, member };
}

/** Extra steps for a command that needs more than the working copy: `before` runs once the tree matches the working copy,
 * `after` once the command has exited and its logs are back. Both run while the member is still locked, so nothing else
 * can touch the tree meanwhile. */
type ExecSteps = { before?: (m: Member) => Promise<void>; after?: (m: Member) => Promise<void> };

/** `exec`: syncs the working copy into a leased member's tree and runs one command there, bringing back its summary,
 * console log and, when it failed, the recorder's retained runs. The tree and its `target/` stay for the next `exec`
 * from this checkout, so builds there are incremental. Exits with the command's status. `steps` is how `goldens` adds
 * its pictures to an otherwise ordinary exec. */
async function runExec(a: Record<string, string>, cmd: string[], steps: ExecSteps = {}) {
  if (!cmd.length) throw new Error("exec needs a command after --");
  if (!a.lease) throw new Error("--lease <id> is required");
  const out = a.out;
  if ((await $.path(out).exists()) && [...Deno.readDirSync(out)].length) {
    throw new Error(`${out} is not empty: give every exec an evidence directory of its own`);
  }
  // The lease check and the member lock in one pool-locked step: a release or `down` cannot slip in between, and the
  // lock is taken where claims and `status` take and probe theirs.
  const { lease, lock } = await withPoolLock(async () => {
    const { lease, member } = execTarget(a.lease, a.member, REPO, Date.now());
    const lock = await tryMemberLock(member, `exec on lease ${a.lease}: ${cmd.join(" ").slice(0, 80)}`);
    if (!lock) throw new Error(`${member.name} is running another command; wait for it, or use another member`);
    return { lease, lock };
  });
  const m = lock.member;
  let pack: string | undefined;
  try {
    await ensureTtl(m);
    await pushScripts(m);
    const packed = await packWorkingCopy(Boolean(a.untracked));
    pack = packed.dir;
    const kept = await bexec(m.id, ["sh", "-c", `head -n1 ${H}/stage/tree; cat ${H}/stage/kind`]);
    const warm = !a.reset && kept.code === 0 && kept.out.trim() === `${REPO}\nwarm`;
    await withPoolLock((held) => {
      forgetTrees(held, [m.name]);
      const trees = readTrees();
      trees[m.name] = { id: m.id, checkout: REPO, disposable: lease.disposable };
      writeTrees(held, trees);
    });
    if (warm) {
      await bexecOk(m, ["bash", `${H}/bin/reset.sh`, "keep-stage"]);
    } else {
      await bexecOk(m, ["bash", `${H}/bin/reset.sh`]);
      await bexecOk(m, ["sh", "-c", warmTreeCommand(REPO)]);
    }
    console.log(`${m.name}: ${warm ? "warm tree kept" : "fresh tree"}; syncing ${packed.source}`);
    await put(m, `${pack}/src.tar.gz`, `${H}/stage/src.tar.gz`);
    // Both run inside `farhelm-*` scopes (in-scope.sh), so a run whose local side died is stopped, whole, by the next
    // reset's sweep of those units before anything else touches the tree.
    const unit = `farhelm-exec-${crypto.randomUUID()}`;
    await bexecOk(m, [
      "bash",
      `${H}/bin/in-scope.sh`,
      `${unit}-sync`,
      "bash",
      `${H}/bin/sync-tree.sh`,
      `${H}/stage`,
      REPO,
      packed.source,
    ]);
    await steps.before?.(m);
    const r = await bexec(m.id, ["bash", `${H}/bin/in-scope.sh`, unit, "bash", `${H}/bin/run-exec.sh`, REPO, ...cmd]);
    await $`mkdir -p ${out}`;
    await Deno.writeTextFile(`${out}/exec.log`, r.out.slice(-20000));
    const wanted = ["summary.txt", "console.log"];
    for (const f of wanted) await get(m, `${H}/out/exec/${f}`, `${out}/${f}`);
    if (r.code !== 0 && r.sawExit) {
      await bexec(m.id, [
        "sh",
        "-c",
        `test -d ${H}/${RUNS_IN_HOME} && tar -czf ${H}/out/exec/runs.tar.gz -C ${H} ${RUNS_IN_HOME}`,
      ]);
      await get(m, `${H}/out/exec/runs.tar.gz`, `${out}/runs.tar.gz`);
    }
    const missing = [];
    for (const f of wanted) if (!(await $.path(`${out}/${f}`).exists())) missing.push(f);
    if (!r.sawExit) await markDirty(m);
    console.log(r.out.trim().split("\n").slice(-40).join("\n"));
    if (missing.length) console.log(`could not copy back ${missing.join(", ")}; see ${out}/exec.log`);
    console.log(`${m.name}: exit ${r.code}; evidence in ${out}`);
    Deno.exitCode = r.code;
    // Last, so that a step that throws hides neither the command's output nor where its evidence is.
    if (r.sawExit) await steps.after?.(m);
  } finally {
    releaseMemberLock(lock);
    if (pack) await $`rm -rf ${pack}`;
  }
}

// --- the GPUI app's goldens

const GOLDENS_MANIFEST = "crates/gui/farhelm-gui/tests/goldens.txt";
/** Where a member keeps the reference pictures (`refs/`) and the manifest they belong to (`goldens.txt`). In the stage,
 * not in the tree's `target/`: a warm reset keeps the stage, so a rerun against the same manifest sends nothing, and the
 * disk guard, which clears `target/` between the upload and the run when space is short, never looks there. */
const GOLDENS_STAGE = `${H}/stage/goldens`;

/** The command that renders the goldens on a member: the ordinary runner through the recorder, comparing with the
 * pictures in `references` instead of fetching them, which a sandbox has no credentials for. Asks for one renderer per
 * CPU of the largest size (the runner caps it at what the member has), since a member runs nothing else meanwhile. */
export function goldensCommand(references: string, update: boolean, scenes: string[]): string[] {
  return [
    "env",
    `FARHELM_GOLDENS_DIR=${references}`,
    ..."python3 scripts/record-test-run.py --kind development --selection".split(" "),
    scenes.length ? `GPUI app goldens: ${scenes.join(" ")}` : "GPUI app goldens",
    "--concurrency",
    "one renderer process per CPU",
    ..."--keep-farhelm-env FARHELM_GOLDENS_DIR -- python3 scripts/check-gui-goldens.py --jobs 16".split(" "),
    ...(update ? ["--update"] : []),
    ...scenes.flatMap((scene) => ["--scene", scene]),
  ];
}

/** Makes sure the member holds the pictures that the manifest in its tree names, fetching them here (a sandbox has no
 * credentials for that) and sending them only when the manifest is not the one the member's pictures belong to. Works
 * from the manifest that was synced, not the local file, which may have been edited since. The member's copy of the
 * manifest is written last, so an interrupted upload is never taken for a complete one. */
async function sendGoldens(m: Member) {
  const manifest = `${REPO}/${GOLDENS_MANIFEST}`;
  const same = await bexec(m.id, ["cmp", "-s", manifest, `${GOLDENS_STAGE}/goldens.txt`]);
  if (!same.sawExit) {
    await markDirty(m);
    throw new Error(`${m.name}: lost the connection before the reference pictures were sent; lease again`);
  }
  if (same.code === 0) return;
  const dir = `${config.scratch}/goldens-${crypto.randomUUID()}`;
  await $`mkdir -p ${dir}`;
  try {
    await get(m, manifest, `${dir}/goldens.txt`);
    await $`python3 scripts/gui-goldens.py fetch --manifest ${dir}/goldens.txt --dir ${dir}/refs`.cwd(REPO);
    await $`tar -cf ${dir}/refs.tar -C ${dir} refs`;
    console.log(`${m.name}: sending the reference pictures`);
    await bexecOk(m, ["sh", "-c", `rm -rf ${GOLDENS_STAGE} && mkdir -p ${GOLDENS_STAGE}`]);
    await put(m, `${dir}/refs.tar`, `${GOLDENS_STAGE}/refs.tar`);
    const unpack = `cd ${GOLDENS_STAGE} && tar -xf refs.tar && rm refs.tar && cp ${manifest} goldens.txt`;
    await bexecOk(m, ["sh", "-c", unpack]);
  } finally {
    await $`rm -rf ${dir}`;
  }
}

/** Brings back what the run left under the tree's `target/gui-goldens/` (the changes page and the differing captures of a
 * comparison, or an update's captures) to `<out>/gui-goldens`. Throws when any step fails: a command whose pictures are
 * missing must not look complete, whatever the comparison said. */
async function fetchGoldens(m: Member, out: string) {
  const tar = `${H}/out/exec/gui-goldens.tar`;
  const pack = `mkdir -p ${REPO}/target/gui-goldens && tar -cf ${tar} -C ${REPO}/target gui-goldens`;
  await bexecOk(m, ["sh", "-c", pack]);
  await get(m, tar, `${out}/gui-goldens.tar`);
  const unpacked = await $`tar -xf ${out}/gui-goldens.tar -C ${out}`.noThrow().quiet();
  await $`rm -f ${out}/gui-goldens.tar`;
  if (unpacked.code !== 0) throw new Error(`could not copy the golden pictures back from ${m.name}; run it again`);
}

/** The note about a member's software renderer when it is not known to be this machine's version, or null when the two
 * are equal. Pixels are only comparable between equal rasterizers, so a boat image that moved ahead shows up as
 * differences no change explains, and publishing from it would replace every reference with another rasterizer's. A
 * machine with no Mesa package (a Mac) cannot tell, and says that rather than staying silent. It is no reason to refuse:
 * the comparison itself says whether the versions draw alike. */
export function rendererNote(here: string, there: string): string | null {
  const [local, boat] = [here.trim(), there.trim()];
  if (!local) {
    return `NOTE: Mesa is ${boat} on the boat, and this machine has none to compare it with. Before publishing captures ` +
      "from there, check that a full comparison shows no differences in scenes the change does not touch";
  }
  if (local === boat) return null;
  return `NOTE: Mesa is ${boat} on the boat and ${local} here; unexplained differences in scenes the change does not ` +
    "touch may come from that. Do not publish captures from this run";
}

/** What to tell the caller about the pictures in `pictures` (absolute). The runner on the boat ends by naming its own
 * paths and a bare `gui-goldens.py publish`. The boat's tree is at this checkout's path, so here those name an older
 * local run's pictures, which publish would accept if the manifest has not changed since: say what to use instead.
 * `publishable` is for a full update that passed and was not drawn by a renderer known to differ. */
export function picturesAdvice(pictures: string, page: boolean, publishable: boolean): string[] {
  return [
    `golden pictures: ${pictures}`,
    "Paths and the publish command printed above are the boat's. Here they would name an older local run's pictures.",
    ...(page ? [`golden changes page here: ${pictures}/changes/index.html`] : []),
    ...(publishable
      ? [`publish these captures with: python3 scripts/gui-goldens.py publish --captures ${pictures}/captures`]
      : []),
  ];
}

/** `goldens`: the GPUI app's goldens on a leased member. Built on `exec`, so the renderer comes out of the same
 * `target/` as the member's other `farhelm-gui` builds, and the sandbox gets pictures but never the credentials that
 * fetch them. */
async function runGoldens(a: Record<string, string>, scenes: string[]) {
  const mesa = ["dpkg-query", "-W", "-f=${Version}", "mesa-vulkan-drivers"];
  const command = goldensCommand(`${GOLDENS_STAGE}/refs`, Boolean(a.update), scenes);
  let here = "";
  let there = "";
  await runExec(a, command, {
    before: async (m) => {
      await sendGoldens(m);
      // Only this run's pictures may come back, and the warm tree still holds the last run's.
      await bexecOk(m, ["rm", "-rf", `${REPO}/target/gui-goldens`]);
      const local = await $`${mesa}`.noThrow().stdout("piped").stderr("null");
      if (local.code === 0) here = local.stdout.trim();
      there = (await bexecOk(m, mesa)).trim();
    },
    after: async (m) => {
      // Before the copy, which can throw: the note may be what explains the differences just printed.
      const note = rendererNote(here, there);
      if (note) console.log(note);
      await fetchGoldens(m, a.out);
      const pictures = `${await Deno.realPath(a.out)}/gui-goldens`;
      const page = await $.path(`${pictures}/changes/index.html`).exists();
      const publishable = Boolean(a.update) && !scenes.length && Deno.exitCode === 0 && (!here || here === there);
      console.log(picturesAdvice(pictures, page, publishable).join("\n"));
    },
  });
}

// --- the command line

if (import.meta.main) {
  const args = parseArgs(Deno.args, {
    string: [
      "scratch",
      "count",
      "type",
      "shards",
      "out",
      "archive",
      "ttl",
      "repo",
      "prefix",
      "budget",
      "members",
      "minutes",
      "label",
      "lease",
      "member",
    ],
    collect: ["only", "scene"],
    boolean: [
      "reuse-stage",
      "no-build",
      "build-there",
      "disposable",
      "delete",
      "force",
      "reset",
      "untracked",
      "update",
    ],
    "--": true,
  });
  const [cmd, ...rest] = args._.map(String);
  const a = args as unknown as Record<string, string>;
  if (!a.scratch) throw new Error("--scratch <dir> is required");
  config.scratch = a.scratch;
  if (a.repo) REPO = Deno.realPathSync(a.repo);
  config.prefix = a.prefix ?? defaultPrefix(REPO);
  if (a.budget !== undefined) config.budget = positiveInt(a.budget, config.budget, "--budget");
  await $`mkdir -p ${config.scratch}`;
  const tail = (args["--"] ?? []).map(String);
  if (["rust", "gui", "docs", "exec", "goldens"].includes(cmd) && !a.out) throw new Error("--out <dir> is required");
  if (cmd === "rust" || cmd === "gui" || cmd === "docs") {
    // Refuse a checkout or target path the sandbox could not safely replace before anything is built or packed.
    const problem = treePathProblem(REPO);
    if (problem) throw new Error(`unsupported checkout path ${REPO}: ${problem}`);
    TARGET = await targetDir();
    targetAlias(REPO, TARGET);
  }
  if (cmd === "up") {
    const locks = await claim(positiveInt(a.count, 1, "--count"), a.type ?? "large", { holder: "up" });
    locks.forEach(releaseMemberLock);
    await status();
  } else if (cmd === "lease") await runLease(a);
  else if (cmd === "renew") await runRenew(a);
  else if (cmd === "release") await runRelease(a);
  else if (cmd === "exec") await runExec(a, tail);
  else if (cmd === "goldens") await runGoldens(a, (args.scene ?? []).map(String));
  else if (cmd === "rust") await runRust(a, tail);
  else if (cmd === "gui") await runGui(a, rest);
  else if (cmd === "docs") await runDocs(a, (args.only ?? []).map(String));
  else if (cmd === "status") await status();
  else if (cmd === "extend") {
    // A dirty member is waiting to be deleted; extending it would only keep it billing longer.
    for (const m of readPool().filter((m) => !m.dirty)) {
      await $`boat extend ${m.id} --ttl ${a.ttl ?? String(MIN_TTL_S)}`.quiet();
    }
    await status();
  } else if (cmd === "down") await down(Boolean(a.force));
  else {
    throw new Error(
      "usage: boat-tests.ts lease|renew|release|exec|goldens|up|rust|gui|docs|status|extend|down --scratch <dir> ... (see the header)",
    );
  }
}

// --- tests

/** Shards consume staged payloads through nextest's scoped setup environment and cannot run Cargo. Exercise the shard
 * runner's actual config rewrite against the repository's configuration: it must drop the fixture builder and keep
 * Podman's setup, the setup-scripts opt-in and the long test's budget. Operates on local temporary files only. */
Deno.test("the shard config removes only the local fixture builder and keeps the scoped Podman setup", async () => {
  const worker = await Deno.readTextFile(`${HERE}/sandbox/run-rust-shard.sh`);
  const rewrite = worker.match(/<<'PY'[^\n]*\n([\s\S]*?)\nPY\n/)?.[1];
  if (!rewrite) throw new Error("the shard runner's config rewrite was not found");
  const scratch = await Deno.makeTempDir({ prefix: "farhelm-boat-config-" });
  try {
    const input = `${scratch}/nextest.toml`;
    const output = `${scratch}/archive.toml`;
    await Deno.writeTextFile(input, await Deno.readTextFile(`${REPO}/.config/nextest.toml`));
    await $`python3 -c ${rewrite} ${input} ${output}`;
    const retained = await Deno.readTextFile(output);
    for (
      const required of [
        "[scripts.setup.podman-payloads]",
        'setup = "podman-payloads"',
        'experimental = ["setup-scripts"]',
        "test(/^podman_environments::/)",
        "terminate-after = 40",
        // The shard's only way to see a passing test's runtime SKIPPED line.
        "store-success-output = true",
      ]
    ) {
      if (!retained.includes(required)) throw new Error(`shard configuration lost ${required}`);
    }
    if (retained.includes("[scripts.setup.build-fixtures]") || retained.includes('setup = "build-fixtures"')) {
      throw new Error("the shard would still try to build fixtures with Cargo");
    }
    await $`python3 -c 'import sys,tomllib; tomllib.load(open(sys.argv[1], "rb"))' ${output}`;
  } finally {
    await Deno.remove(scratch, { recursive: true });
  }
});

/** The warm tree's whole value rests on what a sync keeps and what it replaces, and a mistake either way is silent: a
 * build against a stale file that the working copy no longer has, or a cold build because build output or file times
 * were lost. Runs the real `sync-tree.sh` against temporary directories (rsync and git are local tools here too) and
 * pins: a file missing from the new pack is deleted, including one a previous sync's staging still held; a changed file
 * gets a time newer than any earlier build (never the local file's own, possibly older, time), while an unchanged one
 * keeps its time; build output under `target/`, `node_modules/` and `.ci-nextest/` survives; and the tree ends as a
 * one-commit git repository naming the source id and holding exactly the shipped files, a tracked file a nested
 * `.gitignore` names included, and no build output. */
Deno.test("a sync mirrors the pack into the tree and keeps build output and unchanged file times", async () => {
  const root = await Deno.makeTempDir({ prefix: "farhelm-boat-sync-" });
  try {
    const [checkout, stage, tree] = [`${root}/checkout`, `${root}/stage`, `${root}/tree`];
    for (const d of [checkout, `${stage}/src`, `${tree}/target`, `${tree}/node_modules`, `${tree}/.ci-nextest`]) {
      await Deno.mkdir(d, { recursive: true });
    }
    const old = new Date("2026-01-01T00:00:00Z");
    // The tree as an earlier sync and build left it.
    for (const [path, text] of [["same.txt", "same"], ["changed.txt", "before"], ["removed.txt", "gone"]]) {
      await Deno.writeTextFile(`${tree}/${path}`, text);
      await Deno.utime(`${tree}/${path}`, old, old);
    }
    for (const kept of ["target/out.rlib", "node_modules/m.js", ".ci-nextest/cargo-nextest"]) {
      await Deno.writeTextFile(`${tree}/${kept}`, "build output");
    }
    // A stale file in the previous staging directory must not reach the tree.
    await Deno.writeTextFile(`${stage}/src/removed.txt`, "stale");
    // The new working copy: `changed.txt` was edited, but carries a time older than the tree's build.
    await Deno.writeTextFile(`${checkout}/same.txt`, "same");
    await Deno.writeTextFile(`${checkout}/changed.txt`, "after");
    await Deno.utime(`${checkout}/changed.txt`, old, old);
    // Shipped source that a nested `.gitignore` names, as the repository's vendored crates have.
    await Deno.mkdir(`${checkout}/sub`);
    await Deno.writeTextFile(`${checkout}/sub/.gitignore`, "Cargo.lock\n");
    await Deno.writeTextFile(`${checkout}/sub/Cargo.lock`, "lock");
    await $`tar -czf ${stage}/src.tar.gz same.txt changed.txt sub`.cwd(checkout);
    await $`bash ${HERE}/sandbox/sync-tree.sh ${stage} ${tree} source-123`.quiet();
    assertEquals(await $.path(`${tree}/removed.txt`).exists(), false);
    assertEquals(await Deno.readTextFile(`${tree}/changed.txt`), "after");
    assertEquals((await Deno.stat(`${tree}/changed.txt`)).mtime! > old, true);
    assertEquals((await Deno.stat(`${tree}/same.txt`)).mtime!.getTime(), old.getTime());
    for (const kept of ["target/out.rlib", "node_modules/m.js", ".ci-nextest/cargo-nextest"]) {
      assertEquals(await Deno.readTextFile(`${tree}/${kept}`), "build output");
    }
    assertEquals((await $`git -C ${tree} log --format=%s`.text()).trim(), "boat exec sync of source-123");
    assertEquals(
      (await $`git -C ${tree} ls-files`.text()).trim().split("\n"),
      ["changed.txt", "same.txt", "sub/.gitignore", "sub/Cargo.lock"],
    );
    assertEquals(await Deno.readTextFile(`${tree}/sub/Cargo.lock`), "lock");
    assertEquals((await Deno.readTextFile(`${stage}/source.txt`)).trim(), "source-123");
  } finally {
    await Deno.remove(root, { recursive: true });
  }
});

/** `exec` builds in a tree that belongs to one checkout and to a lease that still holds it, so the target check must
 * refuse an expired lease (its members may be another run's), another checkout's lease (its tree would be wiped), and
 * an ambiguous member; and `renew` must refuse to revive an expired lease. Uses a temporary scratch for the records. */
Deno.test("exec only targets a live lease of its own checkout, and renew refuses an expired lease", async () => {
  const saved = config.scratch;
  config.scratch = await Deno.makeTempDir({ prefix: "farhelm-boat-exec-target-" });
  try {
    const now = 1_000_000;
    const pool: Member[] = ["a", "b"].map((name) => ({ name, id: `bx_${name}`, type: "large", created: "" }));
    const lease = (id: string, members: Member[], expires: number, checkout = "/w/a"): Lease => ({
      id,
      checkout,
      label: "",
      members: members.map((m) => ({ name: m.name, id: m.id })),
      expires: new Date(expires).toISOString(),
      disposable: false,
      created: "",
    });
    const ids = ["1", "2", "3", "4"].map((d) => `00000000-0000-0000-0000-00000000000${d}`);
    await withPoolLock((held) => {
      writePool(held, pool);
      writeLease(held, lease(ids[0], [pool[0]], now + 1));
      writeLease(held, lease(ids[1], [pool[0]], now));
      writeLease(held, lease(ids[2], [pool[0]], now + 1, "/w/other"));
      writeLease(held, lease(ids[3], pool, now + 1));
    });
    assertEquals(execTarget(ids[0], undefined, "/w/a", now).member.name, "a");
    assertThrows(() => execTarget(ids[1], undefined, "/w/a", now), Error, "has expired");
    assertThrows(() => execTarget(ids[2], undefined, "/w/a", now), Error, "belongs to /w/other");
    assertThrows(() => execTarget(ids[3], undefined, "/w/a", now), Error, "name one with --member");
    assertEquals(execTarget(ids[3], "b", "/w/a", now).member.name, "b");
    assertThrows(() => renewedLease(lease(ids[1], [pool[0]], now), 10, now), Error, "has expired");
    assertEquals(
      renewedLease(lease(ids[0], [pool[0]], now + 1), 10, now).expires,
      new Date(now + 600_000).toISOString(),
    );
  } finally {
    await Deno.remove(config.scratch, { recursive: true });
    config.scratch = saved;
  }
});

/** The sandbox cannot fetch the references, so a run that lost the variable naming them, or let the recorder scrub it,
 * would fail on every boat. Pins both, and that update mode and each scene pattern reach the runner. */
Deno.test("a goldens run compares with the sent references and passes its selection to the runner", () => {
  const full = goldensCommand("/refs", false, []);
  assertEquals(full.slice(0, 2), ["env", "FARHELM_GOLDENS_DIR=/refs"]);
  assertStringIncludes(
    full.join(" "),
    "--keep-farhelm-env FARHELM_GOLDENS_DIR -- python3 scripts/check-gui-goldens.py",
  );
  assertEquals(full.includes("--update"), false);
  assertEquals(goldensCommand("/refs", true, ["a-*", "b"]).slice(-5), ["--update", "--scene", "a-*", "--scene", "b"]);
});

/** Publishing pictures drawn by another Mesa would replace every reference with that rasterizer's. Pins that only equal
 * versions are silent: a machine without the package (a Mac) must hear that nothing was compared, not infer a match. */
Deno.test("a goldens run is silent about Mesa only when the boat's version is this machine's", () => {
  assertEquals(rendererNote("25.2.8-1\n", "25.2.8-1"), null);
  assertStringIncludes(rendererNote("25.2.8-1", "26.0.1-1") ?? "", "Do not publish");
  assertStringIncludes(rendererNote("", "25.2.8-1") ?? "", "none to compare it with");
});

/** The runner's own closing lines name the boat's paths, which exist here too and may hold an older run's pictures that
 * publish would accept. Pins that a publishable run names its own captures and any other run offers no publish. */
Deno.test("a goldens run names the pictures it brought back, and a publish command only when they may be published", () => {
  const update = picturesAdvice("/out/gui-goldens", true, true).join("\n");
  assertStringIncludes(update, "publish --captures /out/gui-goldens/captures");
  assertStringIncludes(update, "/out/gui-goldens/changes/index.html");
  assertEquals(picturesAdvice("/out/gui-goldens", false, false).join("\n").includes("--captures"), false);
});

Deno.test("a docs run's pages spread round-robin over the members it got, in page order within each", () => {
  assertEquals(spread(["a", "b", "c", "d", "e"], 3), [["a", "d"], ["b", "e"], ["c"]]);
  assertEquals(spread(["a", "b"], 3), [["a"], ["b"]]);
  assertEquals(spread(["a"], 0), [["a"]]);
  assertEquals(spread(["a/one", "b", "a/two", "c"], 2), [["a/one", "a/two", "c"], ["b"]]);
  assertEquals(spread(["a/one", "a/two"], 2), [["a/one", "a/two"]]);
});

Deno.test("docs member limits reject malformed sizes before a capture can be prepared", () => {
  assertEquals(docsMemberLimit("1"), 1);
  assertEquals(docsMemberLimit(undefined), config.budget);
  assertEquals(docsMemberLimit(String(config.budget + 1)), config.budget);
  for (const invalid of ["many", "0", "1.5", "Infinity"]) {
    assertThrows(() => docsMemberLimit(invalid), Error, "--members must be a positive integer");
  }
});

/** `Number` turns a malformed count into NaN, which slips past the budget's comparison and creates paid sandboxes.
 * Pins that the count flags' shared parser (`--budget`, `--count`, `--members`, `--shards`) accepts a positive integer or takes its default when absent, and refuses anything else
 * with the flag's name. */
Deno.test("count flags must be positive integers", () => {
  assertEquals(positiveInt("3", 1, "--count"), 3);
  assertEquals(positiveInt(undefined, 7, "--budget"), 7);
  for (const invalid of ["many", "0", "-2", "1.5", "Infinity", "NaN", ""]) {
    assertThrows(() => positiveInt(invalid, 1, "--budget"), Error, "--budget must be a positive integer");
  }
});

/** A three-member lease (members a, b, c) expiring at `expires` (epoch ms), for the renew and release tests. */
const testLease = (expires: number, disposable = false): Lease => ({
  id: "L",
  checkout: "/w/repo",
  label: "",
  members: [{ name: "a", id: "id-a" }, { name: "b", id: "id-b" }, { name: "c", id: "id-c" }],
  expires: new Date(expires).toISOString(),
  disposable,
  created: "",
});
/** A pool member whose id is `id-<name>`, matching `testLease`'s members. */
const testMember = (name: string, dirty = false): Member => ({
  name,
  id: `id-${name}`,
  type: "large",
  created: "",
  dirty,
});

/** A renewal that pushes no deadline would leave the lease promising members boat may stop. Pins that only the lease's
 * members still in the pool and not dirty are renewed, and that a lease with none of those is refused. */
Deno.test("a renewal covers only the lease's usable members and refuses a lease with none", () => {
  const lease = testLease(Date.now() + 60_000);
  const pool = [testMember("a", true), testMember("b"), testMember("x")];
  assertEquals(renewMembers(lease, pool).map((m) => m.name), ["b"]);
  assertThrows(() => renewMembers(lease, [testMember("a", true)]), Error, "no usable member left");
});

/** The deadlines are pushed between a renewal's two looks at the pool, and that takes long enough for another command to
 * lose the machines. Pins that the second look counts: with one usable member left the lease is extended, and once every
 * member is dirty the renewal is refused and the lease keeps the expiry it had. */
Deno.test("a renewal is refused when its last usable member is lost before the lease is written", async () => {
  const saved = config.scratch;
  config.scratch = await Deno.makeTempDir({ prefix: "farhelm-boat-renew-" });
  try {
    const now = Date.now();
    const lease = { ...testLease(now + 60_000), id: crypto.randomUUID() };
    const renewed = renewedLease(lease, 30, now);
    await withPoolLock((held) => {
      writeLease(held, lease);
      writePool(held, [testMember("a", true), testMember("b", true), testMember("c", true)]);
      assertThrows(() => writeRenewal(held, renewed, 30), Error, "no usable member left");
      assertEquals(readLease(lease.id), lease);
      writePool(held, [testMember("a", true), testMember("b"), testMember("c", true)]);
      assertEquals(writeRenewal(held, renewed, 30).expires, renewed.expires);
      assertEquals(readLease(lease.id), renewed);
    });
  } finally {
    await Deno.remove(config.scratch, { recursive: true });
    config.scratch = saved;
  }
});

/** `release` is how an agent learns what it still pays for. Pins that a member whose delete boat did not confirm is
 * not reported deleted, that an expired lease's empty `--delete` says it expired, and that a live one's says its
 * members were gone or held elsewhere instead; without `--delete`, and for a disposable lease, no reason is added. */
Deno.test("release reports only confirmed deletions and why nothing was deleted", () => {
  const now = Date.now();
  const live = testLease(now + 60_000);
  const expired = testLease(now - 60_000);
  assertEquals(releaseReport(live, [testMember("a"), testMember("b")], ["b"], true, now), ["released L; deleted a"]);
  assertEquals(releaseReport(live, [testMember("a")], ["a"], true, now), ["released L"]);
  const [, liveReason] = releaseReport(live, [], [], true, now);
  assertStringIncludes(liveReason, "without another unexpired lease");
  const [, expiredReason] = releaseReport(expired, [], [], true, now);
  assertStringIncludes(expiredReason, "the lease had expired");
  assertEquals(releaseReport(live, [], [], false, now), ["released L"]);
  assertEquals(releaseReport(testLease(now + 60_000, true), [], [], true, now), ["released L"]);
});

Deno.test("a selected docs run clears only its outputs and invalidates a prior full capture", async () => {
  const root = await Deno.makeTempDir({ prefix: "farhelm-docs-output-" });
  try {
    await Deno.mkdir(`${root}/a`);
    await Deno.mkdir(`${root}/b`);
    const previous = ["capture.json", "a/one.png", "a/keep.png", "b/old.png", "b/notes.txt"];
    for (const path of previous) await Deno.writeTextFile(`${root}/${path}`, "earlier capture");
    await clearDocsOutputs(root, ["a/one", "b"]);
    assertEquals([...Deno.readDirSync(root)].map((entry) => entry.name).sort(), ["a", "b"]);
    assertEquals([...Deno.readDirSync(`${root}/a`)].map((entry) => entry.name), ["keep.png"]);
    assertEquals([...Deno.readDirSync(`${root}/b`)].map((entry) => entry.name), ["notes.txt"]);
  } finally {
    await Deno.remove(root, { recursive: true });
  }
});

/** Agent workspaces build into a target directory outside the checkout, and test binaries have that path compiled
 * in, so a shard can only find its binaries if the sandbox links that path to the tree's `target/`. Pins when a link is
 * made, that the helpers refuse a path which would clobber the source or the tree, and that the command lists what it
 * creates for reset.sh before creating it. An exec tree gets the same listing and the `warm` kind, written last, so a
 * tree whose setup failed halfway is never taken for warm. It does not pin that the command-line entry point runs
 * these checks before building or packing anything: that call order lives in `import.meta.main` (and in `runLease`
 * for an exec tree), which no test runs. */
Deno.test("a target directory outside the checkout is linked to the tree's target/, and risky ones are refused", () => {
  assertEquals(targetAlias("/w/repo", "/w/repo/target"), null);
  assertEquals(targetAlias("/w/repo", "/w/repo/target/"), null);
  assertEquals(targetAlias("/w/repo", "/w/target"), "/w/target");
  assertEquals(targetAlias("/w/repo", "/w/repo-target"), "/w/repo-target");
  const refused = [
    // Containing or inside the checkout.
    "/w/repo",
    "/w",
    "/w/repo/build",
    "/w/repo/target/other",
    // Not a plain path of two or more components: relative, the root, a component of /, odd characters, dot parts.
    "relative/target",
    "/",
    "/target",
    "/w/my target",
    "/w/it's",
    "/w/./target",
    "/w/../w/target",
    "/tmp/../home/user",
    // The sandbox account's home, what it holds, and what holds it.
    H,
    `${H}/stage`,
    "/home",
  ];
  for (const bad of refused) {
    assertThrows(() => targetAlias("/w/repo", bad), Error, "unsupported Cargo target directory");
  }
  for (const bad of ["/", "/repo", "/w/a b", "/w/../x", H, `${H}/git/repo`]) {
    assertThrows(() => unpackCommand(bad, `${bad}/target`, []), Error, "unsupported checkout path");
    assertThrows(() => warmTreeCommand(bad), Error, "unsupported checkout path");
  }
  const own = unpackCommand("/w/repo", "/w/repo/target", ["x.tar.gz"]).split(" && ");
  assertEquals(own[0], `printf '%s\\n' '/w/repo' >${H}/stage/tree`);
  assertEquals(own.some((c) => c.includes("ln -s")), false);
  const linked = unpackCommand("/w/repo", "/w/target", []).split(" && ");
  assertEquals(linked[0], `printf '%s\\n' '/w/repo' '/w/target' >${H}/stage/tree`);
  assertEquals(linked.slice(-3), [
    "sudo -n install -d '/w'",
    "sudo -n rm -rf '/w/target'",
    "sudo -n ln -s '/w/repo/target' '/w/target'",
  ]);
  const warm = warmTreeCommand("/w/repo").split(" && ");
  assertEquals(warm[0], `printf '%s\\n' '/w/repo' >${H}/stage/tree`);
  assertEquals(warm.at(-1), `printf 'warm\\n' >${H}/stage/kind`);
});
