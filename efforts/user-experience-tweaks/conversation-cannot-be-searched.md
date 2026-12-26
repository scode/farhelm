# An agent's conversation can't be searched

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You remember that the agent named a config key an hour ago. You press Ctrl+F, or Cmd+F on a Mac, as in a browser or an
editor. Nothing opens and nothing says that search is missing. You have to scroll back and read, and steps that are
folded away aren't even on screen. A terminal agent may offer its own search; here Farhelm draws the conversation, so
only Farhelm can.

## Details

`crates/gui/farhelm-gui/src/actions.rs:525-532` binds the find shortcut only to the search field in Settings.
`DirectAgentView::key_down` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:4612`) handles Shift with Page Up and Page
Down, the Linux copy chord and answer keys. Two reviewers searched the app, `CONTRACT` and the website docs for a way to
search a conversation and found none.

Verify by listing the bindings for the find shortcut. Fix: a find bar over the conversation that steps through matches
and opens folded rows that hold one. Shell tabs have no search either, so one item may serve both.

Suggested bucket: `other`. A missing feature with a slow workaround, though one people reach for by habit. Confidence:
confirmed from source that no search exists.

Possible cover: none. The `TODO.md` entry "Search sessions by content or action" (Mid term) is about finding which
session something happened in.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
