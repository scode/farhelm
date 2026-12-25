# Work for a prompt that a newer one overtook is headed as if the agent had finished it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Send Antigravity (Farhelm) a request, and a few seconds later a second one that adds to it. The work done so far is then
headed `Worked for 12s`, exactly as after a finished answer, although no answer to the first request is there and none
may come under it. With a command still going on, the row also says `1 unfinished`.

## Details

Bucket: `other`. A misleading line; nothing is lost.

`send_prompt` ends the open turn as an ordinary end when a newer prompt goes out
(`crates/farhelm-supervisor/src/direct_agent/acp.rs`), and the app isn't told that a newer prompt took over. `work()`
(`crates/gui/farhelm-gui/src/direct_agent/transcript/work.rs`) gives the turn's only group the finished turn's time,
which replaces its counts, and `label` words it `Worked for`.

Fix: when a prompt directly follows a turn that has work and no reply, keep the counts on the heading, or let the host
say that the turn was overtaken, which changes the stream.

Confidence: confirmed from source. Nothing was run.

### Provenance

This is what remains of a finding about an overtaken prompt that the agent had not reacted to yet, which said
`Turn complete`. The maintainer decided that part on 2026-12-24 (`TRIAGE_OUTCOMES_ARCHIVE.md`, under this file's name)
and it is fixed. The whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9` added this form
on 2026-12-25, after that decision, so nobody has decided it yet.
