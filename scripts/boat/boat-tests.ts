#!/usr/bin/env -S deno run -A
/**
 * Runs Farhelm's three fixed workloads on a pool of boats: hash partitions of a locally built Rust nextest archive, the
 * GPUI app's end-to-end suites against locally built binaries, and the docs website's screenshots. `.agents/boat.md`
 * says when to use which. Everything else (builds, lints, a narrow test selection) needs no workload: it runs through
 * `kd boatpool exec` with `scripts/boat/on-boat.sh`.
 *
 * `kd boatpool` owns the boats: the pool, its budget and cost rules, leases, locks, setup (`.kd/boatpool.toml`) and the
 * sync of the checkout. This script only composes its commands. Each workload takes a lease of its own from the pool it
 * is given, starts from a fresh tree, adds what was built locally, runs a runner from `sandbox/` there, brings the
 * evidence back and releases the lease. It never calls `boat`.
 *
 * Usage (all take `--pool <id>` from `kd boatpool open`, `--out <dir>`, and `--minutes <m>`, the lease's length):
 *   rust --shards <n> (--archive <file> | --reuse-stage) [-- <nextest filter>]
 *                                       hash partitions of a nextest archive over n boats
 *   gui [--no-build] [smoke] [lifecycle]
 *                                       the GPUI app's end-to-end smoke and/or Linux lifecycle on one boat
 *   docs [--no-build] [--only <page[/shot]>]... [--members <n>] | docs --build-there
 *                                       the docs website's screenshots (`scripts/docs-screenshots.sh`): the whole
 *                                       capture on one boat, or the named pages spread over up to n boats;
 *                                       --build-there builds on the boat, for a publishable capture
 */
import $ from "jsr:@david/dax@0.50.1";
import { parseArgs } from "jsr:@std/cli@1.0.32/parse-args";
import { assertEquals, assertRejects, assertThrows } from "jsr:@std/assert@1.0.19";

/** The `kd boatpool` interface this script is written against. kd refuses the call when it is too old for it or no
 * longer supports it, before doing anything. */
const KD_EPOCH = "1";
const HERE = import.meta.dirname!;
const REPO = Deno.realPathSync(`${HERE}/../..`);
/** The boat account's home, where the runners leave their outputs (`sandbox/clean.sh`). */
const H = "/home/user";
/** Where a Rust run keeps its archive on a boat. Under `target/`, so a fresh tree never holds an old one. */
const STAGE = `${REPO}/target/farhelm-stage`;
/** Names the archive a boat's tree is staged with. It lives in `.git` because kd replaces that directory on every sync:
 * once anything else has synced the tree, the archive may no longer match its source, and the marker is gone. */
const STAGE_MARK = `${REPO}/.git/farhelm-stage`;
/** The same name, kept locally: the archive this checkout staged last. A free boat can still hold an earlier one. */
const LAST_STAGE = `${REPO}/target/farhelm-boat-stage`;

// --- kd

/** Runs a `kd boatpool` command from the checkout, which is how kd knows whose tree is meant. */
type Kd = (args: string[]) => Promise<{ code: number; stdout: string }>;

/** The real kd. Its own messages go to stderr as they come; stdout is returned. */
const realKd: Kd = async (args) => {
  const r = await $`kd boatpool --epoch ${KD_EPOCH} ${args}`.cwd(REPO).stdout("piped").noThrow();
  return { code: r.code, stdout: r.stdout };
};

/** One boat of a lease. */
class Boat {
  constructor(private kd: Kd, private lease: string, readonly name: string) {}

  private async must(args: string[]): Promise<string> {
    const r = await this.kd(args);
    if (r.code !== 0) throw new Error(`kd boatpool ${args[0]} on ${this.name} failed (exit ${r.code})`);
    return r.stdout;
  }

  private on(command: string): string[] {
    return [command, "--lease", this.lease, "--boat", this.name];
  }

  /** Replaces the boat's tree with the checkout as it is, after setting the boat up if it has not been. */
  async freshTree(untracked: boolean) {
    await this.must([...this.on("exec"), "--fresh", ...(untracked ? ["--untracked"] : []), "--", "true"]);
  }

  /** Runs a command outside the tree and returns its stdout. Throws when it fails. */
  async run(command: string[]): Promise<string> {
    return await this.must([...this.on("exec"), "--no-sync", "--", ...command]);
  }

