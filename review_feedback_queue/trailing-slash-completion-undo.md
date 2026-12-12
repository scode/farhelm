# Tab completion wipes the prompt editor’s undo history

Reviewed commit: 4c88ac40108fc0fb2f92619a778024de93db3377

## TLDR

Completing a command with Tab can erase Undo history even if the text stays the same.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `slash/l31`, log line 82, reviewed `4c88ac40108fc0fb2f92619a778024de93db3377`.

Location — `crates/gui/farhelm-gui/src/components/text_input.rs:439`

TLDR: Completing a command can make Undo stop working for earlier edits, even when Tab leaves the text unchanged.

Details: Reviewed direct_agent/view.rs:1761-1762 and tip :2072-2089 always call set_text_at_end when completing the
picked row. For a typed exact built-in clear and no other pick, slash.rs:250-258,311-330,459-462 yields the identical
draft. Reviewed components/text_input.rs:418-426,433-448 (tip :422-430,437-451) still calls Kit set_value.
Cargo.toml:267 pins Kit 0.9.1. Its gpui-base 0.9.1 src/input/base/state.rs:1281-1302 clears the undo manager
unconditionally. Cmd+Z or Ctrl+Z at :305,325 and :3409-3428 has nothing to replay. The Mac Edit menu at tip uses the
same action (components/text_input.rs:717-726,748).

R-51AQN direct_agent/INTERNALS.md:301-306 specifies completion and caret placement. It does not ask to forget prior
edits. Short-circuit identical replacements while still placing the caret, or use an undo-preserving replacement
(:1305-1322) with change-event handling.

Check a typed exact built-in, Tab and Undo without submitting. No agent-supplied name, race or destructive dispatch
needed. This is loss of normal editing functionality, not established loss of submitted work or violation of an explicit
undo guarantee.

Bucket: other.

Confidence: confirmed. Source analysis only at f677bd92fbe8e8a2e05117c293808c31e9ce5f61, no execution.

possible_cover: set_text intentionally does not count as a user edit (components/text_input.rs:417-421), but that alone
does not call for erasing prior history. proposed_drop: false. Basis: cited source and contract above.
