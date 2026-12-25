# Attached files with non-Latin names arrive as rows of underscores

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user drops two PDFs with five-letter Russian names, one meaning "report" and one meaning "estimate", and writes
"compare the report with the estimate". The prompt shows two paths that end in `_____.pdf` and `_____-1.pdf`. The user
cannot check which is which, and the agent never learns the real names. Nothing says that the names were changed.
Accented Latin names lose letters in the same way.

## Details

`sanitize` (`crates/farhelm-supervisor/src/attachments.rs:189`) keeps only ASCII letters, digits, dot, dash and
underscore (`is_shell_safe`, `:74`) and turns every other character into an underscore. `name_candidates` (`:268`) then
adds a number when names collide. The doc comment says that distinct names stay distinct, which is untrue for two such
names of equal length.

The stated reason is that the path must survive being typed at a shell. The window already quotes a path that needs it
(`shell_safe_path`, `crates/gui/farhelm-gui/src/terminal/attachments.rs`), and a chat hands the path to the agent as
data. In a chat the chip shows the original name before sending, but the agent still gets only the changed path.

Fix: keep letters and digits of every script and go on replacing spaces, control characters, invisible characters and
shell punctuation. `truncate_name` (`:211`) cuts by bytes and assumes ASCII, so it has to cut at a character boundary.
To verify, attach two files with non-Latin names of the same length;
`sanitizing_makes_names_shell_safe_without_rewriting_safe_ones` pins the present result.

Confidence: confirmed from source. Suggested bucket: `other`; the contents arrive intact, but it affects every
attachment of a user who names files this way.

Possible cover: none found. `CONTRACT/attachments.md` does not mention renaming, and R-YWXPG is about a name that is
already taken.

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.
