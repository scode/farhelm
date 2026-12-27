# Follow-ups after screen-reader announcement improvements

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of screen-readers-hear-changes
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent work made Farhelm automatically announce window notices, app-wide connection-state screens, Mac dictation
listening and error states, permission-escalation warnings, refused and slow launches, failed file attachments, and
failed answers to Farhelm's own dialogs to screen readers (without reading out ticking clocks). It also made question
details, host setup and uninstall steps, bulk-action session rows, per-session reconnect cards, loading lines, Settings
hints, and warnings about what happens on a host when an update is required readable when navigated to; stopped the
permission warning from moving focus; and kept the **Sign in** button unavailable, with an explanation of why, while a
session is launching or a host action is running. As the upcoming release notes state, these screen-reader improvements
were verified with automated checks rather than a live screen reader. Four follow-up questions came out of reviewing
these changes:

1. **Microphone failure goes unnoticed and unspoken when an older kept recording is already waiting:** When you start a
   second Mac dictation in a session that already has an unsent kept recording waiting, the listening indicator takes
   over the recording bar (temporarily moving the older recording to a window notice). If the microphone fails during
   the new recording, both recordings are kept safely—but the listening indicator disappears and the older recording's
   bar simply returns (now reading "1 of 2 recordings"). Nothing on screen says the microphone failed and a screen
   reader announces nothing at all, so someone who cannot see the screen may keep talking into a dead microphone, even
   though the upcoming release notes promise that microphone errors are read out as they happen. Should Farhelm leave
   this behavior as it is and note the exception, or show and politely announce (waiting until the screen reader
   finishes its current sentence rather than cutting it off) the microphone failure whenever a newer recording stops
   behind an older kept recording?
2. **Refused files beside the prompt and other failure messages remain silent to screen readers:** When you drop or
   attach a file in a built-in agent session and it is refused beside the prompt (rather than in the separate attachment
   strip), or when an answer on an approval card is refused, the refusal text appears on screen and can be read if you
   navigate to it, but screen readers do not announce it automatically. Several other failure messages and status lines
   across the app behave the same way. Should Farhelm leave them readable on demand for now and handle individual
   messages only as specific issues come up, announce only those two clearest failure cases, leave them readable on
   demand for good, or announce failed and refused user actions everywhere in Farhelm while keeping passive status lines
   readable on demand?
3. **Mid-recording microphone error text and mixed right-to-left wording:** When a microphone fails while recording, it
   was raised that operating-system error wording might be joined directly onto Farhelm's English status sentence
   without marking text direction, which could reorder mixed right-to-left and left-to-right text on screen
   (left-to-right text is unaffected, and microphone names when listing and choosing devices are already kept
   separated). Should Farhelm leave mid-recording microphone error messages as they are, or add text-direction isolation
   for operating-system error wording in mid-recording microphone errors?
4. **Anything else needed after these screen-reader changes:** Beyond items 1–3, does anything else in these changes
   need a fix or decision?

## As the user

1. I dictated a prompt earlier in a session and left it unsent. Later, while that recording's bar is still waiting, I
   press my dictation shortcut to dictate something new in the same session. Farhelm tells me it is listening, so I
   start speaking, and halfway through my headset disconnects—or after I press **Send**, my Mac gets stuck trying to
   stop the microphone (or sending the new recording fails). Both recordings are kept, but the listening indicator
   vanishes and the older recording's bar reappears with "1 of 2 recordings." Nothing on screen tells me the microphone
   failed, and my screen reader stays completely silent. If I cannot see the screen, I keep talking into a dead
   microphone; even looking at the screen, I have no idea why recording stopped or that the **Send** bar in front of me
   holds the older recording instead of what I just said.
2. I use a screen reader in Farhelm. I drop too many files onto the prompt in a built-in agent session, press Enter on a
   prompt or command while disconnected from the agent, click **Always allow** on an approval card whose request already
   expired (potentially saving the permission for future commands even though this command did not run), or try to save
   a setting that fails. The failure message appears on screen, and I could read it if I knew to navigate to it, but my
   screen reader says nothing—leaving me waiting for a reply that never arrives or assuming my action worked. At the
   same time, I do not want routine background status lines like loading messages or counts interrupting my screen
   reader while I work.
3. I use a Mac configured in Arabic or Hebrew and my microphone disconnects or stops delivering audio while I am
   dictating. What I see on screen is a plain English sentence from Farhelm—at most ending with a numeric macOS error
   code—with no Arabic or Hebrew operating-system wording or microphone name mixed in, so nothing scrambles on screen.
   Only in the rare event that my Mac is so short on resources that Farhelm cannot even begin recording could localized
   macOS error wording appear beside Farhelm's English sentence.
4. Even after these screen-reader improvements, three moments still catch a screen-reader user out. First, I am typing
   to an agent on a remote machine when the connection drops; a reconnecting or offline card covers the terminal and my
   keystrokes stop arriving, yet nothing is spoken, so I keep typing into a dead session and never hear when I can type
   again. Second, a previous dictation failed, so I reconnect my microphone and start a new dictation; while the new
   dictation takes over the recording bar, the older failed recording temporarily moves to a window notice, causing
   Farhelm to read out the old failure right over "Listening — speak now" and leaving me unsure whether my new recording
   just failed. Third, Farhelm keeps a recording after an interruption, but fails to save it to disk; I hear why
   recording stopped, not the warning that quitting will lose the recording, so I could quit expecting my words to
   survive and lose them.

## Decision

