# 'Try again in a few minutes' can mean 15 minutes after an unanswered sandbox create

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The network drops just as Farhelm asks Tensorlake for a sandbox. The user retries the build or the setup, or tries to
delete the host, and reads that the sandbox may still be starting and to try again in a few minutes. They try after
three, six and ten minutes and get the same refusal. No message says when it will work.

## Details

Farhelm waits 15 minutes from the recorded request (`CREATE_SETTLE_SECS`,
`crates/farhelm-helm/src/environment/build.rs:32`), so the time that is left is known. The messages are at
`crates/farhelm-helm/src/tensorlake/build.rs:2066` and `:2090` for the build and preparation sandboxes, and at
`crates/farhelm-helm/src/tensorlake/hosts.rs:479-486` and `:669-681` for setup and deletion.

To verify, read those strings. A fix says when to try again, for example 'Try again in about 12 minutes'.

Confidence: confirmed from source.

Suggested bucket: `other`. The wait is justified and ends by itself. Only the advice is wrong.

Possible cover: R-YY269 specifies the 15 minutes and the words 'try again in a few minutes'. It gives a reason for the
wait and none for the words, so a fix changes that rule. R-RHMWC specifies the wait. The filter for rare glitches covers
imprecise messages with a rare trigger; it is unclear whether a drop during a create that can last ten minutes is rare
enough.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
