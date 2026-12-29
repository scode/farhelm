# Voice recording upload finishing after its draft moved into prompt history: should Farhelm keep the local copy until it reaches an active prompt box?

- Outcome: confident
- Reserved: yes, Farhelm currently deletes the local saved recording before it reaches an active prompt box, risking
  permanent loss of spoken audio
- Asked by: triage of trailing-recording-delivered-history-loses-local.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-28

## The question

In a built-in chat session, if you dictate a voice prompt, click Send to upload it, and while the upload is still in
flight you press Up to recall an earlier prompt and edit it (or clear it with Ctrl+C), Farhelm moves your previous
unfinished draft into prompt history. When the audio upload finishes, Farhelm attaches the uploaded audio only to that
hidden prompt-history entry—showing nothing in the active prompt box—and immediately deletes the local saved recording
and removes it from the saved-recording bar. Because prompt history is temporary and never triggers Quit or Replace
warnings, quitting Farhelm silently forgets the in-app path to the recording (leaving the audio only on the host), and
replacing an ended session deletes the host's files too, permanently destroying both copies with no warning.

The choices were:

- keep the local recording in the saved-recording bar until it reaches an active prompt box (or the user clicks
  Discard), reusing the already-uploaded host file when the user later clicks Send on the bar;
- document in Farhelm's written rules that landing in a prompt-history entry counts as delivered;
- drop without changing code or rules.

## As the user

I dictate a detailed explanation and click Send. While the audio uploads, I press Up to check an earlier prompt, tweak
it, and send or clear it. The uploading bar vanishes, so I assume my recording either went through or is safe. Later,
with an empty prompt box, I quit Farhelm or replace the ended session and get no warning. My spoken prompt is gone from
the app, or permanently destroyed on both my machine and the host. Spoken thoughts are hard to recreate; I expect the
saved recording to stay visible until it actually lands in my active draft or I click Discard.

## Decision

Keep the local recording in the saved-recording bar whenever its upload finishes after its draft moved into hidden
prompt history, instead of silently attaching it to history and deleting the local copy. Reuse the already-uploaded host
file when the user later clicks Send on the bar into an active prompt box, and delete the local copy only once it lands
in an active prompt box or the user clicks Discard.

What the user would still run into:

- If the user edited the earlier prompt because they meant to abandon the dictated one, the recording stays in the
  saved-recording bar until they click Discard. This is necessary to avoid silently throwing away spoken audio.
- If the user presses Up to recall the displaced text typed before dictating, the audio is not automatically attached
  inside that history entry, and if they only glanced at history while the upload finished they still click Send on the
  bar afterward. This is avoidable by syncing prompt-history entries with the saved-recording bar, and small because the
  bar sits right above the input while syncing history adds fragile coupling.
- If the original session is replaced before the user recovers the recording, the old session's host copy is deleted, so
  sending the saved recording to another session uploads the local copy again. This is necessary because replacing a
  session deletes its host files.
- Once a recording has already landed in a visible active prompt box, later moving that draft into prompt history and
  quitting follows normal prompt-history rules. This is avoidable by warning about prompt history on Quit, and small
  because the user saw the recording arrive and set it aside themselves.

Treating hidden history attachment as delivery or dropping the finding was turned down because ordinary keyboard use
during an upload can silently lose spoken audio across Quit or Replace. Keeping the recording in the saved-recording bar
was preferred over making prompt history durable or adding Quit warnings for history, because prompt history is
intentionally temporary and the saved-recording bar already provides cross-Quit and Replace safety.

## Why

