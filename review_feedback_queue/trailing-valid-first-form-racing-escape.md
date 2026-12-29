# A valid first form racing Escape can leave a read prompt listed as possibly undelivered on exit

Reviewed commit: 5d8f9419e147966fd1994f6f55130ea92e91b1eb

## TLDR

If a user stops a turn just as the agent asks its first question and the agent then exits without answering the prompt
request, Farhelm can warn that a message might not have reached the agent even though the question supplied delivery
evidence.

## Details

Review messages-3/l8 at 5d8f9419e147966fd1994f6f55130ea92e91b1eb

Under crates/farhelm-supervisor/src/direct_agent, consider a lone written prompt with no earlier work, followed by
Escape before any output. acp.rs:3736–3750 leaves a normal turn open with cancel_sent. A valid in-session form with no
tool reference arriving next passes scope checks but returns at 4678–4683 before request_observed at 4696. Thus it skips
the write and ordering checks at 3833–3854 and 6287–6303 that would settle this prompt under CONTRACT.md:2974–2978
(R-ACCKR). Compare permission handling at 4300–4306. If the process exits without another reply or update,
runtime.rs:2581 never receives that read and 1847,2092–2094 include the open send in losses.
acp/tests/questions.rs:1411–1458 covers the cancellation race but already has earlier forms. Count a valid scoped form
as evidence even in the cancellation branch while still immediately cancelling it. Check the record and exit list with
the late form as the only evidence.

Suggested bucket: other, misleading recovery warning under an uncommon timing. Confidence: confirmed from source for
this event ordering, no runtime observation.

Possible coverage: R-HCKBW requires cancelling the form, which is independent of recording the read.

Verification update: #6769 acp.rs:4608–4626 already had this ordering. At range end acp/elicitation.rs:268–275 accepts
sessionId without toolCallId. acp.rs:4278–4280 routes it directly on a forms-enabled run. acp.rs:6114–6116 clears the
requests on exit without reporting a read. runtime.rs:1810–1813 settles open entries and 1928–1931 classifies a written
send as uncertain. The cancellation reply must remain unchanged.
