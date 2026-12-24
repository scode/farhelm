# Typing a folder the way the quick switcher shows it (\~/project) finds nothing

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A row in the quick switcher shows a folder as \~/src/app. Typing \~/src or \~/src/app says that no session matches and
offers to create a session with that name.

## Details

Bucket: `other`. A missed search; nothing launches.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-nav-3/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The module docs ('Matching reads the raw values') describe it as design for escaping. No
rule accepts this case; R-Z5PDW and R-KBCWJ do not say which spelling is searched.
(crates/gui/farhelm-gui/src/session_list/quick_switcher.rs module docs)

Location: `crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:341`

`result_row` draws `super::abbreviate_home`(cwd) (`quick_switcher.rs:1620-1627`) while ranked matches row.info.cwd raw
(:341). A raw /home/user/src/app has no '\~', so any query containing '\~' fails in find and `matching_positions`, the
row disappears, and with nothing else matching the New row is selected, so Enter opens New named '\~/src/app'. The path
marking code already maps between the two spellings (`abbreviated_path_marks`, :304-321), so the mismatch is only in
matching.

Verify: a row with cwd /home/user/src and query '\~/src'.

Fix: also match the abbreviated spelling of the directory, taking the better tier. The mark tests (`tests.rs:311-325`)
pass '\~/work' only for a raw path that itself starts with '\~'.

Reviewer's suggested bucket: other (convenience; nothing launches).

Confidence: confirmed by source.

Possible cover: the module docs ('Matching reads the raw values') describe it as design for escaping, and
R-Z5PDW/R-KBCWJ do not say which spelling is searched; no rule accepts this case.
