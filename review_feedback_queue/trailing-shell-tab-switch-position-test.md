# The resumed shell test can pass if switching tabs itself loses the place

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A regression that returns a shell to live output too early could pass the test for typing after a session switch.

## Details

Review report scrollback-1/l3 on 5d759ad673cd71d24b0c97b2c14d7298b5cd7253

In crates/gui/farhelm-gui/src/terminal/set/tests.rs:1846-1860 scroll_both establishes a scrolled shell, then the test
calls leave_session directly and selects T1. It neither establishes the focused target nor checks that the chosen shell
still shows the saved row before sending x. test_support.rs:345-349,374-379 dispatch events without verifying the
recipient. A tab choice that follows output would satisfy both live assertions even if the key had no effect. Assert the
shown tab, its focus, the prior row after selection and the shell input. For parking coverage exercise actual protection
and return.

Suggested bucket: other, test coverage only.

Confidence: confirmed by source inspection only

Possible cover: none

Proposed drop: none
