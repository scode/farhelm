# Tunneling a link such as http://shop.localhost:3000 drops the site name, so the server can show the wrong site

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Some projects serve several sites from one port and choose between them by name, such as shop.localhost:3000 and
admin.localhost:3000. Farhelm offers to open such a link from a remote session through a tunnel, but the browser then
opens 127.0.0.1 without the name. The server shows its default site, another site or a not-found page. Neither the
link's hover nor the approval card, which shows the full original address, says that the name is lost.

## Details

`classify_url` in `crates/farhelm-helm/src/tunnels.rs:35` accepts `localhost` and every name that ends in `.localhost`,
and keeps only the port. `rewrite_url` (line 60) then sets the host of the opened URL to `127.0.0.1`. The relay is raw
TCP with no HTTP rewriting (R-RNSFG), so the browser's request names 127.0.0.1 and the original name reaches nobody. A
Cmd-click in a terminal or transcript and Tunnel and open on a card share this path.

The hover (`crates/gui/farhelm-gui/src/terminal/tunnels.rs:583-590`) names only the port and the host. The card's help
is "Open this remote port in your browser through a tunnel" (`crates/gui/farhelm-gui/src/approvals/model.rs:1280`). The
test `busy_port_reuse_scoped_close_and_shutdown_release_ports` opens `localhost` and `a.localhost` on one port and
checks only the path.

The same rewrite keeps `https`, so a certificate made for `localhost` alone no longer matches the address the browser
opens. A fix in this place should consider both.

A fix could keep a `.localhost` name in the opened URL with the tunnel's port. Common browsers resolve such names to the
local machine by themselves, but Safari needs checking, the listener is bound to IPv4 only, and the effect on cookies
has to agree with the consent warning. Otherwise the hover and card should say that the name is not kept.

Confidence: confirmed from source that the name is dropped. What a server then answers depends on the server and was not
observed.

Suggested bucket: `other`. Only projects that route by name are affected.

Possible cover: R-CBPTF ("The opened URL uses `127.0.0.1` and the tunnel's actual local port") specifies the rewrite,
and R-RN9SB includes subdomains in the offer. Neither states or accepts this consequence.

This came from the whole-product user-experience review. It was checked by reading the source at the reviewed commit;
nothing was run. The code was the same on main when this was recorded.
