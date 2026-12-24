# The command uninstall suggests looks up the wrong file when a folder name has an accent

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When uninstall says something still uses Farhelm, it prints a command to find out what. If the home or state folder's
name contains an accented or other non-English character, pasting that command looks up a file that does not exist, so
the user is not told what to quit.

## Details

Bucket: `other`. A broken hint in an otherwise correct refusal.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `installation-2/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: No cover. `R-4MRGE` accepts paths with characters "a shell or terminal interprets"; an
accented letter is not one, and the damage here comes from Farhelm's own escaping.

Location: `crates/farhelm/src/uninstall.rs:269`

`in_use` (`crates/farhelm/src/uninstall.rs:266-273`) and the supervisor-lock refusal
(`crates/farhelm/src/uninstall/locks.rs:325-332`) print `lsof {path_text(..)}`. `path_text`
(`crates/farhelm/src/uninstall/ownership.rs:411`) wraps the path in double quotes and turns bytes outside printable
ASCII into literal \xNN, which a shell passes through unchanged inside double quotes. The same module already avoids
this elsewhere: `InstallLock::acquire` (`locks.rs:95-118`) says 'Diagnostic byte escapes are not shell arguments' (109)
and uses `farhelm_proto::text::shell_quote` with a manual fallback. The test
`a_version_in_use_refuses_naming_it_and_removes_nothing` (`uninstall.rs:680`) pins the `path_text` form as 'quoted for
pasting', with an ASCII path, so it cannot notice. R-697Z8 and R-5P1FX promise an lsof command that shows the holder.
Route: a macOS home folder or `XDG_STATE_HOME` with a non-ASCII character, plus a held version or supervisor lock. Fix:
use `shell_quote`, with InstallLock's fallback, and give the test a path with an accent.

Reviewer's suggested bucket: other (a broken hint in a refusal). Confidence: confirmed from source (the shell behavior
is standard quoting, not executed).

Possible cover: R-4MRGE (`CONTRACT/security.md:432`) trusts the state directory path not to hold characters 'a shell or
terminal interprets'; an accented letter is not one, and the damage here comes from Farhelm's own escaping. R-039HR
covers only paths that are not valid UTF-8.
