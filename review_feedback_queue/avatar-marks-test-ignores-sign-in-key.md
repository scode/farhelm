# The test that says an avatar draws 'no other mark' never checks the amber sign-in key

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

In an ordinary test run, the key that tells a user that a host needs a sign-in could disappear from the rail, or show on
every host, without a failure. Only the separate screenshot comparison should catch it.

## Details

Bucket: `other`. A gap in one test, with other coverage and no known product defect.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-nav-4/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-GN80N is enforced by review only, and the ssh-sign-in screenshot goldens cover the key,
but ordinary test runs skip them.

Location: `crates/gui/farhelm-gui/src/session_list/host_rail/tests.rs:1778`

`avatar_marks` draws `host-rail-sign-in-<id>` when `status.sign_in` is set
(`crates/gui/farhelm-gui/src/session_list/host_rail/status.rs:197-212`). A search of crates/gui/farhelm-gui/src finds
that selector only where it is defined. `each_avatar_draws_its_dot_and_names_its_phase` says each avatar draws "its
connection dot and no other mark", but its lists hold only the update, ring and warning marks
(`host_rail/tests.rs:1811-1842`), so a stray key would pass. The goldens ssh-sign-in-code, -duo, -host-key and -notice
draw the session list with one host waiting on a question and one needing sign-in, and ssh-sign-in-needed draws the same
two hosts without the question; the scene's docs name "the two key badges"
(`crates/gui/farhelm-gui/src/goldens/sign_in.rs`, `crates/gui/farhelm-gui/src/goldens/mod.rs:1313-1342`). Goldens are
ignored in ordinary runs (`goldens/mod.rs` module docs). I read the scenes, not the pictures.

Fix: add `host-rail-sign-in-<id>` to the test's absent marks, and a case that expects it.

Reviewer's suggested bucket: other; a gap in one test, with other coverage and no known product defect.

Confidence: confirmed from source.

Possible cover: R-GN80N's `enforced_by: review`, and the ssh-sign-in goldens.
