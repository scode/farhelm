# Follow-ups after file transfer error messages, banners, and upload strip controls

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of file-transfer-errors-and-banners
- Commit: 398e2d8fad79cf03cc71de12d9cae3a0c767234f
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent changes improved file-transfer feedback and controls across Farhelm:

- On a Mac, downloads to network drives that store macOS's download warning in a separate companion file now save by
  reserving the filename, replacing it with the finished file, and checking afterward that the warning is still present
  instead of always refusing.
- Large uploads refused before or partway through transfer now deliver the host's exact refusal reason and "not
  uploaded" outcome instead of reporting a lost connection, and dropping a folder alongside files speaks only of the
  skipped folder.
- A remote file-contents copy cut short partway now says the file could not be read to the end, and leaving a session,
  closing a tab, or losing the host during a copy posts a persistent red top banner naming the file and session.
- Background downloads that finish after you leave their session now show a neutral top banner on success while
  background download failures and failed opens stay red (downloads that finish while you are still viewing their
  session continue to report in the short file status line over that session).
- When Farhelm cannot type an uploaded file's path into a session (for example while an agent is waiting on a question)
  and displays the path in the floating upload strip over the terminal or chat instead (the same strip that shows upload
  errors), that strip now keeps those paths across later uploads, session switches, and terminal resets, with Copy and
  Dismiss buttons.

Four follow-up questions came out of reviewing what changed:

1. **Double-clicking Dismiss on the upload strip:** When Farhelm shows an uploaded file's path in the upload strip
   floating over a terminal or chat, you can click Copy to put the path on your clipboard and then click Dismiss to
   clear the strip. The first click on Dismiss collapses the strip immediately. If you accidentally double-click
   Dismiss, the second click lands on the text underneath—where double-clicking selects a word and automatically copies
   it to your clipboard, silently overwriting the path you just copied while the strip holding it is already gone.
   Farhelm normally lets fresh input through once a control disappears, though it already makes a specific exception for
   double-clicking the in-session file status line so the second click never hits text underneath. Should Farhelm leave
   this as it is for good, set it aside for later review, or change Dismiss so follow-on clicks of a double-click are
   absorbed without touching text underneath or overwriting your clipboard?
2. **Early refusal reasons on configuration imports and local-security upload rejections:** When a remote host refuses a
   large upload before the transfer finishes, the local helm now discards the remaining unread upload bytes while
   sending the refusal and the desktop app stops sending as soon as the refusal arrives, so the real refusal reason is
   not lost and reported as a broken connection. Two related transfer cases were left out of that change: configuration
   imports (up to 64 MB) rejected before the helm reads the whole file, and uploads rejected locally by the helm's own
   security checks before reaching the upload step (the desktop app talks to its private local helm using an automatic
   launch-time credential, and the helm rejects requests that lack that credential or arrive from a web browser page
   instead of the desktop app). Should Farhelm leave both as they are, add the same early-refusal handling for
   configuration imports only, or add it for both?
3. **Unverified Mac downloads onto real network drives with companion warning files:** On drives that support hard
   links, Farhelm normally places a finished download by linking it into Downloads so it can never overwrite an existing
   file. On Mac network drives (such as SMB or NFS) that support hard links while storing macOS's download warning in a
   separate companion file, linking the file leaves that companion file behind, so Farhelm previously refused every
   download there. Farhelm now saves on those drives by reserving the destination filename with an empty file, replacing
   it with the finished download, and checking afterward that macOS's download warning is still present; if the warning
   is missing or cannot be confirmed, Farhelm deletes the saved file and refuses the save (and if deletion also fails,
   warns you by name not to open the file). Because no Mac with such a network drive was available, all checks used
   simulated drives rather than a real Mac and real SMB or NFS share, so it is not yet known whether real macOS network
   drives keep the companion warning intact across that replacement or drop it. Should Farhelm accept that unverified
   caveat as it stands, run a one-off manual check on a real Mac with an SMB or NFS share before the next release, or
   build automated tests against a real macOS network share?
4. **Anything else needed after these file-transfer changes:** Looking across everything that changed for Mac network
   downloads, upload refusals, cut-short file copies, neutral download banners, file-contents copy notices, and the
   upload strip, does anything else need a fix, follow-up, or decision beyond items 1 through 3?

## As the user

1. An agent pauses to ask a question, so when I drop a file onto my terminal or chat, Farhelm shows the uploaded file's
   remote path in the floating upload strip instead of typing it in. I click Copy to put the path on my clipboard, then
   double-click Dismiss out of habit. The first click collapses the strip and the second click hits the text underneath,
   selecting a stray word and auto-copying it over the path I just copied. When I paste, I get a random word instead of
   the path—and the strip that showed the path is already gone, so I have to hunt for the file or upload it again.
2. I import a configuration bundle on a new computer. If the file is over the 64 MB limit, the desktop app already
   checks the size before sending anything and tells me right away; if a smaller file is invalid, from an unsupported
   version, or blocked because something is busy, the helm already reads the whole file before checking it and returns
   the real refusal reason. For uploads, the desktop app runs its own private local helm with a credential created when
   the app starts, so an expired local login or an untrusted web-page rejection does not happen in ordinary desktop use.
3. My Mac's Downloads folder lives on an office SMB or NFS file server that stores macOS's download warning in a
   separate companion file. Before these changes, every download there failed after finishing the transfer. Now when I
   download a file, either it arrives with macOS's normal download warning intact, or Farhelm detects that the drive
   dropped the warning, deletes the file, and tells me why the save failed while leaving the original on the host.
4. I click a file in an open session to download it to my Mac network drive and stay in that session. The drive drops
   macOS's download warning and then also refuses to delete the saved file. Because I am still viewing that session,
   Farhelm reports the failure in the short in-session file status line rather than a persistent top banner, placing the
   full path and two error reasons first and "Don't open this file." at the very end. Because that status line caps its
   height and hides overflowing text, "Don't open this file." is cut off before I ever see it, and my next click in the
   session makes the line vanish. Later I find the complete file sitting in Downloads, assume it is safe, and open it
   without macOS's normal download protection.

