# Update progress and results are never announced to screen readers, though three rules say they are

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Someone using a screen reader presses Check for updates and hears nothing: not Checking…, Installing…, Up to date or
Check failed, and not that an update became ready. They have to go back to the version readout and inspect it to learn
the result. The spec promises spoken progress and results.

## Details

Bucket: `other`. An accessibility and spec mismatch; the results stay visible and readable on the control.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `gui-shell-4/f2`, `gui-shell-5/f1`. Source and contract analysis only, unless the
text says otherwise.

Coverage check when recorded: `docs/gpui/parity/desktop-integration-and-linux-packaging.md`, about line 433, and the
module doc (`view.rs:27-29`) call it a known gap. Neither is a rule, and the rules still state the behavior as current.

Location: `crates/gui/farhelm-gui/src/update_readout/view.rs:423`.

`CONTRACT/app-updates.md` R-CN3TN: 'Inline update progress and outcomes are announced to screen readers'.
`crates/gui/farhelm-gui/src/desktop/INTERNALS.md` R-2F4JF: 'The inline status is a persistently mounted polite live
region beside either version rendering'; R-6JCBQ: 'Successful readiness has hidden "Update ready" words in the live
region while the red toggle owns the visible outcome'. The code has none of this:

- `update_readout/view.rs` `status` returns None when nothing shows, so the region is not persistently mounted, and its
  element (`view.rs:423-438`) is a StatusMark with `Role::Status` and no live priority. Check failed is a plain button.
- A status role is not announced by itself. `accesskit_consumer` 0.38.0 `node.rs:889-893`: live() is Off unless the node
  or an ancestor sets it. `accesskit_macos` 0.26.3 `event.rs` (`node_added`, `node_updated`) announces only when live is
  not Off and the node has a value. `accesskit_atspi_common` 0.19.1 `adapter.rs:71-78` and `node.rs:575-578` emit
  Announcement only when live is not None. The vendored GPUI (vendor/gpui, vendor/`gpui_platform_macos`,
  vendor/`gpui_platform_linux`) sets no live priority. The app's two working live regions call `set_live` themselves
  (`session_pane/trust_band.rs:447`, `launcher/view/checkout.rs:1027`).
- `update_readout.rs:169` `announce_update_ready` has no caller outside tests (`update_readout.rs:343` and 748;
  `farhelm-desktop/src/updater.rs:3966`, 3985, 4049), so the captured user success (`user_update_ready`, R-MEVRJ's
  'announcement provenance') drives nothing the user can perceive.

The module doc (`view.rs:27-29`) calls the live region and hidden announcement 'a known gap', but none of the three
rules says so. R-CN3TN's and R-2F4JF's cited tests check the spinner and the dismissal, never a live property;
`ready_announcements_require_a_successful_user_check` (`update_readout.rs`) pins a decision nothing uses.

Verify: in the installed Mac app with VoiceOver on, run Check for updates. Established from source, not run.

Fix: keep a container with a polite live priority mounted beside the version, holding a Label (which carries its words
as its value) with the status words or the hidden Update ready words, keyed by `notice_id`, and test the live property;
or amend the three rules to state the gap.

Confidence: confirmed from source that no live priority is set; the silence was not observed.

A second untrue comment, `update_readout.rs:105`, says the words are 'announced by the mounted live region'. A fix needs
both a polite live priority and a value holding the words, because macOS ignores a node with only a label, and
StatusMark (`components/status_mark.rs:105-126`) sets only a role and a label. The app's other start and help surfaces
(announcements, `whats_new`, welcome, `help_menu`) have no status line.

Possible cover: `docs/gpui/parity/desktop-integration-and-linux-packaging.md`, about line 433, and the module doc
(`view.rs:27-29`) call it a known gap. Neither is a rule, and the rules still state the behavior as current.
