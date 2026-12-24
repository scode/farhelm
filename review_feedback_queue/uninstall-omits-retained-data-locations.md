# Uninstall does not say where it left the user's data

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

After uninstalling, Farhelm says only that user data was retained, not where. If the shell sets a custom state location,
the plan shown before removal names only that one, although the desktop app opened from Finder keeps its data in the
default folder, which also stays.

## Details

Bucket: `other`. Information only; nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `installation-2/l1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: No cover. `docs/install_uninstall.md` says "The output names the known retained state
location", which the preview does for one directory only. `R-S2GM6` requires completion to name the locations.

Location: `crates/farhelm/src/uninstall.rs:205`

On success `run_with_inputs` adds only 'Farhelm uninstalled. User data was retained.'
(`crates/farhelm/src/uninstall.rs:205`). R-S2GM6 (`CONTRACT/install-local.md`): 'Completion names the retained data
locations; retaining data must not be presented as erasing all traces of Farhelm.' The preview prints a single 'retain
data under' line for the shell-selected directory (152). On macOS `runtime_state_dirs` (451) already returns the default
directory as well, because an app opened from Finder does not see the shell's `XDG_STATE_HOME`; uninstall locks that
directory and deletes its running-version file but never tells the user that data stays there.
`scripts/test-uninstall.py::test_fresh_preview_and_remove`, named as enforcing R-S2GM6, does not check the output for
the location. Fix: print every retained state directory in both the preview and the completion message.

Reviewer's suggested bucket: other (information only; nothing is lost). Confidence: confirmed from source.

Possible cover: `docs/install_uninstall.md` says 'The output names the known retained state location', which the preview
meets for one directory.
