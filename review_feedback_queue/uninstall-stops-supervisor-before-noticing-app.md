# Uninstall can stop the background supervisor and only then notice that Farhelm is open

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On a Mac, uninstall is meant to refuse without touching anything while Farhelm is open. It notices an app opened with a
different data folder only after it has stopped the background supervisor of the usual folder. That folder's sessions
then lose their supervisor, until Farhelm is opened again, for an uninstall that does nothing.

## Details

Bucket: `other`. The refusal says the supervisor was stopped, no session or terminal ends, and opening Farhelm recovers
it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `installation-2/f5`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: No cover. `R-VNP95` names only the two state directories, and `R-TN1R7` expects some
refusals after the stop, but `R-VXAVN` says "An uninstall that refuses because the app is open stops nothing."

Location: `crates/farhelm/src/uninstall.rs:430`

`lock_and_recheck` rules out an open app with the helm locks of two directories only, the shell-selected and the default
one (`crates/farhelm/src/uninstall.rs:451`, `runtime_state_dirs`), then stops the planned supervisors (430). An open app
also holds its version for its whole life (`crates/farhelm-desktop/src/bundle.rs`, `hold_supervisor_version`), but
uninstall tests version locks only afterwards, in `hold_versions` (264), so that refusal comes after the stop. Spec:
R-VXAVN's detail says 'An uninstall that refuses because the app is open stops nothing.' R-VNP95
(`crates/farhelm/src/uninstall/CONTRACT.md`) rests on the app using the default directory 'whatever the shell says',
which `desktop_state_dir` (`crates/farhelm-desktop/src/bundle.rs:6-11`) does not guarantee: it honors
`FARHELM_DESKTOP_STATE_DIR` (documented in `crates/farhelm-desktop/README.md:43`) and `XDG_STATE_HOME`. Routes: (1) the
installed app opened from a shell with either variable set, uninstall run from a shell without it, and the default
folder's recorded supervisor still alive from an earlier Finder launch. (2) an app that is starting: it takes its
version before the helm lock, and drops that lock before its embedded helm retakes it
(`crates/farhelm-desktop/src/lib.rs`, `app_lock`); uninstall landing in either window gets the helm lock and stops the
supervisor. The refusal does say the supervisor was stopped and how to get it back (`after_stop`, R-TN1R7), and no
session or terminal ends. A plain reordering does not work, because the supervisor holds the same version. Fix options:
before the stop, try exclusively the versions no planned supervisor runs from, or narrow R-VXAVN's wording to the two
directories uninstall checks.

Reviewer's suggested bucket: other (rare, disclosed, recovers by opening Farhelm). Confidence: confirmed from source for
route 1; route 2 is a short timing window.

Possible cover: R-VNP95 names only the two state directories and R-TN1R7 expects some refusals after the stop; neither
accepts this case for an open app.
