+++
participants = ["packaging/installer","crates/farhelm-supervisor/src/installation","crates/farhelm-desktop","crates/farhelm-desktop/src/updater","crates/farhelm/src/uninstall","crates/farhelm-supervisor/src/launch","crates/farhelm","crates/farhelm/src/hook","crates/farhelm-supervisor/src/service/core","releasing"]
parts = ["install-local","app-updates"]
+++

# The Mac bundle layout

What `Farhelm.app` holds on the Mac and how its pieces may change, as relied on by the installer (`scripts/install.sh`),
the installation code the desktop app and `farhelm uninstall` share, the desktop app's updater, and every older and
newer release of each. Installers of different releases meet the same bundle, so this layout is a cross-version
contract: the versions kept side by side, the Installed record, the forwarder and its version claim, and the ownership
record.

## Summary

**Side-by-side versions**

- R-83D64: On the Mac the app bundle keeps every kept version of the `farhelm` program side by side, so an update never
  replaces one a running Farhelm still starts.
- R-0PJT2: `Contents/MacOS/farhelm-desktop` is the app's main program, replaced by rename when an update switches
  versions.
- R-5FJH2: The app's executable stays named `farhelm-desktop`, never `Farhelm`.
- R-4WWXP: `Contents/Versions/<v>/farhelm`: one folder per kept version, written completely before anything points at
  it.
- R-4ZYPQ: `Contents/Versions/installed` is the Installed record: one line naming the version the next start of Farhelm
  uses.
- R-F0AFV: `Contents/MacOS/farhelm` is the forwarder: a short `sh` script that runs one of the versioned programs.

**The forwarder**

- R-JGSPR: A later installer may replace the forwarder only by rename and only with a script that forwards every older
  invocation the same way.
- R-5B3DS: The forwarder runs the version in `running-version` beside `$FARHELM_SUPERVISOR_SOCK` when set and present,
  else the Installed one (also when that version is missing).
- R-MHC7G: Before starting a version the forwarder claims it: opens its `farhelm` on descriptor 8 and runs it once as
  `internal version-lock 8` with all streams on /dev/null.
- R-08269: On claim status 0 the forwarder execs the version with fd 8 and `FARHELM_VERSION_LOCK_FD=8`; the program
  adopts fd 8 after checking it, sets close-on-exec and drops the variable.
- R-7340V: Claim status 2 or 69 starts the version unlocked; any other status (75) retries the choice up to three times,
  then prints one line and exits 127 (a custom reporter or agent hook exits 0 without an error: R-YMYVG).
- R-N2MA1: A missing Installed version counts as a failed choice: the forwarder re-reads Installed within the same three
  tries and fails only if the last-read version is still missing.
- R-YMYVG: The forwarder execs `Contents/Versions/<version>/farhelm` with the caller's arguments and environment
  unchanged (shell additions in detail) and, for every invocation but a custom agent's conversation reporter, its
  standard streams unchanged; that reporter stays silent and exits 0 even when the forwarder fails, and when the
  forwarder cannot choose or claim a version for an agent hook, it exits 0 without an error (Antigravity's hook answers
  `{}`).
- R-4JG3T: The forwarder never takes or tests supervisor.lock.

**The ownership record**

- R-P6SWG: The ownership record (mode 0600) keeps `farhelm-app-v2` and the Terminal link as its first two NUL-terminated
  fields and appends id, generation and state.
- R-82WNQ: The record's generation is odd exactly while an install or uninstall is running or was interrupted.
- R-4KNT1: A two-field record means complete with no id; an install gives it an id when it first advances it.
- R-NR3X6: The ownership record must stay readable by supported older installers (tagged stable v0.23.0 through v0.28.2
  accept it, in detail); changing its representation needs a compatible path, not just a new writer.
- R-58KP5: Older installers read the extended record by two fields and rewrite it as two fields; older uninstallers
  refuse it with "rerun the installer".

**Installing over another version**

- R-W63AJ: A Terminal install of a supported target over a newer Installed version is allowed (no version-order refusal)
  when the existing version meets the target's floor; the target's installer restores the main program, Info.plist and
  forwarder and keeps the previous Installed and Running version folders.
- R-HBK4S: A run started by an older app's updater (`FARHELM_INSTALL_SUMS_FILE`) only updates: it refuses a missing app,
  an interrupted uninstall, or a newer Installed version, and finishes an interrupted install.
- R-X436N: Downgrade-install compatibility is mechanical only: it does not prove local database downgrades safe, and the
  updater never uses it to replace withdrawn waiting releases.

## Rules

### R-83D64: Versions side by side

