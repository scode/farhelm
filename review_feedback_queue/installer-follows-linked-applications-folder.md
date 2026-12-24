# The installer follows a linked \~/Applications folder, although the rule says it does not

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If a user has made `~/Applications` a link to another folder, the installer installs through the link. The written rule
says it never follows a link there. No loss or wrong target was found, so this is a mismatch between rule and code.

## Details

Bucket: `other`. No loss or wrong target was found; the rule and the code disagree.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `installation-1/l1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: No cover: `R-792JG` states the opposite of what the code does for this one folder.

Location: `crates/farhelm-supervisor/src/installation/mod.rs:197`

`lock_installation` (`crates/farhelm-supervisor/src/installation/mod.rs:189-202`) creates and opens `applications` by
path with RDONLY|DIRECTORY|CLOEXEC and no NOFOLLOW; `scripts/install.sh:1160-1172` sets `app_parent` to
$HOME/Applications and runs mkdir -p, with no link check in the hand-over section. R-792JG
(`crates/farhelm-supervisor/src/installation/INTERNALS.md`) says 'Under the lock the installer opens `~/Applications`,
the app and its folders without following links', and `dirs.rs:9-10` says every open refuses a symbolic link (true for
the opens in `dirs.rs`, not this one). Source-only conclusion: installer, uninstall and updater call the same function,
so all of them lock the same target inode and exclusion still holds. Fix: either say in R-792JG that \~/Applications
itself may be a link, or add NOFOLLOW and a refusal with advice. Changing the code would lock out users who deliberately
link that folder, so the wording looks like the better fix.

Reviewer's suggested bucket: other, no user-visible harm established. Confidence: confirmed (source).
