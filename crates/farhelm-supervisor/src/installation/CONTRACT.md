+++
summary = "The local installation as installs, uninstall, the updater and the desktop share it: install lock and ownership record, side-by-side version layout and Running record, version locks, the session hold through login-shell startup, the desktop's record of the supervisor it started."
depends = ["crates/farhelm-proto","crates/farhelm-supervisor/src/launch","crates/farhelm-supervisor/src/procs","crates/farhelm-supervisor/src/service"]
implements = ["install-local","durability-and-upgrades","hosts-supported-setup","host-operation-waits","hosts-provisioning","security","session-creation","direct-agents"]

[[owns]]
path = "crates/farhelm-supervisor/src/app_bundle.rs"
tag = "move"
reason = "Mac bundle side-by-side layout and Running record as the supervisor sees it; to src/installation/"

[[owns]]
path = "crates/farhelm-supervisor/src/managed_supervisor.rs"
tag = "move"
reason = "the desktop's record of the supervisor it started, the only way to stop it; to src/installation/ (or its own module)"

[[owns]]
path = "crates/farhelm-supervisor/src/session_hold.rs"
tag = "move"
reason = "holds the version through the login shell's startup; to src/installation/"

[[owns]]
path = "crates/farhelm-supervisor/src/version_lock.rs"
tag = "move"
reason = "shared flock that keeps a running version's folder from deletion; to src/installation/"

[[owns]]
path = "crates/farhelm/tests/session_hold.rs"
tag = "permanent"
reason = "process-level test of this module through the real farhelm binary; stays in the CLI crate's tests"

[[owns]]
path = "crates/farhelm/tests/version_lock_forwarder.rs"
tag = "permanent"
reason = "process-level test of this module through the real farhelm binary; stays in the CLI crate's tests"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "the installation's consumers (install.sh, uninstall, updater, desktop, forwarder, launch, hosts) share about 43 rules on the version layout, locks, the session hold and the desktop's supervisor record; splitting the session hold or the desktop record into their own modules is a module redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "43 rule summaries come to 6.9 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"
+++

# The local installation

What installs, uninstall, the app's updater, the desktop app, the forwarder and the supervisor's own launch code may
rely on from the local installation as the supervisor crate implements it: which program each part of a session runs in
the Mac app's side-by-side version layout, the Running record, the installation lock and the locked install's outcome,
version locks, the session hold, and the desktop app's record of the supervisor it started. The bundle layout itself is
the mac-bundle-layout shared contract; the user-visible install is the install-local part.

## Summary

**Which version runs**

- R-TZV51: Two records decide which version runs; Installed, the version folders and the forwarder are written by the
  installer, which may change them while an older Farhelm runs.
- R-MXG3S: A supervisor running from `Contents/Versions/<v>/farhelm` writes `<v>` to `running-version` beside
  `supervisor.sock` (atomically), after winning the right to serve and before binding.
- R-BK4VE: The Running record's version comes from the program's path, not the compiled-in version.
- R-S9ZXN: A supervisor serving from outside the layout (development build, Linux) removes any `running-version` it
  finds.
- R-271E8: The Running record `running-version` beside the supervisor socket (one line naming the running version) keeps
  its name, place and format.

**What sessions run in the layout**

- R-08R88: In the layout, the supervisor's launch shim (`internal launch`) runs the supervisor's own versioned program.
- R-DAAZV: In the layout, a terminal tab's helper (`internal tab-shell`) starts through the forwarder.
- R-ND8DR: Everything a session keeps beyond its supervisor's life (hook command lines, reporter variables, the first
  `PATH` entry) names the forwarder.
- R-DA984: The forwarder must stay at exactly `Contents/MacOS/farhelm` and never move.
- R-5AK0E: In the Mac side-by-side layout, the forwarder at `Contents/MacOS/farhelm`, which every session's paths lead
  to, is part of the cross-version surface.
- R-CJJP4: Outside the layout the supervisor uses its own program for the launch shim, the tab helper, hooks, reporter
  variables and the session's `PATH`.

**The locked install**

- R-C9Q55: An install's locked work is done by the release's own `farhelm internal install`; `install.sh` stages files,
  writes nothing inside the app, and reads result files that keep working when the script and `farhelm` come from
  different releases (format in detail).
