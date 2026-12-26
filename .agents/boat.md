# Boat sandboxes

NOTE: This is not the default way to work. Use boats only when the maintainer asks for them in the task at hand. For
executors and the landing monitor, the `boats` setting is that request, for all their slow builds and tests, and
`boat_size` the size (`plans/.agents/outside-files.md`, "The maintainer's settings"). Without that, run checks locally
as `.agents/validation.md` describes. The SSH test worker (`.agents/test-worker.md`) is the other remote option.

Boat sandboxes (https://docs.boat.dev) are full Ubuntu 24.04 VMs driven through the `boat` CLI, which must be installed
and signed in. `scripts/boat/boat-tests.ts` (Deno; its header is the command reference) runs work on a pool of them from
the development machine. When the maintainer asks you to use boats, use them for whatever the bottleneck of the work is,
builds included, not only for running tests:

- a lease (`lease`, then any number of `exec` commands) holds one or more boats for a time you choose and runs arbitrary
  commands in a copy of your working copy there, keeping the tree and its Cargo `target/` between commands, so an
  edit-build-test loop, a clippy, a narrow test selection or a workspace test run builds on the boat, incrementally;
- `goldens` runs the GPUI app's screenshot goldens in a leased boat's tree, building the renderer there;
- `rust` runs hash partitions of a nextest archive built locally, one partition per boat, for spreading one test run
  over several boats;
- `gui` runs the GPUI app's end-to-end suites (`scripts/gui-e2e-smoke.py` and `scripts/gui-lifecycle.py`) against
  binaries built locally;
- `docs` runs the docs website's screenshot captures (`scripts/docs-screenshots.sh`), spread over the pool
  (`website/.agents/refreshing.md`, "With N boats").

What stays local: the macro compile-contract test, which resolves crates offline from the local cargo cache and always
fails on a sandbox, and anything that needs the maintainer's GitHub access, which a sandbox never gets
(`scode-ssh-delegate`'s trust rules: no GitHub, cloud or registry credentials on a worker). For the GPUI goldens that is
only fetching the reference pictures, which `goldens` does locally before sending them, and publishing new ones. The
local builds that `rust` and `gui` ship are not on this list: when boats are there to take load off the development
machine, prefer building on the boat with `exec`, and use `rust` only when spreading the tests saves more than its local
archive build costs.

## Choosing by bottleneck

Measured on one `large` boat (8 vCPU, 16 GB, 147 GB disk) in December 2026; one observation each, so treat them as
rough:

- A cold `cargo test --workspace --exclude farhelm-desktop --locked --no-run` took 615 s and left 34 GB of `target/`.
  After an edit to the supervisor, the same build took 78 s. Building only `-p farhelm-supervisor`'s tests cold took 143
  s and 7 GB, because feature unification differs from the workspace build's, so a narrower build next to a workspace
  one is not free.
- `cargo build --locked -p farhelm-supervisor` through `exec` took 32 s cold, 5 s after a one-line edit (only the
  supervisor recompiled) and under a second with nothing changed.
- 119 GB were free after bootstrap. One warm tree, even a full workspace build, fits comfortably; two do not fit
  reliably, which is why a boat holds one tree at a time.

So: when the local machine is the bottleneck for building (it is shared and often loaded), lease a boat and build there,
then run the tests in the same tree. When the bottleneck is test time over a large selection, `rust` spreads one archive
over several boats. A boat's single run of the whole workspace suite took about nine and a half minutes in November
2026, built locally.

## Cost rules, and why the pool exists

Boat charges for every sandbox start, not only for running time: the account's plan includes a number of starts per
rolling minute, hour and day, and starts beyond those cost money or are refused. Running time is cheap (a `large`
sandbox costs about 7 cents an hour). A sandbox does not stop when idle; it runs until deleted or until its hard
deadline (its TTL, counted from creation), which stops it even in the middle of a command and loses its disk.

So the harness keeps a pool: the first claim that needs a member creates and bootstraps it once, every later run resets
and reuses it, and `down` deletes them all. A create happens only when `boat limits` says the start is free; otherwise
the harness reports it and creates nothing. Every run and lease pushes a member's deadline out (to three hours, or past
the lease's expiry) when less is left. A member whose state boat reports as neither running nor gone for good (a
transient or error state) stays in the pool, where `status` shows it and `down` deletes it, but no claim uses it.

- Stay within the budget the maintainer gave (`--budget`, default 4) and the size they asked for (`--type`, default
  `large`).
- Name owned sandboxes with a prefix of your own (`--prefix`, default `farhelm-boat-<checkout>-`). Every member is
  recorded in `<scratch>/pool.json` when it is created. A sandbox the pool does not list belongs to someone else: never
  run anything on it, extend it or delete it, whatever its name.
- Delete the pool (`down`) when the work that needed it is over and nothing is expected to need it within about 25
  minutes (a `large` sandbox idling that long costs about one paid start), and always before the session ends. `down`
  refuses while a lease is unexpired or a command is running on a member (`--force` overrides), and prints any member
  that is still present afterwards; report those.
- Agents that should share boats give the same `--scratch`: one scratch is one pool, and claims and leases coordinate
  through kernel locks and records there, so two runs never use one member at once. Different scratches are different
  pools that know nothing of each other. A sandbox whose exec ended without boat's exit frame may still be running that
  command, so the harness deletes it instead of reusing it. Use a fresh scratch rather than one an older version of the
  harness used: the older one kept pid files under other names, and the two do not coordinate.

## Leases and exec

A lease is an explicit hold on members, for a duration you choose from what you know about the work: an hour for a fix
with a few build-test rounds, four for a long session. While it is unexpired no other claim or lease takes its members.
When it expires or is released, the members stay in the pool with their trees, and the next lease from the same checkout
gets them back first, warm, unless another run has taken them since.

- `scripts/boat/boat-tests.ts lease --scratch <dir> --minutes <m> [--count <n>] [--label <text>] [--disposable]` holds
  `n` members (default 1) for `m` minutes (required, at most 240) and prints the lease id and each member, warm or cold.
  It prefers members holding this checkout's warm tree, then empty ones, and takes one holding another checkout's tree
  or a staged Rust archive last. It fails, holding nothing, when the budget has no room.
- `renew --lease <id> --minutes <m>` sets an unexpired lease's expiry to `m` minutes from now. An expired lease cannot
  be renewed, since its members may be someone else's by then; take a new lease, which gets the warm tree back if it is
  still there.
- `release --lease <id> [--delete]` ends a lease. Release as soon as the work is done rather than letting it run out.
  `--delete` also deletes its members (for a pool you will not use again, or a member in a state you do not trust), but
  only while the lease is unexpired: an expired lease's members may be another run's by now, so it says so and deletes
  nothing (`down` deletes the whole pool).
- `exec --scratch <dir> --lease <id> --out <dir> [--member <name>] [--reset] [--untracked] -- <command...>` runs one
  command in the member's tree and exits with its status. `--member` is required when the lease holds more than one.
  `--out` must be new or empty, one per exec. A member runs one command at a time; a second `exec` on it fails at once
  rather than waiting.
- Run any `exec` that can take more than a minute or two (a cold build: about 10 minutes for the workspace) in the
  background with your shell tool's background mode, and wait for its completion rather than a foreground timeout. A
  foreground timeout kills the local `exec`, boat then stops the remote command (observed December 2026), and the next
  `exec` starts the build over, so a build longer than the timeout never finishes. If a remote command did outlive its
  `exec`, the next `exec`'s reset stops it before touching the tree.

What `exec` ships and keeps:

- The working copy as it is: in a jj checkout, the files `jj file list -r @` names (jj has already picked up every file
  it does not ignore, except new files over its `snapshot.max-new-file-size`, 1 MiB by default); in a git checkout, the
  tracked files still on disk, plus the untracked ones git would not ignore with `--untracked`. It is unpacked at this
  checkout's own absolute path, as every boat workload does.
- The sync keeps every `target/`, `node_modules/` and `/.ci-nextest/` in the tree and removes every other file the
  working copy no longer has. A changed file gets a new time and an unchanged one keeps its old time, so the next build
  is incremental. The tree's `.git` is a one-commit snapshot of the shipped files.
- `--reset` starts from an empty tree; so does an `exec` on a member whose tree is another checkout's or another
  workload's. A lease is for one checkout: `exec` refuses a lease taken from another.
- Before each command, the disk guard the SSH worker uses (`scripts/test-worker/remote/env.sh`, `keep_disk_free`) holds
  the tree's build output to 60 GB and wants 55 GB free, removing incremental caches and then all of the tree's build
  output when either is missed. It exits 75 when the disk is full by something else.

The command runs with the SSH worker's environment (cargo on `PATH`, the pinned nextest on `PATH`, the user manager's
bus), without the ambient capability boat's exec hands out (below), in a `farhelm-exec-*` systemd scope that the next
reset stops if anything outlives the run. The recorder's default evidence root there is `/home/user/test-runs`, so run
tests through `python3 scripts/record-test-run.py` as you would locally, nextest mode included. `<out>` gets
`summary.txt` (the command, the substrate: source revision, systemd user manager, Podman, tmux, self-ssh, the disk
guard's line, elapsed time, exit status and the console's tail), `console.log`, `exec.log` (what the harness saw), and,
when the command failed, the recorder's run directories as `runs.tar.gz`; keep those as evidence. The harness names any
file it could not copy back.

