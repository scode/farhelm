# Delayed shell startup can let the Codex closed-stdout test pass without exercising the wait after EOF

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The regression test can pass without checking whether a launch hangs when the wrapper closes its output and keeps
running.

## Details

Independent check. bounded_command.rs:550–553,573–575,1180–1219 confirms both paths produce TimedOut(None). Delayed
shell startup can therefore pass without exercising the EOF wait. The outer timeout catches regressions only when that
branch runs. The comment acknowledges the gap without accepting it. The queued Grok test concerns a different deadline.
Retain as other, a conditional test coverage gap.

### Source from `agent-setup/c3`

Change under review: f98524fcd461dafabb9dc396ef95ab2dce732bee

Location: `crates/farhelm-supervisor/src/bounded_command.rs:1208-1219`

crates/farhelm-supervisor/src/bounded_command.rs:550-553,573-575,1180-1219. With the simulated ineffective kill, both an
exchange timeout before stdout closes and a timeout waiting for the leader after EOF produce TimedOut(None). The
lingering case gives the shell two seconds to close stdout but never checks that EOF was observed before the deadline.
If startup takes that long, the assertion can pass via the same path as the silent case. The previous assessment set
this aside because the shell normally closes stdout promptly and the outer 30-second timeout would catch an unbounded
wait then. The independent review disagreed because that protection applies only when the EOF branch runs. The comment
acknowledges the timing dependency without ensuring coverage. Require evidence that the EOF wait was entered, for
example by directly observing that branch in the test before accepting its timeout.

Suggested bucket: other, conditional test coverage gap only.

Confidence: confirmed by source that the outcomes are indistinguishable. No delayed startup or runtime hang observed.

Possible cover: The queued Grok test concerns a different deadline and does not cover this branch.

Proposed drop: none