- R-B7QRR: The installation lock is an exclusive `flock` on `~/Applications`, held exactly while working and released by
  the kernel on exit; a never-deleted lock file stands in where needed.
- R-5GHFY: A busy installation lock refuses after a five-second wait; nothing ever tells the user to delete it.
- R-GQ7VS: Under the kernel lock the installer also takes old installers' `.farhelm-app.lock` folder: marked with an
  extended attribute, renamed in only if absent, removed by rename then delete.
- R-3WG6J: An unmarked old-installer lock folder refuses (for an updater-started update, as a failed check); a marked
  one left by an interrupted run is removed under the kernel lock and the run goes on.
- R-SMXDR: `MacOS/` is flushed before the Installed record is written: older apps' updaters judge success by that
  record.
- R-6WB2Y: An update stopped after any step leaves an app that launches the old or the new version; the record says
  unfinished until done, and the next run finishes.
- R-4VTCJ: Pruning keeps the new, the replaced, the Running-named and any locked version; others are renamed under an
  exclusive lock into a trash folder, flushed, then deleted.
- R-RKK8K: A Farhelm running with an overridden state directory is protected from pruning by its version lock, for as
  long as it runs.
- R-MKRQ7: The Terminal link is placed last by creating a symlink, which refuses an entry that arrived after inspection;
  the refusal leaves the app installed and asks for a rerun.
- R-60B0M: The only foreign-looking app a rebuild replaces is one an older installer built, approved by inode before the
  lock; anything else at the place is refused.
- R-508GF: Accepted: if Finder places another app in the moved-aside instant and the run is killed before its check, the
  next run's cleanup deletes that moved-aside folder.

**Version locks**

- R-YHVRD: Every `farhelm` running from `Contents/Versions/<v>/` holds a shared `flock` on its program for its life; a
  deleter takes an exclusive no-wait lock and keeps the version on failure.
- R-BDJA5: Version locks are kernel `flock`s, so a killed holder never leaves a lock behind.
- R-6XA7Y: After locking, a program checks its file is still at the path; if its version is gone or stays exclusively
  held 5 s, it refuses with one line (agent hooks: silently, with status 0).
- R-9TVZN: Where the filesystem cannot lock, versioned programs run without a lock; programs outside the layout take no
  lock.
- R-61X00: A terminal or agent host takes no version lock: it clears `FARHELM_VERSION_LOCK_FD`, closes every inherited
  descriptor, and never runs its own program again.
- R-XK559: `farhelm internal version-lock <fd>`, its exit statuses (0 held, 75 choose again, 69 no lock support, 2 a
  `farhelm` without version locks) and `FARHELM_VERSION_LOCK_FD` keep their meaning.

**The session hold**

- R-AB3RT: In the layout a session's agent terminal starts as `<farhelm> internal hold <spec> -- <shell argv>`, and a
  directly integrated agent's host child execs that hold step from its protocol pre-step (R-HRGEV), to hold the version
  through the login shell's startup.
- R-W3WFM: The hold step locks the version, starts a keeper and waits up to ten seconds for it, writes the `.held` mark,
  then execs the shell without the lock.
- R-R602C: The keeper adopts the lock, detaches (double fork, own session, `/dev/null` streams, ignoring INT, QUIT, TSTP
  and HUP) and carries the session's ids so a stop finds it.
- R-T2RNX: The keeper exits when the hold step's pid exits or when the shim's `.launched` mark names that pid (hold
  step, shell and shim share one pid).
- R-9JNSR: A keeper that cannot start, or a hold step or shim that cannot hold its version, fails the session's start,
  recorded in the launch's status file.
- R-RNNTW: The `.held` and `.launched` marks follow the launch spec through the startup sweep, a retaken create and
  delete; the sweep's removal of stale marks is an approved start-up cleanup.
