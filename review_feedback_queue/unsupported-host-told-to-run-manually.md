# Hosts Farhelm has no build for are told to "run the supervisor manually"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user adds an older Raspberry Pi. Add host answers 'automatic provisioning has no payload for architecture "armv7l".
Run the supervisor manually.' They look for instructions and find none, then for a download that does not exist: Farhelm
is released only for Apple-silicon Macs and for 64-bit Linux on Intel, AMD and Arm. A FreeBSD user gets the same advice.
Other setup refusals give it too, for causes such as an unusual home folder, without saying what to run.

## Details

The sentences are in `crates/farhelm-helm/src/provisioning/backend.rs`: 3183 (operating system), 3202 to 3204 and 4267
(XDG_CONFIG_HOME), 4256 (processor), 4289 (HOME) and 4303 (unit folder). Add host shows them as they are
(`crates/gui/farhelm-gui/src/hosts/add.rs:569`). The release targets are in `dist-workspace.toml` (about 233). A search
of the website's docs for how to run a supervisor by hand found nothing.

Verify: read those strings. Fix: for an unsupported processor or system, say that Farhelm does not run there and list
what it supports. For the others, name the setting to change, or give the exact command and say to press Add again once
it runs. Avoid 'payload' and 'provisioning'.

Suggested bucket: `other`, because the host cannot be used either way, but the user is sent on an errand that cannot
succeed.

Confidence: Confirmed from source.

Possible cover: R-5TGQN says that such a host 'falls back to the best-effort manual path of running the binary
yourself', which assumes that a binary exists. R-HNJRC wants a refusal with a clear message. Neither accepts advice that
cannot be followed. `plans/queue/require-systemd-linux.md` changed only the refusal about the user manager.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
