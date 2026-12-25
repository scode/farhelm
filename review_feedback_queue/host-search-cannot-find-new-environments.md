# `host:sandbox` and `host:container` say no host matches although the Host picker offers both

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user who starts sessions by typing wants a fresh sandbox and types "host:sandbox" in the launcher's command box. It
answers "No host matches". The Host picker a little lower in the same form does list New sandbox and New container, so
the answer is untrue as the user understands it.

## Details

The rows under `host:` are built only from the registry's hosts, leaving out session-owned ones
(crates/gui/farhelm-gui/src/launcher/search.rs:670-688). New environments are not registered hosts, so they never
appear, and `empty_message` says "No host matches" (crates/gui/farhelm-gui/src/launcher/search.rs:967). The Host picker
does offer them (crates/gui/farhelm-gui/src/launcher/view/host_picker.rs, R-W2PMD). The only search route to one is a
recent setup that already used it.

To verify, compare `host:sandbox` with the open Host picker.

A fix would add the picker's new-environment rows under `host:`, or have the empty message name the Host picker.

Confidence: confirmed from source. Bucket: `other`; the picker is in the same form. R-1BKS4 says `host:` filters hosts
and R-W2PMD lists the picker's groups; neither accepts the gap. The unlanded plan `sandbox-launcher-polish` always lists
New sandbox in the picker and does not touch search. This finding came from the whole-product user-experience review and
was read from source, not run.