- R-PZH2F: On an orderly stop the supervisor waits up to three seconds for its agent terminals and agent hosts,
  including ones still being created, to show a `held` mark (naming the host child's pid, for a terminal).
- R-BBM85: Accepted: a terminal not yet `held` at the stop, or whose keeper dies before the shim locks, is unprotected;
  an install pruning its version then makes the session fail to start visibly.
- R-JFMA1: Accepted: if shell startup files `exec` another shell, the shim is never reached and the keeper holds the
  version until the terminal closes.
- R-FQCFC: A terminal tab needs no hold step: the forwarder claims the version before the tab helper runs, and the tab's
  shell needs no version.

**The desktop app's supervisor record**

- R-S8TNV: The app records the supervisor it started in desktop-supervisor.json: pid, kernel start identity, and program
  path with device and inode read before the spawn.
- R-5CNBG: desktop-supervisor.json is an approved ownership marker between processes, and the only thing that lets
  anything stop the app's supervisor.
- R-8TBZK: The record authorizes an action only after the live process re-reads as matching it; the app never stops a
  supervisor it did not start.
- R-A1T96: Uninstall, after its re-check, stops only a supervisor whose app record matches a live process and a version
  program of the app being removed (identity in detail).

## Rules

### R-TZV51: Two records

Two records decide which version runs. Installed belongs to the installer, which may change it while an older Farhelm is
running; this record, the version folders and the forwarder are all written by the installer.

enforced_by: review

### R-MXG3S: The Running record

Running belongs to Farhelm: a supervisor whose own program is `…/Contents/Versions/<v>/farhelm` writes `<v>` to
`running-version` in its state directory, beside `supervisor.sock`: one line holding `<v>`, written to a temporary file
and renamed into place, once it holds the right to serve and before it binds its socket.

enforced_by: test:crates/farhelm-supervisor/src/app_bundle.rs::the_running_record_follows_the_serving_supervisor

### R-BK4VE: The version comes from the path

Why: the path is what the forwarder and the installer's cleanup can see.

enforced_by: test:crates/farhelm-supervisor/src/app_bundle.rs::a_program_in_a_version_folder_is_recognized, review

### R-S9ZXN: Outside the layout, no Running record

A supervisor that serves from anywhere else (a development build, a Linux install) removes a `running-version` it finds,
since it is not the version that record would name.

enforced_by: test:crates/farhelm-supervisor/src/app_bundle.rs::the_running_record_follows_the_serving_supervisor

### R-271E8: The Running record is a cross-version surface

The Running record is part of the surface running sessions hold across versions (R-A2BX8): its name, place and format
stay as they are.

Why: a forwarder written by a newer installer reads records written by older supervisors that are still running.

enforced_by: test:crates/farhelm-supervisor/src/app_bundle.rs::the_running_record_follows_the_serving_supervisor, review

### R-08R88: The launch shim is the versioned program

Inside the layout the supervisor's own launch shim (`internal launch`, run in each session's agent terminal as a
terminal host's child) is its own versioned program.

Why: the launch description it writes is read only by its own version.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::a_supervisor_in_the_versioned_layout_hands_sessions_the_forwarder

### R-DAAZV: The tab helper starts through the forwarder

A terminal tab's helper (`internal tab-shell`) starts through the forwarder instead of the versioned program.

Why: a terminal host's first stage holding its spec can start a tab's shell after the supervisor that asked for it has
stopped, and the forwarder claims the version it starts, which is this supervisor's own while it is there.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::a_tab_starts_its_helper_through_the_forwarder_in_the_layout

### R-ND8DR: What sessions keep names the forwarder

Beyond R-HV33S: everything a session keeps beyond its supervisor's life names the forwarder instead of a versioned
program: the hook command lines, the reporter variables, and the directory put first on the session's `PATH`.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::a_supervisor_in_the_versioned_layout_hands_sessions_the_forwarder

### R-DA984: The forwarder never moves

Desktop-managed supervisors from before this layout ran from `Contents/MacOS/farhelm`, so sessions they started already
hold that path; putting the forwarder exactly there is what keeps them working without migration, and it must never
move.

enforced_by: review

### R-5AK0E: The forwarder is a cross-version surface

The forwarder at `Contents/MacOS/farhelm`, which every path a session holds leads to (R-ND8DR, R-KGEXY), is part of the
surface running sessions hold across versions (R-A2BX8).

enforced_by: review

### R-CJJP4: Outside the layout

Outside the layout the supervisor uses its own program for the launch shim, the tab helper, the hook command lines, the
reporter variables and the directory first on the session's `PATH`.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::a_tab_starts_its_helper_through_the_forwarder_in_the_layout, review

### R-C9Q55: The locked install's interface

An install's locked work is done by the release's own `farhelm`, which `install.sh` runs as `farhelm internal install`
once it has downloaded, checked and staged the release (its two programs, the icon, and the forwarder and Info.plist
texts the script writes). The script writes nothing inside the app and reads the outcome from an `install-result` or
`install-failure` file the command leaves in its staging folder. Either side can be the older one, since a published
script can install a newer prerelease. The first line of `install-result` therefore stays exactly `installed` or
`updated`, with notes after it. Finer detail goes in the separate optional `install-previous` file (holding the
previously installed version when the existing installation was complete and, for a same-version run, its `farhelm` was
intact), which older scripts ignore, and a script that finds no recognized value there uses `install-result` alone.

enforced_by: test:scripts/test-install-sh.sh::same-release preserves updated marker,
test:scripts/test-install-sh.sh::new-release preserves updated marker, test:scripts/test-install-sh.sh::unknown previous
version reports plain update, review

### R-B7QRR: The installation lock

`farhelm internal install` takes the installation lock: an exclusive `flock` on `~/Applications` itself (created first
if missing), held for exactly as long as it works and dropped by the kernel when it exits or is killed. A fixed lock
file in `~/Applications` that is never deleted stands in where a folder cannot be locked, and where neither can be
locked it refuses, saying the installation stays usable on its current version. Install, uninstall and the updater meet
on this lock. Another local account that can open `~/Applications` can take it too, and so hold off the user's installs
and updates; that is accepted (R-1FC7C).

enforced_by: test:mod.rs::the_installation_lock_excludes_a_second_holder_until_dropped,
test:mod.rs::a_new_fallback_lock_file_is_private

### R-5GHFY: A busy lock

enforced_by: test:install/tests.rs::locks_held_by_others_refuse_before_anything_changes, review

### R-GQ7VS: The old installers' lock folder

After the kernel lock, the locked install takes the lock folder older installers use,
`~/Applications/.farhelm-app.lock`: created under a temporary name, marked with an extended attribute, renamed into
place only if nothing is there (`RENAME_NOREPLACE`), and removed by renaming it away before deleting it, so it stays an
empty folder that older tools' "remove it by hand" advice still applies to. What a leftover folder does is R-3WG6J.

Why: old and new tools must exclude each other, and older tools' "remove it by hand" advice must keep working.

enforced_by: test:mod.rs::the_compat_lock_folder_follows_the_marking_rules

### R-3WG6J: A leftover old-installer lock folder

Under the kernel lock the installer also takes the lock folder older installers use (R-GQ7VS). A marked one found there
is a leftover of an interrupted run of a current installer: holding the kernel lock proves no such run is still alive,
so the installer removes the folder and goes on, the start-up sweep R-1172X records as approved. An unmarked one is an
older tool's and refuses, including for an update the app's updater starts, where it shows as a failed check rather than
a quiet retry.

Why: an unmarked folder may be a stuck leftover only the user can remove, while a marked one is provably stale.

enforced_by: test:mod.rs::the_compat_lock_folder_follows_the_marking_rules,
test:install/tests.rs::locks_held_by_others_refuse_before_anything_changes

### R-SMXDR: The app program is on disk before the Installed record

The flush of `MacOS/` before the Installed record is what an older app's updater depends on: the app program must be on
disk before the record names the new version.

Why: an older app's updater judges success by the Installed record.

enforced_by: review

### R-6WB2Y: An interrupted update

Beyond R-DGQCS: stopping after any step leaves an app that launches the old version or the new one, with the ownership
record saying the install is unfinished until it is, and the next run finishes the job.

enforced_by: test:install/tests.rs::an_update_stopped_after_each_step_starts_and_a_rerun_finishes_it

### R-4VTCJ: What pruning keeps

Pruning keeps the new version, the one it replaced, the one named by the Running record in the default state directory
or in the one the installer's shell's absolute `XDG_STATE_HOME` names, and any version whose lock someone holds (an
exclusive no-wait attempt fails). Every other version folder is renamed, while that exclusive lock is held, into a trash
folder beside the app, which is flushed and then deleted.

enforced_by: test:install/tests.rs::updates_keep_the_id_and_prune_by_todays_rule,
test:install/tests.rs::a_busy_or_running_version_is_kept

### R-RKK8K: An overridden state directory

A Farhelm running with an overridden state directory is protected by its version lock for as long as it runs.

enforced_by: test:install/tests.rs::a_busy_or_running_version_is_kept, review

### R-MKRQ7: The Terminal link is placed last

The Terminal link is placed last by creating a symlink at the public name, which refuses an entry that arrived after
inspection. The refusal leaves the app installed, names the untouched entry and asks for another installer run; it also
reports any earlier foreign file kept aside.

enforced_by: test:install/tests.rs::a_late_terminal_command_is_kept_and_the_refusal_retains_preservation_notes

### R-60B0M: Which app a rebuild may replace

The script decides beforehand whether an app without this layout's record is one an older installer built (its old
record, or the recordless shape), which is the only foreign-looking app that is replaced. Because that check runs before
the lock, its approval names the folder it checked by inode (`ls -di`, read before and after the check), and the locked
work replaces only a folder with that inode: an app Finder puts at the place in the meantime is refused, and a file
there never counts as an older app.

