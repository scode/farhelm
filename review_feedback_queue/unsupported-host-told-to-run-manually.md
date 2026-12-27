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

## Additional evidence through a0074f6b

### Unsupported architecture hides a known missing manager and sends users to a dead end

Reviewed commit: d448a7cae412f4741d850f048d588a223e6693bd

Running the supervisor by hand as suggested still cannot start sessions on a Linux host that also lacks a working user
manager.

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `systemd-2/f1` at `crates/farhelm-helm/src/provisioning/backend.rs:4518`.

crates/farhelm-helm/src/provisioning/backend.rs:3380-3414 carries both the architecture and unavailable manager, but
4513-4522 returns manual-only advice before 4526-4539 checks the latter. Compare the combined case to R-5TGQN and
R-FNKWQ. Report both requirements or prioritize the manager and qualify the manual remedy. The parser test only combines
unsupported architecture with usable.

Suggested bucket: other, incorrect recovery instructions on a best-effort architecture

Confidence: confirmed

Possible cover: none

Proposed drop: none

Synthesis: provisioning.rs:11769-11782 tests unsupported/usable and x86_64/unavailable separately.
spec-lore/HISTORY.md:891-894 confirms the manual remedy ceased to work for the combined case specifically because new
launches now require scopes.
