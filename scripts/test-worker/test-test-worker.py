"""Drive the real test-worker client and runner against a local SSH stand-in.

The fake worker has its own home and accepts one synthetic destination. Real
bootstrap and Rust/GUI runners are refused before their scripts can run.
"""

import fcntl
import hashlib
import os
from pathlib import Path
import re
import runpy
import select
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import unittest
import uuid


HARNESS = Path(__file__).resolve().parent
WAIT_SECONDS = 12
SSH = """#!/usr/bin/env python3
import os
from pathlib import Path
import sys

args = sys.argv[1:]
while args and args[0] in ("-o", "-l"):
    args = args[2:]
if not args or args[0] != "fixture-worker":
    sys.exit("fake ssh refuses every destination except fixture-worker")
home = Path(os.environ["FIXTURE_WORKER_HOME"])
command = " ".join(args[1:])
# Only the fixed launcher prefix needs inspecting. Bash handles its quoted payload verbatim.
words = command.split(maxsplit=5)
if not words or words[0] not in ("bash", "flock", "mkdir", "rm", "rsync", "test"):
    sys.exit("fake ssh refuses the worker command")
if words[0] == "rsync" and "/out/" in command and (home / "break-copy").exists():
    sys.exit("fixture broke evidence transport")
if words[0] == "bash" and words[1] not in ("-s", "-c"):
    script = home / words[1]
    if script.name != "with-lock.sh" or words[4] not in ("bootstrap", "run"):
        sys.exit("fake ssh refuses the real bootstrap or Rust/GUI runner")
    if not (script.parent / "bootstrap.sh").read_text().startswith("#!/bin/bash\\n# local stand-in"):
        sys.exit("fake ssh refuses to start with a real bootstrap script")
os.chdir(home)
os.execve("/bin/bash", ["/bin/bash", "-c", command], {**os.environ, "HOME": str(home)})
"""
FLOCK = """#!/bin/bash
# Show that an admission attempt actually found the held bootstrap lease.
case "$*" in
"8" | "-w 300 8")
  if [ -e "$HOME/hold-bootstrap" ] && [ ! -e "$HOME/release-bootstrap" ]; then
    if "$FIXTURE_FLOCK" -n 8; then
      "$FIXTURE_FLOCK" -u 8
    else
      printf '%s\\n' "$*" >>"$HOME/bootstrap-blocked"
    fi
  fi
  ;;
esac
# Model the transfer completing between the stale-directory scan and the lease attempt.
if [ "$1" = -n ] && [ -f "$HOME/refresh-stage" ] && [ "${2:-}" = "$(cat "$HOME/refresh-stage")/.lock" ]; then
  touch "$(cat "$HOME/refresh-stage")"
fi
exec "$FIXTURE_FLOCK" "$@"
"""
BOOTSTRAP = """#!/bin/bash
# local stand-in
set -uo pipefail
stage=$(dirname "$(dirname "$0")")
printf '%s\\n' "${stage##*/}" >>"$HOME/bootstrap-entered"
while [ -f "$HOME/hold-bootstrap" ] && [ ! -f "$HOME/release-bootstrap" ]; do
  sleep 0.02
done
if [ -f "$HOME/leave-child" ]; then
  sleep 60 </dev/null >/dev/null 2>&1 &
  echo "$!" >"$HOME/bootstrap-child"
fi
sha256sum "$0" | cut -d' ' -f1 >"$HOME/farhelm-test-worker/bootstrapped"
"""
BLOCKING_RUN = """
printf '%s\n' "$$" >"$1"
while [ ! -e "$2" ]; do sleep 0.02; done
cat payload
"""


def digest(*roots):
    """Fingerprint the installed source, Git snapshot and tools, including their timestamps."""
    fingerprint = hashlib.sha256()
    for root in roots:
        paths = [root, *sorted(root.rglob("*"))] if root.is_dir() else [root]
        for path in paths:
            if path.is_file() and "target" not in path.relative_to(root).parts:
                fingerprint.update(os.fsencode(path))
                fingerprint.update(str(path.stat().st_mtime_ns).encode())
                fingerprint.update(path.read_bytes())
    return fingerprint.hexdigest()


class WorkloadStatTest(unittest.TestCase):
    def test_zombie_main_thread_does_not_hide_its_live_threads(self):
        """Check the proc stat shape for a process whose main thread has called pthread_exit."""
        is_live_group_member = runpy.run_path(str(HARNESS / "remote/run-workload.py"))["is_live_group_member"]
        fields = ["Z", "1", "456", *["0"] * 14, "2"]
        self.assertTrue(is_live_group_member("123 (thread) name) " + " ".join(fields), 456))
        self.assertFalse(is_live_group_member("123 (thread) name) " + " ".join(fields), 457))
        fields[17] = "1"
        self.assertFalse(is_live_group_member("123 (thread) name) " + " ".join(fields), 456))


DISK_STUBS = {
    # Sizes come from the fixture's environment and from what is left of the build output: rustc's incremental caches
    # under target/ account for FIXTURE_INCREMENTAL_GB, the rest of target/ for FIXTURE_REST_GB and a vendored crate's
    # own target/ for FIXTURE_VENDOR_GB, so pruning and removing change what is measured. FIXTURE_DF_BROKEN makes df
    # print nothing.
    "own": """#!/bin/bash
own=0
[ "${PWD##*/}" = src ] || { echo "size stub run outside a tree: $PWD" >&2; exit 1; }
[ -d target ] && own=$FIXTURE_REST_GB
[ -d target/debug/incremental ] && own=$((own + FIXTURE_INCREMENTAL_GB))
[ -d vendor/crate/target ] && own=$((own + FIXTURE_VENDOR_GB))
echo "$own"
""",
    "du": '#!/bin/bash\nprintf "%sG\\ttotal\\n" "$(own)"\n',
    "df": """#!/bin/bash
[ -n "${FIXTURE_DF_BROKEN:-}" ] && exit 1
own=$(own)
for sibling in ../../*/src/target; do
  [ -d "$sibling" ] && [ ! "$sibling" -ef target ] && own=$((own + FIXTURE_SIBLING_GB))
done
case "$*" in
*avail*) printf "Avail\\n %sG\\n" "$((FIXTURE_DISK_GB - FIXTURE_OTHERS_GB - own))" ;;
*used*) printf "Used\\n %sG\\n" "$((FIXTURE_OTHERS_GB + own))" ;;
esac
""",
    # The guard removes build output itself; cargo must never be needed for it.
    "cargo": '#!/bin/bash\necho "cargo $*" >>"$FIXTURE_LOG"\nexit 0\n',
}


