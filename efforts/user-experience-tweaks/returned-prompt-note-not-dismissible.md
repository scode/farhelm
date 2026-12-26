# Notes about a returned prompt can't be dismissed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You take a prompt back while typing, read the note about it, decide not to send it and go on reading the conversation.
The amber note stays above the editor and takes up to two lines of a short pane. There is nothing to click, and clearing
the editor or running `/clear` doesn't remove it. It goes only when you send another prompt. If the agent has ended, no
prompt can be sent, so it stays until you look at another session.

## Details

`prompt_warnings` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:9131-9227`) draws these rows with no control on
them. The test `clearing_the_editor_leaves_the_notes_naming_prompts_never_put_back` in `direct_agent/tests.rs` pins that
Ctrl+C, `/clear` and losing the session leave them.

Keeping the note by default is right, since it can be the only trace of its prompt. The user should be able to say that
they have seen it, as with other notices in the app. A fix is a small dismiss button on the row. The prompt's text stays
under Up where it was kept.

Confidence: confirmed from source.

Suggested bucket: `other`.

Possible cover: `R-A70GF` and `R-CZFGC` in the app's direct agent contract say that the note stays until the next send.
On an ended agent it "cannot be cleared, since that run refuses every send", which explains the mechanism only.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
