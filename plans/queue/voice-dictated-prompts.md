# Voice-dictated prompts

## The goal

Add harness-agnostic voice-dictated prompts to the Farhelm desktop app on macOS so a user can dictate a prompt directly
into the active session, see unmistakably when the microphone stream is actually open and capturing, upload the recorded
WAV audio to the session's host through the existing attachment pipeline, and automatically inject and submit the prompt
with a brief preamble so a multimodal model can hear the voice in session context without external transcription.

### Original TODO entry (verbatim)

> **Voice-dictated prompts.** Add support for voice dictating prompts, with the prompt ending up as a wave file given to
> the agent with a very brief preamble, similar to "Here is my next prompt. Please consume it multimodally, without
> external transcription, if possible. Echo back your interpretation of what was said, and then act upon it: <path to
> file>"

### Maintainer's initial instructions (verbatim)

> Some basic things I have in mind. Feel free to push back on me or suggest better things, but here's the overall idea.
> The intent here is that even though you can have local voice dictation software, it is not interpreting your voice in
> the context of the actual session. We want to be able to give some modern model that is multimodal, such as Astra 6.3,
> the opportunity to directly hear the voice and interpret it in the context of the session using multimodal
> capabilities. We want a Farhelm-controlled key binding that you can probably rebind with the usual sort of "click the
> change keybind, and you click the button, and it registers" kind of situation that you have in most interfaces. We
> probably need a hold-to-talk and then also a sort of toggle-to-talk, right? Maybe we do the double tap for, or a quick
> tap. Anyway, we need to discuss. Give me some options for how to deal with both the push-to-talk and the sort of
> toggle-to-talk. One thing that we need to be very good about is to clearly indicate when the microphone stream has
> been opened, because there is always a delay because of various audio bullshit reasons. It is extremely frustrating in
> all of these voice dictation tools when you start talking only to realize it didn't hear the first half second of what
> you said or something like that. We want that to be extremely prominently visible when using the feature. As the to-do
> item already states, the idea here is to not be tightly integrated with a particular harness, but rather just cause
> the injection of a prompt along with the upload of the audio file. As long as you're running something, some harness,
> some whatever that, and a model that supports the multimodal request, it'll just work without any tight integration
> required.

### Acceptance criteria