class DiskGuardTest(unittest.TestCase):
    """The worker's disk guard (`keep_disk_free` in remote/env.sh) against stand-in df, du and cargo.

    Why: a checkout reused round after round grows its own build output until a build runs out of space halfway, which
    then looks like the worker's problem (the landing monitor's own tree filled a 135 GB disk on 2026-11-23). The guard
    must hold each checkout to its own share and clean up after itself, cheapest first, and blame the rest of the disk
    only when the room is still missing with this checkout's build output gone.
    """

    def guard(self, *, incremental, rest, others, vendor=0, disk=135, df_broken=False, siblings=(), locked=(), stop=False):
        """Run keep_disk_free in a tree whose build output measures `incremental` + `rest` GB under target/ and `vendor`
        GB under a vendored crate's target/, on a `disk` GB file system that other workloads fill with `others` GB.

        Returns its output (with a final `status=N` line), the cargo commands it ran, and the paths left of the build
        output, relative to the tree (an empty list once it is all gone). A file outside the build output is placed in
        the tree too, and every test checks that it survives.

        `siblings` names other checkouts on the worker, least recently used first, each with 40 GB of build output; the
        guard is then told where the trees are, as the worker's runners do. Those in `locked` are held by a run. The
        names of the siblings that kept their output are left in `self.kept`. With `stop`, the first `rm` of a
        whole build output gets Stop's
        TERM in the shell that runs it, and the caller ignores it, as the runners' trap has the same effect."""
        root = Path(self.enterContext(tempfile.TemporaryDirectory(prefix="fh-disk-guard.")))
        stubs = root / "bin"
        stubs.mkdir()
        for name, content in DISK_STUBS.items():
            (stubs / name).write_text(content)
            (stubs / name).chmod(0o700)
        tree = root / "worker/mine/src"
        for age, name in enumerate(reversed(siblings), start=1):
            other = root / "worker" / name
            (other / "src/target/debug").mkdir(parents=True)
            (other / "src/lib.rs").write_text("// source, never build output\n")
            (other / "lock").touch()
            (other / "out").mkdir()
            os.utime(other / "out", (1_700_000_000 - age, 1_700_000_000 - age))
            # The tree's own time runs the other way: only the evidence directory says when a checkout last ran.
            os.utime(other, (1_600_000_000 + age, 1_600_000_000 + age))
            if name in locked:
                holder = self.enterContext((other / "lock").open())
                fcntl.flock(holder, fcntl.LOCK_EX)
        (tree / "target/debug/incremental/crate-1").mkdir(parents=True)
        (tree / "target/debug/deps").mkdir(parents=True)
        (tree / "vendor/crate/target/debug").mkdir(parents=True)
        (tree / "vendor/crate/src").mkdir(parents=True)
        (tree / "vendor/crate/src/lib.rs").write_text("// source, never build output\n")
        log = root / "cargo.log"
        log.touch()
        env = {
            "PATH": f"{stubs}:{os.defpath}",
            "HOME": str(root),
            "FIXTURE_INCREMENTAL_GB": str(incremental),
            "FIXTURE_REST_GB": str(rest),
            "FIXTURE_VENDOR_GB": str(vendor),
            "FIXTURE_OTHERS_GB": str(others),
            "FIXTURE_DISK_GB": str(disk),
            "FIXTURE_LOG": str(log),
            "FIXTURE_SIBLING_GB": "40",
        }
        if df_broken:
            env["FIXTURE_DF_BROKEN"] = "1"
        if stop:
            (stubs / "rm").write_text(
                '#!/bin/bash\n[[ -e "$HOME/stopped" || "$*" = *incremental* ]] || { : >"$HOME/stopped"; kill -TERM "$PPID"; exit 1; }\n'
                'exec /bin/rm "$@"\n'
            )
            (stubs / "rm").chmod(0o700)
        # A trap that runs a command, unlike an empty one, is not inherited by subshells: the runners' has that shape.
        script = f'trap : TERM; . "{HARNESS / "remote" / "env.sh"}"; keep_disk_free {root / "worker" if siblings else ""}; echo "status=$?"'
        result = subprocess.run(
            ["bash", "-c", script], cwd=tree, env=env, capture_output=True, text=True, timeout=WAIT_SECONDS
        )
        self.assertEqual((root / "stopped").exists(), stop, "premise: Stop arrives during a cleanup")
        self.assertTrue((tree / "vendor/crate/src/lib.rs").exists(), "only build output may ever be removed")
        for name in siblings:
            self.assertTrue((root / "worker" / name / "src/lib.rs").exists(), "only build output may ever be removed")
        self.kept = [name for name in siblings if (root / "worker" / name / "src/target").exists()]
        left = sorted(
            str(p.relative_to(tree))
            for top in (tree / "target", tree / "vendor/crate/target")
            if top.exists()
            for p in [top, *top.rglob("*")]
        )
        return result.stdout, log.read_text().split("\n")[:-1], left

    def test_a_tree_within_its_budget_with_room_to_build_is_left_alone(self):
        """Spec: 40 GB of build output (under the 60 GB budget) with 95 GB free: nothing is removed, cargo never runs,
        and the summary line states the free space and the output's size."""
        out, cargo, left = self.guard(incremental=20, rest=20, others=0)
        self.assertIn("disk: 95 GB free; this checkout's build output is 40 GB\n", out)
        self.assertIn("status=0", out)
        self.assertEqual(cargo, [])
        self.assertIn("target/debug/incremental", left)

    def test_a_tree_over_its_budget_drops_incremental_caches_before_anything_else(self):
        """Spec: 70 GB of build output (over budget) of which 50 GB are incremental caches, on an otherwise empty disk:
        the caches go, the compiled dependencies stay, and the run proceeds."""
        out, cargo, left = self.guard(incremental=50, rest=20, others=0)
        self.assertIn("this checkout's build output is 20 GB (its incremental caches were removed first)", out)
        self.assertIn("status=0", out)
        self.assertEqual(cargo, [])
        self.assertNotIn("target/debug/incremental", left)
        self.assertIn("target/debug/deps", left)

    def test_a_disk_short_of_room_drops_incremental_caches_even_within_budget(self):
        """Spec: 40 GB of build output (within budget) but only 35 GB free because others use 60 GB: dropping the 20 GB
        of incremental caches makes the 55 GB of room, so that is all that goes and the run proceeds. Why: free space
        alone must trigger the cleanup; the budget is not the only reason to clean."""
        out, cargo, left = self.guard(incremental=20, rest=20, others=60)
        self.assertIn("disk: 55 GB free; this checkout's build output is 20 GB (its incremental caches were removed", out)
        self.assertIn("status=0", out)
        self.assertIn("target/debug/deps", left)

    def test_a_tree_still_over_budget_after_pruning_loses_all_its_build_output(self):
        """Spec: 75 GB of build output with only 5 GB in incremental caches: pruning is not enough, so target/ is
        removed, without needing cargo, and the run proceeds with room to build."""
        out, cargo, left = self.guard(incremental=5, rest=70, others=0)
        self.assertIn("this checkout's build output is 0 GB (its build output was removed first)", out)
        self.assertIn("status=0", out)
        self.assertEqual(cargo, [])
        self.assertEqual(left, [])

    def test_vendored_crates_build_output_counts_as_this_checkouts(self):
        """Spec: 10 GB under target/ and 60 GB under a vendored crate's own target/ is 70 GB of this checkout's build
        output, over budget: it is cleaned like target/, and the crate's sources stay. Why: the vendored crates build
        outside the workspace; leaving their output out would let it grow unchecked and be blamed on other workloads."""
        out, cargo, left = self.guard(incremental=0, rest=10, vendor=60, others=0)
        self.assertIn("this checkout's build output is 0 GB (its build output was removed first)", out)
        self.assertIn("status=0", out)
        self.assertEqual(left, [])

    def test_a_disk_full_of_other_workloads_stops_the_run_after_cleaning_only_this_tree(self):
        """Spec: a small 10 GB tree on a disk others fill with 100 GB: this checkout removes its own output first, then,
        still short of room for a build, says how much the rest of the disk uses and returns 1 so the run stops before
        a build fails halfway. Why: only then is a full disk someone else's problem worth telling the maintainer."""
        out, cargo, left = self.guard(incremental=5, rest=5, others=100)
        self.assertIn("disk: FULL BY OTHER WORKLOADS", out)
        self.assertIn("other trees and files on the worker use 100 GB", out)
        self.assertIn("status=1", out)
        self.assertEqual(left, [])

    def test_idle_checkouts_give_up_their_output_before_this_one(self):
        """Spec: a 30 GB tree beside two idle checkouts of 40 GB each leaves 25 GB free. Dropping the incremental caches
        makes it 35; removing the least recently used checkout's output makes it 75, so the other checkout and this
        tree's compiled dependencies stay. Why: with several checkouts taking turns, a run that only ever cleaned itself
        would build cold every time, and with enough of them none could run at all."""
        out, _, left = self.guard(incremental=10, rest=20, others=0, siblings=("z-old", "a-recent"))
        self.assertEqual(self.kept, ["a-recent"])
        self.assertIn("removed the build output of idle checkouts: z-old\n", out)
        self.assertNotIn("in use", out)
        self.assertIn("disk: 75 GB free; this checkout's build output is 20 GB", out)
        self.assertIn("status=0", out)
        self.assertIn("target/debug/deps", left)

    def test_a_checkout_with_a_run_keeps_its_output(self):
        """Spec: the same disk with the least recently used checkout locked by a run: it is passed over and the other one
        is cleaned. Why: a checkout with an older version of the harness can still be building there, and removing a
        running build's output would fail it."""
        out, _, _ = self.guard(incremental=10, rest=20, others=0, siblings=("z-old", "a-recent"), locked=("z-old",))
        self.assertEqual(self.kept, ["z-old"])
        self.assertIn("idle checkouts: a-recent\n", out)
        self.assertIn("left the build output of checkouts in use: z-old\n", out)
        self.assertIn("status=0", out)

    def test_stop_ends_the_reclaiming_of_other_checkouts(self):
        """Spec: Stop's signal arrives while the first of three idle checkouts is being cleaned; the others keep their
        output. Why: the signal ends only the subshell that cleans, and a loop that carried on would cost every other
        checkout a cold build for a run nobody wants any more."""
        out, _, _ = self.guard(incremental=0, rest=0, others=10, disk=135, siblings=("a", "b", "c"), stop=True)
        self.assertEqual(self.kept, ["a", "b", "c"], out)

    def test_a_tree_over_its_budget_cleans_only_itself(self):
        """Spec: a tree over its own budget beside an idle one, on a disk short of room, removes its own output, which
        frees enough by itself, and leaves the other alone. Why: cleaning both would turn one cold build into two."""
        out, _, left = self.guard(incremental=5, rest=70, others=10, siblings=("old",))
        self.assertEqual(self.kept, ["old"])
        self.assertNotIn("idle checkouts", out)
        self.assertEqual(left, [])

    def test_a_disk_reading_that_fails_removes_nothing(self):
        """Spec: when df prints nothing, the guard says the free space is unknown, removes nothing and lets the run
        proceed. Why: reading a failed df as zero free would wipe a healthy tree and blame other workloads."""
        out, cargo, left = self.guard(incremental=50, rest=20, others=0, df_broken=True)
        self.assertIn("disk: free space unknown", out)
        self.assertIn("status=0", out)
        self.assertIn("target/debug/incremental", left)


