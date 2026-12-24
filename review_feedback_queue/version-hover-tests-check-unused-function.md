# The version hover's tests check a function the app never calls

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

No user-visible fault today. The tests listed as guarding what the version's hover says when no updater runs check a
function left over from the old app, so a wrong hover in the shipped window would not fail them.

## Details

Bucket: `other`. Test and citation accuracy only.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-shell-4/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/update_readout.rs:287`.

`version_tooltip` (`update_readout.rs:287-309`) is called only by this file's tests. The shipped hovers come from
`version_help` in `sidebar/header.rs` (no updater) and from `farhelm_desktop::updater::readout` (with an updater), as
R-YCZ4C says. Yet `a_window_without_an_updater_names_its_build_without_update_advice` is cited in `enforced_by` for
R-VA304 (`CONTRACT/app-updates.md`) and R-WE2S2 (`desktop/INTERNALS.md`), and
`an_updater_readout_supplies_the_release_windows_hover` for R-VCW6N. `a_build_mismatch_names_the_helm_and_the_window`
specifies a hover the app cannot show: per R-43VDK the window talks only to the helm it embeds, which is its own build.
The `has_updater == false` branch of `idle_tooltip` is likewise reached only through `version_tooltip` or, for
development builds, not at all in shipped code.

Also: `a_build_stamp_is_escaped_and_never_shown_as_nothing` (the last test in `update_readout.rs`) says a stamp 'in the
readout's words' is escaped, but it calls only `farhelm_proto`'s `escaped_or_placeholder` and none of this module's
functions. Removing the escaping from `idle_tooltip` would leave it passing; only the mismatch test sees escaping,
through the unused function. Harmless today, because the running version is the app's own compiled-in stamp.

What limits the harm: `sidebar/tests.rs:207-212` checks `version_help` directly for one development and one release
version, and the R-VCW6N test still pins the words of `idle_tooltip`(_, true), which the updater does use. Only the
release-candidate and dev-release cases are untested on the shipped function, and `version_help` handles them correctly
on reading.

Verify: search for `version_tooltip` under crates; every use is in `update_readout.rs`.

Fix: remove `version_tooltip` and the mismatch test, point the release, candidate and dev-release cases at
`version_help`, have the stamp test go through `idle_tooltip`, and correct the citations.

Confidence: confirmed.
