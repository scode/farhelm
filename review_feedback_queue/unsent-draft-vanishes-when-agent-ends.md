# A half-written prompt disappears when the agent ends, and Replace loses it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You are several paragraphs into a prompt when the agent exits or loses its connection. The editor and your text
disappear, and one line says that the agent exited and that you can still read the transcript. Files you had attached
stay visible, which makes the text look lost. It is in fact kept, and a Restart brings it back, but nothing says so. If
you press Replace for a clean start, the new session's editor is empty and the text is gone for good. When a new
session's first start fails, Restart isn't offered at all, so Replace is the only way on.

## Details

`composer` returns nothing once the surface is closed (`crates/gui/farhelm-gui/src/direct_agent/view.rs:8706-8713`), and
the line drawn in its place has fixed words that mention only the transcript (499-511). `closed_chips` (8893) keeps the
draft's files on screen, because hiding them would leave them with nothing on screen to say so. The same holds for the
text.

The draft stays in the app's memory under the session's key (`crates/gui/farhelm-gui/src/drafts.rs:430-453`) and seeds
the editor when that session gets one again. Replace makes a session with a new key, and
`crates/gui/farhelm-gui/src/session_list/replace.rs` never mentions drafts. Its question speaks of the agent and the
conversation, not of unsent text. A start that never opened a conversation refuses Restart and points to Replace
(`R-S249S` in `CONTRACT/sessions-restart.md`).

The test `an_exit_retires_the_put_back_note_and_keeps_the_draft` in `direct_agent/tests.rs` pins the present state: no
editor, no note, and the draft kept.

A fix could keep the text on screen as read-only text that can be copied, or say in the closed line that the unsent
prompt is kept and returns on Restart, with a Copy button. Replace should carry the draft to the new session, or say
that it will be lost.

Confidence: confirmed from source.

Suggested bucket: `highest`, uncertain. After a failed first start Restart is refused, and Replace then loses a draft of
any length for good without saying so. That route is ordinary and confirmed from source. It is uncertain whether several
paragraphs of prompt are something the user can recreate in a moment, which the bucket rules leave out of `highest`. If
they are, this is `high`. After an ordinary exit the loss is only apparent, and that half alone would be `high`. The
item about a set-aside draft lost on a session switch (`set-aside-draft-lost-on-session-switch.md`) is queued in
`highest`, and its triage put it between `highest` and `high`.

Possible cover: `R-0HQSX` and `R-F20D9` say that a calm line replaces the editor, and `R-F8PMQ` that the draft is kept.
None accepts that the user isn't told or that Replace drops it. `plans/queue/keep-typed-messages.md` covers prompts that
were sent and drafts in the prompt history, not the one in the editor.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