  /** Runs a workload's runner from the tree and returns its status; the console goes to `<out>/console.log`. What an
   * earlier run left is cleared in a step of its own, so that a runner that never starts cannot pass it off as its. */
  async runner(script: string, args: string[], out: string, env: string[] = []): Promise<number> {
    await this.run(["rm", "-rf", `${H}/out`, `${H}/test-runs`]);
    const flags = env.flatMap((pair) => ["--env", pair]);
    const command = ["bash", `${REPO}/scripts/boat/sandbox/${script}`, ...args];
    return (await this.kd([...this.on("exec"), "--no-sync", "--out", out, ...flags, "--", ...command])).code;
  }

  async push(local: string, remote: string) {
    await this.must([...this.on("push"), local, remote]);
  }

  /** Copies a file or directory back, and says whether it was there. */
  async pull(remote: string, local: string): Promise<boolean> {
    return (await this.kd([...this.on("pull"), remote, local])).code === 0;
  }
}

/** Runs `work` on a lease of up to `count` boats (at least `atLeast`), and releases it afterwards whatever happened. The
 * boats stay in the pool. The lease id is printed first, so that a run killed before the release can be cleaned up. */
async function withLease<T>(
  kd: Kd,
  a: { pool: string; minutes: string; label: string; count: number; atLeast?: number },
  work: (boats: Boat[]) => Promise<T>,
): Promise<T> {
  const args = ["lease", "--json", "--pool", a.pool, "--minutes", a.minutes, "--label", a.label];
  const atLeast = a.atLeast ? ["--at-least", String(a.atLeast)] : [];
  const r = await kd([...args, "--count", String(a.count), ...atLeast]);
  if (r.code !== 0) throw new Error(`no lease from pool ${a.pool} (kd boatpool exit ${r.code})`);
  const lease = JSON.parse(r.stdout) as { lease: string; boats: { name: string }[] };
  console.log(`lease ${lease.lease}: ${lease.boats.map((b) => b.name).join(", ")}`);
  try {
    return await work(lease.boats.map((b) => new Boat(kd, lease.lease, b.name)));
  } finally {
    if ((await kd(["release", "--lease", lease.lease])).code !== 0) {
      console.error(`could not release lease ${lease.lease}`);
    }
  }
}

/** Runs `work` with a new local directory for what a run ships, under the system's temporary directory. */
async function withPack<T>(work: (dir: string) => Promise<T>): Promise<T> {
  const dir = await Deno.makeTempDir({ prefix: "farhelm-boat-pack-" });
  try {
    return await work(dir);
  } finally {
    await Deno.remove(dir, { recursive: true });
  }
}

/** Brings back what a runner left in `<H>/out/<label>`, and for a failed run the recorder's retained run directories.
 * Says whether the run passed, which takes its evidence as well as its status. */
async function collect(boat: Boat, label: string, code: number, dir: string): Promise<boolean> {
  const came = await boat.pull(`${H}/out/${label}`, `${dir}/out`);
  if (!came) console.log(`${boat.name}: no outputs came back, so this does not count as a pass`);
  if (code !== 0) await boat.pull(`${H}/test-runs`, `${dir}/test-runs`);
  return code === 0 && came;
}

/** Refuses an output directory that already holds something, before any time is spent: kd refuses it too, but only when
 * the runner starts. */
async function requireNew(dir: string) {
  if (await $.path(dir).exists()) throw new Error(`${dir} already exists: give every run its own --out`);
}

// --- what a run ships besides the checkout

/** Makes `<out>/git` the `.git` of a shallow clone, which replaces the one kd made in the tree: a run's evidence names
 * the source commit from it. `withMain` deepens the clone down to where HEAD leaves main and records main as
 * `origin/main` there, for a docs capture that checks the app code it builds against main's
 * (`scripts/docs-screenshots.sh`). */
async function packGit(out: string, withMain = false) {
  let depth = "1";
  let main = "";
  if (withMain) {
    main = (await $`git merge-base HEAD refs/remotes/origin/main`.cwd(REPO).text()).trim();
    depth = String(Number((await $`git rev-list --count ${main + "..HEAD"}`.cwd(REPO).text()).trim()) + 1);
  }
  await $`git clone -q --depth ${depth} ${"file://" + REPO} ${out}/shallow`;
  if (withMain) await $`git -C ${out}/shallow update-ref refs/remotes/origin/main ${main}`;
  await $`mv ${out}/shallow/.git ${out}/git`;
  await $`rm -rf ${out}/shallow`;
}

/** Describes the files kd would ship from `repo` now. In a jj checkout that is the working-copy commit, snapshotted by
 * this very command as kd's own listing does; git's view would miss a new file until then. In a git checkout it is the
 * commit, what differs from it, and the untracked files if those are shipped. */
