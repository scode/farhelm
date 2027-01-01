# Settings still tells users to reinstall before restarting after they already replaced a withdrawn update

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

After a manual repair, Settings can tell users both to reinstall before restarting and to restart now.

## Details

Review report update-1/l1 on 38db4fa0634158dc7323fd006b8fe9c65b3b4738

Source trace closes this lead. In crates/farhelm-desktop/src/updater.rs:1261-1279,663-666 a manual check against a
withdrawn waiting version produces an imperative. Lines 1109-1131 publish it without setting retain_failure for an
ordinary manual check. On the next minute wake after a Terminal install of a different safe newer release, lines
1012-1021,801-822 keep that failure when retain_failure is false. Lines 639-644 no longer cover it with a warning.
crates/gui/farhelm-gui/src/settings/app.rs:96-112 then prints the imperative followed immediately by restart advice,
without naming the new version. Keep the historical failure per R-2NWB4 but separate the remedy from it and show the
imperative only while that release still waits. Verify the published transition from a refused manual check to a changed
Installed record without another check.

Synthesis: The test at updater.rs:4921-4931 manually changes a snapshot to another withdrawn release. It correctly
checks warning coverage but never exercises a safe replacement through record_installed or the Settings restart
sentence. Preserve the historical refusal for the old version without carrying its restart instruction forward.

Suggested bucket: other because misleading recovery guidance. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
