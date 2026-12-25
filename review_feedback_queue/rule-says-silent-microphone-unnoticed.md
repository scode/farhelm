# A rule says that a microphone gone silent is never noticed, but the app notices after five seconds

Reviewed commit: 3c543c9d8cf879efc7266a0c6cee6e260714ee6d

## TLDR

No user-visible problem was found. If a microphone stops sending audio while you dictate, the Mac app says so after five
seconds. The written rule says that this can go unnoticed and accepts that a sandbox then stays awake, and billing,
without limit. Someone who trusts the rule could drop the check, or plan around a gap that isn't there.

## Details

Bucket: `other`. Only the rule's text is out of date.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; not reproduced, and not run on a Mac.

Coverage check when recorded: not covered.

- `slow-microphone-refused-after-five-seconds.md` is about the same check before the first audio arrives. Its plan,
  `plans/queue/rules-hosts-and-app.md` (PR 11), changes R-2P4J5, R-22S1P and related rules, not R-AM9XZ.
- `plans/queue/keep-dictated-speech.md` changes other sentences of R-AM9XZ. It repeats the outdated claim as a
  constraint (`:178`) and puts detecting such a microphone out of scope (`:318`).
- `voice-send-waits-forever-for-microphone.md` (in `TRIAGE_OUTCOMES_ARCHIVE.md`) is about the wait after Send, which
  this check doesn't reach. It quotes the outdated sentence as possible cover.
- No TODO.md or BUGS.md entry covers it.

Location: `CONTRACT/environments-sandbox-sessions.md:505` (R-AM9XZ, detail)

The rule: "If the stream then stops delivering buffers without reporting an error, the sandbox can stay awake and
billing indefinitely until the recording ends or the window disconnects (accepted)."

The recording loop in `crates/farhelm-desktop/src/voice.rs` restarts a timer whenever the number of recorded samples
grows (`:728-732`). After five seconds without growth it fails with "The microphone stopped delivering audio. Reconnect
it or choose another input." (`:751-755`). This runs for the whole recording. `Controller::failed`
(`crates/gui/farhelm-gui/src/voice/controller.rs:748`) then ends the recording, which releases the sandbox. If audio
from before a microphone switch is waiting, it pauses instead, for at most ten minutes (`:755`).

The app looks right. The check came with the Mac recorder (#5836); the sentence was added later the same day (#5870).

Fix: replace the sentence with what happens, and correct the constraint in `plans/queue/keep-dictated-speech.md` if that
plan has not landed. The history entry of 2026-12-21 that records the acceptance stays; add a new one. No code change.

Confidence: confirmed from source that the code and the rule differ.

Possible cover: none found.
