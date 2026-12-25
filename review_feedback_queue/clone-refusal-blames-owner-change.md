# An approved clone is refused with a wrong reason after the source's host reconnects

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks to clone a session that lives on a remote host. While the card waits, the network drops for a moment and
the host reconnects. The user presses Allow. No copy appears, and the agent reports "the source session's owner changed
while it was being read; run discovery again before retrying the clone". Nobody took over the host. The user is left
with a puzzling claim about ownership, and the message does not say that nothing was created and that trying again will
work.

## Details

Bucket: `other`. The refusal is safe and a retry works. Only the words are wrong.

After the approval, `clone_for_agent` compares the source's claim and its client object with those from before the card
(`crates/farhelm-helm/src/agent_requests.rs:4320-4325`), and the clone into a new environment does the same
(`4928-4938`). A reconnection makes a new client, so the comparison fails. The matching check for the target host says
"the target host's connection changed while this request waited for approval, so nothing was started; retry"
(`2937-2942`).

A fix uses the same kind of sentence here: the connection to the source's host changed while the request waited, nothing
was created, run the clone again.

Confidence: confirmed from source.

Coverage: `R-8W6MT` requires the owner to be checked again before the copy starts and does not specify this wording. The
related `reconnect-voids-waiting-launch-approval` is about the target host.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
