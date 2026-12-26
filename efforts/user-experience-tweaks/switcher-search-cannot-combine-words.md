# The quick switcher finds nothing when a search combines a title word with a host or folder

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has sessions called "fix login" on two machines. They open the quick switcher, type "login", see both, and add
"devbox" to pick the one on that machine. The list empties and says "No sessions match", and the selected row now offers
a new session named "login devbox". Typing two title words in the other order, or "devbox:~/git/app" exactly as the row
prints it, fails in the same way. The user may conclude that the session is gone.

## Details

`ranked` (`crates/gui/farhelm-gui/src/session_list/quick_switcher.rs:333-361`) compares the whole trimmed text, spaces
included, with the title, the host's name and the folder one after the other. `matching_positions` (190-204) needs every
character in order within that one value. The field's help and the user documentation say that it searches titles, hosts
and folders and do not mention this limit.

Verify with a session titled "fix login" on host devbox and the query `login devbox`.

A fix splits the text at spaces, requires each word to match some value, and ranks by the best match of the title. It
should also accept the host and folder joined by a colon, as rows show them.

Confidence: confirmed from source, not run. Suggested bucket: `other`; the user can shorten the text.

Possible cover: R-Z5PDW and R-6HPXC (`CONTRACT/desktop-chrome-and-ui.md`) describe matching a typed text and ranking
titles before hosts and folders. They do not say that several words must all be in one value.
`switcher-search-misses-home-abbreviation.md` concerns only the "~" in a folder.

This comes from the whole-product user-experience review. Two reviewers reported it.
