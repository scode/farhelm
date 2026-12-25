# Four sandbox or container builds shut every other agent on the host out of Farhelm

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Several agents work on one host, and four of them ask to continue in a sandbox. The user allows all four. Until a build
ends, every other agent on that host is refused everything it asks of Farhelm: listing sessions, opening a login page,
and reporting that it is stuck. It is told "too many agent requests in flight on this host; retry". There is nothing on
screen to answer, and nothing says that the builds are the reason.

## Details

`spawn_agent_answer` (`crates/farhelm-helm/src/client.rs:2791-2860`) takes one of four slots (`AGENT_ANSWER_SLOTS`, 267)
before it looks at the request, and keeps it until the answer is sent. An allowed environment launch is answered only
when it ends or after 30 minutes (`crates/farhelm-helm/src/agent_requests.rs:4945-4972`). One session can hold only one
slot this way, so four sessions have to be involved. A mix of builds and unanswered cards works the same way.

`farhelm agent notify` was kept out of the session's own change fence so that a blocked agent can still speak (R-QDESX).
This limit defeats that.

Fix: give the slot back once the launch has been handed to its own task, or do not count requests that are only waiting.
Let notify through in any case. At the least, say what holds the slots.

Suggested bucket: `other`, because it needs four waiting requests on one host. It then silences the agents that need the
user.

Confidence: confirmed from source.

Possible cover: R-5G46G (`crates/farhelm-helm/src/client/CONTRACT.md`) and R-EAHTC accept that four waiting cards block
the host's other requests, because "four waiting requests from one host is already more than a user answers at once".
That reason is about cards the user can answer. Neither rule mentions requests already allowed and still building, which
is what this file records.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