A disposable lease (`--disposable`) is for work that changes the system outside the tree (an `apt install`, a `sudo`
change, an experiment with the user manager): its members are never offered to anyone else, and are deleted on release
or `down`, expired or not.

Some recipes, each after `lease`:

- An edit-build loop: `exec ... -- cargo build --locked -p <crate>`, edit locally, run again.
- Lints: `exec ... -- cargo clippy --locked --workspace --all-targets -- -D warnings`.
- A narrow test selection, with evidence:
  `exec ... -- python3 scripts/record-test-run.py --kind development --runner nextest --selection '<what>' --concurrency '<how>' -- cargo nextest run --locked -p <crate> [<filter>]`.
- The workspace's tests, built only: `exec ... -- scripts/boat/sandbox/build-workspace-tests.sh`. A cold build of them
  all at once can run out of memory on a `large` boat, so this compiles the helm's unit tests in a step of their own
  (`efforts/compile-memory.md`). When the boat won't rebuild after an edit, put `env CARGO_INCREMENTAL=0` in front, here
  and in front of any later cargo command on the same tree: that roughly halves `target/`, and mixing the two settings
  recompiles the workspace's crates.
- The workspace suite, built on the boat: build it as above first, then the narrow selection's command with
  `--workspace --exclude farhelm-desktop`, which reuses that build. The bootstrap installs what the Podman test payload
  builder needs. The recorder refuses nextest's `--partition`, so spreading one run over several boats remains `rust`'s
  job.

