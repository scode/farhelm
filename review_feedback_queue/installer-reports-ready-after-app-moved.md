# The installer says Farhelm is ready although the app was moved away while it ran

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the user drags Farhelm out of `~/Applications` or to the Trash while an update started from Terminal is being
written, the installer updates the moved copy and says Farhelm is ready. The `farhelm` Terminal command still points at
the old place, where there is nothing or a different app.

## Details

Bucket: `other`. Nothing is lost, and moving the app back or running the installer again repairs it. The window lasts as
long as the installer's locked work.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `installation-1/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-792JG` accepts that the work follows a moved app, but says nothing about the link or
the success message. The filters for rare glitches do not match, because the consequence is a reported success that did
not happen.

Location: `crates/farhelm-supervisor/src/installation/install.rs:351`

update() works through the opened Contents/ folder and so follows the moved app, as R-792JG intends. run() then calls
`place_link` (`install.rs:351`), which builds its target from the path `self.app_path` and never checks that the app
there is still the one updated. An existing link with that text is accepted as correct and a missing one is created.
run() returns Installed{updated:true}, and `scripts/install.sh` prints `Farhelm <v> is ready`. R-0SAFR lists 'reporting
a result that did not happen' as never acceptable. The rebuild path does compare identity.
`the_update_follows_the_app_it_checked_when_finder_moves_it` (`install/tests.rs`) asserts the update lands in the moved
app and the newcomer is untouched, but nothing about the link or the reported result.

An app-started update is not told a false success by this: R-YSM2V judges it by the Installed record, which the updater
reads by path under \~/Applications (`read_installed_record`, `crates/farhelm-desktop/src/updater.rs:455`, wired at
402), and that path is then missing or another app's.

Verify: extend that test to look at the link target and the result.

Fix: after update(), compare the identity at `APP_NAME` with the inspected one (`Found::Ours` carries it, but run()
drops it for the versioned case) and refuse or add a note naming what happened.

Reviewer's suggested bucket: other. The window is the length of the locked work, nothing is lost, and moving the app
back or rerunning the installer repairs it. Confidence: confirmed (source only, not run).

Possible cover: R-792JG accepts that the work follows the app; it says nothing about the link or the success message.
