## What this was about

When a chat lost its connection, Farhelm could drop a message, return one the agent might already have read, or lose the
warning on Restart. Two messages with the same text could have different files and different outcomes. The host now
records what happened to each message by ID. The app keeps its copy until it can account for that send. It never resends
one on reconnect.

## Things you should know

- Press Up to recall the text of messages the agent missed or may have missed, including after Restart or reopening the
  app. Check the conversation before resending anything marked uncertain. Add files again. A files-only message gets a
  warning with a count and has no text to recall. Up restores text alone. After Restart, the host may still have the
  recording path, but it saves no extra copy of the audio for recovery. Attach the file again if available or record it
  again if it is gone. Escape can return a waiting prompt with its files and recordings directly to an empty editor. If
  a draft is in the way, the returned prompt goes into history as text alone.
- The host keeps up to 128 undelivered messages per session, within 1 MiB encoded. A warning tells you when the oldest
  go. A message whose original row is already gone or whose text cannot fit can have a warning without recoverable text.
  With 64 sent messages still unread, the host refuses further sends.
- A successful `/clear` removes the old conversation's undelivered messages. While the agent opens a conversation, the
  app holds new messages, even if an earlier settings change finishes in the meantime. If the clear fails, they come
  back. Restart can now proceed while a clear holds messages, subject to the usual check for a working agent.
- Drafts and messages the host never saved survive switching sessions in the same window. Closing the app or resetting
  the window's connection to the helm can lose that local copy. Up still reaches local drafts before later sent
  messages, now even after switching away and back.
- An orderly supervisor stop tries to save outstanding input within the stop deadline. A crash or a host that never
  answers can still lose unsaved input. If the agent host disappears, its running supervisor can carry the messages into
  Restart. Rebooting the machine can lose them.
- Output already in transit can count as evidence that the agent read a message. Reloading a conversation without
  message IDs can show a possibly delivered message twice. The update treats writes already completed under older
  versions as read.

## Open questions and possible follow-ups

The old names for guessing delivery from timing and order are gone from the send path. The original reproduction
involving a missing take-back before a clear was already prevented by the busy check. The new record also covers another
viewer opening the conversation. Review caught a race with settings changes and a missing file count when a long reply
pushes an unanswered message out of history. Both are fixed. I recommend continuing with the queued slash-menu plan
alone next. It owns the meaning of a recalled command and the target of cutting the menu rule to a quarter of its
length. This work did neither. Wait for the Codex work before planning background clear, since that determines what can
be reused and whether preparing a second conversation can change the active one's settings.

The chat and Restart guides need a separate refresh. Code plans leave the published guides to that flow.

## Pull requests

- [#6763](https://github.com/scode/farhelm/pull/6763/changes) takes the new viewer's snapshot at takeover.
- [#6766](https://github.com/scode/farhelm/pull/6766/changes) keeps draft history across session switches.
- [#6769](https://github.com/scode/farhelm/pull/6769/changes) records which messages the agent read.
- [#6770](https://github.com/scode/farhelm/pull/6770/changes) lets Escape take back a message still on its way.
- [#6771](https://github.com/scode/farhelm/pull/6771/changes) settles the app's copy by message ID.
- [#6773](https://github.com/scode/farhelm/pull/6773/changes) brings back messages an agent missed.

## Checks run, reused and skipped

- Ran recorded `cargo nextest run --locked` selections on Linux with four slots and no retries. The takeover test failed
  on the old snapshot (`bf8a61e6-a44a-444f-b953-d90cc06ad97d`) and passed after the fix
  (`e9dd492f-3c00-4883-ae75-5a55789be51e`). A deliberate change from uncertain to undelivered failed the generated test
  on seed 2 (`e5e00e0a-12ea-4d61-ace4-62c8939479d3`). The unmodified test passed
  (`f13ad1f3-cc8d-4f1c-8ef5-ac5589e649f0`). No mutation remains.
- The combined library and end-to-end run at `90446fa1` covered the supervisor, protocol, helm client, GUI and Farhelm
  executable (run `22bf6b29-abf7-4e7c-9243-2009097c65a0`). Of 1,990 tests, 1,988 passed. Two Restart tests looked for
  warnings in the history prepared for a future Restart. They now inspect a new viewer's snapshot. Both passed along
  with replay and split recovery in `ab358bb5-cc66-44c5-a39c-df9a179280b7`.
- Reused the end-to-end results at `90446fa1` for takeover and restarting a session with waiting messages. Later changes
  affect warnings, file counts and when the app holds a send during a clear. Those have separate tests. The worker
  lacked zsh, so the login protocol test skipped that shell. The change leaves shell startup alone.
- At `cf2ec99a`, all 1,954 selected library tests passed (`4d88fc17-2a1b-4b2f-ae00-48dfb933f83f`), including recovery
  after a long reply and the race between a settings change and a clear. The additional upgrade test passed at
  `f26c74dc` (`b0b30fe7-7749-47ac-bd6f-89bcd0805f57`). It removes the message from an older session's saved transcript
  and verifies the file count survives two restores.
- Ran `cargo fmt --all -- --check`, the test-delay checker, instruction and spec checks, and changelog format checks. No
  errors. Existing citation warnings remain.
- Skipped the full workspace battery and live vendor tests. The selected tests exercise the relevant boundaries,
  including stopping and restarting a real host with a scripted agent.
- Reused `cargo clippy --locked --all-targets -- -D warnings` at `f26c74dc` for the supervisor, GUI, protocol, helm
  client and Farhelm executable. Only notice wording and its string expectations changed afterwards. Cargo warned about
  existing duplicate homepage and repository URLs.
- After the wording changes, 1,953 of 1,955 selected tests passed at `8fa54579`
  (`e68a6707-3fab-47f2-9f64-b9db64b5090d`). Two Guarded session tests expected the old warnings without periods. Both
  passed after updating the expected strings at `b6ec9387` (`c03a914a-e6fc-410e-94d6-f250aca70dd3`).

## Review gate

Each draft received a separate Opus High code review. I addressed the findings, including how to distinguish output from
an earlier turn and how to preserve warnings when a restart reads an old session. Some code reviewers read only part of
the specs. The separate spec reviews covered all assigned rules. The whole stack was reviewed, then verified by a
two-part delta review at `b04c5b41` after fixing the settings race and counts for files missing from history. I added
the suggested upgrade test. The Gemini 4 Neon High wording review raised nine points. I addressed all nine, including
clearer warnings about possible delivery and how many files to attach again. I checked the final text and test changes
locally against the reviewed rules.
