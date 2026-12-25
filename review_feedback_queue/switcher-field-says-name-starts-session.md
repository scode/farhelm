# The quick switcher's empty field says that typing a name starts a session

Reviewed commit: dec019413019b07ae7dc5b7ba799df62b8dffc2f

## TLDR

The empty field of the quick switcher reads "Jump to a session, or type a name to start one…". Typing a new name and
pressing Enter starts nothing. It opens the New form with the name filled in, and the user still has to press Launch.

## Details

Bucket: `other`. Wrong wording only; the form that opens shows that nothing has started.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; nothing was executed.

Coverage check when recorded: not covered. `switcher-hint-says-enter-starts-session.md` (`fix code`) is about the hint
below the field, "on no match starts a session with that name". Its outcome and its plan, `launcher-lists-stay-steady`
(PR 4), change that hint only. No accepted gap, TODO.md entry or BUGS.md entry covers this text.

Location: `crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:555` (`QuickSwitcher::new`, `Mode::Sessions`)

What the rules say: R-C13SA: "Neither a name pick nor a template pick in the quick switcher launches a session; Launch
remains the user's action." R-NS099: picking the row opens New with that name. R-ZRXNE wants naming examples in the
empty field but doesn't give these words.

The words are looser than the hint's: "to start one" can be read as beginning to set one up. But the two stand together,
and once the hint says "opens New with that name", the field above it would still promise more.

Verify: `session_list/quick_switcher/tests.rs:1995` pins the words, in the test that also checks "fix login bug".

Fix: use words that promise only the form, for example "Jump to a session, or type a name for a new one…", and change
the test. It belongs in the same change as the hint. Picture tests that draw the empty switcher may change too; that
wasn't checked. The template list's own text, "Start a template…", is a separate question, since a pick there can start
a session.

Confidence: confirmed from source; not executed.

Possible cover: none found.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds this. The New row's hover help
calls the value a "title" (`NEW_ROW_HELP`, `crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:161`), where the
row itself and the New form call it a name. The same edit can align it. Confidence: confirmed from source, not run.
