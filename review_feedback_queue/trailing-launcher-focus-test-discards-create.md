# The launcher focus test discards create requests sent by the Enter press it is testing

Reviewed commit: be0ae95235d55dc8931d12e6512b2c0927355b5f

## TLDR

The launcher focus test discards create requests sent by the Enter press it is testing.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `systemd-3/l7` at `crates/gui/farhelm-gui/src/launcher/environment_view_tests.rs:858`.

Confirmed by crates/gui/farhelm-gui/src/launcher/environment_launch_tests.rs:203-219,243-270. The helper drains
commands, returning just the matching enable and replying 200 to every other request. In
environment_view_tests.rs:857-875 the later empty creates assertion only covers requests after that drain. An unexpected
simultaneous create would be consumed, even if normal launch also has incidental focus effects. Retain and assert all
writes at the Enter step as well as after the push.

Suggested bucket: other, incomplete negative assertion, no actual unintended launch established.

Confidence: confirmed by source, no execution.

Possible cover: none

Proposed drop: none
