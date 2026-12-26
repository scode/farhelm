# Without a connection the installer says 'HTTP 000' and suggests choosing a version

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When the connection drops, or a proxy or firewall is in the way, the installer reports HTTP 000 and tells the user to
choose a version. Choosing one ends in another HTTP 000. The actual reason was known and thrown away. Users who keep
their proxy in curl's own settings file are worse off: the same address works when they try it by hand, because the
installer ignores that file and does not say so.

## Details

`scripts/install.sh:854` and `:931` send curl's error text to `/dev/null`. Every answer other than success and 404 gives
the message at `:865`,
`could not determine the latest release from ... (HTTP 000); set FARHELM_VERSION=vX.Y.Z to pick one`. With a version
set, `:946` says `download failed (HTTP 000)`. The script's own comment says that 000 means that nothing answered.

`curl_get` (`:269-279`) runs curl with `-q`, which skips `~/.curlrc`. The comment at `:255-258` gives a good reason: a
stray setting could change redirects or output. The proxy and certificate variables (`https_proxy`, `CURL_CA_BUNDLE`)
still work, but no message or page says to use them.

To verify, read those lines, or run the script's test mode against an address where nothing listens.
`scripts/test-install-sh.sh` pins the texts for 404 and 503 and none for 000.

Fix: when nothing answered, say that the site could not be reached, show curl's own line, suggest checking the
connection or proxy, and leave out the advice about `FARHELM_VERSION`. If `~/.curlrc` exists, add that the installer
does not read it and that `https_proxy` or `CURL_CA_BUNDLE` can be set instead.

Confidence: confirmed from source and from curl's documented `-q` behavior; nothing was run.

Suggested bucket: `other`. A poor explanation of a common failure. Nothing is lost.

Possible cover: R-0GZCQ asks for concrete, actionable errors.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
