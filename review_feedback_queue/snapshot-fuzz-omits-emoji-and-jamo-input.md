# The hostile-snapshot tests never send the input that edits neighboring cells

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The tests meant to show that a corrupt saved terminal can never crash the supervisor do not try the newest kind of input
that changes existing cells: emoji selectors and Korean letter continuations. A future crash there would not be caught
by them. No crash is known.

## Details

Bucket: `other`. Test coverage only; no crash was found on these paths.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `terminal-emulator-3/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-terminal-emulator/tests/snapshot_fuzz.rs:26-73`, the `OPS` list that `exercise()` feeds into
emulators restored from mutated and crafted blobs.

The list has no U+FE0E or U+FE0F and no Hangul or Kirat vowel or trailing sign. Those inputs do not go through ordinary
printing. `Term::input_emoji_selector` and `emoji_jamo_attachment_point` (`vendor/alacritty_terminal/src/term/mod.rs`,
patch lines 737-862) pick a target from the cursor, the wrap flag and spacer flags, then write to that cell and its
neighbor. Forged fixups can set exactly those flags in combinations live output cannot make, which is what
`crafted_fixup_blobs_never_panic` says it covers ("the emulator must cope with all of them",
`snapshot_fuzz.rs:285-288`). The review-size run is documented as the one to use "when changing the decoder or the
vendored patches" (`snapshot_fuzz.rs:295-296`).

`short_scripts` in `tests/snapshot.rs:1609-1655` has the same gap. The selector cases elsewhere (`snapshot.rs:367-680`,
`tests/common/synthetic.rs:56-69`) start only from states live output makes. `R-4QTDA` names the fuzz tests as its
enforcement.

Reading the selector and jamo paths against forged flags found no out-of-range access: column 0 is refused, the
narrowing and widening branches check the last column, and a one-column grid cannot attach.

Verify: compare `OPS` with the characters handled at the top of `Term::input`. Fix: add a widening, a narrowing, a bare
selector and a jamo continuation to both lists.

Confidence: confirmed from source, not executed.