Beyond R-19ZMS (updating while Farhelm runs is supported on the Mac): the app bundle holds every kept version of the
command-line program side by side, so that an update never replaces a program a running Farhelm still starts. The
layout, with `<v>` a release version such as `0.21.0`, is R-0PJT2, R-4WWXP, R-4ZYPQ and R-F0AFV.

Why: an update must never replace a program a running Farhelm still starts.

enforced_by: test:crates/farhelm-supervisor/src/installation/install/tests.rs::a_busy_or_running_version_is_kept,
check:scripts/test-install-sh.sh

### R-0PJT2: The main program

enforced_by: check:scripts/test-install-sh.sh, review

### R-5FJH2: The executable's name

The app's executable keeps the name `farhelm-desktop`.

Why: on the default case-insensitive APFS an executable named `Farhelm` would be the same directory entry as the
forwarder `farhelm`.

enforced_by: review

### R-4WWXP: Version folders

`Contents/Versions/<v>/farhelm` is one folder per kept version, each written completely before anything points at it.

enforced_by: check:scripts/test-install-sh.sh, review

### R-4ZYPQ: The Installed record

enforced_by: test:crates/farhelm-desktop/src/updater.rs::the_installed_record_is_its_first_line,
check:scripts/test-install-sh.sh

### R-F0AFV: The forwarder

The forwarder's contract is R-JGSPR through R-4JG3T.

enforced_by: check:scripts/test-install-sh.sh

### R-JGSPR: The forwarder is replaced only compatibly

The forwarder's contract is permanent: a later installer may replace the forwarder only by rename, and only with a
script that forwards every older invocation the same way.

enforced_by: review

### R-5B3DS: Which version the forwarder runs

The forwarder resolves its own real path (it is reached through ~/.local/bin/farhelm from a terminal) to find the
bundle. When `FARHELM_SUPERVISOR_SOCK` is set and a `running-version` exists beside that socket, it runs that version;
otherwise the Installed one. If the version the Running record names is missing, the supervisor that wrote it is not
running any more, and the forwarder uses the Installed version instead.

enforced_by: check:scripts/test-install-sh.sh

### R-MHC7G: The forwarder claims the version

Before starting the version the forwarder claims it: it opens that version's `farhelm` on descriptor 8 (written
`{ command exec 8<"$path"; } 2>/dev/null`, so a failed open neither ends the shell nor prints anything, and the
forwarder's own error output is untouched) and runs that `farhelm` once as `internal version-lock 8` with all three
standard streams on /dev/null. The lock that run takes belongs to the open file, so it stays after the run exits.

enforced_by: test:crates/farhelm/tests/version_lock_forwarder.rs::the_real_helpers_claim_outlives_the_helper_process,
test:crates/farhelm-supervisor/src/version_lock.rs::the_helpers_claim_outlives_the_helper,
check:scripts/test-install-sh.sh

### R-08269: A held version gets its lock

Exit status 0 means the version is held: the forwarder exports `FARHELM_VERSION_LOCK_FD=8` and `exec`s the version with
descriptor 8 still open. The program adopts that descriptor as its own lock (after checking it is its own file), makes
it close-on-exec and removes the variable before starting anything.

enforced_by: test:crates/farhelm-supervisor/src/version_lock.rs::the_process_adopts_a_handed_down_lock_as_its_own,
test:crates/farhelm-supervisor/src/version_lock.rs::only_the_programs_own_file_is_adopted,
check:scripts/test-install-sh.sh

### R-7340V: The other claim statuses

Status 2 (a `farhelm` from before version locks rejecting the unknown command) and 69 (the filesystem cannot lock) start
the version without a lock, with descriptor 8 closed and no variable. Anything else (75: the version is gone or still
exclusively held) closes descriptor 8 and chooses again, up to three times, then prints one line and exits 127, except
for a custom agent's conversation reporter and agent hooks (R-YMYVG).

enforced_by: test:crates/farhelm-supervisor/src/version_lock.rs::the_helper_asks_for_a_retry_when_the_version_is_gone,
test:crates/farhelm-supervisor/src/version_lock.rs::the_helper_asks_for_a_retry_while_the_version_is_held_exclusively,
check:scripts/test-install-sh.sh

### R-N2MA1: A missing Installed version is chosen again

The forwarder reads Installed again, within the same three tries, and fails (one line and a non-zero exit, except as
R-YMYVG says) only when the version it read last is still missing.

Why: an install may have moved Installed on and pruned that version after it was read.

enforced_by: check:scripts/test-install-sh.sh

### R-YMYVG: What the forwarder passes through

