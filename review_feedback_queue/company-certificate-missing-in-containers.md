# Containers do not trust a company's own root certificate, and a recipe cannot add it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A company's network replaces certificates on encrypted traffic, and its machines carry the company's root certificate.
Agents run directly on such a host work. The user then tries a Managed Ubuntu container there. The build is likely to
stop while downloading Claude Code with a bare certificate error, because the container knows only the public
certificates. No setting in the recipe adds one and the docs do not mention it. The way out is to build and publish a
base image of their own.

## Details

The container's bootstrap installs the stock `ca-certificates` package
(`crates/farhelm-helm/src/environment/podman/build.rs:48`), as does the package step
(`crates/farhelm-helm/src/tensorlake/build_script.rs:149`). A search of the helm source, `CONTRACT` and the user docs
found nothing that copies the host's root certificates into a container or accepts one in a recipe. The agent installers
then download over HTTPS (`podman/build.rs:277-300`). Farhelm does carry the host's proxy settings into containers, so
hosts on managed networks are an intended case.

To verify, build a Managed Ubuntu recipe on a host behind an intercepting proxy whose certificate is in the host's
store. A fix adds a recipe field for extra root certificates, or copies those the host's administrator added
(`/usr/local/share/ca-certificates` on Debian and Ubuntu), and runs `update-ca-certificates` before the first download.
Tools with their own store, such as Node, also need a variable that points at the file. At the least, the docs should
describe the base image route.

Confidence: likely. That nothing adds a certificate is confirmed by search; the failure was not observed. Suggested
bucket: `other`: it needs a particular network, and an own base image works.

Possible cover: none found. `shell-only-proxy-missing-in-containers` and `loopback-proxy-breaks-containers` from this
review are about proxy addresses on the same kind of network.

This came from the whole-product user-experience review. It rests on reading the source and the rules; nothing was built
or run. Main at `f3cacd97a` still behaves this way.
