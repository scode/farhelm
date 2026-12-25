# Running an agent command in an ordinary terminal never says that it works only inside a Farhelm session

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A person sees `farhelm agent` or `farhelm spawn` in `farhelm --help`, opens their normal terminal or an SSH login and
types it. The answer is about an internal environment variable and a supervisor to "dial". It leaves out the one thing
they need to know, that these commands work only in a session Farhelm started, and it invites them to go looking for a
value for the variable.

## Details

`SessionEnv::dial` (`crates/farhelm/src/agent_client.rs:93-128`) checks three variables one after another. Outside a
session all three are missing, and the first check that fails is the one for the socket: "FARHELM_SUPERVISOR_SOCK is
required; {command} will not guess which supervisor to dial". The clearer messages, which say "is required inside a
Farhelm session", come later and are never reached in this ordinary case. The help of `farhelm spawn` does not mention
the restriction either.

Fix: when none of the three is set, say that the command works only inside a Farhelm session, for example in a terminal
tab of one, and that sessions are otherwise managed in the app. Keep the variable's name for the case where only some
are missing. Two tests named `a_missing_supervisor_socket_is_a_clean_precondition_failure` (in
`crates/farhelm/tests/agent_cli.rs` and `spawn_cli.rs`) pin "will not guess", but with the other two variables set, so
they can stay.

Suggested bucket: `other`, because nothing is lost. It is a common first try with a baffling answer.

Confidence: confirmed from source.

Possible cover: R-B8EK1 and R-SPKR2 describe the credential and the case where the supervisor is down. Neither accepts
this message.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
