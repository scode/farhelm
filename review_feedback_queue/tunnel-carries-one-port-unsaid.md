# A tunneled web app that calls a second localhost port loads but fails, and nothing says why

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent on a remote host runs a web front end on port 3000 and its API on port 8000. You open http://localhost:3000
through a tunnel. The page appears, but it has no data, because its calls to localhost:8000 go to your own Mac. Opening
a second tunnel for port 8000 does not help, because that one gets a random local port too. A page that redirects to its
own localhost:3000 address, or an API that accepts requests only from it, fails in the same way. Farhelm never says that
a tunnel carries one port under a new address, so it looks like a bug in the app, and the agent, for whom it works,
cannot find it.

## Details

A tunnel serves one remote port. `bind_listener` in `crates/farhelm-helm/src/tunnels.rs:268` always takes a port the
system picks and avoids the remote number on purpose. `rewrite_url` (line 60) changes the host and port of the opened
URL only, and the bytes are relayed without HTTP rewriting (R-RNSFG). Any address inside the page therefore still means
the user's own machine.

None of the words a user meets mention this: the link's hover
(`crates/gui/farhelm-gui/src/terminal/tunnels.rs:583-590`), the consent warning (`consent_question`, line 1047), the
list of open tunnels (line 1383 on), and the user guide
(`website/src/content/docs/docs/using/work-in-a-session.mdx:101-117`). The guide does say that the port number is not
kept and that login callbacks are not forwarded.

The smallest fix is one sentence in the tunnel list, for example "Only this port is forwarded. Pages that call other
localhost ports won't reach them", with the workarounds in the guide: let the dev server proxy its API, or use `ssh -L`
with matching ports. The guide is edited only by docs work (`website/AGENTS.md`), so a code change leaves a note there.
An explicit choice to use the same port number when it is free on the Mac would make such apps work, but it conflicts
with R-QHW81 and is a product decision.

Confidence: confirmed from source for the single port, the changed address and the missing words. How many apps break
depends on how they address their API, and no browser was run.

Suggested bucket: `other`. The setup is ordinary, but many dev servers use relative addresses or a proxy, and the
browser's console shows the failing address.

Possible cover: R-QHW81 (`CONTRACT/open-url-and-tunnels.md`) never uses the remote port number "so a remote service
cannot take an address a Mac program uses". R-P137J accepts only that login callbacks are not forwarded. Neither accepts
the broken page or the silence about it.

This came from the whole-product user-experience review. It was checked by reading the source at the reviewed commit;
nothing was run. The code was the same on main when this was recorded.