## Decision

1. **Double-clicking Dismiss on the upload strip — confident:** Fix Dismiss so that after it clears the upload strip in
   either a terminal or a chat session, any follow-on clicks of that double-click are absorbed and never select text
   underneath or overwrite your clipboard, while a fresh single click afterward works immediately. Leaving it as is or
   setting it aside for later review was turned down because Copy followed by Dismiss is the exact sequence these
   buttons exist for, silently overwriting the copied path right after removing the only copy on screen is a sharp trap,
   and Farhelm already applies the same double-click protection to the in-session file status line.
   - _Limits:_ If you click Dismiss and then deliberately click the newly exposed spot faster than double-click speed,
     those follow-on clicks are ignored and you have to click once more; conversely, a second click slower than
     double-click speed still reaches the text underneath (both necessary, because the operating system reports rapid
     clicks as one multi-click and slower clicks as fresh input, so Farhelm cannot distinguish intent from timing
     alone). Dragging across the upload strip continues to select terminal or chat text underneath as before (intended).
2. **Early refusal reasons on configuration imports and local-security upload rejections — confident:** Leave both
   configuration imports and early local-security upload rejections as they are. Adding early-refusal byte discarding to
   configuration imports was turned down because checking the actual behavior showed the problem does not happen in
   practice: the desktop app already rejects configuration files over 64 MB locally before sending anything, and for
   smaller bundles the helm receives the entire file before running any check, so real refusal reasons already arrive
   reliably. Adding it to local security rejections was turned down because the desktop app connects to its own local
   helm with a launch-time credential, so ordinary desktop use never triggers an invalid local login or untrusted
   web-page rejection, and reading extra bytes from rejected requests would weaken a security boundary for no user
   benefit.
   - _Limits:_ If a broken local setup ever caused a large upload to be rejected by the helm's local login or untrusted
     web-page check before reading the file, Farhelm could report a lost connection instead of that specific rejection
     (avoidable by discarding unread bytes before those checks; small because normal desktop use never triggers them).
     If the connection genuinely drops while an import reply is on its way back, the import's outcome can still be
     uncertain (necessary, because discarding upload bytes cannot recover a lost reply).
3. **Unverified Mac downloads onto real network drives with companion warning files — confident:** Accept the unverified
   real-Mac SMB/NFS caveat as it stands, relying on automated tests and the post-save warning check that deletes any
   file whose warning cannot be confirmed, and revisit only if real-world use hits a problem. Running a one-off manual
   check on a real Mac was turned down because automated tests already cover every decision Farhelm makes (including
   missing warnings, failed deletion, and waiting on normal quit until cleanup finishes) and testing one file server
   would not prove how other servers behave. Building automated tests against a real macOS network share was turned down
   because maintaining a Mac file-server test environment is expensive for a rare Downloads location and still covers
   only one server setup.
   - _Limits:_ It remains unknown which real macOS SMB or NFS servers keep the companion download warning across
     replacement and which drop it, and a drive that drops the warning still transfers the whole file before Farhelm
     deletes it and fails the save (avoidable via real-Mac testing or a small pre-transfer probe; small because keeping
     Downloads on a hard-link network drive with companion warning files is unusual, the user gets a clear explanation,
     and every save there already failed before this change). Separately, during the brief moment between reserving the
     destination filename with an empty file and replacing it with the finished download, if another program writes to
     that exact same name without checking whether it already exists, Farhelm's replace step can overwrite that other
     program's file, and a crash at that instant can leave an empty or unwarned file behind (a known tradeoff of the
     reserve-and-replace save method itself, already accepted on macOS because no real-Mac test eliminates it and macOS
     provides no single step that places a file and its companion warning file without replacing anything; avoidable
     only by refusing these drives again).
4. **Anything else needed after these file-transfer changes — tentative:** Unanimous agreement that one real safety bug
   needs a small fix beyond item 1, with a 2–1 split on how far the fix should go. When Farhelm fails both to confirm
   macOS's download warning and to delete the resulting file, the warning "Don't open this file." currently appears at
   the very end of a long error message after the full saved path and two error reasons; when its session is open in
   front of you, the in-session file status line caps its height, cuts off overflowing text, and vanishes on your next
   click, so the warning can be hidden completely. **Recommended (two of three council members):** put "Don't open this
   file." and the full saved path first, and show this specific failure in a persistent, scrollable red top banner even
   when its session is visible, so it cannot be clipped or dismissed by a stray click. **Alternative (one of three
   council members):** only move "Don't open this file." and the saved file's path to the start of the existing
   in-session file status line without switching it to a persistent top banner for this single rare failure. Doing
   nothing was turned down unanimously because cutting off a "don't open" warning undermines the safety promise Farhelm
   makes when file removal fails. Nothing else beyond this and item 1 needs follow-up.
   - _Limits:_ If Farhelm crashes or is force-quit before cleanup runs or reports back, no warning can be shown
     (necessary, because the app cannot warn about an outcome it never learned). Under the minority alternative of
     keeping the existing in-session file status line, the trailing error reasons (and potentially part of a very long
     path) can still be cut off in a narrow window and your next click in that session still dismisses the warning
     (avoidable by showing it in the persistent scrollable red top banner as the majority recommends; the minority views
     this as small once the warning leads, while the majority views a persistent banner as warranted for a safety
     warning). Across the rest of the recent changes, no further follow-up is needed; the remaining minor limits are
     that clicking Dismiss clears every message in the upload strip at once—including an uncopied path standing beside
     an error—shown paths must still be copied and pasted by hand rather than inserted directly and disappear when you
     quit Farhelm, and leaving a session still cancels an in-progress file-contents copy (all avoidable and small,
     because you are told clearly and the original files stay on the host).

