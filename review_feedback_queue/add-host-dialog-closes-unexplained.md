# The Add host dialog opened from an agent's request closes by itself without saying why

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks to add a host. The user presses Review host…, the Add host dialog opens, and they correct the address or
go to look up the right user name. The nine minutes counted from when the agent asked run out, or the agent's host
disconnects, and the dialog disappears. The card is gone too. The user cannot tell whether the host was added, and what
they typed is lost.

The warning that appears before the first tunnel closes the same way when it was opened from an agent's card.

## Details

Bucket: `other`. The typed text is short and quick to type again. The harm is not knowing what happened.

`open_with` makes the waiting request the dialog's subject, and the dialog closes once `request_gone` is true
(`crates/gui/farhelm-gui/src/hosts/add.rs:357-366`, `746-749` and `825-828`). That close posts nothing. The late answer
notice covers only an Allow that reached the helm too late (`add.rs:985-1003`). The test
`the_dialog_closes_when_its_request_stops_waiting_unanswered` in `approvals/host_add_tests.rs` pins the silent close.
The tunnel warning follows its request through `request_subject` (`approvals/tunnel.rs:165-173`).

To verify, read those lines. A fix could keep the dialog open with its fields, say that the agent's request ran out, and
let the user continue with an ordinary add. At the least, it should leave a notice that the request ended and nothing
was added.

Confidence: confirmed from source.

Coverage: `R-V116B` specifies that the dialog closes when the request stops waiting, and `R-2805S` lets a dialog close
when its subject is gone. Neither says that closing without a message is accepted. The queue draft
`agent-request-expires-without-trace` covers the card itself.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
