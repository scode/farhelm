# Saving a list of tunnels with one bad row does not say which row or field is wrong

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You have several tunnels in a host's settings or a recipe, add one more, and leave one of its boxes empty. Save answers
"Tunnel ports must be from 1 to 65535" at the bottom of the window. Every port you typed is in that range, and nothing
says which tunnel or box is meant or marks it. Other mistakes have similar messages. An empty host gives '"" is not a
host name, IPv4 address or bracketed IPv6 address'. Port 22 gives "Choose a different listening port because 22 is
reserved for SSH", although no box is called that.

## Details

`TunnelDraft::parse` in `crates/gui/farhelm-gui/src/components/tunnel.rs:36` maps every parse failure of either port to
the same sentence: an empty box, letters, and numbers out of range. `parse_tunnels` (line 52) and `check_tunnels`
(`crates/farhelm-proto/src/recipes.rs:1014-1042`) stop at the first bad row and do not say which it was. Host settings
capitalizes the text and shows it in the footer (`crates/gui/farhelm-gui/src/hosts/settings/tunnels.rs:269-276`). The
recipe editor uses the same rows and checks.

The box for the listening side is called "Remote port" in Host settings and "Inside port" in a recipe (`listener_label`,
`tunnel.rs:69`), and the shared check calls it "listening port". Rows have numbers only in their accessible names
("Tunnel 3", line 192).

A fix: return the row and the field with the error, treat an empty box separately ("Tunnel 3: enter the remote port"),
use the field's own name, and mark or focus the wrong box. `TextInput` already has an invalid state that these rows do
not use. `check_tunnels` also validates stored lists and saves on the helm, so its plain sentence has to remain usable
there.

Confidence: confirmed from source. Suggested bucket: `other`. With one row the cause is easy to guess, with many it is
not.

Possible cover: R-0GZCQ asks for concrete, actionable errors, which supports this. No rule accepts the current messages.

This came from the whole-product user-experience review. It was checked by reading the source at the reviewed commit;
nothing was run. The code was the same on main when this was recorded.

In the recipe editor, `Editor::save` passes only the words to `fail`
(`crates/gui/farhelm-gui/src/settings/recipes/editor.rs:575-601` and 652-656), and the tunnels are often scrolled out of
view when the message appears. A row that is wholly blank, added by accident, could be ignored or pointed out as such.