## Why

1. Copy then Dismiss is the exact sequence the upload strip's new buttons were built for, and accidentally
   double-clicking Dismiss silently overwrites the clipboard (`R-TASG4`) right after collapsing the only place that
   showed the path. The maintainer already ruled on 2026-12-24
   (`product-council/decisions/2026-12-24-stray-clicks-and-keys.md`) that stray double-clicks should be ignored unless
   fixing them requires heavy complexity. Contrary to the plan report's concern about rewriting `R-6V6DF` for all
   disappearing controls, both terminal and direct-agent chat views already mount `MessagePresses::guard()`
   (`crates/gui/farhelm-gui/src/terminal/disclosure.rs`, drawn in `attached.rs` and `direct_agent/links.rs` for
   `R-GJ3JZ`) to absorb `click_count > 1` after a dismissal while letting fresh single clicks pass through. Wiring
   Dismiss in `crates/gui/farhelm-gui/src/terminal/attachments.rs` into that existing guard for both terminal and chat
   views is small, self-contained, and straightforward to cover with automated tests.
2. All three members checked the code and disproved the brief's premise about configuration imports: `post_bundle`
   (`crates/farhelm-helm-client/src/transfers.rs`) rejects files over `MAX_BUNDLE_BYTES` (64 MiB) locally before opening
   HTTP, and both `config_routes::inspect` and `config_routes::import` (`crates/farhelm-helm/src/config_routes.rs`)
   extract the full `body: Bytes` (with `Query` wrapped in `Result`) before running any handler validation or refusal.
   Because zero unread bytes remain when any handler refusal is sent, real refusal reasons already arrive reliably. That
   leaves only pre-handler security middleware (`auth::require_device_session` 401 and
   `middleware::require_loopback_origin` 403). Because `run_embedded` mints one in-memory credential for the desktop
   process lifetime and always connects over its own `127.0.0.1` loopback address, ordinary desktop use never hits those
   rejections—and draining unread bodies for unauthenticated or cross-origin requests would weaken a security boundary
   (`R-A4NRA`, `R-FV91W`) for no user gain.
3. Before `file-transfer-errors-and-banners`, every download to a hard-link-capable companion-file drive failed; now
   `crates/farhelm-helm/src/downloads.rs` either saves safely with the mark intact or fails closed with a clear reason.
   Automated tests cover companion detection (`try_exists`), I/O error refusal, post-rename `verify_download_mark` under
   `NATIVE_STAGING`'s lock, remove-and-refuse on failure, Quit waiting through cleanup, and naming the file when removal
   fails. Principle 15 (from `product-council/decisions/2026-12-25-files-arrive-whole-review.md`) rules out recommending
   manual tests unless something is extraordinarily risky with no automated coverage, and the maintainer explicitly
   accepted this exact unverified SMB/NFS caveat and its reserve-and-replace tradeoffs when approving `pf-080`
   (`R-4NRBB`, `R-SH24Q`). Neither a one-off Mac check nor fragile macOS CI share plumbing would eliminate the
   concurrent-writer window (macOS offers no atomic exclusive step that publishes a file and its AppleDouble companion
   together on SMB/NFS) or cover the wide variety of real SMB and NFS server implementations.
4. Checking the code confirms the clipping bug Member B found: in `crates/farhelm-helm/src/downloads.rs` (line 389),
   when post-rename mark confirmation and file removal both fail, the error string is
   `"couldn't confirm {} is still marked as downloaded — {error}. Removing it also failed — {cleanup}. Don't open this file."`,
   putting `"Don't open this file."` at the very end after the full path and two error descriptions (easily over 200
   characters). When the originating session is visible (`shown == true`), `download_ended` in
   `crates/gui/farhelm-gui/src/terminal/files/download.rs` (lines 186–195) sends `DownloadEnd::Failed(_)` to the
   ordinary status line (`self.show_failure(...)`), which renders inside `message_frame`
   (`crates/gui/farhelm-gui/src/terminal/disclosure.rs`, lines 398–405) with `.max_h(px(54.)).overflow_hidden()`—about
   two and a half lines—and dismisses on click. The existing failed-removal test asserts only on the error string, not
   that a user can actually read the warning. Reordering the string so `"Don't open this file."` comes first is trivial,
   and signaling this distinct outcome (for example via a response header, as uploads already do) so the desktop GUI
   posts it to the existing scrollable, persistent red top banner even in the foreground is small, local, and covers a
   real security boundary (`R-4NRBB`), with a layout test for long paths. The rest of the landed work needs nothing new:
   active download progress/cancellation and background uploads already have plans, host-disconnect error wording is
   already queued, and configuration exports are assembled locally before transmission so they do not share the
   remote-read ambiguity of a file-contents copy.

## Where the members differed

- **Q1:** All three members agreed unanimously and confidently on Option C from round 1, with no debate needed. Each
  independently noted that the fix should reuse the existing `MessagePresses` double-click guard across both terminal
  and chat views.
- **Q2:** All three members agreed unanimously and confidently on Option A from round 1, with no debate needed. Each
  independently verified from the code that configuration imports already reject files over 64 MiB before sending and
  read the entire body before handler checks, and that pre-handler credential/loopback rejections do not occur in
  ordinary desktop use.
- **Q3:** All three members chose Option A with confidence in round 1, but Member B rated the limits as `avoidable`
  rather than `small`, arguing that reserve-and-replace can lose another program's simultaneous write to the reserved
  name and that losing another writer's work is not small. That triggered a round 2 debate. In round 2, Member B revised
  its limit rating to `small`, separating the verification question from the already-accepted save method itself:
  testing on a real Mac share cannot prevent a concurrent overwrite, and the additional uncertainty from foregoing
  real-Mac compatibility checks is small. Member A added the overwrite risk explicitly to its limits list while holding
  `small`, and Member C held `small`. All three ended aligned and confident on Option A with `small` limits. The best
  argument against accepting the caveat is that without testing real SMB/NFS servers on a Mac, users on a mark-dropping
  share still wait for a full transfer before seeing a refusal, and the underlying save method retains a narrow
  concurrent-overwrite window.
