# Two rules disagree on what happens to announcements that are ready behind another dialog

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The spec promises two different things for announcements that are ready while another dialog is in the way. The code
implements only one. No user-visible harm was established, because no route was found where another dialog is open at
the moment of the check.

## Details

Bucket: `other`. A spec contradiction; no route by which it reaches users was found.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-shell-5/l2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-6MZVY (`layers/CONTRACT.md`) describes what the code does.

Location: `crates/gui/farhelm-gui/src/welcome.rs:177`.

`CONTRACT/feedback-announcements-help.md` R-QKS1Y: 'A ready announcement batch behind another modal waits for that modal
to close' (detail holds only '`enforced_by`: review'). `layers/CONTRACT.md` R-6MZVY: a refused batch 'stays pending for
a later window start or reset'. Code: `StartDialogs::decide` (`welcome.rs:177-189`) sets decided = true and calls
`open_pending` exactly once per UI session. `layers::open` (`layers.rs`, `fn open`) refuses only on `has_moved_on`; it
does not look for an open layer, so a batch would stack on top of an unrelated layer rather than wait, and a refused
batch is never retried in that session. Reachability check: the mark is taken in see() and decide() runs from
`cx.defer_in` in the same flush (`welcome.rs:151-160`), a reset closes every layer first, and the only other automatic
opener at start, the SSH sign-in popover (`sign_in.rs` consider/show), needs a drawn anchor and refuses while a focus
layer is open (`sign_in.rs:250`), so the batch always gets there first. How to verify: search `welcome.rs` and
`announcements.rs` for any retry or layer-close observer; there is none. Fix: drop or reword R-QKS1Y to match R-6MZVY,
or add the wait.

Confidence: confirmed for the contradiction and the missing mechanism; unreachability is from source reading.

Possible cover: R-6MZVY (`layers/CONTRACT.md`) describes what the code does.
