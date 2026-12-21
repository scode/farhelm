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

### Landing

#### Correction to a decision made for you: dictation can keep a sandbox billing with no time cap

When the landing monitor answered this plan's first blocked question, it said keeping a sandbox awake during dictation
would cost at most 10 more billed minutes. That was wrong. A hands-free recording left waiting for microphone
permission, or for a replacement input after a microphone change fails, keeps the sandbox awake and billing for as long
as the app stays connected. That lasts until you send or cancel the recording, the app disconnects or quits, or a newer
connection from the app takes over. The executor's report already says a paused prompt can keep a billed sandbox awake
indefinitely. The landing monitor accepted this on your behalf, wrote it into the idle auto-suspend rule as an accepted
cost, and corrected the matching "Plan decisions to revisit" entry in TODO.md. A cap on that wait would be a follow-up.

#### What else landed

This plan was the only one in its round. Since the plan branched from main, main gained no product code and no spec
change. It gained a change to the planning instructions about research plans and effort briefs, a periodic code review
of main that added items to the review feedback queue, and TODO and plan queue bookkeeping. The rebase applied cleanly
and left this plan's own changes unchanged.

The landing monitor and an independent reviewer read the two sets of changes against each other. The new review queue
items don't conflict with this plan. One older queue item is partly fixed by this plan: switching away from an
Antigravity (ACP) session now clears a half-finished text selection and link hover, because the plan resets that
session's view whenever you switch away from it. The landing narrowed that item to what remains (see "Fixes the landing
made").

#### The landing's spec review

It ran in full on the rebased stack and found no rule edit that needed you. Every rule edit matches the plan's approved
list or the landing monitor's answers to the plan's two blocked questions. That includes the rule that the recording bar
shares the available space with a pending permission request and your draft, so neither falls out of view. It asked for
wording repairs, which the landing made.

#### Fixes the landing made

Apart from the billing correction above, these are text-only and change no behavior. Two rounds of fresh review checked
them. One of them edits a product rule file the plan had not touched before. The first round asked for three more
corrections and the second for one more, all folded in below; the last was checked against the rules and code without
another review round.

- **Escape in the session list.** The rule said Escape there always clears the marked rows. During dictation Escape
  cancels the recording instead and leaves the marks, as the plan decided, so the rule now says so. The code that
  handles that Escape is now linked to the rule, so a later change there is checked against it.
- **What Escape closes.** The plan rewrote the rule for what Escape closes and dropped the word "only". With Settings
  and the microphone menu both open, a reader could have expected one Escape to close both. The rule says "only the
  topmost" again, including the case where the topmost is a dropdown, like the launcher's folder list, which closes on
  its own first. Its longer text also said dictation takes Escape only when no layer at all is open, which was wrong for
  a menu that never takes focus, like the slash-command menu: there, as the plan decided and a test checks, Escape
  cancels dictation and leaves the menu open. It also left out the tunnel list you tab through, which does keep Escape.
  Both are corrected.
- **Importing a configuration.** The import rule still said an import replaces all preferences, while the plan keeps
  this machine's microphone choice. It now says the per-install preferences keep this machine's values, except tunnel
  consent, which an import resets as before.
- **The idle auto-suspend rule** now records the uncapped hold described above, and that a newer connection from the app
  releases the hold, as the code does.
- **A history entry.** A dated note in the spec history said Send on the recording bar always types into the terminal.
  The answer to the second blocked question changed that (an agent that reads as waiting gets nothing typed), so the
  note now points to the delivery rule.
- **The review feedback queue.** The item about Antigravity sessions keeping state when you switch away was narrowed:
  the selection and link-hover part is fixed by this plan. What remains is that when you come back to such a session,
  the permission bar's short safety delay and Escape's guard can already have run out from before you left, so a key
  could answer a permission request, or Escape could act, before the session is drawn again.

#### Left for later

None of these is recorded anywhere else; ask if you want one.

- The recording timer on the recording bar has a screen-reader label but doesn't read out its time. A new review queue
  item reports the same gap for two Settings notes, and about 50 other labels in the app have it. The landing left the
  timer for one app-wide fix rather than fixing a single label here.
- No test checks that marked rows survive an Escape that dictation takes. The reviewers suggested one. The landing added
  none, because a new test would have meant changing and rerunning the plan's code checks for a rule the code already
  follows by construction (dictation's Escape never reaches the list).
- The reviewers suggested optional wording tidy-ups and one optional link between the code that shows the "recording
  discarded" notice and the voice rule that requires it, plus two existing Escape tests the rule for what Escape closes
  could also name. None makes a rule untrue, and each link would have needed another review round of its own.
- The Settings, keyboard shortcuts and session guides still don't describe dictation. They wait for a docs refresh, as
  the executor's report says.

#### Checks

Checks run now, on the rebased stack on the latest main. The runtime checks and Clippy ran before the landing's text
fixes; the text-only checks ran again after them.

- On an arm64 Linux test machine, `cargo clippy --locked --workspace --all-targets -- -D warnings` passed.
- On the same machine, `cargo nextest run --locked -p farhelm-helm --lib` passed 2303 tests, 2 skipped by design (macOS
  provisioning tests that need a real Mac) (run 8aec41f8-1f49-4725-9351-4b47dd3295af).
- On the same machine, `cargo nextest run --locked -p farhelm-gui --lib` passed 4656 tests, 4 skipped by design (golden
  generators that run through the golden script instead) (run d9f55047-6b88-4567-9fe3-3e2b1a16ec41).
- Locally, `python3 scripts/check-gui-goldens.py` passed without updating any image: the plan's change to the voice
  scene's code draws the same picture (run e8ffb6fa-52f6-4763-a2fa-f58d1a1a636f).
- `cargo fmt --all -- --check`, `python3 scripts/check-test-sleeps.py` (no unexplained delays),
  `python3 releasing/check-changelog.py format`, `python3 scripts/check-agents-md.py` (no errors; one pre-existing
  warning about a heading cited from the triage archive) and `dprint check` on the changed Markdown, TOML and JSON files
  passed.
- After the text fixes: `python3 -B scripts/spec-for check` (no errors), `python3 -B scripts/todo-picker.py check` and
  `dprint check` on the fixed files passed.

After the merge, the landing monitor confirmed that main matches the final checked tree outside the plan queue's own
files. That tree differs from the one the runtime checks and Clippy ran on only by the landing's text fixes.

Reused: the executor's macOS results (native capture setup, keyboard support and the app smoke run) and its focused
Linux runs, as its report lists. The landing did not repeat them: the rebase changed none of the plan's code, and the
landing's own fixes changed only rule and bookkeeping text. As the executor's report says, those Mac results predate its
final changes to the recording layout and messages; Linux tests cover those changes.

Skipped: the full workspace suite and the desktop, protocol and helm-client library tests. Main gained no code since the
plan branched, the landing's own fixes changed only text, and the executor's runs of those crates still apply. The
landing reran the GUI and helm library suites as a check on the rebased tree. It ran no new Mac check, since no Mac with
a microphone is available to it (the report names the manual check that remains). On-demand CI was not run; landing does
not require it.
