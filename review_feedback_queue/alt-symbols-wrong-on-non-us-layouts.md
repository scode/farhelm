# On Linux with a non-US layout, Alt with a digit or symbol can send a different character

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On Linux with a keyboard whose symbols sit on different keys than on a US keyboard, pressing Alt with a digit or symbol
in a terminal sends the program a different key than the one typed. The program then runs another shortcut, or none.

## Details

Bucket: `other`. Wrong keys reach the program, but only for Alt with digits or symbols on non-US layouts under Linux.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-3/f6`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The input-mapping README says that other physical positions do not 'promise non-US
shortcut matching'. It is not a rule, and it accepts no wrong characters.

Location: `crates/gui/farhelm-input-mapping/src/keys.rs:156`

Route, by source: French layout, Alt plus the unshifted & key, in a focused live terminal.

- `vendor/gpui_platform_linux/src/linux/platform.rs:1572-1583`: the text is printable ASCII, so the label is "&".
  `key_char` is "&" too, so no text-input rule at `keys.rs:164-186` applies.
- `infer()` (`keys.rs:266`) maps & to the US pair (7, &): keyCode 55 with Shift implied (`ascii_key`, 326-367).
- `keys.rs:154-157` then sets key.mods to 0 because a real event has native identity, and the real Shift, which is not
  held, replaces the implied one. The message is keyCode 55 with Alt only.
- The supervisor's Alt encoding ignores `key` and uses the US table: `alt_key_mapping(55)` without Shift gives ESC 7
  (`crates/farhelm-supervisor/src/grid_input.rs:517-520`, 547-573). The user typed Alt+&.

The shifted case goes wrong the other way. On the same layout 1 needs Shift, so the label is "1", keyCode 49, and native
Shift is true: the encoder gives ESC !. On a German layout Alt+/ (Shift+7) becomes keyCode 191 with Shift: ESC ?.

KeyCode and Shift are inferred from two different keyboards here: the code says which US key prints the symbol, and
Shift says what was held on the real one. Without native metadata the implied Shift stays and Alt+& encodes correctly,
so for this case the metadata override causes the error.

The old browser client sent the physical key's own keyCode, so it differed too, but never as ESC 7 for &.

macOS is unaffected: Option characters go to text input.

Rule: R-CAP7W says what works over plain SSH must work here, within R-PT2FR's complete list, which has no entry for
this.

Tests: the native projection is US only (`src/tests.rs:205-287`), where the label's implied Shift and the real Shift
always agree. `native_metadata_preserves_keypad_routes_and_original_shift` has only a Ctrl+_ case where they disagree,
and expects text input.

Verify: `map_key` on `Platform::Linux` with native Some(Xkb("AE01"), shift false), key "&", `key_char` Some("&") and alt
set gives kc 55, mods 2; `encode_key` then gives 1b37 instead of 1b26.

Fix: when the label is a printable symbol and Alt is held, keep the Shift that `infer()` implied for that symbol. The
keyCode, Shift pair then names the typed character. Letters keep the real Shift, and so should the Ctrl arm.

Confidence: likely; the code path and the bytes are confirmed by reading, not run. The layout examples come from general
knowledge.

Possible cover: the input-mapping README says other physical positions do not "promise non-US shortcut matching" and
that its tests "do not establish complete international-layout conformance". That limits its coverage and is not a rule
accepting wrong characters.
