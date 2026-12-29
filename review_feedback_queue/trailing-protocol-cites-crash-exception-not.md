# The protocol cites a crash exception that does not cover replacing unseen chats

Reviewed commit: 0af9139efc988620337e55d68bd6c40bca5262c9

## TLDR

The spec says a chat can be treated as replaceable if it opened and ended unseen while the supervisor was away, but
attributes this to a narrower failure policy.

## Details

Review lifecycle-1/l4 at 0af9139efc988620337e55d68bd6c40bca5262c9 Revised with supervisor check and product rules.

Compare crates/farhelm-proto/CONTRACT.md:675–677 with CONTRACT/durability-and-upgrades.md:356–375. The former requires
neither a precisely timed crash nor two coincident faults. The latter limits its conversation exception to a wrong
recording until another report and Restart resuming another conversation. CONTRACT/sessions-restart.md R-Q6EV7 also
lists exceptions for entirely missed conversations. In
crates/farhelm-supervisor/src/service/core.rs:15895–15939,15965–16004 the checks can use only evidence Farhelm has,
including a known unread tail. Distinguish loss of the host from agent exit alone, which leaves output on a surviving
host, and document the specific accepted failure conditions and rationale in the governing product rule.

Suggested bucket: other, misleading specification. No established loss of user work in execution. Confidence: confirmed
text mismatch.

Possible coverage: R-XJFA6 as above.
