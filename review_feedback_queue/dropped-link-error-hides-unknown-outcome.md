# When a host's connection drops during an action, the error does not say that the action may have happened

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user presses Restart on a remote session just as the Wi-Fi drops or the host reboots. The session shows "Restart: the
supervisor connection closed after the request was sent". That describes internal plumbing. It does not say that the
agent may or may not have been stopped and started again, or that the user should look once the host is back. The
natural next step is to press Restart again, which can stop the agent that has just started. When the connection closed
before the request was sent, the message does not say that nothing happened and that trying again is safe.

## Details

`SupervisorTransportError` in `crates/farhelm-helm/src/client.rs:407-417` holds the two sentences. Its doc comments hold
what the user needs: "nothing happened, so a retry is free" for the unsent request, and that the supervisor "may have
performed the request and lost only the answer" for the other. The routes for Stop, Restart, Rename and Delete pass the
error on with `?`, `http_error` sends it as the body, and the app adds only the action's name
(`crates/gui/farhelm-gui/src/session_list/outcome.rs:77-83`), and nothing for Rename and Delete. Only the second half of
Replace translates the difference (`crates/farhelm-helm/src/sessions.rs`, about 5355-5370).

A fix translates both cases at the session routes: "The connection to <host> was lost before it answered. This may or
may not have happened. Check the session when the host is connected again." And: "The connection to <host> was lost
before this was sent. Nothing was changed."

Confidence: confirmed from source, not run. Suggested bucket: other, because the connection has to drop while a request
is waiting, the host's own state is shown beside the line, and the list corrects itself after reconnecting.

The plan `launch-answers-tell-the-truth.md` handles a lost answer to New, Clone and Replace with. It does not touch
these actions. R-B403W rules out outcome-unknown reports for the window's own lost replies, which is a different link.
R-0GZCQ asks for a concrete, actionable error. This came from the whole-product user-experience review.

Downloads show the same vocabulary: "Download failed: supervisor connection lost"
(`crates/farhelm-helm/src/client.rs:1968` and 2035). The translation should cover them.

Uploads show it too, in the message that says whether the file was stored: "supervisor connection lost" when the link
drops, and "transfer stopped making progress (stalled)" after a stall (`UPLOAD_ABORT_REASON_STALLED` in
`crates/farhelm-proto/src/lib.rs`, passed on by `upload_ended_error` in `crates/farhelm-helm/src/uploads.rs`). They
could say that the connection to the host was lost, and that no data got through for a minute. This part was in
`definite-upload-failure-reported-unknown.md`, whose other part plan `files-arrive-whole` settled.

The comment at `crates/farhelm-helm/src/client.rs:403` says that callers and tests match on "connection closed", so
change the reply to the window and leave the error's own text alone. An agent's request already gets "the outcome is
unknown" with a remedy (`transport_outcome` in `crates/farhelm-helm/src/agent_requests.rs`).
