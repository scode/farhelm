# Voice controller, picker tooltips, and error notices flatten HostText and drop BiDi isolation

Reviewed commit: b274c26b8971613993359b0f3e0e96b9b28baa75

## TLDR

When a microphone name or a microphone-change failure message contains right-to-left characters, Farhelm converts it out
of `HostText` into a plain string (stripping Unicode left-to-right direction isolates) and concatenates it directly with
app wording in the microphone button's tooltip and top error banner, so right-to-left text can reorder Farhelm's
surrounding words.

## Details

Bucket: `other`. Control and explicit BiDi-override characters are still escaped through `HostText::from_host`
(`farhelm_proto::text::escaped`), so invisible-character spoofing is blocked; the gap is missing LRI/PDI direction
isolation (`U+2066`..`U+2069`) when right-to-left external text meets app prose in informational tooltips and banners,
plus bypassing the `HostText`/`HostSentence` type boundary (`R-7KPFS`, `R-BHA03`, `R-V21EK`, `R-N9C6S`, `R-95RYK`).

From the trailing review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only. Deduplicated across `voice-controller-and-wire/f2` and
`voice-controls-and-settings/f1`.

### Voice controller flattens CoreAudio device names via `HostSentence::accessible_name()`

Reviewer record `voice-controller-and-wire/f2` (finding, log line 7); location:
`crates/gui/farhelm-gui/src/voice/controller.rs:661`.

- Reviewed commit: `2c9ee46870f3ab5e86884c91f4acd230e51c1e0b` (lines shifted to `684-687` at
  `b274c26b8971613993359b0f3e0e96b9b28baa75`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`

In `crates/gui/farhelm-gui/src/voice/controller.rs`:

- `Status::label` (line 177) stores the microphone display label as a plain `String` rather than a typed representation
  distinguishing app-authored labels ("System Default", "Unavailable") from external `HostText` device names.
- `Controller::open` (lines 661-664 at `2c9ee468`; lines 684-687 at `b274c26b`) flattens CoreAudio's external
  `device.name` to a plain `String` via
  `HostSentence::new("voice-mic").host(&HostText::from_host(device.name)).accessible_name().to_string()`.

`HostSentence::accessible_name()` deliberately omits the `U+2066`/`U+2069` isolates that `HostSentence` rendering
inserts (`crates/gui/farhelm-gui/src/host_text.rs:582-657`). Per `crates/gui/farhelm-gui/src/voice/CONTRACT.md`
(`R-WJQ5D`), `CONTRACT/voice-dictation.md` (`R-PPJJJ`), and `crates/gui/farhelm-gui/src/components/CONTRACT.md`
(`R-7KPFS`, `R-BHA03`, `R-V21EK`, `R-N9C6S`, `R-95RYK`), external device names must stay `HostText` and meet app words
only through `HostSentence`.

### Voice overlay tooltips and error notices concatenate `.accessible_name()` with app words

Reviewer record `voice-controls-and-settings/f1` (finding, log line 14); location:
`crates/gui/farhelm-gui/src/voice/overlay.rs:331`.

- Reviewed commit: `b274c26b8971613993359b0f3e0e96b9b28baa75`
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`

In `crates/gui/farhelm-gui/src/voice/overlay.rs` at `b274c26b8971613993359b0f3e0e96b9b28baa75`:

1. `picker_error` (`overlay.rs:475-483`) runs
   `HostSentence::new("voice-failure").host(&HostText::from_host(reason)).accessible_name()`, concatenates
   `format!("{action} {reason}")`, and posts `Notice::VoiceInputFailed(SharedString)`.
   `crates/gui/farhelm-gui/src/main_view.rs:593` renders `Notice::VoiceInputFailed` with `Banner::new(notice.text())`
   (plain app text, no isolates), unlike `Notice::InterruptedUpload` (`main_view.rs:609`), which passes a `HostSentence`
   to `Banner::new(...)`.
2. `Picker::render` (`overlay.rs:331-344`) takes `self.0` (the pre-flattened `String` produced via `.accessible_name()`
   in `voice/overlay.rs:363-375` or `voice/controller.rs:684-687`), concatenates `format!("Microphone: {label}")`, and
   passes it to `HoverHelp::tooltip(name.clone())` instead of `HoverHelp::sentence(...)`, violating `R-95RYK` and
   `R-N9C6S`.
3. `devices()` (`overlay.rs:363-375`) flattens `HostText::from_host(device.name)` to a plain `String` instead of keeping
   `HostText` (`R-7KPFS`), so downstream callers (`Picker`, `Menu::render` at `overlay.rs:454`, and
   `settings/voice.rs:277`) lose the typed host value.

How to verify: Supply an `InputDevice` whose `name` contains RTL letters (e.g. `"אבג mic"`) or call
`picker_error("Couldn't change the microphone.", "אבג", cx)` and inspect the rendered tooltip/banner text runs: no
`U+2066`..`U+2069` isolate wraps the external text, unlike `HostSentence::drawn_text()`.

Fix: Replace `Status::label: String` and `devices()`'s plain `String` name with typed `HostText` (e.g.
`enum InputLabel { None, Unavailable, SystemDefault, Device(HostText) }`), store structured action + optional `HostText`
reason on `Notice::VoiceInputFailed` so `main_view::banner` builds a `HostSentence` (matching `InterruptedUpload`), and
build `Picker::render`'s tooltip with `HoverHelp::sentence(HostSentence::new(...).text("Microphone: ").host(&name))`.

### Provenance

Trailing code review of `a0bcc9b133dc13ff8e60a9386ebcb52a58cd3f00..2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282` (run
`69d3f120-286b-4b3f-a916-8cfe1abd748b`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `voice-controller-and-wire/f2` (finding), group `voice-controller-and-wire`, findings log line 7
- `voice-controls-and-settings/f1` (finding), group `voice-controls-and-settings`, findings log line 14
