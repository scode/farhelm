# When uninstall fails partway, it advises opening an app it may already have deleted

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On a Mac, if uninstall stops Farhelm's background supervisor and then fails halfway through deleting the app, it tells
the user that opening Farhelm will bring the supervisor back. By then the program that opens Farhelm can already be
gone, so that advice cannot work.

## Details

Bucket: `other`. Wrong advice in a rare partial failure, with correct advice printed beside it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `installation-2/f6`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: No cover. `R-TN1R7` asks for this sentence on "A refusal after the supervisor stop", not
on a partial removal. The filter "Rare, self-correcting glitches and imprecise diagnostics" is close, but a failing file
operation is not clearly one of its rare triggers, and the partial removal lasts until the user acts.

Location: `crates/farhelm/src/uninstall.rs:185`

`run_with_inputs` wraps every error of `remove_app_locked` in `after_stop` (`crates/farhelm/src/uninstall.rs:184-185`,
text at 580-589), including errors from `removal::remove_app_held`, which come after files were deleted. The plan
deletes Contents/MacOS/farhelm-desktop early (`crates/farhelm/src/uninstall/app.rs:269`), before Farhelm.icns,
Resources, Info.plist and every late piece (274-306), so any failure at those later steps leaves no app program to open;
R-0PJT2 (`SHARED/mac-bundle-layout.md`) makes that file the app's main program. The same output also says 'Uninstall is
incomplete. Resolve the reported failure and rerun \~/.local/bin/farhelm uninstall', so the user gets one working and
one impossible instruction. Until the failure is resolved or Farhelm is reinstalled, sessions stay without the
supervisor. R-TN1R7 asks for this sentence on 'a refusal after the supervisor stop', not on a partial removal;
`after_stop`'s own comment also speaks only of refusals. Route: app closed, its supervisor still running,
`farhelm uninstall`, and a file operation that fails after the first early pieces, for example a locked or unwritable
Resources folder or Info.plist. `a_refusal_after_the_stop_says_the_supervisor_was_stopped` covers only the
version-in-use refusal, and `an_interrupted_uninstall_records_removing_first_and_a_retry_finishes` runs without a
supervisor, so no test sees the combination. Fix: keep the 'opening Farhelm' half for errors raised before removal
starts; once it has started, say only that the supervisor was stopped and that finishing the uninstall or reinstalling
is the way on. The same boundary is needed to stop a refusal that removed nothing from being described as an incomplete
uninstall.

Reviewer's suggested bucket: other (wrong advice in a rare partial failure, correct advice printed beside it).
Confidence: confirmed from source, not executed.

Possible cover: R-TN1R7 does not extend to partial removals.

The whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9` adds this. The same note is also
shown in the wrong place when its advice is possible. `after_stop` (`crates/farhelm/src/uninstall.rs:577-586`) adds the
note with `error.context`, which makes it the outermost message. `main` prints it as
`Error: uninstall had already stopped the desktop app's supervisor; opening Farhelm starts it again`, and the real
reason follows under `Caused by:`.

An ordinary case: the app is closed, its supervisor still runs, the user confirms, and a Farhelm command in another
terminal holds the version. The headline then tells the user to open Farhelm, while the reason below it tells them to
quit whatever uses Farhelm and run uninstall again. The plan `host-uninstall-is-complete`, PR 1, keeps wrapping refusals
in `after_stop`, so it would keep this order.

Fix: print the cause first and the note about the supervisor after it. The test
`a_refusal_after_the_stop_says_the_supervisor_was_stopped` checks only that both texts appear. Confirmed from source;
nothing was run.
