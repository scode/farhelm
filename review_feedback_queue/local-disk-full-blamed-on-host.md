# A full disk on the user's own computer is shown as the remote host's failed upload

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user with a nearly full laptop presses Update. Farhelm first downloads its program to the laptop and makes a copy
there. That fails for lack of space, but the host's row says that its upload step failed with 'No space left on device'.
The user signs in to the server, finds plenty of room, tries again and gets the same result.

## Details

`prepare_payloads` (`crates/farhelm-helm/src/provisioning/installation.rs:22-44`) assigns every local failure to the
plan's upload or install step. `stage_payload` (`crates/farhelm-helm/src/provisioning/backend.rs:2099-2141`) puts the
local error in the part shown as 'host stderr'. The download's own errors
(`crates/farhelm-helm/src/provisioning/release_payloads.rs:748-790`) name a local path without saying that it is on this
computer. Every setup and update makes the temporary copy, also when the download is cached.

Verify: read the three places. Fix: say 'on this computer' in every local failure, with a plain sentence for a full
disk, and show it on the run or on a preparation step instead of the host's upload.

Suggested bucket: `other`, because a full local disk is ordinary but uncommon, and nothing is damaged.

Confidence: Confirmed from source for the words and the step. The operating system's exact text is assumed.

Possible cover: `helm-errors-quoted-as-host-stderr.md` and PR 4 of `host-updates-land-safely.md` cover the 'host stderr'
label, including `stage_payload`. They do not say whose disk it is or move the failure off the host's step, which is
what is recorded here.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
