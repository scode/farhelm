### Since the last review

The landing monitor sent the stack back after idle auto-suspend landed and review found that automatic Enter could
answer a permission question. It chose to keep the sandbox awake during recording and check agent status when the upload
finishes. Both decisions are recorded for you to revisit. The four PRs are still in order. The preferences and upgrade
tests changed in #5835. The Mac audio code in #5836 only moved with its base. The recording and delivery changes are in
#5839, and the controls and picker tests changed in #5843.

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
- **A paused prompt can keep a billed sandbox awake indefinitely.** Recording counts as activity from the time the
  microphone starts opening, including time spent choosing a replacement input. Pauses don't count toward the audio
  limit. Cancel or press Escape to discard it. Ending the recording or disconnecting the app releases the hold and
  restarts the full idle interval. Manual or external suspension discards the recording with a notice.
- Supervisors need an update to connect. The landing decision explicitly required a protocol bump even though the new
  message only travels between the app and its embedded helm.
- As agreed, a terminal keeps accepting typing during hands-free recording. Typing before you finish recording can leave
  text on the line that Enter will submit with the voice prompt. Typing or opening a dialog during the upload suppresses
  Enter. Switching away prevents typing into the wrong terminal. Shell tabs never accept voice prompts. A directly
  integrated agent gets an attachment and text. An existing draft or pending permission question prevents automatic
  submission.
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
Voice page keeps its gauge icon because the app's current icon set has no microphone.

### The PRs

- [Save dictation preferences and install the microphone usage description](https://github.com/scode/farhelm/pull/5835/changes)
- [Capture microphone audio and distinguish left and right modifier keys](https://github.com/scode/farhelm/pull/5836/changes)
- [Send recordings to the original agent and protect existing input](https://github.com/scode/farhelm/pull/5839/changes)
- [Show recording status and let users choose the microphone and shortcut](https://github.com/scode/farhelm/pull/5843/changes)

### Checks run, reused and skipped

This round used recorded Linux `cargo nextest run --lib` selections.

- Preferences, imports and migrations passed 10 tests at 791d1b12 (fa96b0a1-bf47-45a6-a687-c09bb8b80e98).
- Voice, channel, idle timer, migration and protocol checks passed 153 tests at 566965ec
  (221ac3d4-eb5d-44b7-a045-0b32d5e9fd52), 166 with controls and the session switch regression at 4d80a3a6
  (5ae5ec86-f273-4819-8362-a264a9939600) and 167 with details bar navigation at 2ec6a701
  (53a6bd49-f01b-466d-9883-e740d09eec89). The tests use simulated microphone input and check the helm's activity
  counters and clock without provisioning a billed sandbox.
- After restoring Cancel while a recording waits for another microphone, all 167 passed again at 7bab7e08
  (1b2230bd-f876-4bd7-834f-c58ce1584f4b). The test clicks Cancel and checks that Send stays hidden.
  `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all -- --check`, `dprint check` on changed
  Markdown and the agent instructions, changelog, spec and test delay checks passed. The spec checker reported 407
  warnings. The instruction checker flagged one archived citation.
- At 9f58b54e the same 167 tests passed (4416a3ff-b145-44a6-8421-f6cd229e2b29) and I repeated the formatting and
  repository checks after the final wording edits. I reused Clippy from 7bab7e08 because only displayed text and the
  tooltip's choice of wording changed. The live microphone and macOS-only refusal display remain unverified on this
  revision.

Earlier evidence below covers the original capture backend, installer and controls. The landing monitor subsequently
rebased the stack onto idle suspension and regenerated the Settings screenshots. This round reused those images because
the new disconnect notices and paused controls aren't drawn in any saved scene. The Mac build and smoke results predate
this round's delivery checks and controls. I skipped a new Mac build and smoke run because the native capture and
keyboard code stayed unchanged and the Linux tests exercise the revised shared controller and delivery paths.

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

This round repeated the Opus review on the three amended PRs. The capture PR retained its review because its patch was
unchanged. I verified the preferences and delivery spec wording corrections locally. A fresh review verified the
controls changes, including the missing Cancel button and the rules that apply to the picker. The four reviewers
covering the whole stack found no outstanding spec issues at 7bab7e08. I addressed six points from the final Gemini
wording review and verified those changes locally. They clarify what a paused recording retains, what the shortcut
button does while listening for a key, and what happens if Farhelm can't confirm a microphone change. I kept the agreed
Linux message and the explicit macOS qualifier in Settings, which also appears on Linux.
