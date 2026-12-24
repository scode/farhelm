# On a Mac, Add host still asks for a Tensorlake key after one was saved through its own Settings button

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On a Mac, a user adding a Tensorlake sandbox is told to save an API key and given a button to Settings. They click it,
save the key and close Settings, and Add host still says to save an API key. Nothing on screen says how to continue;
they must switch the host kind to SSH and back, reopen Add host, or happen to Tab onto the button.

## Details

Bucket: `high`. The app ships for the Mac, a click is the ordinary way to press the button, and this is the first use of
Tensorlake. No data is lost and there is a workaround, but nothing on screen names it.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-hosts-setup-2/l3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/hosts/add/tensorlake.rs:233`.

TensorlakeForm learns that Settings closed only from `cx.on_focus`(&`open_settings`, ...)
(`crates/gui/farhelm-gui/src/hosts/add/tensorlake.rs:233`), with `settings_open` set by the button's click
(`tensorlake.rs:691`). Closing Settings returns focus to the button only if the button held focus before Settings opened
(`CONTRACT/keyboard-focus.md` R-DK175, `CONTRACT/settings-and-preferences.md` R-JAXZF). On macOS a click never focuses a
button: CLICK_FOCUSES_CONTROLS is !cfg!(`target_os` = "macos") (`crates/gui/farhelm-gui/src/focus.rs:138`), and
pressed() then leaves focus alone. So after a mouse click focus goes back to whichever other Add host control held it,
`on_focus` does not fire, and `read_account` is not called. The form has no other trigger: its store observer only
redraws (`tensorlake.rs:259`) and the account is not a pushed collection (module docs of `tensorlake.rs`). The launcher
handles the same case without focus, by observing `settings::Closings`
(`crates/gui/farhelm-gui/src/launcher/view/recipe_build.rs:71`), which is set whenever a Settings dialog is released
(`settings.rs:1058`). A keyboard user who presses the button with Enter is not affected, since the button holds focus
then. `settings_open` stays true, so the form also recovers if focus later reaches the button.

The module docs promise the re-read. `without_a_key_the_body_opens_settings_and_reads_the_account_again_when_it_closes`
(`tensorlake_tests.rs:218`), cited by R-Y8MF7, checks it, but under the test default where a click focuses the button
(`test_support.rs:79`) and after Tab has already put focus on it.
`closing_settings_opened_from_add_host_returns_focus_where_it_was_in_add_host` (`tensorlake_tests.rs:281`) does run the
macOS rule and asserts that focus goes to the other control, but it declines to check the read ('which reads go out here
is not this test's subject', `tensorlake_tests.rs:318-319`), so the suite passes over the defect.

Verify: in that second test, assert the commands sent after Escape in the `click_focuses` = false round; by source
reading no GET /api/tensorlake is sent. Not run: source inspection only.

Fix: when `settings_open` is set, react to `settings::Closings` instead of the button's focus, and take the mark for the
move to Name there. Check the re-read under both click rules.

Confidence: confirmed from source, not observed running.
