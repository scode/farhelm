# A damaged saved terminal can be restored with contents no terminal can hold

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the saved state of a terminal is damaged or forged, Farhelm can bring the terminal back showing characters that a
terminal cell can never contain, instead of reporting the terminal as unavailable. A written rule promises a stricter
check than the code makes. No harm beyond a wrong-looking terminal was found.

## Details

Bucket: `other`. Only a corrupt or forged saved terminal reaches it, and no loss, crash or security effect was found.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `terminal-emulator-2/f1`, `terminal-emulator-3/f5`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: No cover. `R-4QTDA` promises a typed error for a corrupt or forged saved terminal, and
`R-0T985` trusts processes of the same account; neither accepts reading impossible cells. The rule's own detail section
is empty.

Location: `crates/farhelm-terminal-emulator/src/snapshot/v1/wire.rs:609`

`Reader::cell` (`wire.rs:609-667`) validates that the character is a Unicode scalar, the number of combining characters
(`V1_MAX_ZEROWIDTH`), known flag bits, colors and `check_link`. It does not check what the characters are. Live output
cannot store a control character other than tab in a cell: `Term::input` returns when c.width() is None
(`vendor/alacritty_terminal/src/term/mod.rs:1527-1530`), and only characters of width 0, or a contextual jamo or a
variation selector, are ever pushed as combining marks (`mod.rs:1505-1550`). So cell.c = U+001B or U+000A, and a
combining list holding 'A' or U+001B, decode without error. `crates/farhelm-terminal-emulator/INTERNALS.md`, R-2YXHK:
'Snapshot fixups must hold only cells live output can make.' The rule's cited tests (`tests/snapshot.rs`
`malformed_v1_blobs_are_refused`, `fixups_at_version_1_s_limits_restore_whole`) cover counts, colors, flags and links
but no character content. Where the value goes: `Emulator::screen_text` pushes cell.c and the marks as they are
(`src/screen.rs`, `screen_text`), so a newline in a cell adds a row to what status detection reads;
`grid_output.rs:201-231` puts them in the run text sent to the viewer. The next snapshot is not corrupted: paint's
classify sends any cell whose character has no width to a fixup again (`paint.rs:571-627`). The module's own reading
rules (`src/snapshot/v1/mod.rs`, step 4) list the refused cases without character content, so rule and module docs also
differ. Harm beyond a wrong-looking terminal was not established: writing such a blob takes a corrupted blob or a
process of the same account, which R-0T985 trusts. How to verify: compare `Reader::cell` with `Term::input`. Fix: refuse
a cell character with no width other than tab, and combining characters live output cannot attach (keeping the jamo that
unicode-width calls printable), or narrow R-2YXHK to what is checked; version 1 is frozen, so refusing more needs the
argument that no encoder ever wrote such a blob.

Reviewer's suggested bucket: other; only a forged or corrupt blob reaches it and no loss or security effect is shown.
Confidence: confirmed by source; nothing was executed.

Possible cover: R-4QTDA (untrusted blobs; it promises a typed error for a corrupt or forged one), R-0T985 (same-account
trust).

The same gap exists for cell flags. `Reader::cell` takes any combination of the known flag bits, and `bits_to_flags`
(about `wire.rs:705-722`) refuses only unknown bits, so a forged cell can be a wide lead, a spacer and a leading spacer
at once. The version 1 docs (`src/snapshot/v1/mod.rs`, "Reading", step 4) list exactly what counts as "a cell no live
output can make": the mark count, the OSC 8 link limits and marks on a cursor template.
`crafted_fixup_blobs_never_panic` deliberately feeds "flags no output combines" and says "the emulator must cope with
all of them" (`tests/snapshot_fuzz.rs`, about 283-290). `malformed_v1_blobs_are_refused` checks an unknown flag bit but
no impossible combination of known ones (`tests/snapshot.rs:704`). Reading the selector, jamo, overwrite and resize
paths against such flags found no panic.

For the flags, the safer fix is to narrow `R-2YXHK` (`INTERNALS.md:19` and `:70`) to the limits version 1 lists and to
say that other combinations are accepted and must be survived (`R-4QTDA`). Tightening the reader is risky: version 1 is
frozen and must read every blob already kept (`R-N3SAM`), and real states include orphaned halves of wide characters.
