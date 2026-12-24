# After removing the Mac app by hand and reinstalling, new local sessions may fail to start

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On a Mac, a user who removes Farhelm the way the docs describe for a broken or too old installation (quit, move the app
to the Trash, install again) probably ends up with the new app attached to the old version's background process. New
local sessions then fail to start, or the local host refuses the connection, until that process is ended by hand or the
Mac restarts. This rests on macOS behavior that has not been checked.

## Details

Bucket: `high`. If the premise about macOS holds, local sessions stop working and nothing tells the user which process
to end. The premise is unverified, so `other` is possible; the higher bucket is taken because of the doubt. No data is
lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `installation-1/l8`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-8TBZK` says macOS exposes only the program's path, and `R-93MYF` accepts a supervisor
treated as foreign, but only after a crash before the record is written. Neither covers this. The filter "Harm whose
route is not established in shipped code" may fit, since the macOS premise is unverified. It is kept because the missing
step in the documented manual removal is established from the documents and `R-QG9WJ`.

Location: `crates/farhelm-supervisor/src/managed_supervisor.rs:270`

Route: `docs/install_uninstall.md` (the manual fallback, about lines 150-160) and
`website/src/content/docs/docs/get-started/uninstall.md:95-97` say to stop sessions, quit Farhelm and move
`~/Applications/Farhelm.app` to the Trash; the first also says to stop manually started processes. Neither passage says
the app's own supervisor keeps running after quit (R-QG9WJ), and the user did not start it by hand.

On macOS observe() can only compare the running image's path with the recorded one (`managed_supervisor.rs`, observe;
`procs.rs`, `process_image`). If the kernel reports the program's current path, it is now under \~/.Trash, so observe()
says RunsSomethingElse. `own_supervisor` (`crates/farhelm-desktop/src/lib.rs:1159`) returns None for that without
logging, and `plan_local_supervisor` (`lib.rs:955-969`) reuses any answering supervisor that is not the app's own. The
pid and start identity still match, so the record does name this very process.

What the reused supervisor does (source): it keeps the program path it resolved at startup
(`crates/farhelm-supervisor/src/service/core.rs:6524`) and starts every new session's window from it
(`core.rs:8361-8363`). With another version reinstalled, `Contents/Versions/<old>/farhelm` is not there, so those starts
fail. A supervisor on another protocol version is still classed as answering
(`crates/farhelm-helm/src/provisioning/backend.rs:207`), so it is reused as well, and the connection is refused for the
version difference. The below-floor fallback, which reinstalls over an old release, is where a version difference is
most likely. With the same version reinstalled, the path works again.

If the old app is deleted rather than moved, `a_running_supervisor_matches_after_its_program_is_replaced` is the
repository's evidence that the recorded path is still reported, and the replacement works.

Missing premise: that `proc_pidpath` reports the new path after the enclosing folder is renamed. I expect it, but found
no test or recorded observation here. A Mac test that renames the folder of a running stand-in and calls observe() would
settle it.

Fix: tell a moved program apart from an exec'd one (for example by comparing the file at the reported path with the
recorded device and inode), and add the background supervisor to the manual steps in both documents.

Reviewer's suggested bucket: high if the premise holds: rare, but local sessions stop working and I found nothing that
tells the user which process to end. No data is lost. Confidence: likely, on that premise.

Possible cover: R-8TBZK says macOS exposes only the path; R-93MYF accepts a supervisor treated as foreign, but only
after a crash before the record is written.
