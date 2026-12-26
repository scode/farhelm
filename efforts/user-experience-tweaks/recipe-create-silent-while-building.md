# Creating a sandbox or container from the command line is silent for up to 30 minutes after approval

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent or a person asks for a session in a new sandbox or container. After two seconds one line says that Farhelm
waits up to 9 minutes for the user's answer. The user allows it within seconds. The build can then take many minutes and
nothing more is printed: not that it was allowed, not that a build is running, not how long it may take. Once the 9
minutes are over the command looks stuck. Someone who interrupts it and runs it again gets a second environment, and a
Tensorlake sandbox bills while it runs.

## Details

`relay_request` in `crates/farhelm/src/agent_client.rs` prints `APPROVAL_NOTICE` once (text near line 466, use at
548-556) for every verb that may wait for the user. It does not look at `may_launch_environment`, although the request
it holds is a `CreateEnvironment`. The helm waits up to 30 minutes for the launch after the approval
(`crates/farhelm-helm/src/agent_requests.rs:4945-4972`). These creates refuse an idempotency key
(`agent_requests.rs:4499-4506`), so a second approved run cannot be matched to the first.

The app shows named progress in the host's attention area, so a user who looks there can see the build. The caller and
the agent's transcript get nothing. The manual, but not the output, mentions "at least 40 minutes".

Fix: for a request that creates an environment, word the notice to say that building can take up to 30 more minutes
after the approval, and that the session appears in `farhelm agent sessions` even if the command is interrupted. Better
would be a second line once the request is allowed, which needs the relay to carry it.

Suggested bucket: `other`, because the app does show progress and a second run asks the user again. It is close to
`high`, since a duplicate can cost money.

Confidence: confirmed from source for the output. Build times are the product's own limits, not measured.

Possible cover: R-M5C5G and R-B227N specify the single line about waiting for approval, and R-003Z9 the progress in the
app. None of them accepts silence during the build.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