enforced_by: test:install/tests.rs::a_rebuild_never_moves_or_replaces_an_app_swapped_in_meanwhile,
test:install/tests.rs::an_approval_for_one_older_app_does_not_cover_another

### R-508GF: The moved-aside instant

Accepted gap: if Finder puts another app at the place in the instant after the rebuild moves the app aside (R-76Z6P) and
the run is then killed before its check, or Finder fills the place again before the app can be put back, the next run's
cleanup deletes the folder moved aside, because only a moved-aside Farhelm is ever expected there. The maintainer
accepted this rather than answer it with durable records of what was approved.

enforced_by: review

### R-YHVRD: Version locks

Version locks keep a version from being deleted while anything uses it
(`crates/farhelm-supervisor/src/version_lock.rs`). Every `farhelm` that runs from `Contents/Versions/<v>/farhelm` holds
a shared `flock` on that file from its first step until it exits, through one open file per process. Whatever deletes a
version first takes an exclusive lock on the same file without waiting, and keeps the version if that fails.

enforced_by: test:crates/farhelm-supervisor/src/version_lock.rs::a_shared_holder_keeps_deleters_out_until_it_lets_go,
test:crates/farhelm/tests/version_lock_forwarder.rs::a_program_started_through_the_forwarder_holds_its_version_while_it_runs