The `rust`, `gui` and `docs` workloads never take a leased member, but they do take a free member holding a warm tree,
which they replace; a lease is the way to keep one.

## GPUI goldens on a boat

`scripts/boat/boat-tests.ts goldens --scratch <dir> --lease <id> --out <dir> [--member <name>] [--update] [--scene <pattern>]...`
is an `exec` of the goldens (`.agents/validation.md` describes what they check and when to run them), so everything
under "Leases and exec" applies: it ships the working copy, builds in the member's warm `target/`, goes through the
recorder there, and exits with the runner's status. On top of that:

- It fetches the reference pictures that the shipped manifest names, with this machine's GitHub access, and sends them
  (172 MB in December 2026, about half a minute). A member that already has that manifest's pictures gets nothing.
- `<out>/gui-goldens/` is what the run left in the tree's `target/gui-goldens/`: the changes page (`changes/`) and the
  differing pictures of a comparison, or an update's captures. The runner's own lines name paths on the boat, and since
  the tree there sits at this checkout's path, the same paths here hold an older local run's pictures, if anything. Use
  the paths `goldens` prints last, and give a visual reviewer that `changes/` directory.
- Publishing stays local. After an intended visual change, run a full `--update` (no `--scene`) there, inspect its
  changes page, then run the command it prints last in the checkout:
  `python3 scripts/gui-goldens.py publish --captures <out>/gui-goldens/captures`. NOTE: never leave out `--captures`
  after a boat run. Without it, publish takes the local captures, and accepts old ones if the manifest has not changed
  since. It refuses captures of an incomplete run or of another manifest.
- Pixels are only comparable between equal renderers. When the boat's Mesa differs from this machine's, the command says
  so near the end. Then do not publish its captures, and check differences in scenes the change does not touch with a
  local run before calling them a regression. When this machine has no Mesa package to compare with, it says that
  instead, and what to check before publishing.

