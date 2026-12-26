# The agents' session list has no dates, so an agent cannot find old or unused sessions

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Tidying up old sessions is a natural thing to ask an agent. The list it works from has no dates, although the app shows
each session's age. The agent has to refuse, or guess from "idle" and "exited", which say nothing about age. "The
session I started this morning" fails the same way.

## Details

`AgentSession` (`crates/farhelm-proto/src/lib.rs:3285-3363`) has no time field, while the session record it is made from
holds `created_at` and `last_activity_at`. The comment on the type says that "timestamps and tabs remain private"
without a reason. The rows are sorted by creation, newest first (`crates/farhelm-helm/src/store.rs:1999-2005`), which
neither the manual nor the table says.

Fix: add the creation and last-activity times to the JSON and an age to the table. State the order in the manual.

Suggested bucket: `other`, because the agent can say that it does not know, and by default the user sees a card for
every delete.

Confidence: confirmed from source. How an agent answers is a judgement.

Possible cover: R-R1PFW says that discovery is "narrowed to what an agent can name and act on" and names two contractual
narrowings, of which times are not one.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
