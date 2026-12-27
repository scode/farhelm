# An older late failure can overwrite a later one if the reporting tasks run out of order

Reviewed commit: 97fc9400835393a1c13b82d7d4d20a466192b50b

## TLDR

Unverified after investigation. If two attempts finish late, the bell may keep the earlier reason and lose the later
one.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `delete-2/f2` at `crates/farhelm-helm/src/sessions.rs:4466`.

sessions.rs:4466-4486 uses independent spawned consumers. A completed first report can remain unscheduled until after a
second report writes. notices.rs:639-661 unconditionally replaces by action and session and timestamps at write. Its
test :1240-1263 awaits each write, so it checks only storage order. R-068V0 says a newer problem replaces an older one.
The unresolved premise is whether newer means operation completion or insertion. Specify the intended order and if
completion matters carry a sequence from completion and reject stale writes.

Suggested bucket: other, diagnostic ordering.

Confidence: likely if operation completion defines newer, no runtime observation.

Possible cover: R-068V0, R-809DX.

Proposed drop: none.
