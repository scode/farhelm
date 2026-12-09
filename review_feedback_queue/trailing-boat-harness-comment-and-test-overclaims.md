# Maintainer tooling: the boat harness's test and reset script claim more than they do

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

Maintainer tooling only. The boat target-directory test's docstring says it pins that an unsafe path is refused before
anything is built, packed or uploaded, but it only exercises the pure helpers, so dropping the up-front check would
still pass. And the sandbox reset script's header says nothing touches `/tmp/farhelm-tmp`, while every reset without
keep-stage deletes, with `sudo rm -rf`, the unpacked checkout stored there and kills processes running from it.

## Details

Bucket: `other`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The 2
sections below are the reviewers' records, copied from their findings logs; line numbers are against the reviewed commit
each names (the tip above unless a section says otherwise).

### The boat target-directory test claims more ordering coverage than it has.

Reviewer record `c18/f1` (finding); location: scripts/boat/boat-tests.ts:937.

Reviewed commit: 4c8d4f33197fea6173f7a1cf24a27f892b443b1b

Reviewer's TLDR: A maintainer who reads the test's docstring would believe the suite guarantees that the boat harness
refuses an unsafe checkout or Cargo target path before it builds, packs or uploads anything. Nothing pins that order. If
the up-front check were dropped or moved, the tests would still pass. The run would then still be refused, but only at
unpack time on the sandbox, after the local build and pack, the multi-gigabyte upload, and a reset.sh that has already
removed the member's previous tree (and with it any staged tree a --reuse-stage rerun was counting on).

The docstring at scripts/boat/boat-tests.ts:937-940 says the test "Pins when a link is made, that a path which would
clobber the source or the tree is refused before anything is packed, and that the command lists what it creates for
reset.sh before creating it". The test body (boat-tests.ts:941-982) calls only `targetAlias` and `unpackCommand`, which
are pure functions. The 'before anything is packed' property lives in the `import.meta.main` block
(boat-tests.ts:846-852, the check at 848-851), which runs `treePathProblem(REPO)` and `targetAlias(REPO, TARGET)` before
`runRust`/`runGui`/`runDocs`. No test covers that block. `unpackCommand` repeats the refusal, but it runs inside
`unpack`, after `packRust`/`packGui`, the `claim`, the `reset.sh` without keep-stage, and the uploads (rustShard at
boat-tests.ts:531-551; runGui at boat-tests.ts:787; docsOnMember at boat-tests.ts:708). To verify, delete lines 848-851
and run `deno test -A scripts/boat/boat-tests.ts`: all 8 tests still pass. Fix: either drop 'before anything is packed'
from the docstring, or move the pre-check into an exported function (for example `preflight(cmd, repo, target)`) that
main calls and the test exercises. Related and also unpinned: the TS `treePathProblem` and reset.sh's `safe_tree_path`,
the two copies of the allowlist guarding root `rm -rf`, which the docstring at boat-tests.ts:351 says apply 'the same
rule'. They agree today, by reading; no test compares them.

Reviewer's suggested bucket: other. This is a test docstring overclaim in maintainer tooling, the code at the tip is
correct, and the harness runs only on the maintainer's request.

Confidence: confirmed (by reading the source; the deletion experiment above was not run).

proposed_drop: none

possible_cover: none

### reset.sh's header comment says it never touches /tmp/farhelm-tmp, but it removes, as root, the checkout tree stored there.

Reviewer record `c18/f2` (finding); location: scripts/boat/sandbox/reset.sh:9.

Reviewed commit: 4c8d4f33197fea6173f7a1cf24a27f892b443b1b

Reviewer's TLDR: A maintainer reading the sandbox reset script's header would conclude that a reset never deletes
anything under /tmp/farhelm-tmp on a sandbox. In fact every reset without keep-stage deletes, with `sudo rm -rf`, the
unpacked checkout (for agent workspaces, `/tmp/farhelm-tmp/<id>/<checkout>`) and its target symlink, and every reset
kills processes running from those paths. Someone relying on the header could put state there that a later reset
destroys, or misjudge what a reset can remove when changing the root-run allowlist.

reset.sh:9-11 reads "Nothing here touches /tmp/farhelm-tmp. Agent checkouts live under it ..., so the unpacked tree sits
there too, and removing it as `user` would take the tree with it ...". The intended meaning is 'reset no longer wipes
/tmp/farhelm-tmp wholesale', but the sentence as written is false at the tip. reset.sh:49-53 pkills
`<recorded path>/debug/` for each recorded tree, and reset.sh:65-70 (the removal at line 69) runs
`sudo -n rm -rf -- "$path"` on each path listed in `$H/stage/tree`. boat-tests.ts `unpackCommand`
(boat-tests.ts:394-415) writes those paths, which for an agent workspace sit under /tmp/farhelm-tmp. The later comment
at reset.sh:59-64 describes the removal correctly, so the two comments contradict each other. Fix: reword the header
along the lines of "Reset never removes /tmp/farhelm-tmp as a whole, only the tree and symlink the last unpack recorded
...".

Reviewer's suggested bucket: other. A comment-accuracy defect in maintainer tooling, with no behavioral effect.

Confidence: confirmed

proposed_drop: none

possible_cover: none