1. **Microphone failure while dictating behind an older kept recording — confident:** Show and politely announce the
   microphone failure whenever a newer recording stops because of a microphone problem while an older kept recording is
   already shown in the recording bar, and handle a newer recording that fails when you press **Send** behind an older
   one the same way. Keep the older recording's **Send** and **Discard** controls in place and show a brief spoken error
   note clearly tied to the newer recording. Leaving the silence as it is and merely noting an exception in the release
   notes was turned down because going silent when a live microphone dies leaves a user talking into a dead microphone
   and contradicts the release notes' promise that microphone errors are read out as they happen. Surfacing the newly
   failed recording first (so **Send** acts immediately on what you just said) and letting users pick freely among
   several waiting recordings in one session were turned down to preserve Farhelm's oldest-first order without adding
   extra controls for an uncommon multi-recording situation.
   - _Limits:_ Speech the microphone never captured cannot be recovered, detecting a dead microphone can take a few
     seconds, and a polite announcement waits for the screen reader to finish speaking (all necessary). Because the
     older recording keeps the bar's **Send** and **Discard** controls, you still work through waiting recordings
     oldest-first rather than acting on the newest one immediately (avoidable by surfacing the newly failed recording
     first or letting you switch between waiting recordings, and small in user impact because having several unfinished
     recordings in one session is uncommon and the error note makes clear which recording failed). Another
     non-microphone interruption in the same session while an older recording is shown (such as a built-in agent exiting
     mid-dictation) would leave the newer recording's stop itself unannounced on the bar unless handled the same way
     (avoidable by using the same error note for any unexpected stop on a newer recording, and small in user impact
     because switching sessions, disconnecting, or an ending terminal already triggers an announced window notice, and
     an ending built-in agent is announced under item 2). Live screen readers (VoiceOver and Orca) have not been tried
     against these changes beyond automated checks (avoidable by testing with live screen readers, and small in risk
     given the automated coverage and the release notes' caveat).
2. **Refused files beside the prompt and other silent failure messages — confident:** Politely announce failed or
   refused user actions once to screen readers wherever Farhelm reports them, while keeping passive background status
   and progress lines readable on demand without speaking them. Cover every action-failure surface across Farhelm—
   including refused files, refused prompts, refused commands, and failed answers to an agent's questions beside the
   prompt in a built-in agent session; refused and late approval answers (including the separate warning when **Always
   allow** saved a permission after a request had already expired); inline failure messages across Settings, Hosts,
   Templates, and Feedback; and the notice that replaces the prompt when an agent ends (so a screen-reader user knows
   why they can no longer send prompts)—making sure screen refreshes do not repeat an old failure. Leaving these silent
   for now or for good was turned down because an unspoken refusal leaves a screen-reader user assuming their action
   succeeded or waiting indefinitely. Limiting the fix to only refused files beside the prompt and refused approval
   answers was also turned down because a refused prompt sits right beside a refused file, a late approval answer can
   silently change future permissions, and the remaining failure messages leave users in the same silence. Announcing
   passive status lines, progress ticks, or routine success confirmations ("saved") was turned down because constant
   narration competes with reading the agent's response.
   - _Limits:_ Passive status and progress lines stay readable on demand rather than announced so they do not interrupt
     speech (necessary; adding a setting for continuous narration is avoidable and small, as it adds complexity few
     users want). Success confirmations such as "saved" may remain silent (avoidable by announcing successes too, and
     small in user impact because silence consistently means the action worked). Some failures may be spoken again if
     you leave and return to a session (avoidable by remembering what was already spoken across visits, and small in
     user impact because the message is still true). Exact speech ordering and unexpected extra announcements when
     reopening panels remain unverified on live VoiceOver and Orca (avoidable and small in risk). Incoming agent
     requests and static warnings already sitting on approval cards are outside this decision because they are not
     failures of an action you just took.
3. **Mid-recording microphone error text and mixed right-to-left wording — confident:** Leave existing mid-recording
   microphone error messages as they are and do no further work on them. If a future change ever inserts localized
   operating-system wording or a microphone name into a mid-recording error, keep that external wording isolated from
   Farhelm's own sentence. Adding text-direction isolation around the current mid-recording message was turned down
   because every ordinary mid-recording microphone error today is Farhelm's own English sentence with at most a numeric
   macOS error code, so wrapping the whole sentence would mark Farhelm's own English text as foreign and protect against
   nothing.
   - _Limits:_ In the rare case where Farhelm cannot even start recording on a resource-starved Mac and macOS supplies
     localized right-to-left wording for that system error, punctuation or word order could look awkward alongside
     Farhelm's English recovery sentence. This limit is avoidable (by keeping that system text separate from Farhelm's
     sentence or showing a numeric error code there too) and small in user impact because it requires both a
     startup-resource failure and right-to-left system text, while the recovery instruction remains readable.
4. **Anything else needed after these screen-reader changes — confident:** Fix three remaining screen-reader gaps
   alongside items 1 and 2, and leave the rest of these recent changes alone:
   1. Announce once when an open remote session drops offline or starts reconnecting (treating a switch between
      reconnecting and offline as one interruption), and announce once when the session can accept input again, without
      ever reading out retry attempts in between.
   2. Stop starting a new dictation from re-announcing an older failed recording's notice when that older recording
      temporarily moves from the recording bar to a window notice; keep the window notice visible and readable on
      demand.
   3. Politely announce whenever a kept recording cannot be saved to disk and would be lost if Farhelm quits, whether
      that disk failure is known immediately or happens only later, even if another recording is already shown in the
      recording bar.

   Leaving these three gaps alone was turned down because a silent remote drop leaves a user typing into a dead session,
   re-announcing an old dictation failure over "Listening — speak now" is a new annoyance introduced by these changes,
   and a silent disk-save failure risks losing spoken words on quit. Announcing every reconnect retry attempt was turned
   down because repeated retries would interrupt speech, and automatically replaying keystrokes typed during a drop was
   turned down because delayed input could send unintended commands. Everything else in these changes works as intended
   with no remaining user-visible problems, and requiring manual testing with a live screen reader is not worth the cost
   given the automated checks and the release notes' caveat.
   - _Limits:_ On an unstable remote connection, each separate drop and recovery is still spoken once (necessary,
     because each drop really stops typing; waiting a short beat before speaking very brief drops is an avoidable, small
     refinement if short blips prove chatty). A connection can fail before Farhelm detects it and a screen reader takes
     time to speak, so some typing may still be missed (necessary). If disk storage fails and Farhelm crashes before the
     recording can be sent, an announcement cannot preserve the audio (necessary). Finally, exact speech timing and
     ordering between consecutive announcements on live VoiceOver and Orca remain unverified beyond automated checks
     (avoidable and small in risk).