async function sourceState(repo: string, untracked: boolean): Promise<string> {
  if (await $.path(`${repo}/.jj`).exists()) {
    return await $`jj --quiet log -r @ --no-graph -T commit_id`.cwd(repo).text();
  }
  const head = await $`git rev-parse HEAD`.cwd(repo).text();
  const parts = [head, await $`git diff --binary HEAD`.cwd(repo).text()];
  if (!untracked) return parts.join("\0");
  const names = await $`git ls-files -z --others --exclude-standard`.cwd(repo).text();
  for (const name of names.split("\0").filter(Boolean)) {
    const path = `${repo}/${name}`;
    const info = await Deno.lstat(path);
    // Anything else is a nested repository, which kd does not ship.
    if (info.isSymlink) parts.push(name, await Deno.readLink(path));
    else if (info.isFile) parts.push(name, await $`git hash-object --no-filters -- ${name}`.cwd(repo).text());
  }
  return parts.join("\0");
}

/** Whether a docs run ships untracked files, for page modules still being written. git only: jj ships every file it does
 * not ignore anyway, and kd refuses the flag there. */
async function shipsUntracked(): Promise<boolean> {
  return !await $.path(`${REPO}/.jj`).exists();
}

/** What a run says once it no longer reads anything local. */
const SHIPPED = "SHIPPED: the checkout may change again";

/** Returns a check that the checkout (and `archive`, if given) is still as it is now. The binaries and the git metadata
 * are packed once, but each boat gets the rest after the lease, which can take minutes to get. An edit in between would
 * have a run test a mix. */
async function freezeSource(untracked: boolean, archive = ""): Promise<() => Promise<void>> {
  const state = async () => {
    const file = archive ? await Deno.stat(archive) : null;
    return `${await sourceState(REPO, untracked)}\0${file?.size}\0${file?.mtime?.getTime()}`;
  };
  const before = await state();
  return async () => {
    if (await state() !== before) {
      throw new Error(`the checkout or the archive changed before the run said "${SHIPPED}"`);
    }
  };
}

/** Returns a function that each of `n` boats calls once it has everything; the last call says so. */
function announceShipped(n: number): () => void {
  let missing = n;
  return () => {
    if (--missing === 0) console.log(SHIPPED);
  };
}

/** The local Cargo target directory, as cargo resolves it for the checkout (`CARGO_TARGET_DIR` and Cargo config
 * included). Agent workspaces often build outside the checkout, so build output is packed from here, never assumed to
 * be `<REPO>/target`. */
async function targetDir(): Promise<string> {
  const meta = JSON.parse(await $`cargo metadata --format-version 1 --no-deps --locked`.cwd(REPO).text());
  return String(meta.target_directory).replace(/\/+$/, "");
}

/** The path a boat must make a symlink to the tree's `target/`, or null when the target directory is the checkout's own
 * `target/`.
 *
 * What a run ships always lands in `<repo>/target` on the boat (nextest extracts an archive's target directory there),
 * but test binaries have the local target directory's absolute path compiled in (`env!("CARGO_BIN_EXE_...")`, and the
 * e2e harness finds `farhelm-fixtures` beside that `farhelm`). A target directory elsewhere, as agent workspaces use,
 * therefore needs its path to lead to the tree's `target/` on the boat. The boat replaces that path as root, so only
 * plain absolute paths of two or more components are accepted, outside the boat account's home. One inside the checkout
 * other than `target/`, or one that contains the checkout, is refused too: the symlink would land in the synced source,
 * or replace the tree. */
export function targetAlias(repo: string, target: string): string | null {
  const t = target.replace(/\/+$/, "");
  if (t === `${repo}/target`) return null;
  const overlaps = (a: string, b: string) => `${a}/`.startsWith(`${b}/`) || `${b}/`.startsWith(`${a}/`);
  const plain = /^(\/[A-Za-z0-9._+@-]+){2,}$/.test(t) && !t.split("/").some((part) => part === "." || part === "..");
  if (!plain || overlaps(t, repo) || overlaps(t, H)) {
    throw new Error(
      `unsupported Cargo target directory ${target}: use ${repo}/target, or a plain path outside the checkout and ${H}`,
    );
  }
  return t;
}

/** Gives a boat a fresh tree with the shallow clone's `.git` and the files in `<pack>/tree` added, and the local target
 * directory's path leading to the tree's `target/` when the two differ. `unchanged` is `freezeSource`'s check. */
