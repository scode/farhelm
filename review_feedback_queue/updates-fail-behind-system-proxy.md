# Behind a proxy set in System Settings, Farhelm finds updates but can't install them

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On an office network that needs a proxy, set in the Mac's System Settings, Farhelm keeps finding new versions and never
installs one. The part that looks for updates uses the Mac's proxy. The part that downloads the app does not. The user
sees `Check failed`, with a hover that says the installer exited with a status number. Nothing mentions the network, and
the same happens every day.

## Details

The updater's own requests use the system's proxy settings, which a comment in the root `Cargo.toml` names as intended
(client in `crates/farhelm-desktop/src/updater.rs:1635`). It then starts the installer (`spawn_installer`, `:1537-1589`)
with only the version, the checksums and what it expects to find. The installer downloads the archives with command-line
curl (`scripts/install.sh:269-279`, `:1050-1054`). Curl takes a proxy from its options, its settings file, which is
skipped here, or the environment. An app opened from the Dock has no proxy variables, because only PATH is taken from
the login shell (`crates/farhelm-desktop/src/lib.rs:202-219`).

Running the installer from a terminal that has `https_proxy` set works, but nothing says so.

To verify, read those places, or update on a Mac where direct connections are blocked and a proxy is set in System
Settings.

Fix: have the updater find the proxy that applies to the download address and pass it to the installer as `https_proxy`,
or let it download the archives itself and hand them over. In either case say in the hover that the download failed.

Confidence: likely. The code paths are confirmed. That curl ignores the Mac's proxy setting is its documented behavior
and was not tried. Proxies set through automatic configuration files were not checked.

Suggested bucket: `other`. Limited to networks that need a proxy, and installing by hand works. There it is permanent,
so `high` could be argued.

Possible cover: no rule, plan, queue entry or filter was found that covers this.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
