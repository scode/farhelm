### What this was about

On macOS you can send a spoken prompt to the agent in the main session tab. Hold Right Option and release to send, or
tap it to talk hands-free and press again to send. Wait for the green **Listening** indicator. The microphone can take
time to open, so the indicator waits for actual audio. Escape or Cancel discards the recording.

### Things you should know

- Farhelm uploads a WAV file to the session host and gives the agent a short instruction with it. You need an agent and
  model that can use audio. Farhelm does no transcription. The prompt sends automatically at ten minutes.
- As agreed, a terminal keeps accepting typing during hands-free recording. Typing before you finish recording can leave
  text on the line that Enter will submit with the voice prompt. Typing or opening a dialog during the upload suppresses
  Enter. Switching away prevents typing into the wrong terminal. Shell tabs never accept voice prompts. A directly
  integrated agent gets an attachment and text. An existing draft or pending permission question prevents automatic
  submission.
- In Settings → General → Voice you can change the shortcut, microphone and instruction. Export carries the shortcut and
  instruction. Import leaves the receiving helm's microphone choice alone. Farhelm won't substitute a different
  microphone for a missing one.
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

### The PRs

- [Save dictation preferences and install the microphone usage description](https://github.com/scode/farhelm/pull/5835/changes)
- [Capture microphone audio and distinguish left and right modifier keys](https://github.com/scode/farhelm/pull/5836/changes)
- [Send recordings to the original agent and protect existing input](https://github.com/scode/farhelm/pull/5839/changes)
- [Show recording status and let users choose the microphone and shortcut](https://github.com/scode/farhelm/pull/5843/changes)

### Checks run, reused and skipped

The final revision differs from 3b8d81dc only in six reviewed screenshot references.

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
  (f0a0bc23-83d9-4ce5-9db1-90d149b7b674). Only wording and screenshots changed afterward. The installer stayed unchanged
  after c410f5b2, where `bash scripts/test-install-sh.sh` passed 560 checks (1159b98a-33a6-4b91-bee0-9fb05e29b011).
- Formatting, crate layering, agent instructions, test delays, changelog and spec checks passed with nonfatal warnings
  in the instruction and spec checks. I skipped the full workspace suite because the selected tests cover the changed
  areas and the native smoke exercised the app.

### Review gate

Each PR passed an independent Opus 5.5 high review after corrections. The whole stack was reviewed, then verified via
delta review. Fixes include preserving Option-drag selection, warning when microphone shutdown is uncertain and keeping
repeated shortcuts out of the terminal while a prompt finishes. I addressed all 16 points from the Gemini wording review
and checked those edits locally. In particular, a failed microphone switch now distinguishes lost audio from the earlier
audio you can still send.
