# Up skips the nearest older message when the displayed queued prompt is taken back elsewhere

Reviewed commit: a0074f6bfa0191327f5153bc9e35a56e26375e58

## TLDR

Walking backwards through messages can skip one that is still available.

## Details

The reviewer traced this behavior to an earlier change, e763e73314dfed3b34be1545661db6afd67e1127. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

The reviewer traced this behavior to an earlier change, e763e73314dfed3b34be1545661db6afd67e1127. It still affects the
reviewed path. This report makes no claim that the change under review introduced it.

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `clear-2/l8` at `crates/gui/farhelm-gui/src/direct_agent/view.rs:1989`.

Commit `e763e73314dfed3b34be1545661db6afd67e1127` introduced the host-held history path. Revised attribution after
tracing the step calculation through the refactor to 25e286d63a03e492e3a73b84ca6c84f641a47c22. Both survive
13532e25a4943900a29df935682896f47726cf39. transcript.rs:1473 replaces the whole held list without adjusting the walk
index.

In crates/gui/farhelm-gui/src/direct_agent/view.rs:3397-3435 another viewer's retraction leaves no local return. At
:4883-4914 the next walk uses the updated queue with files alone filtered out. With distinct text A, B and newest held
C, Up is on index 2 when C is removed. At :4965-4971 newest is now 1. At :1987-1992 Up clamps to 1 then subtracts,
showing A rather than adjacent B. B remains available via Down. Clamp after subtracting for a removed tail and preserve
the empty-list miss. Compare tests.rs:10214-10289 which only cover complete removal.

Suggested bucket: other, extra navigation without loss.

Confidence: confirmed by source only.

Possible cover: INTERNALS.md:1215-1221 R-F8PMQ covers empty history explicitly, silent on partial shrink.

Proposed drop: none.