On a `large` boat in December 2026 all 820 captures were byte for byte the published pictures. The cold build and full
comparison took five and a half minutes; with a warm tree, a full update took 40 s.

## The fixed workloads

All subcommands take `--scratch <dir>` (outside the checkout, in your scratch directory) and the pool options above.

1. Rust: with the pinned nextest on `PATH` (`docs/test-run-evidence.md`) and an empty working copy of the revision under
   test, build the archive locally:
   `cargo nextest archive --locked --workspace --exclude farhelm-desktop --archive-file <file>` (or `-p` the packages
   you want). Then
   `scripts/boat/boat-tests.ts rust --scratch <dir> --shards <n> --archive <file> --out <dir> [-- <nextest filter arguments>]`.
   It packs the tracked source, a one-commit clone, the pinned nextest, `farhelm-fixtures` and this revision's static
   Podman payloads (`scripts/build-podman-test-payloads.sh`, which needs `musl-tools`, `file` and binutils locally; an
   intentional `FARHELM_TEST_SKIP_PODMAN=1` skips it and is forwarded to every shard, which you report as missing
   coverage). A rerun of the same archive on the same members (a narrower filter, say) passes `--reuse-stage` instead of
   `--archive` and uploads nothing; it is offered only when every shard of the run that staged it got the archive.
2. GPUI: `scripts/boat/boat-tests.ts gui --scratch <dir> --out <dir> [--no-build] [smoke] [lifecycle]` builds what
   `scripts/gui-agent.py start` builds (with `gui-agent.py`'s own build step, unless `--no-build`), ships those four
   binaries with the source, and runs the chosen suites (both by default) one after the other through the recorder with
   `--no-build`. The paste step of the smoke is skipped on Linux, as it is locally.
3. Docs screenshots:
   `scripts/boat/boat-tests.ts docs --scratch <dir> --out <dir> [--no-build] [--only <page[/shot]>]... [--members <n>]`
   ships the checkout's files (untracked ones git would not ignore included, for page modules being written) and the app
   binaries as `gui` does. Pass every affected page or shot in one invocation. The harness keeps a page's selected shots
   together, spreads pages round-robin across available members (up to `--members`, one per page by default, within the
   budget), and starts the app once per member. A full capture uses one member. Before claiming a member, a run clears
   what it replaces in `<out>/docs/shots/`: every PNG for a full run, the selected pages' and shots' PNGs and the
   capture record for a selected one. PNGs come back to `<out>/docs/shots/<page>/`. A run from shipped binaries is never
   publishable. `docs --build-there` is the publishable one: it ships the source with main recorded beside it and no
   binaries, and the member builds and captures every page in one run, which writes the capture record
   (`<out>/docs/shots/capture.json`) a publish needs. A cold build there takes most of the run. Captures run as a
   sandbox account of their own, `fhshots`, since the capture's leak check refuses any shot that draws the capturing
   account's name, and the sandbox's own account, `user`, is a word the app prints (the Add host dialog's `user@host`).
4. Read each `summary.txt` like a recorded run: the user manager's state, Podman and its image, self-ssh and tmux for a
   Rust shard; the binaries' presence and unresolved libraries for a GUI run; then the summary, failures and any runtime
   `SKIPPED` lines. A failed run's recorder directories come back as `runs.tar.gz`; keep them as evidence. Rust shards
   run through the recorder's generic mode, because its nextest mode does not take an archive; say so when reporting,
   with every run ID. That mode keeps no output of passing tests, so a shard keeps it in nextest's JUnit report instead
   and counts the runtime `SKIPPED` lines it finds there into `summary.txt`; a count of `UNKNOWN` means the shard is no
   evidence that nothing skipped.

What to expect, measured on 2026-11-17 from a cold local build of main: the workspace build took about 4.5 minutes, the
workspace archive about 10 more (1.75 GB), its upload to one sandbox about two minutes, and the whole workspace (7,909
tests) about nine and a half minutes on one `large` sandbox, with only the macro compile-contract test failing and no
runtime `SKIPPED`. The GPUI binaries took about 3.5 minutes to build; the GUI run took about seven minutes in all,
packing and a 500 MB upload included, of which the smoke's 49 steps took 160 seconds.

Other subcommands: `up --count <n>` creates and bootstraps members ahead of a run, `status` lists the pool with each
member's deadline, lock holder and warm tree, then the leases, and `extend [--ttl <s>]` pushes every member's deadline
out.

## How it works, and why

- The test binaries have absolute paths compiled in (fixture directories, `CARGO_BIN_EXE_*`, the target directory), so
  each sandbox unpacks the checkout at this checkout's own absolute path, and a shard extracts the archive over it with
  nothing remapped. The GUI run and `exec` use the same place, so `cargo metadata` there names the target directory the
  binaries are in.
- A Cargo target directory outside the checkout (`CARGO_TARGET_DIR`, as agent workspaces use) works without help for the
  fixed workloads: the harness packs the fixtures and GUI binaries from wherever `cargo metadata` says the target
  directory is, and the sandbox makes that absolute path a symlink to the tree's `target/`, where the packs and the
  archive land. A target directory inside the checkout other than `target/`, or one that contains the checkout, is
  refused. The packs take whatever that directory holds, so a target directory shared with other workspaces ships
  whichever workspace built the fixtures or GUI binaries last; build them from this checkout right before the run, or
  give it a target directory of its own. `exec` builds on the boat, into the tree's own `target/`. The sandbox removes
  and recreates the tree and the symlink as root, so both must be plain absolute paths (two or more components of
  `[A-Za-z0-9._+-]`, no `.` or `..`) outside `/home/user`; the harness refuses others before it packs anything.
- The sandbox runners record into `/home/user/test-runs`, not the recorder's default `/tmp/farhelm-tmp/test-runs`: agent
  workspaces live under `/tmp/farhelm-tmp`, and unpacking one there creates that directory owned by root. A sandbox
  holds one tree at a time: a reset that does not keep the stage removes the previous run's tree (and its target
  symlink), whatever checkout it came from, and fails the run if it cannot. `--reuse-stage` reruns only on the members
  of this checkout's last Rust run, and only once each member's own record of its tree names this checkout.
- Nextest's e2e setup script runs `cargo build -p farhelm-fixtures`. Shards run with a copy of `.config/nextest.toml`
  without that hook (the fixtures arrive prebuilt) but keep the Podman setup, which consumes the staged payloads and
  exposes `FARHELM_HELM_PAYLOAD_DIR` only to the matching test. `exec` runs the repository's own configuration, hook
  included, since it builds there.
- Shards run with four nextest slots, as the recorder's nextest mode does locally. With eight (a `large` sandbox's CPU
  count) the real Podman test, which reserves all four slots of the e2e group, and 57 other e2e tests were never
  scheduled, and nextest ended with "58/1910 tests were not run" and no failure (2026-11-13).