async function prepareTree(
  boat: Boat,
  pack: string,
  untracked: boolean,
  alias: string | null,
  unchanged: () => Promise<void>,
) {
  await boat.freshTree(untracked);
  await unchanged();
  await boat.run(["rm", "-rf", `${REPO}/.git`]);
  await boat.push(`${pack}/git`, `${REPO}/.git`);
  await boat.push(`${pack}/tree`, REPO);
  if (!alias) return;
  await boat.run(["sudo", "-n", "install", "-d", alias.slice(0, alias.lastIndexOf("/"))]);
  await boat.run(["sudo", "-n", "rm", "-rf", alias]);
  await boat.run(["sudo", "-n", "ln", "-s", `${REPO}/target`, alias]);
}

/** Copies files from the local target directory into the pack's tree, at the same place below `target/`. The copies here
 * name `/bin/cp`, because dax's own `cp` does not know `-L`. */
async function addBinaries(pack: string, target: string, files: string[]) {
  await $`mkdir -p ${pack}/tree/target/debug`;
  for (const f of files) await $`/bin/cp -L ${target}/${f} ${pack}/tree/target/${f}`;
}

// --- Rust runs

async function nextestDir() {
  const dir = (await $`python3 scripts/install-pinned-nextest.py`.cwd(REPO).text()).trim();
  if (!dir.startsWith(`${REPO}/`)) throw new Error(`nextest installed outside the checkout: ${dir}`);
  return dir.slice(REPO.length + 1);
}

async function packRust(pack: string, target: string, nextest: string, skipPodman: boolean) {
  await packGit(pack);
  // The e2e tests run the fixture binary beside `farhelm`; nextest's build-fixtures setup builds it locally, but the
  // shards drop that setup (no build there) and an archive does not contain it, so make sure it is built: after a
  // `cargo clean` nothing else has.
  await $`cargo build --locked -p farhelm-fixtures`.cwd(REPO);
  await addBinaries(pack, target, ["debug/farhelm-fixtures"]);
  await $`mkdir -p ${pack}/tree/${nextest} ${pack}/tree/target/podman-test-payloads`;
  await $`/bin/cp -L ${REPO}/${nextest}/cargo-nextest ${pack}/tree/${nextest}/`;
  // An opt-out leaves the directory empty: the shard then reports the Podman image as SKIPPED.
  if (!skipPodman) {
    const payloads = (await $`bash scripts/build-podman-test-payloads.sh`.cwd(REPO).text()).trim();
    await $`/bin/cp -RL ${payloads}/. ${pack}/tree/target/podman-test-payloads/`;
  }
}

/** Checks that every boat's tree is staged with the archive this checkout staged last (`last`, from `LAST_STAGE`), which
 * is what lets a rerun ship nothing. The partition a boat ran before does not matter, since each holds the whole
 * archive. */
async function checkStaged(boats: Boat[], last: string) {
  const marks = await Promise.all(boats.map((b) => b.run(["cat", STAGE_MARK]).catch(() => "")));
  if (!last || marks.some((mark) => mark.trim() !== last)) {
    throw new Error("these boats do not all hold the archive this checkout staged last; run with --archive");
  }
}

async function runRust(kd: Kd, a: Args, filter: string[]): Promise<boolean> {
  if (a.shards === undefined) throw new Error("--shards <n> is required");
  const n = positiveInt(a.shards, 1, "--shards");
  const reuse = Boolean(a["reuse-stage"]);
  if (reuse === Boolean(a.archive)) throw new Error("rust takes one of --archive <file> and --reuse-stage");
  const archive = a.archive ? Deno.realPathSync(a.archive) : "";
  const target = await targetDir();
  const alias = targetAlias(REPO, target);
  const skipPodman = Deno.env.get("FARHELM_TEST_SKIP_PODMAN") === "1";
  const nextest = await nextestDir();
  const mark = reuse ? (await Deno.readTextFile(LAST_STAGE).catch(() => "")).trim() : crypto.randomUUID();
  for (let i = 1; i <= n; i++) await requireNew(`${a.out}/shard${i}`);
  const unchanged = await freezeSource(false, archive);
  const shipped = announceShipped(n);
  return await withPack(async (pack) => {
    if (!reuse) await packRust(pack, target, nextest, skipPodman);
    return await withLease(kd, { pool: a.pool, minutes: a.minutes, label: "rust", count: n }, async (boats) => {
      if (reuse) await checkStaged(boats, mark);
      else {
        // Before the first boat has it, so that a half-staged run is never taken for the one before it.
        await $`mkdir -p ${REPO}/target`;
        await Deno.writeTextFile(LAST_STAGE, mark);
      }
      const shards = boats.map(async (boat, i) => {
        const label = `shard${i + 1}`;
        if (!reuse) {
          await prepareTree(boat, pack, false, alias, unchanged);
          await boat.push(archive, `${STAGE}/archive.tar.zst`);
          await unchanged();
          await boat.run(["sh", "-c", `echo ${mark} >${STAGE_MARK}`]);
        }
        shipped();
        const args = [REPO, `${STAGE}/archive.tar.zst`, `${nextest}/cargo-nextest`, String(i + 1), String(n)];
        const env = [`FARHELM_TEST_SKIP_PODMAN=${skipPodman ? "1" : "0"}`];
        const code = await boat.runner("run-rust-shard.sh", [...args, ...filter], `${a.out}/${label}`, env);
        console.log(`${label} (${boat.name}): exit ${code}`);
        return await collect(boat, label, code, `${a.out}/${label}`);
      });
      const ok = await allOk(shards);
      console.log(ok ? "ALL SHARDS PASSED" : "SOME SHARDS FAILED");
      return ok;
    });
  });
}

