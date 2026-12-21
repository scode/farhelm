### Since the last review

A pending approval in an Antigravity (ACP) session could fall below the window while you dictated. A shortcut could then
approve an answer you couldn't see. The recording bar now shares the available space with the request and your draft.
Recording stays available while a request waits. Details shrink first. If the answers still need to scroll, a shortcut
reveals a hidden answer and a fresh press chooses it.

The four drafts are still in order. The preferences patch (#5835) is unchanged. The capture PR (#5836) clarifies the
Linux shortcut limit and corrects an error message. The delivery PR (#5839) keeps paused audio if a microphone change
can't find the original session, and the controls PR (#5843) fits recording beside approvals. The rebase brought in the
new transcript and permission layout. I kept both changes to the session view rules. No other conflict needed a fix.

### What this was about

On macOS you can send a spoken prompt to the agent in the main session tab. Hold Right Option and release to send, or
tap it to talk hands-free and press again to send. Wait for the green **Listening** indicator. The microphone can take
time to open, so the indicator waits for actual audio. Escape or Cancel discards the recording.

### Things you should know

- Farhelm uploads a WAV file to the session host and gives the agent a short instruction with it. You need an agent and
  model that can use audio. Farhelm does no transcription. At ten minutes of audio it stops and uploads.
- **Automatic Enter can still approve an action.** If the terminal agent reads as waiting when the upload finishes,
  Farhelm shows the uploaded path and types nothing. If its status is unknown, Farhelm pastes without Enter. A wrong
  reading can hold back a prompt or miss a permission question and let Enter accept it. This check never blocks your own
  keystrokes.
- **After a supervisor restart, the last known status can still allow Enter.** Farhelm uses the status in the session
  list, ignoring the blocked mark. If it still says idle while the supervisor is checking again, the recording can go to
  an agent that's now asking for permission. The landing monitor accepted this risk on your behalf and recorded it for
  you to revisit.
- On Linux the default Right Option shortcut does nothing. Linux can't distinguish which side you pressed. A configured
  function key or chord displays the macOS requirement.
- During dictation Escape closes a microphone menu first. With only the slash menu open, Escape cancels recording and
  leaves the menu and draft alone. Wait half a second before pressing Escape again to close that menu.
- **A paused prompt can keep a billed sandbox awake indefinitely.** Recording counts as activity from the time the
  microphone starts opening, including time spent choosing a replacement input. Pauses don't count toward the audio
  limit. Cancel or press Escape to discard it. Ending the recording or disconnecting the app releases the hold and
  restarts the full idle interval. Manual or external suspension discards the recording with a notice.
- Supervisors need an update to connect. The landing decision explicitly required a protocol bump even though the new
  message only travels between the app and its embedded helm.
- As agreed, a terminal keeps accepting typing during hands-free recording. Typing before you finish recording can leave
  text on the line that Enter will submit with the voice prompt. Typing or opening a dialog during the upload suppresses
  Enter. Switching away prevents typing into the wrong terminal. Shell tabs never accept voice prompts. In Antigravity
  (ACP), an existing draft or pending approval prevents automatic submission. The recording appears as a removable
  attachment in the draft. Your text stays intact. Farhelm adds the preamble unless you're composing a character, in
  which case it tells you it left the preamble out. Resolve any approval, review the draft and press Enter to send.
- In Settings → General → Voice you can change the shortcut, microphone and instruction. Export carries the shortcut and
  instruction. Import leaves the receiving helm's microphone choice alone. Farhelm won't substitute a different
  microphone for a missing one. A shortcut reserved by a newer build can cause it to reject an older export.
- If switching inputs fails, choose an input to resume with the earlier completed segments. A failed stream's partial
  audio is discarded to avoid sending a truncated prompt. Stopping immediately can also lose the tail of a 20 ms buffer
  because waiting to fill it could capture speech after release. If macOS can't confirm shutdown, Farhelm warns you even
  after cancellation.

### Open questions and possible follow-ups

No product decision is pending. The remaining check needs a Mac with a microphone, a physical keyboard and the installed
app. Try the first permission request, holding Right Option, switching and disconnecting microphones, then listen to the
uploaded file. The disposable Mac had no audio input and the unbundled debug executable deliberately refuses capture
without the app's microphone usage description. The automated tests use simulated audio for those transitions. Model
interpretation also remains untested because it depends on the selected agent and service.

The Settings, keyboard shortcuts and session guides need a separate docs refresh under the repository's docs policy. The
Tensorlake guide also predates idle suspension. That separate docs issue came up in review. The Voice page keeps its
gauge icon because the app's current icon set has no microphone.

### The PRs

- [Save dictation preferences and install the microphone usage description](https://github.com/scode/farhelm/pull/5835/changes)
- [Capture microphone audio and distinguish left and right modifier keys](https://github.com/scode/farhelm/pull/5836/changes)
- [Send recordings to the original agent and protect existing input](https://github.com/scode/farhelm/pull/5839/changes)
- [Show recording status and let users choose the microphone and shortcut](https://github.com/scode/farhelm/pull/5843/changes)

### Checks run, reused and skipped

This round on Linux, the recorded tests ran with four nextest slots and zero retries.

- `cargo nextest run -p farhelm-helm --lib -E 'test(voice_recording)'` passed both tests at 957359fc
  (8604b6b2-c15e-4a40-9e7a-b97149b3390c). Replacing the desktop connection restarts the idle interval even if the old
  client never sends a stop. Later changes left this code and its fixtures alone.
- Four focused `cargo nextest run -p farhelm-gui --lib` tests passed (04ed3245-97e3-4150-b51a-61e50ef6efbd). The sources
  changed while dependencies built, so I repeated all four in the next run. At afa59ecf,
  `cargo nextest run -p farhelm-gui --lib` selecting direct_agent, voice and recording focus order passed all 584 tests
  (c4497397-dd12-4af3-a6f4-f55793af374a). They include the minimum window with wrapped answers, warnings and uploads, a
  shortcut aimed at an unseen answer, and Escape with the slash menu open. The recorder summary found all four runs.
- After the two message fixes at 9b10eaa8,
  `cargo nextest run -p farhelm-gui -p farhelm-desktop --lib -E 'test(voice) | test(direct_agent)'` passed all 586
  selected tests (fd94893b-c8fd-438a-ba29-8104ab4b3e62). I repeated the formatting and repository checks. The message
  inside the macOS capture code was reviewed by inspection because the Linux build excludes it.
- At afa59ecf, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`, `dprint check` on
  the changed Markdown and the instructions, changelog, test delay and spec checks passed. The instruction checker
  warned about an archived citation. I repeated the spec and Markdown checks after adding the approval rule to the
  recording module's manifest at 46c7f592. The spec checker reported 407 warnings, none on that manifest. I reused the
  runtime and Clippy results for that revision because only that reference changed. The two later string edits don't
  affect Clippy coverage.
- I skipped the full workspace tests and another Mac run because the changes are in the shared layout and recording
  controller, and the only native edit changes an error message. The saved screenshots don't show a pending request with
  a recording, so I kept the existing images.

I reused the previous Linux `cargo nextest run --lib` selection at 9f58b54e for unchanged preferences, imports, channel
and idle timer coverage (167 passed, 4416a3ff-b145-44a6-8421-f6cd229e2b29). The tests simulate microphone input and use
a controlled clock instead of provisioning a billed sandbox. The dependency changes were checked with cargo-deny and
`farhelm-desktop --licenses` at c6a4c61e. This round added no dependencies.

The original macOS results cover native capture setup and keyboard support. They predate the new recording layout and
messages. The landing monitor regenerated the Settings screenshots after idle suspension landed.

- Native Apple Silicon macOS 26.6.2 at 3b8d81dc, `cargo build --locked -p farhelm-desktop -p farhelm` and
  `cargo build --locked -p farhelm-desktop --features agent -p farhelm -p farhelm-fixtures` passed. The bridge built
  with `cargo build --locked --manifest-path vendor/gpui-agent/Cargo.toml -p gpui-agent-cli --target-dir target`. The
  debug build emitted one warning. `cargo test --locked` passed 72 voice and session bar tests
  (90cc9f00-fb67-4ae5-b78a-4e4402fd5d15). `python3 -B scripts/gui-e2e-smoke.py --no-build` passed 48
  (4942a890-b5ce-4a88-9dc7-4fd6b8a2ec6c). One keyboard navigation test skips because a Mac click leaves the actions
  button unfocused. A prior job timed out while compiling (5e9b40c7-df4b-4172-b3a1-f21821ec5cec). That record is
  incomplete. Running the builds in sequence with a longer timeout succeeded. All three Mac records on this revision
  lack a source fingerprint because the checkout came from an archive. I verified its Git tree against 3b8d81dc before
  building.
- On d35b9ae3, `scripts/gui-agent.py` (b4279fdc-f0a1-4e79-b58a-23046af6926e) showed System Default on a Mac without an
  input. Rebinding Right Option to F5 reached the expected warning about running outside Farhelm.app. Subsequent changes
  left those controls and the check for a bare executable intact.
- Linux at 3b8d81dc, `cargo nextest run --lib` across the desktop, GUI, protocol and helm passed 486 selected tests for
  voice, preferences, configuration bundles, Settings, shortcuts and selectors (8a67a6bd-6e4a-41f5-aa86-a808337a8acd).
  `python3 scripts/check-gui-goldens.py --update` passed (a84245e5-cff9-429c-9f90-f1efe7c989df). I inspected 104 changed
  images and the six revised for copy.
- Earlier `cargo nextest run -p farhelm-gui --lib` failures (e9829d1f-0d3f-4801-be5f-057c40d51ff7,
  64242339-65aa-43f3-86fc-b822c7703926) reproduced in short Settings windows and a test with a pending preference write.
  I fixed those fixtures. For `python3 scripts/check-gui-goldens.py --update`, I corrected a scene selector
  (3ce1bc28-d1ec-44d5-afcd-11b5f816003b) and fixed the screenshot fixture waiting for a redraw
  (59582537-a99e-4147-8883-a8e63c35db0e, 90fc10c4-e5ec-47ff-9d53-43a6cc77cc59, bd92faf3-7d1c-48e0-856a-bbc0828071cc).
  The first `scripts/gui-agent.py` attempt (28651f37-a4dd-41f3-8292-f64855104397) needed its scratch parent created
  before launch.
- Reused Linux `cargo nextest run --lib` at de2087e9 for 120 voice, action, drag, sweep and interaction tests
  (f0a0bc23-83d9-4ce5-9db1-90d149b7b674). The shortcut interception path stayed unchanged. The installer stayed
  unchanged after c410f5b2, where `bash scripts/test-install-sh.sh` passed 560 checks
  (1159b98a-33a6-4b91-bee0-9fb05e29b011).
- Formatting, crate layering, agent instructions, test delays, changelog and spec checks passed with nonfatal warnings
  in the instruction and spec checks. I skipped the full workspace suite because the selected tests cover the changed
  areas and the native smoke exercised the app.

### Review gate

In the first round each PR received an independent Opus 5.5 high review. The whole stack was reviewed, then verified via
delta review. Fixes include preserving Option-drag selection, warning when microphone shutdown is uncertain and keeping
repeated shortcuts out of the terminal while a prompt finishes. I addressed all 16 points from the Gemini wording review
and checked those edits locally. In particular, a failed microphone switch now distinguishes lost audio from the earlier
audio you can still send.

The previous round repeated Opus review on three PRs and fixed the missing Cancel button for paused recordings. All four
spec reviews passed at 7bab7e08, followed by six local wording fixes.

This round the preferences and capture PRs retained their earlier reviews. I verified the Linux shortcut clarification
locally. Fresh Opus 5.5 high reviews of delivery and controls led to keeping paused audio when the session can't be
found during an input switch and testing that a hidden answer can't be approved. Those reviews consulted selected rules.
Separate spec reviews covered the changes to both PRs and a further review verified the added link between recording and
the approval layout rule. All four whole-stack spec reviews passed at 46c7f592. Gemini 4 Neon reviewed the in-app text
at high effort. I corrected two messages and verified them locally. A failed microphone lookup no longer suggests
choosing an input the picker can't list, and the recording error now mentions resuming a suspended host.
