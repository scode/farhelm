# A session started with a leading variable or a quoted path is named by the wrong word

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Starting a command with a variable in front, as in `PORT=3000 npm run dev`, is an ordinary shell habit. Farhelm then
describes the session by the variable: its menu header reads "PORT=3000 · Running", and the quick switcher, the Rename
dialog and the hover card say the same where the program's name belongs. A program in a quoted path containing a space
is named by a piece of the path.

## Details

This came from the whole-product user-experience review. It rests on reading the source; nothing was run.

`program_name` (`crates/gui/farhelm-gui/src/session_list/menu.rs:1621-1624`) takes the first whitespace-separated word
of the command line and then the part after its last slash. The hover card's agent line calls it as well
(`crates/gui/farhelm-gui/src/session_list/summary.rs:292`). A command launch keeps its text exactly as typed
(`crates/farhelm-proto/src/session_launch.rs:545`), so leading assignments reach the function. An assignment whose value
holds a slash, such as `CONFIG=/etc/x npm start`, is shown as just "x". The function's own comment notes that the
previous app split the line as a shell would and that a quoted name is now cut at the space.

To verify, call `program_name` with `PORT=3000 npm run dev` and with `"/opt/My Tools/agent" run`.

Fix: split the line as a shell does, skip leading `NAME=value` words, and fall back to the first word when that leaves
nothing.

Confidence: confirmed from source.

Suggested bucket: `other`. It is cosmetic, and the title still identifies the session.

Possible cover: none found.
