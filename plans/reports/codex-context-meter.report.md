### What this was about

Codex (Farhelm) sessions had no context meter. The maintainer approved using the last model call as a display estimate,
including instructions. The desktop now shows the percentage beside the prompt and exact counts on hover. A call using
42,000 of 100,000 tokens shows 42%.

### Things you should know

The percentage uses the whole reported window. It can lag while you type or while a turn runs. Codex sometimes reports
only an increment when filling a window. Farhelm hides the meter if the breakdown can't establish a normal call. The
estimate never drives model choice, permissions or dispatch.

A reading can survive idle time, a permission wait, reconnecting and a supervisor update. A fresh run or conversation
starts without one. If output goes missing or a goal starts before resume finishes, Farhelm can miss a temporary model
change. A report of the conversation defaults can't settle that. The meter can stay blank until Codex identifies the
turn's model or starts a new turn and supplies a usable reading. On the first update from an older version, Farhelm may
have to wait even if the loss happened on a previous turn. Older sessions didn't record which turn missed a model
change. When space is tight, saving history takes priority over saving the reading.

### Open questions and possible follow-ups

I recommend stopping here for this part of the direct-agent experience. Ordinary calls supplied the expected reading in
scripted sessions. Tests also showed that updates can keep it without another call. The remaining gaps follow from
missing evidence. Filling them locally would require guessing which model ran or estimating tokens, both outside the
approved approach.

### PRs

- [#7128](https://github.com/scode/farhelm/pull/7128/changes) shows Codex context usage and keeps it across supervisor
  updates.

### Checks run, reused and skipped

On Linux with systemd, the recorded nextest runs used four slots and no retries.

- `cargo nextest run --locked -p farhelm-supervisor --lib` with the ignored checkpoint writer selected generated the new
  fixtures (42904526-90dd-4cf0-8883-37885c476d3d). The focused Codex, checkpoint, host adoption and service selection at
  735c8cf913a02a5f9c3d9ba9357d225698d8c05b passed all 438 tests (db5107cb-d5af-4f7a-8fec-9cccbea131b6). The first run
  (8fc2807b-6e8e-4314-9653-26ea1af838d9) exposed an incomplete settings sample. The corrected recovery test passed alone
  (38311615-a34d-4e25-961d-f5f55f819f68).
- Reused the Antigravity adoption and service results above because later repairs affect only Codex model attribution.
  Reran the supervisor selection with
  `-E 'test(direct_agent::codex::) | test(direct_agent::checkpoint::) | test(direct_agent::runtime::tests::codex::)'`
  after each repair. All 246 passed (dab41535-39be-4986-8814-bfc808d5d33c), then all 247 including the older-session
  regression (7c176018-ad99-411c-8643-7a5939c550d2).
- Reused `cargo nextest run --locked -p farhelm-gui --lib -E 'test(direct_agent::tests::strip::)'` at
  94743b895c60c005c0f05638934099a61a5d6c8e. All 22 passed (c7805757-21ce-4b63-966a-3789c838b6d9). Only supervisor files
  changed afterward. Fractional width rounding failed the first comparison (a1fe5f69-25bb-48f4-835d-572452c7e1d6).
  Checking the visible edges passed alone (ee226863-7e54-4a18-9500-75a9b621173c).
- Checked the Codex 0.180.0 schema and upstream accounting. Formatting, changelog, diff and spec checks passed. The base
  revision's test delay checker stopped at 64 MiB. Main's checker at b49d322d90ec4eb0f3448ddf73d09c7f51d778c1 raises
  that limit to 128 MiB and found no unexplained delays.
- Skipped live vendor turns and the full suite. Deterministic streams let us exercise lost output and synthetic counts
  directly. Codex supplies new readings to the existing desktop context meter through the same messages Antigravity
  uses.

### Review

Independent code review caught the missed temporary model change and missing coverage for closing sessions. Both are
addressed. The full spec review found two cases involving goals during an update or a delayed reply, and a missing
summary of the saved model evidence. Corrected those and the older-session case found in follow-up. Reviewed, then
verified via delta review. Skipped wording review because no in-app text changed.