## Why

1. **Microphone failure behind an older kept recording:** Going silent when a live microphone dies breaks Farhelm's rule
   against silent failures and contradicts `releasing/changelog.d/notices-read-aloud.md`, which promises microphone
   errors are read out as they happen. It is also a sighted-user bug: `controller.rs::never_closed` routes through
   `failed()` into `recordings::keep()`, so someone looking at the screen also misses the warning that macOS may still
   hold the microphone open. In `crates/gui/farhelm-gui/src/voice/recordings.rs` and `voice/overlay.rs`,
   `dictating_again` clears `news` on older recordings and `kept()` returns only the oldest waiting recording, while
   `voice/notice.rs` suppresses window notices whenever that session's bar is visible—causing the new error to vanish
   behind the older bar. Because Farhelm already tracks which recording failed and why, surfacing a brief polite live
   error note on the kept bar (keeping oldest-first controls intact, as B and C favor, or preferring the newly failed
   recording as A suggested) is cheap, and should also cover a newer recording whose **Send** fails behind an older one.
2. **Silent refusals and inline failure alerts:** What matters to a screen-reader user is whether a message changes
   their understanding of an action they just took, not which widget drew it. Fixing only the two cases in Option B
   would leave a refused prompt silent right next to an announced refused file inside the same
   `direct_agent/view.rs::prompt_warnings()` helper, leave `Notice::LateAnswer` (where the helm can save an **Always
   allow** permission before discovering the request expired) as the sole silent notice from the notice center, leave
   the session-ended line that replaces the prompt silent despite comments claiming it is announced, and miss
   `direct_agent/view/question_dock.rs` and the shared `settings/choices.rs` failure helpers (`failure_line`,
   `host_failure_line`, `failure_sentence`). Across roughly 30 sites the root cause is the same: elements ported with
   `Role::Alert` (such as `approvals/card.rs`, whose comment notes the old web UI announced it with `role="alert"`) or
   plain warning `HostSentence`s do not announce in GPUI without `announced(Live::Polite)`. Fixing action refusals and
   failures together—building on open queue items `results-and-refusals-never-announced.md` and
   `stop-restart-failures-not-announced.md`—matches the maintainer's earlier rulings (`2026-12-24-no-silent-failures.md`
   and `2026-12-24-keyboard-and-screen-readers.md`), while auditing each site for redraw repeats and keeping passive
   `Role::Status` lines silent.
3. **Mid-recording microphone error text direction:** Checking `crates/farhelm-desktop/src/voice.rs` and
   `crates/gui/farhelm-gui/src/voice/controller.rs` showed the brief's premise does not match today's recorder.
   CoreAudio, AudioToolbox, AVFoundation, timeout, and stuck-close errors are all formatted by Farhelm itself in English
   with at most an integer `OSStatus` code; no microphone name ever enters `Stopped::Microphone(reason)` or
   `Phase::Error(reason)`. Unlike `picker_error` (which carries hardware device names and remote helm refusal strings),
   wrapping `files.rs:128` with `HostText` would mark Farhelm's own English words as foreign and would not separate an
   embedded OS string anyway. The only `std::io::Error` text comes from failing to spawn the recording worker thread,
   which is rare and would need separation where the sentence is built if ever localized to right-to-left text. A
   standalone follow-up for a defect that cannot occur today is not worth the cost.
4. **Remote session disconnects, re-announced old dictation notices, and unsaved-recording warnings:** All three gaps
   affect what a screen-reader user should do right away and fold cleanly into the Q1 voice and Q2 alert follow-ups
   without needing separate plans:
   - _Remote host disconnect and recovery:_ Neither `crates/gui/farhelm-gui/src/session_pane/unavailable.rs` nor
     `terminal/chrome.rs::reconnect_card` sets `Live` (window notices cover only Farhelm's own helm connection, not a
     remote host). The earlier triage decision kept retries quiet on the mistaken assumption that "You hear the card's
     heading." Because the heading text is stable across attempts, announcing once on loss (treating reconnecting and
     offline transitions as one interruption) and once on recovery prevents silent input loss without retry chatter.
   - _Old dictation failure re-announced on a new dictation:_ The landed plan cleared `news` on the recording bar, but
     during a new dictation `voice/controller.rs::shows_kept` returns `None`, causing `voice/notice.rs` and
     `notices::show_recordings` to post the older recording as a fresh live `KeptRecording` window banner right over
     `"Listening — speak now"`. Reusing the recording's own `news` state on the notice suppresses the stale announcement
     this plan introduced.
   - _Unsaved-recording disk failure:_ In `voice/overlay.rs::kept_bar`, only `reason` is live, while
     `"Not saved: it will be lost if Farhelm quits"` sits in plain `detail` and `recordings.rs::not_saved` can flip
     `saved = false` asynchronously after disk I/O fails. Announcing that existing line is cheap and prevents silent
     loss of dictated speech on quit (and belongs alongside the existing `TODO.md` entry about warning when dictation
     cannot be saved).
   - _Remaining report leftovers:_ The host Retry issue was resolved at landing, the two PRs that exceeded triage size
     gates (`#6663` and `#6665`) were well-scoped and roughly half tests, the duplicated required-update sentence in
     `session_list/attention.rs` has matching meaning with zero user impact, and manual VoiceOver/Orca testing is
     unnecessary given the AccessKit tree coverage and the release-note caveat.

