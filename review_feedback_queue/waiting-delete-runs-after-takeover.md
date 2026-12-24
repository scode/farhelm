# A Delete still waiting its turn when another Farhelm takes the host over runs after the take-over

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user confirms Delete in one Farhelm, and the host makes it wait because that session's agent has a Farhelm command
running. Before it runs, another Farhelm takes the host over. The session is then deleted under the new owner, which is
not told that a Delete was pending.

## Details

Bucket: `highest`. A session and its processes end under a new owner that was not told. The user confirmed that exact
Delete, which argues for a lower bucket. I took the higher one because the new owner may no longer want it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-handlers-1/l21`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Possible cover, judged insufficient. (INTERNALS.md, "R-S6GA7: The server owns accepted
work")

handlers.rs:1346 runs the Delete on its own supervisor task, and handlers.rs:1371 waits for the session's request fence.
Neither that wait nor the later steps (permit 1377, directory lock 1392, lifecycle claim 1396, prepare_session_delete)
looks at the current owner. Take-over does not only leave the Delete alone, it can start it: agent_relay.rs admit_helm
retires every old link when the owner changes, retire calls fail_all, that ends the pending agent request in upcall, and
upcall then drops the fence (directly, or in the retention task). connection.rs:380-382 draws the line elsewhere: 'The
old owner may finish work it already started, but a buffered request must not enter a handler after its link was
retired.' A Delete waiting on the fence has already entered its handler.

How to verify: read those paths; helm_owner_admission_probe_and_takeover (connection.rs:2346) checks ownership and the
closed connection, with no request pending, so nothing tests either reading. A fix, if this were unwanted, would recheck
the requesting link after the waits and before teardown.

Confidence: confirmed for the behavior from source.

Possible cover: R-S6GA7; R-T95MM and R-FCR49 say take-over ends the previous connection and say nothing about its
accepted work. R-S6GA7 (INTERNALS.md:229) says that the server owns accepted work, and that supervisor Stop and Delete
finish after the helm's connection closes. It does not name take-over.

Added when recorded: this was first proposed as covered by R-S6GA7. An independent check found that the rule's reason,
work left half done by a disconnect, does not fit a Delete that is still waiting and has changed nothing. For credential
writes the project chose the opposite: a previous owner's queued write is refused after a take-over
(`crates/farhelm-supervisor/src/service/CONTRACT.md:335-372`). Decide whether waiting work of the previous owner is
dropped at take-over, or whether R-S6GA7 should say that it runs.
