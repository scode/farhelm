# The terminal host reads one byte more at start than its permanent specification says

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

There is no user-visible effect. The terminal host's specification, which is meant to be exact and permanent, states a
limit on how much the program reads at start, and the program exceeds it by one byte. The agent host's specification
states the same limit correctly.

## Details

Bucket: `other`. A one-byte error in a specification, with no consequence for a user.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `hosts-binaries-2/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/terminal-host/src/spawn.rs:55`

`crates/terminal-host/SPEC.md`, 'Command line and child spec', says of the child spec frame: 'its length field may be up
to `MAX_SPEC`, so the host reads at most `MAX_SPEC` + 4 bytes from stdin.' The doc comment on `MAX_SPEC`
(`crates/terminal-host/src/protocol.rs:36`) repeats it. start() sets limit = `MAX_SPEC` + 4 and reads with .take(limit
as u64 + 1) (`crates/terminal-host/src/spawn.rs:55-61`), so with an oversized spec it reads `MAX_SPEC` + 5 bytes; the
extra byte is what tells 'too long' from 'exactly at the limit', as the comment there says.
`an_oversized_child_spec_is_refused` (`crates/terminal-host/tests/host_process.rs`) sends exactly that many.
`crates/agent-host/CONTRACT.md`, R-B3W16, has identical code behind it and says 'at most `MAX_SPEC` + 5 bytes from
stdin: the four of the length field, the frame, and one byte more that tells a spec past the limit from one exactly at
it.' How to verify: compare the three places. Fix: correct `SPEC.md` and the comment to the agent host's wording; the
code is right.

Reviewer's suggested bucket: other (a one-byte specification error, no consequence for a user or a starter). Confidence:
confirmed from source.