/** Whether every part of a run succeeded. Waits for all of them: a failed one must leave the others their boats until
 * they are done, since the lease is released after this. */
async function allOk(parts: Promise<boolean>[]): Promise<boolean> {
  const results = await Promise.allSettled(parts);
  for (const r of results) if (r.status === "rejected") console.error(`harness error: ${r.reason}`);
  return results.every((r) => r.status === "fulfilled" && r.value);
}

// --- GPUI app runs

/** The binaries `scripts/gui-agent.py start` uses, built by its own `build` (so the agent feature and the bridge's
 * command line come out exactly as a local run builds them), relative to the target directory. */
const GUI_BINARIES = ["farhelm-desktop", "farhelm", "farhelm-fixtures", "gpui-agent"].map((b) => `debug/${b}`);

/** Packs what a run of the GPUI app needs, building the binaries first unless told not to. A run that builds on the boat
 * gets no binaries from here: what it builds is what it vouches for. */
async function packGui(pack: string, build: boolean, buildThere = false) {
  await $`mkdir -p ${pack}/tree`;
  await packGit(pack, buildThere);
  if (buildThere) return;
  if (build) {
    const py = "import importlib.util as u, sys; s = u.spec_from_file_location('ga', sys.argv[1]); " +
      "m = u.module_from_spec(s); s.loader.exec_module(m); m.build(m.target_dir())";
    await $`python3 -c ${py} scripts/gui-agent.py`.cwd(REPO);
  }
  await addBinaries(pack, await targetDir(), GUI_BINARIES);
}

async function runGui(kd: Kd, a: Args, suites: string[]): Promise<boolean> {
  const chosen = suites.length ? suites : ["smoke", "lifecycle"];
  const alias = targetAlias(REPO, await targetDir());
  await requireNew(`${a.out}/gui`);
  const unchanged = await freezeSource(false);
  return await withPack(async (pack) => {
    await packGui(pack, !a["no-build"]);
    return await withLease(kd, { pool: a.pool, minutes: a.minutes, label: "gui", count: 1 }, async ([boat]) => {
      await prepareTree(boat, pack, false, alias, unchanged);
      announceShipped(1)();
      const code = await boat.runner("run-gui.sh", [REPO, ...chosen], `${a.out}/gui`);
      const ok = await collect(boat, "gui", code, `${a.out}/gui`);
      console.log(ok ? "GUI SUITES PASSED" : `GUI SUITES FAILED (exit ${code})`);
      return ok;
    });
  });
}

// --- docs screenshots

/** Assign all selectors for one page together so one boat owns its outputs. Each share supports one app start. */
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

/** One boat captures its entire share with one staged app. The share's directory is named after its first page, or `all`
 * for a full capture. The common shots tree can merge the shares because a page belongs to exactly one. */
async function docsOnBoat(
  boat: Boat,
  pack: string,
  share: string[],
  out: string,
  mode: string,
  alias: string | null,
  unchanged: () => Promise<void>,
  shipped: () => void,
) {
  await prepareTree(boat, pack, await shipsUntracked(), alias, unchanged);
  shipped();
  const dir = `${out}/docs/${share[0]?.split("/", 1)[0] ?? "all"}`;
  await $`rm -rf ${dir}`;
  const code = await boat.runner("run-docs.sh", [REPO, mode, ...share], dir);
  await collect(boat, "docs", code, dir);
  const extracted = (await $`tar -xzf ${dir}/out/shots.tar.gz -C ${out}/docs/shots`.noThrow()).code === 0;
  const outcome = code !== 0 ? `FAILED (exit ${code})` : extracted ? "captured" : "FAILED to collect screenshots";
  console.log(`${boat.name} ${share.join(", ") || "all pages"}: ${outcome}`);
  return code === 0 && extracted;
}

