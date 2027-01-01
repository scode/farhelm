# A wrapper exit of 126 or 127 hides the startup check’s timeout or output overflow

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A Codex startup check can wait the full 30 seconds or exceed its output limit yet report only an exit code and
installation advice. The user loses the explanation for the wait or refusal.

## Details

Review report checkout-1/l10 on 043dc91ea2a72204f7d9b59fb428c49af082bf35

Under crates/farhelm-supervisor/src/, bounded_command.rs:435–445,604–610 retains the leader's status separately from why
the exchange stopped. A wrapper may have exited while another process still holds stdout. launch.rs:2208–2234 extracts
the code even from TimedOut and OutputOverCap and returns before :2235–2248 can describe either condition. Compare the
parent’s launch.rs:2145–2164, which kept both. launch/CONTRACT.md:348–368 R-JNRYZ requires the reason and any observed
status. Preserve the specific limit alongside the new 126/127 explanation, keeping the bounded stderr and omitting
profile advice. Check both combined outcomes in the formatter.

Suggested bucket: other, an uncommon loss of diagnostic detail. Launch still fails closed.

Confidence: confirmed by source only.

Possible cover: R-JNRYZ excludes configuration-folder wording and probe advice for these codes, without excluding the
reason.

Proposed drop: none.
