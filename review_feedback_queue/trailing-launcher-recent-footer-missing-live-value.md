# Recent setup footer labels for Custom approval flags and wrapper prefix omit with_live_value(), leaving Role::Label silent in AccessKit on macOS and Linux

Reviewed commit: adc830f95a07bf32ccaa37f1d8e6be131d19b521

## TLDR

The launcher's footer that reveals a highlighted recent setup's full Custom approval flags and wrapper prefix before
Enter omits the accessible value on both text labels, leaving them silent on macOS VoiceOver and Linux AT-SPI.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Recent setup footer labels for Custom approval flags and wrapper prefix omit with_live_value(), leaving Role::Label silent in AccessKit on macOS and Linux

Reviewer record `launcher-and-templates/f3` (finding, log line 12); location:
`crates/gui/farhelm-gui/src/launcher/view/search.rs:1310-1351`.

Reviewed commit: adc830f95a07bf32ccaa37f1d8e6be131d19b521 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: The launcher's footer that reveals a highlighted recent setup's full Custom approval
flags and wrapper prefix before Enter omits the accessible value on both text labels, leaving them silent on macOS
VoiceOver and Linux AT-SPI. Details: Commit adc830f95a07bf32ccaa37f1d8e6be131d19b521 generalized
`Launcher::recent_permission_footer` (`crates/gui/farhelm-gui/src/launcher/view/search.rs:1310-1351`) to render both
`"launcher-recent-permission-flags"` and the new `"launcher-recent-wrapper-prefix"` through `section` using
`HostSentence::new(id).mono(text)` without `.with_live_value()`. In `crates/gui/farhelm-gui/src/host_text.rs:479-485`
and `:988-995`, a `HostSentence` renders `div().id(self.id).role(Role::Label).aria_label(name)` and sets
`.aria_value(name)` only when `.with_live_value()` was called. As `host_text.rs:479-481` documents, AccessKit's macOS
adapter reads `value` on `Role::Label` and its Linux AT-SPI adapter derives a `Role::Label`'s spoken name from `value`
(and none of the ancestor `div`s in `recent_permission_footer` carry a `Role` or `aria_label`). Consequently, a
screen-reader user navigating recent setups before Enter cannot read the full Custom flags or wrapper prefix that
`R-BW6CV` exists to expose. (Additionally, the plain `.child(label)` section headings `"Custom approval flags"` /
`"Wrapper prefix"` at `search.rs:1315` have no `Role::Label` + `aria_value`.) How to verify: Inspect the AccessKit /
accessibility nodes for `launcher-recent-permission-flags` and `launcher-recent-wrapper-prefix` in
`crates/gui/farhelm-gui/src/launcher/recents_view_tests.rs`; `role` is `Role::Label` with `label` set but `value`
(`aria_value`) is `None`. Fix: Chain `.with_live_value()` onto `HostSentence::new(id).mono(text)` at
`crates/gui/farhelm-gui/src/launcher/view/search.rs:1316` (and give the section heading labels a `Role::Label` with
`aria_value` or fold the heading into the sentence).

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `launcher-and-templates/f3` (finding), group `launcher-and-templates`, findings log line 12
