# A program's copy that names both selections never reaches the clipboard

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A program may ask the terminal to copy text to the mouse selection and the clipboard in one request. Farhelm honors only
the first one named. When that is the mouse selection, which Farhelm deliberately ignores, the copy is lost and no
message says so.

## Details

Bucket: `other`. The copy is lost silently, but only for programs that send a list not starting with `c`, and none was
identified.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `terminal-emulator-1/f6`, `terminal-emulator-2/f4`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: No cover. `R-3FK26` makes clipboard operations silent on failure because the operating
system's clipboard is outside Farhelm's control; that is not a target Farhelm misread. `R-PT2FR`'s list, which it calls
complete, does not include this.

Location: `vendor/vte/src/ansi.rs:1553`

The OSC 52 dispatch passes only params[1].first() on (`vendor/vte/src/ansi.rs:1553`), so `OSC 52 ; pc ; <base64>`
becomes a store to p. `Term::clipboard_store` maps p to the selection
(`vendor/alacritty_terminal/src/term/mod.rs:2194-2198`), `effects.rs` turns that into `ClipboardTarget::Selection`, and
from there only an empty primary-write marker goes to the client
(`crates/farhelm-supervisor/src/service/grid_stream.rs:794-797` and stash at 854-860). `sc` and any list starting with a
letter the match drops (q, 0 to 7) lose the write the same way. xterm's control sequence document says the field 'may
contain zero or more characters from the set c, p, q, s, 0, 1, 2, 3, 4, 5, 6, and 7' (ctlseqs, OSC 52; looked up during
the review), so a list is valid input. R-FARNY says a program's OSC 52 write to the clipboard selection copies to the
system clipboard, and such a write names the clipboard selection. It also counts as an OSC 52 write, so the notice that
nothing was copied (R-5QGED) is withheld. `tests/side_effects.rs` `clipboard_writes_name_their_target` covers single
letters only. Verify: feed the sequence and look at the notice's target. Fix: hand on the whole field, or look for c
anywhere in it, and store to the clipboard when it is there. The one-letter dispatch is upstream behavior, so the fix is
a vendor patch.

Reviewer's suggested bucket: other; I know of no supported agent that sends a list, and I did not establish one.
Confidence: confirmed from source and xterm's document, not executed.

Possible cover: R-3FK26 (clipboard operations are best-effort and silent on failure) covers the silence, not ignoring a
selection the program named; `effects.rs` documents 'alacritty's mapping; it drops any other name' for single names
only.

`QueryHandler` forwards the single byte unchanged (`crates/farhelm-terminal-emulator/src/queries.rs:356`). The window
leaves the system clipboard alone for a selection write but still counts it as a completed write
(`crates/gui/farhelm-grid-model/tests/model.rs:702-706`: `clipboard_text` None, `clipboard_written` true). That count
suppresses the notice after a drag (`crates/gui/farhelm-gui/src/terminal/attached.rs:1158-1162`, as `R-5QGED`
specifies). The same request with the clipboard named first works. `R-FARNY` (`CONTRACT/terminal-links.md`) also says
this write "is the only path for a selection an app under mouse reporting makes itself".
`clipboard_writes_name_their_target` (`crates/farhelm-terminal-emulator/tests/side_effects.rs:101`) is the test the rule
cites; add list targets to it.