Browsing and editing an earlier prompt while audio uploads is ordinary use and does not mean the user wants to discard
their recording. Treating a hidden history entry as delivered clashes with the maintainer's 2026-12-24 ruling that only
Escape, Cancel, or Discard should throw dictated speech away, especially now that `R-WP6AH` (#7151) excludes prompt
history from Quit and skipped-Replace warnings.

The fix is compact (~40–70 lines) and reuses existing machinery: in `direct_agent/view.rs`, instead of calling
`recordings::delivered` when the upload finishes on a displaced history draft (`uploaded.history.is_some()` and not
shown), keep the recording via `recordings::not_sent` in `voice/recordings.rs`. That preserves the local copy across
Quit and Replace, retains its `HostCopy` so a later Send avoids re-uploading unchanged audio to the same session, and
avoids attaching the audio in both history and the bar (which could send it twice).

## Where the members differed

All three chose Option A in the first round, so there was no debate. Member A went slightly beyond the listed option by
also keeping the recording in the bar when an upload finishes while the user is merely browsing prompt history (before
editing), and B similarly noted that browsing past a recalled entry should not retire the recovery copy. The best
argument against changing it is that the current behavior—following the displaced draft into history and dropping the
local copy (`a_late_recording_follows_the_displaced_draft`)—was deliberately built and tested, so fixing this changes a
written rule and an existing test.

## Members' answers

### A, first answer

#### As the user

I dictate a long prompt and press Send. While it uploads, I press Up, find an earlier prompt and start editing it. The
"uploading" bar disappears, so I assume my recording was sent. It wasn't: it's attached to an entry in prompt history,
and nothing says so. If I quit or replace the session, I've lost several minutes of thinking aloud without a warning.
I'd want it to stay in the bar, marked as not sent.

#### Decision

Keep the recording in its bar, marked as not sent, unless the prompt it belongs to is on screen when the upload
finishes. I can then press Send or Discard. It is never attached only to a prompt I can't see.

#### Why

The maintainer agreed that recordings stay until delivered or discarded, and that only Escape, Cancel or Discard throws
them away. Being filed out of sight is not delivery to me.

Farhelm already does this when I switch sessions during an upload: the recording waits in its bar, and a new Send reuses
the uploaded file. Pressing Up should work the same way. Don't also attach it to history, or it could be sent twice.

This also covers an upload that finishes while I'm still browsing history, before I edit. Otherwise the same loss
happens in a slightly different order. It changes a written rule and an existing test.

#### What the user would still run into

- If I only glance at history during an upload, I have to press Send on the bar afterwards. This is avoidable by
  attaching it when I return to the draft. It is small, since the bar is visible.
- Once a recording has been attached to a prompt I could see, moving that prompt into history and quitting still loses
  track of it. This is avoidable by warning about history. It is small, because I saw it arrive and set it aside myself.

#### Doubts

The current behavior was built and tested on purpose. My version goes slightly beyond the listed option by including
browsing.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

I dictate a detailed explanation, press Send and look up an earlier prompt while the recording uploads. I edit that
earlier prompt and eventually clear the box. The recording has disappeared from the bar, but I haven't seen it in the
conversation or in my draft.

If I quit and come back, I'd expect to find the recording somewhere. I wouldn't know to search the session's files for
it. Replacing an ended session shouldn't destroy my only remaining copy.

#### Decision

Keep the recording available locally until it reaches the active draft, is submitted or I explicitly discard it. Keep it
associated with its original prompt, and let me recover it without uploading unchanged audio to the same session twice.

#### Why

Looking through history and editing another message are ordinary things to do during an upload. Neither expresses an
intention to discard speech.

The existing test establishes that Up can recover the recording before Quit. It also establishes that Farhelm has
already released its local copy. History alone gets no exit protection, and Replace removes the host's attachments.

Farhelm already saves recordings independently, remembers successful uploads and offers recordings from deleted sessions
to another session. Use those capabilities. Keep ordinary prompt history temporary. Merely browsing past a recalled
entry shouldn't retire the recovery copy if stepping away would leave it only in history again.

#### What the user would still run into

A recording recovered after its original session was replaced needs another upload to the new session. The old session's
attachment is gone. Once deliberately taken into the active draft, the usual draft and attachment lifetime rules apply.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

### C, first answer

#### As the user

In a built-in chat session, I dictate a voice prompt and click Send. While the audio is still uploading, I press Up to
grab an earlier message, tweak it, and send it (or press Ctrl+C to clear it). When the voice upload finishes, nothing
appears in my prompt box and the saved-recording bar vanishes—Farhelm tucked the audio into prompt history and deleted
my local copy. Later, with an empty prompt box, I quit Farhelm (no warning) or replace the ended session (no warning).
My spoken prompt is now unreachable in Farhelm, or permanently destroyed on both my computer and the host. Spoken
thoughts are hard to recreate; I expect Farhelm to keep my saved recording visible until it actually lands in my active
draft or I click Discard.

#### Decision

Keep the local recording copy in the saved-recording bar whenever its upload finishes after its draft was moved into
hidden prompt history, instead of attaching it silently to history and deleting the local copy. Reuse the
already-uploaded host file when the user later clicks Send from the bar into an active prompt box, and delete the local
copy only once it lands in an active draft or the user clicks Discard.

#### Why

This is ordinary keyboard use during a multi-second audio upload, and it can permanently lose dictated speech with no
warning on Replace or lose the in-app path on Quit. The current behavior (`direct_agent/view.rs` calling
`recordings::delivered` even when `uploaded.history.is_some()` and `!shown`) contradicts the rule that only Escape,
Cancel, or Discard discards dictated speech and clashes with `R-WP6AH` excluding prompt history from Quit and Replace
warnings.

The fix (~40–70 lines) reuses machinery `voice/recordings.rs` already has: `recordings::not_sent` keeps the recording on
disk across Quit and Replace while preserving its `HostCopy` so a later Send reuses the uploaded file without
re-uploading. Keeping it only in the bar (not also hidden in history) avoids duplicate attachments.

#### What the user would still run into

- If I edited the earlier prompt because I meant to abandon the dictated one, the saved-recording bar stays until I
  click Discard. Necessary to avoid silently discarding spoken audio.
- If I press Up to recall the displaced text I typed before dictating, the audio isn't pre-attached inside that history
  entry; I click Send on the visible bar to attach it. Avoidable by syncing history entries with the bar, which would
  add fragile coupling; small, because the bar is right above the input.

#### Doubts

None.

Option: A Confidence: confident Limits: small

## Maintainer review

The maintainer agreed on 2026-12-28: "Just barely because of the simplicity of the fix. Otherwise, I would have dropped
it." In triage they chose "Keep the local recording in the saved-recording bar until it reaches an active prompt box".
Member A's and B's suggestion to also keep the recording in the bar when an upload finishes while merely browsing prompt
history (before editing or clearing) was not separately specified in the chosen triage option.
