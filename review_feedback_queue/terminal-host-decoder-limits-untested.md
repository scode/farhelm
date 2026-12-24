# Tests that claim to cover every terminal host decoder limit skip several

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Terminal background processes keep running across releases, so the limits they apply can never be corrected in ones
already running. Tests that claim to check all those limits skip several, so a release could quietly change what is
accepted. Nothing is wrong today.

## Details

Bucket: `other`. Coverage is claimed but missing; the code applies every limit correctly.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `hosts-binaries-2/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: No cover. `crates/terminal-host/TESTING.md` lists accepted surviving mutants; it names the
arithmetic in the limit constants, but not whether the decoders apply the limits.

Location: `crates/terminal-host/tests/protocol_codec.rs:579` (`invalid_child_specs_are_refused`, "The child spec is
checked for everything SPEC.md requires of it") and `:670` (`invalid_bodies_are_refused`, "Every refusal the decoders
make for a well-framed but invalid body").

Text searches of the terminal-host crate, the supervisor's hosts directory and farhelm's two terminal-host test files
found no test of the following:

1. A child spec with a tag over `MAX_TAG` or an initial snapshot over `MAX_SNAPSHOT`
   (`crates/terminal-host/src/protocol.rs:539-541`).
2. A terminal dimension above `MAX_DIMENSION`, in the child spec or in `Resize`; only 0 columns is tried
   (`Size::is_valid`, `protocol.rs:145`).
3. A journal cap just outside its range; only 1 and `u64::MAX` are tried (`protocol.rs:568`).
4. A host message field over its limit: a `SnapshotRecord` blob, `Output` data, an `InfoReply` tag or an `Error` message
   (`decode_host_v1`, `protocol.rs:770-779` and the ERROR arm).
5. The exception `SPEC.md` makes under "Framing": a `Snapshot` blob over `MAX_SNAPSHOT` is answered with rejection
   reason 1 and is not malformed. The journal test (`journal_model.rs:755`) calls the journal directly, so a decoder
   that applied `MAX_SNAPSHOT` itself would turn that reply into an `Error` that ends the connection, unnoticed.

The case in `invalid_bodies_are_refused` documented as "a list over its byte limit" is refused by the frame length check
("frame too long") and asserts only `is_err`. The list has no byte limit of its own any more;
`crates/terminal-host/TESTING.md` says that check was removed. `spec_bounds.rs` compares the constants with `SPEC.md`
but does not check that the decoders apply them.

Verify: replace any of these limits with `usize::MAX` and look for a failing test (not run). Fix: port the agent host's
cases, `crates/agent-host/tests/protocol_codec.rs:829-832` (an oversized checkpoint decodes), `:906-915` (cap edges,
tag, checkpoint) and `:1154-1161` (host fields at and one byte over each limit), plus 10000 and 10001 for each
dimension.

Confidence: likely. That the named tests omit these cases is confirmed from source; that no other test covers them rests
on the searches.
