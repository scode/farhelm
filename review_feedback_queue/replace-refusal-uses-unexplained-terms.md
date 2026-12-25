# A refused bulk Replace talks about "conversation reports" and a "Resume link"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user marks several ended sessions and presses Restart/Replace. One is refused with a message saying that Farhelm
couldn't check the session's "conversation reports", that the user should check the session list before trying again,
and that Replace from the menu discards its "Resume link".

The app explains neither term anywhere. The session list shows nothing about the problem. The user isn't told what they
can do: try again, use Restart if it has become available, or start over with the session's own Replace.

## Details

The text is built in `crates/farhelm-supervisor/src/service/report_files.rs:112-135`. It is returned when a report from
the agent that is waiting to be processed can't be processed now, for example because its file or Farhelm's database
can't be read. The real reason goes only to the supervisor's log. The window shows the text unchanged on the session's
row.

"Resume link" occurs nowhere else in the source or the documentation. The neighbouring refusal is much clearer: "This
session can now resume. Use Restart to keep its conversation." (`crates/farhelm-proto/src/lib.rs`, about line 1570). The
test at `crates/farhelm-supervisor/tests/host_terminals.rs:802` checks that the message contains "conversation reports"
and has to change with it.

How to verify: read the text, and search the sources for "Resume link".

Fix: for example "Farhelm couldn't tell whether this session's conversation can still be resumed. Try again in a moment.
If Restart is still unavailable, Replace in the session's menu starts over and discards the conversation."

Possible cover: R-M429Y says that Replace refuses such a session, and gives no words. The plan
`failed-restart-keeps-conversation` adds new texts beside this one and leaves this one as it is.

Suggested bucket: other. The trigger is rare and there is a way out. Confidence: confirmed from source.

From the whole-product user-experience review at the reviewed commit. Everything here comes from reading the source, the
tests and the rules. Nothing was built or run. The behavior is the same on `main` at `f3cacd97a`.
