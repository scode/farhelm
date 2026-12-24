# Boat sandboxes

NOTE: This is not the default way to work. Use boats only when the maintainer asks for them in the task at hand. For
executors and the landing monitor, the `boats` setting is that request, and `boat_size` the size
(`plans/.agents/outside-files.md`, "The maintainer's settings"). Without that, run checks locally as
`.agents/validation.md` describes. The SSH test worker (`.agents/test-worker.md`) is the other remote option.

Boats (https://docs.boat.dev) are full Ubuntu 24.04 VMs. `kd boatpool`, from https://github.com/scode/kd, runs work on a
pool of them from the development machine: it owns the budget, leases, locks, cost rules and the sync of the checkout.
Its guide comes with it. Run `kd boatpool instructions` and read it in full before the first use and again after a
compaction; this file only adds what is specific to Farhelm. It needs the `boat` CLI signed in, and a `kd` that has the
`boatpool` command and accepts the epoch the scripts here pass. If kd is missing, too old or too new, tell the user, who
can run `kd cargo scode update`, and work without boats meanwhile. Unattended runs note it in their log and do not
update kd themselves: other agents on the machine use the same one.

When the maintainer asks you to use boats, use them for whatever the bottleneck of the work is, builds included, not
only for running tests:

- `kd boatpool exec` with `scripts/boat/on-boat.sh` runs arbitrary commands in a copy of your working copy, keeping the
  tree and its Cargo `target/` between commands, so an edit-build-test loop, a clippy, a narrow test selection or a
  workspace test run builds on the boat, incrementally;
- `scripts/boat/boat-tests.ts` runs the three fixed workloads: `rust`, which spreads hash partitions of a nextest
  archive built locally over several boats; `gui`, the GPUI app's end-to-end suites (`scripts/gui-e2e-smoke.py` and
  `scripts/gui-lifecycle.py`) against binaries built locally; and `docs`, the docs website's screenshot captures
  (`website/.agents/refreshing.md`, "With N boats").

