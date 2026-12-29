# Name the default microphone and warn before the ten-minute dictation cap

**Executor effort:** Small — two focused PRs across desktop CoreAudio device enumeration and the GUI voice pill/settings
surfaces, with no protocol, wire, or persistence changes.

## Goal

Fix two remaining voice dictation usability gaps from the `user-experience-tweaks` effort:

1. **Name the active default microphone (`default-microphone-never-named.md`):**
   - Extend `InputDevice` in `crates/gui/farhelm-gui/src/voice/mod.rs` with `pub default: bool`, and add
     `VoiceEvent::Bound(Option<String>)` so the recorder can report the actual CoreAudio input name it bound when
     opening System Default after macOS grants permission.
   - In `crates/farhelm-desktop/src/voice.rs`:
     - In `mac::devices`, query CoreAudio's current default input device ID via
       `property(SYSTEM, b"dIn ", b"glob").ok().and_then(|v| v.first().copied())` (degrading gracefully if the `dIn `
       lookup fails so connected inputs stay listed) and mark `default: default == Some(id)` on each returned
       `InputDevice`.
     - In `mac::record`, when `uid.is_none()` (System Default), right after `resolve(uid)?` and
       `Queue::open(&uid, events)?` succeed, send `VoiceEvent::Bound(text(id, b"lnam").ok())` on `events`. That
       guarantees the recording pill names the exact microphone that `Queue::open` bound even if the macOS default
       changed while waiting on the microphone permission prompt (`authorize`), and falls back to plain
       `"System Default"` if `lnam` cannot be read.
   - Share one device-list and label-formatting module in `crates/gui/farhelm-gui/src/voice/overlay.rs`:
     - Return `ListedDevice { pub uid: String, pub name: HostText, pub default: bool }` from `overlay::devices(cx)` so
       both the popover menu and Settings reuse the same snapshot.
     - Add `pub(crate) fn system_default_sentence(id: &'static str, default: Option<&HostText>) -> HostSentence` that
       always returns a `HostSentence`: `"System Default (<name>)"` when a default input is known (escaping
       hidden/invisible characters under `R-07RYQ` and isolating direction under `R-V21EK` and `R-N9C6S`), and plain
       `"System Default"` (never `"System Default ()"`) when `default` is `None`.
     - Add a sibling `pub(crate) fn pill_default_label(default: Option<&HostText>) -> Line` for the recording pill chip
       that puts the device name first — `HostSentence::new("voice-mic").host(name).text(" (System Default)").into()` —
       when `default` is `Some(name)` and `"System Default".into()` when `None`. Putting the device name first prevents
       the `134 px` chip truncation from hiding the microphone name behind `"System Default (M…"` (especially in a
       directly integrated agent's inherited monospace), while hover help (`"Microphone: <name> (System Default)"`) and
       the accessible name carry the full text (`R-95RYK`).
   - Wire both helpers into all three places that show System Default:
     - **Recording pill** (`crates/gui/farhelm-gui/src/voice/controller.rs`): in `Controller::open`, when `status.uid`
       is `None`, look up `devices.into_iter().find(|d| d.default)` and format `status.label` via
       `overlay::pill_default_label(...)` (so the chip names the expected default immediately while
       `Opening microphone…`). In the event task, handle `VoiceEvent::Bound(name)` directly (mirroring
       `VoiceEvent::Samples`, without changing `Phase::Opening` readiness under `R-22S1P`): when
       `state.serial == serial` and `capture.status.uid.is_none()`, replace `capture.status.label` via
       `overlay::pill_default_label(name.map(HostText::from_host).as_ref())` and redraw if the label changed and
       `capture.intent != Intent::Send`. In `Capture::collect`, ignore `VoiceEvent::Bound(_)` like `VoiceEvent::Ready`.
     - **Microphone menu** (`crates/gui/farhelm-gui/src/voice/overlay.rs`, `open_menu` and `Menu::render`): drop the
       `Option` around `HostSentence` in `Menu.items` (`Vec<(Option<String>, HostSentence, FocusHandle)>`) and build the
       first System Default row unconditionally with `system_default_sentence("voice-default", default)` (plain
       `"System Default"` when none is marked or `devices(cx)` returns an error), always passing
       `.drawn_label(name.clone())`. Keep the default device listed separately in the device entries below so users can
       still pin it explicitly.
     - **Settings → General → Voice** (`crates/gui/farhelm-gui/src/settings/voice.rs`, `SettingsDialog::voice_page`):
       build the `""` System Default `SelectOption` unconditionally via
       `SelectOption::sentence("", overlay::system_default_sentence("voice-default", default), HoverHelp::tooltip("Follow your Mac's current microphone"))`,
       where `default` is the `default == true` device when `controls.devices` is `Ok(devices)`. Both the closed
       `Select` control (when System Default is chosen) and its opened dropdown show `"System Default (<name>)"` (or
       plain `"System Default"` when unknown/unavailable) and refresh on reopening Voice or the dropdown (`R-PPJJJ`).
   - Update `InputDevice` literals in test/golden fakes (`crates/gui/farhelm-gui/src/goldens/settings.rs`,
     `crates/gui/farhelm-gui/src/settings/voice_tests.rs`, `crates/gui/farhelm-gui/src/session_pane/tests.rs`).
   - Update `CONTRACT/voice-dictation.md` (`R-PPJJJ`, `R-EF4P7`) and `crates/gui/farhelm-gui/src/voice/CONTRACT.md`
     (`R-WJQ5D`). Keep `R-WJQ5D` on `enforced_by: review` (since GUI fakes do not exercise macOS CoreAudio enumeration
     under `R-EFNDQ`), and add the new GUI regression test names to `enforced_by` on `R-PPJJJ` and `R-EF4P7`. Add
     regression tests in `crates/gui/farhelm-gui/src/session_pane/tests.rs` and
     `crates/gui/farhelm-gui/src/settings/voice_tests.rs` covering: `<name> (System Default)` in the pill chip
     (including hover help and accessible name), `VoiceEvent::Bound` updating the pill when the bound input differs from
     the pre-permission default (and falling back to plain `"System Default"` on `Bound(None)`, while ignoring a stale
     `Bound` from a cancelled/superseded stream), `System Default (<name>)` in the menu and closed/open Settings picker,
     escaping hidden/RTL characters (such as `\u{202E}`) in the shared helper, refresh on reopen, fallback when no
     default is reported or enumeration fails, and keeping the default device separately pinnable. Remove
     `efforts/user-experience-tweaks/default-microphone-never-named.md` plus its entry in
     `efforts/user-experience-tweaks/INDEX.md` (decrementing the Dictation section count) in PR 1.

2. **Warn before the ten-minute dictation cap (`dictation-limit-gives-no-warning.md`, remaining scope):**
   - Note: stopping and keeping the recording locally at ten minutes (without auto-submitting or dropping the notice
     after 8 seconds) is already implemented on `main` (`R-MC1DX`, `R-3J7J9`). This plan addresses only the remaining
     pre-limit warning and Settings help.
   - In `crates/gui/farhelm-gui/src/voice/overlay.rs` (`draw`), reuse `recordings::length(super::MAX_SAMPLES)`
     (`Duration::from_secs(600)`) and `recordings::clock` (eliminating duplicate `m:ss` formatting and hardcoded
     `"10:00"` literals):
     - Compute `limit = recordings::length(super::MAX_SAMPLES)`,
       `warn_at = limit.saturating_sub(Duration::from_secs(60))` (`540 s` = `9:00`),
       `shown = Duration::from_secs(elapsed).min(limit)` (clamped so slight wall-clock overshoot before
       `Finished { capped: true }` cannot draw `10:01 / 10:00`), and `final_minute = shown >= warn_at`.
     - **Keep `voice-cancel` and `voice-send` stationary across the 8:59 → 9:00 transition in every placement**
       (terminal pill, wide/intermediate/320 px regular direct-agent bar, and compact direct-agent bar beside a
       permission request), so a user about to click `Send` at 9:00 can never accidentally click `Cancel` (`R-EF4P7`,
       `R-2P4J5`). Reserving the widest timer slot width for the whole recording (when the limit suffix will be drawn)
       is one straightforward way; keep the choice clean and verify exact bounds at `8:59` vs `9:00` vs `10:00`.
     - **Formatting and narrow-pane fit (preserving `dictation-pill-feedback.md`'s `Option<f32>` level-bar slot behavior
       without omitting or shrinking `voice-level`):**
       - While `!final_minute`, format `voice-elapsed` via `recordings::clock(shown)` (`m:ss`, unchanged).
       - During the final minute (`final_minute`):
         - Style `voice-elapsed` in `palette.warn` (amber theme token, `R-ZXHK1`). Keep `voice-elapsed` as a silent
           `Role::Label` — never a live region, preserving `R-EF4P7`'s maintainer-confirmed 2026-12-24 decision that
           ticking seconds are not announced (`R-AMCX3`).
         - Always set `aria_label` to the full limit string
           `format!("{} / {}", recordings::clock(shown), recordings::clock(limit))` (for example, `"9:12 / 10:00"`).
         - In every placement **except** `beside_meter` (`compact && not_saved`), display that full `9:12 / 10:00`
           string. In `AboveComposer` (`!terminal`), draw `voice-elapsed` in `UI_FONT` at `TEXT_SM` (like `CANCEL_HINT`
           and `SaveWarning`) so the reserved final-minute width (~`74 px`) fits on row 1 beside
           `"Listening — speak now"` and the `52 px` `voice-level` bar at the 320 px pane floor
           (`asking: true, not_saved: false`: `composer_room <= 66 px`, hands-free `<= 57 px`, held `<= 64 px`), and
           stays consistent across 8:59 → 9:00 in `asking: false` too.
         - In `beside_meter` (`compact && not_saved`, where `"Not saved"` already shares the 304 px compact row beside
           the `20 px` meter and leaves only ~`50 px` for the timer — not enough for `9:12/10:00` or `10:00/10:00`
           without dropping `voice-level`), keep `voice-elapsed` drawn as `recordings::clock(shown)` (`9:12`) in
           `palette.warn` without widening it, and attach hover help `"Recording stops after 10 minutes"` (e.g., via a
           small `RenderOnce` element calling `components::with_hover_help`, mirroring `SaveWarning`) alongside the full
           `"9:12 / 10:00"` `aria_label`. That preserves `voice-level` under `R-EF4P7`, keeps `composer_room <= 66 px`
           at 320 px, and moves neither `Cancel` nor `Send`.
     - Verify with the real text system (`R-VE9DD`) in `crates/gui/farhelm-gui/src/direct_agent/tests.rs` at the 320 px
       minimum pane width that `assert_recording_fits` passes for `elapsed >= 540` (and `>= 600` clamped) across both
       `asking: true` and `asking: false`, both `Held` and `HandsFree`, and both `not_saved: false` and
       `not_saved: true`, AND verify with the real text system (`R-VE9DD`) that `voice-cancel` and `voice-send` bounds
       are identical at `8:59` (`539 s`), `9:00` (`540 s`), and `10:00` (`600 s`) in the terminal pill
       (`session_pane/tests.rs`) and above a composer (narrow 320 px and wider panes in `direct_agent/tests.rs`).
   - In `crates/gui/farhelm-gui/src/settings/voice.rs`, update `SHORTCUT_HELP` to mention the ten-minute recording limit
     (for example:
     `"Hold to talk or tap to start and stop. Wait for Listening before you speak. Escape cancels a recording. Recordings stop after 10 minutes."`).
     Because `crates/gui/farhelm-gui/src/settings/search.rs` already indexes `SHORTCUT_HELP`, Settings search picks this
     up automatically (`R-JTDBW`). Leave `R-AM5N4` unchanged (`R-MC1DX` already owns the ten-minute limit).
   - Update `CONTRACT/voice-dictation.md` (`R-EF4P7`, including `enforced_by` with the new regression test names), add
     regression tests in `crates/gui/farhelm-gui/src/session_pane/tests.rs`,
     `crates/gui/farhelm-gui/src/direct_agent/tests.rs`, and `crates/gui/farhelm-gui/src/settings/voice_tests.rs`,
     update affected GUI goldens (`crates/gui/farhelm-gui/tests/goldens.txt` via `scripts/check-gui-goldens.py --update`
     and `scripts/gui-goldens.py publish` per `plans/AGENTS.md`, "Trivial fixes go in the work, not the report", after
     inspecting every changed image such as `settings-voice`, `settings-voice-rebinding`, `voice-input`, and any changed
     `direct-agent-voice*` scene), remove `efforts/user-experience-tweaks/dictation-limit-gives-no-warning.md` plus its
     entry in `efforts/user-experience-tweaks/INDEX.md` (updating the Dictation section count), and remove this plan's
     `TODO.md` entry in PR 2.

## Decisions already made

### Settled decisions from triage and planning

- **Scope:** Keep this plan strictly to the two findings above (`default-microphone-never-named` and the remaining
  warning/help portion of `dictation-limit-gives-no-warning`). Do not change what happens when the ten-minute cap is
  reached (`R-MC1DX`, `R-3J7J9`) or add a separate audible/live-region countdown announcement (`R-EF4P7`, `R-AMCX3`).
- **Design principles:** Follow `product-council/PRINCIPLES.md` — keep behavior explicit, unambiguous, and honest about
  the active microphone and time remaining without adding unnecessary timers or layers.
- **Execution mode:** Explicit `no-workhorse` mode (stops `scode-galaxy-brain` if active).
- **Per-PR review gate:** Option 4 — a single fresh-context agent with the general charter on `gpt-6.3-astra` at
  `medium` reasoning effort (no skill), launched natively if available or through `$scode-harness-shellout` (unless
  overridden in `## Decisions`).
- **Routine contract updates:** All three contract edits (`R-PPJJJ` and `R-EF4P7` in `CONTRACT/voice-dictation.md`, and
  `R-WJQ5D` in `crates/gui/farhelm-gui/src/voice/CONTRACT.md`) follow directly from the two kept findings and existing
  rules, with no weakened security or cross-cutting guarantees; none requires maintainer confirmation under
  `.agents/spec-compliance-review.md`, "Rules that need the maintainer".

### Binding repository constraints

- `plans/.agents/executing.md`, "Executing one plan": stay on the step-6 base without rebasing onto `main@origin`
  mid-run or before delivery; run no per-PR spec-compliance review at step 8; run one whole-stack spec-compliance review
  and one holistic user-facing text review (`gemini-4-neon`, `high`, `.agents/user-facing-text-review.md`, because both
  PRs add or modify user-visible in-app wording) at step 11.
- `plans/.agents/planning.md` and `efforts/AGENTS.md`: this is an ordinary code plan linked to
  `efforts/user-experience-tweaks.md`. **Leave `efforts/user-experience-tweaks.md` untouched** (do not edit `Status:`,
  direction, existing decisions, `## Review of voice-dictation-cap-and-mic`, or add new TODOs; leave the brief to plan
  review). Reassess the effort in the delivery report, stating what you learned and recommending how much to take on
  next or stopping.
- `plans/AGENTS.md`, "Editing rules" and `website/AGENTS.md`, "Regular changes do not edit docs pages": never edit
  `plans/`, user-facing docs pages under `website/src/content/docs/`, or `scripts/docs-shots/`. Add a brief factual
  pointer note in `website/docs-notes.d/` only if a subtle gotcha would otherwise be easy to miss from the diff and
  `CONTRACT/`.
- `AGENTS.md`, "Conventional Commits" and "Changelog fragments": each PR uses a Conventional Commit title and carries
  its changelog fragment under `releasing/changelog.d/`.
- `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, `.agents/validation.md`, `.agents/test-authoring.md`,
  and `docs/test-sleep-check.md`: run runtime tests through `python3 scripts/record-test-run.py` (using boats or the SSH
  test worker when configured per `plans/.agents/outside-files.md`, "The maintainer's settings"), apply
  `.agents/test-authoring.md` and supply it verbatim to the PR reviewer, run `python -B scripts/check-test-sleeps.py`,
  and run `python3 -B scripts/spec-for check` on every PR that edits specs or removes files.

### Planner-proposed implementation choices

- **Best-effort default lookup in CoreAudio enumeration:** In `crates/farhelm-desktop/src/voice.rs` (`mac::devices`),
  read `property(SYSTEM, b"dIn ", b"glob").ok().and_then(|v| v.first().copied())` rather than propagating a `dIn ` error
  with `?`. Keep it separate from `mac::resolve`: starting capture must fail if `dIn ` fails, while listing devices
  should still show every connected input so the user can pin one explicitly.
- **Report the bound input name via `VoiceEvent::Bound(Option<String>)`:** Because `mac::record` calls `authorize`
  before `resolve`, macOS's default input can change while the permission prompt is open. Having `mac::record` emit
  `VoiceEvent::Bound(text(id, b"lnam").ok())` right after `Queue::open` succeeds guarantees the pill names the exact
  microphone that is recording without changing `VoiceRecorder::start`'s `None` contract or adding another synchronous
  CoreAudio query on the GUI thread at `Ready`.
- **Name-first order on the pill chip, choice-first order in menus and Settings:** `pill_default_label` formats
  `<name> (System Default)` for the `134 px` pill chip so truncation clips `(System Default)` rather than the
  microphone's name (with full text in hover help and accessible name), while `system_default_sentence` unconditionally
  returns a `HostSentence` (`System Default (<name>)`, or plain `System Default` when unknown) for the 300 px menu and
  Settings dropdown.
- **Stationary controls and compact unsaved fallback on `voice-elapsed`:** Reusing `recordings::clock` and
  `recordings::length(MAX_SAMPLES)` eliminates duplicate time formatting. Reserving the final-minute timer width (drawn
  in `UI_FONT` at `TEXT_SM` in `AboveComposer`) keeps `voice-cancel` and `voice-send` stationary across 8:59 → 9:00 and
  fits `asking: true && !not_saved` within `composer_room <= 66 px` at 320 px. In the already-squeezed `beside_meter`
  (`compact && not_saved`) state, keeping the timer as amber `m:ss` (with hover help
  `"Recording stops after 10 minutes"` and `aria_label` `"9:12 / 10:00"`) avoids both row wrap and dropping
  `voice-level`.

## Implementation outline and requirement sources

### Existing paths and mechanisms reused

- `crates/gui/farhelm-gui/src/voice/mod.rs`: `InputDevice` (add `pub default: bool`), `VoiceEvent` (add
  `Bound(Option<String>)`), `MAX_SAMPLES`, `SAMPLE_RATE`.
- `crates/farhelm-desktop/src/voice.rs`: `mac::devices` (best-effort `property(SYSTEM, b"dIn ", b"glob")` alongside
  existing enumeration), `mac::record` (emit `VoiceEvent::Bound(text(id, b"lnam").ok())` when `uid.is_none()` right
  after `Queue::open` succeeds).
- `crates/gui/farhelm-gui/src/voice/recordings.rs`: `clock`, `length` (reused in `overlay::draw` instead of duplicating
  `m:ss` formatting and hardcoded `10:00`).
- `crates/gui/farhelm-gui/src/voice/overlay.rs`: `devices` (returning `Result<Vec<ListedDevice>, String>`),
  `system_default_sentence`, `pill_default_label`, `open_menu`, `Menu::render`, `draw`, `composer_room`, `HostSentence`,
  `Line`, `HoverHelp::line`, `components::with_hover_help`, `theme::Palette::warn`, `metrics::TEXT_SM`,
  `assets::UI_FONT`.
- `crates/gui/farhelm-gui/src/voice/controller.rs`: `Controller::open` (sets initial `status.label` via
  `overlay::pill_default_label` when `status.uid.is_none()`), event loop handling `VoiceEvent::Bound(name)` (updates
  `capture.status.label` while `state.serial == serial && capture.status.uid.is_none()`, without changing
  `Phase::Opening`), `Capture::collect` (ignores `VoiceEvent::Bound(_)`).
- `crates/gui/farhelm-gui/src/settings/voice.rs`: `SHORTCUT_HELP`, `Controls::devices` (updated to
  `Result<Vec<overlay::ListedDevice>, String>`), `SettingsDialog::voice_page` (always builds the `""` System Default
  option with `SelectOption::sentence` and `overlay::system_default_sentence`).
- `crates/gui/farhelm-gui/src/goldens/settings.rs`, `crates/gui/farhelm-gui/src/goldens/session_pane.rs`,
  `crates/gui/farhelm-gui/src/settings/voice_tests.rs`, `crates/gui/farhelm-gui/src/session_pane/tests.rs`,
  `crates/gui/farhelm-gui/src/direct_agent/tests.rs`: existing fake `VoiceRecorder` implementations and voice
  layout/interaction tests.

### PR slicing and validation

Split into a linear stack of two bite-sized draft PRs:

1. **PR 1 (`plan/voice-dictation-cap-and-mic/01-name-default-microphone`):**
   - Add `pub default: bool` to `InputDevice` and `VoiceEvent::Bound(Option<String>)` in `voice/mod.rs`.
   - Mark the current default in `crates/farhelm-desktop/src/voice.rs` (`mac::devices`, best-effort `dIn ` read) and
     emit `VoiceEvent::Bound(text(id, b"lnam").ok())` in `mac::record` when `uid.is_none()` after `Queue::open`
     succeeds.
   - Add `ListedDevice`, `system_default_sentence` (always returning `HostSentence`), and `pill_default_label`
     (`<name> (System Default)` or plain `System Default`) in `voice/overlay.rs`.
   - Wire `pill_default_label` into `Controller::open` and `VoiceEvent::Bound` handling in `voice/controller.rs`
     (ignoring `Bound` in `Capture::collect` and for stale serials or pinned UIDs).
   - Wire `system_default_sentence` unconditionally into `open_menu` / `Menu::render` (dropping `Option` on `Menu.items`
     labels) in `voice/overlay.rs` and `SettingsDialog::voice_page` in `settings/voice.rs`.
   - Update `InputDevice` test/golden fakes (`goldens/settings.rs`, `settings/voice_tests.rs`, `session_pane/tests.rs`).
   - Update `CONTRACT/voice-dictation.md` (`R-PPJJJ`, `R-EF4P7` — adding new GUI test names to `enforced_by`) and
     `crates/gui/farhelm-gui/src/voice/CONTRACT.md` (`R-WJQ5D` — keeping `enforced_by: review`).
   - Add regression tests in `session_pane/tests.rs` and `settings/voice_tests.rs` (pill `<name> (System Default)`
     chip + hover help + accessible name; `VoiceEvent::Bound` updating the pill after a default change during Opening,
     falling back to plain `"System Default"` on `Bound(None)`, and ignoring stale serials; menu and closed/open
     Settings picker showing `System Default (<name>)`; hidden/RTL character escaping via `\u{202E}`; refresh on reopen;
     fallback when no default or enumeration fails; default device still separately pinnable).
   - Update any affected GUI goldens (`settings-voice`, `settings-voice-rebinding`, etc.) if rendered pixels change, add
     changelog fragment under `releasing/changelog.d/`, and remove
     `efforts/user-experience-tweaks/default-microphone-never-named.md` + its `INDEX.md` entry (decrementing the
     Dictation section count).

2. **PR 2 (`plan/voice-dictation-cap-and-mic/02-warn-before-ten-minute-cap`):**
   - In `voice/overlay.rs` (`draw`), reuse `recordings::length(super::MAX_SAMPLES)` and `recordings::clock`, show the
     ten-minute cap warning on `voice-elapsed` during the final minute (`>= 9:00`, clamped at `10:00`, styled in
     `palette.warn`, kept as a silent `Role::Label` without live-region announcements, preserving
     `dictation-pill-feedback.md`'s `Option<f32>` level-bar slot behavior):
     - Show `m:ss / 10:00` in every placement except `beside_meter` (`compact && not_saved`), reserving the timer width
       (in `UI_FONT` at `TEXT_SM` when `AboveComposer`) so `voice-cancel` and `voice-send` never move across `8:59`,
       `9:00`, and `10:00` and `composer_room <= 66 px` holds at 320 px.
     - In `beside_meter` (`compact && not_saved`), keep `voice-elapsed` as `m:ss` in `palette.warn` without widening it
       (keeping `voice-level` intact), with `aria_label` `"9:12 / 10:00"` and hover help
       `"Recording stops after 10 minutes"`.
   - Update `SHORTCUT_HELP` in `settings/voice.rs` to note the ten-minute recording limit (no `R-AM5N4` edit needed).
   - Update `CONTRACT/voice-dictation.md` (`R-EF4P7`, including `enforced_by` with the new test names).
   - Add regression tests in `session_pane/tests.rs` (before 9:00, at/after 9:00, clamped at 10:00, silent non-live
     label, `voice-cancel` and `voice-send` bounds unchanged across 8:59, 9:00 and 10:00 in the terminal pill, with the
     real text system (`R-VE9DD`)), `direct_agent/tests.rs` (320 px narrow-pane `assert_recording_fits` for
     `elapsed >= 540` and clamped `>= 600` across `asking: true` and `asking: false`, `Held` and `HandsFree`,
     `not_saved: false` and `not_saved: true`, plus `voice-cancel` and `voice-send` bounds unchanged across 8:59, 9:00
     and 10:00 at 320 px and wider panes, with the real text system (`R-VE9DD`)), and `settings/voice_tests.rs`
     (Settings help mentions the ten-minute limit and remains searchable).
   - Update affected GUI goldens (`crates/gui/farhelm-gui/tests/goldens.txt` via `scripts/check-gui-goldens.py --update`
     and `scripts/gui-goldens.py publish` after inspecting every changed image).
   - Add changelog fragment under `releasing/changelog.d/`, remove
     `efforts/user-experience-tweaks/dictation-limit-gives-no-warning.md` + its `INDEX.md` entry (updating the Dictation
     section count), and remove this plan's `TODO.md` entry.

Choose and report validation per `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, and
`.agents/validation.md` (running slow builds/tests on boats or the SSH test worker when configured per
`plans/.agents/outside-files.md`, "The maintainer's settings"):

- Narrow recorded nextest runs via `python3 scripts/record-test-run.py` covering `farhelm-desktop` (`voice::`) and
  `farhelm-gui` (`voice::tests::`, `settings::voice_tests::`, `settings::search::tests::voice_`,
  `session_pane::tests::voice_`, `direct_agent::tests::the_recording_save_warning`,
  `direct_agent::tests::ask_details_shrink_before_wrapped_buttons_`, plus all new test names).
- `cargo clippy -p farhelm-gui -p farhelm-desktop --all-targets -- -D warnings` and `cargo fmt --check`.
- Note on macOS-only compilation: `crates/farhelm-desktop/src/voice.rs`'s `mac` module is gated by
  `cfg(target_os = "macos")`, so Linux clippy and nextest do not type-check `mac::devices` or `mac::record`. If a macOS
  check (or the focused `uninstall-macos` CI suite per `.agents/validation.md`, which builds `farhelm-desktop --lib` on
  macOS) is not run, report macOS compilation explicitly as skipped with reason in the delivery report.
- `python -B scripts/check-test-sleeps.py` (with the isolated interpreter per `docs/test-sleep-check.md`).
- `python3 -B scripts/spec-for check`, `python3 -B scripts/todo-picker.py check`,
  `python3 releasing/check-changelog.py format`, and `dprint check` on touched Markdown files.
- `scripts/check-gui-goldens.py` (updating `crates/gui/farhelm-gui/tests/goldens.txt` and publishing via
  `scripts/gui-goldens.py publish` when rendered golden scenes intentionally change).
- Step 11 whole-stack spec-compliance review and step 11 holistic user-facing text review (`gemini-4-neon`, `high`,
  `.agents/user-facing-text-review.md`).

## Scope reassessment

Before implementing any substantial departure from the outline above, run a fresh-context review at the executing
session's own model and effort with this exact charter:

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
necessary, and which simpler alternative was ruled out). A CoreAudio device-change listener (`R-06NS4` forbids permanent
listeners), a new live-region announcement or separate timer for the final minute, or a duplicate device-formatting or
clock-formatting path signals such a departure (examples, not a blacklist). A close reuse-versus-duplication call that
planning did not foresee is a routine fork when every option stays within agreed scope: decide it after reassessment and
log it as `DECISION`. Repeated corrective reviews of the same component also require reassessing its necessity before
another repair round. Give any same-model sub-agent bounded units within the outline; unapproved new mechanisms are
outside its task, and if discovered mid-unit it leaves that part unimplemented and reports the dependency honestly.

