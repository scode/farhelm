# Trying another choice in the template editor loses the host, recipe or permission flags

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has a template with a host chosen. They click New container to see what it offers, then click Existing host
again. The host is gone, and Save says to choose one.

The same happens to a long line of custom permission flags after one mistaken pick in Approvals. The editor has no undo
short of discarding every edit. In the same editor, changing the destination type or switching between Agent and Command
keeps what was entered, so the loss is unexpected.

## Details

Confidence: confirmed from source and from tests that pin it.

`choose_runs_on` (`crates/gui/farhelm-gui/src/templates/editor.rs:591-608`) replaces the host with an empty value, or
the environment with the new choice's first recipe and place. `choose_permissions` (about `editor.rs:560-585`) drops the
flags for every choice but Custom. `templates/editor_tests.rs:1337-1343` and `1872-1882` pin the two.

Fix: while the editor is open, remember the last host, recipe, place and flags, and put them back when the user returns
to that choice. The saved template need not hold the unused ones, which is what the code comments care about.

Bucket: `other`. What is lost is unsaved input, or a value the saved template still has.

Coverage: none found.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