### R-BDJA5: No lock is left behind

The kernel drops a lock when the last descriptor sharing it closes, so a killed holder never leaves one behind.

enforced_by: review

### R-6XA7Y: Checking the locked file

Each acquisition checks afterwards that the locked file is still the one at the path (same device and inode). A program
that finds its version gone, or still exclusively held after a five-second wait, refuses with one line saying to run the
command again. Agent hooks refuse too, silently and with status 0.

Why: a deletion renames the version's folder away while it holds the exclusive lock, and a hook's stderr is the agent's
terminal.

enforced_by: test:crates/farhelm-supervisor/src/version_lock.rs::a_lock_on_a_file_renamed_away_is_reported_gone,
test:crates/farhelm-supervisor/src/version_lock.rs::an_exclusive_holder_makes_a_bounded_wait_report_busy,
test:crates/farhelm-supervisor/src/version_lock.rs::the_process_locks_its_own_file_or_refuses_when_it_is_gone,
test:crates/farhelm/tests/version_lock_forwarder.rs::a_program_whose_version_is_held_exclusively_refuses_to_run, review

### R-9TVZN: Where nothing locks

Where the filesystem cannot lock, versioned programs run without a lock. Programs outside the layout take no lock.

enforced_by: test:crates/farhelm-supervisor/src/version_lock.rs::programs_outside_the_layout_hold_nothing, review

### R-61X00: Hosts hold no version

Two programs in the layout take no lock: a terminal host (`internal terminal-host`) and an agent host
(`internal agent-host`), each started from the supervisor's own versioned program. What follows holds for both. It
clears `FARHELM_VERSION_LOCK_FD` and closes every descriptor it inherited, a forwarder's lock included, and it never
runs its own program again; like a running agent, it needs nothing from its version once it has started. The program it
runs holds its version itself: an agent's through the hold step (R-AB3RT), a tab's through the forwarder (R-FQCFC).

Why: a host lives for weeks; holding its version would keep pruning and uninstall waiting on every terminal or agent
ever started.