/** The docs screenshots: a full capture on one boat, or selected pages and shots spread over up to `--members` boats
 * (one per selected page by default), settling for fewer when the pool has no room for more. The PNGs come back into
 * `<out>/docs/shots/<page>/<shot>.png`. A run from shipped binaries is never publishable, since
 * `scripts/docs-screenshots.sh` writes its record only when it built the binaries itself; so `--build-there` (whole
 * capture only) ships no binaries and has the boat build them from the shipped source, with main recorded beside it for
 * the capture's check that the app code is main's. Its record comes back as `<out>/docs/shots/capture.json`, ready to
 * publish. */
async function runDocs(kd: Kd, a: Args, selections: string[]): Promise<boolean> {
  // Refused while the previous capture and previews are still intact.
  const pages = spread(selections, Math.max(1, selections.length)).length;
  const want = Math.min(positiveInt(a.members, pages, "--members"), pages);
  const buildThere = Boolean(a["build-there"]);
  if (buildThere && (selections.length || a["no-build"])) {
    throw new Error("--build-there takes neither --only nor --no-build");
  }
  if (selections.length) {
    const flags = selections.flatMap((name) => ["--only", name]);
    await $`python3 -B ${REPO}/scripts/docs_shots.py --check-selection ${flags}`;
  }
  const alias = buildThere ? null : targetAlias(REPO, await targetDir());
  await clearDocsOutputs(`${a.out}/docs/shots`, selections);
  const unchanged = await freezeSource(await shipsUntracked());
  return await withPack(async (pack) => {
    await packGui(pack, !a["no-build"], buildThere);
    const lease = { pool: a.pool, minutes: a.minutes, label: "docs", count: want, atLeast: 1 };
    return await withLease(kd, lease, async (boats) => {
      const mode = buildThere ? "build" : "shipped";
      const shares = spread(selections, boats.length);
      const shipped = announceShipped(shares.length);
      const runs = shares.map((share, i) => docsOnBoat(boats[i], pack, share, a.out, mode, alias, unchanged, shipped));
      const ok = await allOk(runs);
      console.log(ok ? `DOCS SHOTS CAPTURED into ${a.out}/docs/shots` : "DOCS SHOTS FAILED (see the lines above)");
      return ok;
    });
  });
}

// --- the command line

/** The flags as parsed: strings, and booleans that are present or not. */
type Args = Record<string, string> & { pool: string; out: string; minutes: string };

/** A count from the command line: a positive safe integer, or `fallback` when the flag is absent. Anything else is
 * refused before it is used: `Number` turns a typo into NaN, which every comparison lets through. */
function positiveInt(value: string | undefined, fallback: number, flag: string): number {
  const n = Number(value ?? fallback);
  if (!Number.isSafeInteger(n) || n < 1) throw new Error(`${flag} must be a positive integer`);
  return n;
}

