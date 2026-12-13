# Pre-presentation click gating is skipped for OSC 8 hyperlink warnings and file-link disclosures

Reviewed commit: 97a1280764112c130fce8b95cf708f0f4a1c4c90

## TLDR

Waiting for a link preview panel to actually appear on screen before accepting clicks was applied only to remote
localhost tunnel hints; spoofed terminal hyperlinks (OSC 8) and file-download previews can still be clicked on a
dirty-drawn frame before the warning or target path ever reaches the screen.

## Details

Bucket: `highest`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Pre-presentation click gating is skipped for OSC 8 hyperlink warnings and file-link disclosures

Reviewer record `link-tunnel/f4` (finding, log line 4); location:
`crates/gui/farhelm-gui/src/terminal/disclosure.rs:419`.

Reviewed commit: 97a1280764112c130fce8b95cf708f0f4a1c4c90 Suggested bucket: highest Confidence: confirmed Proposed drop:
none Possible cover: none

TLDR: Waiting for the preview panel to actually appear on screen before accepting a click was applied only to remote
localhost tunnel previews. Spoofed terminal hyperlinks (OSC 8) and file-download previews can still be clicked on a
frame that was drawn internally before it was ever presented to the user, letting a click open an unexpected URL or
download/open a file before the warning or target path was shown.

Details:

- Commit `97a1280764` added `tunnel_hint: bool` to `disclosure::witnessed`
  (`crates/gui/farhelm-gui/src/terminal/disclosure.rs:186-220`) and passed `self.hint.is_some()` in
  `DisclosureView::panel` (`disclosure.rs:419`) and `false` in `files::panel`
  (`crates/gui/farhelm-gui/src/terminal/files.rs:517`).
- Consequently, when `self.hint` is `None` (all non-loopback OSC 8 hyperlinks, all Linux OSC 8 hyperlinks, and all file
  links in terminals and transcripts), `DrawnPanel::awaiting_presentation` is immediately `false` on the very first
  paint before `prompt::when_shown` (`window.on_next_frame`) has presented the frame.
- Concrete trigger routes (source-verified):
  1. **OSC 8 hyperlink spoofing / relabelling (`R-7RPY1`, `R-EFMN6`)**: The user hovers a program hyperlink (or a
     terminal program updates/relabels an OSC 8 hyperlink under the resting pointer — e.g., changing a benign link to a
     spoofed `https://github.com` -> `https://evil.example` with a red mismatch warning).
     `AttachedTerminal::place_disclosure` (`attached.rs:2969-2999`) opens a fresh `DisclosureView` with a new `Drawn`.
     GPUI draws the dirty window to dispatch a modifier key or mouse event before presenting that frame
     (`prompt/CONTRACT.md`, `R-TS3VJ`). Because `self.hint.is_some()` is `false`, `disclosure::visibility` returns
     `Ok(())` at mouse down, and release opens `https://evil.example` before the user ever saw the disclosure or
     mismatch warning on screen.
  2. **File link download / Cmd-click open (`R-M5XPE`, `R-6NG78`, `R-EDXZZ`)**: The user hovers a printed file path; the
     host's `Ready` stat reply arrives (disclosing e.g. a symlink target outside the expected directory or an openable
     file type). `place_disclosure` opens `FileDisclosureView` (`files.rs:517`, `tunnel_hint = false`). A dirty draw
     before presentation paints the panel, and a click (or Cmd-click on macOS / Ctrl-click on Linux, which downloads and
     opens the file in the default app) is admitted before the user ever saw the disclosed canonical path or file
     details.
- No rule in `CONTRACT/terminal-links.md` (`R-7RPY1`) or `CONTRACT/file-links.md` (`R-M5XPE`) accepts an unpresented
  dirty-drawn frame as visible disclosure; `R-7RPY1` explicitly states the hover is the whole safeguard.
- Bucket note: Recorded in `highest` because OSC 8 mismatch disclosure (`R-7RPY1`) and file-link canonical-path
  disclosure (`R-6NG78`, `R-M5XPE`, `R-EDXZZ`) are cross-host security boundaries protecting against malicious remote
  output triggering unintended browser navigations or file downloads/opens.
- How to verify: In `crates/gui/farhelm-gui/src/terminal/attached/tests.rs` or `files/tests.rs`, open a spoofed OSC 8
  disclosure or a ready file disclosure, do NOT call `test_support::show_next_frame(cx)`, and dispatch mouse down +
  mouse up: the link opens or the file downloads immediately.
- Fix: Remove the `tunnel_hint: bool` opt-out from `disclosure::witnessed` so every disclosure panel (tunnel hints, OSC
  8 hyperlink targets/warnings, and file disclosures) waits for `prompt::when_shown` on a visible frame before admitting
  clicks (and update the existing OSC 8 / file-link tests to call `show_next_frame` like the tunnel tests do).

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `link-tunnel/f4` (finding), group `link-tunnel`, findings log line 4
