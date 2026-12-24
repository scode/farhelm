# Farhelm does not show the link when a Tailscale host asks for a browser check

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Tailscale's own SSH server can require the user to open a link in a browser before a connection continues. Farhelm does
not show that link while SSH is waiting. After 20 seconds (15 for setup) it stops the attempt and reports a timeout with
the link buried in the error text, then retries with a new link.

## Details

Bucket: `high`. It would block the first connection and later rechecks for hosts under such a policy, without saying
what the host wants. How common the policy is, and whether finishing the check late lets the next retry through, is not
verified; the higher bucket is taken for that reason.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-client-4/l4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-REZPK lists what sign-in may ask and does not mention a browser check, without calling
it unsupported. The filter is a possible match only if triage finds Tailscale's behavior (a link as a banner, then
waiting) unverified; Farhelm's own part of the route is confirmed. (CONTRACT/hosts-connection.md R-REZPK;
review_feedback_queue/FILTER.md, "Harm whose route is not established in shipped code")

Location: `crates/farhelm-helm/src/ssh_sign_in.rs:794`.

Tailscale mode needs a peer that advertises SSH host keys (`crates/farhelm-helm/src/ssh/tailscale.rs:700-705`; R-FQ3VN
notes that an ordinary SSH server may advertise none), so its typical peer is Tailscale's SSH server, where the check is
a policy choice. The server sends the link as an SSH banner, which ssh prints on stderr; it never calls askpass.
`SignIn::establish` only turns askpass requests into questions; stderr goes to a private tail
(`crates/farhelm-helm/src/ssh_sign_in.rs:565-600, 706-713`). With no question, run() ends at the dial deadline
(`ssh_sign_in.rs:703, 794-806`): `CONNECT_ATTEMPT_TIMEOUT` is 20 s (`crates/farhelm-helm/src/manager.rs:205`), setup's
CONNECT is 15 s (`crates/farhelm-helm/src/provisioning/setup_sign_in.rs:31`). The timeout is an ordinary failure that
retries (`manager.rs:5669-5690`). R-SGMFC keeps stderr out of the live connecting state, so the newest two stderr lines
appear only in the finished failure. Neither the spec, the code nor the docs pages that describe the Tailscale host
option mention a browser check.

How to verify: a stand-in ssh that prints a line with a URL and waits without calling askpass.

Fix: recognize the link in the banner (or show pre-authentication banner text) as a notice with the question lifetime,
or document the limit and say so in the timeout message.

Confidence: likely. Unverified premises: that Tailscale sends the link as a banner and waits, how common the check is,
and whether finishing it in the browser after the attempt was killed lets the next retry through, which would soften the
harm.

Possible cover: R-REZPK lists what sign-in may ask and does not include this, but does not say it is unsupported.
