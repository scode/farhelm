# At 32 tunnels the Add tunnel button goes grey without saying there is a limit

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You map many ports for one SSH host. After the 32nd tunnel the "+ Add tunnel" button is grey. Its help still says "Map a
remote port on this host to a TCP service", and nothing on the page mentions a maximum, so you cannot tell whether this
is a limit or a fault.

## Details

The button in `crates/gui/farhelm-gui/src/hosts/settings/tunnels.rs:432-440` is disabled while a save is out and when
the list has reached `TUNNELS_CAP`, which is 32 (`crates/farhelm-proto/src/recipes.rs:57`). Its hover help is one fixed
text for all cases.

The recipe editor behaves differently: its Add tunnel has no limit
(`crates/gui/farhelm-gui/src/settings/recipes/editor.rs:1183`), and saving a 33rd tunnel is refused with "you can
configure at most 32 tunnels".

A fix: at the limit, change the help, or add a line below the rows, to "A host can have at most 32 tunnels." The user
guide could name the limit too.

Confidence: confirmed from source. Suggested bucket: `other`; few users reach 32.

Possible cover: R-MV2BV specifies the limit of 32 mappings and says nothing about telling the user.

This came from the whole-product user-experience review. It was checked by reading the source at the reviewed commit;
nothing was run. The code was the same on main when this was recorded.
