# Switching to an agent that takes no first message hides the typed one and launches without it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user picks Claude, writes a first message, then decides to use Goose, Pi, a custom agent or a shell. The message box
disappears. If a model was also set, a notice says that the model was cleared, which suggests that the notice lists
everything that was lost. Launch starts a session that waits for input and never received the message, and the text is
gone with the launcher.

## Details

`active_prompt` (`crates/gui/farhelm-gui/src/launcher/request.rs:608-615`) returns nothing for an agent without support
for a first message. The box is drawn only for supporting agents (`crates/gui/farhelm-gui/src/launcher/view.rs:2255`),
with nothing in its place. `reconciliation_notice` (`crates/gui/farhelm-gui/src/launcher/draft.rs:1646-1698`), which
words the notice after a switch, looks only at the model, the effort and the permissions. The draft keeps the text, so
switching back before Launch restores the box, but nothing says so. A successful launch drops the draft.

The related conflict, a message together with a chosen conversation, is refused with a reason (`named_start_error` in
`crates/gui/farhelm-gui/src/launcher/request.rs`).

To verify, type a message with Codex chosen, choose Goose and press Launch; `request_tests.rs` pins that the text is not
sent. A fix shows a line where the box was, for example "Goose can't take an initial prompt. Yours is kept but won't be
sent.", or adds it to the switch notice.

Possible cover: R-VR614 ("is not sent for a selection that does not support it") and R-0Z8G0 specify the behavior. Their
detail sections give no reason and don't say that the silence is accepted.

Confidence: confirmed from source, not run. Suggested bucket: `other`; the user can recover and nothing is lost. This
came from the whole-product user-experience review at the reviewed commit. The problem is still in the source on main as
of 2026-12-24.
