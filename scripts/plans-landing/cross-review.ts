#!/usr/bin/env -S deno run -A
/**
 * Account for the net diffs an independent cross-plan reader was given. Git supplies the hunks. The reader supplies
 * the judgments. A successful check proves only that the ledger accounts for the inventory. It can't prove someone
 * read a line, that two edits are compatible or even that the caller supplied the right ranges.
 */
import $ from "jsr:@david/dax@0.50.1";

type Range = { name: string; base: string; tip: string };
type Patch = Range & { diff: string };

/** Require immutable endpoints. The checkout and bookmarks can move while a reader is still working. */
function ranges(text: string): Range[] {
  const names = new Set<string>();
  return text.trim().split("\n").map((line) => {
    const [name, base, tip, extra] = line.trim().split(/\s+/);
    if (
      !/^[a-z0-9][a-z0-9-]*$/.test(name) || names.has(name) || extra ||
      ![base, tip].every((id) => id && /^[0-9a-f]{40}$/.test(id))
    ) throw Error("expected unique label and two full Git commit IDs per line");
    if (base === tip) throw Error("identical endpoints for " + name);
    names.add(name);
    return { name, base, tip };
  });
}

/** Disable rename detection so a move exposes both paths. With no prefixes even a quoted path occurs twice verbatim. */
async function loadPatch(range: Range): Promise<Patch> {
  const { base, tip } = range;
  const result = await $`git -c core.quotePath=true -c diff.suppressBlankEmpty=false diff --full-index --no-relative \
      --no-color --no-ext-diff --no-textconv --no-prefix --no-renames --ignore-submodules=none \
      --submodule=short --unified=3 --inter-hunk-context=0 ${base} ${tip} --`
    .stdout("piped");
  if (!result.stdout) console.error("empty net diff for " + range.name);
  return { ...range, diff: result.stdout };
}

/**
 * Return line addresses in the emitted patch, including file headers in the first hunk. Binary changes, mode changes
 * and empty files still need a disposition. Shared paths and literal rule references are leads for the closing
 * comparison. A reference in context can be relevant even when neither side edits the rule itself.
 */
function inventory(patches: Patch[]) {
  const hunks: string[] = [];
  const shared = new Map<string, Set<string>>();
  /** Record each range once even if a rule occurs in hundreds of lines. */
  function mention(key: string, name: string) {
    if (!shared.has(key)) shared.set(key, new Set());
    shared.get(key)!.add(name);
  }
  for (const { name, diff } of patches) {
    if (!diff) continue;
    const lines = diff.replace(/\n$/, "").split("\n");
    let path = "", start = 0, seenHeader = false;
    /** The exclusive zero-based end is also the inclusive one-based line number. */
    function finish(end: number) {
      hunks.push(`H${hunks.length + 1} ${name}.patch:${start + 1}-${end} ${path}`);
    }
    for (const [i, line] of lines.entries()) {
      if (line.startsWith("diff --git ")) {
        if (path) finish(i);
        const match = /^diff --git (.+) \1$/.exec(line);
        if (!match) throw Error(`unexpected patch header at ${name} line ${i + 1}`);
        path = match[1];
        mention("path " + path, name);
        start = i;
        seenHeader = false;
      } else if (!path) throw Error(`missing patch header for ${name}`);
      if (line.startsWith("@@ ")) {
        if (seenHeader) {
          finish(i);
          start = i;
        }
        seenHeader = true;
      }
      for (const id of line.match(/\bR-[A-Z0-9]{5}\b/g) ?? []) mention(id, name);
    }
    finish(lines.length);
  }
  // One row for the whole set avoids printing a quadratic number of pairs on hot files.
  const joins = [...shared].filter(([, names]) => names.size > 1 && [...names].some((name) => !/^main-\d+$/.test(name)))
    .map(([key, names], i) => `J${i + 1} ${[...names].join(",")} ${key}`);
  return { hunks, joins };
}

/** Bind ordinal IDs to the exact patch rendering as well as the revisions. Context and hunk boundaries can vary. */
async function snapshot(patches: Patch[], rows = inventory(patches)) {
  const bytes = new TextEncoder().encode(JSON.stringify([patches, rows]));
  const digest = await crypto.subtle.digest("SHA-256", bytes);
  return Array.from(new Uint8Array(digest), (n) => n.toString(16).padStart(2, "0")).join("");
}

