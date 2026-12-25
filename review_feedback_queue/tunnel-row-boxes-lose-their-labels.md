# A filled-in tunnel row does not say which end is remote, and its middle box is called Host

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In an SSH host's settings a tunnel is a row of three boxes, for example "8080 → localhost : 3000". Grey hints name the
boxes only while they are empty. Weeks later nothing on the row says which port is on the server and which is on your
side. The middle box is called "Host", the word Farhelm uses for a machine that runs sessions, and it sits on that
machine's settings page. Here it means the other end, a machine reached from your computer. It is easy to type the
server's own name, or to read "localhost" as the server. Farhelm accepts either, and the tunnel then leads to the wrong
place.

## Details

`TunnelRow::new` in `crates/gui/farhelm-gui/src/components/tunnel.rs:102` sets the names as placeholders ("Remote port"
or "Inside port", "Host", "Port"). The labels given to `TextInput` in `render` are accessible names and are not drawn.
The port boxes' help says only "A port from 1 to 65535" (line 177).

The user's side is named in different ways. The middle box's help says "Hostname or IP to reach from the machine running
the helm" (line 212). The Host settings text says "a service reachable from this machine", beside "this host" for the
other end (`crates/gui/farhelm-gui/src/hosts/settings/tunnels.rs:30`). The recipe editor says "reachable from the helm"
and "reachable from the helm's machine" (`crates/gui/farhelm-gui/src/settings/recipes/editor.rs:1187`, `:1301`). Most
desktop users do not know the word helm.

A fix: draw captions above the rows, such as "Port on devbox" and "Reached from this Mac: address and port", use a word
other than "Host" for the target, and use one phrase for the user's machine in both forms. The user guide and R-35CEX
use the current field names, so they change with it.

Confidence: confirmed from source for the words and the missing captions. That users misread them is a judgment; the
paragraph above the rows does state the direction.

Suggested bucket: `other`.

Possible cover: R-35CEX (`CONTRACT/hosts-connection.md`) names the fields Remote port, Host and Port and says to explain
the direction. It does not say that the names are hints only.

This came from the whole-product user-experience review. It was checked by reading the source at the reviewed commit;
nothing was run. The code was the same on main when this was recorded.