enforced_by: test:crates/farhelm/tests/terminal_host_entry.rs::a_terminal_host_holds_no_version_of_farhelm,
test:crates/farhelm/tests/terminal_host_entry.rs::a_terminal_host_starts_while_its_version_is_held_exclusively,
test:crates/farhelm/tests/agent_host_entry.rs::an_agent_host_holds_no_version_of_farhelm,
test:crates/farhelm/tests/agent_host_entry.rs::an_agent_host_starts_while_its_version_is_held_exclusively

### R-XK559: The version-lock helper is a cross-version surface

The forwarder's version claim binds versions to each other the way the surface running sessions hold does (R-A2BX8):
every later forwarder may run an older or newer `farhelm` as `internal version-lock <fd>`, so that command line, its
exit statuses (0 held, 75 choose again, 69 no lock support) and `FARHELM_VERSION_LOCK_FD` keep their meaning, and status
2 keeps meaning a `farhelm` without version locks.

enforced_by: test:crates/farhelm-supervisor/src/version_lock.rs::the_helpers_claim_outlives_the_helper,
test:crates/farhelm-supervisor/src/version_lock.rs::the_helper_asks_for_a_retry_when_the_version_is_gone,
test:crates/farhelm/tests/version_lock_forwarder.rs::the_real_helpers_claim_outlives_the_helper_process, review

### R-AB3RT: The hold step

A session's agent terminal (its terminal host's child) runs the supervisor's own versioned `farhelm`, not the forwarder,
so in this layout the supervisor starts it as `<farhelm> internal hold <spec> -- <shell argv>`
(`crates/farhelm-supervisor/src/session_hold.rs`) to hold the version through the login shell's startup. A directly
integrated agent's host child runs the same window command behind its protocol pre-step (R-HRGEV), so the hold step is
the first thing that pre-step execs.

enforced_by:
test:crates/farhelm-supervisor/src/session_hold.rs::the_held_window_runs_the_hold_step_then_the_window_argv,
test:crates/farhelm/tests/session_hold.rs::outside_the_version_layout_the_hold_step_just_runs_the_shell

### R-W3WFM: What the hold step does

The hold step takes the version lock, starts a keeper (`internal keep-version`) and waits up to ten seconds for it to
report ready, writes `<id>.<generation>.held` beside the launch spec with its own pid, and replaces itself with the
shell, which inherits neither the lock's descriptor nor its variable.

enforced_by:
test:crates/farhelm/tests/session_hold.rs::the_keeper_holds_the_version_through_shell_startup_until_launched,
test:crates/farhelm-supervisor/src/session_hold.rs::the_marks_sit_beside_the_spec

### R-R602C: The keeper

The keeper adopts the hold step's lock through `FARHELM_VERSION_LOCK_FD`. It is detached by a double fork into a session
of its own, with its streams on `/dev/null`, ignoring SIGINT, SIGQUIT, SIGTSTP and SIGHUP, and carries the session's
`FARHELM_SESSION_ID` and `FARHELM_AGENT_ID` so stopping the session finds it.

enforced_by: test:crates/farhelm/tests/session_hold.rs::the_keeper_is_detached_and_carries_the_session_markers

### R-T2RNX: When the keeper lets go

The keeper watches the hold step's pid (kqueue `NOTE_EXIT` on macOS, registered before it reports ready) and exits when
that process exits or when `<id>.<generation>.launched` names that pid, which the launch shim writes with its own pid
once it holds its own lock. Hold step, shell and shim replace one another in place, so they share that pid.

enforced_by:
test:crates/farhelm/tests/session_hold.rs::the_keeper_holds_the_version_through_shell_startup_until_launched,
test:crates/farhelm/tests/session_hold.rs::the_keeper_lets_go_when_the_shell_exits_first,
test:crates/farhelm/tests/session_hold.rs::the_launch_shim_marks_launched_with_its_own_pid

### R-9JNSR: Failing to hold fails the start

A keeper that cannot start fails the session's start, recorded in the launch's status file like any launch failure, and
so does a hold step or shim that cannot hold its version.

enforced_by: test:crates/farhelm/tests/session_hold.rs::a_hold_step_that_cannot_hold_its_version_records_a_failed_start

### R-RNNTW: The hold marks follow the launch spec

The `.held` and `.launched` marks follow the launch spec through the startup sweep, a retaken create and delete. The
startup sweep's removal of an unknown or superseded launch's marks is a start-up cleanup the maintainer approved for
this case, as R-7NVTN requires.

