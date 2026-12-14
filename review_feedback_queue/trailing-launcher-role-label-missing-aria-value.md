# Launcher Role::Label nodes for Restart with's held agent, retired-agent summary, and model hint omit aria_value / with_live_value(), leaving them silent on macOS VoiceOver and Linux AT-SPI

Reviewed commit: 4c7832d6e4e3015704b767cedca78695ca8543a9

## TLDR

In the session launcher, screen readers on macOS and Linux cannot hear Restart with's held agent name and its
"Experimental" warning, the retired-agent saved-launch summary, or the model count hint, because those static labels set
only an accessible name without the accessible value AccessKit reads for labels.

## Details

Bucket: `high`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Launcher Role::Label nodes for Restart with's held agent, retired-agent summary, and model hint omit aria_value / with_live_value(), leaving them silent on macOS VoiceOver and Linux AT-SPI

Reviewer record `retired-cursor-and-experimental-labels/l7` (finding, log line 17); location:
`crates/gui/farhelm-gui/src/launcher/view.rs:1956`.

Reviewed commit: 4c7832d6e4e3015704b767cedca78695ca8543a9, 0cb9ebf28468f9a063671e7c0e516bf5034bc2cc,
3be82e15f4368754b1c41a879c2b414405e178f1 Suggested bucket: high (could be other depending on AT-only severity judgment;
materially degrades screen-reader UX by silencing required experimental and retired-agent notices on both macOS and
Linux) Confidence: confirmed proposed_drop: none possible_cover: none TLDR: In the session launcher, screen readers on
macOS and Linux cannot hear Restart with's held agent name and its "Experimental" warning, the retired-agent
saved-launch summary, or the model count hint, because those static labels set only an accessible name without the
accessible value AccessKit reads for labels. Details: Per crates/gui/farhelm-gui/src/host_text.rs:479-485,
approvals/card.rs:468-469, settings/card.rs:112-124, and session_pane/trust_band.rs:428,445-447 (all at
eb65f30ac97ace103892d916d4adaabb1ef9858b), AccessKit's macOS adapter reads `aria_value` for `Role::Label` and its Linux
AT-SPI adapter derives a `Role::Label`'s spoken name from `aria_value` (GPUI's own text element likewise calls
`node.set_value(...)` at vendor/gpui-pre/src/elements/text.rs:1182-1188). Several `Role::Label` nodes in files reviewed
in this group omit `.aria_value(...)` / `.with_live_value()`: (1) `held_harness` at
crates/gui/farhelm-gui/src/launcher/view.rs:1956-1959 (`launcher-held-harness`, directly covered by R-X7A0R in #5484 and
restart_with_tests.rs:1396-1435) sets `.role(Role::Label).aria_label(label)` with no `.aria_value(label.clone())`.
Because its children (`Line::App` for built-in agents and `warn_badge`) emit no accessibility nodes of their own, the
held agent and its " · Experimental" warning are completely silent on macOS VoiceOver and Linux AT-SPI. (2)
`launcher-saved-agent` inside `launcher-retired-agent` at crates/gui/farhelm-gui/src/launcher/view.rs:2169-2177 (edited
in #5503) renders a `HostSentence` (`Role::Label`, host_text.rs:992-994) without `.with_live_value()` (compare
checkout.rs:1056 which uses `.with_live_value()`). (3) `launcher-model-hint` at
crates/gui/farhelm-gui/src/launcher/view/model_field.rs:351-355 (touched in #5504), `launcher-command-navigation` at
crates/gui/farhelm-gui/src/launcher/view/search/start.rs:459-461, and `launcher-recent-enter` at start.rs:574-576
likewise set `.role(Role::Label).aria_label(...)` without `.aria_value(...)`. By contrast, model rows
(`model_field.rs:449`, #5516) and search rows (`view/search.rs:1234`, `start.rs:373`, #5517) use `Role::ListBoxOption`
(which speaks `aria_label`), and `launcher-experimental-note` (`view.rs:1989`) uses `Role::Note`, so those are not
affected by this `Role::Label` issue. Verification: inspect view.rs:1956-1976, view.rs:2169-2177,
model_field.rs:351-355, and start.rs:459-461,574-576 against host_text.rs:479-485 and 992-994. Fix: pass
`.aria_value(...)` alongside `.aria_label(...)` on `launcher-held-harness`, `launcher-model-hint`,
`launcher-command-navigation`, and `launcher-recent-enter`, and call `.with_live_value()` on `saved` at
view.rs:2169-2174.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `retired-cursor-and-experimental-labels/l7` (finding), group `retired-cursor-and-experimental-labels`, findings log
  line 17
