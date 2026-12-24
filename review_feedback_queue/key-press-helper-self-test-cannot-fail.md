# The self-test of the GUI key-press helper passes even if its check after the keys is removed

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing is wrong for users today. Keyboard tests of the desktop app rely on a shared helper that checks, after a key
press, that focus and popovers are still valid. The test meant to prove the helper does this passes on an earlier check,
so losing the later one would go unnoticed, and so could focus bugs caused by a key.

## Details

Bucket: `other`. Test defect; the helper does check after the keys today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-goldens-1/f1`, `gui-goldens-3/f1`. Source and contract analysis only, unless
the text says otherwise.

Location: `crates/gui/farhelm-gui/src/test_support.rs:1722`

keys (test_support.rs:344-348) is show_next_frame(cx); cx.simulate_keystrokes(keystrokes); check(cx). show_next_frame
(880-886) calls settle before and after simulating the frame, and settle ends with check. self_tests::keys_checks
(1722-1726) opens a popover on an undrawn anchor through break_unchecked and then calls keys(cx, "a"). The window is
already broken, so the first settle inside show_next_frame panics with 'invariant broken' before any key is sent, and
should_panic(expected = "invariant broken") is satisfied. keys and its test date from ef4facebe7, when keys had no
show_next_frame; dda9c8257c added that call at line 345 (git blame) without changing the test. The test's doc ('[`keys`]
checks after the keys are handled') and the self_tests module doc ('at a moment when only the step under test can see it
... Each test therefore panics in that step's check or not at all') are now false for keys. The other eight self-tests
are sound: click also calls show_next_frame, but click_checks lets the click itself open the bad popover; open, redraw,
press, release, advance, settle and another_window have a single check to reach. The crate's other should_panic tests
expect their own specific messages, so none shares this flaw. To verify by reading: delete line 347 and trace
keys_checks; it still panics from line 345.

Fix: let the key cause the break, as click_checks does (put focus on the opener button and press enter or space), so
only the check after the keystrokes can see it.

Confidence: confirmed by source reading, not executed.

The expected string is the shared prefix from `check_invariants`, so it does not tell the two checks apart.