- Boat's exec gives even the unprivileged `user` the ambient capability `CAP_DAC_READ_SEARCH` (observed 2026-11-13 and
  2026-11-17), which lets it read files whose mode forbids it, so a test that expects a permission refusal would fail.
  Every sandbox runner re-execs itself under `setpriv` without inheritable or ambient capabilities first. If a
  permission-refusal test still fails on a boat and passes locally, the maintainer's call (2026-11-13) is to treat it as
  a boat environment failure, not a code finding; say so where the run is reported.
- A test that passes locally and fails on a boat is otherwise still a finding: the sandboxes are less loaded than the
  shared development machine, so races that the slow machine hides show up there.

## What the image gives you, and what bootstrap adds

Observed on fresh `large` sandboxes in November and December 2026; verify rather than assume, since boat changes the
image without notice. Ubuntu 24.04 with glibc 2.39 (the same as the development machines, so locally built debug
binaries run unchanged; if the development machine moves to a newer Ubuntu, this stops being true), systemd as PID 1
with logind and a lingering user manager for `user` (uid 1000, passwordless `sudo`), an sshd on port 22, Python 3.12,
Node 24, Rust (rustup, which installs the toolchain `rust-toolchain.toml` pins on first use), and Mesa's software Vulkan
driver. `scripts/boat/sandbox/bootstrap.sh` adds rootless Podman with the exact cached production base the environment
test requires, the distribution's tmux (the one Rust test that starts a real tmux server prints `SKIPPED` without it,
which is missing coverage), Mutter for the GPUI runs, the GPUI app's build packages, the Podman test payload builder's
prerequisites, and passwordless self-ssh for the tests' ssh-to-localhost second host. It takes about half a minute and
runs on every claim, as a no-op once done.