## Where the members differed

- **Q1 (confident, settled in round 1 — Option B):** All three members picked Option B confidently from the start,
  agreeing that Farhelm must show and politely announce the microphone failure whenever a newer recording stops because
  of a microphone error while an older kept recording holds the bar. They differed only on which recording holds the
  bar's **Send** and **Discard** controls: Members B and C keep the oldest recording's controls in place with a brief
  polite error note clearly tied to the newer recording (preserving oldest-first order and avoiding duplicate window
  notices), whereas Member A suggested showing the newly failed recording first so **Send** acts on what the user just
  said (noting the brief spoken note as the fallback if oldest-first order must stay). The best argument against keeping
  the older controls in place is that a sighted user seeing **Send** reappear right after dictating could assume it
  holds their newest recording; the best argument against reordering is that it adds an exception to Farhelm's
  oldest-first rule.
- **Q2 (confident, settled in round 1 — unanimous agreement; script's "no majority" corrected):** The script reported
  "no majority" because all three members wrote `Option: other` (none of the brief's options covered all failed and
  refused user actions). Reading their answers shows all three unanimously and confidently agreed on the same decision:
  announce failed or refused user actions once across Farhelm—starting with refused files, prompts, commands, and
  question answers beside direct-agent prompts, refused and late approval answers, and inline failure alerts across
  Settings, Hosts, Templates, and Feedback—while keeping passive status and progress lines readable-only. The best
  argument against the broader sweep (noted by Member C) is that screen reading is untested on live VoiceOver and Orca,
  so a smaller two-case follow-up first would limit risk before real-reader verification.
- **Q3 (confident, settled in round 1 — unanimous agreement; script's "majority" corrected):** The script reported
  "majority" because Members A and C wrote `Option: A` while Member B wrote `Option: other`. Reading their answers shows
  all three verified that Farhelm formats its own English sentences with numeric macOS error codes rather than
  right-to-left operating-system prose for mid-recording microphone errors, and unanimously and confidently agreed to
  leave the existing messages alone. Member B wrote `Option: other` only to note isolating OS wording at construction
  time if a future change ever inserts it—a point Members A and C also noted. The best argument for a defensive change
  (noted by Member C) is that wrapping `files.rs:128` is a one-line cleanup if Q1's follow-up already touches that file,
  though not worth a follow-up of its own.
- **Q4 (confident, settled in round 2 — Option B):** In round 1, Member A chose Option B (confident) to announce open
  remote-session disconnects and recoveries once without reading retries; Member B chose Option B (confident) to stop
  starting a new dictation from re-announcing an older failed recording moving to a window banner and to announce
  disk-save failures that risk losing a kept recording on quit; and Member C chose Option A (confident), finding nothing
  beyond Q1–Q3. After the chair verified that `session_pane/unavailable.rs` sets no live regions and members reviewed
  each other's round 1 answers, all three converged unanimously and confidently on Option B in round 2 to fix all three
  screen-reader gaps (folding them into the Q1 and Q2 follow-ups) and leave the remaining report leftovers untouched.
  The best argument against adding more follow-up work (Member C's initial view) was that the landed changes already
  delivered what they promised, which gave way once code inspection confirmed that the old-recording banner chatter was
  introduced by this plan, the reconnect-card triage had rested on a false premise, and unsaved recordings risk silent
  loss of speech.

## Members' answers

### Q1: A, first answer

#### As the user

Earlier I dictated something and it was kept, perhaps because I switched sessions. Now I dictate again and my headset
drops out. The green "Listening" goes away and a bar offers Send. I would assume it holds what I just said. It holds the
old recording, and only "1 of 2 recordings" hints at that. I could send the wrong one to the agent. If I can't see the
screen, I hear nothing and keep talking. I would care in both cases.

#### Decision

Fix it. When a recording stops by itself, the bar shows that recording first, with the reason, and a screen reader
speaks it. Send and Discard then act on what I just said. The older recording follows once this one is dealt with.

#### Why

A dead microphone must not look like nothing happened, and Send should mean what the user expects. The maintainer has
already ruled that failures always say so, and that microphone errors are spoken.

This looks cheap. Farhelm already marks which recording stopped most recently, and pressing the dictation shortcut
clears that mark on older ones. The bar could prefer the marked one, using words that exist. It also covers a newer
recording whose Send fails. A separate short note would say what happened but leave Send on the wrong recording. The
written rule "show the oldest first" needs this exception.

If a release comes first, its notes should mention the gap.

#### What the user would still run into

None.

#### Doubts

"Oldest first" is a written rule, and I found no reason recorded for it. If there is one, the brief spoken note is the
fallback. I read the code and ran nothing.

Option: B Confidence: confident Limits: none

### Q1: B, first answer

#### As the user

I started dictating a prompt, switched sessions to check something and left the unfinished recording there. Back in that
session, I start a different prompt. My headset disconnects halfway through.

If I'm relying on a screen reader, I could spend several minutes explaining something that Farhelm has stopped
recording. Keeping the first half helps, but I still have to remember where I was interrupted and recreate the rest.

#### Decision

Show and politely announce that the latest recording stopped because of a microphone problem and that Farhelm kept what
it heard. Keep the older recording's controls in place and make clear which recording they operate on.

#### Why

The important information is that I need to stop talking now. A count of waiting recordings cannot convey that.

Farhelm already knows which recording failed and why. Its oldest-first rule decides which recording gets the controls,
and that is a good reason to leave those controls alone. It should have no bearing on whether a new failure is reported.

The same approach should cover a newer recording whose Send fails behind an older one. Both failures leave the user
believing something happened that didn't.

#### What the user would still run into

Speech the microphone never captured cannot be recovered. Detection can take a few seconds, and a polite announcement
can wait for the screen reader to finish speaking.

The oldest recording still comes first. Letting users select any waiting recording would remove that inconvenience, but
it requires several unfinished recordings in one session and a desire to handle them out of order.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I dictated a prompt earlier in a session and left it unsent. Later, while that recording's bar is still waiting, I press
my dictation shortcut to dictate something new in the same session. Farhelm tells me it is listening, so I start
talking. Mid-sentence, my microphone disconnects—or after I hit Send, it fails to close in time. Both recordings are
kept, which is good, but the listening indicator simply vanishes and the older recording's bar comes back with its old
message and "1 of 2 recordings." Nothing on screen says the microphone just failed, and my screen reader stays
completely silent. If I cannot see the screen, I keep talking into a dead microphone. Even looking at the screen, I have
no idea why recording stopped—or, if the mic failed to close, that I need to quit and reopen Farhelm. I want Farhelm to
visibly show and politely read out the microphone error right away.

#### Decision

Plan a small follow-up to show and politely announce the microphone failure whenever a newer recording stops because of
a microphone error while an older kept recording holds the bar, without disturbing the older recording's controls.

#### Why

Going silent when a live microphone dies violates Farhelm's core rule against silent failures, especially when the
release notes promise microphone errors are read out as they happen. It is also not just a screen-reader bug:
`controller.rs::never_closed` routes through `failed()` into `recordings::keep()`, so even a sighted user misses the
warning that macOS may still hold the microphone open. Because `recordings::dictating_again` clears `news` on older
recordings and `recordings::kept` only returns the oldest waiting recording (while `voice/notice.rs` suppresses window
notices whenever that session's bar is shown), the new error vanishes behind the old bar. Surfacing a brief, polite live
error note on the kept bar (rather than replacing the bar with `self.message`, which would momentarily pop up duplicate
window notices for every waiting recording) is small and keeps oldest-first order intact.

#### What the user would still run into

- Another non-microphone interruption while an older recording holds the bar on the same surface (such as a directly
  integrated agent exiting mid-dictation) would still stay quiet unless the follow-up uses the same note for any
  unexpected stop on a newer recording. Nothing fundamental requires limiting it to microphone failures; it is avoidable
  and small because switching away, disconnecting, or a terminal exiting already triggers an announced window notice.
- Real VoiceOver behavior remains untested beyond the accessibility tree (avoidable, small).

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I use a screen reader. I press Enter on a message and Farhelm refuses it: "Not connected to the agent, so this wasn't
sent." I hear nothing and wait for a reply that never comes. The same happens when Stop fails, a setting doesn't save,
or my answer to an approval is refused. I would be much more bothered by these than by a refused 33rd file.

#### Decision

Whenever something I just did fails or is refused, a screen reader says so once, everywhere in Farhelm. Background
status, such as loading lines and counts, stays readable without being spoken.

#### Why

The two cases in B aren't the clearest ones. The refusal of a whole message, beside the same prompt, is silent too, and
so are failed answers to an agent's question form.

Option A waits for findings, but they already exist: `results-and-refusals-never-announced.md` and
`stop-restart-failures-not-announced.md` are in the review queue. The first lists both of B's cases. Neither names the
refused message, so the plan should add it. It should also cover the line that replaces the prompt when the agent ends,
which code comments wrongly say is announced.

The maintainer answered "Fix them all" both for silent failures and for screen readers. One rule is better than choosing
messages one at a time. The mechanism exists, and a few shared helpers draw many of the Settings failures. The real work
is checking each place for repeats.

#### What the user would still run into

- Some failures may be spoken again after coming back to a session. This is avoidable by remembering what was said, and
  small, because the message is still true.
- Successes such as "saved" may stay silent. This is avoidable by including them, and small, because silence then means
  it worked.

#### Doubts

It is larger than B, and should be split into several changes.

Option: other Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I paste several files into a prompt and send it. If Farhelm refused the whole batch, the agent gets my instructions
without the material it needs.

Or I choose Always allow on an approval request. The request disappears. I assume the command ran. In fact, my answer
arrived too late, and the permission for future commands may still have changed.

I need to hear both outcomes.

#### Decision

Announce failed or refused user actions wherever Farhelm reports them, starting with attachment refusals, refused prompt
submissions and commands, and approval answers, including answers that arrived too late. Leave routine activity and
frequently changing progress readable on demand.

#### Why

The distinction that matters is whether the message changes my understanding of something I just did. Where Farhelm drew
the message is irrelevant.

The two proposed fixes miss a particularly consequential case. The helm can save an Always allow permission before
discovering the request expired. The warning explaining this appears separately from the approval card and currently has
no automatic announcement.

Farhelm already distinguishes a new failed answer from another redraw of the same failure. Apply that distinction to
these messages too. Review the remaining silent messages by purpose before enabling announcements indiscriminately.

#### What the user would still run into

Ordinary activity can change without being spoken. Announcing each change would compete with reading the agent's
response. A user wanting continuous narration would need an additional preference, which seems unlikely to justify its
complexity.

#### Doubts

The exact delivery of consecutive announcements depends on the screen reader. The source establishes what Farhelm
requests from it.

Option: other Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I use a screen reader in a directly integrated agent session. I drop 35 screenshots onto the prompt, or drop a file
after the agent has ended, and Farhelm refuses them with a warning right beside the prompt box—but reads nothing aloud.
If an upload fails after starting, I hear the error immediately; here I hear silence and cannot tell whether my files
attached. The same happens if I press Enter on a refused prompt or slash command in that exact same spot, or if I press
Allow or Deny on an approval card and my answer is refused or arrives too late. Farhelm already reads out failed answers
on its own dialogs, so hearing nothing on an approval card or right above the prompt leaves me guessing whether my
action worked.

#### Decision

Plan a follow-up to politely announce refusals and failures where the user acted: refused files, prompts, commands, and
form answers beside a directly integrated agent's prompt; refused and late answers on approval cards; and the remaining
inline failure alerts across Settings, Hosts, Templates, and Feedback—while keeping passive status lines readable-only.

#### Why

Not failing silently is a core principle, and the maintainer already decided to fix cheap screen-reader gaps. Checking
the code shows these silences share one root cause: elements ported with `Role::Alert` (such as `approvals/card.rs`,
whose own comment notes the old web UI announced it with `role="alert"`, `direct_agent/view/question_dock.rs`, and
`settings/choices.rs`'s shared `failure_line`/`host_failure_line`/`failure_sentence` helpers) or plain warning
`HostSentence`s (`direct_agent/view.rs::prompt_warnings`) do not announce in GPUI without `announced(Live::Polite)`.
Fixing only the two cases in Option B would leave a refused prompt silent right next to an announced refused attachment
in the same `prompt_warnings()` helper, and leave `Notice::LateAnswer` as the sole silent notice from the notice center.
Auditing the ~30 `Role::Alert` sites plus those direct-agent/approval siblings fixes the pattern once (checking each to
keep buttons outside live labels and handle repeated identical refusals), while leaving passive `Role::Status` lines
silent so they do not chatter.

#### What the user would still run into

- Passive status lines (session states, reconnect retries, running activity ticks) stay readable-only rather than
  announced so they do not interrupt speech; this is necessary for usability.
- Incoming agent requests and static approval-card warnings are separate open findings already in the queue, not part of
  action refusals.
- None of these announcements have been verified on a live screen reader, so platform-specific chatter on reopened
  panels could still surface (avoidable, small).

#### Doubts

Because screen reading is best-effort and untested on real VoiceOver/Orca, a sensible person could prefer Option B's
narrower two-case follow-up first to keep the change smaller before real-reader testing.

Option: other Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I can't come up with a realistic situation. If my microphone fails, I see an English sentence such as "The microphone
stopped delivering audio. Reconnect it or choose another input." That holds even if my Mac runs in Arabic or Hebrew.

#### Decision

Leave it as it is. The mixed-direction text described here doesn't occur.

#### Why

The question assumes that macOS supplies the error text. I followed the microphone errors to where they are written, and
they are Farhelm's own English sentences. When macOS reports a problem, Farhelm includes only its number, as in "(macOS
error -50)". Microphone names, which can be right-to-left, aren't part of these errors.

One message quotes a system error in words, when Farhelm can't start the recording's background work at all. That comes
from a low-level system call, whose text I expect to be English. It would also need the machine to be out of resources.

A fix would be tiny, but it would mark Farhelm's own words as foreign text and protect against nothing. If a later
change puts a microphone's name or macOS's own wording into these messages, that change should isolate it.

#### What the user would still run into

None.

#### Doubts

I read the code and didn't run it on a Mac set to a right-to-left language.

Option: A Confidence: confident Limits: none

### Q3: B, first answer

#### As the user

I use a Mac configured in Arabic or Hebrew. If my microphone disconnects, I want to understand what failed and whether
choosing another microphone will help. A confusing mixture of languages could make that harder.

I couldn't establish that an ordinary microphone disconnect actually produces such a message today.

#### Decision

Leave the existing recording failure messages alone. Keep any operating-system wording separate from Farhelm's own
instructions when adding or changing messages that actually include it.

#### Why

The brief overstates what comes from the operating system. The Mac recorder supplies Farhelm's own English sentences for
disconnection, stalled audio and shutdown failures. When an audio operation returns an error, Farhelm normally includes
its numeric code.

The exception I found is failure to start the recording thread. That can include system wording, including when opening
a replacement microphone midway through a recording.

Wrapping the finished sentence in an isolation marker would leave the system wording mixed with the English inside it.
The useful place to separate them is where the recorder constructs that sentence. I wouldn't undertake a separate change
to how recording errors are passed around for this case.

#### What the user would still run into

A localized error starting a recording thread could have awkward punctuation or word order. Removing that possibility
would mean passing the system detail separately or using a numeric diagnostic there too. It requires both a failure to
create a worker thread and error text of the relevant direction. The recovery instruction remains available.

#### Doubts

I could not establish whether macOS actually supplies localized right-to-left text for that thread creation error.

Option: other Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I cannot come up with a realistic situation where a user hits this today. When a microphone fails during recording on
macOS, Farhelm shows its own English error messages and numeric macOS error codes—not localized right-to-left
operating-system prose or arbitrary device names—so there is no right-to-left text mixed into the mid-recording status
line to reorder on screen.

#### Decision

Leave mid-recording microphone error text as is and do not spend a follow-up on it.

#### Why

Checking the facts in `crates/farhelm-desktop/src/voice.rs` and `crates/gui/farhelm-gui/src/voice/controller.rs` shows
the brief's premise does not match what Farhelm actually produces. Every CoreAudio, AudioToolbox, AVFoundation, timeout,
and stuck-close error during recording is formatted by Farhelm itself in English with at most an integer `OSStatus`
code, and no microphone name ever enters `Stopped::Microphone(reason)` or `Phase::Error(reason)`. The only
`std::io::Error` in `voice.rs` is a thread-spawn failure before capture starts, which never reaches
`Stopped::Microphone` and uses POSIX English strings anyway. Commit `b11701e21` wrapped `picker_error` in `HostText`
because microphone listing carries hardware device names and preference saves carry remote helm refusal strings—neither
of which applies to `Stopped::Microphone`. Spending a standalone plan and review cycle on a defect that cannot occur
with today's recorder is not worth it; if a future backend ever passes localized OS text or device names through
`VoiceEvent::Failed`, that change can isolate `files.rs:128` in one line.

#### What the user would still run into

None. With today's recorder, no right-to-left external text reaches this path.

#### Doubts

If someone is already touching `voice/files.rs` for Q1's follow-up, changing `sentence.text(reason.clone())` to
`sentence.host(&HostText::from_host(reason))` is a one-line defensive cleanup, though it is not worth a follow-up of its
own.

Option: A Confidence: confident Limits: none

### Q4: A, first answer

#### As the user

I use a screen reader and I'm typing to an agent on a remote machine. The connection to that machine drops. A card
saying that the session is reconnecting covers the terminal, but nothing is spoken. I go on typing to an agent that
can't hear me. I would want to be told once that the connection dropped, and once when I can type again.

#### Decision

Say once when the open session loses its connection, and once when it is back. Never read out the attempts in between.
Nothing else from this plan needs work beyond Q1 and Q2.

#### Why

The plan kept this card silent because "each attempt would interrupt". That is a good reason not to read out the
attempts, but not a reason to hide the loss itself. The finding behind it assumed "You hear the card's heading". In fact
the heading can only be found by going to it, so the triage decision rested on a mistake. The window notice about a lost
connection covers only Farhelm's own helm, not a remote host.

The heading's words don't change between attempts, so speaking it once should be simple. Speaking the return needs a few
new words. The card for a host that is offline has the same gap and should be treated the same way. This fits in the
follow-up from Q2.

I looked at the report's other leftovers. The sentence that stands twice in the code is harmless, and the Retry item is
settled. The lack of a trial with a real screen reader is stated openly in the release notes, and I don't recommend a
manual test.

#### What the user would still run into

- On an unstable connection, each separate drop is spoken. This is necessary, because each one really stops the typing.

#### Doubts

Very short drops might be chatty. Waiting a second or two before speaking would solve that. I confirmed the silence by
reading the code, not by listening.

Option: B Confidence: confident Limits: necessary

### Q4: A, final answer

#### As the user

There are three moments where I would be caught out with a screen reader:

- **A remote host drops while I type to its agent.** Nothing is spoken, and I go on typing to an agent that can't hear
  me.
- **I start a new dictation while an older recording waits.** Farhelm reads out the old recording's notice, including
  why it stopped, just as it should be telling me "Listening — speak now". I don't know whether the microphone works
  now, and the talking gets in the way of my own.
- **My recording was kept, but the disk is full.** I hear why it stopped, but not "Not saved: it will be lost if Farhelm
  quits". I quit, and my words are gone.

#### Decision

Fix all three:

1. Say once when the open session loses its connection or its host goes offline, and once when it is usable again. Never
   read out the attempts in between.
2. Starting a new dictation doesn't read out an older recording's notice. The notice stays on screen and readable.
3. Say when a recording could not be saved and would be lost by quitting, whether that is known when it stops or only
   later.

#### Why

**Lost connection.** The drop is ordinary for anyone using remote machines. Neither the reconnecting card nor the
offline card asks to be spoken. The triage decision wrongly assumed that the heading was heard.

**Old recording's notice.** I checked B's finding and it holds. The plan silenced the old reason on the recording bar,
but starting a dictation moves that recording into a window notice, and the same plan made every new notice speak. So
this plan introduced the problem. Farhelm already marks which recordings are old news, and the notice can follow the
same mark. It belongs with the Q1 fix.

**Unsaved recording.** This also holds: the bar speaks only the reason. A full disk is rare, but losing what someone
said is serious, and speaking one existing line is cheap. TODO.md already has an entry about warning when dictation
can't be saved, so this should be added there.

The first item fits the Q2 follow-up. None of the three needs a plan of its own. I agree with C that the report's
remaining leftovers need nothing, and that a manual screen-reader test shouldn't be recommended.

#### What the user would still run into

- On an unstable connection, each separate drop is spoken. This is necessary, because each one really stops the typing.
- If the disk is full and Farhelm crashes, the unsaved recording is lost despite the warning. This is necessary, because
  there was nowhere to save it.

#### Doubts

Very short drops could be chatty. Waiting a second or two before speaking would solve that. I read the code and ran
nothing, so the exact order in which a screen reader speaks the old notice and "Listening" is unknown.

#### What changed

I added B's two findings, which I had missed. I read the code for both, and an existing test confirms that the old
recording's notice appears when a new dictation starts. I kept my own point, and the chair's check supports it. C's
strongest argument is that the landed changes do what they promised. That is mostly true, but the old notice is a new
annoyance caused by this plan, and the other two leave someone believing something false.

Option: B Confidence: confident Limits: necessary

### Q4: B, first answer

#### As the user

My microphone failed once. I reconnect it and start another recording. Hearing the previous failure again alongside
“Listening — speak now” would leave me unsure whether I should speak.

More importantly, if Farhelm couldn't save a recording, I need to know before I quit. Hearing only why recording stopped
could leave me believing my speech will still be there tomorrow.

#### Decision

Keep old recording errors from being announced as fresh failures when another dictation starts. Automatically announce
when a recording cannot be saved and quitting could lose it, even if another recording has the controls.

#### Why

The landed change suppresses an old reason when its recording bar returns. But starting another dictation moves that
older recording into a window notice, and every new window notice is announced. The existing test confirms the notice
appears. It checks silence only after the bar returns.

There is a second gap in what gets spoken. The recording bar announces the reason recording stopped. Its separate
warning that the recording is unsaved is readable on demand, and a disk failure can arrive after the original
announcement.

Use the recording's own history to distinguish a new failure or a newly discovered risk of loss from the same
information moving around the window.

The host Retry issue was resolved at landing. The duplicated update sentence has matching meaning and doesn't warrant
separate work.

#### What the user would still run into

If storage fails and Farhelm crashes before the recording can be sent, an announcement cannot preserve the missing
audio.

#### Doubts

The source and tests establish which announcements Farhelm requests. Their precise order in a real screen reader remains
unverified.

Option: B Confidence: confident Limits: necessary

### Q4: B, final answer

#### As the user

I'm typing to an agent when its host disconnects. I keep typing because nothing tells me the terminal has stopped
accepting input. I need to know when to stop and when I can resume.

I also want to know whether a microphone error belongs to my current recording or an earlier one, and whether quitting
will lose anything I dictated.

#### Decision

Fix all three gaps. Announce once when the open session becomes unavailable and once when it can accept input again.
Keep retry attempts quiet, suppress stale recording errors when starting another dictation, and announce when a
recording cannot be saved.

#### Why

The terminal drops keystrokes during reconnection. Its reconnect card and the separate offline card expose their
headings for reading, but neither requests an announcement. Treat the two cards as one interruption if one replaces the
other. Announce recovery only when input works again.

Starting a new dictation moves an older recording into an automatically announced window notice. The existing
suppression covers only its recording bar. The separate warning about losing an unsaved recording on Quit also needs an
announcement, including when saving fails later.

All three concern changes that affect what the user should do immediately.

#### What the user would still run into

A connection can fail before Farhelm detects it, and a screen reader can take time to speak. Some typing may already
have been missed. Replaying it automatically could send unintended commands.

#### Doubts

Actual speech timing remains unverified.

#### What changed

A identified a gap I missed. The original finding assumed users heard the reconnect heading, but the code only makes it
readable. C is correct about the harmless duplication and the settled host changes. Neither resolves these three
user-facing gaps.

Option: B Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

After this round landed, notices, connection screens, dictation states, launch and upload warnings, failed question
answers, question details, reconnect cards, Settings hints, required-update rows, and the waiting **Sign in** button all
behave as promised—aside from the voice and silent-alert gaps already raised in Q1 and Q2. Nothing else in these changes
breaks an ordinary workflow, hides an error, or leaves a surprising rough edge.

#### Decision

Nothing else needs to happen beyond what Q1–Q3 already cover.

#### Why

Reviewing the plan, report, changelog fragments, and all eleven commits (`817276b20` through `ecf293d1e`) shows no
unaddressed user-facing bugs or regressions. The landing rebase cleanly reconciled `host-setup-questions-hold`'s notices
and **Sign in** handling, and the two PRs that exceeded their ~100-line triage size gates (#6663 and #6665) are
well-scoped, roughly half tests, and do only what their findings required; the landing monitor's acceptance of both
needs no reversal. The remaining two leftovers in the report do not warrant follow-ups: the duplicated required-update
sentence in `session_list/attention.rs` (capitalized with a period vs. lowercase after an em-dash) is purely internal
with zero user impact, and recommending a manual test pass with a real screen reader would go against Farhelm's
principles given the thorough automated AccessKit tree coverage and the release notes' explicit disclosure.

#### What the user would still run into

- Live screen readers (VoiceOver and Orca) have not been run against these changes, so subtle platform differences in
  how live regions are spoken could still surface in real use. This is avoidable by running a screen reader, and small
  for a typical user given the automated tree checks and explicit release-note caveat.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

Three real snags remain for a screen-reader user after this round. First, if I am typing to an agent on a remote machine
and its connection drops, a reconnecting or offline card covers the terminal and my keystrokes stop arriving—yet nothing
is spoken, so I keep typing into a dead session, and nothing tells me when it comes back. Second, if a previous
dictation failed and I press the shortcut to dictate again, the old failure suddenly moves to a top banner and reads out
over "Opening microphone…" and "Listening — speak now," making me think my new recording just failed. Third, if Farhelm
fails to save a kept recording to disk, the bar warns visually that quitting will lose it, but never announces that
warning—so I could quit expecting my speech to survive and lose it.

#### Decision

Plan follow-ups for all three gaps (folding them into the Q1 voice and Q2 alert follow-ups): announce once when the open
session drops offline or starts reconnecting and once when it returns without speaking retries; keep an already-known
recording from re-announcing its old failure when a new dictation moves it to a window banner; and politely announce
whenever a kept recording cannot be saved to disk and could be lost on quit. Nothing else from this plan needs work.

#### Why

Checking the code confirms all three gaps. First, PR 9's triage assumed the user already heard the reconnect card's
heading, but neither `terminal/chrome.rs::reconnect_card` (which also leaves focus on the detached terminal) nor
`session_pane/unavailable.rs` sets `Live`, and window notices cover only the helm connection. Announcing the heading
once on loss and once on return avoids retry chatter while stopping silent input loss. Second,
`voice/controller.rs::shows_kept` returns `None` during a new dictation, causing `voice/notice.rs` and
`notices::show_recordings` to post the older recording as a fresh live banner even though `dictating_again` cleared
`news` on the bar—re-introducing the exact bug PR 3 meant to fix. Third, in `voice/overlay.rs::kept_bar` only `reason`
is live, while `"Not saved: it will be lost if Farhelm quits"` sits in plain `detail` and `recordings.rs::not_saved` can
flip `saved = false` asynchronously after disk I/O fails; losing irreplaceable speech on quit merits scrutiny even when
rare. The duplicated required-update string in `attention.rs` remains harmless, and manual screen-reader testing is
still unnecessary.

#### What the user would still run into

- On a flaky remote connection, each separate drop and return is still spoken once (necessary: each drop genuinely stops
  typing).
- If disk storage fails and Farhelm crashes before you send the recording, an announcement cannot preserve the audio
  (necessary).
- Real screen readers (VoiceOver and Orca) remain untried, so platform-specific speech order or timing quirks could
  still surface (avoidable, small given automated accessibility-tree tests and the release-note caveat).

#### Doubts

Very brief remote blips could still feel chatty unless the announcement waits for the card's existing hold or a short
beat.

#### What changed

I switched from A to B because verifying the code proved both Member A's and Member B's findings are real, user-visible
regressions or gaps in the landed work rather than minor leftovers: PR 9's reconnect-card triage genuinely rested on a
false premise that the heading was spoken, starting a second dictation really does re-announce the old failure via a
newly posted `KeptRecording` banner right over listening readiness, and async disk-save failures on a bar-shown
recording really do stay silent despite risking lost speech on quit.

Option: B Confidence: confident Limits: small
