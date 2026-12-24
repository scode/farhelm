# Renaming a session left by an interrupted agent create makes the identical retry refuse and remove it

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

An agent asks Farhelm to create or clone a session, and the supervisor dies before the new agent starts. The unstarted
session stays in the list. If someone renames it and the agent then repeats exactly the same request with the same key,
Farhelm refuses, says a template or source session changed (nothing did), spends the key, and removes the renamed
session from the list. Without the rename the same retry starts the session.

## Details

Bucket: `other`. It needs a crash in a narrow window plus a rename before the retry. The loss is a session that never
started and a spent key, and a new key works.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-core-5/f4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-WS66A (`CONTRACT/agent-cli-launch.md`) refuses a retry whose launch, folder or title
differs from "what the first attempt resolved to"; it does not mention a rename. R-XJFA6 accepts some results of a
supervisor crash at one exact moment, but lists other outcomes. No filter fits, because the session is removed and the
key is spent for good.

For an agent request fingerprint, `validate_retry` (`crates/farhelm-supervisor/src/service/core.rs:10553-10575`) refuses
unless cwd, launch and title match the row, and same_title compares the retry's title with row.title. That column is not
only what the first attempt resolved to: rename_session (core.rs:15155) overwrites it through set_session_title
(store.rs:5997). The difference is an ordinary Conflict, so create_session_admitted passes it to record_refused_create,
whose Retry arm calls delete_untouched_retry: the reservation is settled Failed, the row is deleted, and the session is
removed from the map. delete_untouched_retry checks only a pending reservation and generation 0, so a rename does not
stop it.

Route: (1) `farhelm agent create` with a title, or `farhelm agent clone`, with a key. A clone always sends a title: the
override or the source's title (crates/farhelm-helm/src/agent_requests.rs:4316, 4329, 4383). (2) The supervisor dies
after insert_session committed the launching row and its reservation, before any launch evidence exists. (3) Startup
lists the row and leaves the reservation pending (core.rs:7998-8011 says such reservations stay pending for a retry).
(4) The session is renamed; rename_session needs only a listed session with a supported launch. (5) The agent retries:
same digest, LaunchEvidence::Absent, Resolution::Relaunch, validate_retry, refusal.

Why it is wrong: R-9XRNS says a keyed retry is matched by the request as sent. R-WS66A refuses an interrupted attempt
only when the retry's launch, folder or title differs from 'what the first attempt resolved to', and here it does not.
The code elsewhere promises the opposite result: rename_session's doc says a later rename must not disturb an intent
key's replay, and store.rs:18237 (a_relaunch_takeover_preserves_a_rename_that_landed_between_the_attempts) and
core.rs:33334 (a_retry_publishes_the_title_its_takeover_preserved) exist to keep such a rename across the retry. Neither
goes through validate_retry with an agent fingerprint; the e2e a_rename_does_not_disturb_the_create_intent_key covers a
completed create under an ordinary fingerprint; an_agent_retry_whose_launch_changed... (core.rs:33014) changes only the
retry's title. No agent process or conversation is lost, since evidence of a launch prevents this path.

The retry tests at `core.rs:18651` and `18695` exercise `validate_retry` without a stored row, so they do not cover this
either.

Verify: in the setup of the test at core.rs:33014, call set_session_title on the seeded row and retry with the original
title; by this reading it is refused (not run).

Fix: compare the retry's title with the title the first attempt resolved to, stored separately from the renameable one
(for example with the reservation), or record that the row was renamed and skip the title comparison then.

Confidence: confirmed from source; not reproduced.