@unittest.skipUnless(
    all(shutil.which(name, path=os.defpath) for name in ("setsid", "flock", "rsync")), "Linux worker tools required",
)
class WorkerTest(unittest.TestCase):
    """Each test owns the checkouts, worker home, running commands, and their cleanup signals."""

    def setUp(self):
        self.root = Path(self.enterContext(tempfile.TemporaryDirectory(prefix="fh-test-worker.")))
        self.home = self.root / "worker"
        self.home.mkdir()
        self.worker = self.home / "farhelm-test-worker"
        fake_bin = self.root / "bin"
        fake_bin.mkdir()
        self.executable(fake_bin / "ssh", SSH)
        self.executable(fake_bin / "flock", FLOCK)
        for name in ("sudo", "cargo", "rustup", "systemctl", "podman", "tailscale"):
            self.executable(fake_bin / name, '#!/bin/bash\nprintf "%s\\n" "$0" >>"$FIXTURE_WORKER_HOME/unsafe"\nexit 99\n')
        # Every run checks the disk first (`keep_disk_free`); report ample room so these tests never depend on how full
        # the machine running them is, and so its cleanup (which would call the refused cargo above) never starts.
        # A test that sets `short-disk` gets a disk that is short of room for as long as that directory exists.
        self.executable(fake_bin / "df", """#!/bin/bash
free=500
[ -f "$HOME/short-disk" ] && [ -d "$(cat "$HOME/short-disk")" ] && free=10
printf "Avail\\n %sG\\n" "$free"
""")
        self.config = self.root / "test-worker.conf"
        self.config.write_text("destination=fixture-worker\n")
        self.env = {
            "PATH": f"{fake_bin}:{os.defpath}",
            "HOME": str(self.root),
            "FIXTURE_WORKER_HOME": str(self.home),
            "FIXTURE_FLOCK": shutil.which("flock", path=os.defpath),
            "GIT_CONFIG_NOSYSTEM": "1",
            "GIT_CONFIG_GLOBAL": os.devnull,
        }
        self.release_paths = [self.home / "release-bootstrap"]
        self.children = []
        self.addCleanup(self.finish_owned_jobs)

    @staticmethod
    def executable(path, content):
        path.write_text(content)
        path.chmod(0o700)

    def fixture(self, parent, tree, payload):
        """Two different worktrees may map to the same checkout name on the worker."""
        checkout = self.root / parent / tree
        checkout.mkdir(parents=True)
        (checkout / "payload").write_text(payload + "\n")
        stable = checkout / "stable.txt"
        stable.write_text("incremental input\n")
        os.utime(stable, (1_700_000_002, 1_700_000_002))
        (checkout / ".gitignore").write_text("target/\n")
        git = ["git", "-C", str(checkout)]
        subprocess.run([*git, "init", "-q"], check=True, env=self.env, timeout=WAIT_SECONDS)
        subprocess.run([*git, "add", "."], check=True, env=self.env, timeout=WAIT_SECONDS)
        subprocess.run(
            [*git, "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "commit", "-qm", "fixture"],
            check=True, env=self.env, timeout=WAIT_SECONDS,
        )
        tools = shutil.copytree(HARNESS, checkout / "tools", ignore=shutil.ignore_patterns("__pycache__"))
        self.executable(tools / "remote" / "bootstrap.sh", BOOTSTRAP)
        return checkout

    def start(self, checkout, *args):
        argv = ["bash", str(checkout / "tools/test-worker.sh"), args[0], "--checkout", str(checkout),
                "--config", str(self.config), *map(str, args[1:])]
        log = self.root / f"driver-{len(self.children)}.log"
        with log.open("wb") as output:
            process = subprocess.Popen(
                argv, cwd=checkout, env=self.env, stdout=output, stderr=subprocess.STDOUT, start_new_session=True,
            )
        self.children.append((process, log))
        return process, log

    def run_to_exit(self, checkout, *args, expected=0):
        return self.join(self.start(checkout, *args), expected)

    def join(self, job, expected, timeout=WAIT_SECONDS):
        process, log = job
        try:
            status = process.wait(timeout)
        except subprocess.TimeoutExpired:
            self.fail(f"driver is still running after {timeout}s: {log.read_text()}")
        output = log.read_text()
        self.assertEqual(status, expected, output)
        return output

    def finish_owned_jobs(self):
        """Release fixtures even after a failed assertion so a detached test cannot outlive its home."""
        for path in self.release_paths:
            path.touch(exist_ok=True)
        for process, _ in self.children:
            try:
                process.wait(2)
            except subprocess.TimeoutExpired:
                os.killpg(process.pid, signal.SIGTERM)
                process.wait(WAIT_SECONDS)
        self.wait_for(lambda: not list(self.worker.glob("*/lock.id")), "owned worker runs to leave their tree locks")
        self.assertFalse((self.home / "unsafe").exists(), "the stand-in reached a host prerequisite command")

    def wait_for(self, predicate, description, job=None):
        """Wait for fixture-visible readiness, preserving diagnostics from the live driver on failure."""
        deadline = time.monotonic() + WAIT_SECONDS
        while not predicate():
            if job and job[0].poll() is not None:
                self.fail(f"driver exited waiting for {description}: {job[1].read_text()}")
            if time.monotonic() >= deadline:
                details = job[1].read_text() if job else ""
                self.fail(f"timed out waiting for {description}: {details}")
            time.sleep(0.01)  # Bound polling of the filesystem readiness markers.

    def invocation(self, output):
        match = re.search(r"test-worker: invocation ([0-9a-f-]+)", output)
        self.assertIsNotNone(match, output)
        return match[1]

    def blocked_run(self, checkout, name):
        ready = self.root / f"{name}.ready"
        release = self.root / f"{name}.release"
        self.release_paths.append(release)
        job = self.start(checkout, "run", "--out", self.root / f"{name}.out", "--",
                         "bash", "-c", BLOCKING_RUN, "--", ready, release)
        self.wait_for(lambda: ready.exists() and ready.read_text().strip().isdigit(), "runner marker", job)
        invocation = self.invocation(job[1].read_text())
        os.kill(int(ready.read_text()), 0)
        return job, invocation, release

    def test_relative_status_uses_the_same_checkout_lock(self):
        """Dot paths share the named tree's lock, and a named tree remains queryable without a local checkout."""
        checkout = self.fixture("first", "checkout", "fixture source")
        job, invocation, release = self.blocked_run(checkout, "relative")
        try:
            absolute = self.run_to_exit(checkout, "status")
            self.assertIn(invocation, absolute)
            self.assertEqual(self.run_to_exit(checkout, "status", "--checkout", "."), absolute)
            absent = self.root / "removed" / checkout.name
            self.assertFalse(absent.exists())
            self.assertEqual(self.run_to_exit(checkout, "status", "--checkout", absent), absolute)
        finally:
            release.touch()
            self.join(job, 0)

    def test_busy_request_cannot_touch_detached_source_or_evidence(self):
        """Hash the admitted run against a changed rival, then collect it after the client disconnects."""
        first = self.fixture("first", "tree", "first payload")
        second = self.fixture("second", "tree", "other payload")
        with (second / "tools/remote/env.sh").open("a") as tool:
            tool.write("# changed tool in the rejected invocation\n")
        job, active, release = self.blocked_run(first, "owned")
        tree = self.worker / "tree"
        paths = (tree / "src", tree / "source.txt", tree / "synced.list", tree / "stage" / active / "tools")
        self.assertEqual((tree / "lock.id").read_text().strip(), active)
        self.assertEqual((tree / "src/payload").read_text(), "first payload\n")
        self.assertTrue((tree / "src/.git/HEAD").is_file())
        before = digest(*paths)
        owned_out = self.root / "owned.out"
        owned_stamp = (owned_out / "invocation.txt").read_text()
        reuse = self.run_to_exit(second, "run", "--out", owned_out, "--", "false", expected=75)
        self.assertIn("output directory", reuse)
        self.assertEqual((owned_out / "invocation.txt").read_text(), owned_stamp)

        os.killpg(job[0].pid, signal.SIGTERM)
        self.join(job, 143)
        self.assertIn(active, self.run_to_exit(first, "status"))

        out = self.root / "reused"
        out.mkdir()
        (out / "runs.tar.gz").write_text("old failure evidence")
        (out / "notes").write_text("user file")
        busy = self.run_to_exit(second, "run", "--out", out, "--", "false", expected=75)
        refused = self.invocation(busy)
        self.assertIn(active, busy)
        self.assertIn("is in use by", busy, "this checkout's own run, not another's")
        self.assertNotEqual(active, refused)
        self.assertEqual(digest(*paths), before)
        self.assertFalse((tree / "stage" / refused).exists())
        self.assertFalse((tree / "out" / refused).exists())
        self.assertEqual({p.name for p in out.iterdir()}, {"notes", "invocation.txt"})
        self.assertIn(f"invocation: {refused}", (out / "invocation.txt").read_text())

        pending = self.run_to_exit(first, "collect", "--out", out, active, expected=75)
        self.assertIn("still running", pending)
        self.assertFalse((out / "console.log").exists())
        release.touch()
        self.wait_for(lambda: (tree / "out" / active / "finished").exists(), "detached evidence to finish")
        self.wait_for(lambda: not (tree / "lock.id").exists(), "detached run to release the tree")
        mtime = (tree / "src/stable.txt").stat().st_mtime_ns
        self.assertEqual(mtime, (first / "stable.txt").stat().st_mtime_ns)

        # Admit another run before collection. Its output must never replace the original's evidence.
        later = self.run_to_exit(second, "run", "--out", self.root / "later", "--", "cat", "payload")
        self.assertIn("other payload", later)
        self.assertEqual((tree / "src/stable.txt").stat().st_mtime_ns, mtime)
        self.run_to_exit(first, "collect", "--out", out, active)
        self.assertEqual((out / "console.log").read_text(), "first payload\n")
        self.assertIn((tree / "out" / active / "source").read_text().strip(), (out / "invocation.txt").read_text())
        self.assertEqual((out / "notes").read_text(), "user file")

    def test_bootstrap_and_running_tests_have_distinct_worker_admission(self):
        """A run holds a shared lease across its work. Standalone bootstraps queue only with other setup."""
        first = self.fixture("first", "tree-a", "one")
        second = self.fixture("second", "tree-b", "two")
        job, active, release = self.blocked_run(first, "active")
        busy = self.run_to_exit(second, "bootstrap", expected=75)
        self.assertIn(f"tree-a run {active}", busy)
        self.assertIn("status or stop", busy)
        release.touch()
        self.join(job, 0)

        (self.home / "hold-bootstrap").touch()
        entered = self.home / "bootstrap-entered"
        count = len(entered.read_text().splitlines())
        boot_a = self.start(first, "bootstrap")
        self.wait_for(lambda: len(entered.read_text().splitlines()) == count + 1, "first held bootstrap", boot_a)
        boot_b = self.start(second, "bootstrap")
        blocked = self.home / "bootstrap-blocked"
        self.wait_for(lambda: blocked.is_file() and "8" in blocked.read_text().splitlines(),
                      "second bootstrap to find the held setup lock", boot_b)
        next_id = self.invocation(boot_b[1].read_text())
        self.assertNotIn(next_id, entered.read_text(), "bootstrap ran while another setup was held")
        (self.home / "release-bootstrap").touch()
        self.join(boot_a, 0)
        self.join(boot_b, 0)
        self.assertIn(next_id, entered.read_text())

        (self.home / "release-bootstrap").unlink()
        count = len(entered.read_text().splitlines())
        boot = self.start(first, "bootstrap")
        self.wait_for(lambda: len(entered.read_text().splitlines()) == count + 1, "exclusive setup to start", boot)
        waiting = self.start(second, "run", "--out", self.root / "after-bootstrap", "--", "cat", "payload")
        tree = self.worker / "tree-b"
        self.wait_for(lambda: "-w 300 8" in blocked.read_text().splitlines(),
                      "run to find the held setup lock", waiting)
        self.assertTrue((tree / "lock.holder").is_file())
        self.assertFalse((tree / "src/payload").exists(), "source installed before worker admission")
        (self.home / "release-bootstrap").touch()
        self.join(boot, 0)
        self.assertIn("two", self.join(waiting, 0))

    def test_prune_keeps_newest_and_respects_a_live_staging_lease(self):
        """Retention bounds old output while an upload with an old directory timestamp keeps its stage."""
        checkout = self.fixture("first", "tree", "new")
        tree = self.worker / "tree"
        old_ids = [str(uuid.uuid4()) for _ in range(20)]
        now = int(time.time())
        for index, invocation in enumerate(old_ids):
            result = tree / "out" / invocation
            result.mkdir(parents=True)
            (result / "finished").write_text("0\n")
            os.utime(result, (now - 100 + index, now - 100 + index))
        live = tree / "stage" / str(uuid.uuid4())
        abandoned = tree / "stage" / str(uuid.uuid4())
        refreshed = tree / "stage" / str(uuid.uuid4())
        for stage in (live, abandoned, refreshed):
            stage.mkdir(parents=True)
            (stage / ".lock").touch()
            os.utime(stage, (now - 180_000, now - 180_000))
        (self.home / "refresh-stage").write_text(str(refreshed))
        with (live / ".lock").open() as lease:
            fcntl.flock(lease, fcntl.LOCK_EX)
            job, newest, release = self.blocked_run(checkout, "recent")
            self.assertTrue(live.is_dir())
            self.assertTrue(refreshed.is_dir())
            self.assertGreater(refreshed.stat().st_mtime, now - 5)
            self.assertFalse(abandoned.exists())
            self.assertEqual({path.name for path in (tree / "out").iterdir()}, {*old_ids, newest})
            release.touch()
            self.join(job, 0)
            self.assertEqual({path.name for path in (tree / "out").iterdir()}, {*old_ids[1:], newest})
        out = self.root / "recent.out"
        gone = self.run_to_exit(checkout, "collect", "--out", out, old_ids[0], expected=1)
        self.assertIn("unknown or pruned invocation", gone)
        self.assertFalse((out / "summary.txt").exists())

    def test_stop_during_preparation_does_not_replace_an_evidence_slot(self):
        """A canceled fixture must not use up the history slot of a real test that can still be collected."""
        checkout = self.fixture("first", "tree", "new")
        tree = self.worker / "tree"
        prior = {str(uuid.uuid4()) for _ in range(20)}
        for invocation in prior:
            result = tree / "out" / invocation
            result.mkdir(parents=True)
            (result / "finished").write_text("0\n")
        (self.home / "hold-bootstrap").touch()
        ran = self.root / "unexpected-start"
        job = self.start(checkout, "run", "--out", self.root / "canceled", "--", "touch", ran)
        ready = self.home / "bootstrap-entered"
        self.wait_for(lambda: ready.exists() and ready.stat().st_size, "owned bootstrap to block", job)
        self.assertEqual((tree / "lock.id").read_text().strip(), ready.read_text().strip())

        self.assertIn("during preparation", self.run_to_exit(checkout, "stop"))
        (self.home / "release-bootstrap").touch()
        self.join(job, 143)

        self.assertFalse(ran.exists())
        self.assertFalse((tree / "src").exists())
        self.assertEqual({path.name for path in (tree / "out").iterdir()}, prior)

    def test_a_descendant_cannot_keep_a_worker_lease_after_its_run(self):
        """A child that inherits descriptors must not keep setup, or the next checkout's run, locked out after the
        command exits."""
        first = self.fixture("first", "tree-a", "one")
        second = self.fixture("second", "tree-b", "two")
        pid_file = self.root / "descendant"
        leak = (
            "import pathlib, subprocess, sys; "
            "p = subprocess.Popen(['sleep', '60'], close_fds=False, start_new_session=True, "
            "stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL); "
            "pathlib.Path(sys.argv[1]).write_text(str(p.pid))"
        )
        job = self.start(first, "run", "--out", self.root / "leak", "--", sys.executable, "-c", leak, pid_file)
        self.wait_for(lambda: pid_file.exists() and pid_file.read_text().isdigit(), "descendant PID", job)
        pid = int(pid_file.read_text())
        self.addCleanup(os.kill, pid, signal.SIGTERM)
        os.kill(pid, 0)
        self.join(job, 0)
        self.run_to_exit(second, "bootstrap")
        self.run_to_exit(second, "run", "--out", self.root / "next", "--", "true")
        os.kill(pid, 0)

    def test_copy_failure_preserves_worker_exit_and_allows_collection(self):
        """The command result survives a transport failure, and collect can retrieve that run's evidence."""
        checkout = self.fixture("first", "tree", "fixture")
        out = self.root / "retry-copy"
        failure = self.home / "break-copy"
        failure.touch()
        result = self.run_to_exit(checkout, "run", "--out", out, "--",
                                  "bash", "-c", "echo retained; exit 7", expected=7)
        invocation = self.invocation(result)
        self.assertIn("could not copy evidence", result)
        self.assertIn("copy failed (command exit 7)", (out / "invocation.txt").read_text())
        self.assertFalse((out / "console.log").exists())
        self.run_to_exit(checkout, "collect", "--out", out, invocation, expected=1)
        self.assertIn("collection copy failed (command exit 7)", (out / "invocation.txt").read_text())
        failure.unlink()
        self.run_to_exit(checkout, "collect", "--out", out, invocation, expected=7)
        self.assertIn("collected (exit 7)", (out / "invocation.txt").read_text())
        self.assertEqual((out / "console.log").read_text(), "retained\n")

    def wait_for_free_worker(self):
        def free():
            with (self.worker / "run.lock").open("a") as lock:
                try:
                    fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
                except BlockingIOError:
                    return False
                return True

        self.wait_for(free, "the run lock to be released")

    def test_a_run_reclaims_an_idle_checkouts_build_output(self):
        """The runner has to tell the disk guard where the other checkouts are, or a full disk stops every run. End to
        end: with the disk short until an idle checkout's `target/` is gone, another checkout's run removes it, names it
        in its summary and goes ahead. The idle checkout's sources stay."""
        idle = self.fixture("first", "tree-a", "one")
        self.run_to_exit(idle, "run", "--out", self.root / "warm", "--", "mkdir", "target")
        output = self.worker / "tree-a/src/target"
        self.assertTrue(output.is_dir(), "premise: the idle checkout has build output")
        (self.home / "short-disk").write_text(str(output))
        second = self.fixture("second", "tree-b", "two")
        result = self.run_to_exit(second, "run", "--out", self.root / "short", "--", "cat", "payload")
        self.assertIn("removed the build output of idle checkouts: tree-a", result)
        self.assertIn("two", result)
        self.assertFalse(output.exists())
        self.assertTrue((self.worker / "tree-a/src/payload").is_file())

    def test_a_checkout_being_reclaimed_is_told_the_worker_is_busy(self):
        """While a run reclaims this checkout's output it holds this checkout's lock too. That is ordinary contention, so
        both a new run and `status` must name the run that has the worker, not an unknown holder of this checkout, which
        agents report to the maintainer as a fault."""
        first = self.fixture("first", "tree-a", "one")
        second = self.fixture("second", "tree-b", "two")
        running, active, release = self.blocked_run(first, "running")
        (self.worker / "tree-b").mkdir()
        with (self.worker / "tree-b/lock").open("w") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX)
            refused = self.run_to_exit(second, "run", "--out", self.root / "refused", "--", "false", expected=75)
            self.assertIn("the worker is busy with another checkout's run", refused)
            self.assertIn(f"tree-a run {active}", refused)
            self.assertIn(f"tree-a run {active}", self.run_to_exit(second, "status"))
        release.touch()
        self.join(running, 0)

    def test_a_killed_controller_does_not_free_the_worker_under_its_workload(self):
        """The workload survives its controller, so the locks must too: another checkout let in would build beside it and
        could remove its output."""
        first = self.fixture("first", "tree-a", "one")
        second = self.fixture("second", "tree-b", "two")
        job, _, release = self.blocked_run(first, "orphan")
        workload = int((self.root / "orphan.ready").read_text())
        pid = workload
        while b"--detached" not in Path(f"/proc/{pid}/cmdline").read_bytes().split(b"\0"):
            pid = int(Path(f"/proc/{pid}/stat").read_text().rpartition(") ")[2].split()[1])
            self.assertGreater(pid, 1, "premise: the workload descends from its controller")
        os.kill(pid, signal.SIGKILL)
        self.join(job, 137)
        # A killed controller cannot clear its receipt, which this fixture's teardown waits for.
        (self.worker / "tree-a/lock.id").unlink()
        os.kill(workload, 0)
        # The checkout's own lock matters too: it is the only one a run of an older version of the harness looks at.
        with (self.worker / "tree-a/lock").open("a") as lock, self.assertRaises(BlockingIOError):
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        refused = self.run_to_exit(second, "run", "--out", self.root / "refused", "--", "false", expected=75)
        self.assertIn("the worker is busy", refused)
        release.touch()
        self.wait_for_free_worker()
        self.assertIn("two", self.run_to_exit(second, "run", "--out", self.root / "after", "--", "cat", "payload"))

    def test_a_child_bootstrap_leaves_behind_does_not_keep_the_worker(self):
        """Setup is started by the controller itself, with every lock open in it. A daemon a package install starts must
        not keep the worker locked after the run."""
        first = self.fixture("first", "tree-a", "one")
        second = self.fixture("second", "tree-b", "two")
        (self.home / "leave-child").touch()
        self.run_to_exit(first, "run", "--out", self.root / "fresh", "--", "true")
        pid = int((self.home / "bootstrap-child").read_text())
        self.addCleanup(os.kill, pid, signal.SIGTERM)
        (self.home / "leave-child").unlink()
        self.run_to_exit(second, "run", "--out", self.root / "next", "--", "true")
        self.run_to_exit(first, "bootstrap")
        self.run_to_exit(first, "run", "--out", self.root / "again", "--", "true")
        os.kill(pid, 0)

    def test_only_one_checkout_runs_at_a_time(self):
        """The worker suits one build, so while one checkout runs, another's run is refused at once with the holder's
        name (its caller then tests elsewhere) and installs nothing. The refused checkout can see who is running, its
        Stop does not reach the other's run, and it is admitted once that run ends."""
        first = self.fixture("first", "tree-a", "one")
        second = self.fixture("second", "tree-b", "two")
        running, active, release = self.blocked_run(first, "running")
        refused = self.run_to_exit(second, "run", "--out", self.root / "refused", "--", "false", expected=75)
        self.assertIn("the worker is busy with another checkout's run", refused)
        self.assertIn(f"tree-a run {active}", refused)
        self.assertFalse((self.worker / "tree-b/src").exists())
        self.assertFalse((self.worker / "tree-b/lock.id").exists())
        self.assertIn(f"tree-a run {active}", self.run_to_exit(second, "status"))
        self.run_to_exit(second, "stop")
        os.kill(int((self.root / "running.ready").read_text()), 0)
        release.touch()
        self.join(running, 0)
        self.assertIn("two", self.run_to_exit(second, "run", "--out", self.root / "admitted", "--", "cat", "payload"))
        self.assertFalse((self.worker / "run.holder").exists())

    def test_stop_keeps_both_leases_through_recorder_teardown(self):
        """A stopped recorder can still use the checkout until it has written its final evidence."""
        first = self.fixture("first", "tree-a", "original")
        second = self.fixture("second", "tree-b", "other tree")
        ready = self.root / "recorder-ready"
        ending = self.root / "recorder-ending"
        release = self.root / "release-recorder"
        self.release_paths.append(release)
        recorder = """
import pathlib, signal, sys, time
ready, ending, release = map(pathlib.Path, sys.argv[1:])
signal.signal(signal.SIGTERM, lambda *_: ending.touch())
ready.touch()
while not release.exists():
    time.sleep(0.01)
print(pathlib.Path("payload").read_text().strip(), flush=True)
"""
        out = self.root / "canceled"
        job = self.start(first, "run", "--out", out, "--", sys.executable, "-c", recorder, ready, ending, release)
        self.wait_for(ready.exists, "foreground recorder to install its signal handler", job)
        active = self.invocation(job[1].read_text())
        stopper = self.start(first, "stop")
        self.wait_for(ending.exists, "recorder to start stopping", stopper)
        busy = self.run_to_exit(first, "run", "--out", self.root / "busy", "--", "false", expected=75)
        self.assertIn(active, busy)
        busy_setup = self.run_to_exit(second, "bootstrap", expected=75)
        self.assertIn(active, busy_setup)
        collecting = self.run_to_exit(first, "collect", "--out", self.root / "early", active, expected=75)
        self.assertIn("still running", collecting)
        self.assertIsNone(stopper[0].poll())
        release.touch()
        self.join(stopper, 0)
        self.join(job, 143)
        self.assertEqual((out / "console.log").read_text(), "original\n")

    def test_forced_stop_leaves_a_collectable_invocation(self):
        """Stop escalates against a same-group child after its foreground shell has exited."""
        checkout = self.fixture("first", "tree", "owned")
        ready = self.root / "forced-ready"
        term_seen = self.root / "forced-term"
        child = """
import os, pathlib, signal, sys, time
ready, term_seen = map(pathlib.Path, sys.argv[1:])
signal.signal(signal.SIGTERM, lambda *_: term_seen.touch())
ready.write_text(str(os.getpid()))
while True:
    time.sleep(0.1)
"""
        # The foreground shell exits on TERM while its ordinary background child continues to use the tree.
        job = self.start(checkout, "run", "--out", self.root / "forced", "--",
                         "bash", "-c", '"$@" & wait', "--", sys.executable, "-c", child, ready, term_seen)
        self.wait_for(lambda: ready.exists() and ready.read_text().isdigit(), "same-group child to start", job)
        invocation = self.invocation(job[1].read_text())
        child_pid = int(ready.read_text())
        pgid = os.getpgid(child_pid)
        self.assertNotEqual(pgid, child_pid)
        child_fd = os.pidfd_open(child_pid)
        self.addCleanup(os.close, child_fd)

        def kill_if_alive():
            """Release only this owned child if an assertion interrupts the fixture."""
            try:
                signal.pidfd_send_signal(child_fd, signal.SIGKILL)
            except ProcessLookupError:
                pass

        self.addCleanup(kill_if_alive)
        stopper = self.start(checkout, "stop")
        self.wait_for(term_seen.exists, "child to acknowledge TERM and remain alive", stopper)

        def runner_exited():
            """Distinguish the leader's exit from the child's still-running teardown."""
            try:
                stat = Path(f"/proc/{pgid}/stat").read_text()
            except FileNotFoundError:
                return True
            return stat.rsplit(") ", 1)[1].split()[0] == "Z"

        self.wait_for(runner_exited, "workload leader to exit before the child", stopper)
        self.assertFalse(select.select([child_fd], [], [], 0)[0])
        tree = self.worker / "tree"
        result = tree / "out" / invocation
        busy = self.run_to_exit(checkout, "run", "--out", self.root / "refused", "--", "false", expected=75)
        self.assertIn(invocation, busy)
        self.assertFalse((result / "finished").exists())
        self.assertIn(invocation, self.join(stopper, 0, timeout=45))
        self.assertTrue(select.select([child_fd], [], [], 0)[0])
        self.join(job, 137)
        self.assertEqual((result / "finished").read_text(), "137\n")
        self.assertFalse((tree / "stage" / invocation).exists())
        self.run_to_exit(checkout, "collect", "--out", self.root / "final", invocation, expected=137)


if __name__ == "__main__":
    unittest.main()