The forwarder `exec`s `Contents/Versions/<version>/farhelm` with the arguments and the caller's environment variables as
they are (the shell itself may add `PWD`, `SHLVL` and `_`, and a claimed start adds `FARHELM_VERSION_LOCK_FD`), and for
every invocation other than a custom agent's conversation reporter it passes the standard streams through as they are.

Exception: for `custom-agent report-conversation`, unless the only further argument is `--help` or `-h`, the forwarder
sends its output to /dev/null before choosing a version and exits 0 even when it fails itself (R-V7BFG's exception).

Exception: for an agent hook (`internal hook` and `internal goose-hook`), when the forwarder cannot choose or claim a
version, it prints no error and exits 0. For `internal hook --vendor antigravity` it then prints `{}` and a newline, the
answer that agent expects from every hook. A hook that starts keeps its standard streams.

Why: the custom agent contract promises that the reporter stays silent and exits successfully (R-6GZAH), hooks promise
the same (R-Z9T8Q, R-6XA7Y), and a forwarder failure would otherwise print into the agent's terminal and fail the
agent's script or hook.

enforced_by: check:scripts/test-install-sh.sh,
test:crates/farhelm/tests/version_lock_forwarder.rs::the_forwarder_keeps_a_custom_report_quiet_during_an_exclusive_version_hold,
test:crates/farhelm/tests/version_lock_forwarder.rs::the_forwarder_keeps_agent_hooks_quiet_during_an_exclusive_version_hold,
test:crates/farhelm/src/main.rs::the_forwarders_answer_for_every_hook_is_the_hooks_own

### R-4JG3T: The forwarder leaves supervisor.lock alone

enforced_by: review

### R-P6SWG: The ownership record's format

The ownership record, `Contents/.farhelm-installation` (mode 0600), keeps the format name and the first two
NUL-terminated fields older installers read (`farhelm-app-v2`, then the Terminal link) and appends three: a random
installation id (32 hex digits), a generation, and a state (`complete`, `installing` or `removing`).

enforced_by:
test:crates/farhelm-supervisor/src/installation/mod.rs::the_extended_record_round_trips_and_keeps_the_old_prefix,
check:scripts/test-install-sh.sh

### R-82WNQ: An odd generation means unfinished

enforced_by: test:crates/farhelm-supervisor/src/installation/mod.rs::generations_advance_by_parity_and_mint_an_id_once

### R-4KNT1: A two-field record

A two-field record, as every older installer writes, means complete with no id; an install gives it an id when it first
advances it.

enforced_by: test:crates/farhelm-supervisor/src/installation/mod.rs::a_two_field_record_reads_as_complete_without_an_id,
test:crates/farhelm-supervisor/src/installation/mod.rs::generations_advance_by_parity_and_mint_an_id_once

### R-NR3X6: Older installers must still read the record

The ownership record must remain readable by supported older installers; changing its representation requires a
compatible path, not just a new writer. Tagged stable installers from v0.23.0 through v0.28.2 accept the
`farhelm-app-v2` NUL-separated link record and the replacement R-W63AJ describes (a newer installation's main program,
Info.plist and forwarder restored to their target).

enforced_by: check:scripts/test-install-sh.sh, review

### R-58KP5: What older installers and uninstallers do with the extended record

Beyond R-DZRB6 (older installers accept the extended record by its first two fields and rewrite it in two-field form):
older uninstallers, which require exactly two fields, refuse the extended record with their own "rerun the installer"
advice.

enforced_by: check:scripts/test-install-sh.sh, review

### R-W63AJ: Installing over a newer version from a Terminal

Installing a supported target over a newer Installed version remains part of the installer contract: there is no
version-order refusal for a Terminal install whose existing version meets the target's upgrade floor, and the target's
own published installer restores the main program, Info.plist and forwarder to that target while retaining the previous
Installed and Running version folders. A run started by an older app's updater is different (R-HBK4S).

enforced_by: check:scripts/test-install-sh.sh, review

### R-HBK4S: Runs started by an older app's updater only update

A run started by an older app's updater, recognized by the checksum file it passes (`FARHELM_INSTALL_SUMS_FILE`), only
updates: it refuses when the app is missing, when the record says an uninstall was interrupted, or when the Installed
version is newer than its target; and it finishes an interrupted install.

Why: an older app cannot show a notice telling its user to run the installer.

enforced_by:
test:crates/farhelm-supervisor/src/installation/install/tests.rs::update_only_runs_refuse_what_an_old_updater_must_not_do

### R-X436N: Downgrades are mechanical only

These compatibility properties (R-W63AJ, R-NR3X6, R-58KP5) are mechanical, not proof that downgrading local databases is
safe, and the updater does not use them to replace withdrawn waiting releases.

enforced_by: review
