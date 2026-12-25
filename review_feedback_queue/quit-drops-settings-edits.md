# Quitting Farhelm drops unsaved Settings edits without asking

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Type a multi-line post-clone command or a new recipe in Settings, then press Cmd+Q, or close the window while meaning to
close only the dialog. Farhelm quits at once and the text is gone at the next start. The dialog marks the page as
unsaved, and its Close button promises "Farhelm asks first if you have unsaved changes."

## Details

Quit's handler is `cx.quit()` (`crates/gui/farhelm-gui/src/desktop/menu.rs:97`). Closing the main window quits after the
window has already closed (`crates/gui/farhelm-gui/src/desktop.rs:85-104`). The quit handler only stops the recorder and
the host (`crates/gui/farhelm-gui/src/bootstrap.rs:404-417`). No code in the GUI registers a hook that can hold a
window's close. The question exists only in `SettingsDialog::ask_to_close`
(`crates/gui/farhelm-gui/src/settings/editing.rs:1209-1298`), which the dialog's own close controls and Escape reach.
The promise is `CLOSE_HELP` (`crates/gui/farhelm-gui/src/settings.rs:226`).

A fix asks the open dialog's own question before a quit or window close that the user asked for, and quits when it lets
go. A signal from the system should still quit at once, and in-flight requests should not delay the quit (`R-WP6AH`).

Confidence: confirmed from source that nothing asks. Other editors that ask on leaving, such as Templates (`R-W310D`),
probably share this and were not checked.

Suggested bucket: `other`. The queue's rules say that unsaved form input is not user-owned work, sessions keep running,
and quitting over an edited form is occasional. A long script or recipe takes more than a moment to retype, which would
argue for `high`.

Possible cover: `R-W8J6F` says that the close button and Cmd+Q close the app. `R-WP6AH` accepts that Quit interrupts
in-flight uploads and requests, and does not mention text the user has not saved. `R-NS0X3` covers closing Settings
only.

This came from the whole-product user-experience review. It was read in source, not run.

The Templates editor behaves the same, where the loss can be a long initial prompt. The check belongs in the path that
closes the app, so that it covers every form with unsaved edits, and it needs a choice to quit anyway. R-KD04V concerns
only connection resets.
