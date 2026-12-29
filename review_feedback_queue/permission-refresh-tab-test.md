# Tab update masks missing permission-specific refresh invalidation in the late-reply test

Reviewed commit: dfd616578b8ccd5614240c7b007510058ea1bf9c

## TLDR

A regression allowing an older list to erase a permission warning could pass the test written to catch it.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review protocol/l8 at `crates/farhelm-helm/src/sessions_tests.rs:3987`.

Source resolves the lead. Under crates/farhelm-helm/src/, sessions_tests.rs:3910-3914 starts the held list before
:3987-3992 sets tabs. The helper at :3437-3452 calls manager.rs:3023-3047 and :3204-3208, advancing the epoch
independently of the permission reply. The checks at manager.rs:7620,7724,7764 therefore reject that list even if only
the permission path stopped advancing the epoch while still recording and publishing the warning. The assertions at
sessions_tests.rs:4017-4022 would pass. Arm the held list after the concurrent tab change and before sending
PermissionRecorded, or isolate the two orderings. A shared epoch regression still fails the present test.

Reviewer priority — other, test coverage only. Confidence: confirmed by source, no execution.

Possible overlap — none. R-CP674, R-86HKJ.
