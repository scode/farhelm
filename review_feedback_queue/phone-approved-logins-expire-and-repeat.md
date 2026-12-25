# Logins approved on a phone or in a key agent time out after 20 seconds and are requested again and again

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user's server sends a push to their phone at login, or their key lives in an agent that asks before each use. The
laptop wakes, and a push arrives. Finding the phone takes 30 seconds, and approving does nothing, because Farhelm has
already stopped that login. Another push follows. If the user is away, pushes or popups keep arriving about once a
minute. Farhelm shows only "connecting to the host..." and never says that an approval may be waiting.

## Details

Suggested bucket: `high`. It makes affected hosts nearly unusable, repeats prompts for as long as the app runs, and
could lock a second factor. How many users have such a setup is not known.

Only a question that SSH passes to Farhelm extends the limit to two minutes
(`crates/farhelm-helm/src/ssh_sign_in.rs:722`). Without one, the attempt ends at the caller's limit (700-703): 20
seconds for sessions (`crates/farhelm-helm/src/manager.rs:205`) and 15 for setup
(`crates/farhelm-helm/src/provisioning/setup_sign_in.rs:31`). It counts as a failure before any question, which keeps
retrying: 1, 2, 4, 8, 15 and 30 seconds apart, then every 45 seconds without end
(`crates/farhelm-helm/src/manager.rs:120-127` and 145). Each attempt is a new login.

Fix: once SSH has reached authentication, allow the same two minutes and say that the host may be waiting for an
approval elsewhere. After an attempt that timed out during authentication, wait for the user instead of retrying. To
verify, use a stand-in ssh that connects and then stays silent.

Confidence: likely. The limits and the retries are confirmed from source. The unverified premise is a server or agent
that asks for approval without any SSH question.

Possible cover: R-K0SBY says that "a failure before any question still retries automatically", without a reason that
considers this case. R-CVWH9 covers only the security-key notice that SSH itself shows.
`tailscale-ssh-browser-check-link-hidden.md` and its plan give more time only when Tailscale's link is recognized.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
