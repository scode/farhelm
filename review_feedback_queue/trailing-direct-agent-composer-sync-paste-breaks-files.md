# Direct-agent composer reads the clipboard synchronously on paste, breaking file/image paste on Wayland and mixed paste on macOS

Reviewed commit: 25e286d63a03e492e3a73b84ca6c84f641a47c22

## TLDR

Pasting a copied file or screenshot into a directly integrated agent's prompt editor (`Ctrl+V`/`Cmd+V` or
`Edit > Paste`) never attaches it on Wayland (images are silently dropped and file copies paste text or nothing), and on
macOS a clipboard holding both an image and a text label pastes the text label instead of attaching the image.

## Details

Bucket: `high`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### TextInput::on_paste reads clipboard synchronously via read_from_clipboard(), breaking file/image paste in direct-agent composer on Wayland and mixed image+text paste on macOS

Reviewer record `g22/f1` (finding); location: crates/gui/farhelm-gui/src/components/text_input.rs:1105-1115 (commit
25e286d63).

**Reviewed commit**: 25e286d63a03e492e3a73b84ca6c84f641a47c22 **Suggested bucket**: high **Confidence**: confirmed
**TLDR**: Pasting a copied file or screenshot from another application into a directly integrated agent's prompt editor
(`Ctrl+V` / `Cmd+V` or `Edit > Paste`) never uploads it as an attachment chip on Wayland (images are silently dropped
and file copies paste text or nothing), and on macOS a clipboard holding both an image and a text label pastes the text
label instead of attaching the image. **Details**:

- In `crates/gui/farhelm-gui/src/components/text_input.rs:1105-1115`, `TextInput::render` intercepts `input::Paste` by
  calling the synchronous `cx.read_from_clipboard()`:
  ```rust
  let wrapper = match self.on_paste.filter(|_| !self.state.2.get()) {
      Some(handler) => wrapper.capture_action(move |_: &input::Paste, window, cx| {
          let Some(item) = cx.read_from_clipboard() else {
              return;
          };
          if handler(&item, window, cx) {
              cx.stop_propagation();
          }
      }),
      None => wrapper,
  };
  ```
- **Wayland failure route**: In `vendor/gpui-pre-linux/src/linux/wayland/clipboard.rs:693-699`, `Clipboard::read()`
  (called by `cx.read_from_clipboard()`) returns `None` for every clipboard offer owned by another program
  (`if offer.has_mime_type(&self.self_mime) { return self.contents.clone(); } None`). Consequently `TextInput::on_paste`
  always returns early without invoking `DirectAgentView::composer_paste` (`direct_agent/view.rs:1566-1574`) and without
  stopping propagation. `input::Paste` then falls through to GPUI Kit's `TextareaState::paste`
  (`gpui-base-0.9.1/src/input/base/state.rs:3217-3253`), which calls `cx.read_from_clipboard_async()` (`ReadOrder::Text`
  — text first, then image, never `text/uri-list` per `vendor/gpui-pre-linux/src/linux/wayland/client.rs:1508-1520`) and
  inserts only text. Pasted screenshots are silently dropped, and copied files from a file manager either do nothing or
  paste their text/URI instead of uploading.
- **macOS mixed-offer failure route**: In `vendor/gpui-pre-macos/src/platform.rs:1207-1220` and
  `vendor/patches/gpui/attachment-clipboard/gpui-pre-macos-0.3.12.patch:9-42`, `cx.read_from_clipboard()` calls
  `Pasteboard::read()`, which intentionally uses text-first priority, whereas `cx.read_from_clipboard_payload_async()`
  calls `Pasteboard::read_payload()`, which preserves `File > Image > Text` priority. When another macOS app places both
  an image and a text label/URL on the pasteboard, `cx.read_from_clipboard()` returns only `ClipboardEntry::String`, so
  `composer_paste` sees `Paste::Text` and lets Kit insert the text instead of uploading the image.
- Note that `AttachedTerminal::paste` (`terminal/attached.rs:1599`) and `DirectAgentView::paste_via_file_upload`
  (`direct_agent/view.rs:1583`) both use `cx.read_from_clipboard_payload_async()` specifically for these two reasons.
- **Rules violated**: `CONTRACT/attachments.md` R-ZT4FW (file references first, then image data, then plain text),
  R-PGWZB (pasted files and images upload and become a removable chip in a direct agent's session), and R-6KW0W
  (unconditional file/image interception).
- **Verification**: Source analysis of `components/text_input.rs:1105-1115`, `direct_agent/view.rs:1566-1599`,
  `vendor/gpui-pre-linux/src/linux/wayland/clipboard.rs:693-725`,
  `vendor/gpui-pre-linux/src/linux/wayland/client.rs:1504-1520`, `vendor/gpui-pre-macos/src/platform.rs:1207-1220`, and
  `vendor/patches/gpui/attachment-clipboard/gpui-pre-macos-0.3.12.patch:9-42`. Note `components/tests/text_input.rs:671`
  already has a `set_foreign_clipboard` helper demonstrating Wayland foreign offers return `None` from
  `read_from_clipboard()`; testing composer paste with a foreign clipboard offering files/images will reproduce
  immediately.
- **Fix**: When `on_paste` is configured on an editable `TextInput`, intercept `input::Paste` with
  `cx.stop_propagation()`, read via `cx.read_from_clipboard_payload_async()` (respecting R-4YZ96 and R-5W6NH: capture
  edit revision/selection/focus like Kit's `paste_target` before awaiting so late text pastes are dropped if the user
  typed, moved the cursor, left the field, or pasted again), pass the resolved `ClipboardItem` to `on_paste`, and if
  `on_paste` returns `false` (plain text), insert the text into the field (when the target still matches and the field
  is still editable and focused). **possible_cover**: none **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g22/f1` (finding, verified), group `g22-gui-terminal-chrome-and-files`, findings log line 9
