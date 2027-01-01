# Environment session Delete still gives a generic unreachable error for a duplicate ID under the later session-refusal rule

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

If the environment becomes a duplicate while a session deletion is pending, the user gets no conflicting ID or direction
to Hosts and may instead see the separate whole-environment deletion question.

## Details

Review report identity-2/l5 on 494f4e6eed221c4a42c4adc30910f3ce13f2f722 (expanded the product promise after #7532,
pre-existing code, neighbouring group)

CONTRACT/hosts-connection.md:98-106,581-590 includes failed session operations. Trace a connected environment session
Delete that loses its connection to a duplicate before crates/farhelm-helm/src/sessions/sandbox.rs:287-295 samples
status. Unlike sessions.rs:850-862, the no-client arm always emits generic EnvironmentUnasked. lib.rs:1990 only attaches
structured evidence for DuplicateSessionRefusal. crates/gui/farhelm-gui/src/session_list/environment_delete.rs:370-385
preserves the refusal on the row and can offer the next question. Keep the unasked marker and warning under R-GMSJ7,
also attach the conflict for a duplicate and show the ID and Hosts direction on the row.

Synthesis: This is a timely session refusal under #7536, distinct from identity-3/l6 (tab close) and identity-1/l2
(Setup and Update spelling). sessions.rs:754-770 resolves the entry without requiring a client. Lines 5271-5314 dispatch
the session query separately from whole-environment removal. R-25VX6 and R-8KXJG allow the connection to change before
the final capture. Lines 5517-5525 return the HTTP refusal alongside a separate potential late report. The R-JWFRY
exception for late notices or free-form background jobs therefore does not apply. lib.rs:2021-2026 sets the unasked
marker independently. Preserve both the nothing-deleted explanation and this marker when adding the diagnostic.

Suggested bucket: other, missing diagnostic. Whole deletion still requires separate consent.

Confidence: confirmed by source, no execution.

Possible cover: R-JWFRY, R-ADJTZ

Proposed drop: none
