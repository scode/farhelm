# The test of every permission's saved spelling leaves out Guarded and Custom

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A check that is meant to guarantee saved permission choices keep matching what launches record does not look at the two
choices Farhelm treats specially (Guarded, the default, and Custom). If either spelling drifted, the check would still
pass. No user-visible fault exists today: both spellings are currently correct.

## Details

Bucket: `other`. A test gap; both spellings are correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `proto-launch-1/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-proto/src/launch.rs:2068`.

`crates/farhelm-proto/src/launch.rs:2061-2080` `permission_wire_words_match_serde` states 'Specification: every
permission's `wire_word` equals its serialized JSON string', but iterates only Yolo, Approve, SmartApprove and Chat.
`LaunchPermission::ALL` (`launch.rs:994-1001`) also has Guarded and Custom, whose `wire_word` arms are `launch.rs:1008`
and 1010.

Verify by reading the array.

Fix: iterate `LaunchPermission::ALL`.

Confidence: confirmed from source.

Possible cover: none.