- **Q4 (chair correction to the script's comparison):** After round 2, `scripts/product-council.ts` reported Q4 as
  "agreed, all confident" because all three members selected Option B with `Confidence: confident`. The chair overrode
  that readout to **`tentative`** (making the overall record `tentative`) because the three Option B answers split 2–1
  on the scope of the fix. In round 1, Members A and C chose Option A (nothing else needed beyond Q1) while Member B
  chose Option B after catching that `"Don't open this file."` sits at the end of the failed mark-removal message and
  gets vertically clipped by `message_frame`'s 54 px `.overflow_hidden()` in the foreground session. After the chair
  verified those code facts for round 2, both Member A and Member C moved to Option B. Member C joined Member B in
  recommending both leading with `"Don't open this file."` and routing this failure to a persistent, scrollable red top
  banner even in the active session (2–1 majority). Member A argued only for putting `"Don't open this file."` and the
  filename first in the existing status line without adding persistent-banner routing for one rare failure. The best
  argument against the 2–1 majority is Member A's: once the warning leads, adding distinct outcome signaling and banner
  routing for an extraordinarily rare failure adds code for limited gain. The best argument against Member A's smaller
  fix is that a very long path can still push details past the clipped line and a single click in the session dismisses
  a safety warning.

## Members' answers

### Q1: A, first answer

#### As the user

An upload finished while my agent was waiting on a question, so Farhelm showed me the file's path. I click Copy, then
double-click Dismiss out of habit. When I paste, I get a stray word from the terminal instead of the path. The path is
gone from the strip too, because I just dismissed it. I would be annoyed and wouldn't know what happened. I might have
to upload the file again to find out where it went.

#### Decision

Double-clicking Dismiss should only dismiss. The second click does nothing to the terminal or chat underneath, and my
clipboard keeps the path. A separate click afterwards works at once.

#### Why

Copy then Dismiss is the sequence these buttons were built for, so this isn't two unlikely things at once. The loss is
silent, and Dismiss removes the only other copy of the path.

The maintainer has settled the principle: leave such cases only when the consequences are tiny and the fix is very
complex. Neither holds here. Farhelm already has a guard for the file status line that absorbs the rest of a
double-click, and both the terminal and the chat already use it.

The brief mentions only terminals. A chat also copies text when you select it, and its strip collapses the same way, so
the fix must cover both. It needs automated tests for each. It is small enough to fix directly, without a large plan.

#### What the user would still run into

A second click slower than a double-click still reaches the text underneath. That is necessary, because it looks exactly
like a deliberate click.

#### Doubts

I read this from the code and didn't run it. In a chat, what sits under the pointer after the strip collapses depends on
the layout.

Option: C Confidence: confident Limits: necessary

### Q1: B, first answer

#### As the user

I drop a file into a session while the agent is waiting for permission. Farhelm shows me the uploaded path. I click
Copy, double-click Dismiss out of habit, then paste into my next instruction. Instead of the path, I get a word from the
terminal. The message containing the path is gone. I might have to upload the file again just to recover its name.

#### Decision

Plan a small follow-up so that the whole double-click belongs to Dismiss. The next independent click should work
immediately.

#### Why

Dismissing a message should never change what I just copied. The consequence is particularly frustrating here because
Dismiss also removes the easiest way to recover the path.

Farhelm already protects the file status line against this exact interaction. Its `MessagePresses` guard uses the
platform's click count to distinguish subsequent clicks from independent input. Extend that approach to the upload
strip, including its counterpart in chat where dismissal moves other content under the pointer.

This fits the maintainer's decision on stray clicks. It doesn't require delaying dismissal or changing how ordinary
terminal selections work.

#### What the user would still run into

Someone deliberately clicking the newly exposed text at the same spot sufficiently quickly might need to click again.
Conversely, a second click sufficiently late counts as new input. Farhelm cannot distinguish those intentions from the
timing and position alone.

A drag starting on the message text should continue to select terminal text as it does today.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q1: C, first answer

#### As the user

I drop a file into a terminal while the agent is waiting on a question, so Farhelm shows the uploaded path in the strip
floating over the bottom of the terminal. I click Copy to put that path on my clipboard, then click Dismiss to clear the
strip so I can paste it. If I accidentally double-click Dismiss, the first click collapses the strip and the second
click hits the terminal text behind it—selecting a random word and silently copying it to my clipboard. When I press
Paste, I get a random word instead of the uploaded path, and the strip showing that path is already gone. I want
double-clicking Dismiss to just dismiss the strip without touching the terminal underneath or overwriting what I just
copied.

#### Decision

Plan a small follow-up (or fix directly) so that after Dismiss clears the upload strip, any follow-on clicks of that
double-click are absorbed and never select terminal text, overwrite the clipboard, or trigger anything underneath.

#### Why

Clobbering a path the user just copied—right after collapsing the only place that showed it—is a sharp everyday trap,
and the maintainer already ruled that stray double-clicks should be ignored unless fixing them is hugely complex. Here
the complexity is tiny. Contrary to the plan report's concern about changing all fresh-input handling, both terminals
and direct-agent views already mount `MessagePresses::guard()` (`terminal/disclosure.rs`, drawn in `attached.rs` and
`direct_agent/links.rs`) right between the surface and its floating messages to absorb `click_count > 1` after a
dismissal while letting fresh single clicks pass through. Wiring the upload strip's Dismiss into that existing guard
reuses the same pattern cleanly.

#### What the user would still run into

If you click Dismiss and then deliberately click the exact spot underneath faster than double-click speed, that second
click is ignored and you have to click once more. This is necessary because the operating system reports both as a
double-click, so Farhelm cannot tell them apart.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q2: A, first answer

#### As the user

I import my configuration on a new computer. If the file is wrong, too big, or something is busy, I want the real
reason. From what I found, I already get it. For uploads, I can't think of an ordinary situation where the app's own
login is refused for a file while the rest of the app keeps working.

#### Decision

Leave both as they are. Imports already show their real refusal reasons, and the login case isn't something a user would
realistically meet.

#### Why

The brief's claim about imports doesn't hold up. The helm receives the whole configuration file before it checks
anything, both when it first inspects the file and when it imports it. Every ordinary refusal therefore comes after the
upload has finished, so there are no unread bytes to lose the answer. The one early refusal is for a file over 64 MiB,
and the app checks the size itself and says so before sending anything. The plan and report repeat the same mistaken
concern.

The app's login is created at each launch and lasts as long as the helm process. The local address check exists to
refuse web pages, not the app. If either refused the app, everything else in the window would fail too, and an upload's
wording would be the least of it. Changing how those security checks handle unread data would add risk for no visible
gain.

#### What the user would still run into

A large upload refused by the login or local address check can say the connection was lost. Nothing fundamental requires
that. Removing it would take the same discard step in front of those checks. A typical user wouldn't meet it, because
the app always sends a valid login from the right address.

#### Doubts

I read the import path but didn't run it.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I'm moving my configuration to another Mac. If Farhelm refuses the file because something is still running, I want to
know what to finish before retrying. A connection error would be particularly worrying during an import because I
wouldn't know whether my existing configuration had changed.

I can't find an ordinary way for that particular refusal to disappear while the file is still being sent.

#### Decision

Leave both paths alone. Keep reporting specific import refusals and preserve the existing checks on requests reaching
the helm.

#### Why

The brief conflates two different kinds of transfer. Both configuration inspection and import receive the complete
bundle before checking its contents, digest, version or current blockers. The desktop refuses files exceeding 64 MiB
before sending them. Even the import query error is handled after body extraction.

The upload handler, by contrast, can get a host refusal while it is still forwarding bytes. That's why its new handling
matters.

The remaining early checks apply to both kinds of request. The desktop embeds its helm and uses a credential valid for
that process's lifetime. There's no ordinary login expiry. Its client also constructs the expected loopback address
directly. Spending resources reading rejected requests would buy little for desktop users.

#### What the user would still run into

A broken desktop connection that also triggers an early request rejection could obscure the specific rejection. Bounded
handling of rejected requests could improve that diagnosis. It would take a malfunction of the app's own connection
setup, so I consider it small.

A genuinely lost answer can still leave an import's outcome uncertain. Reading discarded request bytes wouldn't resolve
that.

#### Doubts

Reconsider if import validation ever starts before the entire bundle arrives.

Option: A Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I cannot come up with a realistic situation where someone using Farhelm hits either case. When I import a configuration
file that is over the 64 MB limit, Farhelm checks the file size before sending it and immediately tells me it is too
large. When I import a file under that limit that is malformed, from a different version, or blocked by a busy host,
Farhelm reads the whole file before rejecting it and shows the real refusal reason. And because Farhelm's desktop app
runs its own private local background service with a credential created when the app starts, my local login never
expires mid-upload and I never hit the web-browser safety check in normal use.

#### Decision

Leave both configuration imports and pre-handler upload rejections as they are.

#### Why

Checking the code disproves the brief's first premise: `post_bundle` (`farhelm-helm-client/src/transfers.rs`) rejects
files over `MAX_BUNDLE_BYTES` locally before opening HTTP, and both `config_routes::inspect` and `config_routes::import`
(`farhelm-helm/src/config_routes.rs`) extract `body: Bytes` (with `Query` wrapped in `Result`) before running any
validation or refusal. Every handler-level refusal therefore happens with zero unread bytes left on the connection, so
the refusal reason already arrives reliably. That leaves only pre-handler middleware (`auth::require_device_session` 401
and `middleware::require_loopback_origin` 403). Because `run_embedded` mints one in-memory credential for the desktop
process lifetime and always uses its own `127.0.0.1` loopback address, ordinary desktop use never triggers those
layers—and spawning background drain tasks for unauthenticated or cross-origin browser requests would weaken a security
boundary for no user benefit.

#### What the user would still run into

None.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q3: A, first answer

#### As the user

My Mac's Downloads folder is on a network drive. I download a file from a session. Either it works, or Farhelm tells me
it couldn't confirm the download mark and removed the file. In the second case I'd be irritated, but I'd know what
happened, and the original is still on the host. Few people keep Downloads on a network drive.

#### Decision

Accept it as it is. Downloads to such drives either work or fail with a clear reason, and Farhelm should revisit this
only if someone reports a problem.

#### Why

Before this change every save to these drives was refused, so the worst ordinary result is about what users had before.
The automated tests cover the decisions Farhelm makes, including a missing mark and a failed removal.

The maintainer has said not to recommend manual tests unless something is extraordinarily risky and has no automated
tests. This is neither. They also accepted this exact caveat at planning.

Automated checks against a real share would mean building and maintaining a Mac file server setup for a rare case. One
server's result also wouldn't settle how others behave.

#### What the user would still run into

- On a drive that drops the mark, every download fails. Removing this would take a different way to save there, or
  saving elsewhere. It is small because it needs an unusual Downloads location and a drive that misbehaves, and the user
  is told.
- On such a drive, a crash at exactly the wrong moment can leave an unmarked file. Farhelm can only check the mark after
  the file is in place. This needs a crash on top of an already rare setup.

#### Doubts

Nobody knows how common drives behave. If popular ones drop the mark, people using them can't download at all, and that
would deserve a fix.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

My Mac's Downloads folder is on a network drive. I download a file from a session. Either it arrives with the usual Mac
warning attached, or Farhelm says it couldn't confirm the mark and removed the file. The original is still on the host.
I would never notice the brief moment when Farhelm holds the name with an empty file. To be hurt by it, I'd need another
program to write that exact name at that moment.

#### Decision

Accept the caveat as it is. Downloads to these drives either work or fail with a reason, and Farhelm should revisit this
if someone reports a problem.

#### Why

The automated tests cover Farhelm's side, and the maintainer has said not to recommend manual tests in cases like this.
An automated Mac file server would be costly and would show how only one server behaves.

The overwrite risk is real, but none of the options here would change it. The maintainer accepted it today for exactly
these drives, as recorded in the spec history. They had already accepted it for drives without hard links. The
alternative considered then was a rename that refuses to overwrite, which reportedly doesn't work on some Mac drives.

#### What the user would still run into

- A drive that drops the mark fails every download, after the whole transfer. Avoiding that would take an early trial
  with a small file. It is small because the setup is unusual and the user is told.
- Another program's file can be lost if it writes the same name in that brief moment without checking whether the name
  is taken. Programs that check are safe. Avoiding it would take a different way to save, or refusing these drives
  again. A typical user wouldn't meet it.
- A crash at the wrong moment can leave an empty file, or an unmarked one if the drive drops marks.

#### Doubts

My instructions say that losing something the user made is never small. Read literally, that supports B. I don't apply
it here because the maintainer already accepted this exact loss, and this question doesn't reopen it.

#### What changed

B is right that my first answer should have listed the overwrite risk, and I've added it. It doesn't change my rating.
Asking the maintainer again would repeat a decision made today, with no new fact.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

My Downloads folder lives on the office file server. I click a file in a remote session and expect to find it there with
the usual Mac protections. If the drive can't preserve those protections, I want Farhelm to tell me and leave the
original available on the host.

I'd be disappointed to wait for a large download only to discover that every save to this drive fails.

#### Decision

Accept the unverified SMB and NFS caveat. Keep checking each saved file and refusing to open anything whose download
mark cannot be confirmed.

#### Why

Checking the actual saved file is more useful than knowing that one particular server configuration worked before
release. The automated tests cover preservation, missing marks, unsuccessful verification, failed removal and Quit
during cleanup. There is also a Mac-specific attribute test, although the reported runs didn't exercise it.

A local Mac filesystem needn't store marks separately. Maintaining a representative network-share setup would cost
substantially more, and one successful configuration would establish little about others. The maintainer has already
accepted this uncertainty and the associated publication risks.

#### What the user would still run into

An incompatible drive may reject every save after the transfer finishes. A preliminary trial with a temporary file could
catch consistent incompatibility earlier.

The existing save method can briefly expose unmarked contents, leave a file after a crash, or lose another program's
simultaneous write to the reserved name. Testing cannot eliminate those risks. Avoiding them outright would require a
safe way to publish the file and its separate mark together, or refusing these drives again. I wouldn't describe
possible loss of another writer's work as small.

#### Doubts

Evidence that a common share configuration consistently loses the mark would justify revisiting compatibility.

Option: A Confidence: confident Limits: avoidable

### Q3: B, final answer

#### As the user

My Mac saves downloads to a network drive. If Farhelm can't preserve the Mac's download warning there, I want it to
refuse the save and explain why. I'd also expect it to leave files belonging to other people using that drive alone.

#### Decision

Accept the unverified SMB and NFS compatibility caveat. Revisit it if users encounter trouble saving to those drives.

#### Why

The check after every save gives users protection on their actual drive. The automated tests cover what Farhelm does
when the mark survives, disappears or cannot be checked. Testing one real share would establish compatibility with that
particular setup.

The maintainer explicitly accepted the simultaneous-writer risk when extending reserve-and-replace to these drives.
Neither proposed verification option eliminates that risk. Eliminating it would require a different way to publish the
marked file safely or refusing downloads on these drives again.

#### What the user would still run into

Some drives may consistently refuse downloads after the whole file arrives. Automated testing against representative
shares could identify affected configurations sooner. This uncertainty is small because it requires a particular
combination of Downloads location and filesystem behavior.

A crash can leave an empty or unmarked file. Another program writing to the exact reserved name during replacement can
lose its work. That remains a serious, previously accepted limitation of the save method under all three options.

#### Doubts

None about the verification decision.

#### What changed

I previously charged the verification decision with the risks of the save method itself. The distinction matters here.
Testing whether a share preserves the mark wouldn't prevent a concurrent overwrite. I still consider losing another
writer's work serious, but the additional uncertainty from foregoing these compatibility checks is small.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

If I use a Mac whose Downloads folder sits on a network drive (such as SMB or NFS) that supports hard links while
storing macOS's download warning in a separate companion file, Farhelm previously refused every download there after
transferring the whole file. Now Farhelm saves the file by reserving the name, replacing it, and checking afterward that
macOS's download warning is still present. If my network drive keeps the warning, downloads work again with normal macOS
protection. If my drive drops the warning, Farhelm deletes the file and refuses the save rather than silently leaving an
unwarned file behind.

#### Decision

Accept the unverified real-Mac SMB/NFS caveat as it stands, relying on the automated tests and the fail-closed
post-rename check, and revisit only if real-world use hits a problem.

#### Why

The maintainer already set the rule against recommending manual tests unless a change is extraordinarily risky and lacks
automated coverage, and accepted this exact caveat during planning. Here the logic is well covered by automated tests
(companion detection, I/O error refusal, post-rename removal, Quit waiting through removal, and naming the file if
removal fails), and the failure mode on an uncooperative share is fail-closed—the same failed download those drives
already got before—not silent loss of the download warning. Building automated SMB/NFS CI on `macos-latest` runners
(Option C) would require fragile local share plumbing that still wouldn't cover the wide variety of real SMB and NFS
server implementations.

#### What the user would still run into

We do not yet know which real macOS SMB or NFS servers preserve the companion mark across rename versus fail closed
after transferring the file (and a crash, force-quit, or failed deletion in the brief moment before removal on a
mark-dropping share can leave an unmarked file, though a failed deletion warns by name not to open it). Verifying on
real Mac shares would avoid the uncertainty, which is small given how rare hard-link-capable network Downloads folders
are and the fail-closed check.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

If I keep my Mac's Downloads folder on an SMB or NFS network drive that stores macOS's download warning in a separate
companion file, Farhelm previously refused every download there after transferring the whole file. Now it saves via
reserve-and-replace and checks afterward that the warning held. If the drive keeps the warning, downloads work again
with normal Mac protection; if the drive drops it, Farhelm removes the file and tells me the save failed.

#### Decision

Accept the unverified real-Mac SMB/NFS caveat as it stands, relying on the automated tests and the fail-closed
post-rename check, and revisit only if real-world use hits a problem.

#### Why

Before this change, every save to these drives failed; now they either work safely or fail closed with an explanation.
Automated tests cover companion detection, I/O errors, missing marks, Quit waiting through cleanup, and failed removal.
The maintainer already ruled against manual tests unless a change is extraordinarily risky without automated coverage,
and explicitly accepted this caveat and its reserve-and-replace tradeoffs when approving `pf-080` (`R-4NRBB`).

Member B's concern about another program losing a simultaneous write to the reserved name is real in principle, but
neither manual nor CI testing on a Mac can remove it: macOS offers no atomic exclusive step that publishes a file and
its AppleDouble companion together on SMB/NFS. The only way to eliminate that window is to refuse these drives
completely, which the maintainer already rejected.

#### What the user would still run into

- **Reserve-and-replace window:** A program that overwrites the just-reserved name without checking in that brief moment
  can lose its file, and a crash right then can leave an empty or unmarked file. This is necessary on macOS to support
  these drives at all, and was already accepted in `R-SH24Q` and `R-4NRBB`.
- **Unverified servers and late refusal:** We do not yet know which real SMB/NFS servers keep the mark, and a
  mark-dropping share still transfers the file before failing closed. Avoidable via real-Mac testing or a pre-transfer
  probe; small given how rare hard-link-capable network Downloads folders are and the fail-closed check.

#### Doubts

None.

#### What changed

Held Option A, `confident`, and `Limits: small`. Member B's strongest argument—that losing another writer's file isn't
small—does not make Q3's decision `avoidable`: no Mac test can remove that window, macOS lacks an atomic
companion-preserving exclusive publish on SMB/NFS, and the maintainer already accepted that exact window for `pf-080`
rather than refusing these drives outright.

Option: A Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

Refused uploads now tell me why, and a successful download no longer looks like an error. Leaving a session during a
copy tells me it was cancelled. Uploaded paths stay until I dismiss them. The things I'd still want are seeing downloads
in progress and having uploads finish when I switch sessions.

#### Decision

Nothing more is needed beyond the double-click fix in Q1.

#### Why

I read the plan, the report and the main parts of the code changes, and found no further problem that needs a decision.
The larger gaps already have their own plans: a list of active downloads, and uploads that continue in the background.
Unclear wording when a host's connection drops during a transfer is already in the review queue.

The report's other notes are behaviors the plan chose openly, or items the landing completed.

#### What the user would still run into

- Dismiss clears every message, including a path I haven't copied yet. Separate buttons for each line would avoid that,
  at the cost of a busier strip. It is small because I chose to dismiss, the button's help says it clears all messages,
  and the file itself stays on the host.
- Leaving a session cancels a copy of a file's contents. Finishing it in the background could overwrite something I had
  since copied in another app. It is small because Farhelm tells me, and I can copy again.
- Downloads show no progress, and uploads stop when I switch sessions. Both are avoidable and already planned, so they
  need nothing new from this review.

#### Doubts

I didn't read every changed line or run the app, so I could have missed a bug that the reviews also missed.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I download a program to my network drive and Farhelm says the download failed. In a narrow window, the message is cut
off before "Don't open this file." Later I find the file in Downloads, assume it's fine, and open it. Farhelm knew
better and tried to tell me, but I never saw the part that mattered.

#### Decision

Put the warning first. When Farhelm can't confirm the mark and can't remove the file, the message should start by
telling me not to open it and name the file, then give the reasons. Nothing else is needed beyond this and Q1.

#### Why

I checked B's facts and they hold. The line over a terminal or chat shows about two and a half lines of text and hides
the rest. The current message runs to more than 200 characters with an ordinary path. It fits in a wide window, but can
lose its ending in a narrow one or with a long file name.

This is rare, since the drive must drop the mark and then also refuse to delete the file. Still, it is a security
warning, and moving one sentence is about as simple as a fix gets. An automated test can check that the warning comes
first.

I wouldn't add B's persistent notice for this one failure. It needs its own way to recognize and route this outcome,
which is too much for something this rare once the warning leads.

#### What the user would still run into

- The end of the message, with the technical reasons, can still be cut off. The persistent notice would avoid that. It
  is small because the instruction and the file's name come first.
- The message goes away at my next click in that view, like other download failures. The same notice would avoid it. It
  is small because this failure is so rare and the warning is the first thing shown.
- If Farhelm crashes before it can report the failure, there is no warning. That is necessary.

#### Doubts

A very long path could still fill the visible lines, though the instruction before it would show. A sensible person
could want the persistent notice because this is a security warning.

#### What changed

B found something I missed. I had checked that the warning existed, but not whether someone could read it. The clipping
is real and the fix is tiny, so I moved from A to B, with a smaller fix than B proposes.

C's point that the message names the file is true, but it doesn't help if the instruction is cut off.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I download a file to a network drive while keeping the session open. Farhelm says the download failed. Later I find a
complete file in Downloads and assume I can open it.

If Farhelm actually left that file behind without confirming the Mac's normal protections, I need to see that warning
even when the filename is long or my window is narrow.

#### Decision

Give a download that couldn't be verified or removed a persistent red warning even when I'm looking at the originating
session. Lead with “Don't open this file” and make the full saved path available.

#### Why

The new cleanup error contains the right information, but its most important instruction comes last, after the full path
and two error descriptions.

For a visible session, `download_ended` sends that error to the ordinary status line. `message_frame` caps its height at
54 pixels and hides overflow. Clicking the line dismisses it. A long error can therefore hide the warning completely.
The automated failed-removal test checks the error string, which doesn't establish that someone can read it.

Farhelm already has persistent, scrollable notices for background failures. Give this particular outcome a distinct
identity so both foreground and background saves use that presentation. An automated layout check with a long path would
cover the missed case.

The other reported leftovers don't warrant additional work here. In particular, configuration exports are assembled
before transmission, so an interrupted export doesn't have the same remote-file read ambiguity as a contents copy.

#### What the user would still run into

A crash before Farhelm knows cleanup failed can still prevent any warning. No presentation change can report an outcome
the app never received.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: B, final answer

#### As the user

Farhelm says a download failed, but later I find the complete file in Downloads. I might reasonably assume the transfer
succeeded despite the error and open it.

If Farhelm couldn't confirm that the file has the Mac's normal download protection and couldn't remove it, that's the
most important thing I need to know. I should see that warning even with a long filename or a narrow window.

#### Decision

Give a download that couldn't be verified or removed a persistent, scrollable red notice, including when its session is
visible. Lead with “Don't open this file” and identify the exact saved file.

#### Why

The failed-removal error puts the instruction last, after the full path and two error descriptions. The foreground
status line clips everything beyond 54 pixels. Clicking it dismisses it. The user can therefore miss both the warning
and the fact that a file remains.

The existing automated test establishes that the error contains the warning. It doesn't establish that the user can read
it.

Farhelm already has persistent notices for background failures. Distinguishing this particular outcome and using that
presentation everywhere would address the problem without changing ordinary download errors. An automated layout check
with a long path would cover the missing case.

#### What the user would still run into

A crash before Farhelm determines that removal failed can prevent it from reporting that outcome. A warning cannot
describe a failure the app never learned about.

#### Doubts

None.

#### What changed

I retain my recommendation. The others correctly observed that the error names the file and that the written rule covers
failed removal. The verified clipping behavior explains why those facts alone don't establish that the warning reaches
the user. This is worth fixing even though the underlying failure requires unusual circumstances.

Option: B Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

Walking through everything that landed—Mac downloads on companion-file drives, large uploads showing the host's real
refusal reason, cut-short file copies naming a possible host disconnect, neutral banners for successful background
downloads, red notices when leaving a session or losing a host interrupts a file copy, clearer mixed folder-drop
messages, and Copy and Dismiss on the upload strip—everything behaves consistently and truthfully. Apart from
double-clicking Dismiss (covered in Q1), nothing leaves me stuck, misled, or silently losing data.

#### Decision

Nothing else needs a fix, follow-up, or decision beyond Q1.

#### Why

All seven planned items landed with solid test coverage and clean cleanup of the queue entries, TODOs, and changelog
fragments. The whole-stack review already caught and fixed the subtle edge cases (a scrolled-away focused Copy button
now reveals before copying, reset callback ordering stays silent, and failed mark-removal warnings name the file). The
landing monitor's one unreviewed edit—updating `R-4NRBB`'s summary in `CONTRACT/file-links.md` to mention that a failed
removal can leave an unmarked file—matches the rule's detail and `downloads.rs` accurately. Keeping cut-short
configuration exports on the helm-connection error is also right, since exports come directly from the embedded local
helm rather than a remote host.

#### What the user would still run into

Clicking Dismiss clears every message in the upload strip at once—including an uncopied uploaded path standing beside an
error—and shown paths still require Copy and Paste (no Insert button) and disappear if you quit Farhelm. Both are
avoidable with per-line dismiss or an Insert action, and small because Copy is right beside each path and paths are
normally used immediately.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I click a file link in my open session to save it to a Mac network drive, stay in that session, and see a brief gray
error line at the top of the terminal saying the download failed. Because the path and error text are long, the crucial
warning at the very end—"Don't open this file"—is cut off before I ever see it, and my next click in the terminal makes
the line vanish. Later I spot the complete file sitting in Downloads and open it, unaware that macOS's download warning
is missing.

#### Decision

Plan a small follow-up so that when Farhelm fails both to confirm macOS's download warning and to remove the resulting
file, it shows a persistent red top banner even in the active session, leading with "Don't open this file" and showing
the full saved path. Nothing else beyond Q1 needs follow-up.

#### Why

Even though this failure requires a rare combination (a companion-file drive dropping the mark and unlink also failing),
it is a broken security boundary where Farhelm explicitly promises to warn the user not to open the file (`R-4NRBB`).
Checking the code confirms Member B's catch: `downloads.rs` puts `"Don't open this file."` at the very end after the
full path and two error descriptions, and for a visible session `download.rs` routes it to `message_frame`
(`disclosure.rs`), which caps height at 54 px with `.overflow_hidden()` and dismisses on the next click. Reordering the
message to lead with the warning and signaling this specific outcome (for example via a response header, as uploads
already do) so the GUI posts it to the existing scrollable, persistent red top banner is small, local, and ensures the
warning is actually readable.

#### What the user would still run into

- If Farhelm crashes or is force-quit before cleanup runs or reports back, no warning can be shown (necessary).
- For the rest of the landed plan, Dismiss still clears all upload-strip messages at once and shown paths still require
  Copy and Paste and clear on quit (avoidable; small, already weighed).

#### Doubts

None.

#### What changed

Changed from Option A to Option B (`confident`, `Limits: small`). Member B caught a real security-warning bug I missed:
`message_frame`'s 54 px `.overflow_hidden()` silently clips `"Don't open this file."` in the foreground session,
undermining the exact safeguard this plan added. Fixing the wording order and routing that one failure to the existing
persistent red banner is small and clearly worthwhile.

Option: B Confidence: confident Limits: small