What stays local: the GPUI goldens, which compare pixels with references fetched through the maintainer's GitHub access,
which a sandbox never gets (`scode-ssh-delegate`'s trust rules: no GitHub, cloud or registry credentials on a worker),
and the macro compile-contract test, which resolves crates offline from the local cargo cache and always fails on a
sandbox.

## Choosing by bottleneck

Measured on one `large` boat (8 vCPU, 16 GB, 147 GB disk) in December 2026; one observation each, so treat them as
rough:

- A cold `cargo test --workspace --exclude farhelm-desktop --locked --no-run` took 615 s and left 34 GB of `target/`.
  After an edit to the supervisor, the same build took 78 s. Building only `-p farhelm-supervisor`'s tests cold took 143
  s and 7 GB, because feature unification differs from the workspace build's, so a narrower build next to a workspace
  one is not free.
- `cargo build --locked -p farhelm-supervisor` through an earlier version of this harness took 32 s cold, 5 s after a
  one-line edit (only the supervisor recompiled) and under a second with nothing changed.
- 119 GB were free after setup. One warm tree, even a full workspace build, fits comfortably; two do not fit reliably,
  which is why a boat holds one tree at a time.

So: when the local machine is the bottleneck for building (it is shared and often loaded), lease a boat and build there,
then run the tests in the same tree. When the bottleneck is test time over a large selection, `rust` spreads one archive
over several boats. A boat's single run of the whole workspace suite took about nine and a half minutes in November
2026, built locally.

## The pool

- Open one pool per session with the budget the maintainer gave (`--budget`) and the size they asked for (`--type`,
  default `large`). Without a number, use at most 4. Record the pool id in your working log if you keep one, and give it
  to delegates that should share the boats.
- Close it (`kd boatpool close`) when the work that needed it is over and nothing is expected to need it within about 25
  minutes, and always before the session ends. Report any boat it says is still present.
- `.kd/boatpool.toml` lists the packages this repository needs on a boat, and `scripts/boat/sandbox/setup.sh` does the
  rest. kd takes care of both by itself on the first `exec` that syncs, and runs the script again whenever the tree was
  emptied (every fixed workload does that), which takes seconds. When work needs another package on every boat, add it
  there; for a one-off experiment use a `--disposable` lease.

## Running commands

```sh
kd boatpool exec --lease <id> --out <dir> -- scripts/boat/on-boat.sh <command...>
```

`on-boat.sh` gives the command what Farhelm's builds and tests need, and prints the substrate its evidence depends on
(source commit, systemd user manager, Podman, tmux, self-ssh, the disk guard's line) ahead of its output:

- the SSH worker's environment (`scripts/test-worker/remote/env.sh`): cargo and the pinned nextest on `PATH`, the pinned
  toolchain as rustup's default, the user manager's bus;
- a clean start: it stops the `farhelm-*` scopes, processes and containers an earlier run left, which kd cannot know
  about, and clears `/home/user/test-runs` and `/home/user/out`;
- the disk guard the SSH worker uses (`keep_disk_free`): it holds the tree's build output to 60 GB and wants 55 GB free,
  removing incremental caches and then all of the tree's build output when either is missed. It exits 75 when the disk
  is full by something else.

Run it on the boat only; it refuses elsewhere. Run anything longer than a minute or two in your shell tool's background
mode, as kd's guide says: a cold build of the workspace takes about 10 minutes.

Some recipes, each after `kd boatpool lease`:

- An edit-build loop: `... on-boat.sh cargo build --locked -p <crate>`, edit locally, run again.
- Lints: `... on-boat.sh cargo clippy --locked --workspace --all-targets -- -D warnings`.
- A narrow test selection, with evidence:
  `... on-boat.sh python3 scripts/record-test-run.py --kind development --runner nextest --selection '<what>' --concurrency '<how>' -- cargo nextest run --locked -p <crate> [<filter>]`.
- The workspace suite, built on the boat: the same, with `--workspace --exclude farhelm-desktop`. The recorder refuses
  nextest's `--partition`, so spreading one run over several boats remains `rust`'s job.

The recorder's evidence is in `/home/user/test-runs` on the boat, and the next run clears it. After a failure, fetch it
before anything else: `kd boatpool pull --lease <id> /home/user/test-runs <dir>/test-runs`.

## The fixed workloads

Each takes `--pool <id>` and a new `--out <dir>` outside the checkout, leases the boats it needs for `--minutes` (120 by
default), and releases them when it is done. The boats stay in the pool. If it is killed before that, release the lease
it printed. Every run starts from a fresh tree, so it replaces whatever a free boat held, a warm tree of this checkout
included; a lease of your own is the way to keep one. Leave the checkout and the archive alone until the run prints
`SHIPPED`: each boat gets them only once it is leased, and a run whose source changed in between stops with an error.

1. Rust: with the pinned nextest on `PATH` (`docs/test-run-evidence.md`) and an empty working copy of the revision under
   test, build the archive locally:
   `cargo nextest archive --locked --workspace --exclude farhelm-desktop --archive-file <file>` (or `-p` the packages
   you want). Then
   `scripts/boat/boat-tests.ts rust --pool <id> --shards <n> --archive <file> --out <dir> [-- <nextest filter arguments>]`.
   Besides the synced checkout it ships the archive, a one-commit clone, the pinned nextest, `farhelm-fixtures` and this
   revision's static Podman payloads (`scripts/build-podman-test-payloads.sh`, which needs `musl-tools`, `file` and
   binutils locally; an intentional `FARHELM_TEST_SKIP_PODMAN=1` skips it and is forwarded to every shard, which you
   report as missing coverage). A rerun of the same archive (a narrower filter, say) passes `--reuse-stage` instead of
   `--archive` and uploads nothing. It works only while every boat it gets still holds the archive this checkout staged
   last, and refuses once anything else has synced the tree. It cannot see a `kd boatpool push`, or an `exec --no-sync`
   that changed the tree, so do neither before a rerun.
2. GPUI: `scripts/boat/boat-tests.ts gui --pool <id> --out <dir> [--no-build] [smoke] [lifecycle]` builds what
   `scripts/gui-agent.py start` builds (with `gui-agent.py`'s own build step, unless `--no-build`), ships those four
   binaries with the source, and runs the chosen suites (both by default) one after the other through the recorder with
   `--no-build`. The paste step of the smoke is skipped on Linux, as it is locally.
3. Docs screenshots:
   `scripts/boat/boat-tests.ts docs --pool <id> --out <dir> [--no-build] [--only <page[/shot]>]... [--members <n>]`
   ships the checkout's files (untracked ones git would not ignore included, for page modules being written) and the app
   binaries as `gui` does. Pass every affected page or shot in one invocation. The harness keeps a page's selected shots
   together, spreads pages round-robin across the boats it can get (up to `--members`, one per page by default), and
   starts the app once per boat. A full capture uses one. Before taking a lease, a run clears what it replaces in
   `<out>/docs/shots/`: every PNG for a full run, the selected pages' and shots' PNGs and the capture record for a
   selected one. PNGs come back to `<out>/docs/shots/<page>/`. A run from shipped binaries is never publishable.
   `docs --build-there` is the publishable one: it ships the source with main recorded beside it and no binaries, and
   the boat builds and captures every page in one run, which writes the capture record (`<out>/docs/shots/capture.json`)
   a publish needs. A cold build there takes most of the run. Captures run as a sandbox account of their own, `fhshots`,
   since the capture's leak check refuses any shot that draws the capturing account's name, and the sandbox's own
   account, `user`, is a word the app prints (the Add host dialog's `user@host`). After an interrupted capture the tree
   still belongs to that account, and a plain `exec` on the boat fails to sync: pass `--fresh` once.
4. Each run's directory under `--out` holds kd's `console.log` and `summary.txt`, the runner's own outputs in `out/`,
   and the recorder's run directories in `test-runs/` when it failed; keep those as evidence. Read each
   `out/summary.txt` like a recorded run: the user manager's state, Podman and its image, self-ssh and tmux for a Rust
   shard; the binaries' presence and unresolved libraries for a GUI run; then the summary, failures and any runtime
   `SKIPPED` lines. Rust shards run through the recorder's generic mode, because its nextest mode does not take an
   archive; say so when reporting, with every run ID. That mode keeps no output of passing tests, so a shard keeps it in
   nextest's JUnit report instead and counts the runtime `SKIPPED` lines it finds there into `summary.txt`; a count of
   `UNKNOWN` means the shard is no evidence that nothing skipped.

What to expect, measured on 2026-11-17 from a cold local build of main: the workspace build took about 4.5 minutes, the
workspace archive about 10 more (1.75 GB), its upload to one sandbox about two minutes, and the whole workspace (7,909
tests) about nine and a half minutes on one `large` sandbox, with only the macro compile-contract test failing and no
runtime `SKIPPED`. The GPUI binaries took about 3.5 minutes to build; the GUI run took about seven minutes in all,
packing and a 500 MB upload included, of which the smoke's 49 steps took 160 seconds.

## How it works, and why

- The test binaries have absolute paths compiled in (fixture directories, `CARGO_BIN_EXE_*`, the target directory). kd
  puts the tree at this checkout's own absolute path, so a shard extracts the archive over it with nothing remapped.
- A Cargo target directory outside the checkout (`CARGO_TARGET_DIR`, as agent workspaces use) works without help for the
  fixed workloads: they ship the fixtures and GUI binaries from wherever `cargo metadata` says it is, into the tree's
  `target/`, and make that absolute path on the boat a symlink to it. A target directory inside the checkout other than
  `target/`, or one that contains the checkout, is refused. A target directory shared with other workspaces ships
  whichever workspace built the fixtures or GUI binaries last; build them from this checkout right before the run, or
  give it a target directory of its own. `exec` builds on the boat, into the tree's own `target/`.
- The runners record into `/home/user/test-runs`, not the recorder's default `/tmp/farhelm-tmp/test-runs`: agent
  workspaces live under `/tmp/farhelm-tmp`, and syncing one creates that directory owned by root.
- The fixed workloads replace the `.git` that kd makes in the tree with a shallow clone's, so that a run's evidence
  names the real commit. `--reuse-stage` relies on kd replacing `.git` on every sync: the marker naming the staged
  archive is in there, and disappears once anything else has synced the tree.
- Nextest's e2e setup script runs `cargo build -p farhelm-fixtures`. Shards run with a copy of `.config/nextest.toml`
  without that hook (the fixtures arrive prebuilt) but keep the Podman setup, which consumes the staged payloads and
  exposes `FARHELM_HELM_PAYLOAD_DIR` only to the matching test. `exec` runs the repository's own configuration, hook
  included, since it builds there.
- Shards run with four nextest slots, as the recorder's nextest mode does locally. With eight (a `large` sandbox's CPU
  count) the real Podman test, which reserves all four slots of the e2e group, and 57 other e2e tests were never
  scheduled, and nextest ended with "58/1910 tests were not run" and no failure (2026-11-13).
- If a test that expects a permission refusal fails on a boat and passes locally, the maintainer's call (2026-11-13) is
  to treat it as a boat environment failure, not a code finding; say so where the run is reported. Boat's exec used to
  grant every command an ambient capability that lets it read files whose mode forbids it. kd drops it if it is there.
- A test that passes locally and fails on a boat is otherwise still a finding: the sandboxes are less loaded than the
  shared development machine, so races that the slow machine hides show up there.

## What the image gives you, and what setup adds

Observed on fresh `large` sandboxes in November and December 2026; verify rather than assume, since boat changes the
image without notice. Ubuntu 24.04 with glibc 2.39 (the same as the development machines, so locally built debug
binaries run unchanged; if the development machine moves to a newer Ubuntu, this stops being true), systemd as PID 1
with logind and a lingering user manager for `user` (uid 1000, passwordless `sudo`), an sshd on port 22, Python 3.12,
Node 24, Rust (rustup, which installs the toolchain `rust-toolchain.toml` pins on first use), and Mesa's software Vulkan
driver. `.kd/boatpool.toml` and `scripts/boat/sandbox/setup.sh` add rootless Podman with the exact cached production
base the environment test requires, the distribution's tmux (the one Rust test that starts a real tmux server prints
`SKIPPED` without it, which is missing coverage), Mutter for the GPUI runs, the GPUI app's build packages, the Podman
test payload builder's prerequisites, and passwordless self-ssh for the tests' ssh-to-localhost second host.
