# The test of all pushed lists skips both SSH sign-in lists

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When SSH sign-in for a host's setup ends, the app learns the result from a pushed list. The test that says it checks
every pushed list leaves that one out, so a mistake in how its entries are labeled could leave the sign-in without a
result in the app and no channel test would notice.

## Details

Bucket: `other`. A test gap; the shipped key is right.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-http-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: Both rules name this test as their enforcement; neither covers the gap.
(crates/farhelm-helm/src/ui_channel/CONTRACT.md R-SHJD9, R-ZE775)

Location: `crates/farhelm-helm/src/ui_channel_tests.rs:3698`.

`every_pushed_collection_round_trips_through_its_proto_type` (`crates/farhelm-helm/src/ui_channel_tests.rs:3694-3876`)
says each pushed collection's served JSON must decode and re-encode unchanged. It covers sessions, preferences, hosts,
approvals, templates, custom agents, notices, announcements, host progress, recipes and recipe places: 11 of the 13 in
`production_collections` (`crates/farhelm-helm/src/ui_channel.rs:246`). SshQuestions and SshSignInCompletions are
absent. Questions are exercised elsewhere (`ssh_answers_reach_only_the_waiting_attempt`, :2695, decodes a pushed one and
compares it whole). Completions appear in this file only as an empty collection in the snapshot test (:1633), which pins
the 'completions' field name but not the 'attempt' key (`ui_channel.rs:283`): with a wrong key `split_keyed_array` fails
only once an entry exists, and the collection then turns unavailable. The provisioning tests that read completions
(`crates/farhelm-helm/src/provisioning.rs:7107`, `crates/farhelm-helm/src/provisioning/tests/automatic_sign_in.rs:273`)
use the HTTP route, not the channel. R-SHJD9 and R-ZE775 (`crates/farhelm-helm/src/ui_channel/CONTRACT.md`) name this
test as their enforcement, and R-ZE775 states the completion key.

How to verify: list the routes the test calls.

Fix: serve one question and one completion in this test, round-trip both, and check a pushed completion's key is its
attempt id.

Confidence: confirmed from source.

Possible cover: none known.