/** A group can close many hunks. Overlap is allowed when the same edit participates in several interactions. */
function gaps(text: string, key: string, counts: { H: number; J: number }) {
  const [header, ...rows] = text.trim().split("\n");
  if (header !== key) throw Error("wrong coverage snapshot");
  const pending = new Set<string>();
  for (const kind of ["H", "J"] as const) {
    for (let n = 1; n <= counts[kind]; n++) pending.add(kind + n);
  }
  for (const [i, row] of rows.entries()) {
    // The inventory is itself a list of IDs followed by text. It must never pass as a ledger.
    if (!row.trim()) continue;
    const [marker, ids, ...proof] = row.split(/\s+/);
    if (marker !== "done" || !proof.join("").length) throw Error("expected done IDs disposition on line " + (i + 2));
    for (const span of ids.split(",")) {
      const match = /^([HJ])([1-9]\d*)(?:-([1-9]\d*))?$/.exec(span);
      if (!match) throw Error("invalid coverage span " + span);
      const kind = match[1] as "H" | "J";
      const first = Number(match[2]), last = Number(match[3] ?? first);
      if (first > last || last > counts[kind]) throw Error("out of range " + span);
      for (let n = first; n <= last; n++) pending.delete(kind + n);
    }
  }
  return [...pending];
}

/** Build into a fresh scratch directory. Check regenerates from Git so edits to the inventory cannot hide a gap. */
async function main([action, source, target, ...rest]: string[]) {
  if (!["prepare", "check"].includes(action) || !source || !target || rest.length) {
    throw Error("usage: cross-review.ts prepare RANGES NEW_DIR | check RANGES LEDGER");
  }
  const patches: Patch[] = [];
  for (const range of ranges(await Deno.readTextFile(source))) patches.push(await loadPatch(range));
  const { hunks, joins } = inventory(patches);
  const key = await snapshot(patches, { hunks, joins });
  if (action === "prepare") {
    await Deno.mkdir(target);
    for (const { name, diff } of patches) await Deno.writeTextFile(`${target}/${name}.patch`, diff);
    await Deno.writeTextFile(`${target}/inventory`, [key, ...hunks, ...joins].join("\n") + "\n");
  } else {
    const missing = gaps(await Deno.readTextFile(target), key, { H: hunks.length, J: joins.length });
    const uncovered = missing.filter((id) => id.startsWith("H")).length;
    console.log(
      JSON.stringify({
        hunks: hunks.length,
        joins: joins.length,
        uncovered,
        open_joins: missing.length - uncovered,
        missing: spans(missing),
      }),
    );
    if (missing.length) Deno.exitCode = 1;
  }
}

if (import.meta.main) await main(Deno.args);

/** A clipped list of thousands of missing IDs isn't much use to a reader resuming mid-round. */
function spans(ids: string[]) {
  const out: string[] = [];
  for (let i = 0; i < ids.length; i++) {
    const first = ids[i];
    while (ids[i + 1] === first[0] + (Number(ids[i].slice(1)) + 1)) i++;
    out.push(first === ids[i] ? first : first + "-" + ids[i].slice(1));
  }
  return out;
}

Deno.test("every line belongs to a hunk, even for non-text changes", async () => {
  // A literal diff header inside a patch is content. Losing the last hunk or a mode-only change would permit
  // an incomplete handoff to pass the coverage check.
  const { assertEquals, assertThrows } = await import("jsr:@std/assert@1.0.19");
  const a = { name: "a", base: "a".repeat(40), tip: "b".repeat(40) };
  const diff =
    "diff --git x y x y\n@@ -1 +1 @@\n-diff --git z z\n+R-JZ3D1\n@@ -8 +8 @@\n+end\ndiff --git z z\nnew file mode 100644\n";
  const b = { ...a, name: "b", diff: "diff --git z z\nBinary files z and z differ\n" };
  const c = { ...a, name: "c", diff: "diff --git w w\n@@ -1 +1 @@\n R-JZ3D1\n" };
  assertEquals(inventory([{ ...a, diff }, b, c]), {
    hunks: ["H1 a.patch:1-4 x y", "H2 a.patch:5-6 x y", "H3 a.patch:7-8 z", "H4 b.patch:1-2 z", "H5 c.patch:1-3 w"],
    joins: ["J1 a,c R-JZ3D1", "J2 a,b path z"],
  });
  assertThrows(() => inventory([{ ...a, diff: "truncated" }]), Error, "missing patch header");
  // Intervening main segments only need comparing with plans, never with each other.
  assertEquals(inventory([{ ...b, name: "main-1" }, { ...b, name: "main-2" }]).joins, []);
});