- On macOS, pressing the configured voice-dictation trigger (default **Right Option**, `kVK_RightOption`, leaving Left
  Option untouched) in a live session's main agent surface (terminal or direct-agent) starts microphone capture:
  - Holding past ~300 ms acts as **hold-to-talk** (releasing stops capture, encodes 16 kHz mono 16-bit PCM WAV in
    memory, uploads `voice-<n>.wav` to the session's host, and injects + auto-submits the prompt).
  - A quick tap and release within ~300 ms enters **toggle-to-talk** hands-free mode (keeps recording until the user
    presses the trigger again or clicks **Send**; `Escape` or **Cancel** discards).
  - When a lone modifier trigger like Right Option is held and another key is pressed before release (such as
    `Right Option + Backspace`), Farhelm immediately cancels dictation and lets the normal modifier chord reach its
    target.
- The visual and accessible (`Role::Status`) readiness indicator uses **Option A**:
  - **Opening microphone…** (pulsing amber inset perimeter glow rendered cleanly _inside_ any host-colored terminal
    frame + floating bottom-center interactive pill rendered as an in-pane `.absolute().occlude()` child of
    `AttachedTerminal`, or in-flow row above the direct-agent composer) stays visible until the **first real PCM audio
    buffer** arrives from macOS CoreAudio/AudioQueue — never flipped on request start or on a timer.
  - **Listening — speak now** snaps to crisp green (`Amber → Green`) the instant the first PCM buffer arrives, showing a
    live RMS audio level meter driven by the GUI ticker (at most 10 Hz, active windows only, static under reduced
    motion) and elapsed recording seconds driven by the shared one-second clock, plus a clickable input-device chip (and
    **Send** / **Cancel** buttons in toggle mode).
  - Stopping recording to send clears the perimeter glow and closes the voice pill immediately (signaling the mic is
    closed) and hands `voice-<n>.wav` straight to the existing `Attachments` queue (`"Attaching voice-<n>.wav…"`).
  - Zero PTY resize or grid reflow.
- Live zero-restart microphone device selection works on macOS via synchronous CoreAudio device enumeration (freshly
  queried on every mic-picker open, Settings → Voice open, and capture start; mid-recording disconnect handled on the
  active `AudioQueue`) in three synced places:
  1. Right on the active recording pill (switches input device live without opening Settings).
  2. A compact microphone picker button in the bottom session details bar (hidden on Linux in v1).
  3. **Settings → General → Voice**. Default is **System Default** (follows macOS's current default input). Picking a
     specific device pins it by stable CoreAudio UID; if a pinned mic is disconnected when the user presses talk,
     Farhelm fails clearly in the pill with one-click switching to System Default or another connected mic rather than
     silently recording from another device.
- On upload completion on the live main agent surface:
  - **Terminal sessions:** Inject `<preamble> <shell_safe_path> ` as a single bracketed paste (`pasted_text`) followed
    by Enter (`\r`) automatically — except if the user typed in the terminal or opened a modal dialog during the async
    upload, in which case paste without sending Enter; if the terminal detached, became inert, or the user switched
    tabs/sessions during upload, surface the landed host path via the existing attachment failure strip (`not_typed`).
  - **Direct-agent sessions (ACP):** Pre-check the 32-attachment cap (`R-PRYFD`) before opening the mic, attach
    `voice-<n>.wav` as a removable chip, insert the preamble, and auto-send directly as a user prompt (never through
    slash-command built-in dispatch so a `/` preamble cannot trigger `/clear`, `R-QHC43`/`R-P8XKC`) only when the prompt
    editor is empty, no history-walk set-aside draft exists (`R-F8PMQ`), the surface is visible (not parked, `R-CZFGC`),
    and no permission ask bar (`R-N40W8`) is pending; otherwise insert into the draft without clobbering user text.
- Plain shell tabs (non-main terminal tabs) refuse dictation visibly so auto-submit cannot execute the preamble as a
  shell command.
- On Linux in v1, invoking voice dictation refuses cleanly with an actionable message ("Voice dictation is macOS-only
  for now") and the resting details-bar mic button is omitted (`R-VZAZZ` qualified explicitly).
- **Settings → General → Voice** provides click-to-rebind trigger capture (accepting lone side-specific modifiers or
  modifier+key / function-key chords, refusing bare printable keys and collisions with fixed Farhelm shortcuts, `Escape`
  cancelling rebinding without closing Settings), input device selection, and an editable preamble with **Reset to
  default** validated against the strict printable ASCII prose allowlist (max 2,000 characters).
- **Keyboard shortcuts** lists the live macOS voice-dictation trigger shortcut.
- `scripts/install.sh` writes `NSMicrophoneUsageDescription` into `Farhelm.app/Contents/Info.plist` for both fresh
  installs and in-place updates so macOS TCC prompts instead of aborting installed apps.
- Active capture stops immediately and cleanly on `Escape`, cancel, session switch, tab switch/close, UI-session reset,
  window displacement, hold-to-talk window deactivation, and `Host::on_quit` (within GPUI's 200 ms quit window).
- All voice preferences (`voice_shortcut`, `voice_preamble`, `voice_input_device_uid`) validate strictly on
  `PUT /api/preferences` and on `Settings → Export & import` (`config_bundle.rs`), exporting keybind and preamble while
  keeping the pinned microphone UID local (`Reset("NULL")`) to this helm.
- All required spec updates, manifest `[[owns]]` / `depends` / `wire_depends` / `exports` / `implements` / `[[docs]]`
  claims, tests, goldens, and `TODO.md` removal land in their owning PRs.

## Decisions already made

1. **Default trigger and hold/toggle behavior:** Default trigger on macOS is **Right Option** (`kVK_RightOption`,
   leaving Left Option untouched), implemented by extending Farhelm's existing `vendor/patches/gpui/native-key` patch
   layer to expose `native_key` on `ModifiersChangedEvent`. Holding past ~300 ms is push-to-talk (release stops &
   sends); quick tapping within ~300 ms enters toggle-to-talk (press trigger again or click **Send** to send; `Escape`
   cancels).
2. **Rebinding rules & combo protection:** Click-to-rebind accepts either a lone side-specific modifier (Right/Left
   Option, Command, Control, Shift — captured on press+release when no other key was pressed) or a modifier+key /
   function-key (`F5`–`F12`) chord, refusing bare printable typing keys and collisions with fixed Farhelm shortcuts. If
   a lone modifier trigger is held and another key is pressed before release, cancel dictation immediately so normal
   modifier combos still work.
3. **Visual indicator and color:** **Option A** — terminal inset perimeter glow rendered cleanly _inside_ any
   host-colored terminal frame (preserving `R-64VZZ`, `R-X4C6X`, `R-VRV5Q`, `R-K76XK`) plus a floating bottom-center
   interactive pill rendered as an in-pane `.absolute().occlude()` child inside `AttachedTerminal` (matching
   `attachments::strip` and `reconnect_card`, so Rung-2 modal dialogs, link disclosures, and the pill's own
   `layers::Popover::menu` mic picker paint cleanly above it without touching `layers.rs`'s display-only pill slots).
   Color transition is **Amber** (_Opening microphone…_) → **Green** (_Listening — speak now_) strictly on first real
   PCM audio buffer.
4. **Quick microphone device picker & unplug behavior:** Live zero-restart CoreAudio device enumeration in **both** the
   recording pill AND a compact mic button in the bottom session details bar (plus Settings). Default is **System
   Default**. Pinning a specific mic stores its CoreAudio UID locally; if a pinned mic is disconnected when talk is
   pressed, fail clearly on the pill with one-click switching rather than silently recording from another input.
5. **Platform scope in v1:** **macOS-only in v1**; Linux refuses clearly ("Voice dictation is macOS-only for now") and
   hides the resting details-bar mic button, with a narrow qualification on `R-VZAZZ`.
6. **Auto-submit, upload safety, and tab targeting:** Automatically inject Enter (`\r`) after pasting the preamble and
   uploaded WAV path. If the user typed in the terminal or opened a modal dialog during the async upload, skip
   auto-Enter and paste only (switching tabs/sessions reports the landed path via `not_typed`). Restrict voice dictation
   to the session's **main agent surface only** (plain shell tabs are ineligible so auto-submit cannot run the preamble
   in a shell).
7. **Direct-agent sessions (ACP):** Supported in v1 alongside terminal sessions, using an in-flow voice status bar above
   the prompt composer, pre-checking the 32-attachment cap (`R-PRYFD`), attaching `voice-<n>.wav` as a removable chip,
   inserting the preamble, and auto-sending directly as a user prompt only when the editor is empty, no history-walk
   set-aside draft exists, the surface is visible, and no permission ask bar (`R-N40W8`) is pending.
8. **Active-dictation keyboard & `R-Y35VV` (maintainer-confirmed):** Approved the `R-Y35VV` update: the configured voice
   trigger and active-dictation `Escape` (cancelling dictation and arming the 500 ms double-Escape guard) are
   intercepted before the focused terminal or direct-agent editor; ordinary typing stays live during toggle dictation.
9. **Settings placement & `R-AP3N5` (maintainer-confirmed):** Approved the `R-AP3N5` update adding **Voice** under
   Settings' **General** group (between Terminal and Notifications), indexed in Settings Search (`R-JTDBW`).
10. **Preamble allowlist, duration cap, and Export & import:** Editable preamble in Settings (default:
    `"Here is my next prompt. Please consume it multimodally, without external transcription, if possible. Echo back your interpretation of what was said, and then act upon it:"`),
    capped at 2,000 characters, validated against a **strict printable ASCII prose allowlist**: ASCII letters (`A–Z`,
    `a–z`), ASCII digits (`0–9`), regular ASCII space (`0x20`), and basic prose punctuation `. , : ; ! ? ' " - _ ( ) /`,
    trimmed non-empty (refusing newlines, tabs, control chars, shell metacharacters, and non-ASCII/invisible Unicode).
    Recording cap is **10 minutes** (~19.2 MB at 16 kHz mono 16-bit PCM WAV), auto-stopping and uploading what was
    captured with a brief status note if reached. **Export & import** (`config_bundle.rs`) carries the voice trigger
    keybind and custom preamble (validated OS-independently with fixed non-echoing refusals) while keeping the pinned
    microphone device UID local (`Reset("NULL")`) to this helm.
11. **Per-PR review gate:** Fresh-context **Opus 5.5** agent at **high** effort with the general review charter.
12. **Release note:** Settled verbatim under `## Release note` below.

## Implementation outline and requirement sources

### Requirement sources (kept distinct)

- **User request and settled decisions:** The verbatim TODO entry, initial picker instructions, mockup choice (Option
  A), Right Option hold/quick-tap default, auto-submit, live zero-restart device picker on pill + details bar, and the
  12 decisions above.
- **Binding repository constraints:**
  - Pure Rust workspace, no `.m`/`.c` source files, no non-Rust GUI runtime (`R-QDBET`, `R-5HAG9`).
  - Zero GPL/AGPL/LGPL dependencies (`R-WT484`, `R-8YPZK`, `R-973H7`, `R-M19G2`); verify with `cargo-deny` and
    `farhelm-desktop --licenses` (`R-TJG0J`).
  - Thin native glue in `crates/farhelm-desktop` behind an injected GUI trait (`R-1CMFX`, `R-EFNDQ`, `R-ZD3T1`,
    `R-TNE41`, `R-9ET1B`); zero threads/sleeps/clocks/detached tasks in `crates/gui/` (`R-8MRC4`, `R-4K6V3`, `R-S6WTM`).
  - GUI animation/time discipline: ticker animation handle at most 10 Hz, active windows only, static under reduced
    motion (`R-YHQG8`, `R-XNP4W`); shared one-second clock drawn uncached for elapsed seconds (`R-43P5B`, `R-S3PJN`,
    `R-SCPF4`, `R-7SK9F`); ticker deadlines for tap/hold thresholds (`R-2HHWP`).
  - Overlay ownership & modal/link safety: no `gpui::deferred`/`anchored`/Kit overlays outside `layers` (`R-3G09N`);
    mic-picker menus open through `layers::Popover::menu` on Rung 2; the floating voice pill renders as an in-pane
    `.absolute().occlude()` child inside `AttachedTerminal` (Rung 1, matching `attachments::strip` and `reconnect_card`)
    so modal veils (`R-1Q5TH`, `R-XBPQ5`, `R-8GH0R`), mic-picker popovers (`R-9B0KF`), and link disclosures (`R-PKRA3`,
    `R-E8249`) paint above it cleanly without modifying `layers.rs`'s display-only pill rules (`R-FQ0R9`, `R-TP5EW`,
    `R-8WQ97`, `R-GZTRS`).
  - Single keystroke interceptor in `actions.rs` (`R-9ZHBH`), actions declared in `actions.rs` (`R-VWZ6A`), no multi-key
    chord prefix in terminals (`R-834EB`), ignore held repeats (`R-17VXP`), IME marked-text gating (`R-DKAHM`,
    `R-M0DN7`), `#[must_use]` capture slot contention (`R-KMZ31`), open focus-taking layers take `Escape` ahead of
    active-dictation cancel (`R-RPNXY`, `R-X7RG1`).
  - Shared preferences singleton (`R-0SDB4`, `R-6R5W6`, `R-FF3JB`, `R-ZV6NH`, `R-XNSEJ`, `R-ZAXXN`, `R-GP73S`,
    `R-MX3GK`) and explicit `config_bundle.rs` classification/validation (`R-3F6RH`, `R-XQSR9`, `R-YQD2C`, `R-GTD84`,
    `R-CC2S1`, `R-YDKKK`).
  - External OS text escaping (`R-07RYQ`): CoreAudio microphone device names are external strings and must be
    presentation-safe escaped (`HostText` or equivalent escaping) wherever rendered (pill chip, details bar, popovers,
    Settings `Select`).
  - Attachment pipeline invariants (`R-3N6VC`, `R-A24HN`, `R-FGZ0Q`, `R-49MEY`, `R-FSQB0`, `R-EDBS2`, `R-DYVZK`,
    `R-632BV`, `R-ZQQ17`, `R-PRYFD`), prompt Quit & explicit `Host::on_quit` teardown (`R-WP6AH`, `R-NVVVC`, `R-PHJV3`),
    UI-session reset/displacement teardown (`R-PFA82`, `R-D7EJM`, `R-KD04V`), theme tokens & component goldens
    (`R-ZXHK1`, `R-0TGP5`, `R-M5CSB`), and `R-R6TZG` accessibility.
  - Zero per-harness branching (`R-48XTJ`), zero new outbound network connections (`R-X654M`), and `vendor/README.md`
    patch-layer discipline for `vendor/gpui-pre*`.
- **Planner-proposed implementation choices (with reasons):**
  - **Single shared voice-preference validation module in `crates/farhelm-proto`** (matching `open_extensions`, claimed
    in `[[owns]]` of `crates/farhelm-proto/src/gui_api/CONTRACT.md` if added as a new file under `mixed`
    `crates/farhelm-proto/src/`): holds `VoiceShortcut` parsing, `RESERVED_VOICE_SHORTCUTS` (pinned by an
    `actions_tests.rs` parity test in `farhelm-gui` against `actions.rs`), `VoicePreamble` validation (default, 2,000-
    char cap, strict printable ASCII prose allowlist), and `VoiceInputDeviceUid` validation (non-empty, no control
    chars, ≤ 512 bytes) so `preferences.rs`, `config_bundle.rs`, and `farhelm-gui` share one source of truth.
  - **Extend `vendor/patches/gpui/native-key`** to add `pub native_key: Option<NativeKeyIdentity>` to
    `ModifiersChangedEvent` in `vendor/gpui-pre/src/interactive.rs` and populate it in
    `vendor/gpui-pre-macos/src/events.rs`, leaving `vendor/gpui-pre-linux` and test stubs at `native_key: None` (no
    speculative Linux XKB modifier plumbing in v1).
  - **Pure-Rust macOS CoreAudio + AudioToolbox + AVFoundation glue** in `crates/farhelm-desktop/src/voice.rs`:
    `extern "C"` FFI to `AudioToolbox` (`AudioQueueNewInput`, `AudioQueueStart`, `AudioQueueStop(immediate=true)`,
    `AudioQueueDispose`) and `CoreAudio` (synchronous `AudioObjectGetPropertyData` for `kAudioHardwarePropertyDevices`,
    `kAudioHardwarePropertyDefaultInputDevice`, `kAudioDevicePropertyDeviceUID`,
    `kAudioDevicePropertyDeviceNameCFString`, and `kAudioDevicePropertyStreamConfiguration` — no always-on
    `AudioObjectAddPropertyListenerBlock` HAL listener), plus `objc2` calls to `AVCaptureDevice`
    (`authorizationStatusForMediaType:` / `requestAccessForMediaType:completionHandler:`) for truthful macOS TCC
    permission checks. Streams 16 kHz mono s16le PCM samples and publishes latest RMS level via an `Arc<AtomicU32>`
    (`f32::to_bits`) so audio callbacks never allocate, block, or spam GUI redraws (`R-YHQG8`).
  - **Dedicated exported GUI module `crates/gui/farhelm-gui/src/voice/`** (using `src/voice/mod.rs` with `CONTRACT.md`,
    listed in `exports` of `crates/gui/farhelm-gui/CONTRACT.md` and `depends` of `crates/farhelm-desktop/CONTRACT.md`
    and every importing GUI module): owns the `VoiceRecorder` trait boundary, the single cross-platform 44-byte mono
    16-bit PCM WAV framer (optionally sharing a tiny header helper with `sounds/synth.rs`, never duplicated in
    `farhelm-desktop/src/voice.rs`), the shared lone-modifier press/release + combo-dirty tracker (reused by both active
    dictation and Settings click-to-rebind), and the 3-state dictation controller (`Idle -> Opening -> Listening`, plus
    transient error).
  - **Reuse `terminal/attachments.rs` (`Attachments`) for the entire post-capture upload lifecycle:** when recording
    stops, immediately transition the voice controller to `Idle` (clearing the perimeter glow and closing the pill) and
    hand `Offered::VoiceWav { bytes, preamble, submit_guard }` directly to `Attachments::attach` (naming it
    `voice-<n>.wav`). `Attachments` owns `"Attaching voice-<n>.wav…"`, error reporting, `not_typed`, and
    `InterruptedUpload` with zero back-channel into the voice controller. For the safe auto-Enter guard, capture
    `layers::last_focus_layer(window, cx)` plus a user-input counter in `AttachedTerminal::send_user` (or `focus::Mark`)
    at enqueue time and verify neither changed before sending `\r`.
  - **Active-dictation `Escape` via a dedicated branch in `actions.rs`'s single interceptor** (`R-9ZHBH`, after open
    focus-taking layers per `R-RPNXY`, calling `focus::note_closing(false, window, cx)` to reuse the existing 500 ms
    double-Escape guard) rather than `arm_key_capture`, because toggle-to-talk keeps ordinary typing live; Settings'
    click-to-rebind widget uses `arm_key_capture` (for non-modifier keys) paired with a window `ModifiersChangedEvent`
    listener (for lone side-specific modifiers) while active.

### Existing mechanisms reused

- `vendor/patches/gpui/native-key` (`NativeKeyIdentity` on `KeyDownEvent`, extended to `ModifiersChangedEvent` on
  macOS).
- `crates/farhelm-desktop/src/sound.rs` pattern (thin platform glue in `farhelm-desktop` behind a GUI trait injected at
  `bootstrap.rs`; explicit `Host::on_quit` hook).
- `crates/farhelm-proto` (`open_extensions` shared-validation pattern and `ui_channel::Preferences`).
- `crates/farhelm-helm/src/preferences.rs`, `store.rs`, and `store/config_bundle.rs` (`Column::Carried` and
  `Column::Reset("NULL")`).
- `scripts/install.sh` (`write_info_plist`) and `scripts/test-install-sh.sh`.
- `crates/gui/farhelm-gui/src/terminal/attachments.rs` (`Attachments`, `Offered`, `Uploaded`, `Carried`, `InFlowStrip`).
- `crates/gui/farhelm-gui/src/terminal/attached.rs` in-pane overlay layout (`host_frame`, `attachments::strip`,
  `reconnect_card` `.absolute().occlude()`).
- `crates/gui/farhelm-gui/src/layers.rs` (`layers::Popover::menu` for mic pickers and `layers::last_focus_layer` for the
  modal-opened upload guard — no changes to `layers.rs` rungs or pill slots).
- `crates/gui/farhelm-gui/src/ticker.rs` (10 Hz animation handle, shared 1-second clock, one-shot deadlines).
- `crates/gui/farhelm-gui/src/actions.rs` and `focus.rs` (single keystroke interceptor, `arm_key_capture`,
  `ONCE_PER_PRESS`, `focus::note_closing(false, ...)`).
- `crates/gui/farhelm-gui/src/session_pane/details.rs` (bottom session details bar).
- `crates/gui/farhelm-gui/src/components/select.rs` (`components::Select` with `Select::retained`, escaping external
  CoreAudio names), `crates/gui/farhelm-gui/src/settings/file_types.rs` (`DraftInput` + `SaveReceipt` + `choices::patch`
  - `Refused`), and `settings/search/`.
- `crates/gui/farhelm-gui/src/shortcuts.rs` (Keyboard shortcuts dialog).

### Planned PR stack

Each PR carries its own spec, manifest, and test co-changes (never deferred to the final PR):

1. **PR 1 — Installer `Info.plist`, shared voice-preference validation, helm migration, and `config_bundle` support:**
   - Add `NSMicrophoneUsageDescription` to `write_info_plist` in `scripts/install.sh` and assert it in
     `scripts/test-install-sh.sh` (fresh install & in-place update). Add the new rule to
     `packaging/installer/CONTRACT.md`.
   - Add nullable voice preference fields (`voice_shortcut`, `voice_preamble`, `voice_input_device_uid`) to
     `farhelm_proto::ui_channel::Preferences` (`crates/farhelm-proto/src/ui_channel.rs`) and add a shared
     `farhelm-proto` validation module (`VoiceShortcut` with `RESERVED_VOICE_SHORTCUTS`, `VoicePreamble` with strict
     printable ASCII prose allowlist up to 2,000 chars, and `VoiceInputDeviceUid` non-empty / no control chars / ≤ 512
     bytes), claiming any new file under `mixed` `crates/farhelm-proto/src/` in `[[owns]]` of
     `crates/farhelm-proto/src/gui_api/CONTRACT.md`.
   - Add nullable voice preference columns in `crates/farhelm-helm/src/store.rs` (`SCHEMA_VERSION` bump + migration &
     historical fixture tests) and `crates/farhelm-helm/src/preferences.rs` (sparse patch, `null`-clear,
     refuse-not-clamp for all three fields, invalid-stored readback as unset, no helm-side device-existence check).
   - Explicitly classify and handle all new columns in `crates/farhelm-helm/src/store/config_bundle.rs`
     (`voice_shortcut` and `voice_preamble` as `Column::Carried` with live-validator checks and fixed non-echoing
     refusals; `voice_input_device_uid` as `Column::Reset("NULL")`), with round-trip and hostile-bundle tests.
   - Update `crates/farhelm-helm/src/preferences/CONTRACT.md`, `crates/farhelm-helm/src/store/CONTRACT.md` (`R-YDKKK`),
     `crates/farhelm-proto/src/gui_api/CONTRACT.md`, `CONTRACT/settings-and-preferences.md` (`R-QSAZ4`), and
     `crates/gui/farhelm-gui/src/store/CONTRACT.md` (`R-ZX8CM`).
2. **PR 2 — Vendored GPUI `native-key` modifier identity + macOS CoreAudio/AudioQueue capture backend:**
   - Extend `vendor/patches/gpui/native-key` (`vendor/gpui-pre/src/interactive.rs`,
     `vendor/gpui-pre-macos/src/events.rs`, `native_key: None` in `vendor/gpui-pre-linux` and test stubs, patch files,
     and `vendor/README.md`) to expose `native_key: Option<NativeKeyIdentity>` on `ModifiersChangedEvent`.
   - Create exported `crates/gui/farhelm-gui/src/voice/` (`src/voice/mod.rs` + `CONTRACT.md` with its own
     `depends`/`implements`, holding the `VoiceRecorder` trait, device-listing types, atomic RMS slot, shared
     lone-modifier tracker, and single cross-platform 16 kHz mono s16le WAV framer); add
     `"crates/gui/farhelm-gui/src/voice"` to `exports` and `depends` of `crates/gui/farhelm-gui/CONTRACT.md` and
     `depends` of `crates/farhelm-desktop/CONTRACT.md`.
   - Implement `crates/farhelm-desktop/src/voice.rs` (macOS pure-Rust `objc2` + `extern "C"` `AudioToolbox`/`CoreAudio`/
     `AVFoundation` capture, synchronous `AudioObjectGetPropertyData` device enumeration, TCC permission check/request,
     first-PCM-buffer `Ready` event, atomic RMS metering, 10-minute PCM sample cap, immediate non-blocking
     `Host::on_quit` teardown; on Linux, clean unsupported refusal `R-EF0DR`), claim `voice.rs` in
     `crates/farhelm-desktop/CONTRACT.md` (`[[owns]]` + `wire_depends = ["crates/farhelm", "packaging/installer"]`), and
     wire into `crates/farhelm-desktop/src/lib.rs` and `crates/gui/farhelm-gui/src/bootstrap.rs`.
   - Update `crates/farhelm-desktop/INTERNALS.md` (`R-1CMFX` summary + detail) and `CONTRACT/desktop-chrome-and-ui.md`
     (`R-VZAZZ` summary + detail), verify `cargo-deny` and `farhelm-desktop --licenses`, and add unit tests for WAV
     framing, RMS calculation, 10-minute cap, lone-modifier tracking, and quit teardown.
3. **PR 3 — Voice dictation state machine, keybind interception, attachment upload reuse, and prompt injection:**
   - Implement the 3-state voice dictation controller (`Idle -> Opening -> Listening`, plus transient error) in
     `crates/gui/farhelm-gui/src/voice/` under the UI-session owner (`R-PFA82`): hold (> ~300 ms) vs. quick-tap (< ~300
     ms) toggle state machine using ticker clock & deadlines (`R-8MRC4`, `R-2HHWP`), lone-modifier combo cancellation,
     active-dictation `Escape` interception in `actions.rs` (`R-9ZHBH`, after open focus-taking layers per `R-RPNXY`,
     calling `focus::note_closing(false, window, cx)` for the 500 ms double-Escape guard, `R-Y35VV`, `R-REG31`,
     `R-B6QNX`, `R-DBDAA`, `R-X7RG1`), IME marked-text gating (`R-DKAHM`, `R-M0DN7`), main-agent-surface-only
     enforcement (refusing plain shell tabs visibly), cancellation on session switch / tab switch / tab close /
     UI-session reset / displacement / hold-to-talk window deactivation, and live device switching + unplugged
     pinned-mic failure with one-click recovery.
   - Add `actions_tests.rs` parity test keeping `farhelm-proto`'s `RESERVED_VOICE_SHORTCUTS` synchronized with
     `actions.rs`.
   - Extend `crates/gui/farhelm-gui/src/terminal/attachments.rs` with `Offered::VoiceWav` (`voice-<n>.wav`); on stop,
     transition the voice controller immediately to `Idle` and hand off to `Attachments::attach`. Hook upload completion
     in `terminal/attached.rs` (bracketed paste `<preamble> <shell_safe_path> ` + automatic `\r` unless
     `layers::last_focus_layer` or the terminal's user-input counter changed during async upload; `not_typed` fallback
     on detach/inert/switch) and `direct_agent/view.rs` (32-attachment pre-check, removable chip, preamble insertion,
     direct user-prompt auto-send bypassing slash-command dispatch `R-QHC43`/`R-P8XKC` only when editor is empty, no
     history-walk set-aside draft `R-F8PMQ`, surface is visible `R-CZFGC`, and no ask bar `R-N40W8` is pending).
   - Add `"crates/gui/farhelm-gui/src/voice"` to `depends` of `focus`, `terminal`, `direct_agent`, and `session_pane` as
     they import it; create `CONTRACT/voice-dictation.md` with honest `implements`/`implements_rules` across all
     implementing modules (including `vendor/CONTRACT.md`, `packaging/installer/CONTRACT.md`, `preferences`, `store`,
     `gui_api`, `farhelm-desktop`, `farhelm-gui`, `voice`, `focus`, `terminal`, `direct_agent`, `session_pane`, and in
     PR 4 `settings`, `settings/search`, `desktop`) and `website/CONTRACT.md` `[[docs]]` mappings
     (`work-in-a-session.mdx`, `keyboard-shortcuts.mdx`, `settings.md`).
   - Update `CONTRACT/keyboard-focus.md` (`R-Y35VV` + `spec-lore/HISTORY.md` `R-SMCM7` confirmation, `R-REG31`),
     `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (`R-X7RG1`), `crates/gui/farhelm-gui/src/focus/CONTRACT.md` &
     `INTERNALS.md` (`R-54985`, `R-WDPFA`, `R-B6QNX`), `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`
     (`R-DBDAA`), `CONTRACT/terminal-core.md` (`R-E29QB` summary + detail + `spec-lore/HISTORY.md` note), and
     `CONTRACT/terminal-tabs.md`, with deterministic fake-recorder GUI tests (including `Escape`
     popover-before-dictation `R-RPNXY`, `/clear` preamble bypass `R-QHC43`, history-walk preservation `R-F8PMQ`, and
     `R-DBDAA`).
4. **PR 4 — Option A indicator overlay, bottom-bar mic picker, Settings → General → Voice, Keyboard shortcuts, goldens,
   and TODO cleanup:**
   - Render Option A: terminal inset perimeter glow inside any host-colored frame (pulsing amber while `Opening`, solid
     green while `Listening`, zero PTY resize) + interactive floating bottom-center pill as an `.absolute().occlude()`
     child inside `AttachedTerminal` (beside `attachments::strip`, so Rung-2 modal veils, mic-picker popovers, and link
     disclosures paint above it cleanly; ticker ≤10 Hz level meter static under reduced motion, shared 1-second clock
     uncached elapsed time, clickable mic-device chip opening `layers::Popover::menu` with escaped device names per
     `R-07RYQ`, **Send**/**Cancel** in toggle mode, `Role::Status` accessibility per `R-R6TZG`), plus the in-flow voice
     status bar above the direct-agent composer.
   - Add the compact live mic-device picker button to `crates/gui/farhelm-gui/src/session_pane/details.rs` (macOS only;
     sharing the `layers::Popover::menu` builder with the pill; pinned ahead of directory/command line per `R-2RQ74` and
     in bottom-bar Tab order per `R-HD5JQ`, updating `details.rs` doc comment and `details_tests.rs`).
   - Add **Settings → General → Voice** (click-to-rebind widget using `arm_key_capture` + modifier listener and the
     shared lone-modifier tracker, live input-device `components::Select` with `Select::retained` and escaped device
     names, editable preamble form reusing `DraftInput`/`SaveReceipt`/`choices::patch`/`Refused` with Reset to default,
     instant-save revert-and-report per `R-GP73S`/`R-MX3GK`), Settings Search entries (`R-JTDBW`), and the live macOS
     voice-dictation row in `crates/gui/farhelm-gui/src/shortcuts.rs` (`R-8SP9C`, `R-1W0T8`). Add
     `"crates/gui/farhelm-gui/src/voice"` to `depends` of `settings` and `desktop` (and `implements` for
     `voice-dictation`).
   - Reuse existing `theme::Palette` tokens where contrast suffices (adding new Dark & Light tokens only where needed)
     and update GUI component goldens (`scripts/check-gui-goldens.py --update` + `scripts/gui-goldens.py publish` per
     `R-ZXHK1`).
   - Update `CONTRACT/settings-and-preferences.md` (`R-AP3N5` + `spec-lore/HISTORY.md` `R-SMCM7` confirmation,
     `R-GP73S`, `R-MX3GK`), `crates/gui/farhelm-gui/src/settings/INTERNALS.md` (`R-FCTN5`), `CONTRACT/session-view.md`
     (`R-F7DP1` summary + detail), `CONTRACT/desktop-chrome-and-ui.md` (`R-8SP9C`, `R-1W0T8` summaries + details), and
     remove the `Voice-dictated prompts.` entry from `TODO.md`.

## Scope reassessment

Before implementing a substantial departure from the outline above, run a fresh-context review at the executing
session's own model and effort with the following charter verbatim:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Supply the original request, settled decisions, outline, current diff, and proposed departure (what changed, why it is
necessary, and which simpler alternative was ruled out). Repeated corrective reviews of the same component also require
reassessing its necessity before another repair round. A close reuse-versus-duplication call that planning did not
foresee is a routine fork when every option stays within the agreed scope: decide it after reassessment and log it as a
`DECISION`. Give any same-model sub-agent bounded units within the outline; unapproved new mechanisms are outside its
task.

## The checkout

This goal runs inside the checkout the executing session runs in, which must be a checkout of the GitHub repository
`scode/farhelm` (confirmed by checking that at least one remote in the nearest Git worktree or jj workspace containing
the session's working directory points to `scode/farhelm`, comparing host, owner, and repository name; an enclosing
checkout is never tried after the nearest one fails). Confirm this first before running the resume protocol or writing
anything; if it is not a checkout of `scode/farhelm`, stop and report the mismatch. Every project path in this file is
relative to the root of the checkout the executing session runs in.

## Resume protocol

Right after the checkout check (and per `plans/.agents/executing.md`, "Executing one plan", step 5), resolve the plan's
working log directory with `cargo xtask records path plan/voice-dictated-prompts` (`plans/.agents/outside-files.md`,
"Files outside the repository") and invoke the `agent-resumeable` skill on that record's `log.md`. If `log.md` already
exists, read all of it and resume from where the earlier run left off — cross-checking against GitHub open PRs and
`## Decisions`, which are authoritative — rather than starting over. If it does not exist, open the fresh claim entry
naming your slot and claim id.

## Execution mode

**No-workhorse mode.** This goal forbids sending any unit of the executing agent's own decomposition to a weaker model
or a lower effort than its own, and forbids invoking, loading, or following `scode-galaxy-brain` or
`scode-model-routing` at any point (if `scode-galaxy-brain` is already active when the run starts, this explicit
no-workhorse choice is the user's express instruction to stop it).

Same-model, same-effort sub-agents are allowed at the executing agent's judgment when they speed up independent
investigations or implementation without costing quality (running in isolated worktrees/jj workspaces when concurrent
writers could conflict, with the executing session owning the `jjstack` stack and every PR). The sub-agents required by
`plans/AGENTS.md`, "Sub-agents this file requires" — the resume check, the cold reads of any Blocked question and the
final report, the spec-compliance review (at steps 8 and 11, sharded when routing splits), the user-facing text review
(step 11, hard-coded to `gemini-4-neon` at `high` effort via Antigravity), the scope reassessment review above, and the
per-PR review gate below — are explicitly exempt from any delegation ban and run at their specified models. Launch any
sub-agent whose model is not available natively through `$scode-harness-shellout`.

## Stack and PR discipline

- Follow `plans/.agents/executing.md`, "Executing one plan", for base setup (start from `main@origin` or resume the
  plan's own open `plan/voice-dictated-prompts/*` PRs; never base on another plan's PRs and never rebase onto
  `main@origin` mid-stack or before delivery).
- Split work into a clean linear stack of reviewable draft PRs using `jjstack` with bookmarks named
  `plan/voice-dictated-prompts/<nn>-<short-name>`. Keep PRs as drafts; the executor never marks a PR ready and never
  merges. Restructure an owning PR cleanly instead of stacking fixup commits on top (including open PRs from an earlier
  run).
- Never edit anything under `plans/` in code PRs.
- Never edit user-facing docs pages under `website/src/content/docs/` (except `custom-agent-contract.md` if ever
  relevant, which it is not here) or `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs
  pages"). Drop an optional brief pointer note in `website/docs-notes.d/` only for non-obvious gotchas a docs writer
  could miss from the diff and `CONTRACT/`.
- Follow `AGENTS.md` for Conventional Commits ("Conventional Commits"), changelog fragments ("Changelog fragments" —
  each PR leaves its fragment and notes any departure from `## Release note` in its context paragraphs), and validation
  ("Tests and validation", `.agents/test-evidence.md`, `.agents/validation.md`).
- The last code PR removes the `Voice-dictated prompts.` entry from `TODO.md`.

## Review gate

Before finishing any PR in the stack, run a fresh-context review of that PR's changes with the following explicit model
and effort demand:

- **Model & effort:** **Opus 5.5** at **high** effort (single fresh-context agent, launched natively when available or
  via `$scode-harness-shellout`; never a swarm and never downgraded to a weaker model).
- **Charter (supply in full to the reviewer, alongside the checkout root, commit range/bookmark, and a private findings
  file in your scratch directory):** Review the PR's changes for general correctness (bugs, unhandled cases, broken
  invariants, wrong behavior against the goal's acceptance criteria), design (whether the shape of the change fits the
  codebase and the goal, and whether a simpler shape would), and idiomatic code for the languages involved; report
  findings to the named file, most severe first, with the file, the quoted code, what is wrong, and the smallest fix;
  edit nothing and touch no VCS state.

Address code-review findings before running step 8's spec-compliance review on qualifying PRs.

## Resource watchdog

Right after the resume protocol and before any build or delegation, start the `scripts/watchdog` Deno script bundled
with the `scode-build-goal` skill (resolve its real path at run time with `realpath`; if `deno` is missing, block per
Unattended fallback).

- **Status file:** `farhelm-plan-voice-dictated-prompts-watchdog.json` in the **parent directory of the executing
  checkout** (derived per `scode-build-goal`, "Placing the files", NEVER inside the `plan/voice-dictated-prompts` record
  directory; `plans/.agents/outside-files.md`, "Files outside the repository").
- **Watched paths (passed via `--path`):** the root of the checkout the executing session runs in, `$HOME`, `/tmp`, the
  parent directory holding the status file, the executing session's scratch directory, and any worktree/build directory
  created on another filesystem. Sample interval: 60 seconds; default alert levels.
- **Harness wiring, verification, acting on alerts, fallback, and lifecycle:** Follow the `scode-build-goal` skill's
  "Resource watchdog" rules for the executing harness (Claude Code Monitor pairs, Codex `skillette-codex-wake-on-exit`
  observer+sampler, or background sampler + `watchdog check` fallback when neither exists; run the throwaway
  `--interval 5` verification once per session before real monitors; stop earlier session's live monitors on resume; run
  `watchdog check --status <file>` before workload launches and at boundaries; act on `ALERT`/`WORSE`/`STALE`/`ERROR`;
  stop owned monitors at close).

## Decision logging and unattended fallback

- Log every consequential implementation decision (with alternatives considered) in `plan/voice-dictated-prompts`'s
  `log.md` with a scannable `DECISION` label.
- **Unattended means no questions (`plans/AGENTS.md`, "Unattended means no questions"):** Never ask the maintainer
  anything in conversation — no questions, no harness question tools, no optional offers, no confirmation waits. Resolve
  routine implementation forks within the agreed scope and log them as `DECISION`. If a decision arises that only the
  maintainer can make (a material scope change, a weakened guarantee, an omitted required behavior, or an unlisted
  maintainer-gated spec change), push consistent work and block via `plans/.agents/executing.md`, step 10 (`queue block`
  after cold read). Record things the maintainer should know and genuine follow-ups in the final report instead of
  asking.

## Done criterion

The goal is complete when every PR in the `plan/voice-dictated-prompts/*` stack exists on GitHub as a draft, has passed
its Opus 5.5 high review gate (and required spec-compliance and user-facing text reviews per
`plans/.agents/executing.md`, steps 8 and 11), and satisfies the latest `## Decisions` entry (if any). Delivering the
report via `queue deliver` is the executor's closing step (`plans/.agents/executing.md`, step 11), not part of this
goal.

## Spec compliance

Execution runs the mandatory spec-compliance reviews per `plans/.agents/executing.md`, "Executing one plan", steps 8 and
11, and resolves follow-up passes strictly under `.agents/spec-compliance-review.md`, "Repeating a review" (Tier 0 local
close, Tier 1a intermediate-PR deferral, Tier 1b `--since` delta review, or Tier 2 full rerun). Any spec edit not listed
under `### Must change` below that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the
maintainer", is a block (`plans/.agents/executing.md`, step 10). Verified local text and spec corrections do not restart
ordinary code review, scope reassessment, or unaffected runtime checks.

### Must honor

- **Root (`INTERNALS.md`, `CONTRACT/global.md`):**
  - `R-QDBET`, `R-5HAG9`: Pure Rust across the workspace (`objc2` + `extern "C"` FFI to Apple frameworks; zero `.m`/`.c`
    files and zero non-Rust GUI runtime code).
  - `R-WT484`, `R-8YPZK`, `R-973H7`, `R-M19G2`: Zero GPL/AGPL/LGPL dependencies or copied source (verified with
    `cargo-deny`); license notices for any ported code (`R-TJG0J` `farhelm-desktop --licenses`).
  - `R-48XTJ`: Zero per-harness or per-provider branches in shared code.
  - `R-NVVVC`, `R-7NVTN`, `R-CH45P`: Encode WAVs in memory with zero local temp files, zero start-up sweeps or
    inter-process locks, and explicit non-blocking capture teardown on `Host::on_quit` within GPUI's 200 ms quit window
    (`R-WP6AH`, `R-PHJV3`).
  - `R-0GZCQ`, `R-EF0DR`, `R-039HR`, `R-KJ5VF`: Concrete, actionable errors for every capture, permission, device,
    unsupported-Linux, upload, detach, and Settings-save failure; UTF-8 paths only; shared controls behave identically.
  - `R-X654M`, `R-7RVP9`, `R-BN9KY`, `R-569FE`, `R-RCF9H`, `R-B9WN9`: Zero new outbound network connections; local
    user-initiated capture only (never remotely/agent-triggered); no prompt composer abstraction over raw PTY terminals.
  - `R-S6GA7`, `R-CWTPV`, `R-YNDD0`, `R-AC1JV`, `R-SMCM7`, `R-F64VS`, `R-4DGJ9`, `R-STXSN`: Server-owned
    `PUT /api/preferences` mutations; `tracing` logs to stderr; maintainer confirmations and detail reconciliations
    recorded properly.
- **Desktop, layering, GUI clocks, ticker, layers & components:**
  - `R-C3KTG`, `R-07KG1`, `R-9ET1B`, `R-PYF94`, `R-G645K`, `R-WKWRY`, `R-1CA9Z`, `R-F8C4B`, `R-TNE41`, `R-ZD3T1`,
    `R-S2A5M`, `R-BEBA1`, `R-CCZHS`, `R-N5DRS`, `R-47XMQ`, `R-GMSQZ`: Crate layering, `unwrap_used`/`expect_used`
    denies, exported `voice` module boundary, `VoiceRecorder` trait injected at bootstrap with deterministic fake tests
    (`R-EFNDQ`, `R-T2TN6`, `R-RQX27`, `R-HSMRA`, `R-9CBSD`), `vendor/patches/` patch discipline.
  - `R-8MRC4`, `R-4K6V3`, `R-S6WTM`, `R-MMSW3`, `R-6ZC3N`: No threads, sleeps, system/scheduler clock reads, or detached
    tasks in `crates/gui/`.
  - `R-YHQG8`, `R-XNP4W`, `R-2HHWP`, `R-43P5B`, `R-S3PJN`, `R-SCPF4`, `R-7SK9F`, `R-3Z621`, `R-7KSHE`: Ticker-driven RMS
    level meter (≤10 Hz, active windows only, static under reduced motion), shared 1-second clock drawn uncached for
    elapsed time, and ticker deadlines for tap/hold timing.
  - `R-3G09N`, `R-MRDFC`, `R-GZTRS`, `R-FQ0R9`, `R-TP5EW`, `R-8WQ97`, `R-T05PQ`, `R-PKRA3`, `R-E8249`, `R-9B0KF`,
    `R-SH3DN`, `R-YXHDK`, `R-48FS7`, `R-53H0K`, `R-HNHN8`, `R-5MHWF`: No `gpui::deferred`/`anchored`/Kit overlays;
    floating voice pill renders as an in-pane `.absolute().occlude()` child inside `AttachedTerminal` (Rung 1) so
    `layers.rs`'s display-only pills, Rung-2 modal veils, mic-picker popovers, and link disclosures remain untouched and
    paint above it cleanly.
  - `R-ZXHK1`, `R-0TGP5`, `R-M5CSB`, `R-NJES0`, `R-4J7VJ`, `R-SWD0C`, `R-YHJA3`: Theme tokens only (Dark & Light,
    terminal stays dark), golden screenshots for every new component, hover help and accessible names on every control.
- **Terminal, host frame, attachments, direct agents & session lifecycle:**
  - `R-64VZZ`, `R-X4C6X`, `R-4HZHE`, `R-VRV5Q`, `R-K76XK`, `R-8DYB5`, `R-0BN45`, `R-HD5JQ`, `R-2RQ74`, `R-WZMRH`,
    `R-0Y33Y`, `R-11XY6`: Option A's perimeter glow and in-pane pill draw cleanly _inside_ any host-colored terminal
    frame with zero PTY resize or grid shift; bottom-bar mic picker stays pinned ahead of directory/command line and in
    bottom-bar Tab order.
  - `R-G77EW`, `R-BGYHC`, `R-QT6HH`, `R-QHKAV`, `R-K1MAG`, `R-DR3QM`, `R-DKAHM`, `R-M0DN7`, `R-T9ZRX`, `R-R870F`,
    `R-H7KEC`: Fixed shortcuts and IME composition respected; act only on the open session's live main agent surface.
  - `R-3N6VC`, `R-A24HN`, `R-FGZ0Q`, `R-49MEY`, `R-FSQB0`, `R-EDBS2`, `R-DYVZK`, `R-8QVF2`, `R-632BV`, `R-EH4TX`,
    `R-Z73JE`, `R-WP6AH`, `R-W5BYY`, `R-ZBSXP`, `R-ZQQ17`, `R-254X4`, `R-80P3Q`, `R-APDH7`, `R-EKDXV`, `R-NBRS5`,
    `R-6YTCT`, `R-P79B4`, `R-AR0S4`, `R-61HN9`, `R-69QAJ`, `R-YWXPG`, `R-FV73M`, `R-25WX5`, `R-CR6XP`, `R-4DZA6`,
    `R-5ZBG8`: Reuse `Attachments` end-to-end for `voice-<n>.wav` upload progress, failures, `not_typed`, and
    interruption notices.
  - `R-PRYFD`, `R-1S9PD`, `R-GB343`, `R-P2FZ3`, `R-0STE1`, `R-A70GF`, `R-P8XKC`, `R-QHC43`, `R-51AQN`, `R-N40W8`,
    `R-ATSYP`, `R-0HQSX`, `R-F8PMQ`, `R-CZFGC`, `R-MQ6EB`, `R-7KWMV`, `R-ACCKR`, `R-HCKBW`, `R-PS4ZX`: Direct-agent
    32-attachment cap, 4096-byte path / 60 KiB prompt bounds, closed/parked-surface refusal, direct user-prompt
    submission bypassing slash-command dispatch, and no clobbering of drafts, history-walk set-aside drafts, or ask
    bars.
  - `R-PFA82`, `R-D7EJM`, `R-KD04V`, `R-J76YW`, `R-6HJWY`: Drop recording task, close mic, disarm capture, and reject
    stale `VoiceEvent`s on UI-session reset, displacement, session/tab switch, tab close, or hold-to-talk window
    deactivation.
- **Focus, keys, Settings, helm store, export/import & installer:**
  - `R-R6TZG`, `R-1AA63`, `R-8E0C9`, `R-GF2M4`, `R-RPNXY`, `R-FSJA7`, `R-1Q5TH`, `R-DK175`, `R-RBT5F`, `R-2J825`,
    `R-G9KB0`, `R-J71VR`, `R-XBPQ5`, `R-8GH0R`, `R-C6Q1P`, `R-VWZ6A`, `R-BKMZE`, `R-R3P45`, `R-834EB`, `R-AMSNJ`,
    `R-17VXP`, `R-R94TA`, `R-XQ00Q`, `R-ZTWH0`, `R-08A13`, `R-KMZ31`, `R-TWPXK`, `R-9ZHBH`, `R-QG05J`, `R-DYCFS`,
    `R-F7X9C`, `R-NJ651`, `R-HMNHB`, `R-APRGK`.
  - `R-0SDB4`, `R-6R5W6`, `R-FF3JB`, `R-A39SS`, `R-EJJ1R`, `R-ZV6NH`, `R-XNSEJ`, `R-ZAXXN`, `R-9VCZC`, `R-FN7TM`,
    `R-N04HD`, `R-4YYYY`, `R-JTDBW`, `R-EV4ZQ`, `R-2743Q`, `R-NR1D5`, `R-NS0X3`, `R-MBG7X`, `R-7HPJ6`, `R-5YFKT`,
    `R-818J3`, `R-GTD84`, `R-07RYQ`, `R-2CQ24`, `R-3F6RH`, `R-R87KW`, `R-WK3VG`, `R-7D4YH`, `R-XQSR9`, `R-YQD2C`,
    `R-CC2S1`, `R-W79B6`, `R-Q1FGJ`, `R-52R0D`, `R-5MTN3`, `R-59V36`, `R-17MA0`, `R-X1SRH`, `R-X423Y`, `R-SHJD9`,
    `R-ZE775`, `R-6XCCZ`, `R-898GY`.
  - `R-BT3NF`, `R-KR3ZZ`, `R-AHHJP`, `R-79F3Y`, `R-W63AJ`, `R-HBK4S`, `R-0PJT2`, `R-5FJH2`, `R-P6SWG`, `R-NR3X6`,
    `R-60B0M`, `R-SMXDR`, `R-5M9VZ`, `R-EFR1A`, `R-X1137`, `R-92E25`, `R-EET3F`, `R-PMV86`, `R-X3N6Y`.

### Must change

Each edit lands in the PR whose code changes that boundary (PR number noted):

1. **`R-Y35VV` (`CONTRACT/keyboard-focus.md`, PR 3) — Confirmed verbatim with maintainer (record `R-SMCM7` in
   `spec-lore/HISTORY.md`):**
   - **Current:**
     `"While a terminal has focus, Tab, Escape, Enter and ordinary keys go to its program, even while an item waits; a waiting item takes none of a directly integrated agent's prompt editor's keys either (its own ask bar and open slash-command menu aside: R-N40W8 and the direct-agents slash-command rule)."`
   - **Planned:**
     `"While a terminal has focus, Tab, Escape, Enter and ordinary keys go to its program, even while an item waits, except the configured voice-dictation shortcut and Escape while voice dictation is opening or listening (which cancels dictation and arms the half-second double-Escape guard); a waiting item takes none of a directly integrated agent's prompt editor's keys either (its own ask bar, open slash-command menu, and active voice dictation aside: R-N40W8 and the direct-agents slash-command rule)."`
     Align detail paragraph (ordinary typing stays live during toggle dictation; active-dictation Escape cancels
     dictation and arms the 500 ms guard).
2. **`R-AP3N5` (`CONTRACT/settings-and-preferences.md`, PR 4) — Confirmed verbatim with maintainer (record `R-SMCM7` in
   `spec-lore/HISTORY.md`):**
   - **Current (detail):** General group lists: Sessions, Appearance, Terminal, Notifications, Credentials, Export &
     import, App (only with an active updater).
   - **Planned (detail):** General group lists: Sessions, Appearance, Terminal, Voice, Notifications, Credentials,
     Export & import, App (only with an active updater).
3. **`packaging/installer/CONTRACT.md` (PR 1, new rule — follows directly from settled behavior):**
   - **Current:** No current rule.
   - **Planned:** `install.sh` writes a non-empty `NSMicrophoneUsageDescription` into `Farhelm.app/Contents/Info.plist`
     on both fresh installs and in-place updates so macOS TCC prompts for microphone permission instead of aborting the
     installed app (`enforced_by: check:scripts/test-install-sh.sh`).
4. **`crates/farhelm-helm/src/preferences/CONTRACT.md` (PR 1, new rule — follows directly from settled behavior):**
   - **Current:** No current rule.
   - **Planned:** Nullable voice preference columns (`voice_shortcut`, `voice_preamble`, `voice_input_device_uid`) on
     the singleton `preferences` row: unset uses platform/product defaults, `null` restores defaults, omission keeps
     stored values; invalid `voice_shortcut` values (checked OS-independently against `RESERVED_VOICE_SHORTCUTS` and
     bare printable keys), `voice_preamble` values outside the strict printable ASCII prose allowlist (`A–Z`, `a–z`,
     `0–9`, ASCII space `0x20`, `. , : ; ! ? ' " - _ ( ) /`, trimmed non-empty, max 2,000 chars), or
     `voice_input_device_uid` values that are empty, contain control characters, or exceed 512 bytes are refused at
     `PUT` rather than clamped and read back as unset if stored (with no helm-side CoreAudio device-existence check so
     disconnected pinned devices stay pinned); `config_bundle` carries `voice_shortcut` and `voice_preamble`
     (`Column::Carried`) with fixed non-echoing refusals and resets `voice_input_device_uid` (`Column::Reset("NULL")`,
     citing `R-YDKKK`, `R-XQSR9`, `R-3F6RH`); older helms refuse the upgraded `helm.db` schema.
5. **`R-YDKKK` (`crates/farhelm-helm/src/store/CONTRACT.md`, PR 1 — follows directly from settled Decision #10):**
   - **Current (detail):** Ends the "Never exported" sentence with
     `"and the per-install preferences (last selection, visit history, last container host, What's new baseline, welcome, the retired workspace-trust memory and tunnel consent)."`
   - **Planned (detail):** Add `"pinned voice input device"` to that parenthetical per-install preferences list (summary
     unchanged).
6. **`crates/farhelm-proto/src/gui_api/CONTRACT.md` (PR 1, new rule — follows directly from settled behavior):**
   - **Current:** No voice preference wire/validation contract.
   - **Planned:** Document the new nullable voice fields on `farhelm_proto::ui_channel::Preferences` and the shared
     `farhelm-proto` voice-preference validators (`VoiceShortcut`, `VoicePreamble`, `VoiceInputDeviceUid`, with an
     `[[owns]]` claim in `gui_api/CONTRACT.md` if added as a new file under `mixed` `crates/farhelm-proto/src/`),
     without bumping `config_bundle::FORMAT_VERSION` (`R-X423Y`) or the helm–supervisor protocol.
7. **`R-QSAZ4`, `R-GP73S`, `R-MX3GK` (`CONTRACT/settings-and-preferences.md`, PR 1 & PR 4) and `R-ZX8CM`
   (`crates/gui/farhelm-gui/src/store/CONTRACT.md`, PR 1 — follows directly from settled behavior):**
   - **Current:** Omit voice dictation preferences and instant-save revert-and-report voice controls.
   - **Planned:** Add voice dictation preferences to `R-QSAZ4` (detail) and `R-ZX8CM` (summary & detail), and add
     instant-save voice keybind and input-device controls (including reverts and concrete error reporting from Settings,
     bottom details bar, and recording pill per `R-0GZCQ`/`R-ZAXXN`/`R-KJ5VF`) to `R-GP73S` and `R-MX3GK` (summaries &
     details).
8. **`R-1CMFX` (`crates/farhelm-desktop/INTERNALS.md`, PR 2 — follows directly from settled behavior) + module/manifest
   claims (`crates/farhelm-desktop/CONTRACT.md`, `crates/gui/farhelm-gui/CONTRACT.md`,
   `crates/gui/farhelm-gui/src/voice/CONTRACT.md`, and importing GUI module manifests in PR 2–4):**
   - **Current:** `R-1CMFX` lists status sounds, Mac keyboard-navigation preference, and GIO download open; `voice.rs`
     and `voice/` are unclaimed; `farhelm-desktop` has no `wire_depends` on `packaging/installer`.
   - **Planned:** Update both the summary parenthetical and detail of `R-1CMFX` to include macOS
     CoreAudio/AudioToolbox/AVFoundation microphone capture; add `[[owns]]` for `crates/farhelm-desktop/src/voice.rs`
     and `wire_depends = ["crates/farhelm", "packaging/installer"]` in `crates/farhelm-desktop/CONTRACT.md`; create
     exported `crates/gui/farhelm-gui/src/voice/CONTRACT.md` (using `src/voice/mod.rs` to avoid a `mixed` claim, with
     its own `depends`/`implements`); add `"crates/gui/farhelm-gui/src/voice"` to `exports` and `depends` of
     `crates/gui/farhelm-gui/CONTRACT.md`, `depends` of `crates/farhelm-desktop/CONTRACT.md`, and `depends` of every GUI
     module that imports it in PR 2–4 (`focus`, `terminal`, `direct_agent`, `session_pane`, `settings`, `desktop`).
9. **`R-VZAZZ` (`CONTRACT/desktop-chrome-and-ui.md`, PR 2 — follows directly from settled macOS-only v1 decision):**
   - **Current:** Summary: `"The desktop app has the same capabilities on macOS and Linux (list in detail)."`
   - **Planned:** Update **both** summary and detail so the summary is not a false absolute — Summary:
     `"The desktop app has the same core capabilities on macOS and Linux (list in detail; voice-dictated prompts are macOS-only in v1)."`
     Detail: note that voice-dictated prompts are macOS-only in v1 (Linux refuses cleanly with an actionable message per
     `R-EF0DR` and omits the resting details-bar mic picker).
10. **`R-REG31` (`CONTRACT/keyboard-focus.md`, PR 3), `R-B6QNX` (`crates/gui/farhelm-gui/src/focus/INTERNALS.md`, PR 3),
    `R-DBDAA` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 3), and `R-X7RG1`
    (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`, PR 3 — `R-4DGJ9` reconciliations of confirmed `R-Y35VV`):**
    - **Current:** `R-REG31` and `R-B6QNX` arm the 500 ms double-Escape guard only when Escape closes the last dialog or
      menu/layer; `R-DBDAA` omits active voice dictation from direct-agent empty-editor Escape priority; `R-X7RG1` omits
      active voice dictation and Settings rebind capture from Escape exceptions.
    - **Planned:** Update `R-REG31` and `R-B6QNX` so cancelling active voice dictation also arms the 500 ms guard;
      update `R-DBDAA`'s detail so active voice dictation takes Escape ahead of prompt retraction or turn cancel; update
      `R-X7RG1` to state explicitly that open focus-taking layers (such as the mic-picker popover) still take `Escape`
      first per `R-RPNXY`, Settings keybind-rebind capture runs via `arm_key_capture` (`R-ZTWH0`), and otherwise active
      voice dictation takes `Escape` to cancel and arm the 500 ms guard (`R-Y35VV`, `R-B6QNX`).
11. **`R-54985` (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`, PR 3) and `R-WDPFA`
    (`crates/gui/farhelm-gui/src/focus/INTERNALS.md`, PR 3 — follows directly from settled behavior):**
    - **Current:** `R-54985` names only the quick-launch sequence; `R-WDPFA` states nothing waits for a key release.
    - **Planned:** Include Settings keybind-rebind capture in `R-54985` (disarming on section change or Settings close
      per `R-KMZ31`), and note in `R-WDPFA` that voice dictation observes window key-up and `ModifiersChangedEvent`
      separately from the focus coordinator's after-close guards.
12. **`R-E29QB` (`CONTRACT/terminal-core.md`, PR 3/PR 4 — follows directly from settled Decisions #1, #3, #6; record
    reconciliation in `spec-lore/HISTORY.md` per `R-SMCM7`/`R-4DGJ9`):**
    - **Current:**
      `"A terminal session has no composer, no message abstraction and no send button; only an experimental directly integrated agent's surface has a prompt editor (R-P2FZ3)."`
    - **Planned:** Summary:
      `"A terminal session has no composer, no message abstraction and no send button (the transient toggle-to-talk voice pill's Send control aside); only an experimental directly integrated agent's surface has a prompt editor (R-P2FZ3)."`
      Detail: note that an active toggle-to-talk voice pill may offer a **Send** control that ends recording, uploads
      `voice-<n>.wav`, and pastes the preamble and host path into the live terminal without introducing a text composer
      or message abstraction.
13. **`R-F7DP1` (`CONTRACT/session-view.md`, PR 4 — follows directly from settled Decisions #4 and #5):**
    - **Current:**
      `"The bottom bar is about one tab-strip row high and shows status, session name, host, age, the branch mark when present, directory and command line, in that order."`
    - **Planned:** Summary:
      `"The bottom bar is about one tab-strip row high and shows status, session name, host, age, the branch mark when present, directory, command line, and (on macOS) the compact microphone picker button, in that order."`
      Detail: note that the microphone picker button is macOS-only in v1 (matching `R-VZAZZ`), stays pinned without
      ellipsizing ahead of directory/command line (`R-2RQ74`), and sits in the bottom bar's Tab order (`R-HD5JQ`).
14. **`R-8SP9C`, `R-1W0T8` (`CONTRACT/desktop-chrome-and-ui.md`, PR 4 — follows directly from settled behavior):**
    - **Current:** Omit voice dictation from Keyboard shortcuts and its platform display rule.
    - **Planned:** Update **both** summaries and details — `R-8SP9C` summary adds
      `"and (on macOS) the configured voice-dictation trigger"` (naming its exact group in detail, reflecting the pushed
      preference per `R-A39SS`); `R-1W0T8` summary adds `"and the macOS-only configurable voice-dictation trigger"`.
15. **`R-FCTN5` (`crates/gui/farhelm-gui/src/settings/INTERNALS.md`, PR 4 — follows directly from settled Decisions #9
    and #10):**
    - **Current:** Detail enumerates closing-refusal scroll targets without the Voice page.
    - **Planned:** Add the Voice page's instant-save controls (revealed with their failure line) and in-page preamble
      field (revealed on refusal when closing Settings).
16. **New product part `CONTRACT/voice-dictation.md` (PR 3, with brief cross-references in `CONTRACT/terminal-core.md`
    and `CONTRACT/terminal-tabs.md`, and manifest/docs mappings — follows directly from settled behavior):**
    - **Current:** No current product part.
    - **Planned:** Specify macOS Right Option default + hold/quick-tap toggle + lone-modifier combo cancel, truthful
      first-PCM-buffer Amber→Green readiness, live zero-restart CoreAudio device picker (pill + bottom session bar +
      Settings) & unplugged pinned-mic failure with one-click switch, 10-minute auto-stop-and-upload cap,
      `voice-<n>.wav` upload & preamble + safe auto-Enter injection on the main agent surface (terminal + direct-agent
      ACP), plain shell tab refusal, IME marked-text gating, and cancellation on tab/session switch, reset,
      displacement, or Quit. Declare honest `implements` or narrow `implements_rules` for `"voice-dictation"` across
      every implementing module (including `vendor/CONTRACT.md`, `packaging/installer/CONTRACT.md`, `preferences`,
      `store`, `gui_api`, `farhelm-desktop`, `farhelm-gui`, `voice`, `focus`, `terminal`, `direct_agent`,
      `session_pane`, `settings`, `settings/search`, `desktop`), and add `"voice-dictation"` to `website/CONTRACT.md`'s
      `[[docs]]` mappings for `website/src/content/docs/docs/using/work-in-a-session.mdx`, `keyboard-shortcuts.mdx`, and
      `settings.md`.

### Planning checklist of concerns

- **`R-3BX7G` (helm–supervisor wire / stored launches):** No — reuses existing session attachment uploads unchanged; new
  preferences live only on the embedded helm–GUI `ui_channel`.
- **`R-6D400` (terminal/agent hosts / hello / adoption / replay):** No — injects via existing `GridInput` paste/input
  and direct-agent composer APIs.
- **`R-RDJKN` (get.farhelm.io / farhelm.io / feedback):** No — zero new outbound network requests (`R-X654M`).
- **`R-ZM4W8` (what survives restart / schema / file format / stored data):** Yes — `helm.db` `SCHEMA_VERSION` bump for
  `preferences` columns + explicit `config_bundle.rs` export/import classification & validation (`Column::Carried` for
  shortcut/preamble, `Column::Reset("NULL")` for `voice_input_device_uid`). Opened
  `crates/farhelm-helm/src/preferences/CONTRACT.md`, `crates/farhelm-helm/src/store/CONTRACT.md` & `INTERNALS.md`,
  `CONTRACT/settings-and-preferences.md`, and `CONTRACT/durability-and-upgrades.md`.
- **`R-QMPWJ` (older session / resumed conversation compatibility):** No — uploaded `voice-<n>.wav` files are ordinary
  session attachments.
- **`R-C5698` (installer / updater / release / older installer compatibility):** Yes — `scripts/install.sh` adds
  `NSMicrophoneUsageDescription` to `write_info_plist`. Opened `packaging/installer/CONTRACT.md` & `INTERNALS.md`,
  `SHARED/mac-bundle-layout.md`, `SHARED/updater-installer.md`, and `crates/farhelm-desktop/src/updater/CONTRACT.md`.
- **Path-independent concerns:**
  - _Wire/persisted row/fixture:_ Yes (`helm.db` migration + `config_bundle.rs` keeping `FORMAT_VERSION = 1` per
    `R-X423Y` + `ui_channel::Preferences`).
  - _Restart survival:_ No new durable runtime state (active capture stops cleanly on `Host::on_quit`; uploaded WAVs
    follow `R-FGZ0Q`/`R-A24HN`).
  - _Installer/Mac bundle:_ Yes (`NSMicrophoneUsageDescription` in `Farhelm.app/Contents/Info.plist`).
  - _Agent CLI / terminal view:_ No CLI change; agent sees an ordinary user-pasted prompt + attachment path.
  - _Outbound connection / credential / trust / destructive:_ Yes (macOS TCC microphone permission boundary; local
    user-initiated only; zero new outbound connections, credentials, or destructive actions; opened
    `CONTRACT/security.md`).
  - _Per-harness/per-provider branch:_ No — harness-agnostic (`R-48XTJ`).

## Release note

**You can now dictate prompts by voice into a session.** Hold Right Option to push-to-talk or tap it to toggle
hands-free recording (rebindable in Settings)—Farhelm shows when your microphone is live, lets you switch input devices
on the fly without restarting, uploads the audio file to the session's host, and submits it with a brief preamble so the
agent can hear and act on it directly. This is meant for models that can multimodally interpret voice in the context of
your session; otherwise, using your desktop's regular voice dictation software is usually a better choice.

## Decisions

### 2026-12-21: answer to a blocked question

The question, as the executor put it:

> Blocked while landing on 2026-12-21 (claim 4acbf0).
>
> ### Blocked at landing: two gaps in voice dictation
>
> The landing monitor blocked this plan at landing. None of its four PRs (#5835, #5836, #5839, #5843) has merged, so
> main holds nothing of voice dictation yet.
>
> #### What changed underneath the plan
>
> While this plan was being built, main gained idle auto-suspend for billed sandboxes (plan `disposable-auto-suspend`).
> While the helm is connected, Farhelm now suspends an idle Tensorlake sandbox after a configurable idle time: 30
> minutes by default, shortest preset 15 minutes, and 5 minutes through the API. Only certain things keep it awake: a
> running agent, terminal and direct-agent input, and in-flight work such as an attachment upload.
>
> The landing rebased the stack onto that main, merged the two plans' Settings and Export & import additions,
> regenerated the GUI test pictures, and pushed it. On the rebased stack,
> `cargo clippy --workspace --all-targets -- -D warnings` passed, and so did the library tests of the helm, protocol,
> desktop and GUI crates and the tests of the patched UI toolkit the plan touches (recorder runs fb04a06d, a9465152,
> d08bbc13, 369dcd57 and e1c2bab0, on an arm64 Linux test machine).
>
> The landing's spec-compliance review found two gaps that no decision covers: one where voice dictation meets the new
> auto-suspend, and one in the automatic Enter.
>
> #### Question 1: dictating in a billed sandbox can silently lose the recording
>
> In a Tensorlake sandbox with idle auto-suspend on, a recording can be discarded without a word about it. If the idle
> time runs out while the user is speaking, the sandbox suspends and its terminal stops taking input. The session shows
> as suspended, but nothing says that up to 10 minutes of speech was lost. Nothing about an open recording reaches the
> helm, so speaking does not count as activity. Uploading and typing the prompt afterwards do count, so only the
> recording itself is exposed.
>
> The realistic trigger: the agent finished its turn, the user comes back after a while and starts dictating. At the
> default 30 minutes, that takes 20 or more idle minutes before dictating. At the 15-minute preset, 5 idle minutes are
> enough. At the 5-minute minimum, any recording longer than 5 minutes can be lost even right after the user typed.
>
> Options:
>
> - **(a) An open recording counts as activity.** The desktop app tells the helm while a recording is open, and the
>   sandbox stays awake until the recording ends or is cancelled. The cost is a new message from the desktop app to the
>   helm (a wire protocol bump) and a sandbox billed for up to 10 more minutes.
> - **(b) Accept the gap, but say so.** If the sandbox suspends during a recording, the recording is discarded with a
>   visible notice instead of silently. No new message. A user who dictates after a pause can still lose up to 10
>   minutes of speech.
> - **(c) Keep the recording on the Mac.** If the sandbox suspends during a recording, stop it, keep the audio, and
>   offer to send it once the user resumes the sandbox. No new message and no speech lost, but more interface (a held
>   recording the user has to act on), and the prompt waits for a resume the user may not want yet.
>
> Recommendation: (a). Losing dictated speech is the worst outcome this feature has, a sandbox the user is talking to is
> not idle, and (a) needs no new interface.
>
> A second, smaller call goes with it: a suspension for some other reason (the user's own Suspend, say) should end the
> recording with a notice saying the speech was discarded, never silently. Recommended either way.
>
> #### Question 2: the automatic Enter can answer an agent's own permission prompt
>
> A concrete case: the user starts dictating while the agent is still working. While they speak, the agent stops to ask
> permission to run a command. When the dictated prompt arrives, the automatic Enter answers that question, usually with
> the highlighted yes.
>
> After a voice upload into a terminal agent, Farhelm pastes the prompt and presses Enter for the user (the plan's
> decision 6, which you approved). It skips the Enter if the user typed, or a Farhelm dialog opened, while the prompt
> was being uploaded. It does not look at the agent itself. If the agent is showing its own permission prompt when the
> dictated prompt arrives (one that was already open, one that opened during the recording, which can last up to 10
> minutes, or one that opened during the upload), the pasted text and the Enter go to that prompt. Enter there usually
> picks the highlighted answer, which can approve a tool call the user did not mean to approve. For directly integrated
> agents the plan already skips the automatic send while a permission request is open (decision 7). Farhelm's rules
> already refuse an agent-requested prompt delivery to a session reading waiting or unknown, for the same reason, though
> that feature is currently turned off (R-6Z7RJ).
>
> Options:
>
> - **(a) Accept the gap.** Automatic Enter keeps working for every terminal agent, whatever its status reads. If the
>   agent is asking something when the prompt lands, the Enter can answer it, including approving a tool call the user
>   did not mean to approve. The voice rules record this as an accepted gap.
> - **(b) Hold back on a questioning agent.** When the session's detected status reads waiting as the prompt arrives,
>   type nothing and show the uploaded recording's path, as already happens after a tab switch. When it reads unknown,
>   paste without Enter. This checks at delivery, so it covers all three cases above. It breaks a current promise: today
>   a wrong status reading never affects what the user types (R-4MQ7F). Under (b), a wrong reading can hold back the
>   user's own dictated prompt or drop its Enter, and agents whose status reads unknown never get the automatic Enter.
>   Status detection is heuristic, and some agents' permission prompts never read as waiting, so (b) narrows the gap
>   rather than closing it.
> - **(c) Never press Enter for terminal agents.** Paste only, and the user presses Enter. This closes the gap
>   completely and needs no status detection, but it gives up hands-free sending in terminal sessions, which decision 6
>   asked for.
>
> Recommendation: (b). It keeps the hands-free sending decision 6 asked for in the common case, applies the reasoning
> Farhelm's rules already use for agent-requested delivery, and the worst case of a wrong reading is that the user
> pastes or presses Enter themselves.
>
> #### Fixes for the executor either way
>
> No decision is needed here. The review also found small spec-wording and test-fixture fixes. None changes behavior.
> The landing left them to the executor rather than fixing them itself, because the stack goes back to it once this
> block is answered, and the answers above change the same rules and need another review of the stack anyway:
>
> - The microphone preferences contract is about 1 KB over its 15 KB size budget, which fails the spec check. Move the
>   paragraph that explains how Export & import classifies the voice fields to the module's internals file.
> - The protocol crate's GUI API contract does not declare the voice rule on which surfaces can be dictated to, although
>   its code serves it.
> - The Settings rule's summary that lists what saves at once (R-2743Q) now names the idle picker but not the Voice
>   shortcut and microphone choice. Its detail should also say that the Voice preamble saves with the footer's Save.
> - The Export & import rule's summary (R-CC2S1) should say that per-install preferences such as the pinned microphone
>   stay on this machine.
> - The keyboard rule for keys the terminal always receives (R-R3P45) needs to exempt the voice shortcut and Escape
>   during dictation, as decision 8 already approved. The rule for which layer takes Escape (R-X7RG1) should say that an
>   armed quick-launch key capture also comes before dictation.
> - A notices test that rebuilds an older database schema should also drop main's new idle-timeout column.
>
> The Settings, keyboard shortcuts and session docs pages will be stale once this lands. That is left for a docs
> refresh, since plans do not edit docs pages.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop the plan.

Resume from the open PRs. The landing already rebased them onto a main that has idle auto-suspend. It moved voice
dictation's database step after the idle timeout's and merged both features' Settings and Export & import text. Build on
that.

1. **An open recording keeps its sandbox awake.** Take option (a) of question 1. While a voice recording is open
   (opening the microphone, listening, or paused waiting for a replacement input), the desktop app tells the helm. The
   helm then treats the recording's host as active, the same way it treats an in-flight upload: idle auto-suspend waits
   until the recording ends or is cancelled, and the full idle interval counts from then. If the app disconnects or
   quits, the hold ends with it, so a crashed app cannot keep a sandbox awake. Bump the wire protocol for the new
   message. Write this into the idle auto-suspend rule's detail (R-AM9XZ) and the voice rule on discarding a recording,
   and test that an open recording blocks auto-suspend and that a disconnect releases it.
2. **A suspension that still happens ends the recording with a notice.** The user's own Suspend, or a suspension from
   outside Farhelm, can still freeze a host during a recording. Add suspension of the target's host to the voice rules'
   list of things that end a recording, and show a notice saying the recording was discarded because the host was
   suspended. Never discard it silently.
3. **No automatic typing into an agent that is asking something.** Take option (b) of question 2. When a terminal voice
   upload finishes and the session's status reads waiting, type nothing and show the uploaded recording's path, as after
   a tab switch. When it reads unknown, paste the prompt without pressing Enter. Otherwise keep the existing rules for
   when Enter is skipped. Record the remaining gap in the voice rule for a terminal prompt: status detection is
   heuristic, so a permission prompt that does not read as waiting can still receive the Enter. Add this use of status
   to the rule that lists where status affects behavior (R-4MQ7F), keeping its promise that status never gates the
   user's own typing. Test both the waiting and the unknown case.
4. **Fix the review's smaller findings in the owning PRs.** These are the items under "Fixes for the executor either
   way" in the Blocked question. Bring the microphone preferences contract under its size budget by moving the Export &
   import classification paragraph to the module's internals file. Add the voice rule on which surfaces can be dictated
   to to the protocol crate's GUI API contract's `implements_rules`. Add the Voice shortcut and microphone choice to the
   Settings save-at-once summary (R-2743Q), and say in its detail that the preamble saves with the footer's Save. Say in
   the Export & import summary and detail (R-CC2S1) that per-install preferences such as the pinned microphone stay on
   this machine. Exempt the voice shortcut and Escape during dictation from the terminal pass-through rule (R-R3P45).
   Put armed keyboard capture ahead of dictation in the Escape rule (R-X7RG1). Drop the idle-timeout column in the
   notices test fixture that rebuilds an older schema.
5. The landing regenerated the GUI goldens for the rebased stack. Regenerate and publish them again after these changes
   if any rendered scene changes.
6. Optional, if the app's vendored icon set has a microphone glyph: give the Settings Voice page a microphone icon. It
   currently shows a gauge, which does not suggest voice.

### 2026-12-21: answer to a blocked question

The question, as the executor put it:

> Blocked while landing on 2026-12-21 (claim 0ea822).
>
> ### Blocked at landing: the recording bar and the new permission layout, plus two smaller calls
>
> The landing monitor blocked this plan at its second landing. Nothing merged; main holds none of the plan's four PRs.
> The answers to the earlier block are built as decided: an open recording keeps a billed sandbox awake, and no
> automatic Enter goes to a terminal agent whose status reads waiting or unknown. The stack rebased onto main and its
> checks passed (below). What blocks it is one interaction with work that landed meanwhile, two smaller behavior calls,
> and spec wording the landing review found untrue.
>
> #### What landed meanwhile
>
> The `antigravity-acp-turn-transcript` plan reworked the view of a directly integrated agent session (the kind
> Antigravity sessions use). A pending permission request now stays on screen above your draft even in the smallest
> supported window (720×560, at any text size): the request's details shrink first, its answer buttons scroll only after
> that, and an answer counts only when its button is fully on screen (R-F20D9). The view keeps that promise by setting
> aside room for the warnings, attachment chips, upload strip and slash menu.
>
> #### The problem
>
> The promise above does not hold while you record. Terminal sessions are not affected.
>
> This plan shows the voice recording bar (amber or green, with the microphone picker, Cancel and Send) between the
> transcript and the permission request. The room the view sets aside does not include it. You can start recording while
> a request is up, and a request can arrive while you record. In the smallest window with warnings and attachments
> showing, the bar takes 60 to 125 pixels (depending on how its controls wrap) from the request and the draft:
>
> - the answer buttons start scrolling sooner than the layout promises, and the draft can be pushed down;
> - in the fullest case (every warning, attachments, an upload, a request and a recording at once), the request and the
>   editor are pushed below the window's lower edge. The "fully visible" check looks only inside the answers' own scroll
>   area, so pressing an answer's key could still approve an answer you cannot see.
>
> Is that acceptable until a follow-up, or must it be fixed before landing?
>
> #### Options
>
> 1. **Count the recording bar in the set-aside room while it shows.** In a small window, a recording during a request
>    takes its room from the transcript and the request's details instead. In the fullest case the answers scroll in
>    their own area, which the layout already allows, but they never go off screen. Add smallest-window tests with a
>    recording, and name the bar in the layout rule. Recording stays allowed while a request waits. Recommended: it
>    keeps both features, and only a crowded small window changes.
> 2. **Hide or refuse recording while a permission request waits.** Simpler layout, but you could no longer dictate
>    while the agent waits for your answer, which the plan allows today.
> 3. **Land as is and fix later.** Voice dictation reaches main now, with a way to approve an off-screen answer by
>    keyboard in the fullest case.
>
> #### Two smaller behavior calls
>
> - **Linux and the default shortcut.** The plan's decisions said Linux refuses dictation clearly. With the default
>   shortcut (Right Option) nothing happens at all on Linux, because the Linux build cannot tell which modifier key was
>   pressed (the plan chose not to add that). Only a configured key or chord shows the "requires macOS" message.
>   Recommendation: accept, and correct the Linux sentence in the desktop rule (R-VZAZZ) and in the voice shortcut rule.
> - **Status right after a supervisor restart.** The automatic Enter follows the status the session list shows. After a
>   supervisor restart the list keeps the agent's last status instead of showing "unknown" (R-PR742). So an agent last
>   shown as idle still gets the Enter, even if it is now asking something. Recommendation: accept and say so beside the
>   existing gap that status detection is a heuristic (R-4MQ7F). The alternative is to read the restarted supervisor's
>   own provisional status, which withholds the Enter until the agent is read again.
>
> #### Spec wording to align with the code (for the executor)
>
> - The direct-agent Shift+Tab order (R-7Q1B1) leaves out the recording bar's controls, which come after "Permission
>   details" and before the upload strip.
> - Escape while the slash menu is open during dictation cancels the dictation and leaves the menu open (the plan puts
>   dictation's Escape after only the focus-taking layers, and the slash menu does not take focus). The direct-agents
>   menu detail (R-QHC43) and the slash-menu rule (R-51AQN) still say Escape closes the menu.
> - The supervisor's typing rule (R-76E2N) reads as if no typing path checks status. The supervisor's still does not;
>   the desktop app's check before typing a voice prompt is separate.
> - The harness submit rule (R-D8ZF7) implies other prompt routes would use each harness's own submit key. Voice
>   delivery sends Enter for every harness, as decided.
> - The terminal paste rule (R-E29QB) says the recording is pasted. When the agent reads waiting, nothing is typed.
> - A doc comment on the new recording message in the protocol crate restates the helm's release guarantee instead of
>   citing its rule.
>
> #### Checks
>
> On the rebased stack, on an arm64 Linux test machine: `cargo clippy --workspace --all-targets -- -D warnings` passed.
> `cargo nextest run --lib` passed for `farhelm-helm` (2302 tests, run 7700d7b2-6123-405d-9be3-0f6021e043fa),
> `farhelm-proto` (382, run 11c84ffc-2405-4d78-9d02-5f4d08509f56) and `farhelm-gui` (4652, run
> 08de84dd-ec1d-4d4d-b28a-3895883d64ea). The rebase conflicted only in the direct-agent module's spec summary list,
> where the landing kept both plans' text.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop the plan.

Resume from the open PRs. The landing already rebased them onto a main that has the reworked Antigravity session view.
The only conflict was the direct-agent module's spec summary list, where it kept both plans' text. Build on that.

1. **Make room for the recording bar in the permission layout.** Take option 1. While the voice recording bar shows on a
   directly integrated agent's view, count its height in the room the view reserves beside a permission request and in
   the editor's height budget, so the permission request's guarantees hold with a recording open: the details shrink
   before the answers scroll, the draft stays visible, and no answer button can end up under the window's edge or the
   editor. Recording stays allowed while a request waits. If the pill can wrap to several lines in a narrow pane, either
   budget its tallest form or keep it to one line while a request waits; choose whichever keeps the code simpler.
   Correct the code comment that says the bar takes its room from the transcript. Add "the voice dictation status" to
   the list of allowances in the direct-agent permission layout rule's detail (R-F20D9). Extend the transcript plan's
   smallest-window tests (`ask_details_shrink_before_wrapped_buttons_in_a_minimum_window` and
   `a_startup_ask_fits_beside_both_draft_warnings`) with variants that show the recording indicator, and cite them from
   that rule.
2. **Keep the voice status check on the status the session list shows.** Do not switch it to the supervisor's
   provisional status. After a supervisor restart the helm keeps the last status it saw rather than "unknown" (R-PR742),
   so an agent that last read idle still gets the automatic Enter. Accept that and say so: correct the status rule's
   detail (R-4MQ7F) and the voice part's terminal-delivery rule to name the status the session row carries, the blocked
   mark aside, and the restart case.
3. **Linux and the default shortcut: accept.** Do not add Linux modifier-key plumbing. Correct the Linux sentence in the
   desktop chrome rule's detail (R-VZAZZ) and in the voice part's shortcut rule: the default lone-modifier shortcut is
   not recognized on Linux, and only a configured key or chord explains that dictation needs macOS. Leave both
   summaries, which already say macOS-only.
4. **Fix the spec wording the review found untrue,** in the owning PRs:
   - Shift+Tab order in the direct-agent internals (R-7Q1B1): the voice indicator's controls come after "Permission
     details" and before the upload strip's stop, while the bar shows. Add a test if one is cheap.
   - Escape with the slash menu open during dictation: keep the plan's order (dictation's cancel comes first, the menu
     stays open). Say so in the direct-agents part's menu detail (R-QHC43) and in the slash-menu rule's summary and
     detail (R-51AQN), and add a test that pins it.
   - The supervisor typing rule (R-76E2N): the supervisor still never gates attached-client typing on status; say that
     the desktop app's check before typing a voice prompt is separate.
   - The harness submit rule (R-D8ZF7): say that the desktop app's voice delivery sends Enter for every harness.
   - The terminal paste rule (R-E29QB): the recording is uploaded, and the voice part's delivery rule decides whether
     the preamble and path are pasted.
   - The doc comment on the new recording message in `crates/farhelm-proto/src/ui_channel.rs`: cite the rules instead of
     restating the helm's release guarantee.
5. **Optional, if cheap:** shorten the input-method notice ("Recording attached without the voice preamble …") so it
   fits two lines beside a permission request at the narrowest width; add a test that a displaced UI channel releases
   the recording hold; mention the recording hold in the helm manager internals' list of activity guards (R-G5W07).

Run the narrow tests for what you change, the direct-agent and voice selections in `farhelm-gui`, clippy with warnings
denied, and `scripts/spec-for check`. Regenerate the GUI goldens only if a saved scene changes.