enforced_by: review

### R-PZH2F: The orderly stop's hold wait

On an orderly stop the supervisor waits up to three seconds for the agent terminals and directly integrated agents'
agent hosts it started to show a `held` mark, a terminal's naming its host child's pid (R-CXYPQ), including ones still
being created when the stop begins. A directly integrated agent's mark is not matched against a pid, because its runtime
holds the host's only connection; any mark at its launch's path counts, and an agent that ended, or whose runtime was
closed because the launch failed or its session was deleted, needs no wait. A runtime closed at publication only because
the orderly stop had already begun still waits for its mark, up to the three-second bound: a closed runtime cannot see
its agent end.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::the_hold_wait_waits_for_a_host_agents_child,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::the_hold_wait_waits_for_a_direct_agent_s_mark_or_its_end,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::the_hold_wait_still_waits_for_a_runtime_the_stop_closed,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_runtime_published_after_the_stop_began_is_closed_for_the_stop,
test:crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs::the_hold_wait_uses_the_recovered_agent_terminal

### R-BBM85: The unprotected window

Accepted gap: a terminal that has not reached the `held` mark by the end of the stop's wait, or whose keeper is killed
before the shim holds its own lock, is unprotected until it does. If an install removes its version in that moment the
session fails to start, visibly, and starting it again works.

enforced_by: review

### R-JFMA1: A shell that execs another

Accepted gap: a shell whose startup files `exec` another shell never reaches the shim, and its keeper then holds the
version until the terminal closes.

enforced_by: review

### R-FQCFC: Tabs need no hold step

Beyond R-DAAZV: a terminal tab needs no hold step. Its host starts the tab helper through the forwarder, which claims
the version before the helper runs (the tab's environment names this supervisor's socket, so it picks this supervisor's
version while that is there), and the helper replaces itself with the tab's shell, which needs no version afterwards.

enforced_by:
test:crates/farhelm/tests/version_lock_forwarder.rs::a_tab_started_through_the_forwarder_hands_a_clean_shell_its_folder

### R-S8TNV: What the desktop app records

The app records the supervisor it started in desktop-supervisor.json in the state directory
(`farhelm_supervisor::managed_supervisor`): pid, kernel start identity, and the resolved program path with that file's
device and inode, read before the spawn.

enforced_by:
test:crates/farhelm-supervisor/src/managed_supervisor.rs::a_record_matches_its_process_until_that_process_exits, review

### R-5CNBG: An approved ownership marker

This record is a deliberate ownership marker between processes, which R-7NVTN otherwise rules out without approval; the
maintainer chose it, with the Mac supervisor outliving the app, and it is the only thing that lets anything stop that
supervisor.

enforced_by: review

### R-8TBZK: The record authorizes only a matching process

The record authorizes an action only after the live process is read again and matches it: same pid and start identity,
running the recorded executable (on Linux also the running image's device and inode; macOS exposes only the path). A
supervisor the app did not start is never stopped by it.

enforced_by: test:crates/farhelm-supervisor/src/managed_supervisor.rs::a_different_start_identity_authorizes_nothing,
test:crates/farhelm-supervisor/src/managed_supervisor.rs::a_process_running_another_program_authorizes_nothing,
test:crates/farhelm-supervisor/src/managed_supervisor.rs::the_same_path_with_a_replaced_file_is_a_different_program,
test:crates/farhelm-supervisor/src/managed_supervisor.rs::a_damaged_or_missing_record_authorizes_nothing

### R-A1T96: Which supervisor uninstall stops

Beyond R-NJQCK: after the re-check, uninstall stops each supervisor the plan listed: the one named by the app's record
in that state directory (`farhelm_supervisor::managed_supervisor`, the file desktop-supervisor.json), counted only when
the record matches a live process by pid, start identity and running image (the executable's path, and on Linux the
running image's device and inode, which macOS does not expose cheaply), and the recorded program file (by device and
inode, so neither a `..` spelling nor another app put at the same place counts) is one of the version programs of the
app being removed.

enforced_by: test:crates/farhelm/src/uninstall.rs::the_apps_own_supervisor_is_stopped_and_the_uninstall_proceeds,
test:crates/farhelm/src/uninstall.rs::a_supervisor_the_app_did_not_start_is_not_stopped