if (import.meta.main) {
  const args = parseArgs(Deno.args, {
    string: ["pool", "out", "minutes", "shards", "archive", "members"],
    collect: ["only"],
    boolean: ["reuse-stage", "no-build", "build-there"],
    // A misspelled flag would otherwise be ignored, and the run would do something else than asked.
    unknown: (arg) => {
      if (arg.startsWith("-")) throw new Error(`unknown flag ${arg}`);
    },
    "--": true,
  });
  const [cmd, ...rest] = args._.map(String);
  const tail = (args["--"] ?? []).map(String);
  if (!["rust", "gui", "docs"].includes(cmd)) {
    throw new Error("usage: boat-tests.ts rust|gui|docs --pool <id> --out <dir> ... (see the header)");
  }
  const a = { minutes: "120", ...args } as unknown as Args;
  if (!a.pool) throw new Error("--pool <id> is required (kd boatpool open)");
  if (!a.out) throw new Error("--out <dir> is required");
  await $`mkdir -p ${a.out}`;
  a.out = Deno.realPathSync(a.out);
  const ok = cmd === "rust"
    ? await runRust(realKd, a, tail)
    : cmd === "gui"
    ? await runGui(realKd, a, rest)
    : await runDocs(realKd, a, (args.only ?? []).map(String));
  if (!ok) Deno.exitCode = 1;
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

Deno.test("a docs run's pages spread round-robin over the boats it got, in page order within each", () => {
  assertEquals(spread(["a", "b", "c", "d", "e"], 3), [["a", "d"], ["b", "e"], ["c"]]);
  assertEquals(spread(["a", "b"], 3), [["a"], ["b"]]);
  assertEquals(spread(["a"], 0), [["a"]]);
  assertEquals(spread(["a/one", "b", "a/two", "c"], 2), [["a/one", "a/two", "c"], ["b"]]);
  assertEquals(spread(["a/one", "a/two"], 2), [["a/one", "a/two"]]);
});

/** `Number` turns a malformed count into NaN, which no comparison catches later. Pins that the count flags' shared
 * parser accepts a positive integer or takes its default when absent, and refuses anything else with the flag's
 * name. */
Deno.test("count flags must be positive integers", () => {
  assertEquals(positiveInt("3", 1, "--shards"), 3);
  assertEquals(positiveInt(undefined, 7, "--members"), 7);
  for (const invalid of ["many", "0", "-2", "1.5", "Infinity", "NaN", ""]) {
    assertThrows(() => positiveInt(invalid, 1, "--shards"), Error, "--shards must be a positive integer");
  }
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

/** Agent workspaces build into a target directory outside the checkout, and test binaries have that path compiled in,
 * so a shard can only find its binaries if the boat links that path to the tree's `target/`. Pins when a link is made,
 * and that a path which would clobber the source, the tree or the account's home is refused, since the boat replaces it
 * as root. */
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
    // The boat account's home, what it holds, and what holds it.
    H,
    `${H}/stage`,
    "/home",
  ];
  for (const bad of refused) {
    assertThrows(() => targetAlias("/w/repo", bad), Error, "unsupported Cargo target directory");
  }
});

/** A kd that records its calls and answers from `answer`, or with success. */
function fakeKd(calls: string[][], answer: (args: string[]) => { code: number; stdout: string } | undefined): Kd {
  return (args) => {
    calls.push(args);
    const boats = [{ name: "b1" }, { name: "b2" }];
    const lease = args[0] === "lease" ? JSON.stringify({ lease: "p-1", boats }) : "";
    return Promise.resolve(answer(args) ?? { code: 0, stdout: lease });
  };
}

/** A lease that is not released keeps its boats from everyone else sharing the pool for hours. Pins that a workload's
 * lease is released when its work fails, that the failure is what the caller sees, and that nothing is released when
 * there was no lease. */
Deno.test("a workload's lease is released when the work fails", async () => {
  const calls: string[][] = [];
  const request = { pool: "p", minutes: "5", label: "t", count: 2 };
  const work = (boats: Boat[]) => boats[1].push("x", "y").then(() => Promise.reject(new Error("the work failed")));
  await assertRejects(() => withLease(fakeKd(calls, () => undefined), request, work), Error, "the work failed");
  assertEquals(calls.map((c) => c[0]), ["lease", "push", "release"]);
  assertEquals(calls[1], ["push", "--lease", "p-1", "--boat", "b2", "x", "y"]);
  assertEquals(calls[2], ["release", "--lease", "p-1"]);

  calls.length = 0;
  const refuse = fakeKd(calls, () => ({ code: 125, stdout: "" }));
  await assertRejects(() => withLease(refuse, request, work), Error, "no lease from pool p");
  assertEquals(calls.map((c) => c[0]), ["lease"]);
});

/** `--reuse-stage` ships nothing, so running it on a boat without the archive, or with an earlier one, would test
 * something other than what the caller built last. Pins that every boat must carry the last run's marker, also when
 * there is only one boat to compare. */
Deno.test("a rerun is refused unless every boat holds the last staged archive", async () => {
  const boats = (marks: Record<string, string>) => {
    const kd = fakeKd([], (args) => {
      const mark = marks[args[args.indexOf("--boat") + 1]];
      return mark ? { code: 0, stdout: mark } : { code: 1, stdout: "" };
    });
    return ["b1", "b2"].map((name) => new Boat(kd, "p-1", name));
  };
  await checkStaged(boats({ b1: "run-a\n", b2: "run-a\n" }), "run-a");
  const bad: Record<string, string>[] = [{}, { b1: "run-a" }, { b2: "run-a" }, { b1: "run-a", b2: "run-b" }];
  for (const marks of bad) {
    await assertRejects(() => checkStaged(boats(marks), "run-a"), Error, "run with --archive");
  }
  const [older] = boats({ b1: "run-a" });
  await assertRejects(() => checkStaged([older], "run-b"), Error, "run with --archive");
  await assertRejects(() => checkStaged(boats({}), ""), Error, "run with --archive");
});

