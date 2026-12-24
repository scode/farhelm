# A power loss after the first Pi or OMP launch can switch off conversation tracking on that host for good

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The first Pi or OMP session on a host writes a small helper file that all later sessions reuse, without making sure that
it reaches the disk. If the machine loses power within moments, the file can come back empty or cut short. Farhelm then
refuses it on every launch and never rewrites it. From then on, new Pi or OMP sessions there can't be resumed with
Restart and don't get Farhelm's instructions, until someone deletes the file by hand.

## Details

Bucket: `high`. A severe rare failure: lasting loss of Restart and instructions for that agent on the host, with no way
out in the app. The vendor's conversation files are untouched. That a crash leaves a torn file is general filesystem
knowledge and was not observed.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-launch-4/f1`, `sup-agent-kind-3/f2`, `common-teststate-1/l9`. Source and
contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-ZG8YS covers attachments, R-45469 downloads and checkouts, and R-GC9N8 'a conversation
learned just before an OS crash or power loss', which is one conversation. R-RW2D3 and FILTER.md, 'Rare edge cases in
harnesses without first-class support', may be argued: Pi and OMP only, rare trigger. They were not applied because the
damage outlives the affected sessions, reaches every later Pi or OMP session on the host, drops Farhelm's instructions,
and can withdraw a saved conversation.

Location: `crates/farhelm-supervisor/src/pi_extension.rs:100`

materialize_asset (crates/farhelm-supervisor/src/pi_extension.rs:93-119) publishes with
crate::files::write_private_file. That is the AtomicPublication tier (crates/farhelm-common/src/files.rs:486-507;
write_staged at 403-440 skips fsync_file and fsync_dir for it). The tier's documented reason for having no fsync is that
launch specs are read only by the launch that follows, 'so nothing will ever read a torn spec regardless of what made it
to disk' (files.rs module docs, 'Atomic-publication-before-launch'). The extension files do not have that property: they
are permanent, shared by all later launches, and absent from that module's enumeration of written paths. On
AlreadyExists the function compares bytes and bails on a difference (pi_extension.rs:108-117); the name is a
compile-time constant, so every later launch meets the same torn file. The reader (agent_kind/records.rs:78-90) returns
whatever bytes are there as text, so an empty or short file is an ordinary mismatch, not a case handled separately.
Callers only warn and launch without the extension (service/core.rs:16077-16093); a named restart treats it as a failed
reporter and clears the capture (core.rs:13745-13754). For OMP, report admission also refuses on differing bytes
(service/core/vendor/omp.rs:156-181), so OMP sessions already running lose capture as well. A zero-length file after a
crash is a known result of linking an unsynced file on a delayed-allocation filesystem such as ext4: the link's metadata
can commit before the data is allocated, and ext4's replace-via-rename heuristic does not cover link().

Spec: R-Q6EV7 (CONTRACT/sessions-restart.md) says a new conversation Farhelm never learns of, 'leaving it undiscoverable
long term, is a defect, except where an accepted gap names it'; its list of exceptions does not include a damaged
extension file. The notification is a mitigation, not an exception.

How to verify: with a FaultSeam recorder, observe that no fsync precedes the link for these assets;
mismatched_existing_artifact_is_refused (pi_extension.rs:157) already shows that a differing file is refused
permanently.

Fix: fsync the staged file before linking (and the directory) for these assets, i.e. a durable no-clobber tier.
Optionally treat a file that is a strict prefix of the expected bytes, the empty file included, as a torn publication
and replace it.

Confidence: likely. Confirmed from source: no fsync, permanent refusal, no repair. Unverified premise: that the crash
leaves torn or empty contents, which rests on general filesystem behavior and was not reproduced.

possible_cover: R-ZG8YS ('Power loss is best effort') is limited by its text to attachments, and R-45469 accepts only
'files saved by downloading a file path from a session's terminal, and managed checkouts'; it does not reach launch
assets, and what it accepts is losing the one upload, not a permanent refusal. R-RRTQ6 (host-side durability) is about
turns surviving a supervisor restart, unrelated. R-XJFA6 (exactly timed crashes) lists untracked processes and a
conversation recorded wrongly 'until the agent next reports one', not a permanent loss of reporting. R-DCCV6 covers I/O
errors and full disks, not a crash on a healthy filesystem. A maintainer may still judge it by the spirit of R-ZG8YS.

The user does get a sign, but not a useful one. A new session shows REPORTER_UNAVAILABLE_TEXT
(`crates/farhelm-supervisor/src/service/notifications.rs:258`, sent through `core.rs:3329-3331`), which gives no cause
and no way out; the refused file is named only in the supervisor log. The notice is suppressed when the session already
has a captured conversation (`notifications.rs:292` and `:410`), so a resumed session loses tracking of later switches
without one.

A write that fails while the supervisor is alive leaves nothing at the final name, so only a crash of the machine
reaches this. The window opens on the first launch after an install and again after an update that ships a new helper
file. The code already records the same permanent state from another cause: the PI_ASSET docs (`pi_extension.rs:32-40`)
say that every host that had published v1 'went on launching Pi without the extension'. `files.rs:50-54` treats missing
data after a crash as possible for unflushed files, and `files.rs:1152` has a test that this tier syncs nothing.

Further possible_cover: R-GC9N8 (`CONTRACT/sessions-restart.md`) accepts forgetting 'a conversation learned just before
an OS crash or power loss', which is one conversation and not all later ones. R-RW2D3 (`CONTRACT/agent-integration.md`)
calls gaps in tracking for agents other than Claude Code and Codex expected. R-EAW2W and R-YT575, with the test
`mismatched_existing_artifact_is_refused`, require refusing a mismatched file; none mentions one torn by a crash.
R-5CAC5 says that 'similar lasting damage is never accepted, however unlikely the trigger'.
