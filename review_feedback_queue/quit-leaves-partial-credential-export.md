# Quitting during a configuration export can leave a hidden partial file with credentials

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the app is quit in the moment it is saving a configuration export, a hidden partial copy can stay in the chosen
folder. With 'include credentials' on it may hold secrets in the clear. The app tells users to delete the exported file
when done, but nothing tells them about this one.

## Details

Bucket: `other`. The copy is readable only by the user's own account (mode 0600), sits in the folder the user chose for
the same contents, and the window is one short write. No route by which someone else reads it is shown; one would move
it to highest.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-client-crate-2/l4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-CH45P says leftovers 'grown only by a rare explicit user action' are not a leak and
'need no extra cleanup machinery', which may cover the leftover as disk use. It does not speak of credentials left in
the clear, and its detail points to cleanup on quit (R-NVVVC), which R-NVVVC calls the default fix. (INTERNALS.md
R-CH45P, R-NVVVC; crates/farhelm-helm-client/CONTRACT.md R-BX66A)

Location: `crates/farhelm-helm-client/src/transfers.rs:799`.

`write_private_atomically` (`transfers.rs:799-836`) creates `.<name>.<uuid>.partial` and removes it only when a step
returns an error. It runs on `spawn_blocking` on the helm client's own runtime.

Route: Settings, export with credentials, choose a file, then quit from the app menu or close the main window while the
file is being written and synced. Quit path, from source: the GUI's `quit_handler`
(`crates/gui/farhelm-gui/src/bootstrap.rs`) runs the host's `on_quit` and returns an already finished future; GPUI's
shutdown waits only for such futures, at most 200 ms (`vendor/gpui/src/app.rs:86,1381-1417`). `on_quit`
(`crates/farhelm-desktop/src/lib.rs:253-262`) asks the embedded helm to stop, runs `cleanup_native_downloads()`, and
saves the window frame; none of it knows of the export. On macOS the process then ends inside GPUI's event loop (doc of
run(), `lib.rs`). On Linux run() goes on to drop the bootstrap, which joins the embedded helm's monitor thread
(`lib.rs:894-904`), not the client's runtime; `HelmConnection::drop` uses `shutdown_background`, which does not wait
either. The helm's stop may happen to give the write time to finish on Linux, but nothing orders them. Closing Settings
does wait for an export (`settings/transfer.rs` `holds_close()`), so quit is the exception. `INTERNALS.md` R-NVVVC: 'the
fix there is to run that cleanup on the quit path', which downloads do and this does not. The comment in `export_config`
(`transfers.rs`) that the temporary file 'is always either renamed or removed' does not hold on quit. Limits on the
harm: one bounded local write plus fsync, mode 0600, a folder the user chose for the same contents, destination
untouched.

Fix: register the temporary while it exists and remove it on the quit path; no start-up sweep (R-7NVTN).

Confidence: confirmed from source that nothing waits or cleans up; not executed.

Possible cover: `INTERNALS.md` R-CH45P, if the maintainer reads it that way: 'Files left behind are not a leak when
bounded by a fixed amount, grown only by a rare explicit user action', with the detail 'Such files need no extra cleanup
machinery.' It does not mention credentials, and its detail refers to cleanup on quit (R-NVVVC).