/** What a boat's tree is made of decides what a run tests, and none of it shows in the result. Pins the steps: a fresh
 * tree first, then the shallow clone in place of kd's `.git` (which must be gone, since a push merges), the binaries,
 * and the link that the binaries' compiled-in paths need. An edit during the sync must stop it all. */
Deno.test("a boat's tree is prepared from scratch and only from an unchanged checkout", async () => {
  const calls: string[][] = [];
  const boat = new Boat(fakeKd(calls, () => undefined), "p-1", "b1");
  const on = ["--lease", "p-1", "--boat", "b1"];
  const run = (...command: string[]) => ["exec", ...on, "--no-sync", "--", ...command];
  await prepareTree(boat, "/pack", true, "/w/target", () => Promise.resolve());
  assertEquals(calls, [
    ["exec", ...on, "--fresh", "--untracked", "--", "true"],
    run("rm", "-rf", `${REPO}/.git`),
    ["push", ...on, "/pack/git", `${REPO}/.git`],
    ["push", ...on, "/pack/tree", REPO],
    run("sudo", "-n", "install", "-d", "/w"),
    run("sudo", "-n", "rm", "-rf", "/w/target"),
    run("sudo", "-n", "ln", "-s", `${REPO}/target`, "/w/target"),
  ]);
  calls.length = 0;
  const changed = () => Promise.reject(new Error("changed"));
  await assertRejects(() => prepareTree(boat, "/pack", false, null, changed), Error, "changed");
  assertEquals(calls, [["exec", ...on, "--fresh", "--", "true"]]);
});

/** An edit that goes unnoticed has a run test a mix of two versions, and a false alarm throws a whole upload away. Pins
 * what counts as a change in a git checkout, and that entries git lists but cannot hash (a nested repository, a link to
 * a directory) are no error. */
Deno.test("an edit to anything shipped changes the source state", async () => {
  const repo = await Deno.makeTempDir({ prefix: "farhelm-boat-state-" });
  try {
    await $`git init -q`.cwd(repo);
    await Deno.writeTextFile(`${repo}/tracked`, "one");
    await $`git add tracked`.cwd(repo);
    await $`git -c user.name=t -c user.email=t@localhost commit -q --no-verify -m one`.cwd(repo);
    await Deno.mkdir(`${repo}/nested`);
    await $`git init -q nested`.cwd(repo);
    await Deno.symlink("nested", `${repo}/link`);
    await Deno.writeTextFile(`${repo}/new file`, "one");
    const both = async () => [await sourceState(repo, false), await sourceState(repo, true)];
    const before = await both();
    assertEquals(await both(), before);
    await Deno.writeTextFile(`${repo}/new file`, "two");
    const untracked = await both();
    assertEquals([untracked[0] === before[0], untracked[1] === before[1]], [true, false]);
    await Deno.writeTextFile(`${repo}/tracked`, "two");
    const tracked = await both();
    assertEquals([tracked[0] === before[0], tracked[1] === untracked[1]], [false, false]);
  } finally {
    await Deno.remove(repo, { recursive: true });
  }
});

/** A boat keeps the last run's outputs, and a runner can fail to start. Pins that they are cleared by a step of its own
 * whose failure stops the run, and that a run whose outputs did not come back is not a pass. */
Deno.test("a run never passes on missing or older evidence", async () => {
  const calls: string[][] = [];
  const boat = (failing: string) =>
    new Boat(fakeKd(calls, (args) => args.includes(failing) ? { code: 125, stdout: "" } : undefined), "p-1", "b1");
  await assertRejects(() => boat("rm").runner("run-gui.sh", [], "/out"), Error, "failed");
  assertEquals(calls.length, 1);
  assertEquals(await collect(boat("none"), "gui", 0, "/out"), true);
  assertEquals(await collect(boat("none"), "gui", 1, "/out"), false);
  assertEquals(await collect(boat("pull"), "gui", 0, "/out"), false);
});

/** The lease is released when a run's parts are done, so a failed part must not end the wait for the others: their boats
 * could then be handed to someone else in the middle of a run. */
Deno.test("a failed part does not end the wait for the others", async () => {
  let finished = false;
  const slow = Promise.resolve().then(() => Promise.resolve()).then(() => finished = true);
  assertEquals(await allOk([Promise.reject(new Error("expected by this test")), slow]), false);
  assertEquals(finished, true);
  assertEquals(await allOk([Promise.resolve(true), Promise.resolve(false)]), false);
  assertEquals(await allOk([Promise.resolve(true)]), true);
});