/** Reusing ordinal IDs across snapshots could quietly credit a different diff after a rebase. */
Deno.test("a checkpoint cannot cover another revision or silently skip a range", async () => {
  const { assertEquals, assertNotEquals, assertThrows } = await import("jsr:@std/assert@1.0.19");
  const line = `p ${"a".repeat(40)} ${"b".repeat(40)}`;
  const [p] = ranges(line);
  assertThrows(() => ranges(line + "\n" + line), Error, "expected unique label");
  const key = await snapshot([{ ...p, diff: "" }]);
  assertNotEquals(key, await snapshot([{ ...p, tip: p.base, diff: "" }]));
  const counts = { H: 4, J: 2 };
  assertThrows(() => ranges(`p ${p.base} ${p.base}`), Error, "identical endpoints");
  assertEquals(spans(gaps(key, key, counts)), ["H1-4", "J1-2"]);
  const partial = key + "\ndone H1-2,H4 group one\ndone H2,J1 shared consumer";
  assertEquals(gaps(partial, key, counts), ["H3", "J2"]);
  assertEquals(gaps(partial + "\ndone H3,J2 second group", key, counts), []);
  assertThrows(() => gaps(partial, "new", counts), Error, "wrong coverage snapshot");
  assertThrows(() => gaps(key + "\ndone H4-1 reversed", key, counts), Error, "out of range");
  assertThrows(() => gaps(key + "\ndone J3 extra", key, counts), Error, "out of range");
  assertThrows(() => gaps(key + "\ndone H1", key, counts), Error, "expected done");
  assertThrows(() => gaps(key + "\ndone X1 bad", key, counts), Error, "invalid coverage span");
});

/** Exercise the actual exit code a monitor relies on. Git's quoted paths and metadata-only changes don't show up
 * in the usual text-hunk fixtures, and an inventory accidentally passed as a ledger must fail. */
Deno.test("the CLI requires dispositions even for moves, empty files, mode changes and binary additions", async () => {
  const { assertEquals, assertStringIncludes } = await import("jsr:@std/assert@1.0.19");
  const root = await Deno.makeTempDir();
  const script = decodeURIComponent(new URL(import.meta.url).pathname);
  try {
    await $`git init -q --object-format=sha1`.cwd(root);
    await Deno.writeTextFile(root + "/before", "text\n");
    await Deno.writeTextFile(root + "/mode", "unchanged\n");
    await $`git add before mode`.cwd(root);
    // Keep identity and signing local to the two fixture commits regardless of the developer’s signing default.
    const commit = async () => {
      await $`git -c user.name=Test -c user.email=test@example.invalid -c commit.gpgsign=false commit -qm snapshot`.cwd(
        root,
      );
      return await $`git rev-parse HEAD`.cwd(root).text();
    };
    const base = await commit();
    await Deno.rename(root + "/before", root + "/after\tname");
    await Deno.writeTextFile(root + "/empty", "");
    await Deno.writeFile(root + "/binary", new Uint8Array([0, 1]));
    await $`git add -A`.cwd(root);
    await $`git update-index --chmod=+x mode`.cwd(root);
    await Deno.writeTextFile(root + "/ranges", `p ${base} ${await commit()}`);
    await $`${Deno.execPath()} run -A ${script} prepare ranges out`.cwd(root);
    const rows = await Deno.readTextFile(root + "/out/inventory");
    assertEquals(rows.trim().split("\n").length, 6);
    for (const path of ['"after\\tname"', "before", "mode", "binary", "empty"]) {
      assertStringIncludes(rows, " " + path + "\n");
    }
    const check = async (text: string) => {
      await Deno.writeTextFile(root + "/ledger", text);
      return await $`${Deno.execPath()} run -A ${script} check ranges ledger`.cwd(root).quiet().noThrow();
    };
    assertStringIncludes((await check(rows)).stderr, "expected done");
    const partial = rows.split("\n")[0] + "\ndone H1-4 first four";
    const result = await check(partial);
    assertEquals(result.code, 1);
    assertEquals(JSON.parse(result.stdout).missing, ["H5"]);
    assertEquals((await check(partial + "\ndone H5 last")).code, 0);
  } finally {
    await Deno.remove(root, { recursive: true });
  }
});
