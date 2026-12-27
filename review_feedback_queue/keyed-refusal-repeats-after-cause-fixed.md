# A refused create keeps repeating its old error for a day after the cause is fixed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm tells agents to give every create a retry key. A create is refused because the folder does not exist. The user
or the agent makes the folder and runs the same command again. The user is asked to approve it again, clicks Allow, and
the same error comes back: the folder does not exist, although it plainly does. This goes on for a day. Nothing says
that this is a remembered answer or that a new key would work, so people check the path, the permissions and the host,
all of which are fine.

## Details

A keyed create that is refused by validation is stored by `record_refused_create`
(`crates/farhelm-supervisor/src/service/core.rs:11445-11530`). A retry reaches the stored outcome before validation runs
(`core.rs:9205-9212`, `11088-11091`), and `answer_from` returns the stored text unchanged (`core.rs:17127-17139`). The
missing folder's text is at `core.rs:4442`. Starts that failed and left nothing running are stored too, through
`abandon_launching_record` (`core.rs:16645`). A host without a usable user manager is not stored.

`ordinary_and_spawn_refusals_replay_until_their_window_expires`
(`crates/farhelm-supervisor/src/service/handlers.rs:5706`) pins this for creates and spawns: it makes the missing
directory between attempts and requires the identical message until 24 hours have passed.

The advice steers the wrong way. The manual (`crates/farhelm/src/agent_instructions.rs:280-283` and `332-340`) says to
give create, clone and spawn a key, to retry with the SAME key after a lost reply and "Do not mint a new key". It names
a new key only for "a recorded checkout refusal". The helm adds "retry with a new idempotency key" only for managed
checkouts (`crates/farhelm-helm/src/agent_requests.rs:2226-2238`). The help of `--idempotency-key` says nothing about
remembered refusals. A retry is also asked about like a new request (R-MPB3Y), so each futile attempt can cost the user
another approval. The app sends no keys and is not affected.

Fix: mark a replayed refusal, for example "This is the stored answer to an earlier attempt with this --idempotency-key.
If you have fixed the cause, use a new key." Say the same in the manual for every recorded refusal. A larger change
would not store a refusal that proves nothing was started, which touches R-EVMXY, R-J2SY6 and the proof that a create
was never accepted.

Suggested bucket: `high`, because an ordinary mistake ends in a false error that lasts a day, on a path the manual tells
agents to use. Most reviewers suggested `other`, because a new key gets past it and nothing is lost.

Confidence: confirmed from source and the test's assertions.

Possible cover: R-EVMXY (`CONTRACT/agent-cli-core.md`), R-J2SY6 (`CONTRACT/session-creation.md`) and R-AGESK specify the
24-hour replay. None gives a reason for leaving it unmarked or accepts the false error.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.

## Additional evidence through a0074f6b

### Keyed retries can recommend deleting a renamed or successfully restarted session

Reviewed commit: 5e205d6e7f36279112bf3c00f8369996956f95ec

A later retry can tell the user to delete a session by its old title even after cleanup succeeded or that session is
back in use.

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `create-2/l3` at `crates/farhelm-supervisor/src/service/core.rs:17136`.

service/core.rs:17135–17141 adds a present-tense deletion instruction qualified only by list membership, with a
truncated title. Lines 17183–17198 persist it, 11217–11219 and 17425–17427 replay it verbatim.
service/core/tests/failed_creates.rs exercises rename, Stop and Restart of a kept row. R-9XRNS and R-ZEPEX require
replay, so phrase the durable message as historical and condition advice on finding the same still-failed attempt that
has not since been cleaned up or restarted. Check by tracing a keyed failure through rename and retry.

Suggested bucket: other, misleading diagnostic. No automatic deletion or bypass of consent.

Confidence: confirmed source behavior

Possible cover: R-9XRNS mandates replay, not the misleading advice

Proposed drop: none