## The checkout

This goal runs inside a checkout of `scode/farhelm` (never named by path). The checkout is the nearest Git worktree or
jj workspace containing the session's working directory (a `.git` file counts as well as a `.git` directory; never fall
back to an enclosing checkout). Before starting the resume protocol, confirm that at least one remote of that nearest
checkout points to `scode/farhelm` (comparing host, owner, and repository name; SSH and HTTPS URLs with or without
`.git` match). If it does not, stop immediately, write nothing (not even a log), and report that the session must start
from a checkout of `scode/farhelm`. Every repository path in this goal file is relative to the root of the checkout the
executing session runs in.

## Resume protocol

Right after the checkout check, resolve the plan's working log directory with
`cargo xtask records path plan/voice-dictation-cap-and-mic` (`plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill on `log.md` in that directory (never create a log file beside the
checkout). If `log.md` already exists or open `plan/voice-dictation-cap-and-mic/*` PRs exist, read the whole log, the
open PRs, and any `## Decisions`, write the "where this stands" entry, and run the required sub-agent resume check per
`plans/.agents/executing.md`, "Executing one plan", step 7 before resuming where the previous holder left off. If
`log.md` does not exist and no open PRs exist, treat this as a fresh start and open the claim with an entry naming your
slot and claim id.

## Execution mode

This goal runs in explicit **no-workhorse** mode. Do not send any unit of your own decomposition to a weaker model or a
lower effort than your own, and do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any
point. If `scode-galaxy-brain` is already active when the run starts, this explicit `no-workhorse` choice is the
maintainer's express instruction to stop it.

Sub-agents at your own model and effort are allowed and worth considering when they will finish the work sooner without
costing quality, at your judgment (using separate worktrees or jj workspaces if concurrent writers could otherwise
conflict, merging results back while you own the `jjstack` stack and every PR). The scope reassessment review runs at
your own model and effort, and the per-PR review gate keeps its demanded model and effort (`gpt-6.3-astra` at `medium`
reasoning effort). Whenever a needed model is not available as a native sub-agent type, launch it through
`$scode-harness-shellout`.

The required planning-system sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt from
any delegation restriction and are never routed through galaxy-brain: the resume check (step 7), cold reads of Blocked
questions and delivery reports (steps 10 and 11), the whole-stack spec-compliance review (step 11,
`.agents/spec-compliance-review.md`, on your own model), and the holistic user-facing text review (step 11,
`.agents/user-facing-text-review.md`, hard-coded to `gemini-4-neon` at `high` effort via Antigravity).

## PR discipline

- Build a linear stack of draft PRs using the `jjstack` skill, starting from the step-6 base (`main@origin`, or this
  plan's own open PRs on resume — never another plan's PRs; do not rebase onto `main@origin` mid-run or before delivery
  per `plans/.agents/executing.md`, "Executing one plan", steps 6, 8, and 11).
- Use bookmarks `plan/voice-dictation-cap-and-mic/01-name-default-microphone` and
  `plan/voice-dictation-cap-and-mic/02-warn-before-ten-minute-cap` (`plan/<slug>/<nn>-<short-name>`).
- PRs stay drafts: never mark a PR ready and never merge.
- Restructure a PR in place rather than stacking a corrective commit on top (including across resumed runs).
- Never edit `plans/` in code PRs.
- Follow `AGENTS.md`, "Conventional Commits" and `AGENTS.md`, "Changelog fragments".
- Never edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`,
  "Regular changes do not edit docs pages"). Leave a brief factual pointer note in `website/docs-notes.d/` only if a
  subtle gotcha would otherwise be missed from the diff and `CONTRACT/`.

## Review gate

Before finishing any PR in the stack, delegate a review of its changes using **Option 4**: a single fresh-context agent
with the general charter below on **`gpt-6.3-astra`** at **`medium`** reasoning effort (no skill), launched natively if
available or through `$scode-harness-shellout` (never copy a shell launch command into the plan or invent custom
shell-out flags; follow `$scode-harness-shellout`). Supply the full charter below, the root of the executing checkout
(filled in at run time), the commit range or bookmark to review, `.agents/test-authoring.md` verbatim (since tests
change), and a private findings file path inside your scratch directory:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS state.

Address all valid findings in the PR before moving on. Do **not** run a per-PR spec-compliance review at step 8
(`plans/.agents/executing.md`, "Executing one plan", step 8); run the single whole-stack spec-compliance review and the
holistic user-facing text review (`gemini-4-neon` at `high` effort via Antigravity) at step 11.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog to monitor
memory and disk for the rest of the run:

- **Paths and thresholds:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath` at
  run time. Put the status file at `farhelm-plan-voice-dictation-cap-and-mic-watchdog.json` in the parent directory of
  the executing checkout (never inside the `plan/voice-dictation-cap-and-mic` record directory, per
  `plans/.agents/outside-files.md`, "Files outside the repository"). Pass `--path` for: the executing checkout root
  (added at run time), the user's home directory, the system temporary directory, the directory holding the status file,
  the executing session's own scratch directory (added at run time), and any worktree or build directory created later
  on another filesystem (restart the sampler with it added). Use the 60-second interval and default alert levels
  (filesystem under 5 GiB free — or under a quarter of its size for one smaller than 20 GiB — or under 10% free while
  under 20 GiB; memory including any cgroup limit under 10% available while under 4 GiB).
- **Verification:** Before starting the real monitors in each session, prove the delivery mechanism on throwaway status
  files in your scratch directory with `--interval 5` (`--synthetic-alert` delivers `ALERT`; killing the sampler via its
  status-file `pid` reports an exit; `--stall-after 2` with an observer armed first delivers `STALE` within two
  intervals), then stop the throwaway runs.
- **Harness wiring:**
  - **Claude Code:** Run `watchdog observe --status <file>` under one `Monitor` tool and
    `watchdog sample --status <file> --path <dir>...` under a second `Monitor` (both at the 30-minute maximum timeout),
    observer first, keeping both in step whenever either is restarted or re-armed, then run
    `watchdog check --status <file>`.
  - **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first and then `watchdog sample ...` as two
    separate runs via `skillette-codex-wake-on-exit`, then run `watchdog check --status <file>`. On an observer exit 10,
    acknowledge it and arm a fresh observer; on `STALE`, also stop the hung sampler via `wake-on-exit stop`, inspect its
    `stdout.log`, and re-arm both.
  - **Fallback:** If the harness has neither mechanism or verification fails, log that fact, run the sampler as a plain
    background process, and run `watchdog check --status <file>` before every new workload launch and at natural
    boundaries (never poll on a timer or lengthen the interval). Missing `deno` is a dead monitor: pause launches until
    it is installed.
- **Acting and lifecycle:** An `ALERT`/`WORSE` or failing `check` pauses new launches until owned worktrees/caches or
  offending delegates are cleaned up and `check` passes (or logs a blocker if nothing owned can free enough). A
  `STALE`/`ERROR` or monitor exit pauses launches until monitoring is restored and `check` passes (stopping any hung
  sampler before restarting). Record monitor handles, paths, and mechanism in `log.md`; on resume, stop any still-fresh
  earlier sampler before starting yours and run `check` before the first launch. Stop owned monitors when the run ends.

## Decision logging

Log major design decisions in the plan's working log (`log.md` in `plan/voice-dictation-cap-and-mic`) as they happen,
tagged with `DECISION`, naming the alternatives considered and why the chosen path won.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation — not a direct question, not a harness
question tool prompt, not an optional offer, and not a menu of next steps (`plans/AGENTS.md`, "Unattended means no
questions"). Resolve routine implementation forks within agreed scope, log consequential choices as `DECISION`, and drop
unnecessary planner-invented machinery whenever agreed behavior and repository constraints still hold.

Every fork that only the maintainer can decide — a material scope expansion, weakened guarantee, omitted required
behavior without an agreed fallback, or an unlisted spec rule change requiring the maintainer under
`.agents/spec-compliance-review.md`, "Rules that need the maintainer" — is a block per `plans/.agents/executing.md`,
"Executing one plan", step 10 (push consistent work, write and cold-read the Blocked question, push records, run
`queue block`, and close). Things the maintainer should know and possible follow-ups go into the delivery report, not
conversation.

## Dependencies

Depends on `dictation-pill-feedback.md` (`(after dictation-pill-feedback.md)` in `plans/queue/INDEX.md`). Both plans
touch `crates/gui/farhelm-gui/src/voice/controller.rs`, `crates/gui/farhelm-gui/src/voice/overlay.rs` (including `draw`,
`indicator`, and `composer_room`), `crates/gui/farhelm-gui/src/goldens/session_pane.rs`, `CONTRACT/voice-dictation.md`
(`R-PPJJJ` and `R-EF4P7`), and `efforts/user-experience-tweaks/INDEX.md`. When executing after
`dictation-pill-feedback.md` lands, preserve its `audio: Option<(u64, Option<f32>)>` level-bar slot-width behavior and
its `R-PPJJJ` / `R-EF4P7` wording updates alongside this plan's additions.

## Done criterion

The goal is achieved when both draft PRs in the stack exist on GitHub, satisfy every acceptance criterion and any latest
`## Decisions` entry, remove both kept findings from `efforts/user-experience-tweaks/` and its `INDEX.md`, remove this
plan's `TODO.md` entry in the last code PR, pass all required validation checks (including updated goldens if rendered
scenes changed), and have passed their `gpt-6.3-astra` (`medium`) review gate. Running step 11's whole-stack
spec-compliance review, running step 11's holistic user-facing text review, and delivering the report are the executor's
closing steps (`plans/.agents/executing.md`, "Executing one plan", steps 11–12), not part of the goal itself.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Routing commands

- `python3 -B scripts/spec-for crates/farhelm-desktop/src/voice.rs crates/gui/farhelm-gui/src/voice/mod.rs crates/gui/farhelm-gui/src/voice/controller.rs crates/gui/farhelm-gui/src/voice/overlay.rs crates/gui/farhelm-gui/src/settings/voice.rs crates/gui/farhelm-gui/src/settings/voice_tests.rs crates/gui/farhelm-gui/src/session_pane/tests.rs crates/gui/farhelm-gui/src/direct_agent/tests.rs crates/gui/farhelm-gui/src/goldens/settings.rs crates/gui/farhelm-gui/src/goldens/session_pane.rs crates/gui/farhelm-gui/tests/goldens.txt CONTRACT/voice-dictation.md crates/gui/farhelm-gui/src/voice/CONTRACT.md efforts/user-experience-tweaks/INDEX.md efforts/user-experience-tweaks/default-microphone-never-named.md efforts/user-experience-tweaks/dictation-limit-gives-no-warning.md TODO.md`
- `python3 -B scripts/spec-for --part voice-dictation`
- `python3 -B scripts/spec-for --part settings-and-preferences`

### Must honor

- `R-07RYQ`, `R-7KPFS`, `R-BHA03`, `R-V21EK`, `R-N9C6S`, `R-95RYK`, `R-BN9KY`, `R-569FE` (`CONTRACT/security.md`,
  `CONTRACT/global.md`, `components/CONTRACT.md`): Escape every host- or device-supplied microphone name (visible text,
  hover help, and accessible names) and isolate it inside `HostSentence` when combined with `"System Default"`.
- `R-06NS4`, `R-WJQ5D`, `R-1CMFX`, `R-EFNDQ`, `R-VZAZZ` (`voice/INTERNALS.md`, `voice/CONTRACT.md`,
  `farhelm-desktop/INTERNALS.md`, `CONTRACT/desktop-chrome-and-ui.md`): Keep device discovery synchronous and on-demand
  (opening Voice in Settings, opening a picker, or starting capture) with no permanent CoreAudio listener; keep native
  CoreAudio code thin in `farhelm-desktop` and macOS-only; keep the microphone closed until an explicit local dictation
  start; never silently fall back from a missing pinned UID.
- `R-22S1P` (`voice/CONTRACT.md`): Only the first nonempty PCM buffer signals readiness; `VoiceEvent::Bound` updates
  only the pill's label without changing `Phase::Opening` or causing per-buffer redraws.
- `R-PPJJJ`, `R-GP73S`, `R-MX3GK`, `R-ZAXXN`, `R-9VCZC`, `R-KJ5VF`, `R-0GZCQ` (`CONTRACT/voice-dictation.md`,
  `CONTRACT/settings-and-preferences.md`, `CONTRACT/global.md`): Preserve one shared save and live-switch path across
  the pill, session bar, and Settings, with no automatic retry and no silent unpinning of a disconnected device; only
  the default name falls back on a failed `dIn ` lookup while listing and opening failures remain visible.
- `R-TQJ0F`, `R-D864S`, `R-CC2S1`, `R-YDKKK` (`gui_api/CONTRACT.md`, `preferences/CONTRACT.md`,
  `CONTRACT/durability-and-upgrades.md`, `store/CONTRACT.md`): Keep System Default stored as `None` (never saving the
  default device's name), keep the microphone choice local to the machine, and leave configuration bundle contents
  unchanged.
- `R-EF4P7`, `R-43P5B`, `R-SCPF4`, `R-S3PJN`, `R-ZXHK1`, `R-R6TZG`, `R-AMCX3`, `R-NJES0` (`CONTRACT/voice-dictation.md`,
  `CONTRACT/keyboard-focus.md`, `components/CONTRACT.md`): Drive elapsed seconds from the shared one-second clock with
  no private timers, use only theme tokens (`palette.warn` for final-minute emphasis), never resize the terminal, expose
  the ten-minute limit to assistive technology via the label's accessible name, and keep `voice-elapsed` a silent
  `Role::Label` (never a live region, honoring the 2026-12-24 maintainer-confirmed `R-EF4P7` decision that ticking
  seconds are not announced). Keep all controls labelled with hover help and appropriate accessibility roles.
- `R-MC1DX`, `R-3J7J9`, `R-2P4J5`, `R-EX0PX`, `R-AM9XZ`, `R-8XZ82`, `R-46MDH` (`CONTRACT/voice-dictation.md`,
  `voice/CONTRACT.md`, `CONTRACT/environments-sandbox-sessions.md`, `CONTRACT/notifications-alerts.md`): Keep ten
  minutes (`9,600,000` samples) as the single recording limit, keep audio locally without uploading when the limit is
  hit (unless Send was already pressed), leave kept-recording persistence, the sandbox idle-suspend hold, and attention
  signals unchanged, and keep Cancel a deliberate discarding action (never shifting it under a pointer clicking Send at
  9:00).
- `R-F20D9`, `R-51AQN`, `R-N40W8`, `R-E29QB`, `R-WSGMQ` (`direct_agent/CONTRACT.md`, `direct_agent/INTERNALS.md`,
  `CONTRACT/direct-agents.md`, `CONTRACT/terminal-core.md`, `CONTRACT/agent-cli-approvals.md`): Leave room for the
  draft, slash menu, and permission/question answers at the 320 px pane floor (within `overlay::composer_room`'s 66 px
  compact ceiling in code and `direct_agent/tests.rs`) even during the final minute and with `not_saved` shown; keep the
  pill floating over terminals with no composer; keep Settings and the ask bar usable while approval cards wait.
- `R-VE9DD` (`crates/gui/farhelm-gui/INTERNALS.md`): Run every timer-width, row-fit and Cancel/Send position test with
  the real text system.
- `R-JTDBW` (`CONTRACT/settings-and-preferences.md`): Keep Settings → General → Voice searchable (including the updated
  `SHORTCUT_HELP`).
- `R-STXSN`, `R-SMCM7`, `R-F64VS`, `R-4DGJ9`, `R-765KA`, `R-QDBET`, `R-5HAG9`, `R-48XTJ`, `R-CH45P`, `R-7NVTN`
  (`INTERNALS.md`, `CONTRACT/global.md`): Keep product parts and module specs aligned, honor maintainer-confirmed
  decisions, keep summary exceptions stated explicitly, keep changes Rust-only, add no per-harness or per-provider
  branches, and add no startup sweeps or inter-process locks.

### Must change

All three entries are routine feature-level and module-contract updates that follow directly from the settled findings
and existing rules, with no change to security boundaries, cross-cutting principles, or maintainer-confirmed guarantees;
none meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer". Each PR adds its new regression test
names to `enforced_by` on the rules those tests check; `R-WJQ5D` stays `enforced_by: review`, since the GUI fakes do not
exercise macOS CoreAudio enumeration. Where `dictation-pill-feedback.md` lands first and edits other sentences in
`R-PPJJJ` and `R-EF4P7`, preserve those edits alongside the changes below.

1. **`R-PPJJJ`** (`CONTRACT/voice-dictation.md`, PR 1 — follows directly from settled behavior)
   - **Current summary (first sentence):**
     `Choose the system default or pin a microphone from the recording pill, session bar or Settings.`
   - **Proposed summary (first sentence):**
     `Choose the system default, shown in the microphone menu and Settings with the name of the current macOS input when known (the recording pill names the input it opened, R-EF4P7), or pin a microphone from the recording pill, session bar or Settings.`
   - **Current detail (first sentence):** `System Default follows the current macOS input.`
   - **Proposed detail (first sentence):**
     `System Default follows the current macOS input. The microphone menu and Settings show that input's name beside it as of their last query, or System Default alone when it isn't known. R-EF4P7 says what the recording pill shows.`

2. **`R-WJQ5D`** (`crates/gui/farhelm-gui/src/voice/CONTRACT.md`, PR 1 — follows directly from settled behavior)
   - **Current summary (first sentence):** `Query inputs on demand and at start.`
   - **Proposed summary (first sentence):**
     `Query inputs on demand and at start, marking the current system default when known. On opening System Default, report the name of the input bound, or that it is unknown.`
   - **Current detail (first sentence):** `System Default resolves to the current default input.`
   - **Proposed detail (first sentence):**
     `System Default resolves to the current default input. Device enumeration marks that input when known so the UI can name it, and still lists the other inputs if the default cannot be read. When capture binds System Default after permission is granted, the recorder reports the bound input's name, or that it can't be read, so the pill never keeps the name of a different input.`
   - **`enforced_by`:** Keep `enforced_by: review` (GUI fakes do not exercise CoreAudio enumeration, `R-EFNDQ`).

3. **`R-EF4P7`** (`CONTRACT/voice-dictation.md`, PR 1 for opened default-input name, PR 2 for final-minute cap display —
   follows directly from settled behavior; integrate with `dictation-pill-feedback.md`'s edits on `R-EF4P7` by locating
   the quoted sentences)
   - **Current summary (before this plan):** No sentence about the final-minute cap.
   - **Proposed summary addition (PR 2, kept alongside `dictation-pill-feedback.md`'s level-bar and error-persistence
     sentences):**
     `During the final minute before the ten-minute cap, warn on the elapsed time (showing the limit beside it except in the compact unsaved row beside a permission request) without moving the controls or announcing it.`
   - **Current detail (quoted sentence on `main`, updated by `dictation-pill-feedback.md` to split out the RMS level):**
     `Show the input, elapsed seconds and RMS level, plus Send and Cancel in hands-free mode.` (after
     `dictation-pill-feedback.md`: `Show the input and elapsed seconds, plus Send and Cancel in hands-free mode.`)
   - **Proposed detail addition (PR 1, immediately after that sentence):**
     `With System Default, name the input this recording opened (putting its name ahead of System Default on the chip) when known, even if the macOS default changes later. A long name can be cut short in the pill; hover help and the accessible name have all of it.`
   - **Current detail (elapsed-time sentence):** `Use the shared one-second clock for elapsed time.`
   - **Proposed detail addition (PR 2, immediately after `Use the shared one-second clock for elapsed time.`):**
     `During the final minute before the ten-minute limit (R-MC1DX), highlight the elapsed time in amber and show the limit beside it (for example, 9:12 / 10:00), never past 10:00. When a permission request and the failed-save warning share the compact row, highlight the elapsed time in amber without widening it, keeping the full limit in its hover help and accessible name so the row fits at the minimum pane width. Keep the timer a silent label that is never announced, and do not move Cancel or Send when the warning appears.`

### Concern checklist

- **Root `INTERNALS.md` concern triggers:**
  - `R-3BX7G` (supervisor wire): No — purely local desktop CoreAudio enumeration and GUI rendering/help text.
  - `R-6D400` (terminal and agent host wire): No.
  - `R-RDJKN` (release site and web): No.
  - `R-ZM4W8` (persisted state): No — `voice_input_device_uid` continues to store `None` for System Default or a raw
    CoreAudio UID when pinned; `voice-recordings` files (`files.rs`) are untouched.
  - `R-QMPWJ` (running sessions): No.
  - `R-C5698` (installer and updater layout): No.
- **Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):**
  - Older/newer component compatibility (wire, protocol, persisted rows/files, defaults): No.
  - Restart survival or running sessions after update: No.
  - Installer/updater layout, Mac bundle, or release site: No.
  - CLI surface agents are taught or what an agent sees in its terminal: No.
  - Outbound connection, credential flow, trust decision, or destructive action: **Yes (host-text escaping boundary and
    avoiding accidental Cancel clicks)** — opened `CONTRACT/security.md` (`R-07RYQ`),
    `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-7KPFS`, `R-V21EK`, `R-N9C6S`, `R-95RYK`), and
    `CONTRACT/voice-dictation.md` (`R-2P4J5`). The macOS default microphone name is external/device-supplied text and
    flows exclusively through `HostText::from_host` and `HostSentence` everywhere it is drawn, hovered, or exposed to
    assistive technology; keeping `voice-cancel` and `voice-send` stationary at 9:00 prevents an accidental click on
    discarding `Cancel`.
  - Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": No (`R-48XTJ`).
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):** Complies. Microphone selection
  in Settings and the popover menu keeps the existing shared `OpKey::preferences()` save path (`R-GP73S`), reading the
  default device ID is a synchronous CoreAudio property read inside the existing on-demand `devices()` snapshot (no
  background job or overlap), and rendering the final-minute cap on `voice-elapsed` is pure local frame rendering.

### Execution-time spec review

Run the execution-time spec-compliance review once for the whole stack at step 11 (`plans/.agents/executing.md`,
"Executing one plan", step 11), governed by `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change
not listed under `### Must change` above that needs the maintainer under `.agents/spec-compliance-review.md`, "Rules
that need the maintainer", is a block (step 10). Verified local text and spec corrections do not restart ordinary code
review, scope reassessment or unaffected runtime checks.

## Release note

No release note needed.
