# Copying a reply also copies its age, so a pasted command gets an extra word

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You ask for a command and the agent answers with just that command. A few minutes later you drag over it and paste it
into a shell. What arrives is `git reset --soft HEAD~1 3m`: the small grey age beside the reply came along as an extra
argument. For a very fresh reply it is `<1m`, which a shell reads as input from a file named `1m`. Nothing says that the
copied text differs from the reply, and since a drag always takes whole lines you cannot leave the age out.

## Details

`copy_selection` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:6118-6153`) appends two spaces and the row's status,
then two spaces and its time, to every selected row that has them. A finished reply's age is put on the first row the
reply draws (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2286-2294`). A fence line draws no row, so for a
reply that opens with a code block that row is the first line of code. Copy table already leaves the time out
(`copy_table`, `view.rs:8013-8033`).

Verify: `tests.rs:30997` expects `I will check 1m` on the clipboard and `tests.rs:31037` expects `The plan <1m`.

Fix: leave a reply's age out of a selection's copy. The times of tool calls and turns belong to those rows' own words
and could stay, although `ran-command-has-no-clean-copy` from the same review asks for a clean copy there too.

Suggested bucket: `high`. It alters the text most likely to be copied, on every copy of a whole answer, and is easy to
miss. The changed command is one the user then runs, so harm is possible, but an extra argument usually makes the
command fail; no established route to losing data was found, which is why this is not `highest`. Confidence: confirmed
from source and tests.

Possible cover: R-Z6HX9 says "Selection keeps stats and visible times" and R-NZ6AQ repeats it. Both specify it without a
reason or an acceptance.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
