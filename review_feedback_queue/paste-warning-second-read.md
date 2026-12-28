# A separate clipboard read can suppress a real late-paste warning or report a failed paste as late

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A separate clipboard read can suppress a real late-paste warning or report a failed paste as late

## Details

### Source from `messages/l6`

Change under review: 0d4569fb32b50df6e7ec84cf1e90d5d9d7fc2b61

Location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:6058`

Paths under crates/gui/farhelm-gui/src. After handing text to Kit, direct_agent/view.rs:6239-58 starts another read.
vendor/gpui_platform_linux/src/linux/wayland/client.rs:1529-32,1551 and wayland/clipboard.rs:467-496 allocate
independent transfers with separate failure outcomes. If the extra read fails first, :6058-59 forgets the still pending
Kit read. Closing at :6096-110 cancels it without notice. direct_agent/tests.rs:14660-89 explicitly expects silence in
that case. Conversely an extra read succeeding when Kit fails leaves a matching target remembered until closure. R-5W6NH
exempts failure of the actual paste. Observe the actual read completion or use a single transfer for editor and
notification.

Suggested bucket: other, specific asynchronous failure timing

Confidence: confirmed by source, no frequency estimate

Possible cover: none

Proposed drop: none
