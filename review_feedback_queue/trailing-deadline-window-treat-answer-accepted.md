# At the deadline the window can treat an answer as accepted while SSH reports expiry

Reviewed commit: b0b16174c7669a755f8bd1dc47eb48b798516579

## TLDR

An answer submitted just in time can close the question normally even though the host times out and requires signing in
again.

## Details

Review hosts-14/l4 at b0b16174c7669a755f8bd1dc47eb48b798516579

Static source analysis. crates/farhelm-helm/src/askpass.rs:157-176 removes a timely reply and acknowledges it once
queued. If the task next polls after the deadline, crates/farhelm-helm/src/ssh_sign_in.rs:937-955 selects the timer
before the already queued reply. The new question.expire() cannot mark the removed entry at askpass.rs:147-153, so the
GUI gets normal removal despite SSH declaring expiry. The biased select predates the commit, the disagreement with the
new expiry event is new. ui_channel_tests.rs tests the accepted flag in isolation, not whether SSH honors that answer.
Check by tracing both ready branches together. Arbitrate timeout and reply under the same lock and honor the winning
reply even if its receiver polls late. Synthesis clarification: the selection race already existed. The new contract and
test distinguish accepted removal from expiry. crates/farhelm-helm/src/ui_channel_tests.rs:3279-3291 explicitly calls
expire after a 204 and expects no expiry for that ID, but never polls the relay. ssh_sign_in/tests.rs:545-555 waits for
delivery before advancing past the deadline, so it cannot catch the competing-ready case. In ssh_sign_in.rs:940-943 the
expiry branch also ends Attach under R-SWJ9D instead of allowing the ordinary post-answer allowance in R-CGPVE.

Suggested bucket: other, narrow timing window requiring another sign-in. Confidence: confirmed by source.

Possible coverage: R-CGPVE guarantees time after an answer. No explicit acceptance of this race.
